use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use flate2::read::GzDecoder;
use json_comments::StripComments;
use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions, CommentOptions};
use oxc_parser::Parser;
use oxc_span::SourceType;
use sha2::{Digest, Sha256};

use crate::debug_log::detail;
use crate::vfs::{IteratorTraversalOptions, VirtualFileSystem, read_file};
use crate::{bedrock_fsb, bedrock_tga};

#[cfg(test)]
mod tests;

const CONSOLE_PATH_LIMIT: usize = 80;
const VANILLA_VERSION: &str = "1.26.70.3";

static VANILLA_TEXTURE_HASHES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
	let mut text = String::new();

	GzDecoder::new(&include_bytes!("bedrock_text/vanilla_texture_hashes.gz")[..])
		.read_to_string(&mut text)
		.expect("The vanilla texture hash list is valid");

	text.lines()
		.filter_map(|line| line.split_once('\t'))
		.map(|(path, hash)| (path.to_owned(), hash.to_owned()))
		.collect()
});

#[derive(Clone, Copy)]
pub(crate) struct BedrockTextOptions {
	pub(crate) minify_functions: bool,
	pub(crate) minify_lang_files: bool,
	pub(crate) minify_scripts: bool,
	pub(crate) convert_wav: bool,
	pub(crate) convert_tga: bool,
	pub(crate) remove_vanilla_copies: bool,
	pub(crate) convert_fsb: bool,
	pub(crate) brarchive: bool
}

pub(crate) struct BedrockText {
	rewritten: HashMap<String, Arc<[u8]>>,
	notices: Vec<String>,
	ogg_stems: HashSet<String>,
	explicit_wav: bool,
	converted_tga: HashSet<String>,
	vanilla_copies: HashSet<String>,
	converted_fsb: HashSet<String>
}

fn minify_function(text: &str) -> String {
	text.trim_start_matches('\u{feff}')
		.lines()
		.map(str::trim)
		.filter(|line| !line.is_empty() && !line.starts_with('#'))
		.collect::<Vec<_>>()
		.join("\n")
}

fn minify_script(text: &str) -> String {
	let allocator = Allocator::default();
	let parsed = Parser::new(&allocator, text, SourceType::mjs()).parse();

	if parsed.diagnostics.has_errors() {
		return text.to_owned();
	}

	Codegen::new()
		.with_options(CodegenOptions {
			minify: true,
			comments: CommentOptions::disabled(),
			..CodegenOptions::default()
		})
		.build(&parsed.program)
		.code
}

