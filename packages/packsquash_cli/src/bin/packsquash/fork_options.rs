//! Options that only the command-line program reads, and that are not part of the options of the
//! `packsquash` library. They are global options of the options file, like the others, but they must be
//! removed from the options file table before the rest is read as [`packsquash::config::SquashOptions`],
//! because that struct treats every unknown key as the name of a file options table.

use std::path::{Path, PathBuf};

use packsquash::pack_archive::{DEFAULT_MAX_EXTRACTED_BYTES, DEFAULT_MAX_PACK_DEPTH};
use toml::{Table, Value};

/// The name of the option that sets how many directory levels are searched for a pack in an archive.
const ARCHIVE_PACK_SEARCH_DEPTH: &str = "archive_depth";
const OLD_ARCHIVE_PACK_SEARCH_DEPTH: &str = "archive_pack_search_depth";
/// The name of the option that limits how much data is extracted from an archive.
const ARCHIVE_MAX_EXTRACTED_MIB: &str = "archive_max_mib";
const OLD_ARCHIVE_MAX_EXTRACTED_MIB: &str = "archive_max_extracted_mib";

/// The most directory levels that `archive_pack_search_depth` accepts.
const MAX_SEARCH_DEPTH: i64 = 16;
/// The most MiB that `archive_max_extracted_mib` accepts.
const MAX_EXTRACTED_MIB: i64 = 1_048_576;

/// The name of the option that enables the bulk mode.
const BULK_INPUT_DIRECTORY: &str = "bulk_input_directory";
const MCCHANGES_DOWNLOAD: &str = "mcchanges_download";
const MCCHANGES_NOWIFI: &str = "mcchanges_nowifi";
const BULK_OUTPUT_DIRECTORY: &str = "bulk_output_directory";
const BULK_OUTPUT_PREFIX: &str = "bulk_output_prefix";
const BULK_OUTPUT_SUFFIX: &str = "bulk_output_suffix";
const BULK_OVERWRITE: &str = "bulk_overwrite";
const BULK_BACKUP: &str = "bulk_backup";
const BULK_DRY_RUN: &str = "bulk_dry_run";
const BULK_REPORT_FILE: &str = "bulk_report_file";
const BULK_ARCHIVE_EXTENSIONS: &str = "bulk_archive_extensions";
const BULK_SCAN_DEPTH: &str = "bulk_scan_depth";

/// The name of the option that asks for a debug log.
const LOG: &str = "log";
/// The name of the option that sets where the debug log is written.
const LOG_FILE: &str = "log_file";

/// The name of the debug log file when the input has no name that can be used, like a drive root.
const DEFAULT_LOG_FILE_NAME: &str = "packsquash-debug.log";

/// The most characters of the name of the input that are put in the name of the debug log file.
const LOG_FILE_NAME_INPUT_LENGTH: usize = 60;

/// The directory of the debug log file, if the options file does not give another one. It is where the output
/// is. In the bulk mode, that is the output directory, or the input directory if there is none, because that is
/// where the results go then (the parent of the input if the input is an archive). Otherwise, it is the
/// directory of the output ZIP file. A blank result means the working directory.
pub fn default_log_directory(bulk: Option<&BulkOptions>, output_file_path: &Path) -> PathBuf {
	match bulk {
		Some(bulk) => bulk.output_directory.clone().unwrap_or_else(|| {
			if bulk.input_directory.is_file() {
				bulk.input_directory
					.parent()
					.map(Path::to_path_buf)
					.unwrap_or_default()
			} else {
				bulk.input_directory.clone()
			}
		}),
		None => output_file_path
			.parent()
			.map(Path::to_path_buf)
			.unwrap_or_default()
	}
}

/// The name of the debug log file, if the options file does not give another one: `packsquash-debug-NAME.log`,
/// where NAME is the name of the input. The input is the pack directory, the archive (without its extension),
/// or the bulk input directory. Characters that are not allowed in a file name become `_`.
pub fn default_log_file_name(input: &Path) -> String {
	let Some(file_name) = input.file_name().map(|name| name.to_string_lossy()) else {
		return DEFAULT_LOG_FILE_NAME.to_string();
	};
	let name = if input.is_file() {
		crate::bulk::archive_stem(&file_name)
	} else {
		file_name.into_owned()
	};
	let name: String = name
		.chars()
		.map(|character| {
			if character.is_control() || "<>:\"/\\|?*".contains(character) {
				'_'
			} else {
				character
			}
		})
		.take(LOG_FILE_NAME_INPUT_LENGTH)
		.collect();

	// A name can not end with a space or a dot on Windows
	let name = name.trim_matches(|character| character == ' ' || character == '.');

	if name.is_empty() {
		DEFAULT_LOG_FILE_NAME.to_string()
	} else {
		format!("packsquash-debug-{name}.log")
	}
}

