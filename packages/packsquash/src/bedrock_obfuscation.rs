use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::io::Read;
use std::path::Path;
use std::sync::{Arc, LazyLock};

use flate2::read::GzDecoder;
use json_comments::StripComments;
use serde::Deserialize;
use serde_json::Value;

use rand_xoshiro::Xoshiro128Plus;
use rand_xoshiro::rand_core::{Rng, SeedableRng};

use crate::debug_log::detail;
use crate::vfs::{IteratorTraversalOptions, VirtualFileSystem, read_file};

mod bones;
mod identifiers;

#[cfg(test)]
mod tests;

const RENAMED_FOLDERS: [&str; 6] = [
	"animation_controllers/",
	"animations/",
	"attachables/",
	"entity/",
	"models/entity/",
	"render_controllers/"
];
const NAME_ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
const NAME_LENGTH: usize = 8;
const TEXTURE_EXTENSIONS: [&str; 4] = ["png", "tga", "jpg", "jpeg"];
const SOUND_EXTENSIONS: [&str; 4] = ["ogg", "wav", "fsb", "mp3"];
const TEXT_EXTENSIONS: [&str; 9] = [
	"js",
	"ts",
	"mjs",
	"cjs",
	"mcfunction",
	"lang",
	"txt",
	"material",
	"html"
];

static VANILLA_PATHS: LazyLock<HashSet<String>> = LazyLock::new(|| {
	let mut text = String::new();

	GzDecoder::new(&include_bytes!("bedrock_obfuscation/vanilla_paths.gz")[..])
		.read_to_string(&mut text)
		.expect("The vanilla path list is valid");

	text.lines().map(str::to_owned).collect()
});

pub(crate) struct BedrockObfuscation {
	renames: HashMap<String, String>,
	rewritten: HashMap<String, Arc<[u8]>>,
	renamed_assets: usize,
	renamed_identifiers: usize,
	renamed_bones: usize,
	unused: HashSet<String>
}

struct Group {
	stem: String,
	files: Vec<(String, String)>
}

fn parse_json(data: &[u8]) -> Option<Value> {
	let data = data.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(data);

	Value::deserialize(&mut serde_json::Deserializer::from_reader(
		StripComments::new(data)
	))
	.ok()
}

fn tokens(text: &str) -> impl Iterator<Item = &str> {
	text.split(|character: char| {
		!(character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '/' | '-'))
	})
	.filter(|token| token.contains('/'))
}

fn visit_strings(value: &Value, visit: &mut impl FnMut(&str, bool)) {
	match value {
		Value::String(text) => visit(text, false),
		Value::Array(items) => items.iter().for_each(|item| visit_strings(item, visit)),
		Value::Object(map) => {
			for (key, item) in map {
				visit(key, true);
				visit_strings(item, visit);
			}
		}
		_ => {}
	}
}

fn rewrite_strings(value: &mut Value, renames: &HashMap<String, String>) -> bool {
	match value {
		Value::String(text) => renames.get(text.as_str()).is_some_and(|new| {
			*text = new.clone();
			true
		}),
		Value::Array(items) => items.iter_mut().fold(false, |changed, item| {
			rewrite_strings(item, renames) | changed
		}),
		Value::Object(map) => map.values_mut().fold(false, |changed, item| {
			rewrite_strings(item, renames) | changed
		}),
		_ => false
	}
}

fn file_extension(path: &str) -> Option<String> {
	path.rsplit_once('.')
		.map(|(_, extension)| extension.to_ascii_lowercase())
}

