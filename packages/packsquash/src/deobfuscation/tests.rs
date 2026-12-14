use std::io::{Cursor, Read, Write};

use flate2::Compression;
use flate2::write::ZlibEncoder;
use tempfile::tempdir;
use zip::write::SimpleFileOptions;

use super::lenient_zip::LenientZip;
use super::*;

fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
	let mut png = Vec::new();

	write_png_chunk(&mut png, *kind, data);

	png
}

pub(crate) fn test_png() -> Vec<u8> {
	let mut raw = Vec::new();

	for row in 0..24_u8 {
		raw.push(0);
		raw.extend((0..24_u8).flat_map(|column| [row * 9, column * 7, row ^ column, 255]));
	}

	let mut encoder = ZlibEncoder::new(Vec::new(), Compression::best());
	encoder.write_all(&raw).unwrap();

	let mut header = Vec::new();
	header.extend(24_u32.to_be_bytes());
	header.extend(24_u32.to_be_bytes());
	header.extend([8, 6, 0, 0, 0]);

	let mut png = PNG_SIGNATURE.to_vec();
	png.extend(chunk(b"IHDR", &header));
	png.extend(chunk(b"IDAT", &encoder.finish().unwrap()));
	png.extend(chunk(b"IEND", &[]));

	png
}

pub(crate) fn xor_png_checksums(png: &[u8]) -> Vec<u8> {
	let mut obfuscated = png.to_vec();
	let mut position = 8;

	while position < obfuscated.len() {
		let length =
			u32::from_be_bytes(obfuscated[position..position + 4].try_into().unwrap()) as usize;
		let crc_position = position + 8 + length;

		if obfuscated[position + 4..position + 8] == *b"IDAT" {
			for (byte, key) in obfuscated[crc_position - 4..crc_position]
				.iter_mut()
				.zip([0x12, 0x34, 0x56, 0x78])
			{
				*byte ^= key;
			}
		}

		for (byte, key) in obfuscated[crc_position..crc_position + 4]
			.iter_mut()
			.zip([0xde, 0xad, 0xbe, 0xef])
		{
			*byte ^= key;
		}

		position = crc_position + 4;
	}

	obfuscated
}

#[test]
fn png_files_with_obfuscated_or_missing_checksums_are_repaired() {
	let png = test_png();

	assert!(fix_png(&png).is_none());

	let obfuscated = xor_png_checksums(&png);
	assert_ne!(obfuscated, png);
	assert_eq!(fix_png(&obfuscated).unwrap(), png);

	let (chunks, _) = png_chunks(&png).unwrap();
	let idat = chunks
		.iter()
		.find(|chunk| chunk.kind == *b"IDAT")
		.unwrap()
		.data;
	let mut without_adler = PNG_SIGNATURE.to_vec();
	without_adler.extend(chunk(b"IHDR", chunks[0].data));
	without_adler.extend(chunk(b"IDAT", &idat[..idat.len() - 4]));
	without_adler.extend(chunk(b"IEND", &[]));
	assert_eq!(fix_png(&without_adler).unwrap(), png);

	let mut with_junk = png.clone();
	with_junk.extend(b"junk after the end");
	assert_eq!(fix_png(&with_junk).unwrap(), png);

	let mut split = PNG_SIGNATURE.to_vec();
	split.extend(chunk(b"IHDR", chunks[0].data));
	split.extend(chunk(b"IDAT", &idat[..10]));
	split.extend(chunk(b"IDAT", &idat[10..]));
	split.extend(chunk(b"IEND", &[0; 0]));
	assert!(fix_png(&split).is_none());
	let mut zeroed_crcs = split.clone();
	let mut position = 8;
	while position < zeroed_crcs.len() {
		let length =
			u32::from_be_bytes(zeroed_crcs[position..position + 4].try_into().unwrap()) as usize;

		zeroed_crcs[position + 8 + length..position + 12 + length].fill(0);
		position += 12 + length;
	}
	assert_eq!(fix_png(&zeroed_crcs).unwrap(), png);

	assert!(fix_png(b"not a png at all, not even close to it").is_none());
	assert!(fix_png(&png[..40]).is_none());
}

fn ogg_page(serial: u32, granule: i64, kind: u8, sequence: u32, body: &[u8]) -> Vec<u8> {
	let mut page = b"OggS\0".to_vec();
	let mut lacing = vec![255; body.len() / 255];

	lacing.push((body.len() % 255) as u8);
	page.push(kind);
	page.extend(granule.to_le_bytes());
	page.extend(serial.to_le_bytes());
	page.extend(sequence.to_le_bytes());
	page.extend([0; 4]);
	page.push(lacing.len() as u8);
	page.extend(lacing);
	page.extend(body);

	let crc = ogg_crc(&page);
	page[22..26].copy_from_slice(&crc.to_le_bytes());

	page
}