/// All the options of the bulk mode.
const BULK_OPTIONS: [&str; 10] = [
	BULK_INPUT_DIRECTORY,
	BULK_OUTPUT_DIRECTORY,
	BULK_OUTPUT_PREFIX,
	BULK_OUTPUT_SUFFIX,
	BULK_OVERWRITE,
	BULK_BACKUP,
	BULK_DRY_RUN,
	BULK_REPORT_FILE,
	BULK_ARCHIVE_EXTENSIONS,
	BULK_SCAN_DEPTH
];

/// The file extensions that the bulk mode opens as archives by default. `jar` is not in the list on
/// purpose, because the jar files of mods also have a `pack.mcmeta` file and an `assets` directory.
const DEFAULT_BULK_ARCHIVE_EXTENSIONS: &str = "zip,7z,rar,tar,gz,tgz,xz,txz,zst,tzst,bz2,tbz2,mcpack,mcaddon,mctemplate";

/// The most directory levels that `bulk_scan_depth` accepts.
const MAX_BULK_SCAN_DEPTH: i64 = 256;

/// The options of the bulk mode, which squashes every pack found in a directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BulkOptions {
	/// The directory that is searched for packs.
	pub input_directory: PathBuf,
	/// The directory where the results go, if the options file sets one. The results keep the folders that the
	/// input has.
	pub output_directory: Option<PathBuf>,
	/// The text that every output file name starts with, if the options file sets one. Without it, the results
	/// next to the input start with `squashed_`, and the results in `output_directory` start with nothing.
	pub output_prefix: Option<String>,
	/// The text that every output file name ends with, before `.zip`.
	pub output_suffix: String,
	/// Whether the squashed pack replaces the original pack.
	pub overwrite: bool,
	/// Whether the original pack is kept when it is replaced.
	pub backup: bool,
	/// Whether to only tell what would happen.
	pub dry_run: bool,
	/// A file where the report is also written.
	pub report_file: Option<PathBuf>,
	/// The file extensions that are opened as archives, in lowercase and without a dot.
	pub archive_extensions: Vec<String>,
	/// How many directory levels are searched.
	pub scan_depth: usize
}

/// The options of the debug log, which is a file with every detail of what the program did and decided.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogOptions {
	/// Where the log is written, if the options file says it. By default, it is where the output is (see
	/// [`default_log_directory`]), and its name has the name of the input (see [`default_log_file_name`]).
	pub file: Option<PathBuf>
}

/// The options that only the command-line program reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForkOptions {
	/// How many directory levels are searched for a pack inside an archive.
	pub archive_pack_search_depth: usize,
	/// The most bytes that are extracted from an archive.
	pub archive_max_extracted_bytes: u64,
	/// The options of the bulk mode, if it is enabled.
	pub bulk: Option<BulkOptions>,
	/// Whether the mcchanges jar is searched for and downloaded when `mcchanges_path` is not set.
	pub mcchanges_download: bool,
	/// Whether the mcchanges jar is only searched for, without the network.
	pub mcchanges_nowifi: bool,
	/// The options of the debug log, if it is enabled.
	pub log: Option<LogOptions>
}

impl Default for ForkOptions {
	fn default() -> Self {
		Self {
			archive_pack_search_depth: DEFAULT_MAX_PACK_DEPTH,
			archive_max_extracted_bytes: DEFAULT_MAX_EXTRACTED_BYTES,
			mcchanges_download: true,
			mcchanges_nowifi: false,
			bulk: None,
			log: None
		}
	}
}

/// Tells whether the options table has any option that only the command-line program reads.
pub fn has_fork_options(table: &Table) -> bool {
	table.contains_key(ARCHIVE_PACK_SEARCH_DEPTH)
		|| table.contains_key(OLD_ARCHIVE_PACK_SEARCH_DEPTH)
		|| table.contains_key(ARCHIVE_MAX_EXTRACTED_MIB)
		|| table.contains_key(OLD_ARCHIVE_MAX_EXTRACTED_MIB)
		|| BULK_OPTIONS.iter().any(|name| table.contains_key(*name))
		|| table.contains_key(MCCHANGES_DOWNLOAD)
		|| table.contains_key(MCCHANGES_NOWIFI)
		|| table.contains_key(LOG)
		|| table.contains_key(LOG_FILE)
}

