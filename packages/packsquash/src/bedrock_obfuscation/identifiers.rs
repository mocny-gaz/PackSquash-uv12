use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::sync::LazyLock;

use flate2::read::GzDecoder;
use rand_xoshiro::Xoshiro128Plus;
use rand_xoshiro::rand_core::Rng;
use serde_json::Value;

use super::{NAME_ALPHABET, NAME_LENGTH, visit_strings};

const PREFIXES: [&str; 4] = [
	"animation.",
	"controller.animation.",
	"controller.render.",
	"geometry."
];

static VANILLA_IDENTIFIERS: LazyLock<HashSet<String>> = LazyLock::new(|| {
	let mut text = String::new();

	GzDecoder::new(&include_bytes!("vanilla_identifiers.gz")[..])
		.read_to_string(&mut text)
		.expect("The vanilla identifier list is valid");

	text.lines().map(str::to_owned).collect()
});

fn tokens(text: &str) -> impl Iterator<Item = &str> {
	text.split(|character: char| {
		!(character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-'))
	})
	.map(|token| token.trim_end_matches('.'))
}

pub(super) fn collect_mentions(text: &str, mentions: &mut HashSet<String>) {
	let lowercase = text.to_ascii_lowercase();

	mentions.extend(
		tokens(&lowercase)
			.filter(|token| PREFIXES.iter().any(|prefix| token.starts_with(prefix)))
			.map(str::to_owned)
	);
}

fn collect_definitions(value: &Value, definitions: &mut HashSet<String>) {
	let Some(root) = value.as_object() else {
		return;
	};
	let mut define = |text: &str| {
		for part in text.split(':') {
			if PREFIXES.iter().any(|prefix| part.starts_with(prefix)) {
				definitions.insert(part.to_owned());
			}
		}
	};

	for key in ["animations", "animation_controllers", "render_controllers"] {
		if let Some(entries) = root.get(key).and_then(Value::as_object) {
			entries.keys().for_each(|name| define(name));
		}
	}

	root.keys()
		.filter(|key| key.starts_with("geometry."))
		.for_each(|key| define(key));

	if let Some(geometries) = root.get("minecraft:geometry").and_then(Value::as_array) {
		for geometry in geometries {
			if let Some(identifier) = geometry
				.pointer("/description/identifier")
				.and_then(Value::as_str)
			{
				define(identifier);
			}
		}
	}
}

pub(super) fn plan<'a>(
	values: impl Iterator<Item = &'a Value> + Clone,
	mentions: &HashSet<String>,
	generator: &mut Xoshiro128Plus
) -> HashMap<String, String> {
	let mut definitions = HashSet::new();

	for value in values.clone() {
		collect_definitions(value, &mut definitions);
	}

	definitions.retain(|identifier| !VANILLA_IDENTIFIERS.contains(identifier));

	let mut lowercase: HashMap<String, Vec<String>> = HashMap::new();

	for identifier in &definitions {
		lowercase
			.entry(identifier.to_ascii_lowercase())
			.or_default()
			.push(identifier.clone());
	}

	let mut ambiguous: HashSet<String> = HashSet::new();

	for identifiers in lowercase
		.values()
		.filter(|identifiers| identifiers.len() > 1)
	{
		ambiguous.extend(identifiers.iter().cloned());
	}

	for token in mentions {
		if let Some(identifiers) = lowercase.get(token) {
			ambiguous.extend(identifiers.iter().cloned());
		}
	}

	let mut check = |text: &str| {
		if definitions.contains(text) {
			return;
		}

		let parts: Vec<&str> = if text.starts_with("geometry.") && text.contains(':') {
			text.split(':').collect()
		} else {
			vec![text]
		};

		for part in parts {
			if definitions.contains(part) {
				continue;
			}

			for token in tokens(part) {
				if let Some(identifiers) = lowercase.get(&token.to_ascii_lowercase()) {
					ambiguous.extend(identifiers.iter().cloned());
				}
			}
		}
	};

	for value in values {
		visit_strings(value, &mut |text, _| check(text));
	}

	let mut identifiers: Vec<_> = definitions.difference(&ambiguous).collect();
	let mut used: HashSet<String> = definitions.clone();
	let mut renames = HashMap::new();

	identifiers.sort();

	for identifier in identifiers {
		let prefix = PREFIXES
			.iter()
			.find(|prefix| identifier.starts_with(*prefix))
			.copied()
			.unwrap_or_default();

		let renamed = loop {
			let name: String = (0..NAME_LENGTH)
				.map(|_| NAME_ALPHABET[generator.next_u32() as usize % NAME_ALPHABET.len()] as char)
				.collect();
			let renamed = format!("{prefix}{name}");

			if used.insert(renamed.clone()) {
				break renamed;
			}
		};

		renames.insert(identifier.clone(), renamed);
	}

	renames
}

fn renamed(text: &str, renames: &HashMap<String, String>) -> Option<String> {
	if let Some(new) = renames.get(text) {
		return Some(new.clone());
	}

	if text.starts_with("geometry.") && text.contains(':') {
		let joined = text
			.split(':')
			.map(|part| renames.get(part).map_or(part, String::as_str))
			.collect::<Vec<_>>()
			.join(":");

		return (joined != text).then_some(joined);
	}

	None
}

pub(super) fn rewrite(value: &mut Value, renames: &HashMap<String, String>) -> bool {
	let mut changed = false;
	let mut pending = vec![value];

	while let Some(value) = pending.pop() {
		match value {
			Value::String(text) => {
				if let Some(new) = renamed(text, renames) {
					*text = new;
					changed = true;
				}
			}
			Value::Array(items) => pending.extend(items.iter_mut()),
			Value::Object(map) => {
				if map.keys().any(|key| renamed(key, renames).is_some()) {
					*map = std::mem::take(map)
						.into_iter()
						.map(|(key, item)| (renamed(&key, renames).unwrap_or(key), item))
						.collect();
					changed = true;
				}

				pending.extend(map.values_mut());
			}
			_ => {}
		}
	}

	changed
}
