use std::fs;
use std::path::Path;

use enumset::EnumSet;

use crate::config::{GlobalOptions, MinecraftMod, OptimiseMods, SquashOptions};
use crate::mcchanges::ZipArchive;
use crate::mcchanges::tests::{temp_dir, write_file};
use crate::vfs::os_fs::OsFilesystem;
use crate::{PackSquasher, PackSquasherStatus};

const PROPERTIES: &[u8] = b"# a comment that PackSquash can remove\n\nmatchItems=stick\n";
const MOD_FILE: &str = "assets/minecraft/optifine/cit/stick.properties";
const OTHER_FILE: &str = "assets/minecraft/other/stick.properties";

fn pack(extra: &str) -> tempfile::TempDir {
	let dir = temp_dir();

	write_file(
		dir.path(),
		"pack.mcmeta",
		br#"{"pack":{"pack_format":34,"description":"x"}}"#
	);
	write_file(dir.path(), extra, PROPERTIES);
	dir
}

fn squash(pack_dir: &Path, mods: OptimiseMods) -> (ZipArchive, Vec<String>) {
	let output_dir = temp_dir();
	let output_path = output_dir.path().join("pack.zip");
	let mut options = SquashOptions {
		pack_directory: pack_dir.to_path_buf(),
		global_options: GlobalOptions {
			output_file_path: output_path.clone(),
			..GlobalOptions::default()
		},
		file_options: Default::default()
	};

	options.global_options.zip_compression_iterations = 1;
	options.global_options.optimise_mods = mods;

	let (sender, mut receiver) = tokio::sync::mpsc::channel(64);

	PackSquasher::new()
		.run(OsFilesystem, options, Some(sender))
		.expect("Squashing a valid pack should succeed");

	let mut notices = Vec::new();

	while let Ok(status) = receiver.try_recv() {
		if let PackSquasherStatus::Notice(notice) = status {
			notices.push(notice.into_owned());
		}
	}

	(
		ZipArchive::parse(fs::read(output_path).unwrap()).unwrap(),
		notices
	)
}

fn parse(text: &str) -> Result<GlobalOptions, serde_json::Error> {
	serde_json::from_str(text)
}

#[test]
fn optimise_mods_is_auto_by_default() {
	assert_eq!(GlobalOptions::default().optimise_mods, OptimiseMods::Auto);
}

#[test]
fn optimise_mods_is_read_as_auto_or_a_list_and_allow_mods_still_works() {
	assert_eq!(
		parse(r#"{"optimise_mods": "auto"}"#).unwrap().optimise_mods,
		OptimiseMods::Auto
	);
	assert_eq!(
		parse(r#"{"optimise_mods": []}"#).unwrap().optimise_mods,
		OptimiseMods::Only(EnumSet::empty())
	);
	assert_eq!(
		parse(r#"{"optimise_mods": ["OptiFine"]}"#)
			.unwrap()
			.optimise_mods,
		OptimiseMods::Only(MinecraftMod::Optifine.into())
	);
	assert_eq!(
		parse(r#"{"allow_mods": ["OptiFine"]}"#)
			.unwrap()
			.optimise_mods,
		OptimiseMods::Only(MinecraftMod::Optifine.into())
	);
	assert!(
		parse(r#"{"optimise_mods": "all"}"#)
			.unwrap_err()
			.to_string()
			.contains("auto")
	);
	assert!(
		parse(r#"{"optimise_mods": ["Other mod"]}"#)
			.unwrap_err()
			.to_string()
			.contains("Other mod")
	);
}

#[test]
fn optimise_mods_is_written_as_it_is_read() {
	assert_eq!(
		serde_json::to_string(&OptimiseMods::Auto).unwrap(),
		r#""auto""#
	);
	assert_eq!(
		serde_json::to_string(&OptimiseMods::Only(MinecraftMod::Optifine.into())).unwrap(),
		r#"["OptiFine"]"#
	);
}

#[test]
fn auto_finds_optifine_by_its_folders_and_says_why() {
	let dir = pack(MOD_FILE);
	let (zip, notices) = squash(dir.path(), OptimiseMods::Auto);

	assert_ne!(zip.read(MOD_FILE).unwrap(), PROPERTIES);
	assert!(
		notices
			.iter()
			.any(|notice| notice.contains("found OptiFine (the folder assets/minecraft/optifine)"))
	);

	let dir = pack("assets/minecraft/mcpatcher/cit/stick.properties");
	let (zip, notices) = squash(dir.path(), OptimiseMods::Auto);

	assert_ne!(
		zip.read("assets/minecraft/mcpatcher/cit/stick.properties")
			.unwrap(),
		PROPERTIES
	);
	assert!(
		notices
			.iter()
			.any(|notice| notice.contains("the folder assets/minecraft/mcpatcher"))
	);
}

#[test]
fn auto_finds_no_mod_in_a_pack_without_mod_folders() {
	let dir = pack(OTHER_FILE);
	let (zip, notices) = squash(dir.path(), OptimiseMods::Auto);

	assert_eq!(zip.read(OTHER_FILE).unwrap(), PROPERTIES);
	assert!(
		notices
			.iter()
			.any(|notice| notice.contains("no folder of a supported mod"))
	);
}

#[test]
fn a_list_replaces_auto() {
	let dir = pack(MOD_FILE);
	let (zip, notices) = squash(dir.path(), OptimiseMods::Only(EnumSet::empty()));

	assert_eq!(zip.read(MOD_FILE).unwrap(), PROPERTIES);
	assert!(
		!notices
			.iter()
			.any(|notice| notice.contains("optimise_mods is auto"))
	);
}