/// Reads one whole number option with a range, and removes it from the table.
fn take_integer(table: &mut Table, name: &str, maximum: i64) -> Result<Option<i64>, String> {
	match table.remove(name) {
		None => Ok(None),
		Some(Value::Integer(value)) if (1..=maximum).contains(&value) => Ok(Some(value)),
		Some(Value::Integer(value)) => Err(format!(
			"The option {name} is {value}, but it must be a whole number from 1 to {maximum}"
		)),
		Some(other) => Err(format!(
			"The option {name} must be a whole number from 1 to {maximum}, but it is a {}",
			other.type_str()
		))
	}
}

/// Reads one text option and removes it from the table.
fn take_string(table: &mut Table, name: &str) -> Result<Option<String>, String> {
	match table.remove(name) {
		None => Ok(None),
		Some(Value::String(value)) => Ok(Some(value)),
		Some(other) => Err(format!(
			"The option {name} must be a text in quotes, but it is a {}",
			other.type_str()
		))
	}
}

/// Reads one true or false option and removes it from the table.
fn take_bool(table: &mut Table, name: &str) -> Result<Option<bool>, String> {
	match table.remove(name) {
		None => Ok(None),
		Some(Value::Boolean(value)) => Ok(Some(value)),
		Some(other) => Err(format!(
			"The option {name} must be true or false, but it is a {}",
			other.type_str()
		))
	}
}

