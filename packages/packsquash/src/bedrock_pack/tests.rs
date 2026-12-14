use std::fs;
use std::path::Path;

use flate2::Compression;
use serde_json::json;
use spng::{ContextFlags, DecodeFlags, Format};

use super::*;
use crate::config::{
	CustomFileOptions, FileOptions, GlobalOptions, SquashOptions, ZipSpecConformanceLevel
};
use crate::mcchanges::ZipArchive;
use crate::mcchanges::tests::{png, temp_dir, write_file};
use crate::vfs::os_fs::OsFilesystem;
use crate::{PackSquasher, PackSquasherError, PackSquasherStatus};

const UUID_A: &str = "5c3a7b52-8a8e-4a43-9b6b-1b7a2c1d0e11";
const UUID_B: &str = "0f1d5a2e-3c4b-4d5e-8f60-7a8b9c0d1e2f";

const MANIFEST: &str = r#"{
	// Comments are accepted by the game
	"format_version": 2,
	"header": {
		"name": "Test pack",
		"description": "A test pack",
		"uuid": "5c3a7b52-8a8e-4a43-9b6b-1b7a2c1d0e11",
		"version": [1, 0, 0],
		"min_engine_version": [1, 21, 0]
	},
	"modules": [
		{
			"type": "resources",
			"uuid": "0f1d5a2e-3c4b-4d5e-8f60-7a8b9c0d1e2f",
			"version": [1, 0, 0]
		}
	]
}"#;

fn valid_manifest() -> serde_json::Value {
	json!({
		"format_version": 2,
		"header": {
			"name": "Test pack",
			"uuid": UUID_A,
			"version": [1, 0, 0],
			"min_engine_version": [1, 21, 0]
		},
		"modules": [{"type": "resources", "uuid": UUID_B, "version": [1, 0, 0]}]
	})
}

fn rgba_pixels(png: &[u8]) -> Vec<u8> {
	let mut reader = spng::Decoder::new(png)
		.with_decode_flags(DecodeFlags::TRANSPARENCY)
		.with_context_flags(ContextFlags::IGNORE_ADLER32)
		.with_output_format(Format::Rgba8)
		.read_info()
		.unwrap();
	let mut pixels = vec![0; reader.output_buffer_size()];
	reader.next_frame(&mut pixels).unwrap();
	pixels
}

#[test]
fn valid_manifests_are_accepted() {
	assert_eq!(
		validate_manifest_value(&valid_manifest()).unwrap(),
		Vec::<String>::new()
	);

	// Semantic version strings are allowed in manifests with format version 2
	let mut manifest = valid_manifest();
	manifest["header"]["version"] = json!("1.2.3-beta+build");
	manifest["modules"][0]["version"] = json!("2.0.0");
	assert!(validate_manifest_value(&manifest).unwrap().is_empty());

	// Dependencies and extra keys are not a concern
	manifest["dependencies"] = json!([{"uuid": UUID_B, "version": [1, 0, 0]}]);
	manifest["metadata"] = json!({"authors": ["Someone"]});
	assert!(validate_manifest_value(&manifest).unwrap().is_empty());
}

#[test]
fn suspicious_manifests_get_warnings() {
	let mut manifest = valid_manifest();
	manifest["header"]
		.as_object_mut()
		.unwrap()
		.remove("min_engine_version");
	assert_eq!(validate_manifest_value(&manifest).unwrap().len(), 1);

	let mut manifest = valid_manifest();
	manifest["modules"][0]["type"] = json!("data");
	assert_eq!(validate_manifest_value(&manifest).unwrap().len(), 1);

	let mut manifest = valid_manifest();
	manifest["format_version"] = json!(3);
	assert_eq!(validate_manifest_value(&manifest).unwrap().len(), 1);
}

