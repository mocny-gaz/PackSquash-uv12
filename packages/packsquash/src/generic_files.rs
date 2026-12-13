use std::io::Cursor;
use std::time::Duration;

use oxipng::{Options, StripChunks};
use serde::de::IgnoredAny;

#[cfg(test)]
mod tests;

const MAX_PNG_SIZE: usize = 16 * 1024 * 1024;

fn minify_json(data: &[u8]) -> Option<Vec<u8>> {
	serde_json::from_reader::<_, IgnoredAny>(Cursor::new(data)).ok()?;

	let mut minified = Vec::with_capacity(data.len());
	let mut in_string = false;
	let mut escaped = false;

	for &byte in data {
		if in_string {
			minified.push(byte);

			if escaped {
				escaped = false;
			} else if byte == b'\\' {
				escaped = true;
			} else if byte == b'"' {
				in_string = false;
			}
		} else if byte == b'"' {
			in_string = true;
			minified.push(byte);
		} else if !matches!(byte, b' ' | b'\t' | b'\n' | b'\r') {
			minified.push(byte);
		}
	}

	(minified.len() < data.len()).then_some(minified)
}

fn optimize_png(data: &[u8]) -> Option<Vec<u8>> {
	if data.len() > MAX_PNG_SIZE {
		return None;
	}

	let mut options = Options::from_preset(2);
	options.strip = StripChunks::None;
	options.timeout = Some(Duration::from_secs(20));

	let optimized = oxipng::optimize_from_memory(data, &options).ok()?;

	(optimized.len() < data.len()).then_some(optimized)
}

pub(crate) fn can_optimize(relative_path: &str) -> bool {
	let relative_path = relative_path.to_ascii_lowercase();

	relative_path.ends_with(".json")
		|| relative_path.ends_with(".mcmeta")
		|| relative_path.ends_with(".png")
}

/// Optimizes the data of a file that PackSquash does not know, but that was kept, with
/// optimizations that do not depend on what the file is for. JSON files lose their insignificant
/// white space, with every number and string left as it is, and PNG files are recompressed
/// without losing any pixel or chunk. Returns `None` if the file is not one of those, it is
/// not valid, or it would not get smaller.
pub(crate) fn optimize(relative_path: &str, data: &[u8]) -> Option<Vec<u8>> {
	let relative_path = relative_path.to_ascii_lowercase();

	if relative_path.ends_with(".json") || relative_path.ends_with(".mcmeta") {
		minify_json(data)
	} else if relative_path.ends_with(".png") {
		optimize_png(data)
	} else {
		None
	}
}
