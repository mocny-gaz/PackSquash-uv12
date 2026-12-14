//! Reverses the file obfuscations that some tools apply to Minecraft resource packs, so that
//! the files can be optimized and inspected again. Only changes that Minecraft ignores are
//! reversed: the repaired files carry the same data as the obfuscated ones.
//!
//! The logic is based on the work of these projects, which are credited here with thanks:
//!
//! - [mcpack-deobfuscator](https://github.com/848488489-ff/mcpack-deobfuscator), by
//!   848488489-ff (public domain), for the way of undoing the PNG and Ogg obfuscation of PackSquash.
//! - [ResourcePackDecryptor](https://github.com/Phoenix616/ResourcePackDecryptor), by Max Lee
//!   (Phoenix616, AGPL-3.0), for reading ZIP files like the Minecraft client does.
//! - [PackOBF](https://github.com/PackOBF/PackOBF) (MIT), for the PNG files without checksums.

use std::io::Read;

use flate2::read::DeflateDecoder;

pub(crate) mod lenient_zip;

#[cfg(test)]
pub(crate) mod tests;

const PNG_SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

fn adler32(data: &[u8]) -> u32 {
	let (mut a, mut b) = (1_u32, 0_u32);

	for chunk in data.chunks(5552) {
		for byte in chunk {
			a += u32::from(*byte);
			b += a;
		}

		a %= 65521;
		b %= 65521;
	}

	(b << 16) | a
}

fn ogg_crc(page: &[u8]) -> u32 {
	let mut crc = 0_u32;

	for (index, byte) in page.iter().enumerate() {
		let byte = if (22..26).contains(&index) { 0 } else { *byte };

		crc ^= u32::from(byte) << 24;

		for _ in 0..8 {
			crc = if crc & 0x8000_0000 != 0 {
				(crc << 1) ^ 0x04C1_1DB7
			} else {
				crc << 1
			};
		}
	}

	crc
}

struct PngChunk<'a> {
	kind: [u8; 4],
	data: &'a [u8],
	crc_is_valid: bool
}

/// Splits a PNG file into chunks, up to and including the first IEND chunk, and tells whether the file
/// ends with that chunk and nothing else.
fn png_chunks(data: &[u8]) -> Option<(Vec<PngChunk<'_>>, bool)> {
	if data.get(..8)? != PNG_SIGNATURE {
		return None;
	}

	let mut chunks = Vec::new();
	let mut position = 8;

	while position + 12 <= data.len() {
		let length = u32::from_be_bytes(data[position..position + 4].try_into().ok()?) as usize;
		let end = position.checked_add(12)?.checked_add(length)?;

		if length > i32::MAX as usize || end > data.len() {
			break;
		}

		let kind: [u8; 4] = data[position + 4..position + 8].try_into().ok()?;
		let stored_crc = u32::from_be_bytes(data[end - 4..end].try_into().ok()?);

		chunks.push(PngChunk {
			kind,
			data: &data[position + 8..end - 4],
			crc_is_valid: crc32fast::hash(&data[position + 4..end - 4]) == stored_crc
		});
		position = end;

		if kind == *b"IEND" {
			break;
		}
	}

	let is_clean =
		position == data.len() && chunks.last().is_some_and(|chunk| chunk.kind == *b"IEND");

	Some((chunks, is_clean))
}

fn write_png_chunk(png: &mut Vec<u8>, kind: [u8; 4], data: &[u8]) {
	let mut crc = crc32fast::Hasher::new();

	crc.update(&kind);
	crc.update(data);

	png.extend_from_slice(&(data.len() as u32).to_be_bytes());
	png.extend_from_slice(&kind);
	png.extend_from_slice(data);
	png.extend_from_slice(&crc.finalize().to_be_bytes());
}

/// Inflates a zlib stream and returns the DEFLATE data that it really uses, and what it inflates to.
/// The Adler-32 checksum, which may be wrong or missing, is not checked.
fn inflate_ignoring_checksum(zlib: &[u8]) -> Option<(usize, Vec<u8>)> {
	const MAX_INFLATED_SIZE: u64 = 256 * 1024 * 1024;

	let mut decoder = DeflateDecoder::new(zlib.get(2..)?);
	let mut inflated = Vec::new();

	(&mut decoder)
		.take(MAX_INFLATED_SIZE)
		.read_to_end(&mut inflated)
		.ok()?;

	(inflated.len() as u64 != MAX_INFLATED_SIZE).then_some((decoder.total_in() as usize, inflated))
}