#[test]
fn invalid_manifests_are_rejected() {
	type Mutation = (&'static str, fn(&mut serde_json::Value));
	let mutations: [Mutation; 13] = [
		("not an object", |m| *m = json!([])),
		("missing format version", |m| {
			m.as_object_mut().unwrap().remove("format_version");
		}),
		("textual format version", |m| {
			m["format_version"] = json!("2")
		}),
		("missing header", |m| {
			m.as_object_mut().unwrap().remove("header");
		}),
		("bad header UUID", |m| {
			m["header"]["uuid"] = json!("not-a-uuid")
		}),
		("missing name", |m| {
			m["header"].as_object_mut().unwrap().remove("name");
		}),
		("empty name", |m| m["header"]["name"] = json!("")),
		("short version", |m| m["header"]["version"] = json!([1, 0])),
		("negative version", |m| {
			m["header"]["version"] = json!([1, -1, 0])
		}),
		("no modules", |m| m["modules"] = json!([])),
		("module UUID equals header UUID", |m| {
			m["modules"][0]["uuid"] = json!(UUID_A)
		}),
		("module without type", |m| {
			m["modules"][0].as_object_mut().unwrap().remove("type");
		}),
		("bad min engine version", |m| {
			m["header"]["min_engine_version"] = json!("new")
		})
	];

	for (name, mutate) in mutations {
		let mut manifest = valid_manifest();
		mutate(&mut manifest);

		assert!(
			matches!(
				validate_manifest_value(&manifest),
				Err(BedrockManifestError::InvalidManifest(_))
			),
			"{name}"
		);
	}

	// Semantic version strings are only for format version 2
	let mut manifest = valid_manifest();
	manifest["format_version"] = json!(1);
	manifest["header"]["version"] = json!("1.0.0");
	assert!(validate_manifest_value(&manifest).is_err());

	// Repeated module UUIDs
	let mut manifest = valid_manifest();
	manifest["modules"] = json!([
		{"type": "resources", "uuid": UUID_B, "version": [1, 0, 0]},
		{"type": "data", "uuid": UUID_B.to_uppercase(), "version": [1, 0, 0]}
	]);
	assert!(validate_manifest_value(&manifest).is_err());
}

#[test]
fn files_are_classified_for_bedrock() {
	for (path, skip_pack_icon, expected) in [
		("manifest.json", false, BedrockFileKind::Passthrough),
		("contents.json", false, BedrockFileKind::Passthrough),
		("pack_icon.png", false, BedrockFileKind::Texture),
		("bug_pack_icon.png", false, BedrockFileKind::Texture),
		("pack_icon.png", true, BedrockFileKind::ExcludedPackIcon),
		("blocks.json", false, BedrockFileKind::Json),
		("sounds.json", false, BedrockFileKind::Json),
		("biomes_client.json", false, BedrockFileKind::Json),
		("README.txt", false, BedrockFileKind::Unknown),
		("packsquash.toml", false, BedrockFileKind::Unknown),
		("textures/blocks/stone.png", false, BedrockFileKind::Texture),
		("textures/blocks/STONE.PNG", false, BedrockFileKind::Texture),
		(
			"textures/blocks/stone.tga",
			false,
			BedrockFileKind::Passthrough
		),
		(
			"textures/terrain_texture.json",
			false,
			BedrockFileKind::Json
		),
		("models/entity/cow.geo.json", false, BedrockFileKind::Json),
		("sounds/mob/cow.ogg", false, BedrockFileKind::OggAudio),
		("sounds/mob/cow.wav", false, BedrockFileKind::Passthrough),
		("sounds/mob/cow.fsb", false, BedrockFileKind::Passthrough),
		("texts/en_US.lang", false, BedrockFileKind::Passthrough),
		(
			"materials/entity.material",
			false,
			BedrockFileKind::Passthrough
		),
		(
			"subpacks/low/textures/a.png",
			false,
			BedrockFileKind::Texture
		),
		("textures/.hidden", false, BedrockFileKind::Passthrough),
		// Icons are only special at the root
		("textures/pack_icon.png", true, BedrockFileKind::Texture)
	] {
		assert_eq!(
			BedrockFileKind::of(path, skip_pack_icon, false, false, false, false, false),
			expected,
			"{path}"
		);
	}
}

#[test]
fn edition_is_detected_from_the_pack_files() {
	let pack_dir = temp_dir();
	let detect = |edition| is_bedrock_pack(&OsFilesystem, pack_dir.path(), edition);

	assert!(!detect(PackEdition::Auto), "empty directory");

	write_file(pack_dir.path(), "manifest.json", MANIFEST.as_bytes());
	assert!(detect(PackEdition::Auto), "manifest only");

	write_file(pack_dir.path(), "pack.mcmeta", b"{}");
	assert!(!detect(PackEdition::Auto), "manifest and pack.mcmeta");

	assert!(detect(PackEdition::Bedrock));
	assert!(!detect(PackEdition::Java));
}

fn bedrock_pack(pack_dir: &Path) {
	write_file(pack_dir, "manifest.json", MANIFEST.as_bytes());

	let pixels: [u8; 64] = std::array::from_fn(|i| match i % 4 {
		// A fully transparent pixel every other pixel, with color data that must survive
		3 if (i / 4) % 2 == 0 => 0,
		3 => 255,
		_ => (i * 7 % 251) as u8
	});
	let texture = png(4, 4, &pixels, Compression::none());
	write_file(pack_dir, "pack_icon.png", &texture);
	write_file(pack_dir, "textures/blocks/stone.png", &texture);

	write_file(
		pack_dir,
		"textures/terrain_texture.json",
		b"{\n\t// A comment\n\t\"z_key\": [1, 2.50, 3e2],\n\t\"a_key\": {\"nested\": true} /* inline */\n}\n"
	);
	write_file(
		pack_dir,
		"texts/en_US.lang",
		b"## Comment\n\nitem.a.name=A\t## inline\n"
	);
	write_file(
		pack_dir,
		"materials/entity.material",
		b"\x00binary material\xFF"
	);
	write_file(pack_dir, "textures/blocks/stone.tga", b"tga data");
	write_file(pack_dir, "README.txt", b"not part of the pack");
	write_file(pack_dir, "packsquash.toml", b"pack_directory = '.'");
}

struct SquashResult {
	output: Option<ZipArchive>,
	statuses: Vec<(String, bool, bool)>,
	result: Result<(), PackSquasherError>
}

fn squash(pack_dir: &Path, edit: impl FnOnce(&mut SquashOptions)) -> SquashResult {
	let output_dir = temp_dir();
	let output_path = output_dir.path().join("pack.mcpack");

	let mut options = SquashOptions {
		pack_directory: pack_dir.to_path_buf(),
		global_options: GlobalOptions {
			output_file_path: output_path.clone(),
			..GlobalOptions::default()
		},
		file_options: Default::default()
	};
	options.global_options.zip_compression_iterations = 1;
	edit(&mut options);

	let (sender, mut receiver) = tokio::sync::mpsc::channel(64);
	let result = PackSquasher::new().run(OsFilesystem, options, Some(sender));

	let mut statuses = Vec::new();
	while let Ok(status) = receiver.try_recv() {
		if let PackSquasherStatus::PackFileProcessed(status) = status {
			statuses.push((
				status.path().as_str().to_owned(),
				status.skipped(),
				status.intentionally_skipped()
			));
		}
	}

	SquashResult {
		output: result
			.is_ok()
			.then(|| ZipArchive::parse(fs::read(output_path).unwrap()).unwrap()),
		statuses,
		result
	}
}

/// Not async because `PackSquasher::run` starts its own runtime.
#[test]
fn bedrock_packs_are_squashed_with_bedrock_rules() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let SquashResult {
		output,
		statuses,
		result
	} = squash(pack_dir.path(), |_| {});
	result.expect("Squashing a valid Bedrock pack should succeed");
	let output = output.unwrap();

	// Copied as-is, so comments, formatting and unusual bytes stay
	for file in [
		"manifest.json",
		"materials/entity.material",
		"textures/blocks/stone.tga"
	] {
		assert_eq!(
			output.read(file).as_deref(),
			fs::read(pack_dir.path().join(file)).ok().as_deref(),
			"{file}"
		);
	}

	// Language files lose the empty lines and the comment lines, and nothing else
	assert_eq!(
		output.read("texts/en_US.lang").as_deref(),
		Some(b"item.a.name=A\t## inline\n".as_slice())
	);

	// JSON is minified, comments are removed, and key order and numbers are kept
	assert_eq!(
		String::from_utf8(output.read("textures/terrain_texture.json").unwrap()).unwrap(),
		r#"{"z_key":[1,2.5,300.0],"a_key":{"nested":true}}"#
	);

	// Textures are optimized, but the color of transparent pixels is not touched
	let original = fs::read(pack_dir.path().join("textures/blocks/stone.png")).unwrap();
	for file in ["pack_icon.png", "textures/blocks/stone.png"] {
		let optimized = output.read(file).unwrap();
		assert!(optimized.len() < original.len(), "{file} should be smaller");
		assert_eq!(rgba_pixels(&optimized), rgba_pixels(&original), "{file}");
	}

	// Files that are not part of Bedrock packs are skipped, and reported without being
	// marked as intentional
	for file in ["README.txt", "packsquash.toml"] {
		assert!(output.read(file).is_none(), "{file}");
		assert!(statuses.contains(&(file.to_owned(), true, false)), "{file}");
	}
}

