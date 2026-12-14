use std::collections::{HashMap, HashSet};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::SystemTime;

use tokio::io::{AsyncRead, ReadBuf};

use super::parse;
use crate::RelativePath;
use crate::vfs::{
	IteratorTraversalOptions, VfsFile, VfsPackFileIterEntry, VfsPackFileMetadata, VirtualFileSystem,
	read_to_end
};

type ExpandedFile = (Arc<[u8]>, Option<SystemTime>);

/// The byte source of a file of an [`ExpandingVfs`].
pub(crate) enum ExpandedRead<R> {
	Inner(R),
	Memory(Cursor<Arc<[u8]>>)
}

impl<R: AsyncRead + Unpin> AsyncRead for ExpandedRead<R> {
	fn poll_read(
		self: Pin<&mut Self>,
		cx: &mut Context<'_>,
		buf: &mut ReadBuf<'_>
	) -> Poll<io::Result<()>> {
		match self.get_mut() {
			Self::Inner(read) => Pin::new(read).poll_read(cx, buf),
			Self::Memory(read) => Pin::new(read).poll_read(cx, buf)
		}
	}
}

/// Returns the folder that the archive at the given path of a pack replaces.
fn archived_folder(archive_path: &str) -> Option<String> {
	let (root, archive) = match archive_path.strip_prefix("subpacks/") {
		Some(subpack_path) => {
			let (subpack, archive) = subpack_path.split_once('/')?;

			(format!("subpacks/{subpack}/"), archive)
		}
		None => (String::new(), archive_path)
	};
	let folder = archive
		.strip_prefix("__brarchive/")?
		.strip_suffix(".brarchive")?;

	(!folder.is_empty()).then(|| format!("{root}{folder}"))
}

fn is_safe_entry_name(name: &str) -> bool {
	!name.is_empty()
		&& !name.contains('\\')
		&& name
			.split('/')
			.all(|component| !matches!(component, "" | "." | ".."))
}

/// A virtual file system that shows the files that the `.brarchive` archives of a Bedrock Edition pack
/// hold as normal files, in the folder that the archive replaces, and hides the archives that were
/// read. Archives that can not be read stay as normal files.
pub(crate) struct ExpandingVfs<V: VirtualFileSystem> {
	inner: V,
	pack_directory: PathBuf,
	files: HashMap<PathBuf, ExpandedFile>,
	expanded_paths: Vec<String>,
	hidden_paths: HashSet<String>
}

impl<V: VirtualFileSystem> ExpandingVfs<V> {
	/// Reads the archives of the pack in `pack_directory`, if `enabled`.
	pub(crate) async fn new(inner: V, pack_directory: &Path, enabled: bool) -> Self {
		let mut files = HashMap::new();
		let mut expanded_paths = Vec::new();
		let mut hidden_paths = HashSet::new();

		if enabled {
			let archives: Vec<_> = inner
				.file_iterator(pack_directory, IteratorTraversalOptions::default())
				.filter_map(Result::ok)
				.filter_map(|entry| {
					archived_folder(entry.relative_path.as_str()).map(|folder| (entry, folder))
				})
				.collect();

			for (archive, folder) in archives {
				let Ok(file) = inner.open(&archive.file_path) else {
					continue;
				};
				let modification_time = file.metadata.modification_time;
				let Ok(data) = read_to_end(file.file_read, file.file_size_hint).await else {
					continue;
				};
				let Some(entries) = parse(&data) else {
					continue;
				};

				if entries
					.iter()
					.any(|(name, content)| !content.is_empty() && !is_safe_entry_name(name))
				{
					continue;
				}

				hidden_paths.insert(archive.relative_path.as_str().to_owned());

				for (name, content) in entries
					.into_iter()
					.filter(|(_, content)| !content.is_empty())
				{
					let relative_path = format!("{folder}/{name}");

					files.insert(
						pack_directory.join(&relative_path),
						(Arc::from(content), modification_time)
					);
					expanded_paths.push(relative_path);
				}
			}

			expanded_paths.sort();
			expanded_paths.dedup();
		}

		Self {
			inner,
			pack_directory: pack_directory.to_owned(),
			files,
			expanded_paths,
			hidden_paths
		}
	}
}

impl<V: VirtualFileSystem> VirtualFileSystem for ExpandingVfs<V> {
	type FileRead = ExpandedRead<V::FileRead>;
	type FileIter = std::vec::IntoIter<Result<VfsPackFileIterEntry, io::Error>>;

	fn file_iterator(
		&self,
		root_path: &Path,
		iterator_traversal_options: IteratorTraversalOptions
	) -> Self::FileIter {
		let expanded_here = root_path == self.pack_directory;
		let mut entries: Vec<_> = self
			.inner
			.file_iterator(root_path, iterator_traversal_options)
			.filter(|entry| {
				entry.as_ref().map_or(true, |entry| {
					let path = entry.relative_path.as_str();

					!(self.hidden_paths.contains(path)
						|| (expanded_here
							&& self
								.expanded_paths
								.binary_search_by(|expanded| expanded.as_str().cmp(path))
								.is_ok()))
				})
			})
			.collect();

		if expanded_here {
			entries.extend(self.expanded_paths.iter().map(|relative_path| {
				Ok(VfsPackFileIterEntry {
					relative_path: RelativePath::from_inner(relative_path.clone()),
					file_path: root_path.join(relative_path)
				})
			}));
		}

		entries.into_iter()
	}

	fn open<P: AsRef<Path>>(&self, path: P) -> Result<VfsFile<Self::FileRead>, io::Error> {
		if let Some((data, modification_time)) = self.files.get(path.as_ref()) {
			return Ok(VfsFile {
				file_read: ExpandedRead::Memory(Cursor::new(Arc::clone(data))),
				file_size_hint: data.len() as u64,
				metadata: VfsPackFileMetadata {
					modification_time: *modification_time
				}
			});
		}

		let file = self.inner.open(path)?;

		Ok(VfsFile {
			file_read: ExpandedRead::Inner(file.file_read),
			file_size_hint: file.file_size_hint,
			metadata: file.metadata
		})
	}

	fn file_type<P: AsRef<Path>>(&self, path: P) -> Result<std::fs::FileType, io::Error> {
		self.inner.file_type(path)
	}
}