fn with_optimization_version(data: &[u8]) -> Option<Vec<u8>> {
	let mut manifest: serde_json::Value = serde_json::from_reader(StripComments::new(data)).ok()?;

	manifest
		.get_mut("header")?
		.as_object_mut()?
		.entry("pack_optimization_version")
		.or_insert_with(|| "0.1.0".into());

	serde_json::to_vec(&manifest).ok()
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
		options: BedrockTextOptions
	) -> Self {
		let BedrockTextOptions {
			minify_functions,
			minify_lang_files,
			minify_scripts,
			convert_wav,
			convert_tga,
			remove_vanilla_copies,
			convert_fsb,
			brarchive
		} = options;
		let mut rewritten = HashMap::new();
		let mut too_long = Vec::new();
		let mut ogg_stems = HashSet::new();
		let mut wav_files = 0_usize;
		let mut explicit_wav = false;
		let mut png_stems = HashSet::new();
		let mut tga_files = Vec::new();
		let mut json_files = Vec::new();
		let mut vanilla_candidates = Vec::new();
		let mut fsb_files = Vec::new();
		let mut explicit_fsb = false;
		let mut texture_set_folders = HashSet::new();

		for pack_file in vfs
			.file_iterator(pack_directory, iterator_traversal_options)
			.flatten()
		{
			let relative_path = pack_file.relative_path.as_str();
			let lowercase_path = relative_path.to_ascii_lowercase();

			if relative_path.chars().count() > CONSOLE_PATH_LIMIT {
				too_long.push(relative_path.to_owned());
			}

			if remove_vanilla_copies {
				if let Some(hash) = VANILLA_TEXTURE_HASHES.get(&lowercase_path) {
					vanilla_candidates.push((
						relative_path.to_owned(),
						pack_file.file_path.clone(),
						hash
					));
				} else if lowercase_path.ends_with(".texture_set.json") {
					texture_set_folders.insert(
						lowercase_path
							.rsplit_once('/')
							.map_or_else(String::new, |(folder, _)| folder.to_owned())
					);
				}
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
			} else if convert_fsb
				&& lowercase_path.starts_with("sounds/")
				&& lowercase_path.ends_with(".fsb")
			{
				fsb_files.push((relative_path.to_owned(), pack_file.file_path.clone()));
			}

			if (convert_wav || convert_fsb)
				&& (lowercase_path.ends_with("sound_definitions.json")
					|| lowercase_path.ends_with("music_definitions.json"))
				&& let Some(data) = read_file(vfs, &pack_file.file_path).await
			{
				let text = String::from_utf8_lossy(&data).to_ascii_lowercase();

				explicit_wav |= text.contains(".wav");
				explicit_fsb |= text.contains(".fsb");
			}

			if brarchive
				&& lowercase_path == "manifest.json"
				&& let Some(data) = read_file(vfs, &pack_file.file_path).await
				&& let Some(manifest) = with_optimization_version(&data)
			{
				rewritten.insert(relative_path.to_owned(), manifest.into());
				continue;
			}

			let minify: fn(&str) -> String =
				if minify_functions && lowercase_path.ends_with(".mcfunction") {
					minify_function
				} else if minify_lang_files && lowercase_path.ends_with(".lang") {
					minify_lang
				} else if minify_scripts
					&& lowercase_path.starts_with("scripts/")
					&& (lowercase_path.ends_with(".js") || lowercase_path.ends_with(".mjs"))
				{
					minify_script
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

		let mut vanilla_copies = HashSet::new();

		for (relative_path, file_path, hash) in &vanilla_candidates {
			let folder = relative_path
				.to_ascii_lowercase()
				.rsplit_once('/')
				.map_or_else(String::new, |(folder, _)| folder.to_owned());

			if texture_set_folders.contains(&folder) {
				continue;
			}

			if let Some(data) = read_file(vfs, file_path).await
				&& Sha256::digest(&*data)
					.iter()
					.take(12)
					.map(|byte| format!("{byte:02x}"))
					.collect::<String>()
					== **hash
			{
				detail!("{relative_path}: identical to the vanilla file");
				vanilla_copies.insert(relative_path.clone());
			}
		}

		let mut converted_tga = HashSet::new();
		let mut converted_fsb = HashSet::new();
		let mut notices: Vec<String> = Vec::new();

		if !fsb_files.is_empty() {
			if explicit_fsb {
				notices.push(
					"The FSB files stay as they are, because the sound definitions name a .fsb file with its extension"
						.to_owned()
				);
			} else {
				for (relative_path, file_path) in &fsb_files {
					let stem = relative_path.to_ascii_lowercase();
					let stem = stem.strip_suffix(".fsb").unwrap_or(&stem);

					if ogg_stems.contains(stem) {
						continue;
					}

					if let Some(data) = read_file(vfs, file_path).await
						&& let Some(wav) = bedrock_fsb::to_wav(&data)
					{
						detail!("{relative_path}: decoded from FSB to be converted to Ogg Vorbis");
						converted_fsb.insert(relative_path.clone());
						rewritten.insert(relative_path.clone(), wav.into());
					}
				}

				if !converted_fsb.is_empty() {
					notices.push(format!(
						"{} of {} FSB files are converted to Ogg Vorbis, which is lossy and drops the loop points. The ones that have an .ogg file with the same name stay as they are",
						converted_fsb.len(),
						fsb_files.len()
					));
				}
			}
		}

		if !vanilla_copies.is_empty() {
			notices.push(format!(
				"{} textures are left out, because they are identical to the ones of Minecraft Bedrock Edition {VANILLA_VERSION}, which the game already has",
				vanilla_copies.len()
			));
		}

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
			converted_tga,
			vanilla_copies,
			converted_fsb
		}
	}

	pub(crate) fn keeps_wav(&self, relative_path: &str) -> bool {
		self.explicit_wav
			|| relative_path
				.to_ascii_lowercase()
				.strip_suffix(".wav")
				.is_some_and(|stem| self.ogg_stems.contains(stem))
	}

	pub(crate) fn is_vanilla_copy(&self, relative_path: &str) -> bool {
		self.vanilla_copies.contains(relative_path)
	}

	pub(crate) fn converts_fsb(&self, relative_path: &str) -> bool {
		self.converted_fsb.contains(relative_path)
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