#[test]
fn bedrock_json_numbers_keep_their_values() {
	// Documents what the JSON serializer does with number notations, to make sure no
	// value changes. 3e2 is written as 300.0, and 2.50 as 2.5
	let value: serde_json::Value =
		serde_json::from_str("[1, 2.50, 3e2, 1E-3, 100000000000]").unwrap();
	let reparsed: serde_json::Value =
		serde_json::from_str(&serde_json::to_string(&value).unwrap()).unwrap();

	assert_eq!(value, reparsed);
	assert_eq!(
		serde_json::to_string(&value).unwrap(),
		"[1,2.5,300.0,0.001,100000000000]"
	);
}

#[test]
fn the_pack_icon_can_be_left_out() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let SquashResult {
		output, statuses, ..
	} = squash(pack_dir.path(), |options| {
		options.global_options.skip_pack_icon = true
	});

	assert!(output.unwrap().read("pack_icon.png").is_none());
	assert!(statuses.contains(&("pack_icon.png".to_owned(), true, true)));
}

#[test]
fn invalid_bedrock_options_and_manifests_are_rejected() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let SquashResult { result, .. } = squash(pack_dir.path(), |options| {
		options.global_options.zip_spec_conformance_level = ZipSpecConformanceLevel::Balanced
	});
	assert!(matches!(result, Err(PackSquasherError::InvalidOptions(_))));

	write_file(
		pack_dir.path(),
		"manifest.json",
		br#"{"format_version": 2}"#
	);
	let SquashResult { result, .. } = squash(pack_dir.path(), |_| {});
	assert!(matches!(
		result,
		Err(PackSquasherError::BedrockManifestError(
			BedrockManifestError::InvalidManifest(_)
		))
	));

	// Validation can be turned off
	let SquashResult { result, .. } = squash(pack_dir.path(), |options| {
		options.global_options.validate_pack_metadata_file = false
	});
	result.expect("Skipping manifest validation should allow squashing");
}

#[test]
fn lenient_json_can_be_copied_as_is_on_request() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	// Valid for some tools, but not JSON: it has a trailing comma
	let lenient_json = b"{\"a\": [1, 2,],}";
	write_file(pack_dir.path(), "entity/lenient.json", lenient_json);

	let SquashResult { result, .. } = squash(pack_dir.path(), |options| {
		options.global_options.copy_failed_files = false;
	});
	assert!(result.is_err(), "invalid JSON should be reported");

	let SquashResult { output, result, .. } = squash(pack_dir.path(), |options| {
		options.file_options.insert(
			"entity/lenient.json".to_owned(),
			crate::config::FileOptions::CustomFileOptions(crate::config::CustomFileOptions {
				force_include: true,
				..Default::default()
			})
		);
	});
	result.expect("Forcing the file to be included should allow squashing");
	assert_eq!(
		output.unwrap().read("entity/lenient.json").as_deref(),
		Some(&lenient_json[..])
	);
}

#[test]
fn java_packs_are_not_affected_by_a_manifest_file() {
	let pack_dir = temp_dir();
	write_file(pack_dir.path(), "manifest.json", MANIFEST.as_bytes());
	write_file(
		pack_dir.path(),
		"pack.mcmeta",
		br#"{"pack": {"pack_format": 1, "description": "Java pack"}}"#
	);
	write_file(
		pack_dir.path(),
		"assets/minecraft/lang/en_US.lang",
		b"a=1\n"
	);

	let SquashResult {
		output, statuses, ..
	} = squash(pack_dir.path(), |_| {});
	let output = output.unwrap();

	assert!(output.read("assets/minecraft/lang/en_US.lang").is_some());
	// Java Edition rules skip files they don't know, like the manifest
	assert!(output.read("manifest.json").is_none());
	assert!(statuses.contains(&("manifest.json".to_owned(), true, false)));
}

#[test]
fn functions_are_minified_unless_asked_not_to() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(
		pack_dir.path(),
		"functions/a.mcfunction",
		b"# Greets\n\n  say hi\n"
	);

	let minified = squash(pack_dir.path(), |_| {}).output.unwrap();
	let kept = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_minify_functions = false;
		options.global_options.bedrock_minify_lang = false;
	})
	.output
	.unwrap();

	assert_eq!(
		minified.read("functions/a.mcfunction").as_deref(),
		Some(b"say hi".as_slice())
	);
	assert_eq!(
		kept.read("functions/a.mcfunction").as_deref(),
		Some(b"# Greets\n\n  say hi\n".as_slice())
	);
	assert_eq!(
		kept.read("texts/en_US.lang").as_deref(),
		Some(b"## Comment\n\nitem.a.name=A\t## inline\n".as_slice())
	);
}