/// Checks that a text is fine to be a part of a file name.
fn check_file_name_part(name: &str, value: &str) -> Result<(), String> {
	match value
		.chars()
		.find(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
	{
		Some(c) => Err(format!(
			"The option {name} can not have the character {c:?}, because it is part of a file name"
		)),
		None => Ok(())
	}
}

/// Splits the list of archive file extensions of the bulk mode.
fn parse_archive_extensions(value: &str) -> Result<Vec<String>, String> {
	let mut extensions: Vec<String> = Vec::new();

	for extension in value
		.split(',')
		.map(|extension| extension.trim().trim_start_matches('.').to_lowercase())
		.filter(|extension| !extension.is_empty())
	{
		if extension.contains(['/', '\\', '.']) {
			return Err(format!(
				"The option {BULK_ARCHIVE_EXTENSIONS} has the extension {extension:?}. Write only the last part of the \
				file name, like tgz, separated by commas"
			));
		}

		if !extensions.contains(&extension) {
			extensions.push(extension);
		}
	}

	if extensions.is_empty() {
		Err(format!(
			"The option {BULK_ARCHIVE_EXTENSIONS} has no extension"
		))
	} else {
		Ok(extensions)
	}
}

/// Removes the options of the debug log from the table, and returns them if the log is enabled.
fn take_log_options(table: &mut Table) -> Result<Option<LogOptions>, String> {
	let enabled = take_bool(table, LOG)?;
	let file = take_string(table, LOG_FILE)?;

	if file.as_deref().is_some_and(|path| path.trim().is_empty()) {
		return Err(format!("The option {LOG_FILE} is empty"));
	}

	match (enabled, file) {
		(Some(true), file) => Ok(Some(LogOptions {
			file: file.map(PathBuf::from)
		})),
		(_, Some(_)) => Err(format!(
			"The option {LOG_FILE} is set, but the log is off. Set {LOG} = true to turn it on"
		)),
		_ => Ok(None)
	}
}

/// Removes the options of the bulk mode from the table, and returns them if the mode is enabled.
fn take_bulk_options(table: &mut Table) -> Result<Option<BulkOptions>, String> {
	let input_directory = take_string(table, BULK_INPUT_DIRECTORY)?;
	let output_directory = take_string(table, BULK_OUTPUT_DIRECTORY)?;
	let prefix = take_string(table, BULK_OUTPUT_PREFIX)?;
	let suffix = take_string(table, BULK_OUTPUT_SUFFIX)?;
	let overwrite = take_bool(table, BULK_OVERWRITE)?;
	let backup = take_bool(table, BULK_BACKUP)?;
	let dry_run = take_bool(table, BULK_DRY_RUN)?;
	let report_file = take_string(table, BULK_REPORT_FILE)?;
	let extensions = take_string(table, BULK_ARCHIVE_EXTENSIONS)?;
	let scan_depth = take_integer(table, BULK_SCAN_DEPTH, MAX_BULK_SCAN_DEPTH)?;

	let Some(input_directory) = input_directory else {
		let others_set = [
			("bulk_output_directory", output_directory.is_some()),
			("bulk_output_prefix", prefix.is_some()),
			("bulk_output_suffix", suffix.is_some()),
			("bulk_overwrite", overwrite.is_some()),
			("bulk_backup", backup.is_some()),
			("bulk_dry_run", dry_run.is_some()),
			("bulk_report_file", report_file.is_some()),
			("bulk_archive_extensions", extensions.is_some()),
			("bulk_scan_depth", scan_depth.is_some())
		];

		return match others_set.iter().find(|(_, is_set)| *is_set) {
			Some((name, _)) => Err(format!(
				"The option {name} is set, but the bulk mode is off. Set bulk_input_directory to the directory with the packs to turn it on"
			)),
			None => Ok(None)
		};
	};

	if input_directory.trim().is_empty() {
		return Err(format!("The option {BULK_INPUT_DIRECTORY} is empty"));
	}

	let suffix = suffix.unwrap_or_default();

	if let Some(prefix) = &prefix {
		check_file_name_part(BULK_OUTPUT_PREFIX, prefix)?;
	}

	check_file_name_part(BULK_OUTPUT_SUFFIX, &suffix)?;

	if output_directory
		.as_deref()
		.is_some_and(|path| path.trim().is_empty())
	{
		return Err(format!("The option {BULK_OUTPUT_DIRECTORY} is empty"));
	}

	if report_file
		.as_deref()
		.is_some_and(|path| path.trim().is_empty())
	{
		return Err(format!("The option {BULK_REPORT_FILE} is empty"));
	}

	Ok(Some(BulkOptions {
		input_directory: PathBuf::from(input_directory),
		output_directory: output_directory.map(PathBuf::from),
		output_prefix: prefix,
		output_suffix: suffix,
		overwrite: overwrite.unwrap_or(false),
		backup: backup.unwrap_or(true),
		dry_run: dry_run.unwrap_or(false),
		report_file: report_file.map(PathBuf::from),
		archive_extensions: parse_archive_extensions(
			extensions
				.as_deref()
				.unwrap_or(DEFAULT_BULK_ARCHIVE_EXTENSIONS)
		)?,
		scan_depth: scan_depth.map_or(32, |depth| depth as usize)
	}))
}

/// Removes the options that only the command-line program reads from the options table, and returns them.
/// Options that are not in the table have their default value.
pub fn split_fork_options(table: &mut Table) -> Result<ForkOptions, String> {
	let mut options = ForkOptions::default();

	if let Some(depth) = take_integer(table, ARCHIVE_PACK_SEARCH_DEPTH, MAX_SEARCH_DEPTH)?.or(
		take_integer(table, OLD_ARCHIVE_PACK_SEARCH_DEPTH, MAX_SEARCH_DEPTH)?
	) {
		options.archive_pack_search_depth = depth as usize;
	}

	if let Some(mebibytes) = take_integer(table, ARCHIVE_MAX_EXTRACTED_MIB, MAX_EXTRACTED_MIB)?.or(
		take_integer(table, OLD_ARCHIVE_MAX_EXTRACTED_MIB, MAX_EXTRACTED_MIB)?
	) {
		options.archive_max_extracted_bytes = mebibytes as u64 * 1024 * 1024;
	}

	if let Some(download) = take_bool(table, MCCHANGES_DOWNLOAD)? {
		options.mcchanges_download = download;
	}

	if let Some(nowifi) = take_bool(table, MCCHANGES_NOWIFI)? {
		options.mcchanges_nowifi = nowifi;
	}

	options.bulk = take_bulk_options(table)?;
	options.log = take_log_options(table)?;

	Ok(options)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_debug_log_goes_where_the_output_is() {
		let bulk = |input: &Path, output: Option<&str>| BulkOptions {
			input_directory: input.to_path_buf(),
			output_directory: output.map(PathBuf::from),
			output_prefix: None,
			output_suffix: String::new(),
			overwrite: false,
			backup: true,
			dry_run: false,
			report_file: None,
			archive_extensions: Vec::new(),
			scan_depth: 1
		};
		let folder = tempfile::tempdir().unwrap();
		let archive = folder.path().join("packs.zip");

		std::fs::write(&archive, b"x").unwrap();

		assert_eq!(
			default_log_directory(None, Path::new("out/pack.zip")),
			Path::new("out")
		);
		assert_eq!(
			default_log_directory(None, Path::new("pack.zip")),
			Path::new("")
		);
		assert_eq!(
			default_log_directory(
				Some(&bulk(Path::new("in"), Some("results"))),
				Path::new("pack.zip")
			),
			Path::new("results")
		);
		assert_eq!(
			default_log_directory(Some(&bulk(Path::new("in"), None)), Path::new("pack.zip")),
			Path::new("in")
		);
		assert_eq!(
			default_log_directory(Some(&bulk(&archive, None)), Path::new("pack.zip")),
			folder.path()
		);
	}

	fn table(text: &str) -> Table {
		text.parse().expect("the test options are valid TOML")
	}

	#[test]
	fn options_that_are_not_set_have_their_default() {
		let mut options = table("pack_directory = 'pack'\n");

		assert!(!has_fork_options(&options));
		assert_eq!(split_fork_options(&mut options), Ok(ForkOptions::default()));
		assert_eq!(options.len(), 1, "other options stay in the table");
	}

	#[test]
	fn options_are_read_and_removed_from_the_table() {
		let mut options = table(
			"pack_directory = 'pack.7z'\narchive_pack_search_depth = 2\narchive_max_extracted_mib = 512\nzip_comment = 'a'\n"
		);

		assert!(has_fork_options(&options));
		assert_eq!(
			split_fork_options(&mut options),
			Ok(ForkOptions {
				archive_pack_search_depth: 2,
				archive_max_extracted_bytes: 512 * 1024 * 1024,
				mcchanges_download: true,
				mcchanges_nowifi: false,
				bulk: None,
				log: None
			})
		);
		assert!(!has_fork_options(&options));
		assert!(options.contains_key("pack_directory") && options.contains_key("zip_comment"));
		assert_eq!(options.len(), 2);
	}

	#[test]
	fn values_out_of_range_are_rejected() {
		for text in [
			"archive_pack_search_depth = 0",
			"archive_pack_search_depth = 17",
			"archive_pack_search_depth = -1",
			"archive_max_extracted_mib = 0",
			"archive_max_extracted_mib = 1048577"
		] {
			let error = split_fork_options(&mut table(text)).expect_err(text);
			assert!(
				error.contains("must be a whole number from 1 to"),
				"{error}"
			);
		}
	}

	#[test]
	fn values_of_a_wrong_type_are_rejected() {
		for text in [
			"archive_pack_search_depth = '4'",
			"archive_pack_search_depth = 1.5",
			"archive_max_extracted_mib = true"
		] {
			let error = split_fork_options(&mut table(text)).expect_err(text);
			assert!(error.contains("but it is a"), "{error}");
		}
	}

	#[test]
	fn bulk_mode_is_off_without_its_directory() {
		let mut options = table("pack_directory = 'pack'\n");

		assert_eq!(split_fork_options(&mut options).unwrap().bulk, None);
	}

	#[test]
	fn the_default_log_file_name_has_the_name_of_the_input() {
		assert_eq!(
			default_log_file_name(Path::new("packs/My Pack")),
			"packsquash-debug-My Pack.log"
		);
		assert_eq!(
			default_log_file_name(Path::new("some/dir/")),
			"packsquash-debug-dir.log",
			"a trailing separator is ignored"
		);
		assert_eq!(
			default_log_file_name(Path::new("a/we<ir>d:na\"me?*|")),
			"packsquash-debug-we_ir_d_na_me___.log",
			"characters that a file name can not have become underscores"
		);
		assert_eq!(
			default_log_file_name(Path::new("a/ pack. .")),
			"packsquash-debug-pack.log",
			"no spaces or dots at the ends"
		);

		let long = "x".repeat(200);
		let name = default_log_file_name(&Path::new("a").join(long));

		assert_eq!(
			name.len(),
			"packsquash-debug-.log".len() + LOG_FILE_NAME_INPUT_LENGTH
		);
	}

	#[test]
	fn the_default_log_file_name_of_an_archive_has_no_extension() {
		let directory = tempfile::tempdir().unwrap();
		let archive = directory.path().join("Big Pack.tar.gz");
		let zip = directory.path().join("skins.zip");

		std::fs::write(&archive, b"x").unwrap();
		std::fs::write(&zip, b"x").unwrap();

		assert_eq!(
			default_log_file_name(&archive),
			"packsquash-debug-Big Pack.log"
		);
		assert_eq!(default_log_file_name(&zip), "packsquash-debug-skins.log");
	}

	#[test]
	fn the_default_log_file_name_without_a_usable_input_name_has_no_name() {
		assert_eq!(default_log_file_name(Path::new("")), "packsquash-debug.log");
		assert_eq!(
			default_log_file_name(Path::new("/")),
			"packsquash-debug.log"
		);
		assert_eq!(
			default_log_file_name(Path::new("a/ . ")),
			"packsquash-debug.log"
		);
	}

	#[test]
	fn the_mcchanges_download_options_are_read() {
		let mut options = table("mcchanges_download = false\nmcchanges_nowifi = true\n");

		assert!(has_fork_options(&options));

		let options = split_fork_options(&mut options).unwrap();

		assert!(!options.mcchanges_download && options.mcchanges_nowifi);
		assert!(ForkOptions::default().mcchanges_download);
		assert!(!ForkOptions::default().mcchanges_nowifi);
	}

	#[test]
	fn the_new_and_the_old_names_of_the_options_work() {
		for (names, depth) in [
			("archive_depth = 3\narchive_max_mib = 2", 3),
			(
				"archive_pack_search_depth = 3\narchive_max_extracted_mib = 2",
				3
			)
		] {
			let mut options = table(names);
			let options = split_fork_options(&mut options).unwrap();

			assert_eq!(options.archive_pack_search_depth, depth);
			assert_eq!(options.archive_max_extracted_bytes, 2 * 1024 * 1024);
		}

		for text in [
			"optifine_sky_fix = true\noptifine_sky_unused = true\noptifine_sky_merge = true\noptifine_unused = true\nmcchanges_skip_lang = true\nkeep_unknown_files = false",
			"skip_optifine_sky_entries_with_missing_images = true\nskip_unused_optifine_sky_images = true\nmerge_identical_optifine_sky_images = true\nskip_unused_optifine_entries = true\nskip_language_keys_identical_to_mcchanges = true\ninclude_unrecognized_asset_files = false"
		] {
			let (squash_options, ..) =
				crate::parse_options(&format!("pack_directory = 'in'\n{text}")).unwrap();
			let global = squash_options.global_options;

			assert!(
				global.skip_optifine_sky_entries_with_missing_images
					&& global.skip_unused_optifine_sky_images
					&& global.merge_identical_optifine_sky_images
					&& global.skip_unused_optifine_entries
					&& global.skip_language_keys_identical_to_mcchanges
					&& !global.include_unrecognized_asset_files
			);
		}
	}

	#[test]
	fn the_output_directory_is_read() {
		let mut options = table("bulk_input_directory = 'in'\nbulk_output_directory = 'C:\\out'\n");
		let bulk = split_fork_options(&mut options).unwrap().bulk.unwrap();

		assert_eq!(bulk.output_directory, Some(PathBuf::from("C:\\out")));
		assert_eq!(bulk.output_prefix, None);

		let error = split_fork_options(&mut table(
			"bulk_input_directory = 'in'\nbulk_output_directory = ' '\n"
		))
		.unwrap_err();
		assert!(error.contains("bulk_output_directory"), "{error}");

		let error = split_fork_options(&mut table("bulk_output_directory = 'out'\n")).unwrap_err();
		assert!(error.contains("bulk mode is off"), "{error}");
	}

	#[test]
	fn bulk_mode_has_defaults() {
		let mut options = table("bulk_input_directory = 'C:\\packs'\n");

		assert!(has_fork_options(&options));

		let bulk = split_fork_options(&mut options).unwrap().bulk.unwrap();

		assert_eq!(bulk.input_directory, PathBuf::from("C:\\packs"));
		assert_eq!(bulk.output_prefix, None);
		assert_eq!(bulk.output_directory, None);
		assert_eq!(bulk.output_suffix, "");
		assert!(!bulk.overwrite && bulk.backup && !bulk.dry_run);
		assert_eq!(bulk.report_file, None);
		assert_eq!(bulk.scan_depth, 32);
		assert!(bulk.archive_extensions.contains(&"7z".to_string()));
		assert!(!bulk.archive_extensions.contains(&"jar".to_string()));
		assert!(
			options.is_empty(),
			"every bulk option is removed from the table"
		);
	}

	#[test]
	fn bulk_options_are_read() {
		let mut options = table(
			"bulk_input_directory = 'in'\nbulk_output_prefix = ''\nbulk_output_suffix = '_small'\n\
			bulk_overwrite = true\nbulk_backup = false\nbulk_dry_run = true\nbulk_report_file = 'r.txt'\n\
			bulk_archive_extensions = ' .ZIP, tgz,,zip '\nbulk_scan_depth = 3\n"
		);
		let bulk = split_fork_options(&mut options).unwrap().bulk.unwrap();

		assert_eq!(bulk.output_prefix, Some(String::new()));
		assert_eq!(bulk.output_suffix, "_small");
		assert!(bulk.overwrite && !bulk.backup && bulk.dry_run);
		assert_eq!(bulk.report_file, Some(PathBuf::from("r.txt")));
		assert_eq!(bulk.archive_extensions, ["zip", "tgz"]);
		assert_eq!(bulk.scan_depth, 3);
	}

	#[test]
	fn bulk_options_without_the_directory_are_an_error() {
		let error = split_fork_options(&mut table("bulk_dry_run = true")).unwrap_err();

		assert!(
			error.contains("bulk_dry_run") && error.contains("bulk_input_directory"),
			"{error}"
		);
	}

	#[test]
	fn bad_bulk_values_are_rejected() {
		for text in [
			"bulk_input_directory = ''",
			"bulk_input_directory = 3",
			"bulk_input_directory = 'a'\nbulk_overwrite = 'yes'",
			"bulk_input_directory = 'a'\nbulk_output_prefix = 'x/y'",
			"bulk_input_directory = 'a'\nbulk_output_suffix = 'a:b'",
			"bulk_input_directory = 'a'\nbulk_archive_extensions = ''",
			"bulk_input_directory = 'a'\nbulk_archive_extensions = 'tar.gz'",
			"bulk_input_directory = 'a'\nbulk_scan_depth = 0",
			"bulk_input_directory = 'a'\nbulk_scan_depth = 257",
			"bulk_input_directory = 'a'\nbulk_report_file = ' '"
		] {
			assert!(split_fork_options(&mut table(text)).is_err(), "{text}");
		}
	}

	#[test]
	fn the_debug_log_is_off_unless_asked() {
		let mut options = table("pack_directory = 'pack'\n");

		assert_eq!(split_fork_options(&mut options).unwrap().log, None);

		let mut options = table("log = false\n");

		assert!(has_fork_options(&options));
		assert_eq!(split_fork_options(&mut options).unwrap().log, None);
		assert!(options.is_empty());
	}

	#[test]
	fn the_debug_log_can_have_a_file() {
		let mut options = table("log = true\n");

		assert_eq!(
			split_fork_options(&mut options).unwrap().log,
			Some(LogOptions { file: None })
		);

		let mut options = table("log = true\nlog_file = 'C:\\logs\\debug.txt'\n");

		assert_eq!(
			split_fork_options(&mut options).unwrap().log,
			Some(LogOptions {
				file: Some(PathBuf::from("C:\\logs\\debug.txt"))
			})
		);
		assert!(options.is_empty());
	}

	#[test]
	fn bad_debug_log_options_are_rejected() {
		for text in [
			"log = 'yes'",
			"log = true\nlog_file = 3",
			"log = true\nlog_file = ' '",
			"log_file = 'x.log'",
			"log = false\nlog_file = 'x.log'"
		] {
			assert!(split_fork_options(&mut table(text)).is_err(), "{text}");
		}
	}

	#[test]
	fn largest_values_do_not_overflow() {
		let mut options =
			table("archive_max_extracted_mib = 1048576\narchive_pack_search_depth = 16");

		assert_eq!(
			split_fork_options(&mut options),
			Ok(ForkOptions {
				archive_pack_search_depth: 16,
				archive_max_extracted_bytes: 1024 * 1024 * 1024 * 1024,
				mcchanges_download: true,
				mcchanges_nowifi: false,
				bulk: None,
				log: None
			})
		);
	}
}
