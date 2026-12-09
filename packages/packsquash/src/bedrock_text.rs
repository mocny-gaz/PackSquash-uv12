use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use crate::bedrock_tga;
use crate::debug_log::detail;
use crate::vfs::{IteratorTraversalOptions, VirtualFileSystem, read_file};

#[cfg(test)]
mod tests;

const CONSOLE_PATH_LIMIT: usize = 80;

pub(crate) struct BedrockText {
	rewritten: HashMap<String, Arc<[u8]>>,
	notices: Vec<String>,
	ogg_stems: HashSet<String>,
	explicit_wav: bool,
	converted_tga: HashSet<String>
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
		minify_lang_files: bool,
		convert_wav: bool,
		convert_tga: bool
	) -> Self {
		let mut rewritten = HashMap::new();
		let mut too_long = Vec::new();
		let mut ogg_stems = HashSet::new();
		let mut wav_files = 0_usize;
		let mut explicit_wav = false;
		let mut png_stems = HashSet::new();
		let mut tga_files = Vec::new();
		let mut json_files = Vec::new();

		for pack_file in vfs
			.file_iterator(pack_directory, iterator_traversal_options)
			.flatten()
		{
			let relative_path = pack_file.relative_path.as_str();
			let lowercase_path = relative_path.to_ascii_lowercase();

			if relative_path.chars().count() > CONSOLE_PATH_LIMIT {
				too_long.push(relative_path.to_owned());
			}

			if convert_tga && let Some(stem) = lowercase_path.strip_suffix(".png") {
				png_stems.insert(stem.to_owned());
			} else if convert_tga && lowercase_path.ends_with(".tga") {
				tga_files.push((relative_path.to_owned(), pack_file.file_path.clone()));
			} else if convert_tga && lowercase_path.ends_with(".json") {
				json_files.push(pack_file.file_path.clone());
			}

			if let Some(stem) = lowercase_path.strip_suffix(".ogg") {
				ogg_stems.insert(stem.to_owned());
			} else if lowercase_path.ends_with(".wav") {
				wav_files += 1;
			} else if convert_wav
				&& (lowercase_path.ends_with("sound_definitions.json")
					|| lowercase_path.ends_with("music_definitions.json"))
				&& let Some(data) = read_file(vfs, &pack_file.file_path).await
			{
				explicit_wav |= String::from_utf8_lossy(&data)
					.to_ascii_lowercase()
					.contains(".wav");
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

		let mut converted_tga = HashSet::new();
		let mut notices: Vec<String> = Vec::new();

		if !tga_files.is_empty() {
			let mut explicit_tga = false;

			for file_path in &json_files {
				if let Some(data) = read_file(vfs, file_path).await
					&& String::from_utf8_lossy(&data)
						.to_ascii_lowercase()
						.contains(".tga")
				{
					explicit_tga = true;
					break;
				}
			}

			if explicit_tga {
				notices.push(
					"The TGA files stay as they are, because a JSON file names a .tga file"
						.to_owned()
				);
			} else {
				for (relative_path, file_path) in &tga_files {
					let stem = relative_path.to_ascii_lowercase();
					let stem = stem.strip_suffix(".tga").unwrap_or(&stem);

					if png_stems.contains(stem) {
						continue;
					}

					let Some(data) = read_file(vfs, file_path).await else {
						continue;
					};
					let Some(png) = bedrock_tga::to_png(&data, 2) else {
						continue;
					};

					let mut deflater =
						flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(6));
					let tga_size = deflater
						.write_all(&data)
						.and_then(|()| deflater.finish())
						.map_or(usize::MAX, |deflated| deflated.len());

					if png.len() < tga_size {
						detail!(
							"{relative_path}: converted from TGA to PNG, {} bytes compressed became {}",
							tga_size,
							png.len()
						);
						converted_tga.insert(relative_path.clone());
						rewritten.insert(relative_path.clone(), png.into());
					}
				}

				if !converted_tga.is_empty() {
					notices.push(format!(
						"{} of {} TGA files are converted to PNG, which does not change a pixel",
						converted_tga.len(),
						tga_files.len()
					));
				}
			}
		}

		if convert_wav && wav_files > 0 {
			notices.push(if explicit_wav {
				"The WAV files stay as they are, because the sound definitions name a .wav file with its extension".to_owned()
			} else {
				format!(
					"{wav_files} WAV files are converted to Ogg Vorbis, which is lossy. The ones that have an .ogg file with the same name stay as they are"
				)
			});
		}

		if let Some(longest) = too_long.iter().max_by_key(|path| path.chars().count()) {
			notices.push(format!(
				"{} files have a path longer than {CONSOLE_PATH_LIMIT} characters, which Minecraft Bedrock Edition on consoles refuses to load. The longest is {longest}",
				too_long.len()
			));
		}

		Self {
			rewritten,
			notices,
			ogg_stems,
			explicit_wav,
			converted_tga
		}
	}

	pub(crate) fn keeps_wav(&self, relative_path: &str) -> bool {
		self.explicit_wav
			|| relative_path
				.to_ascii_lowercase()
				.strip_suffix(".wav")
				.is_some_and(|stem| self.ogg_stems.contains(stem))
	}

	pub(crate) fn converts_tga(&self, relative_path: &str) -> bool {
		self.converted_tga.contains(relative_path)
	}

	pub(crate) fn rewritten(&self, relative_path: &str) -> Option<Arc<[u8]>> {
		self.rewritten.get(relative_path).cloned()
	}

	pub(crate) fn notices(&self) -> &[String] {
		&self.notices
	}
}