#[test]
fn the_manifest_is_only_minified_when_asked() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_minify_manifest = true;
	})
	.output
	.unwrap();
	let manifest = output.read("manifest.json").unwrap();

	assert!(manifest.len() < MANIFEST.len());
	assert!(
		serde_json::from_slice::<serde_json::Value>(&manifest).unwrap()["header"]["name"]
			== "Test pack"
	);
}

#[test]
fn world_templates_are_left_alone() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(
		pack_dir.path(),
		"manifest.json",
		MANIFEST.replace("resources", "world_template").as_bytes()
	);
	write_file(
		pack_dir.path(),
		"functions/a.mcfunction",
		b"# Greets\nsay hi\n"
	);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();

	for file in [
		"textures/terrain_texture.json",
		"texts/en_US.lang",
		"functions/a.mcfunction"
	] {
		assert_eq!(
			output.read(file).as_deref(),
			fs::read(pack_dir.path().join(file)).ok().as_deref(),
			"{file}"
		);
	}
}

fn wav() -> Vec<u8> {
	let samples: Vec<u8> = (0..4000_i32)
		.map(|index| (((index as f32) * 0.1).sin() * 8000.0).round() as i16)
		.flat_map(i16::to_le_bytes)
		.collect();
	let mut wav = b"RIFF".to_vec();

	wav.extend((36 + samples.len() as u32).to_le_bytes());
	wav.extend(b"WAVEfmt ");
	wav.extend(16_u32.to_le_bytes());
	wav.extend([1, 0, 1, 0]);
	wav.extend(22050_u32.to_le_bytes());
	wav.extend(44100_u32.to_le_bytes());
	wav.extend([2, 0, 16, 0]);
	wav.extend(b"data");
	wav.extend((samples.len() as u32).to_le_bytes());
	wav.extend(samples);
	wav
}

#[test]
fn wav_files_are_converted_only_when_asked() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(pack_dir.path(), "sounds/mob/x.wav", &wav());

	let kept = squash(pack_dir.path(), |_| {}).output.unwrap();
	let converted = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_wav_to_ogg = true;
	})
	.output
	.unwrap();

	assert!(kept.read("sounds/mob/x.wav").is_some());
	assert!(converted.read("sounds/mob/x.wav").is_none());
	assert!(
		converted
			.read("sounds/mob/x.ogg")
			.unwrap()
			.starts_with(b"OggS")
	);
}

fn tga() -> Vec<u8> {
	let mut tga = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 64, 0, 64, 0, 32, 8];

	for y in 0..64_u8 {
		for x in 0..64_u8 {
			tga.extend([x.wrapping_add(y), y * 3, x * 3, 255]);
		}
	}

	tga
}

#[test]
fn tga_textures_become_png_files_with_the_same_pixels() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(pack_dir.path(), "textures/blocks/grad.tga", &tga());

	let converted = squash(pack_dir.path(), |_| {}).output.unwrap();
	let kept = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_tga_to_png = false;
	})
	.output
	.unwrap();

	assert!(kept.read("textures/blocks/grad.tga").is_some());
	assert!(converted.read("textures/blocks/grad.tga").is_none());

	let png = converted.read("textures/blocks/grad.png").unwrap();
	let pixels = rgba_pixels(&png);

	assert_eq!(pixels.len(), 64 * 64 * 4);
	assert_eq!(pixels[..4], [0, 189, 63, 255]);
	assert_eq!(pixels[(4 * 64 + 1) * 4..][..4], [3, 177, 60, 255]);
}

#[test]
fn tga_textures_stay_when_a_png_has_the_name_or_a_json_names_them() {
	let twin = temp_dir();
	bedrock_pack(twin.path());
	write_file(twin.path(), "textures/blocks/grad.tga", &tga());
	let stone = fs::read(twin.path().join("textures/blocks/stone.png")).unwrap();
	write_file(twin.path(), "textures/blocks/grad.png", &stone);

	let output = squash(twin.path(), |_| {}).output.unwrap();

	assert!(output.read("textures/blocks/grad.tga").is_some());

	let named = temp_dir();
	bedrock_pack(named.path());
	write_file(named.path(), "textures/blocks/grad.tga", &tga());
	write_file(
		named.path(),
		"textures/flipbook_textures.json",
		br#"[{"flipbook_texture": "textures/blocks/grad.tga"}]"#
	);

	let output = squash(named.path(), |_| {}).output.unwrap();

	assert!(output.read("textures/blocks/grad.tga").is_some());
}

#[test]
fn json_files_that_end_with_junk_and_hide_behind_comments_are_minified() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let padding = " \n".repeat(500);
	let hidden = format!(
		"/*\n{padding}*/\n{{\"\\u0061\\u0062\": [1, {{\"\\u0063\": \"\\u0064\"}}]}}\n{padding}\u{a0}"
	);
	write_file(pack_dir.path(), "sounds/hidden.json", hidden.as_bytes());

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();

	assert_eq!(
		output.read("sounds/hidden.json").as_deref(),
		Some(br#"{"ab":[1,{"c":"d"}]}"#.as_slice())
	);
}

#[test]
fn json_files_with_a_second_value_in_java_packs_are_still_copied_as_they_are() {
	let pack_dir = temp_dir();
	let original = br#"{"a": 1} {"b": 2}"#;
	write_file(
		pack_dir.path(),
		"pack.mcmeta",
		br#"{"pack":{"pack_format":34,"description":"x"}}"#
	);
	write_file(
		pack_dir.path(),
		"assets/minecraft/lang/en_us.json",
		original
	);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();

	assert_eq!(
		output.read("assets/minecraft/lang/en_us.json").as_deref(),
		Some(original.as_slice())
	);
}

fn first_json_value(data: &[u8]) -> serde_json::Value {
	use serde::Deserialize;

	serde_json::Value::deserialize(&mut serde_json::Deserializer::from_reader(
		json_comments::StripComments::new(data)
	))
	.unwrap()
}

