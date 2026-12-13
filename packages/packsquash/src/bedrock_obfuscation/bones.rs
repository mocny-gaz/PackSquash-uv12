use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::GzDecoder;
use rand_xoshiro::Xoshiro128Plus;
use rand_xoshiro::rand_core::Rng;
use serde_json::Value;

use super::{NAME_ALPHABET, NAME_LENGTH, visit_strings};

static VANILLA_BONES: LazyLock<HashSet<String>> = LazyLock::new(|| {
	let mut text = String::new();

	GzDecoder::new(&include_bytes!("vanilla_bones.gz")[..])
		.read_to_string(&mut text)
		.expect("The vanilla bone list is valid");

	text.lines().map(str::to_owned).collect()
});

fn tokens(text: &str) -> impl Iterator<Item = &str> {
	text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
		.filter(|token| !token.is_empty())
}

pub(super) fn collect_tokens(text: &str, collected: &mut HashSet<String>) {
	collected.extend(tokens(&text.to_ascii_lowercase()).map(str::to_owned));
}

fn geometry_bones(value: &Value) -> impl Iterator<Item = &Value> {
	let root = value.as_object();
	let old_format = root
		.into_iter()
		.flatten()
		.filter(|(key, _)| key.starts_with("geometry."))
		.map(|(_, geometry)| geometry);
	let new_format = root
		.and_then(|root| root.get("minecraft:geometry"))
		.and_then(Value::as_array)
		.into_iter()
		.flatten();

	old_format
		.chain(new_format)
		.filter_map(|geometry| geometry.get("bones")?.as_array())
		.flatten()
}

fn animation_bones(value: &Value) -> impl Iterator<Item = &String> {
	value
		.get("animations")
		.and_then(Value::as_object)
		.into_iter()
		.flat_map(|animations| animations.values())
		.filter_map(|animation| animation.get("bones")?.as_object())
		.flat_map(|bones| bones.keys())
}

fn matches_pattern(pattern: &str, text: &str) -> bool {
	match pattern.split_once('*') {
		None => pattern == text,
		Some((start, rest)) => {
			text.starts_with(start)
				&& (0..=text.len() - start.len())
					.any(|skip| matches_pattern(rest, &text[start.len() + skip..]))
		}
	}
}

pub(super) fn plan<'a>(
	values: impl Iterator<Item = &'a Value> + Clone,
	loose_tokens: &HashSet<String>,
	generator: &mut Xoshiro128Plus
) -> HashMap<String, String> {
	let mut definitions = HashSet::new();
	let mut allowed: HashMap<&str, usize> = HashMap::new();

	for value in values.clone() {
		for bone in geometry_bones(value) {
			if let Some(name) = bone.get("name").and_then(Value::as_str)
				&& !name.is_empty()
				&& name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
			{
				definitions.insert(name.to_owned());
			}

			for text in ["name", "parent"] {
				if let Some(name) = bone.get(text).and_then(Value::as_str) {
					*allowed.entry(name).or_default() += 1;
				}
			}
		}

		for name in animation_bones(value) {
			*allowed.entry(name).or_default() += 1;
		}
	}

	definitions.retain(|name| !VANILLA_BONES.contains(&name.to_ascii_lowercase()));

	let mut lowercase: HashMap<String, Vec<&String>> = HashMap::new();

	for name in &definitions {
		lowercase
			.entry(name.to_ascii_lowercase())
			.or_default()
			.push(name);
	}

	let mut ambiguous: HashSet<String> = HashSet::new();

	for names in lowercase.values().filter(|names| names.len() > 1) {
		ambiguous.extend(names.iter().map(|name| (*name).clone()));
	}

	for token in loose_tokens {
		if let Some(names) = lowercase.get(token) {
			ambiguous.extend(names.iter().map(|name| (*name).clone()));
		}
	}

	let mut total: HashMap<String, usize> = HashMap::new();

	for value in values {
		visit_strings(value, &mut |text, _| {
			if definitions.contains(text) {
				*total.entry(text.to_owned()).or_default() += 1;

				return;
			}

			for token in tokens(text) {
				if let Some(names) = lowercase.get(&token.to_ascii_lowercase()) {
					ambiguous.extend(names.iter().map(|name| (*name).clone()));
				}
			}

			if text.len() > 1 && text.contains('*') {
				let pattern = text.to_ascii_lowercase();

				for (name, names) in &lowercase {
					if matches_pattern(&pattern, name) {
						ambiguous.extend(names.iter().map(|name| (*name).clone()));
					}
				}
			}
		});
	}

	let mut names: Vec<_> = definitions
		.iter()
		.filter(|name| !ambiguous.contains(*name) && total.get(*name) == allowed.get(name.as_str()))
		.collect();
	let mut used: HashSet<String> = definitions
		.iter()
		.map(|name| name.to_ascii_lowercase())
		.collect();
	let mut renames = HashMap::new();

	names.sort();

	for name in names {
		let renamed = loop {
			let renamed: String = (0..NAME_LENGTH)
				.map(|_| NAME_ALPHABET[generator.next_u32() as usize % NAME_ALPHABET.len()] as char)
				.collect();

			if !VANILLA_BONES.contains(&renamed) && used.insert(renamed.clone()) {
				break renamed;
			}
		};

		renames.insert(name.clone(), renamed);
	}

	renames
}
