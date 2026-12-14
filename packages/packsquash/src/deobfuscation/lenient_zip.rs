//! Reads ZIP files like the `java.util.zip.ZipFile` class that Minecraft uses does, as the
//! ResourcePackDecryptor project of Max Lee (Phoenix616) points out: the entries are located
//! with the central directory, and the local file headers are only used to find where the
//! data starts. Nothing else in them is checked, and neither is any CRC-32. This is how the ZIP files of
//! packs that were made to confuse other programs, with local headers that disagree with the
//! central directory, are read.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use flate2::read::DeflateDecoder;

const END_SIGNATURE: u32 = 0x0605_4b50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const END_SIZE: usize = 22;
const CENTRAL_HEADER_SIZE: usize = 46;
const LOCAL_HEADER_SIZE: usize = 30;
const MAX_ENTRY_SIZE: u64 = 2 * 1024 * 1024 * 1024;

fn invalid(message: &str) -> io::Error {
	io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

fn le16(data: &[u8], offset: usize) -> u16 {
	u16::from_le_bytes([data[offset], data[offset + 1]])
}

fn le32(data: &[u8], offset: usize) -> u32 {
	u32::from_le_bytes([
		data[offset],
		data[offset + 1],
		data[offset + 2],
		data[offset + 3]
	])
}

pub(crate) struct LenientEntry {
	pub(crate) name: String,
	pub(crate) size: u64,
	method: u16,
	crc32: u32,
	compressed_size: u64,
	local_header_position: u64,
	name_bytes: Vec<u8>
}

impl LenientEntry {
	pub(crate) fn is_directory(&self) -> bool {
		self.name.ends_with('/')
	}
}

pub(crate) struct LenientZip {
	file: File,
	entries: Vec<LenientEntry>
}

impl LenientZip {
	/// Opens a ZIP file that only uses stored or deflated entries, and fits in 32 bits.
	pub(crate) fn open(path: &Path) -> io::Result<Self> {
		let mut file = File::open(path)?;
		let length = file.metadata()?.len();
		let tail_length = length.min(65535 + END_SIZE as u64);
		let mut tail = vec![0; tail_length as usize];

		file.seek(SeekFrom::Start(length - tail_length))?;
		file.read_exact(&mut tail)?;

		let end_in_tail = (0..=tail.len().saturating_sub(END_SIZE))
			.rev()
			.find(|&index| {
				le32(&tail, index) == END_SIGNATURE
					&& index + END_SIZE + usize::from(le16(&tail, index + 20)) <= tail.len()
			})
			.ok_or_else(|| invalid("No end of central directory record"))?;
		let end_position = length - tail_length + end_in_tail as u64;
		let count = le16(&tail, end_in_tail + 10);

		if le16(&tail, end_in_tail + 4) != 0
			|| le16(&tail, end_in_tail + 6) != 0
			|| le16(&tail, end_in_tail + 8) != count
		{
			return Err(invalid("Multi-disk ZIP files are not supported"));
		}

		let central_size = le32(&tail, end_in_tail + 12);
		let central_offset = le32(&tail, end_in_tail + 16);

		if count == 0xffff || central_size == 0xffff_ffff || central_offset == 0xffff_ffff {
			return Err(invalid("ZIP64 files are not supported"));
		}

		let central_position = end_position
			.checked_sub(u64::from(central_size))
			.ok_or_else(|| invalid("Invalid central directory size"))?;
		let base = central_position as i64 - i64::from(central_offset);
		let mut central = vec![0; central_size as usize];

		file.seek(SeekFrom::Start(central_position))?;
		file.read_exact(&mut central)?;

		let mut entries = Vec::with_capacity(usize::from(count));
		let mut position = 0;

		while position + CENTRAL_HEADER_SIZE <= central.len() && entries.len() < usize::from(count) {
			if le32(&central, position) != CENTRAL_SIGNATURE {
				return Err(invalid("Invalid central directory header"));
			}

			let method = le16(&central, position + 10);
			let name_length = usize::from(le16(&central, position + 28));
			let extra_length = usize::from(le16(&central, position + 30));
			let comment_length = usize::from(le16(&central, position + 32));
			let local_offset = i64::from(le32(&central, position + 42));
			let name_end = position + CENTRAL_HEADER_SIZE + name_length;

			if name_end > central.len()
				|| !matches!(method, 0 | 8)
				|| le16(&central, position + 8) & 1 != 0
			{
				return Err(invalid("Unsupported or invalid entry"));
			}

			let local_header_position = u64::try_from(base + local_offset)
				.map_err(|_| invalid("Invalid local header offset"))?;
			let name_bytes = central[position + CENTRAL_HEADER_SIZE..name_end].to_vec();

			entries.push(LenientEntry {
				name: String::from_utf8_lossy(&name_bytes).into_owned(),
				size: u64::from(le32(&central, position + 24)),
				method,
				crc32: le32(&central, position + 16),
				compressed_size: u64::from(le32(&central, position + 20)),
				local_header_position,
				name_bytes
			});
			position = name_end + extra_length + comment_length;
		}

		Ok(Self { file, entries })
	}

	pub(crate) fn entries(&self) -> &[LenientEntry] {
		&self.entries
	}

	fn read_local_header(&mut self, index: usize) -> io::Result<[u8; LOCAL_HEADER_SIZE]> {
		let mut header = [0; LOCAL_HEADER_SIZE];

		self.file
			.seek(SeekFrom::Start(self.entries[index].local_header_position))?;
		self.file.read_exact(&mut header)?;

		if le32(&header, 0) != LOCAL_SIGNATURE {
			return Err(invalid("Invalid local file header"));
		}

		Ok(header)
	}

	/// Tells whether the local file headers disagree with the central directory about the name, the
	/// compression method, the CRC-32 or the sizes of any entry, which is what the ZIP files that are
	/// made to confuse programs that do not read them like Minecraft does have.
	pub(crate) fn has_inconsistent_local_headers(&mut self) -> bool {
		for index in 0..self.entries.len() {
			let Ok(header) = self.read_local_header(index) else {
				return true;
			};
			let entry = &self.entries[index];
			let has_data_descriptor = le16(&header, 6) & 0x8 != 0;
			let mut name = vec![0; usize::from(le16(&header, 26))];

			if self.file.read_exact(&mut name).is_err()
				|| name != entry.name_bytes
				|| le16(&header, 8) != entry.method
				|| (!has_data_descriptor
					&& (le32(&header, 14) != entry.crc32
						|| u64::from(le32(&header, 18)) != entry.compressed_size
						|| u64::from(le32(&header, 22)) != entry.size))
			{
				return true;
			}
		}

		false
	}

	/// Returns a reader of the contents of an entry.
	pub(crate) fn reader(&mut self, index: usize) -> io::Result<Box<dyn Read + '_>> {
		let header = self.read_local_header(index)?;
		let entry = &self.entries[index];
		let data_position = entry.local_header_position
			+ LOCAL_HEADER_SIZE as u64
			+ u64::from(le16(&header, 26))
			+ u64::from(le16(&header, 28));
		let (method, compressed_size) = (entry.method, entry.compressed_size);

		self.file.seek(SeekFrom::Start(data_position))?;

		let data = (&mut self.file).take(compressed_size.min(MAX_ENTRY_SIZE));

		Ok(if method == 0 {
			Box::new(data)
		} else {
			Box::new(DeflateDecoder::new(data).take(MAX_ENTRY_SIZE))
		})
	}
}