#[test]
fn obfuscated_packs_have_random_file_names_and_escaped_padded_json() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(
		pack_dir.path(),
		"animations/walk.animation.json",
		br#"{"format_version": "1.8.0", "animations": {"animation.walk": {"loop": true}}}"#
	);
	write_file(
		pack_dir.path(),
		"loot_tables/chest.json",
		br#"{"pools": []}"#
	);

	let plain = squash(pack_dir.path(), |_| {}).output.unwrap();
	let obfuscated = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_obfuscation = true;
	})
	.output
	.unwrap();

	assert!(plain.read("animations/walk.animation.json").is_some());
	assert!(obfuscated.read("animations/walk.animation.json").is_none());
	assert_eq!(
		obfuscated.read("manifest.json"),
		plain.read("manifest.json")
	);

	let renamed: Vec<_> = obfuscated
		.names()
		.into_iter()
		.filter(|name| name.starts_with("animations/"))
		.collect();

	assert_eq!(renamed.len(), 1);

	let data = obfuscated.read(&renamed[0]).unwrap();
	let text = String::from_utf8(data.clone()).unwrap();

	assert!(text.starts_with("/*\n"));
	assert!(text.ends_with('\u{a0}'));
	assert!(text.contains("\\u0061\\u006e\\u0069\\u006d\\u0061"));
	assert!(!text.contains("animation.walk"));
	let value = first_json_value(&data);
	let (identifier, _) = value["animations"]
		.as_object()
		.unwrap()
		.iter()
		.next()
		.unwrap();

	assert_eq!(value["format_version"], "1.8.0");
	assert!(identifier.starts_with("animation.") && identifier.len() == 10 + 8);
	assert_eq!(
		value["animations"][identifier.as_str()],
		serde_json::json!({"loop": true})
	);

	let loot = obfuscated.read("loot_tables/chest.json").unwrap();

	assert!(loot.starts_with(b"/*"));
	assert_eq!(first_json_value(&loot), serde_json::json!({"pools": []}));
}

#[test]
fn packs_without_resources_are_obfuscated_but_not_renamed_and_templates_are_left_alone() {
	let behavior = temp_dir();
	bedrock_pack(behavior.path());
	write_file(
		behavior.path(),
		"manifest.json",
		MANIFEST.replace("resources", "data").as_bytes()
	);
	write_file(behavior.path(), "animations/a.json", br#"{"a": 1}"#);

	let output = squash(behavior.path(), |options| {
		options.global_options.bedrock_obfuscation = true;
	})
	.output
	.unwrap();

	assert!(output.read("animations/a.json").unwrap().starts_with(b"/*"));

	let template = temp_dir();
	bedrock_pack(template.path());
	write_file(
		template.path(),
		"manifest.json",
		MANIFEST.replace("resources", "world_template").as_bytes()
	);
	write_file(template.path(), "animations/a.json", br#"{"a": 1}"#);

	let output = squash(template.path(), |options| {
		options.global_options.bedrock_obfuscation = true;
	})
	.output
	.unwrap();

	assert_eq!(
		output.read("animations/a.json").as_deref(),
		Some(br#"{"a": 1}"#.as_slice())
	);
}

#[test]
fn renamed_textures_and_sounds_keep_working_through_the_json_that_names_them() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let stone = fs::read(pack_dir.path().join("textures/blocks/stone.png")).unwrap();

	write_file(pack_dir.path(), "textures/custom/gem.png", &stone);
	write_file(pack_dir.path(), "textures/custom/grad.tga", &tga());
	write_file(pack_dir.path(), "sounds/custom/ping.wav", &wav());
	write_file(
		pack_dir.path(),
		"textures/terrain_texture.json",
		br#"{"texture_data": {"gem": {"textures": "textures/custom/gem"}, "grad": {"textures": "textures/custom/grad"}, "stone": {"textures": "textures/blocks/stone"}}}"#
	);
	write_file(
		pack_dir.path(),
		"sounds/sound_definitions.json",
		br#"{"format_version": "1.14.0", "sound_definitions": {"custom.ping": {"sounds": ["sounds/custom/ping"]}}}"#
	);

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_obfuscation = true;
		options.global_options.bedrock_wav_to_ogg = true;
	})
	.output
	.unwrap();

	let names = output.names();

	for gone in [
		"textures/custom/gem.png",
		"textures/custom/grad.tga",
		"textures/custom/grad.png",
		"sounds/custom/ping.wav"
	] {
		assert!(!names.contains(&gone.to_owned()), "{gone}");
	}

	let terrain = first_json_value(&output.read("textures/terrain_texture.json").unwrap());
	let data = &terrain["texture_data"];
	let gem = data["gem"]["textures"].as_str().unwrap();
	let grad = data["grad"]["textures"].as_str().unwrap();

	assert_eq!(data["stone"]["textures"], "textures/blocks/stone");
	assert!(gem.starts_with("textures/custom/") && grad.starts_with("textures/custom/"));
	assert_eq!(
		rgba_pixels(&output.read(&format!("{gem}.png")).unwrap()),
		rgba_pixels(&stone)
	);
	assert_eq!(
		rgba_pixels(&output.read(&format!("{grad}.png")).unwrap()).len(),
		64 * 64 * 4
	);

	let sounds = first_json_value(&output.read("sounds/sound_definitions.json").unwrap());
	let ping = sounds["sound_definitions"]["custom.ping"]["sounds"][0]
		.as_str()
		.unwrap();

	assert!(ping.starts_with("sounds/custom/") && ping != "sounds/custom/ping");
	assert!(
		output
			.read(&format!("{ping}.ogg"))
			.unwrap()
			.starts_with(b"OggS")
	);
}

