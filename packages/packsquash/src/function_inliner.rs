use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, LazyLock};

use regex::Regex;

use crate::debug_log::detail;
use crate::vfs::{IteratorTraversalOptions, VirtualFileSystem, read_file};

#[cfg(test)]
mod tests;

const SKIP_REASON: &str = "Function inlined into the commands that call it";

static FUNCTION_PATH: LazyLock<Regex> =
	LazyLock::new(|| Regex::new(r"^data/([^/]+)/functions?/(.+)\.mcfunction$").unwrap());
static CALL: LazyLock<Regex> = LazyLock::new(|| {
	Regex::new(r"^(?P<head>(?:execute\s.*\srun\s+)?)function\s+(?P<id>[a-z0-9_.-]+:[a-z0-9_./-]+)$")
		.unwrap()
});

pub(crate) struct FunctionInliner {
	skipped: HashSet<String>,
	rewritten: HashMap<String, Arc<[u8]>>,
	notices: Vec<String>
}

struct FunctionText {
	path: String,
	id: String,
	text: String,
	opaque: bool
}

fn call(line: &str) -> Option<(String, String)> {
	let captures = CALL.captures(line.trim())?;
	let head = &captures["head"];

	(!head.split_whitespace().any(|word| word == "store"))
		.then(|| (head.to_owned(), captures["id"].to_owned()))
}

impl FunctionInliner {
	pub(crate) async fn scan<V: VirtualFileSystem>(
		vfs: &V,
		pack_directory: &Path,
		iterator_traversal_options: IteratorTraversalOptions
	) -> Self {
		let mut functions = Vec::new();
		let mut other_texts = Vec::new();

		for pack_file in vfs
			.file_iterator(pack_directory, iterator_traversal_options)
			.flatten()
		{
			let relative_path = pack_file.relative_path.as_str();

			if let Some(captures) = FUNCTION_PATH.captures(relative_path) {
				let id = format!("{}:{}", &captures[1], &captures[2]);

				if let Some(data) = read_file(vfs, &pack_file.file_path).await {
					let text = String::from_utf8_lossy(&data);
					let text = text.trim_start_matches('\u{feff}').to_owned();

					functions.push(FunctionText {
						path: relative_path.to_owned(),
						id,
						opaque: text.lines().any(|line| line.trim_end().ends_with('\\')),
						text
					});
				}
			} else if relative_path.ends_with(".json") || relative_path.ends_with(".mcmeta") {
				if let Some(data) = read_file(vfs, &pack_file.file_path).await {
					other_texts.push(String::from_utf8_lossy(&data).into_owned());
				}
			}
		}

		let mut commands = HashMap::<&str, String>::new();

		for function in &functions {
			let mut lines = function
				.text
				.lines()
				.map(str::trim)
				.filter(|line| !line.is_empty() && !line.starts_with('#'));

			if let (Some(command), None) = (lines.next(), lines.next())
				&& !function.opaque
				&& !function.id.starts_with("minecraft:")
				&& !command.starts_with(['$', '/'])
				&& !command.contains("$(")
				&& !command.split_whitespace().any(|word| word == "return")
			{
				commands.insert(&function.id, command.to_owned());
			}
		}

		let mut mentions = HashMap::<&str, usize>::new();
		let mut calls = HashMap::<&str, usize>::new();

		for id in commands.keys() {
			let count = functions
				.iter()
				.map(|function| function.text.as_str())
				.chain(other_texts.iter().map(String::as_str))
				.map(|text| text.matches(id).count())
				.sum();

			mentions.insert(id, count);
		}

		for function in functions.iter().filter(|function| !function.opaque) {
			for line in function.text.lines() {
				if let Some((_, id)) = call(line)
					&& let Some((id, _)) = commands.get_key_value(id.as_str())
				{
					*calls.entry(id).or_default() += 1;
				}
			}
		}

		let mut inlinable: HashSet<&str> = commands
			.keys()
			.copied()
			.filter(|id| calls.get(id).is_some_and(|calls| calls == &mentions[id]))
			.collect();
		let candidates = inlinable.clone();

		for id in &candidates {
			if candidates.iter().any(|other| commands[id].contains(other)) {
				inlinable.remove(id);
			}
		}

		let mut skipped = HashSet::new();
		let mut rewritten = HashMap::new();
		let mut inlined_calls = 0_usize;

		for function in &functions {
			if inlinable.contains(function.id.as_str()) {
				detail!(
					"Function {}: inlined into its callers as `{}`",
					function.id,
					commands[function.id.as_str()]
				);
				skipped.insert(function.path.clone());
			} else if !function.opaque {
				let mut changed = false;
				let lines: Vec<String> = function
					.text
					.lines()
					.map(|line| match call(line) {
						Some((head, id)) if inlinable.contains(id.as_str()) => {
							changed = true;
							inlined_calls += 1;
							format!("{head}{}", commands[id.as_str()])
						}
						_ => line.to_owned()
					})
					.collect();

				if changed {
					rewritten.insert(function.path.clone(), lines.join("\n").into_bytes().into());
				}
			}
		}

		let notices = if skipped.is_empty() {
			Vec::new()
		} else {
			vec![format!(
				"Function inlining: {} functions were inlined into {inlined_calls} calls",
				skipped.len()
			)]
		};

		Self {
			skipped,
			rewritten,
			notices
		}
	}

	pub(crate) fn skip_reason(&self, relative_path: &str) -> Option<&'static str> {
		self.skipped.contains(relative_path).then_some(SKIP_REASON)
	}

	pub(crate) fn rewritten(&self, relative_path: &str) -> Option<Arc<[u8]>> {
		self.rewritten.get(relative_path).cloned()
	}

	pub(crate) fn notices(&self) -> &[String] {
		&self.notices
	}
}
