use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::debug_log::detail;
use crate::vfs::{IteratorTraversalOptions, VirtualFileSystem, read_file};

#[cfg(test)]
mod tests;

const CONSOLE_PATH_LIMIT: usize = 80;

pub(crate) struct BedrockText {
	rewritten: HashMap<String, Arc<[u8]>>,
	notices: Vec<String>
}

fn minify_function(text: &str) -> String {
	text.trim_start_matches('\u{feff}')
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.collect::<Vec<_>>()
		.join("\n")
}

fn minify_lang(text: &str) -> String {
	text.split_inclusive('\n')
		.filter(|line| {
			let line = line.trim();

			!line.is_empty() && !line.starts_with("##")
		})
		.collect()
}

impl BedrockText {
	pub(crate) async fn scan<V: VirtualFileSystem>(
		vfs: &V,
		pack_directory: &Path,
		iterator_traversal_options: IteratorTraversalOptions,
		minify_functions: bool,
		minify_lang_files: bool
	) -> Self {
		let mut rewritten = HashMap::new();
		let mut too_long = Vec::new();

		for pack_file in vfs
			.file_iterator(pack_directory, iterator_traversal_options)
			.flatten()
		{
			let relative_path = pack_file.relative_path.as_str();
			let lowercase_path = relative_path.to_ascii_lowercase();

			if relative_path.chars().count() > CONSOLE_PATH_LIMIT {
				too_long.push(relative_path.to_owned());
			}

			let minify: fn(&str) -> String =
				if minify_functions && lowercase_path.ends_with(".mcfunction") {
					minify_function
				} else if minify_lang_files && lowercase_path.ends_with(".lang") {
					minify_lang
				} else {
					continue;
				};

			let Some(data) = read_file(vfs, &pack_file.file_path).await else {
				continue;
			};
			let Ok(text) = String::from_utf8(data.to_vec()) else {
				continue;
			};
			let minified = minify(&text);

			if minified.len() < data.len() {
				detail!(
					"{relative_path}: text minified from {} to {} bytes",
					data.len(),
					minified.len()
				);
				rewritten.insert(relative_path.to_owned(), minified.into_bytes().into());
			}
		}

		let notices = too_long
			.iter()
			.max_by_key(|path| path.chars().count())
			.map(|longest| {
				format!(
					"{} files have a path longer than {CONSOLE_PATH_LIMIT} characters, which Minecraft Bedrock Edition on consoles refuses to load. The longest is {longest}",
					too_long.len()
				)
			})
			.into_iter()
			.collect();

		Self { rewritten, notices }
	}

	pub(crate) fn rewritten(&self, relative_path: &str) -> Option<Arc<[u8]>> {
		self.rewritten.get(relative_path).cloned()
	}

	pub(crate) fn notices(&self) -> &[String] {
		&self.notices
	}
}