#[test]
fn numbers_are_rounded_only_when_asked_and_only_in_models_animations_and_particles() {
	const NUMBERS: &[u8] =
		br#"{"a": [0.123456, 1.0, 2.00001, 5, -0.00001, 12345.678912, 1e-7, 3e12]}"#;
	let rounded = br#"{"a":[0.1235,1,2,5,0,12345.6789,0,3000000000000.0]}"#.as_slice();

	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let files = [
		"models/entity/a.geo.json",
		"models/blocks/b.json",
		"animations/c.json",
		"particles/d.json",
		"entity/e.json",
		"textures/f.json"
	];
	for file in files {
		write_file(pack_dir.path(), file, NUMBERS);
	}

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	for file in files {
		assert_eq!(
			output.read(file).as_deref(),
			Some(
				br#"{"a":[0.123456,1.0,2.00001,5,-0.00001,12345.678912,1e-7,3000000000000.0]}"#
					.as_slice()
			),
			"{file}"
		);
	}

	let output = squash(pack_dir.path(), |options| {
		options.global_options.round_numbers = true;
	})
	.output
	.unwrap();
	for file in &files[..4] {
		assert_eq!(output.read(file).as_deref(), Some(rounded), "{file}");
	}
	for file in &files[4..] {
		assert_ne!(output.read(file).as_deref(), Some(rounded), "{file}");
	}
}

#[test]
fn rounded_files_can_be_obfuscated_too() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(
		pack_dir.path(),
		"animations/c.json",
		br#"{"a": [0.123456, 1.0]}"#
	);

	let output = squash(pack_dir.path(), |options| {
		options.global_options.round_numbers = true;
		options.global_options.bedrock_obfuscation = true;
	})
	.output
	.unwrap();

	let animation = output
		.names()
		.into_iter()
		.find(|name| name.starts_with("animations/") && name != "animations/c.json")
		.expect("The animation should be renamed");
	assert_eq!(
		first_json_value(&output.read(&animation).unwrap()),
		serde_json::json!({"a": [0.1235, 1]})
	);
}

#[test]
fn java_models_get_rounded_numbers_only_when_asked() {
	const MODEL: &[u8] =
		br##"{"elements": [{"from": [0.123456, 1.0, 2], "to": [16, 15.99999, 16], "faces": {"north": {"uv": [0, 0, 8.00001, 8], "texture": "#t"}}}]}"##;
	const SOUNDS: &[u8] = br#"{"a": {"sounds": [{"name": "b", "volume": 0.123456}]}}"#;

	let pack_dir = temp_dir();
	write_file(
		pack_dir.path(),
		"pack.mcmeta",
		br#"{"pack": {"pack_format": 34, "description": "a"}}"#
	);
	write_file(
		pack_dir.path(),
		"assets/minecraft/models/block/a.json",
		MODEL
	);
	write_file(pack_dir.path(), "assets/minecraft/sounds.json", SOUNDS);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	let model = first_json_value(&output.read("assets/minecraft/models/block/a.json").unwrap());
	assert_eq!(model["elements"][0]["from"][0], 0.123456);

	let output = squash(pack_dir.path(), |options| {
		options.global_options.round_numbers = true;
	})
	.output
	.unwrap();
	let model = first_json_value(&output.read("assets/minecraft/models/block/a.json").unwrap());
	let element = &model["elements"][0];

	assert_eq!(element["from"], serde_json::json!([0.1235, 1, 2]));
	assert_eq!(element["to"], serde_json::json!([16, 16, 16]));
	assert_eq!(
		element["faces"]["north"]["uv"],
		serde_json::json!([0, 0, 8, 8])
	);
	assert_eq!(
		first_json_value(&output.read("assets/minecraft/sounds.json").unwrap())["a"]["sounds"][0]["volume"],
		0.123456
	);
}

#[test]
fn unused_textures_and_sounds_are_left_out_only_when_asked() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());

	let stone = fs::read(pack_dir.path().join("textures/blocks/stone.png")).unwrap();
	let used = [
		"textures/custom/used.png",
		"textures/dynamic/built.png",
		"textures/entity/scripted.png",
		"textures/blocks/stone.png",
		"sounds/custom/used.ogg"
	];
	let unused = [
		"textures/custom/unused.png",
		"textures/custom/unused_too.jpg",
		"sounds/custom/unused.ogg"
	];

	for path in used
		.iter()
		.chain(&unused)
		.filter(|path| path.ends_with(".png"))
	{
		write_file(pack_dir.path(), path, &stone);
	}
	write_file(
		pack_dir.path(),
		"textures/custom/unused_too.jpg",
		b"jpg data"
	);
	write_file(pack_dir.path(), "sounds/custom/used.ogg", b"OggS used");
	write_file(pack_dir.path(), "sounds/custom/unused.ogg", b"OggS unused");
	write_file(
		pack_dir.path(),
		"textures/terrain_texture.json",
		br#"{"texture_data": {"used": {"textures": "textures/custom/used"}, "folder": {"textures": "textures/dynamic/"}}}"#
	);
	write_file(
		pack_dir.path(),
		"sounds/sound_definitions.json",
		br#"{"sound_definitions": {"custom.used": {"sounds": ["sounds/custom/used"]}}}"#
	);
	write_file(
		pack_dir.path(),
		"entity/a.json",
		br#"{"textures": {"default": "textures/entity/scripted.png"}}"#
	);

	let names = |output: &ZipArchive| -> Vec<String> { output.names() };

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	for path in used.iter().chain(&unused) {
		assert!(names(&output).iter().any(|name| name == path), "{path}");
	}

	let result = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_remove_unused = true;
	});
	let output = result.output.unwrap();
	for path in used {
		assert!(names(&output).iter().any(|name| name == path), "{path}");
	}
	for path in unused {
		assert!(!names(&output).iter().any(|name| name == path), "{path}");
	}
	assert!(
		result
			.statuses
			.iter()
			.any(|(path, skipped, _)| path == "sounds/custom/unused.ogg" && *skipped)
	);
}