impl BedrockObfuscation {
	pub(crate) async fn scan<V: VirtualFileSystem>(
		vfs: &V,
		pack_directory: &Path,
		iterator_traversal_options: IteratorTraversalOptions,
		obfuscate: bool,
		remove_unused: bool
	) -> Self {
		let mut used_names = HashSet::new();
		let mut json_to_rename = Vec::new();
		let mut json_files = Vec::new();
		let mut text_files = Vec::new();
		let mut groups: HashMap<String, Group> = HashMap::new();
		let mut texture_set_directories = HashSet::new();

		for pack_file in vfs
			.file_iterator(pack_directory, iterator_traversal_options)
			.flatten()
		{
			let relative_path = pack_file.relative_path.as_str();
			let lowercase_path = relative_path.to_ascii_lowercase();
			let extension = file_extension(&lowercase_path).unwrap_or_default();

			used_names.insert(lowercase_path.clone());

			if extension == "json" {
				json_files.push((relative_path.to_owned(), pack_file.file_path.clone()));

				if RENAMED_FOLDERS
					.iter()
					.any(|folder| lowercase_path.starts_with(folder))
				{
					json_to_rename.push(relative_path.to_owned());
				}

				if lowercase_path.ends_with(".texture_set.json") {
					texture_set_directories.insert(
						lowercase_path
							.rsplit_once('/')
							.map_or(String::new(), |(directory, _)| directory.to_owned())
					);
				}
			} else if TEXT_EXTENSIONS.contains(&extension.as_str()) {
				text_files.push(pack_file.file_path.clone());
			} else if (lowercase_path.starts_with("textures/")
				&& TEXTURE_EXTENSIONS.contains(&extension.as_str()))
				|| (lowercase_path.starts_with("sounds/")
					&& SOUND_EXTENSIONS.contains(&extension.as_str()))
			{
				let stem = lowercase_path[..lowercase_path.len() - extension.len() - 1].to_owned();
				let original_stem = relative_path[..stem.len()].to_owned();

				groups
					.entry(stem)
					.or_insert_with(|| Group {
						stem: original_stem,
						files: Vec::new()
					})
					.files
					.push((relative_path.to_owned(), extension));
			}
		}

		groups.retain(|stem, _| {
			!VANILLA_PATHS.contains(stem)
				&& !texture_set_directories
					.contains(stem.rsplit_once('/').map_or("", |(directory, _)| directory))
		});

		let mut lookup = HashMap::new();
		let mut exact_lookup = HashMap::new();

		for (stem, group) in &groups {
			lookup.insert(stem.clone(), stem.clone());
			exact_lookup.insert(group.stem.clone(), stem.clone());

			for (path, extension) in &group.files {
				lookup.insert(format!("{stem}.{extension}"), stem.clone());
				exact_lookup.insert(path.clone(), stem.clone());
			}
		}

		let mut referenced = HashSet::new();
		let mut ambiguous = HashSet::new();
		let mut parsed = HashMap::new();
		let mut mentions = HashSet::new();
		let mut loose_tokens = HashSet::new();

		let mut check_text = |text: &str, whole_string: bool, is_key: bool| {
			let lowercase = text.to_ascii_lowercase();

			if whole_string {
				if let Some(stem) = exact_lookup.get(text) {
					if is_key {
						ambiguous.insert(stem.clone());
					} else {
						referenced.insert(stem.clone());
					}

					return;
				}

				if let Some(stem) = lookup.get(&lowercase) {
					ambiguous.insert(stem.clone());
					return;
				}
			}

			if !lowercase.contains("textures/") && !lowercase.contains("sounds/") {
				return;
			}

			for token in tokens(&lowercase) {
				if let Some(stem) = lookup.get(token) {
					ambiguous.insert(stem.clone());
				} else if token.ends_with('/') {
					ambiguous.extend(
						groups
							.keys()
							.filter(|stem| stem.starts_with(token))
							.cloned()
					);
				}
			}
		};

		for (relative_path, file_path) in &json_files {
			let Some(data) = read_file(vfs, file_path).await else {
				continue;
			};

			if let Some(value) = parse_json(&data) {
				visit_strings(&value, &mut |text, is_key| check_text(text, true, is_key));
				parsed.insert(relative_path.clone(), value);
			} else {
				let text = String::from_utf8_lossy(&data);

				for token in tokens(&text.to_ascii_lowercase()) {
					check_text(token, false, false);
				}

				identifiers::collect_mentions(&text, &mut mentions);
				bones::collect_tokens(&text, &mut loose_tokens);
			}
		}

		for file_path in &text_files {
			if let Some(data) = read_file(vfs, file_path).await {
				let text = String::from_utf8_lossy(&data);

				check_text(&text, false, false);
				identifiers::collect_mentions(&text, &mut mentions);

				if file_path
					.extension()
					.is_none_or(|extension| !extension.eq_ignore_ascii_case("lang"))
				{
					bones::collect_tokens(&text, &mut loose_tokens);
				}
			}
		}

		let unused: HashSet<String> = groups
			.iter()
			.filter(|(stem, _)| {
				remove_unused && !referenced.contains(*stem) && !ambiguous.contains(*stem)
			})
			.flat_map(|(_, group)| group.files.iter().map(|(path, _)| path.clone()))
			.collect();

		for path in &unused {
			detail!("{path}: left out, no file of the pack names it");
		}

		if !obfuscate {
			return Self {
				renames: HashMap::new(),
				rewritten: HashMap::new(),
				renamed_assets: 0,
				renamed_identifiers: 0,
				renamed_bones: 0,
				unused
			};
		}

		let mut generator = Xoshiro128Plus::seed_from_u64(RandomState::new().hash_one(0_u8));
		let mut identifier_renames = identifiers::plan(parsed.values(), &mentions, &mut generator);
		let bone_renames = bones::plan(parsed.values(), &loose_tokens, &mut generator);
		let bone_renames_len = bone_renames.len();

		identifier_renames.extend(bone_renames);
		let mut random_name = |directory: &str, used_names: &HashSet<String>, extensions: &[&str]| loop {
			let name: String = (0..NAME_LENGTH)
				.map(|_| NAME_ALPHABET[generator.next_u32() as usize % NAME_ALPHABET.len()] as char)
				.collect();

			if extensions
				.iter()
				.all(|extension| !used_names.contains(&format!("{directory}/{name}.{extension}")))
			{
				break name;
			}
		};

		let mut renames = HashMap::new();
		let mut reference_renames = HashMap::new();
		let mut renamed_assets = 0;
		let mut stems: Vec<_> = referenced.difference(&ambiguous).collect();

		stems.sort();

		for stem in stems {
			let group = &groups[stem];
			let directory = group
				.stem
				.rsplit_once('/')
				.map_or("", |(directory, _)| directory);
			let extensions: Vec<&str> = group
				.files
				.iter()
				.map(|(_, extension)| extension.as_str())
				.collect();
			let name = random_name(directory, &used_names, &extensions);
			let new_stem = format!("{directory}/{name}");

			reference_renames.insert(group.stem.clone(), new_stem.clone());

			for (path, extension) in &group.files {
				let new_path = format!("{new_stem}.{extension}");

				used_names.insert(new_path.to_ascii_lowercase());
				detail!("{path}: renamed to {new_path}");
				reference_renames.insert(path.clone(), new_path.clone());
				renames.insert(path.clone(), new_path);
				renamed_assets += 1;
			}
		}

		let mut rewritten = HashMap::new();

		for (relative_path, mut value) in parsed {
			let changed = rewrite_strings(&mut value, &reference_renames);

			if (identifiers::rewrite(&mut value, &identifier_renames) || changed)
				&& let Ok(data) = serde_json::to_vec(&value)
			{
				detail!("{relative_path}: references to renamed files and identifiers are updated");
				rewritten.insert(relative_path, data.into());
			}
		}

		let mut identifier_renames: Vec<_> = identifier_renames.iter().collect();

		identifier_renames.sort();

		for (old, new) in &identifier_renames {
			detail!("{old}: renamed to {new}");
		}

		for path in json_to_rename {
			let directory = path.rsplit_once('/').map_or("", |(directory, _)| directory);
			let name = random_name(directory, &used_names, &["json"]);
			let new_path = format!("{directory}/{name}.json");

			used_names.insert(new_path.to_ascii_lowercase());
			detail!("{path}: renamed to {new_path}");
			renames.insert(path, new_path);
		}

		Self {
			renames,
			rewritten,
			renamed_assets,
			renamed_identifiers: identifier_renames.len() - bone_renames_len,
			renamed_bones: bone_renames_len,
			unused
		}
	}

	pub(crate) fn renamed(&self, relative_path: &str) -> Option<&str> {
		self.renames.get(relative_path).map(String::as_str)
	}

	pub(crate) fn rewritten(&self, relative_path: &str) -> Option<Arc<[u8]>> {
		self.rewritten.get(relative_path).cloned()
	}

	pub(crate) fn is_unused(&self, relative_path: &str) -> bool {
		self.unused.contains(relative_path)
	}

	pub(crate) fn notice(&self) -> Option<String> {
		let mut notices = Vec::new();

		if !self.renames.is_empty() || self.renamed_identifiers + self.renamed_bones > 0 {
			notices.push(format!(
				"{} files are renamed to random names, {} of them textures and sounds, {} identifiers and {} bone names are renamed, and {} JSON files are updated to match. The names are in the debug log",
				self.renames.len(),
				self.renamed_assets,
				self.renamed_identifiers,
				self.renamed_bones,
				self.rewritten.len()
			));
		}

		if !self.unused.is_empty() {
			notices.push(format!(
				"{} textures and sounds are left out, because no file of the pack names them. They are in the debug log",
				self.unused.len()
			));
		}

		(!notices.is_empty()).then(|| notices.join(". "))
	}
}
