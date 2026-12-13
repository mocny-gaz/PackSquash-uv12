use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

use super::*;

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
	let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
	let mut hasher = crc32fast::Hasher::new();

	chunk.extend_from_slice(kind);
	chunk.extend_from_slice(data);
	hasher.update(kind);
	hasher.update(data);
	chunk.extend_from_slice(&hasher.finalize().to_be_bytes());

	chunk
}

fn unoptimized_png() -> Vec<u8> {
	let mut raw = Vec::new();

	for _ in 0..32 {
		raw.push(0);
		raw.extend([10, 20, 30, 255].repeat(32));
	}

	let mut encoder = ZlibEncoder::new(Vec::new(), Compression::none());
	encoder.write_all(&raw).unwrap();

	let mut header = Vec::new();
	header.extend(32_u32.to_be_bytes());
	header.extend(32_u32.to_be_bytes());
	header.extend([8, 6, 0, 0, 0]);

	let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
	png.extend(chunk(b"IHDR", &header));
	png.extend(chunk(b"tEXt", b"Comment\0kept"));
	png.extend(chunk(b"IDAT", &encoder.finish().unwrap()));
	png.extend(chunk(b"IEND", &[]));

	png
}

#[test]
fn json_loses_only_insignificant_white_space() {
	let json = b"{\n\t\"a b\": [1.0, 1e3, 18446744073709551616, \"x  \\\" y\"],\r\n  \"c\": { }\n}\n";

	assert_eq!(
		optimize("assets/mod/data.JSON", json).unwrap(),
		br#"{"a b":[1.0,1e3,18446744073709551616,"x  \" y"],"c":{}}"#
	);
}

#[test]
fn json_that_is_invalid_or_already_minified_is_left_alone() {
	assert!(optimize("a.json", b"{ \"a\": 1, }").is_none());
	assert!(optimize("a.json", b"{ // comment\n}").is_none());
	assert!(optimize("a.json", b"\xEF\xBB\xBF{ }").is_none());
	assert!(optimize("a.json", br#"{"a":1}"#).is_none());
	assert!(optimize("a.txt", b"{ }").is_none());
}

#[test]
fn png_files_are_recompressed_without_losing_chunks() {
	let png = unoptimized_png();
	let optimized = optimize("assets/mod/a.png", &png).unwrap();

	assert!(optimized.len() < png.len());
	assert!(optimized.windows(7).any(|window| window == b"Comment"));
	assert!(optimize("assets/mod/a.png", &optimized).is_none());
	assert!(optimize("assets/mod/a.png", b"not a png").is_none());
}