fn identification_header(bitrates: [i32; 3]) -> Vec<u8> {
	let mut header = b"\x01vorbis".to_vec();

	header.extend(0_u32.to_le_bytes());
	header.push(2);
	header.extend(44100_u32.to_le_bytes());
	header.extend(bitrates.into_iter().flat_map(i32::to_le_bytes));
	header.extend([0xb8, 1]);

	header
}

#[test]
fn ogg_files_with_obfuscated_serials_granules_and_checksums_are_repaired() {
	let pages = |serials: [u32; 3], granules: [i64; 3], bitrates: [i32; 3]| {
		[
			ogg_page(
				serials[0],
				granules[0],
				2,
				0,
				&identification_header(bitrates)
			),
			ogg_page(serials[1], granules[1], 0, 1, &[7; 300]),
			ogg_page(serials[2], granules[2], 4, 2, &[9; 40])
		]
		.concat()
	};
	let original = pages([77; 3], [0, 4096, 8192], [0; 3]);
	let obfuscated = pages(
		[78, 77, 77],
		[i64::MIN, i64::MIN + 4096, i64::MIN + 8192],
		[-1; 3]
	);

	assert!(fix_ogg(&original).is_none());
	assert_ne!(obfuscated, original);
	assert_eq!(fix_ogg(&obfuscated).unwrap(), original);

	let mut bad_checksum = original.clone();
	bad_checksum[22] ^= 0xff;
	assert_eq!(fix_ogg(&bad_checksum).unwrap(), original);

	assert!(fix_ogg(b"RIFF....WAVE").is_none());
	assert!(fix_ogg(b"").is_none());
}

fn test_zip() -> (Vec<u8>, Vec<(&'static str, Vec<u8>)>) {
	let files = vec![
		("pack.mcmeta", br#"{"pack":{"pack_format":34}}"#.to_vec()),
		("assets/minecraft/a.txt", b"stored data ".repeat(40)),
		("assets/minecraft/b.txt", b"deflated data ".repeat(400))
	];
	let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));

	for (index, (name, data)) in files.iter().enumerate() {
		zip.start_file(
			*name,
			SimpleFileOptions::default().compression_method(if index == 1 {
				zip::CompressionMethod::Stored
			} else {
				zip::CompressionMethod::Deflated
			})
		)
		.unwrap();
		zip.write_all(data).unwrap();
	}

	(zip.finish().unwrap().into_inner(), files)
}

fn read_entries(path: &std::path::Path) -> Vec<(String, Vec<u8>)> {
	let mut zip = LenientZip::open(path).unwrap();

	(0..zip.entries().len())
		.map(|index| {
			let name = zip.entries()[index].name.clone();
			let mut data = Vec::new();

			zip.reader(index).unwrap().read_to_end(&mut data).unwrap();

			(name, data)
		})
		.collect()
}

#[test]
fn zip_files_are_read_like_minecraft_does() {
	let directory = tempdir().unwrap();
	let (zip, files) = test_zip();
	let expected: Vec<_> = files
		.iter()
		.map(|(name, data)| ((*name).to_owned(), data.clone()))
		.collect();
	let path = directory.path().join("clean.zip");

	std::fs::write(&path, &zip).unwrap();
	assert!(
		!LenientZip::open(&path)
			.unwrap()
			.has_inconsistent_local_headers()
	);
	assert_eq!(read_entries(&path), expected);

	let mut obfuscated = zip.clone();
	let mut position = 0;

	while let Some(offset) = obfuscated[position..]
		.windows(4)
		.position(|window| window == b"PK\x03\x04")
	{
		let header = position + offset;

		obfuscated[header + 14..header + 18].copy_from_slice(&[0xde, 0xad, 0xbe, 0xef]);
		obfuscated[header + 18] = obfuscated[header + 18].wrapping_add(3);
		obfuscated[header + 22] = obfuscated[header + 22].wrapping_add(5);
		obfuscated[header + 30].make_ascii_uppercase();
		position = header + 4;
	}

	let path = directory.path().join("obfuscated.zip");
	std::fs::write(&path, &obfuscated).unwrap();
	assert!(
		LenientZip::open(&path)
			.unwrap()
			.has_inconsistent_local_headers()
	);
	assert_eq!(read_entries(&path), expected);

	let prefixed = [b"PK\x05\x06junk".as_slice(), &zip].concat();
	let path = directory.path().join("prefixed.zip");
	std::fs::write(&path, &prefixed).unwrap();
	assert_eq!(read_entries(&path), expected);

	let path = directory.path().join("broken.zip");
	std::fs::write(&path, &zip[..zip.len() / 2]).unwrap();
	assert!(LenientZip::open(&path).is_err());
}