#[test]
fn scripts_are_minified_without_renaming_anything_unless_asked_not_to() {
	const SCRIPT: &[u8] = b"// Greets\nimport { world } from '@minecraft/server';\n\n/* Says hi */\nexport function greet(playerName) {\n    const message = `hi ${playerName}`;\n    world.sendMessage(message);\n    return /re+gex/.test(message) ? 1 : 2;\n}\n";

	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(pack_dir.path(), "scripts/main.js", SCRIPT);
	write_file(pack_dir.path(), "scripts/broken.js", b"function (");
	write_file(pack_dir.path(), "other/main.js", SCRIPT);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	let minified = String::from_utf8(output.read("scripts/main.js").unwrap()).unwrap();

	assert!(minified.len() < SCRIPT.len() - 30);
	assert!(!minified.contains("//") && !minified.contains("Says hi"));
	assert!(!minified.contains('\n'));
	for name in [
		"world",
		"sendMessage",
		"greet",
		"playerName",
		"message",
		"/re+gex/",
		"@minecraft/server"
	] {
		assert!(minified.contains(name), "{name}: {minified}");
	}
	assert_eq!(
		output.read("scripts/broken.js").as_deref(),
		Some(b"function (".as_slice())
	);
	assert_eq!(output.read("other/main.js").as_deref(), Some(SCRIPT));

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_minify_scripts = false;
	})
	.output
	.unwrap();
	assert_eq!(output.read("scripts/main.js").as_deref(), Some(SCRIPT));
}

#[test]
fn textures_identical_to_vanilla_are_left_out_only_when_asked() {
	const VANILLA_GRAY: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x02\x00\x00\x00\x02\x08\x02\x00\x00\x00\xfd\xd4\x9a\x73\x00\x00\x00\x0a\x49\x44\x41\x54\x08\x1d\x63\x40\x01\x00\x00\x0e\x00\x01\xc2\x33\x26\xb8\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	let other = fs::read(pack_dir.path().join("textures/blocks/stone.png")).unwrap();

	write_file(pack_dir.path(), "textures/ui/Gray.png", VANILLA_GRAY);
	write_file(pack_dir.path(), "textures/ui/break.png", &other);
	write_file(pack_dir.path(), "textures/custom/a.png", VANILLA_GRAY);

	let names = |output: &ZipArchive| -> Vec<String> { output.names() };
	let has = |output: &ZipArchive, path: &str| names(output).iter().any(|name| name == path);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	assert!(has(&output, "textures/ui/Gray.png") && has(&output, "textures/ui/break.png"));

	let remove = |options: &mut SquashOptions| {
		options.global_options.bedrock_remove_vanilla_copies = true;
	};
	let output = squash(pack_dir.path(), remove).output.unwrap();
	assert!(!has(&output, "textures/ui/Gray.png"));
	assert!(has(&output, "textures/ui/break.png") && has(&output, "textures/custom/a.png"));

	write_file(pack_dir.path(), "textures/ui/gray.texture_set.json", b"{}");
	let output = squash(pack_dir.path(), remove).output.unwrap();
	assert!(has(&output, "textures/ui/Gray.png"));
}

#[test]
fn sound_banks_are_converted_to_ogg_only_when_asked() {
	const BANK: &[u8] = include_bytes!("../bedrock_fsb/pop.fsb");

	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(pack_dir.path(), "sounds/random/pop.fsb", BANK);
	write_file(pack_dir.path(), "sounds/random/twin.fsb", BANK);
	write_file(pack_dir.path(), "sounds/random/twin.ogg", b"OggS twin");

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	assert_eq!(output.read("sounds/random/pop.fsb").as_deref(), Some(BANK));

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_fsb_to_ogg = true;
	})
	.output
	.unwrap();

	let ogg = output.read("sounds/random/pop.ogg").unwrap();
	assert!(ogg.starts_with(b"OggS") && ogg.len() < BANK.len());
	assert!(output.read("sounds/random/pop.fsb").is_none());
	assert_eq!(output.read("sounds/random/twin.fsb").as_deref(), Some(BANK));
}