/// Repairs a PNG file whose chunk CRC-32 checksums or zlib Adler-32 checksums are wrong or missing,
/// or that has extra data after its end, as the PNG files of some obfuscated packs do. Returns
/// `None` if the file is fine, or can not be repaired.
pub(crate) fn fix_png(png: &[u8]) -> Option<Vec<u8>> {
	let (chunks, is_clean) = png_chunks(png)?;

	if chunks.first()?.kind != *b"IHDR" {
		return None;
	}

	let zlib: Vec<u8> = chunks
		.iter()
		.filter(|chunk| chunk.kind == *b"IDAT")
		.flat_map(|chunk| chunk.data)
		.copied()
		.collect();
	let (deflate_size, inflated) = inflate_ignoring_checksum(&zlib)?;
	let expected_size = 2 + deflate_size + 4;
	let adler_is_valid =
		zlib.len() == expected_size && zlib[expected_size - 4..] == adler32(&inflated).to_be_bytes();

	if is_clean && adler_is_valid && chunks.iter().all(|chunk| chunk.crc_is_valid) {
		return None;
	}

	let mut fixed_zlib = zlib[..2 + deflate_size].to_vec();
	fixed_zlib.extend_from_slice(&adler32(&inflated).to_be_bytes());

	let mut fixed = PNG_SIGNATURE.to_vec();
	let mut idat_written = false;

	for chunk in chunks.iter().filter(|chunk| chunk.kind != *b"IEND") {
		if chunk.kind == *b"IDAT" {
			if !idat_written {
				write_png_chunk(&mut fixed, *b"IDAT", &fixed_zlib);
				idat_written = true;
			}
		} else {
			write_png_chunk(&mut fixed, chunk.kind, chunk.data);
		}
	}

	write_png_chunk(&mut fixed, *b"IEND", &[]);

	Some(fixed)
}

/// Repairs an Ogg Vorbis file whose first page has another stream serial number than the others,
/// whose granule positions are mapped to the lower half of the numbers, or whose page checksums are
/// wrong, as the Ogg files of some obfuscated packs do. Returns `None` if the file is fine, or
/// is not an Ogg file.
pub(crate) fn fix_ogg(ogg: &[u8]) -> Option<Vec<u8>> {
	let mut fixed = ogg.to_vec();
	let mut pages = Vec::new();
	let mut position = 0;

	while position + 27 <= fixed.len() && fixed[position..position + 4] == *b"OggS" {
		let segments = usize::from(fixed[position + 26]);
		let header_end = position + 27 + segments;

		if header_end > fixed.len() {
			break;
		}

		let end = header_end
			+ fixed[position + 27..header_end]
				.iter()
				.map(|size| usize::from(*size))
				.sum::<usize>();

		if end > fixed.len() {
			break;
		}

		pages.push((position, end));
		position = end;
	}

	if pages.is_empty() {
		return None;
	}

	let mut changed = false;
	let serial = |data: &[u8], start: usize| {
		u32::from_le_bytes(data[start + 14..start + 18].try_into().unwrap())
	};

	if let [first, second, ..] = pages[..] {
		let (first_serial, second_serial) = (serial(&fixed, first.0), serial(&fixed, second.0));

		if first_serial == second_serial.wrapping_add(1) {
			fixed[first.0 + 14..first.0 + 18].copy_from_slice(&second_serial.to_le_bytes());
			changed = true;
		}
	}

	for &(start, _) in &pages {
		let granule = i64::from_le_bytes(fixed[start + 6..start + 14].try_into().unwrap());

		if !(-(1 << 62)..=1 << 62).contains(&granule) {
			fixed[start + 6..start + 14]
				.copy_from_slice(&granule.wrapping_add(i64::MIN).to_le_bytes());
			changed = true;
		}
	}

	let (first_start, first_end) = pages[0];
	let packet = first_start + 27 + usize::from(fixed[first_start + 26]);

	if packet + 30 <= first_end && fixed[packet] == 1 && fixed[packet + 1..packet + 7] == *b"vorbis" {
		for bitrate in 0..3 {
			let start = packet + 16 + bitrate * 4;

			if fixed[start..start + 4] == [0xff; 4] {
				fixed[start..start + 4].fill(0);
				changed = true;
			}
		}
	}

	for &(start, end) in &pages {
		let crc = ogg_crc(&fixed[start..end]);

		if fixed[start + 22..start + 26] != crc.to_le_bytes() {
			fixed[start + 22..start + 26].copy_from_slice(&crc.to_le_bytes());
			changed = true;
		}
	}

	changed.then_some(fixed)
}
