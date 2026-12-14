use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

mod expanding_vfs;

#[cfg(test)]
mod tests;

pub(crate) use expanding_vfs::ExpandingVfs;

/// A path and the data of a file.
pub(crate) type ArchivedFile = (String, Vec<u8>);

const MAGIC: u64 = 0x2670_52A0_B125_277D;
const VERSION: u32 = 1;
const HEADER_SIZE: usize = 16;
const DESCRIPTOR_SIZE: usize = 256;
const MAX_NAME_SIZE: usize = 247;
const ARCHIVED_FOLDERS: [&str; 6] = [
	"animation_controllers",
	"animations",
	"attachables",
	"entity",
	"models",
	"render_controllers"
];

/// Returns the path of the archive that a processed file would be stored in, and the name that the
/// file would have inside it, or `None` if the file stays in the pack as a normal file. The archive
/// mirrors the folder of the file, and holds the JSON files that are directly inside that folder.
pub(crate) fn target(path: &str) -> Option<(String, String)> {
	let (root, path) = match path.strip_prefix("subpacks/") {
		Some(subpack_path) => {
			let (subpack, path) = subpack_path.split_once('/')?;

			(&path_prefix(subpack), path)
		}
		None => (&String::new(), path)
	};
	let (folder, name) = path.rsplit_once('/')?;

	if !ARCHIVED_FOLDERS.contains(&folder.split('/').next()?)
		|| !name.to_ascii_lowercase().ends_with(".json")
		|| name.len() > MAX_NAME_SIZE
	{
		return None;
	}

	Some((
		format!("{root}__brarchive/{folder}.brarchive"),
		name.to_owned()
	))
}

fn path_prefix(subpack: &str) -> String {
	format!("subpacks/{subpack}/")
}

pub(crate) fn build(entries: &BTreeMap<String, Vec<u8>>) -> Option<Vec<u8>> {
	let mut offsets: HashMap<&[u8], u32> = HashMap::new();
	let mut descriptors = Vec::with_capacity(entries.len() * DESCRIPTOR_SIZE);
	let mut content: Vec<u8> = Vec::new();

	for (name, data) in entries {
		let offset = match offsets.get(data.as_slice()) {
			Some(offset) => *offset,
			None => {
				let offset = u32::try_from(content.len()).ok()?;

				content.extend_from_slice(data);
				offsets.insert(data, offset);

				offset
			}
		};

		descriptors.push(u8::try_from(name.len()).ok()?);
		descriptors.extend_from_slice(name.as_bytes());
		descriptors.resize(descriptors.len() + MAX_NAME_SIZE - name.len(), 0);
		descriptors.extend_from_slice(&offset.to_le_bytes());
		descriptors.extend_from_slice(&u32::try_from(data.len()).ok()?.to_le_bytes());
	}

	u32::try_from(content.len()).ok()?;

	let mut archive = Vec::with_capacity(HEADER_SIZE + descriptors.len() + content.len());

	archive.extend_from_slice(&MAGIC.to_le_bytes());
	archive.extend_from_slice(&u32::try_from(entries.len()).ok()?.to_le_bytes());
	archive.extend_from_slice(&VERSION.to_le_bytes());
	archive.extend(descriptors);
	archive.extend(content);

	Some(archive)
}

/// Reads the entries of an archive. Entries without content are listed with empty data.
pub(crate) fn parse(archive: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
	if u64::from_le_bytes(archive.get(..8)?.try_into().ok()?) != MAGIC
		|| u32::from_le_bytes(archive.get(12..16)?.try_into().ok()?) != VERSION
	{
		return None;
	}

	let count = u32::from_le_bytes(archive.get(8..12)?.try_into().ok()?) as usize;
	let content_start = HEADER_SIZE.checked_add(count.checked_mul(DESCRIPTOR_SIZE)?)?;
	let mut entries = Vec::with_capacity(count);

	for index in 0..count {
		let descriptor = archive.get(
			HEADER_SIZE + index * DESCRIPTOR_SIZE..HEADER_SIZE + (index + 1) * DESCRIPTOR_SIZE
		)?;
		let name =
			String::from_utf8(descriptor.get(1..1 + usize::from(descriptor[0]))?.to_vec()).ok()?;
		let offset = u32::from_le_bytes(descriptor[248..252].try_into().ok()?) as usize;
		let size = u32::from_le_bytes(descriptor[252..256].try_into().ok()?) as usize;
		let start = content_start.checked_add(offset)?;

		entries.push((name, archive.get(start..start.checked_add(size)?)?.to_vec()));
	}

	Some(entries)
}

/// Collects the processed files that go to archives, until it is time to write them.
#[derive(Default)]
pub(crate) struct BrarchiveCollector {
	archives: Mutex<BTreeMap<String, BTreeMap<String, Vec<u8>>>>
}

impl BrarchiveCollector {
	pub(crate) fn insert(&self, archive_path: String, name: String, data: Vec<u8>) {
		self.archives
			.lock()
			.expect("The archive collector mutex is poisoned")
			.entry(archive_path)
			.or_default()
			.insert(name, data);
	}

	/// Builds the archives. The files of an archive that can not be built are returned as
	/// they are, so they can be stored as normal files.
	pub(crate) fn finish(self) -> (Vec<ArchivedFile>, Vec<ArchivedFile>) {
		let mut archives = Vec::new();
		let mut loose_files = Vec::new();

		for (archive_path, entries) in self.archives.into_inner().unwrap_or_default() {
			if let Some(archive) = build(&entries) {
				archives.push((archive_path, archive));
			} else {
				let folder = archive_path.replace("__brarchive/", "");
				let folder = folder.strip_suffix(".brarchive").unwrap_or(&folder);

				loose_files.extend(
					entries
						.into_iter()
						.map(|(name, data)| (format!("{folder}/{name}"), data))
				);
			}
		}

		(archives, loose_files)
	}
}