#[test]
fn force_included_unknown_java_files_are_optimized_unless_asked_not_to() {
	let pack_dir = temp_dir();
	write_file(
		pack_dir.path(),
		"pack.mcmeta",
		br#"{"pack": {"pack_format": 34, "description": "a"}}"#
	);
	write_file(
		pack_dir.path(),
		"overlay_1/assets/minecraft/data/a.json",
		b"{\n  \"a\": [ 1.0, 2 ]\n}\n"
	);
	write_file(
		pack_dir.path(),
		"overlay_1/assets/minecraft/data/b.json",
		b"{ \"a\": 1, }"
	);
	write_file(pack_dir.path(), "overlay_1/other/c.json", b"{ }");

	let squash_with = |optimise: bool, copy_as_is: bool| {
		squash(pack_dir.path(), |options| {
			options.global_options.optimise_unknown_files = optimise;
			options.file_options.insert(
				"overlay_1/**".to_owned(),
				FileOptions::CustomFileOptions(CustomFileOptions {
					force_include: true,
					copy_as_is,
					..Default::default()
				})
			);
		})
		.output
		.unwrap()
	};

	let output = squash_with(true, false);
	assert_eq!(
		output
			.read("overlay_1/assets/minecraft/data/a.json")
			.as_deref(),
		Some(br#"{"a":[1.0,2]}"#.as_slice())
	);
	assert_eq!(
		output
			.read("overlay_1/assets/minecraft/data/b.json")
			.as_deref(),
		Some(b"{ \"a\": 1, }".as_slice())
	);
	assert_eq!(
		output.read("overlay_1/other/c.json").as_deref(),
		Some(b"{}".as_slice())
	);

	for output in [squash_with(false, false), squash_with(true, true)] {
		assert_eq!(
			output
				.read("overlay_1/assets/minecraft/data/a.json")
				.as_deref(),
			Some(b"{\n  \"a\": [ 1.0, 2 ]\n}\n".as_slice())
		);
	}
}

#[test]
fn json_files_go_to_archives_only_when_asked() {
	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	for (path, data) in [
		("entity/a.entity.json", br#"{"a": 1}"#.as_slice()),
		("entity/b.entity.json", br#"{"a": 1}"#.as_slice()),
		("models/entity/c.geo.json", br#"{"c": [1, 2]}"#.as_slice()),
		("subpacks/high/animations/d.json", br#"{"d": 4}"#.as_slice()),
		("blocks.json", br#"{"e": 5}"#.as_slice()),
		("textures/terrain_texture.json", br#"{"f": 6}"#.as_slice())
	] {
		write_file(pack_dir.path(), path, data);
	}

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	assert!(output.read("entity/a.entity.json").is_some());
	assert!(output.read("__brarchive/entity.brarchive").is_none());

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_brarchive = true;
	})
	.output
	.unwrap();

	for loose in [
		"entity/a.entity.json",
		"entity/b.entity.json",
		"models/entity/c.geo.json",
		"subpacks/high/animations/d.json"
	] {
		assert!(output.read(loose).is_none(), "{loose}");
	}
	for kept in ["blocks.json", "textures/terrain_texture.json"] {
		assert!(output.read(kept).is_some(), "{kept}");
	}

	let entries = |path: &str| {
		crate::bedrock_brarchive::parse(&output.read(path).unwrap_or_else(|| panic!("{path}")))
			.unwrap()
	};
	assert_eq!(
		entries("__brarchive/entity.brarchive"),
		vec![
			("a.entity.json".to_owned(), br#"{"a":1}"#.to_vec()),
			("b.entity.json".to_owned(), br#"{"a":1}"#.to_vec())
		]
	);
	assert_eq!(
		entries("__brarchive/models/entity.brarchive"),
		vec![("c.geo.json".to_owned(), br#"{"c":[1,2]}"#.to_vec())]
	);
	assert_eq!(
		entries("subpacks/high/__brarchive/animations.brarchive"),
		vec![("d.json".to_owned(), br#"{"d":4}"#.to_vec())]
	);

	let manifest: serde_json::Value =
		serde_json::from_slice(&output.read("manifest.json").unwrap()).unwrap();
	assert_eq!(manifest["header"]["pack_optimization_version"], "0.1.0");
}

#[test]
fn archives_of_the_pack_are_read_and_their_files_optimized() {
	use crate::bedrock_brarchive::{build, parse};
	use std::collections::BTreeMap;

	let archive = |entries: &[(&str, &[u8])]| {
		build(
			&entries
				.iter()
				.map(|(name, data)| ((*name).to_owned(), data.to_vec()))
				.collect::<BTreeMap<_, _>>()
		)
		.unwrap()
	};

	let pack_dir = temp_dir();
	bedrock_pack(pack_dir.path());
	write_file(
		pack_dir.path(),
		"__brarchive/entity.brarchive",
		&archive(&[
			("a.entity.json", b"{\n  \"a\": 1\n}\n"),
			("b.entity.json", br#"{"\u0061\u0062": "\u0063"} trailing"#),
			("stub.entity.json", b"")
		])
	);
	write_file(
		pack_dir.path(),
		"subpacks/high/__brarchive/animations.brarchive",
		&archive(&[("d.json", b"{ \"d\": 4 }")])
	);
	write_file(
		pack_dir.path(),
		"__brarchive/models.brarchive",
		b"not an archive"
	);

	let output = squash(pack_dir.path(), |_| {}).output.unwrap();
	assert!(output.read("__brarchive/entity.brarchive").is_none());
	assert!(
		output
			.read("subpacks/high/__brarchive/animations.brarchive")
			.is_none()
	);
	assert_eq!(
		output.read("entity/a.entity.json").as_deref(),
		Some(br#"{"a":1}"#.as_slice())
	);
	assert_eq!(
		output.read("entity/b.entity.json").as_deref(),
		Some(br#"{"ab":"c"}"#.as_slice())
	);
	assert!(output.read("entity/stub.entity.json").is_none());
	assert_eq!(
		output.read("subpacks/high/animations/d.json").as_deref(),
		Some(br#"{"d":4}"#.as_slice())
	);
	assert_eq!(
		output.read("__brarchive/models.brarchive").as_deref(),
		Some(b"not an archive".as_slice())
	);

	let output = squash(pack_dir.path(), |options| {
		options.global_options.bedrock_brarchive = true;
	})
	.output
	.unwrap();
	assert!(output.read("entity/a.entity.json").is_none());
	assert_eq!(
		parse(&output.read("__brarchive/entity.brarchive").unwrap()).unwrap(),
		vec![
			("a.entity.json".to_owned(), br#"{"a":1}"#.to_vec()),
			("b.entity.json".to_owned(), br#"{"ab":"c"}"#.to_vec())
		]
	);

	let template = temp_dir();
	bedrock_pack(template.path());
	write_file(
		template.path(),
		"manifest.json",
		MANIFEST.replace("resources", "world_template").as_bytes()
	);
	let bytes = archive(&[("a.entity.json", b"{ }")]);
	write_file(template.path(), "__brarchive/entity.brarchive", &bytes);

	let output = squash(template.path(), |_| {}).output.unwrap();
	assert_eq!(
		output.read("__brarchive/entity.brarchive").as_deref(),
		Some(bytes.as_slice())
	);
}

#[test]
fn obfuscated_png_files_are_repaired_and_optimized() {
	use crate::deobfuscation::{
		fix_png,
		tests::{test_png, xor_png_checksums}
	};

	let obfuscated = xor_png_checksums(&test_png());

	let java = temp_dir();
	write_file(
		java.path(),
		"pack.mcmeta",
		br#"{"pack": {"pack_format": 34, "description": "a"}}"#
	);
	write_file(
		java.path(),
		"assets/minecraft/textures/block/custom.png",
		&obfuscated
	);

	let bedrock = temp_dir();
	bedrock_pack(bedrock.path());
	write_file(bedrock.path(), "textures/ui/custom.png", &obfuscated);

	for (output, path) in [
		(
			squash(java.path(), |_| {}).output.unwrap(),
			"assets/minecraft/textures/block/custom.png"
		),
		(
			squash(bedrock.path(), |_| {}).output.unwrap(),
			"textures/ui/custom.png"
		)
	] {
		let png = output.read(path).unwrap();

		assert!(png.starts_with(b"\x89PNG"), "{path}");
		assert_ne!(png, obfuscated, "{path}");
		assert!(fix_png(&png).is_none(), "{path}");
	}
}
