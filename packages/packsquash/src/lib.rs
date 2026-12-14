//! A Minecraft resource and data pack optimizer that aims to achieve the best possible compression,
//! which allows for efficient distribution and slightly improved load times in the game, at good speed.

#![feature(doc_cfg)]
#![feature(impl_trait_in_assoc_type)]
#![cfg_attr(windows, feature(windows_by_handle))]

use ahash::{HashMap, HashSet};
use itertools::Itertools;
use std::borrow::Cow;
use std::convert::Infallible;
use std::io::ErrorKind;
use std::panic;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::task::{Context, Poll};
use std::{io, time::SystemTime};

use enumset::EnumSet;
use futures::StreamExt;
use futures::future;
use thiserror::Error;
use tokio::io::AsyncSeek;
use tokio::io::BufReader;
use tokio::io::ReadBuf;
use tokio::sync::Semaphore;
use tokio::sync::mpsc::Sender;
use tokio::{fs::File, io::AsyncRead, runtime::Builder};

use bedrock_obfuscation::BedrockObfuscation;
use bedrock_pack::{BedrockFileKind, BedrockManifestError};
use bedrock_text::{BedrockText, BedrockTextOptions};
use config::ProcessedSquashOptions;
use debug_log::{detail, detail_error, error_chain};
use function_inliner::FunctionInliner;
use mcchanges::{LanguageFileReduction, McChanges, McChangesError, VersionDetection};
#[cfg(feature = "optifine")]
use optifine_sky::SkyImageOptimizer;
#[cfg(feature = "optifine")]
use optifine_unused::OptifineUnused;
use pack_metadata::{MetadataFixes, PackMetadata, PackMetadataError};
use squash_zip::{SquashZip, SquashZipError};

#[cfg(feature = "optifine")]
use crate::config::PropertiesFileOptions;
use crate::config::{
	AudioFileOptions, CommandFunctionFileOptions, CompressedCompoundNbtTagFileOptions,
	CustomFileOptions, FileOptions, JsonFileOptions, LegacyLanguageFileOptions, PngFileOptions,
	ShaderFileOptions, SquashOptions, ZipSpecConformanceLevel
};
use crate::pack_file::PackFileProcessData;
use crate::pack_file::asset_type::{
	PackFileAssetTypeMatcher, PackFileAssetTypeMatches, tweak_asset_types_mask_from_global_options
};
use crate::squash_zip::PreviousZipParseError;
pub use crate::squash_zip::relative_path::RelativePath;
use crate::vfs::{
	IteratorTraversalOptions, VfsPackFileIterEntry, VfsPackFileMetadata, VirtualFileSystem
};
pub use debug_log::TARGET as DEBUG_LOG_TARGET;
pub use debug_log::error_chain as describe_error_chain;

pub mod config;
pub mod pack_archive;
pub mod pause;
pub mod vfs;

mod bedrock_brarchive;
mod bedrock_fsb;
mod bedrock_obfuscation;
mod bedrock_pack;
mod bedrock_text;
mod bedrock_tga;
mod deobfuscation;
mod buffered_async_spooled_temp_file;
#[cfg(test)]
mod copy_as_is_tests;
mod debug_log;
mod function_inliner;
mod generic_files;
mod mcchanges;
#[cfg(feature = "optifine")]
mod optifine_sky;
#[cfg(feature = "optifine")]
mod optifine_unused;
#[cfg(test)]
mod optimise_mods_tests;
mod pack_file;
mod pack_metadata;
mod squash_zip;
mod zopfli_iterations_time_model;

/// A struct that represents a resource or data pack optimization operation with configuration
/// parameters known beforehand, which generates an output ZIP file.
///
/// This is a good starting  point for reading the API documentation. Once constructed, this
/// struct can be used to run one or several optimization operations  with the same configuration
/// on any pack, in an efficient manner.
pub struct PackSquasher;

#[cfg(test)]
static TEST_RUN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The mods that a pack uses, found by the folders that they read, with their names and folders.
#[cfg(any(feature = "optifine", feature = "mtr3"))]
fn found_mods(
	vfs: &impl vfs::VirtualFileSystem,
	pack_directory: &std::path::Path
) -> Vec<(config::MinecraftMod, &'static str, &'static str)> {
	let has = |folder: &str| {
		vfs.file_type(pack_directory.join(folder))
			.is_ok_and(|file_type| file_type.is_dir())
	};
	let mut found = Vec::new();

	#[cfg(feature = "optifine")]
	for folder in ["assets/minecraft/optifine", "assets/minecraft/mcpatcher"] {
		if has(folder) {
			found.push((config::MinecraftMod::Optifine, "OptiFine", folder));
			break;
		}
	}

	#[cfg(feature = "mtr3")]
	if has("assets/mtr") {
		found.push((
			config::MinecraftMod::MinecraftTransitRailway3,
			"Minecraft Transit Railway 3",
			"assets/mtr"
		));
	}

	found
}

impl PackSquasher {
	/// Creates a new [`PackSquasher`] struct that will squash packs.
	#[allow(clippy::new_without_default)] // It does not make much sense to have a default value
	pub fn new() -> Self {
		Self
	}

	/// Executes the squash operation configured by the specified options, reading pack files from
	/// the provided virtual file system, and waits for it to finish.
	///
	/// Client code can provide an optional channel to this method in the `pack_file_status_sender`
	/// parameter. Status updates of the squash operation will be sent to this channel, which the
	/// client code can use as it deems fit.
	///
	/// If this function returns successfully, it is guaranteed that an output ZIP file has been
	/// generated. If it does not, it should be noted that the caller may get more information about
	/// errors while processing particular pack files via the status updates channel, should they
	/// happen and that information be desired.
	///
	/// # Panics
	/// Reasonable client code can assume that this method does not panic. However, it should
	/// be noted that this method may temporarily set a panic hook to handle any panics that
	/// occur internally and then forward the panic information to the current panic hook,
	/// in order to fulfill its contract under any circumstances.
	///
	/// Therefore, to guarantee that this method produces the expected results, the panic hook
	/// should not be modified in any way while this method is executing.
	pub fn run<O: TryInto<ProcessedSquashOptions>>(
		&self,
		vfs: impl VirtualFileSystem + 'static,
		squash_options: O,
		pack_file_status_sender: Option<Sender<PackSquasherStatus>>
	) -> Result<(), PackSquasherError>
	where
		PackSquasherError: From<<O as TryInto<ProcessedSquashOptions>>::Error>
	{
		// The panic hook is global and must not change during a run, but tests share one process,
		// so runs take turns here.
		#[cfg(test)]
		let _test_run_lock = TEST_RUN_LOCK
			.lock()
			.unwrap_or_else(std::sync::PoisonError::into_inner);

		let mut options_holder = squash_options.try_into()?;

		// When reading from a pack directory that is not a directory, no files will be
		// processed. Avoid useless computation and help the user out by bailing out early
		// with a descriptive error message in that case.
		//
		// Note that program correctness cannot depend on these conditions staying true
		// during its execution. These checks are just meant to handle usage mistakes
		// promptly
		if !vfs
			.file_type(&options_holder.options.pack_directory)
			.map_or_else(|_| true, |file_type| file_type.is_dir())
		{
			return Err(PackSquasherError::InvalidFileType(
				"The pack directory path must refer to a directory, not a file"
			));
		}

		// On Windows and Linux (and probably most other POSIX OSes), writing to a directory
		// is an error, and we would try to do so after a maybe time-consuming optimization
		// process. Reading from a directory, at least on those platforms, is like reading from
		// an empty file, and we would try to do that if the previous ZIP file is to be reused.
		// Again, to avoid useless computation and help the user out, bail out early with
		// a descriptive error message. We assume that the path being "not a directory" is
		// good enough, as the remaining filesystem object types (named pipes, etc.) behave
		// like regular files, not directories.
		//
		// Note that program correctness cannot depend on these conditions staying true during
		// its execution. These checks are just meant to handle usage mistakes promptly
		let output_file_path = &options_holder.options.global_options.output_file_path;
		if vfs
			.file_type(output_file_path)
			.map_or_else(|_| false, |file_type| file_type.is_dir())
		{
			return Err(PackSquasherError::InvalidFileType(
				"The output file path must refer to a file, not a directory"
			));
		}

		let runtime = Builder::new_multi_thread()
			.worker_threads(options_holder.options.global_options.threads.get())
			// The actual number of blocking threads will be worker threads + 1 + this (1)
			.max_blocking_threads(1)
			.thread_name("packsquash-worker")
			// 2 MiB -> 4 MiB. Avoids stack overflow during Zopfli sometimes, even on Linux
			.thread_stack_size(4 * 1024 * 1024)
			.build()
			.unwrap();

		// Bedrock Edition packs are processed by different rules than Java Edition ones
		let is_bedrock = bedrock_pack::is_bedrock_pack(
			&vfs,
			&options_holder.options.pack_directory,
			options_holder.options.global_options.pack_edition
		);

		detail!(
			"Pack edition: {} (pack_edition option: {:?}). Pack directory: {}",
			if is_bedrock { "Bedrock" } else { "Java" },
			options_holder.options.global_options.pack_edition,
			options_holder.options.pack_directory.display()
		);

		if is_bedrock {
			// Bedrock's ZIP reader was not checked against the structures of the less strict
			// levels, so only the strictest is allowed.
			if !matches!(
				options_holder
					.options
					.global_options
					.zip_spec_conformance_level,
				ZipSpecConformanceLevel::Pedantic
			) {
				return Err(PackSquasherError::InvalidOptions(
					"Bedrock Edition packs require the \"pedantic\" zip_spec_conformance_level"
				));
			}

			// Java Edition quirks do not apply to Bedrock Edition
			options_holder
				.options
				.global_options
				.work_around_minecraft_quirks = EnumSet::empty();
		}

		let automatic_quirk_detection = options_holder
			.options
			.global_options
			.automatic_minecraft_quirks_detection;

		let automatic_asset_type_mask_detection = options_holder
			.options
			.global_options
			.automatic_asset_types_mask_detection;

		let copy_failed_files = options_holder.options.global_options.copy_failed_files;
		let fix_pack_metadata = options_holder.options.global_options.fix_pack_metadata;

		let read_pack_meta = !is_bedrock
			&& (automatic_quirk_detection
				|| automatic_asset_type_mask_detection
				|| options_holder
					.options
					.global_options
					.validate_pack_metadata_file);

		// By default, allow every known asset type to match pack files. This will be adjusted later
		// depending on the options and automatic asset type mask detection, if enabled
		let mut asset_types_mask = EnumSet::all();

		// Transparently modify the options before doing the actual processing we want to read the
		// pack metadata, either to validate it, use automatic quirk detection or detect an asset
		// type mask
		let (pack_layers, fixed_pack_meta) = read_pack_meta
			.then(|| {
				runtime.block_on(async {
					let read = if fix_pack_metadata {
						PackMetadata::read_and_fix(&vfs, &options_holder.options.pack_directory).await
					} else {
						PackMetadata::read(&vfs, &options_holder.options.pack_directory)
							.await
							.map(|pack_meta| (pack_meta, MetadataFixes::default()))
					};

					let (pack_meta, metadata_fixes) =
						match read {
							Ok(read) => read,
							Err(error) if copy_failed_files => {
								detail!("The pack metadata could not be used: {error}");

								if let Some(pack_file_status_sender) = &pack_file_status_sender {
									pack_file_status_sender
										.send(PackSquasherStatus::Notice(Cow::Owned(format!(
											"The pack metadata can not be used ({error}), so the game versions of the pack are not detected"
										))))
										.await
										.ok();
								}

								return Ok((
									HashMap::from_iter([(arcstr::literal!(""), HashSet::default())]),
									None
								));
							}
							Err(error) => return Err(error.into())
						};

					for fix in &metadata_fixes.fixes {
						detail!("pack.mcmeta fixed: {}", fix.detail);

						if let Some(pack_file_status_sender) = &pack_file_status_sender {
							pack_file_status_sender
								.send(PackSquasherStatus::Notice(Cow::Owned(format!(
									"pack.mcmeta fixed: {}",
									fix.summary
								))))
								.await
								.ok();
						}
					}

					if let Some(fixed_data) = &metadata_fixes.fixed_data {
						detail!(
							"pack.mcmeta: the original file has {} bytes, and the repaired file has {} bytes",
							metadata_fixes.original_len,
							fixed_data.len()
						);
					}

					let fixed_pack_meta: Option<Arc<[u8]>> =
						metadata_fixes.fixed_data.map(Into::into);

					if automatic_quirk_detection {
						let quirks = pack_meta.applicable_minecraft_quirks();

						detail!(
							"Minecraft quirks to work around, detected from the pack metadata: [{}]",
							quirks.iter().map(|quirk| quirk.as_str()).join(", ")
						);

						options_holder
							.options
							.global_options
							.work_around_minecraft_quirks = quirks;

						if let Some(pack_file_status_sender) = &pack_file_status_sender
							&& !quirks.is_empty()
						{
							let notice_message = format!(
								"Working around automatically detected Minecraft quirks: {}",
								quirks.iter().map(|quirk| quirk.as_str()).join(", ")
							);

							pack_file_status_sender
								.send(PackSquasherStatus::Notice(Cow::Owned(notice_message)))
								.await
								.ok();
						}
					}

					if automatic_asset_type_mask_detection {
						asset_types_mask = pack_meta.applicable_asset_type_mask();

						detail!(
							"Asset types that apply to the game versions of the pack metadata: {asset_types_mask:?}"
						);
					}

					Ok::<_, PackSquasherError>((pack_meta.layers, fixed_pack_meta))
				})
			})
			.transpose()?
			.unwrap_or_else(|| {
				// Default to no overlays (a single base layer) for matching asset types below
				(
					HashMap::from_iter([(arcstr::literal!(""), HashSet::default())]),
					None
				)
			});

		detail!(
			"Pack metadata was {}read. Pack layers (the root and the overlay directories): {:?}",
			if read_pack_meta { "" } else { "not " },
			pack_layers.keys().collect::<Vec<_>>()
		);

		if is_bedrock {
			let mut notices = vec!["Processing a Bedrock Edition pack".to_owned()];

			if options_holder
				.options
				.global_options
				.validate_pack_metadata_file
			{
				notices.extend(runtime.block_on(bedrock_pack::validate_manifest(
					&vfs,
					&options_holder.options.pack_directory
				))?);
			}

			if let Some(pack_file_status_sender) = &pack_file_status_sender {
				for notice in notices {
					runtime
						.block_on(
							pack_file_status_sender
								.send(PackSquasherStatus::Notice(Cow::Owned(notice)))
						)
						.ok();
				}
			}
		}

		#[cfg(any(feature = "optifine", feature = "mtr3"))]
		if options_holder.options.global_options.optimise_mods == config::OptimiseMods::Auto {
			let found = if is_bedrock {
				Vec::new()
			} else {
				found_mods(&vfs, &options_holder.options.pack_directory)
			};
			let mods = found
				.iter()
				.fold(EnumSet::empty(), |mods, (found, ..)| mods | *found);
			let text = if found.is_empty() {
				"optimise_mods is auto, and the pack has no folder of a supported mod, so only the vanilla files are optimized".to_string()
			} else {
				format!(
					"optimise_mods is auto, and it found {}",
					found
						.iter()
						.map(|(_, name, folder)| format!("{name} (the folder {folder})"))
						.collect::<Vec<_>>()
						.join(", ")
				)
			};

			detail!("{text}");

			if let Some(pack_file_status_sender) = &pack_file_status_sender {
				runtime
					.block_on(
						pack_file_status_sender.send(PackSquasherStatus::Notice(Cow::Owned(text)))
					)
					.ok();
			}

			options_holder.options.global_options.optimise_mods = config::OptimiseMods::Only(mods);
		}

		let expand_archives = is_bedrock
			&& !runtime.block_on(bedrock_pack::has_module_type(
				&vfs,
				&options_holder.options.pack_directory,
				"world_template"
			));
		let vfs = Arc::new(runtime.block_on(bedrock_brarchive::ExpandingVfs::new(
			vfs,
			&options_holder.options.pack_directory,
			expand_archives
		)));
		let asset_type_matcher = Arc::new(PackFileAssetTypeMatcher::new(
			tweak_asset_types_mask_from_global_options(
				asset_types_mask,
				&options_holder.options.global_options
			),
			pack_layers.keys()
		));
		let options_holder = Arc::new(options_holder);

		// Load the mcchanges pack, if configured, before processing any pack file. Doing
		// so here makes an unusable mcchanges pack fail the operation promptly
		let mcchanges = options_holder
			.options
			.global_options
			.mcchanges_path
			.as_deref()
			.map(|configured_path| {
				let global_options = &options_holder.options.global_options;

				// A folder that is not a mcchanges pack, but has the mcchanges jar with its exact name, is
				// accepted. The jar in it is used
				let (mcchanges_path, folder_notice) = match runtime.block_on(
					mcchanges::find_mcchanges_jar_in_directory(&*vfs, configured_path, is_bedrock)
				) {
					Some((jar_path, message)) => (jar_path, Some(message)),
					None => (configured_path.to_path_buf(), None)
				};
				let mcchanges_path = mcchanges_path.as_path();

				// With no game version (or empty), each file is compared with every version that
				// changed it. `auto` picks the version with the most identical files. Both need a
				// versioned mcchanges pack.
				let configured_version = global_options
					.mcchanges_version
					.as_deref()
					.filter(|version| !version.trim().is_empty());

				match configured_version {
					None => runtime
						.block_on(McChanges::open_any_version(&*vfs, mcchanges_path))
						.map(|mcchanges| (mcchanges, None, folder_notice)),
					Some(version) if version.trim().eq_ignore_ascii_case("auto") => runtime
						.block_on(McChanges::open_auto(
							&*vfs,
							mcchanges_path,
							&options_holder.options.pack_directory,
							IteratorTraversalOptions {
								ignore_system_and_hidden_files: global_options
									.ignore_system_and_hidden_files
							},
							true
						))
						.map(|(mcchanges, detection)| (mcchanges, detection, folder_notice)),
					Some(version) => runtime
						.block_on(McChanges::open(&*vfs, mcchanges_path, Some(version)))
						.map(|mcchanges| (mcchanges, None, folder_notice))
				}
			})
			.transpose()?;

		let mcchanges = mcchanges.map(|(mcchanges, detection, folder_notice)| {
			if let Some(pack_file_status_sender) = &pack_file_status_sender {
				for message in folder_notice
					.into_iter()
					.chain(detection.as_ref().map(VersionDetection::describe))
					.chain(mcchanges.compares_with_every_version().then(|| {
						"mcchanges_version is not set, so every pack file is compared with the file with the same path in every game version of the mcchanges pack that changed it, and is left out if it is identical to any of them. To compare with one game version, set mcchanges_version. To use the one version that matches the most files, set it to auto".to_string()
					}))
				{
					runtime
						.block_on(
							pack_file_status_sender
								.send(PackSquasherStatus::Notice(Cow::Owned(message)))
						)
						.ok();
				}
			}

			Arc::new(mcchanges)
		});

		// Find out which OptiFine custom sky images can be left out, if they are to be, and how
		// the sky entries need to change when images are merged
		#[cfg(feature = "optifine")]
		let sky_image_optimizer = {
			let global_options = &options_holder.options.global_options;
			let skip_unused_images = global_options.skip_unused_optifine_sky_images;
			let merge_identical_images = global_options.merge_identical_optifine_sky_images;
			let skip_missing_image_entries =
				global_options.skip_optifine_sky_entries_with_missing_images;

			(!is_bedrock
				&& (skip_unused_images || merge_identical_images || skip_missing_image_entries)
				&& global_options
					.optimise_mods
					.mods()
					.contains(config::MinecraftMod::Optifine))
			.then(|| {
				runtime.block_on(SkyImageOptimizer::scan(
					&*vfs,
					&options_holder.options.pack_directory,
					IteratorTraversalOptions {
						ignore_system_and_hidden_files: global_options.ignore_system_and_hidden_files
					},
					skip_unused_images,
					merge_identical_images,
					skip_missing_image_entries
				))
			})
			.map(Arc::new)
		};

		#[cfg(feature = "optifine")]
		let optifine_unused = {
			let global_options = &options_holder.options.global_options;

			(!is_bedrock
				&& global_options.skip_unused_optifine_entries
				&& global_options
					.optimise_mods
					.mods()
					.contains(config::MinecraftMod::Optifine))
			.then(|| {
				runtime.block_on(OptifineUnused::scan(
					&*vfs,
					&options_holder.options.pack_directory,
					IteratorTraversalOptions {
						ignore_system_and_hidden_files: global_options.ignore_system_and_hidden_files
					}
				))
			})
			.map(Arc::new)
		};

		#[cfg(feature = "optifine")]
		if let (Some(optifine_unused), Some(pack_file_status_sender)) =
			(&optifine_unused, &pack_file_status_sender)
		{
			for notice in optifine_unused.notices() {
				runtime
					.block_on(
						pack_file_status_sender
							.send(PackSquasherStatus::Notice(Cow::Owned(notice.clone())))
					)
					.ok();
			}
		}

		let function_inliner = (!is_bedrock
			&& options_holder.options.global_options.inline_functions)
			.then(|| {
				runtime.block_on(FunctionInliner::scan(
					&*vfs,
					&options_holder.options.pack_directory,
					IteratorTraversalOptions {
						ignore_system_and_hidden_files: options_holder
							.options
							.global_options
							.ignore_system_and_hidden_files
					}
				))
			})
			.map(Arc::new);

		if let (Some(function_inliner), Some(pack_file_status_sender)) =
			(&function_inliner, &pack_file_status_sender)
		{
			for notice in function_inliner.notices() {
				runtime
					.block_on(
						pack_file_status_sender
							.send(PackSquasherStatus::Notice(Cow::Owned(notice.clone())))
					)
					.ok();
			}
		}

		let bedrock_world_template = is_bedrock
			&& runtime.block_on(bedrock_pack::has_module_type(
				&*vfs,
				&options_holder.options.pack_directory,
				"world_template"
			));
		let bedrock_obfuscation = (is_bedrock
			&& !bedrock_world_template
			&& (options_holder.options.global_options.bedrock_obfuscation
				|| options_holder.options.global_options.bedrock_remove_unused)
			&& runtime.block_on(bedrock_pack::has_module_type(
				&*vfs,
				&options_holder.options.pack_directory,
				"resources"
			)))
		.then(|| {
			runtime.block_on(BedrockObfuscation::scan(
				&*vfs,
				&options_holder.options.pack_directory,
				IteratorTraversalOptions {
					ignore_system_and_hidden_files: options_holder
						.options
						.global_options
						.ignore_system_and_hidden_files
				},
				options_holder.options.global_options.bedrock_obfuscation,
				options_holder.options.global_options.bedrock_remove_unused
			))
		})
		.map(Arc::new);

		if let (Some(notice), Some(pack_file_status_sender)) = (
			bedrock_obfuscation
				.as_ref()
				.and_then(|obfuscation| obfuscation.notice()),
			&pack_file_status_sender
		) {
			runtime
				.block_on(
					pack_file_status_sender.send(PackSquasherStatus::Notice(Cow::Owned(notice)))
				)
				.ok();
		}
		let bedrock_text = (is_bedrock && !bedrock_world_template)
			.then(|| {
				runtime.block_on(BedrockText::scan(
					&*vfs,
					&options_holder.options.pack_directory,
					IteratorTraversalOptions {
						ignore_system_and_hidden_files: options_holder
							.options
							.global_options
							.ignore_system_and_hidden_files
					},
					{
						let global_options = &options_holder.options.global_options;

						BedrockTextOptions {
							minify_functions: global_options.bedrock_minify_functions,
							minify_lang_files: global_options.bedrock_minify_lang,
							minify_scripts: global_options.bedrock_minify_scripts,
							convert_wav: global_options.bedrock_wav_to_ogg,
							convert_tga: global_options.bedrock_tga_to_png,
							remove_vanilla_copies: global_options.bedrock_remove_vanilla_copies,
							convert_fsb: global_options.bedrock_fsb_to_ogg,
							brarchive: global_options.bedrock_brarchive
						}
					}
				))
			})
			.map(Arc::new);

		if let (Some(bedrock_text), Some(pack_file_status_sender)) =
			(&bedrock_text, &pack_file_status_sender)
		{
			for notice in bedrock_text.notices() {
				runtime
					.block_on(
						pack_file_status_sender
							.send(PackSquasherStatus::Notice(Cow::Owned(notice.clone())))
					)
					.ok();
			}
		}

		// Tell the user what was found about the custom sky entries
		#[cfg(feature = "optifine")]
		if let (Some(sky_image_optimizer), Some(pack_file_status_sender)) =
			(&sky_image_optimizer, &pack_file_status_sender)
		{
			for notice in sky_image_optimizer.notices() {
				runtime
					.block_on(
						pack_file_status_sender
							.send(PackSquasherStatus::Notice(Cow::Owned(notice.clone())))
					)
					.ok();
			}
		}

		runtime.block_on(async {
			let pack_file_iter = vfs.file_iterator(
				&options_holder.options.pack_directory,
				IteratorTraversalOptions {
					ignore_system_and_hidden_files: options_holder
						.options
						.global_options
						.ignore_system_and_hidden_files
				}
			);

			let squashzip_settings = options_holder
				.options
				.global_options
				.as_squash_zip_settings();

			// Open the previous ZIP file and buffer it, if possible. Bail out if any I/O
			// error happens, except if the file does not exist, which is a normal condition
			let previous_zip = if squashzip_settings.store_squash_time {
				match File::open(&options_holder.options.global_options.output_file_path).await {
					Ok(file) => Some(BufReader::new(file)),
					Err(err) if err.kind() == ErrorKind::NotFound => None,
					Err(err) => return Err(err.into())
				}
			} else {
				None
			};

			let squash_zip = Arc::new(
				match SquashZip::new(previous_zip, squashzip_settings).await {
					Ok(squash_zip) => squash_zip,
					Err((SquashZipError::PreviousZipParseError(err), squashzip_settings)) => {
						// Something went wrong while reading the previous ZIP. We can continue the
						// optimization process, albeit with reduced performance. Warn the user about
						// that and try again without using a previous ZIP
						if let Some(pack_file_status_sender) = &pack_file_status_sender {
							pack_file_status_sender
								.send(PackSquasherStatus::Warning(
									PackSquasherWarning::UnusablePreviousZip(err)
								))
								.await
								.ok();
						}

						SquashZip::new(None, squashzip_settings)
							.await
							.map_err(|(err, _)| err)?
					}
					Err((err, _)) => return Err(err.into())
				}
			);

			if is_bedrock
				&& !bedrock_world_template
				&& options_holder.options.global_options.bedrock_brarchive
			{
				squash_zip.enable_brarchive();
			}

			let mut pack_file_tasks = Vec::with_capacity(squash_zip.previous_file_count());

			// Instantiate a semaphore that will help us limit the number of in-flight tasks.
			// This is needed because if we spawn those tasks faster than we finish them we
			// may end up opening a lot of files, needlessly consuming resources
			let in_flight_tasks_semaphore = Arc::new(Semaphore::new(
				options_holder.options.global_options.threads.get() * 2
			));

			#[cfg(unix)]
			{
				let maximum_in_flight_tasks_count =
					in_flight_tasks_semaphore.available_permits() as u64;

				// On Unix-like systems, exceeding open file limits may be a concern on multi-socket
				// motherboards with high-end CPUs, or very constrained environments. In general, we
				// need to open:
				// - 3 files per task: the pack file itself, and two temporary files.
				// - 2 files for the output file and the previous file.
				// - 10 files for OsFilesystem VFS operation.
				let maximum_open_files_count = maximum_in_flight_tasks_count * 3 + 2 + 10;

				// Ask the OS for a higher limit to satisfy our concurrency demands
				let actual_open_files_limit =
					rlimit::increase_nofile_limit(maximum_open_files_count)?;

				// If our request couldn't be satisfied, it is because we requested a too high limit.
				// Throttle concurrency to stay below the limit
				if actual_open_files_limit < maximum_open_files_count {
					let maximum_semaphore_permits = std::cmp::max(
						actual_open_files_limit.saturating_sub(2).saturating_sub(10) / 3,
						1 // Spawn at least a task at a time to avoid a deadlock
					);
					let semaphore_permits_diff =
						(maximum_in_flight_tasks_count - maximum_semaphore_permits) as u32;

					// Adjust the number of semaphore permits accordingly
					in_flight_tasks_semaphore
						.acquire_many(semaphore_permits_diff)
						.await
						.unwrap()
						.forget();

					if let Some(tx) = &pack_file_status_sender {
						tx.send(PackSquasherStatus::Warning(
							PackSquasherWarning::ConcurrencyLimitedDueToOpenFdLimits
						))
						.await
						.ok();
					}
				}
			}

			let idle_permits = in_flight_tasks_semaphore.available_permits();

			let pack_file_optimization_failed = Arc::new(AtomicBool::new(false));

			// To shield ourselves against pack file tasks that may panic, even if they shouldn't
			// do so, install a temporary panic hook that will register the pack file optimization
			// as failed and then invoke the already registered hook. This will "leak" two `Arc`s
			// in case we don't get to restore the previous panic hook, but if that's the case
			// then we will propagate the panic to the caller, which will probably not care about
			// this anyway. This "leak" lasts until the hook is set again, because the reference
			// count then drops to zero
			let previous_panic_hook = Arc::new(panic::take_hook());
			panic::set_hook({
				let pack_file_optimization_failed = Arc::clone(&pack_file_optimization_failed);
				let previous_panic_hook = Arc::clone(&previous_panic_hook);

				Box::new(move |panic_info| {
					pack_file_optimization_failed.store(true, Ordering::Release);
					previous_panic_hook(panic_info);
				})
			});

			// In the current thread, dispatch a task for each pack file, that may execute
			// in any thread of the Tokio runtime
			for pack_file_data in pack_file_iter {
				// Wait here while a pause is requested. The files in progress finish first, so the
				// output stays valid, and the pause lasts as long as the request does
				while pause::requested() && !pack_file_optimization_failed.load(Ordering::Acquire) {
					pause::set_idle(in_flight_tasks_semaphore.available_permits() == idle_permits);
					std::thread::sleep(std::time::Duration::from_millis(50));
				}

				pause::set_idle(false);

				// Stop iterating over pack files if something went wrong processing one of them.
				// Use an acquire ordering to force happens-before relationships which ensure that
				// any value stored by other threads is read promptly by this thread
				if pack_file_optimization_failed.load(Ordering::Acquire) {
					break;
				}

				let options_holder = Arc::clone(&options_holder);
				let asset_type_matcher = Arc::clone(&asset_type_matcher);
				let squash_zip = Arc::clone(&squash_zip);
				let vfs = Arc::clone(&vfs);
				let mcchanges = mcchanges.clone();
				let fixed_pack_meta = fixed_pack_meta.clone();
				let function_inliner = function_inliner.clone();
				let bedrock_text = bedrock_text.clone();
				let bedrock_obfuscation = bedrock_obfuscation.clone();
				#[cfg(feature = "optifine")]
				let sky_image_optimizer = sky_image_optimizer.clone();
				#[cfg(feature = "optifine")]
				let optifine_unused = optifine_unused.clone();

				let in_flight_tasks_semaphore = Arc::clone(&in_flight_tasks_semaphore);
				let pack_file_optimization_failed = Arc::clone(&pack_file_optimization_failed);
				let pack_file_status_sender = pack_file_status_sender.clone();
				let include_unrecognized_asset_files = !is_bedrock
					&& options_holder
						.options
						.global_options
						.include_unrecognized_asset_files;

				// Acquire a task permit before spawning it, and send it to the task. This
				// stops iteration of the VFS if it is going too fast relative to the
				// processing speed
				let task_permit = in_flight_tasks_semaphore.acquire_owned().await.unwrap();

				pack_file_tasks.push(runtime.spawn(async move {
					let pack_file_data = match pack_file_data {
						Ok(data) => data,
						Err(err) => {
							detail_error!("Could not read the pack directory: {}", error_chain(&err));

							if let Some(tx) = pack_file_status_sender {
								tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
									path: RelativePath::from_inner(Cow::Borrowed("-")),
									optimization_strategy: Cow::Borrowed("Pack directory scan error"),
									optimization_error: Some(err.to_string()),
									skipped: false,
									intentionally_skipped: false
								}))
								.await
								.ok();
							}

							pack_file_optimization_failed.store(true, Ordering::Release);
							return;
						}
					};

					detail!(
						"Pack file {} found at {} ({})",
						pack_file_data.relative_path.as_str(),
						pack_file_data.file_path.display(),
						std::fs::metadata(&pack_file_data.file_path).map_or_else(
							|error| format!("the size could not be read: {error}"),
							|metadata| format!("{} bytes", metadata.len())
						)
					);

					// Files identical to the mcchanges pack are left out first, so no time goes
					// into optimizing them.
					if let Some(mcchanges) = &mcchanges
						&& mcchanges.is_redundant(&*vfs, &pack_file_data).await
					{
						if let Some(tx) = pack_file_status_sender {
							tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
								path: pack_file_data.relative_path,
								optimization_strategy: Cow::Borrowed(
									"Identical to the mcchanges pack"
								),
								optimization_error: None,
								skipped: true,
								intentionally_skipped: true
							}))
							.await
							.ok();
						}

						return;
					}

					// Files that the options ask to copy as-is are never modified by the options below
					let copy_as_is = options_holder
						.file_options_globs
						.matches(&*pack_file_data.relative_path)
						.into_iter()
						.any(|i| {
							matches!(
								options_holder.options.file_options[i],
								FileOptions::CustomFileOptions(CustomFileOptions {
									copy_as_is: true,
									..
								})
							)
						});

					// Remove the language keys that the mcchanges pack already provides. This
					// replaces the data that is read from the pack file by the reduced data
					let mut file_data_override: Option<Arc<[u8]>> = None;
					if let Some(mcchanges) = &mcchanges
						&& !copy_as_is
						&& options_holder
							.options
							.global_options
							.skip_language_keys_identical_to_mcchanges
					{
						match mcchanges.reduce_language_file(&*vfs, &pack_file_data).await {
							LanguageFileReduction::Unchanged => {}
							LanguageFileReduction::Redundant => {
								detail!(
									"{}: every language key has the same value as in the mcchanges pack, so the file is left out",
									pack_file_data.relative_path.as_str()
								);

								if let Some(tx) = pack_file_status_sender {
									tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
										path: pack_file_data.relative_path,
										optimization_strategy: Cow::Borrowed(
											"Every language key is identical to the mcchanges pack"
										),
										optimization_error: None,
										skipped: true,
										intentionally_skipped: true
									}))
									.await
									.ok();
								}

								return;
							}
							LanguageFileReduction::Reduced { data } => {
								detail!(
									"{}: language keys with the same value as in the mcchanges pack were removed, the file now has {} bytes",
									pack_file_data.relative_path.as_str(),
									data.len()
								);

								file_data_override = Some(data.into());
							}
						}
					}

					// The pack metadata file is replaced by its repaired version, if it was repaired
					if let Some(fixed_pack_meta) = &fixed_pack_meta
						&& file_data_override.is_none()
						&& pack_file_data.relative_path.as_str() == "pack.mcmeta"
					{
						detail!("pack.mcmeta: the repaired file replaces the original");

						file_data_override = Some(Arc::clone(fixed_pack_meta));
					}

					#[cfg(feature = "optifine")]
					if let Some(optifine_unused) = &optifine_unused
						&& let Some(skip_reason) =
							optifine_unused.skip_reason(pack_file_data.relative_path.as_str())
					{
						detail!(
							"{}: left out by optifine_unused: {skip_reason}",
							pack_file_data.relative_path.as_str()
						);

						if let Some(tx) = pack_file_status_sender {
							tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
								path: pack_file_data.relative_path,
								optimization_strategy: Cow::Borrowed(skip_reason),
								optimization_error: None,
								skipped: true,
								intentionally_skipped: true
							}))
							.await
							.ok();
						}

						return;
					}

					if let Some(bedrock_text) = &bedrock_text
						&& !copy_as_is
						&& let Some(rewritten) = bedrock_text.rewritten(pack_file_data.relative_path.as_str())
					{
						detail!(
							"{}: the text of the file is minified",
							pack_file_data.relative_path.as_str()
						);

						file_data_override = Some(rewritten);
					}

					if let Some(bedrock_obfuscation) = &bedrock_obfuscation
						&& !copy_as_is
						&& let Some(rewritten) =
							bedrock_obfuscation.rewritten(pack_file_data.relative_path.as_str())
					{
						detail!(
							"{}: the references to renamed files are updated",
							pack_file_data.relative_path.as_str()
						);

						file_data_override = Some(rewritten);
					}

					if let Some(function_inliner) = &function_inliner {
						let relative_path = pack_file_data.relative_path.as_str();

						if let Some(skip_reason) = function_inliner.skip_reason(relative_path) {
							detail!("{relative_path}: left out by inline_functions: {skip_reason}");

							if let Some(tx) = pack_file_status_sender {
								tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
									path: pack_file_data.relative_path,
									optimization_strategy: Cow::Borrowed(skip_reason),
									optimization_error: None,
									skipped: true,
									intentionally_skipped: true
								}))
								.await
								.ok();
							}

							return;
						}

						if !copy_as_is && let Some(rewritten) = function_inliner.rewritten(relative_path) {
							detail!("{relative_path}: the calls to inlined functions are replaced by their commands");

							file_data_override = Some(rewritten);
						}
					}

					#[cfg(feature = "optifine")]
					if let Some(sky_image_optimizer) = &sky_image_optimizer {
						let relative_path = pack_file_data.relative_path.as_str();

						if let Some(skip_reason) = sky_image_optimizer.skip_reason(relative_path) {
							detail!("{relative_path}: left out by the OptiFine sky options: {skip_reason}");

							if let Some(tx) = pack_file_status_sender {
								tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
									path: pack_file_data.relative_path,
									optimization_strategy: Cow::Borrowed(skip_reason),
									optimization_error: None,
									skipped: true,
									intentionally_skipped: true
								}))
								.await
								.ok();
							}

							return;
						}

						// Custom sky entries that mention merged images must use the image
						// that was kept instead
						if !copy_as_is
							&& let Some(rewritten_entry) =
								sky_image_optimizer.rewritten_entry(relative_path)
						{
							detail!(
								"{relative_path}: the OptiFine sky entry is rewritten to use the images that were kept after merging identical ones"
							);

							file_data_override = Some(rewritten_entry);
						}
					}

					// Bedrock Edition packs have their own file classification
					let bedrock_file_kind = is_bedrock.then(|| {
						BedrockFileKind::of(
							pack_file_data.relative_path.as_str(),
							options_holder.options.global_options.skip_pack_icon,
							options_holder.options.global_options.bedrock_minify_manifest,
							bedrock_world_template,
							options_holder.options.global_options.bedrock_wav_to_ogg
								&& bedrock_text.as_ref().is_some_and(|text| {
									!text.keeps_wav(pack_file_data.relative_path.as_str())
								}),
							bedrock_text.as_ref().is_some_and(|text| {
								text.converts_tga(pack_file_data.relative_path.as_str())
							}),
							bedrock_text.as_ref().is_some_and(|text| {
								text.converts_fsb(pack_file_data.relative_path.as_str())
							})
						)
						.rounded(
							pack_file_data.relative_path.as_str(),
							options_holder.options.global_options.round_numbers
						)
						.obfuscated(
							pack_file_data.relative_path.as_str(),
							options_holder.options.global_options.bedrock_obfuscation
						)
					});

					let output_path = bedrock_obfuscation
						.as_ref()
						.and_then(|obfuscation| obfuscation.renamed(pack_file_data.relative_path.as_str()))
						.map(|path| RelativePath::from_inner(path.to_owned()));

					let left_out_reason = if bedrock_file_kind == Some(BedrockFileKind::ExcludedPackIcon) {
						Some("Pack icon left out")
					} else if bedrock_obfuscation.as_ref().is_some_and(|obfuscation| {
						obfuscation.is_unused(pack_file_data.relative_path.as_str())
					}) {
						Some("Unused file left out")
					} else if bedrock_text.as_ref().is_some_and(|text| {
						text.is_vanilla_copy(pack_file_data.relative_path.as_str())
					}) {
						Some("Identical to the vanilla file, left out")
					} else {
						None
					};

					if let Some(left_out_reason) = left_out_reason {
						if let Some(tx) = pack_file_status_sender {
							tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
								optimization_strategy: Cow::Borrowed(left_out_reason),
								path: pack_file_data.relative_path,
								optimization_error: None,
								skipped: true,
								intentionally_skipped: true
							}))
							.await
							.ok();
						}

						return;
					}

					let have_default_options;
					let asset_type_matches = if let Some(bedrock_file_kind) = bedrock_file_kind {
						// Bedrock Edition defaults are tried separately below, as they differ from
						// the Java Edition ones
						have_default_options = false;
						bedrock_file_kind.asset_type_matches()
					} else {
						let asset_type_matches =
							asset_type_matcher.matches_for(&pack_file_data.relative_path);

						if !asset_type_matches.is_empty() {
							// Use the found matches. Every matched asset type has default options
							// if none are specified in the options file
							have_default_options = true;
							asset_type_matches
						} else {
							// Consider a tentative match for a custom asset, which must be specified
							// in the file options. As such, there are no default options
							have_default_options = false;
							PackFileAssetTypeMatches::of_custom_asset_type()
						}
					};

					detail!(
						"{}: asset types that match its path: {:?}{}",
						pack_file_data.relative_path.as_str(),
						asset_type_matches,
						if have_default_options {
							"; default options can be used"
						} else {
							"; no default options, the options file has to set them"
						}
					);

					/// Ergonomic wrapper for `match_and_process_pack_file`.
					macro_rules! try_process_with_file_options {
						($file_options:expr) => {
							match_and_process_pack_file(
								&options_holder.options,
								$file_options.map(|file_options| {
									file_options.tweak_from_global_options(
										&options_holder.options.global_options
									)
								}),
								&*squash_zip,
								&*vfs,
								&asset_type_matches,
								&pack_file_data,
								output_path.as_ref(),
								file_data_override.as_ref(),
								&*pack_file_optimization_failed,
								pack_file_status_sender.as_ref()
							)
							.await
						};
					}

					// Try to match configuration-provided file settings and process the pack file
					// with those. The first match that contains settings for this pack file type
					// "wins"
					for i in options_holder
						.file_options_globs
						.matches(&*pack_file_data.relative_path)
					{
						let file_options = options_holder.options.file_options[i];

						detail!(
							"{}: trying the file options of the glob {:?}",
							pack_file_data.relative_path.as_str(),
							options_holder
								.options
								.file_options
								.get_index(i)
								.map(|(glob, _)| glob.as_str())
						);

						if try_process_with_file_options!(Some(file_options)) {
							return;
						}

						detail!(
							"{}: the file options of the glob {:?} do not fit this kind of file",
							pack_file_data.relative_path.as_str(),
							options_holder
								.options
								.file_options
								.get_index(i)
								.map(|(glob, _)| glob.as_str())
						);
					}

					// If we get here, this pack file either did not match any file settings,
					// in which case we should try defaults, or the file settings it matched
					// were not appropriate for its type (i.e. all matches were for JSON files,
					// but this is an audio file), in which case we should try defaults too
					if let Some(default_file_options) =
						bedrock_file_kind.and_then(BedrockFileKind::default_file_options)
						&& try_process_with_file_options!(Some(default_file_options))
					{
						return;
					}

					if have_default_options {
						for default_file_options in [
							Some(FileOptions::JsonFileOptions(JsonFileOptions::default())),
							Some(FileOptions::AudioFileOptions(AudioFileOptions::default())),
							Some(FileOptions::PngFileOptions(PngFileOptions::default())),
							#[cfg(feature = "optifine")]
							Some(FileOptions::PropertiesFileOptions(
								PropertiesFileOptions::default()
							)),
							Some(FileOptions::ShaderFileOptions(ShaderFileOptions::default())),
							Some(FileOptions::LegacyLanguageFileOptions(
								LegacyLanguageFileOptions::default()
							)),
							Some(FileOptions::CommandFunctionFileOptions(
								CommandFunctionFileOptions::default()
							)),
							Some(FileOptions::CompressedCompoundNbtTagFileOptions(
								CompressedCompoundNbtTagFileOptions::default()
							)),
							None
						] {
							if try_process_with_file_options!(default_file_options) {
								return;
							}
						}
					}

					// Unrecognized files inside a folder of `assets` can be kept, because mods
					// may read them. They are copied as they are, like forced files.
					if include_unrecognized_asset_files
						&& pack_file_data
							.relative_path
							.as_str()
							.strip_prefix("assets/")
							.is_some_and(|in_namespace| in_namespace.contains('/'))
						&& match_and_process_pack_file(
							&options_holder.options,
							Some(FileOptions::CustomFileOptions(CustomFileOptions {
								force_include: true,
								..Default::default()
							})),
							&*squash_zip,
							&*vfs,
							&PackFileAssetTypeMatches::of_custom_asset_type(),
							&pack_file_data,
							output_path.as_ref(),
							file_data_override.as_ref(),
							&pack_file_optimization_failed,
							pack_file_status_sender.as_ref()
						)
						.await
					{
						detail!(
							"{}: kept as it is, because keep_unknown_files is on",
							pack_file_data.relative_path.as_str()
						);

						return;
					}

					detail!(
						"{}: no file options or defaults fit it, so it is skipped",
						pack_file_data.relative_path.as_str()
					);

					// Finally, if we get here, we did not process this pack file because
					// it really is not a pack file, or we want to skip it. Tell caller we
					// skipped it
					if let Some(tx) = pack_file_status_sender {
						tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
							path: pack_file_data.relative_path,
							optimization_strategy: Cow::Borrowed("Skipped"),
							optimization_error: None,
							skipped: true,
							intentionally_skipped: false
						}))
						.await
						.ok();
					}

					// We're done with this pack file. Release the permit
					drop(task_permit);
				}));
			}

			// Now wait for every pack file task to finish, including those who panic,
			// so the ZIP file is complete if everything went fine, or any pending work
			// is done if not
			for join_handle in pack_file_tasks {
				join_handle.await.ok();
			}

			// Everything's done, so restore the previous panic hook
			drop(panic::take_hook());
			panic::set_hook(match Arc::try_unwrap(previous_panic_hook) {
				Ok(hook) => hook,
				Err(_) => panic!("Unexpected number of strong references to the panic hook")
			});

			// Do not try to finish the ZIP file if something went wrong. We can't rely
			// on a local variable that indicates whether the loop exited early because
			// it may be finished by the time this is set to true, so do the atomic
			// access. The ordering can't be relaxed because awaiting a join handle
			// is not documented to guarantee any synchronization (maybe the thread that
			// ran the task is still alive in the pool)
			if pack_file_optimization_failed.load(Ordering::Acquire) {
				return Err(PackSquasherError::PackFileError);
			}

			// Notify that we are about to finish the ZIP file
			if let Some(tx) = &pack_file_status_sender {
				tx.send(PackSquasherStatus::ZipFinish).await.ok();
			}

			// At this point we have only our strong reference to squash_zip, because
			// we have just waited for the pack file tasks to conclude, and each task
			// held one strong reference
			match Arc::try_unwrap(squash_zip) {
				Ok(squash_zip) => {
					squash_zip
						.finish(&options_holder.options.global_options.output_file_path)
						.await?
				}
				Err(_) => panic!("Unexpected number of strong references to SquashZip")
			};

			// Finally, send warnings about relevant conditions
			if let Some(tx) = pack_file_status_sender
				&& let Some(system_time_sanitizer) = LazyLock::get(&squash_zip::SYSTEM_TIME_SANITIZER)
			{
				if system_time_sanitizer.using_predictable_key() {
					tx.send(PackSquasherStatus::Warning(
						PackSquasherWarning::PredictableSystemTimeSanitizationKey
					))
					.await
					.ok();
				}

				if system_time_sanitizer.using_volatile_key() {
					tx.send(PackSquasherStatus::Warning(
						PackSquasherWarning::VolatileSystemTimeSanitizationKey
					))
					.await
					.ok();
				}
			}

			Ok(())
		})
	}
}

/// An error that may occur during a pack squashing operation.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum PackSquasherError {
	/// Thrown when an invalid file glob pattern was found in the file options.
	#[error("Invalid file glob pattern: {0}")]
	InvalidFileGlobPattern(#[from] globset::Error),
	/// Thrown when a I/O error occurs during the operation.
	#[error("I/O error: {0}")]
	IoError(#[from] io::Error),
	/// Thrown when the pack directory is not a directory, or the output file
	/// path is a directory.
	#[error("Invalid file type: {0}")]
	InvalidFileType(&'static str),
	/// Thrown when some error occurs in a ZIP file operation.
	#[error("Error while performing a ZIP file operation: {0}")]
	SquashZip(#[from] SquashZipError),
	/// Thrown when some error occurs while processing a pack file. More detailed
	/// information about it can be obtained by reading the corresponding status
	/// update.
	#[error("An error occurred while processing a pack file")]
	PackFileError,
	/// Thrown when an error happened while parsing the pack metadata manifest,
	/// which defines some basic characteristics of a pack.
	#[error("Pack metadata error: {0}")]
	PackMetadataError(#[from] PackMetadataError),
	/// Thrown when the mcchanges pack, which pack files are compared with to leave out
	/// redundant ones, could not be loaded.
	#[error("McChanges pack error: {0}")]
	McChangesError(#[from] McChangesError),
	/// Thrown when the manifest of a Bedrock Edition pack can't be read, or is not valid.
	#[error("Bedrock pack manifest error: {0}")]
	BedrockManifestError(#[from] BedrockManifestError),
	/// Thrown when the options are not appropriate for the pack being processed.
	#[error("Invalid options: {0}")]
	InvalidOptions(&'static str)
}

impl From<Infallible> for PackSquasherError {
	fn from(x: Infallible) -> Self {
		match x {}
	}
}

/// Warnings that [`PackSquasher`] may emit while running a squash operation
/// to notify about conditions that may require some attention, because they
/// might signal some potential problem.
///
/// Although these warnings are currently emitted just before starting and
/// finishing the squash operation, that behavior is subject to change in the
/// future, so it shouldn't be relied upon.
#[non_exhaustive]
pub enum PackSquasherWarning {
	/// The previously generated ZIP file will not be used to speed up pack
	/// processing, because some error occurred while parsing it. These errors
	/// are usually caused due to the system identifier changing, a previously
	/// failed optimization process, or using different PackSquash versions.
	UnusablePreviousZip(PreviousZipParseError),
	/// A predictable key was used to encrypt system time data, which can render
	/// that data easier to decrypt.
	PredictableSystemTimeSanitizationKey,
	/// The key used to encrypt system time data may change in the future even if
	/// no targeted action by the user to explicitly change it is done.
	VolatileSystemTimeSanitizationKey,
	/// The number of parallel tasks used to process pack files was limited
	/// due to limits on the number of concurrent open file descriptors.
	#[cfg(unix)]
	ConcurrencyLimitedDueToOpenFdLimits
}

/// A status message concerning an in-progress squash operation.
#[non_exhaustive]
pub enum PackSquasherStatus {
	/// A pack file was processed in some way, either successfully or not.
	PackFileProcessed(PackFileStatus),
	/// Every pack file was processed, and the output ZIP file is being
	/// finished up.
	ZipFinish,
	/// An informational message that does not indicate a potential problem.
	Notice(Cow<'static, str>),
	/// A condition about the squash operation that may indicate a potential
	/// problem.
	Warning(PackSquasherWarning)
}

/// Status message that represents that a pack file was processed in some way,
/// successfully or not.
pub struct PackFileStatus {
	path: RelativePath<'static>,
	optimization_strategy: Cow<'static, str>,
	optimization_error: Option<String>,
	skipped: bool,
	intentionally_skipped: bool
}

impl PackFileStatus {
	/// Gets the relative path of the pack file that was processed.
	pub const fn path(&self) -> &RelativePath<'static> {
		&self.path
	}

	/// Gets the optimization strategy that was applied to this file. The string
	/// returned by this method is guaranteed to be user-friendly, but it is not
	/// advised to match patterns against it, because these strings may change
	/// between releases.
	pub fn optimization_strategy(&self) -> &str {
		self.optimization_strategy.as_ref()
	}

	/// Gets the error that occurred while optimizing this file. If an error
	/// did not happen, this returns `None`. Like the string returned by the
	/// `optimization_strategy` method, it is user-friendly, and it may change
	/// between versions.
	pub fn optimization_error(&self) -> Option<&str> {
		self.optimization_error.as_deref()
	}

	/// Checks whether this file was processed successfully, but not included in
	/// the generated ZIP file either because it was deemed to be unnecessary or
	/// PackSquash did not recognize it.
	pub const fn skipped(&self) -> bool {
		self.skipped
	}

	/// True when the squash options asked for this file to be left out, for example because it is
	/// identical to the mcchanges file. This is expected, not a sign of a problem. When true,
	/// [`skipped`](Self::skipped) is true too.
	pub const fn intentionally_skipped(&self) -> bool {
		self.intentionally_skipped
	}
}

/// Processes the given pack file according to the provided file options and the asset types that
/// matched it. Any error condition will be handled by sending status updates and changing the
/// value held in `pack_file_optimization_failed` accordingly.
///
/// A return value of `false` signals that the pack file was not processed, but an error did not
/// occur, so the caller should try again with other file options. A return value of `true` means
/// that either the file was processed or an error occurred, so there's nothing else to do with
/// this file for now.
#[allow(clippy::too_many_arguments)] // Alternatives are not really more readable
async fn match_and_process_pack_file(
	squash_options: &SquashOptions,
	file_options: Option<FileOptions>,
	squash_zip: &SquashZip<impl AsyncRead + AsyncSeek + Unpin>,
	vfs: &impl VirtualFileSystem,
	asset_type_matches: &PackFileAssetTypeMatches,
	pack_file_data: &VfsPackFileIterEntry,
	output_path: Option<&RelativePath<'static>>,
	file_data_override: Option<&Arc<[u8]>>,
	pack_file_optimization_failed: &AtomicBool,
	pack_file_status_sender: Option<&Sender<PackSquasherStatus>>
) -> bool {
	let generic_file_data;
	let file_data_override = if squash_options.global_options.optimise_unknown_files
		&& file_data_override.is_none()
		&& matches!(
			file_options,
			Some(FileOptions::CustomFileOptions(CustomFileOptions {
				force_include: true,
				copy_as_is: false,
				..
			}))
		)
		&& generic_files::can_optimize(pack_file_data.relative_path.as_str())
	{
		generic_file_data = match vfs::read_file(vfs, &pack_file_data.file_path).await {
			Some(data) => generic_files::optimize(pack_file_data.relative_path.as_str(), &data)
				.map(Arc::<[u8]>::from),
			None => None
		};
		generic_file_data.as_ref().or(file_data_override)
	} else {
		file_data_override
	};

	let renamed_pack_file_data;
	let pack_file_data = if let Some(output_path) = output_path {
		renamed_pack_file_data = VfsPackFileIterEntry {
			relative_path: output_path.as_owned(),
			file_path: pack_file_data.file_path.clone()
		};
		&renamed_pack_file_data
	} else {
		pack_file_data
	};
	let mut pack_file_open_error = None;
	let mut vfs_file_meta = None;

	let process_data = asset_type_matches.process_data(file_options, || {
		if let Some(data) = file_data_override {
			// The data was changed, so it can't be reused from the previous ZIP file
			// based on the modification time of the original file
			vfs_file_meta = Some((
				VfsPackFileMetadata {
					modification_time: None
				},
				data.len() as u64
			));

			return Some((
				PackFileRead::Memory(io::Cursor::new(Arc::clone(data))),
				data.len() as u64
			));
		}

		match vfs.open(&pack_file_data.file_path) {
			Ok(vfs_file) => {
				vfs_file_meta = Some((vfs_file.metadata, vfs_file.file_size_hint));
				Some((
					PackFileRead::Vfs(vfs_file.file_read),
					vfs_file.file_size_hint
				))
			}
			Err(err) => {
				pack_file_open_error = Some(err);
				None
			}
		}
	});

	let pack_file_process_failed;
	let have_process_data;
	if let Some(process_data) = process_data {
		let (vfs_file_meta, pack_file_size_hint) = vfs_file_meta.unwrap();

		pack_file_process_failed = match process_pack_file(
			process_data,
			pack_file_data.relative_path.as_owned(),
			vfs_file_meta.modification_time,
			pack_file_size_hint,
			squash_zip,
			pack_file_status_sender,
			squash_options.global_options.recompress_compressed_files,
			squash_options.global_options.copy_failed_files,
			None
		)
		.await
		{
			ProcessOutcome::Done(processed_ok) => !processed_ok,
			ProcessOutcome::FailedBeforeWriting(error_text) => {
				!copy_after_failure(
					squash_options,
					squash_zip,
					vfs,
					pack_file_data,
					file_data_override,
					&error_text,
					pack_file_status_sender
				)
				.await
			}
		};
		have_process_data = true;
	} else {
		pack_file_process_failed = false;
		have_process_data = false;
	}

	if let Some(err) = &pack_file_open_error {
		detail_error!(
			"{}: error opening the pack file: {}",
			pack_file_data.relative_path.as_str(),
			error_chain(err)
		);

		if let Some(tx) = pack_file_status_sender {
			tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
				path: pack_file_data.relative_path.as_owned(),
				optimization_strategy: Cow::Borrowed("Error opening pack file"),
				optimization_error: Some(err.to_string()),
				skipped: false,
				intentionally_skipped: false
			}))
			.await
			.ok();
		}

		pack_file_optimization_failed.store(true, Ordering::Release);
	} else if pack_file_process_failed {
		pack_file_optimization_failed.store(true, Ordering::Release);
	}

	have_process_data || pack_file_open_error.is_some() || pack_file_process_failed
}

/// Copies a pack file as it is, because optimizing it failed. Returns `false` if that failed too.
async fn copy_after_failure(
	squash_options: &SquashOptions,
	squash_zip: &SquashZip<impl AsyncRead + AsyncSeek + Unpin>,
	vfs: &impl VirtualFileSystem,
	pack_file_data: &VfsPackFileIterEntry,
	file_data_override: Option<&Arc<[u8]>>,
	error_text: &str,
	pack_file_status_sender: Option<&Sender<PackSquasherStatus>>
) -> bool {
	let mut vfs_file_meta = None;

	let process_data = PackFileAssetTypeMatches::of_custom_asset_type().process_data(
		Some(FileOptions::CustomFileOptions(CustomFileOptions {
			force_include: true,
			..Default::default()
		})),
		|| {
			if let Some(data) = file_data_override {
				vfs_file_meta = Some((
					VfsPackFileMetadata {
						modification_time: None
					},
					data.len() as u64
				));

				return Some((
					PackFileRead::Memory(io::Cursor::new(Arc::clone(data))),
					data.len() as u64
				));
			}

			match vfs.open(&pack_file_data.file_path) {
				Ok(vfs_file) => {
					vfs_file_meta = Some((vfs_file.metadata, vfs_file.file_size_hint));
					Some((
						PackFileRead::Vfs(vfs_file.file_read),
						vfs_file.file_size_hint
					))
				}
				Err(_) => None
			}
		}
	);

	let Some(process_data) = process_data else {
		return false;
	};

	detail!(
		"{}: optimizing failed ({error_text}), so the file is copied as it is",
		pack_file_data.relative_path.as_str()
	);

	if let Some(tx) = pack_file_status_sender {
		tx.send(PackSquasherStatus::Notice(Cow::Owned(format!(
			"{} could not be optimized ({error_text}), so it was copied as it is",
			pack_file_data.relative_path.as_str()
		))))
		.await
		.ok();
	}

	let (vfs_file_meta, pack_file_size_hint) = vfs_file_meta.unwrap();

	matches!(
		process_pack_file(
			process_data,
			pack_file_data.relative_path.as_owned(),
			vfs_file_meta.modification_time,
			pack_file_size_hint,
			squash_zip,
			pack_file_status_sender,
			squash_options.global_options.recompress_compressed_files,
			false,
			Some(error_text)
		)
		.await,
		ProcessOutcome::Done(true)
	)
}

/// What happened when a pack file was processed.
enum ProcessOutcome {
	/// The file was processed. The value is `false` if an error happened, which was reported.
	Done(bool),
	/// The file could not be processed, and nothing was added to the ZIP file or reported yet. The value
	/// is the error. The file can be copied as it is instead.
	FailedBeforeWriting(String)
}

/// Processes the provided pack file, adding it to the output ZIP file as appropriate and
/// notifying client code via a channel about the result of the operation. If some error
/// occurs, the state of the output ZIP file may become invalid, and no further pack files
/// should be processed and added to it.
///
/// The return value is `true` if no error occurred, and `false` if some error happened.
#[allow(clippy::too_many_arguments)]
async fn process_pack_file(
	pack_file_process_data: PackFileProcessData,
	relative_path: RelativePath<'static>,
	edit_time: Option<SystemTime>,
	file_size_hint: u64,
	squash_zip: &SquashZip<impl AsyncRead + AsyncSeek + Unpin>,
	pack_file_status_sender: Option<&Sender<PackSquasherStatus>>,
	compress_already_compressed: bool,
	retry_allowed: bool,
	fallback_reason: Option<&str>
) -> ProcessOutcome {
	// We may have to change the file extension to a canonical one that's accepted by Minecraft.
	// Do that early, because we store the file with the canonical extension in the ZIP
	let pack_file_path = match pack_file_process_data.canonical_extension {
		Some(canonical_extension) => RelativePath::from_inner(
			relative_path
				.with_extension(canonical_extension)
				.into_os_string()
				.into_string()
				.unwrap()
		),
		None => relative_path
	};

	let copy_previous_file = squash_zip.file_process_time(&pack_file_path).map_or_else(
		|| false,
		|squash_time| edit_time.is_some() && Some(squash_time) >= edit_time
	);

	let mut optimization_error = None;
	let mut optimization_strategy;

	if copy_previous_file {
		optimization_error = squash_zip
			.add_previous_file(
				&pack_file_path,
				pack_file_process_data.listing_circumstances
			)
			.await
			.err()
			.map(|err| err.to_string());

		detail!(
			"{}: copied from the previous run, because the ZIP file of that run has it processed after the pack file was last edited",
			pack_file_path.as_str()
		);

		optimization_strategy = Cow::Borrowed("Copied from previous run");
	} else {
		let mut processed_pack_file_chunks = pack_file_process_data
			.optimized_byte_chunks_stream
			.peekable();

		// If the file can't be processed at all, nothing was added to the ZIP file yet, so the caller can
		// try again to copy the file as it is
		if retry_allowed
			&& let Some(Err(err)) = Pin::new(&mut processed_pack_file_chunks).peek().await
		{
			detail_error!(
				"{}: the pack file could not be processed: {}",
				pack_file_path.as_str(),
				error_chain(err)
			);

			return ProcessOutcome::FailedBeforeWriting(err.to_string());
		}

		// Peek the strategy string contained in the first processed chunk, and use that
		// as the optimization strategy string for all the file
		optimization_strategy = {
			let first_chunk = Pin::new(&mut processed_pack_file_chunks).peek().await;

			first_chunk.map_or_else(
				|| &Cow::Borrowed("Copied (empty file)"),
				|chunk_result| {
					chunk_result
						.as_ref()
						.map_or_else(|_| &Cow::Borrowed("Error"), |chunk| &chunk.0)
				}
			)
		}
		.clone();

		if let Some(reason) = fallback_reason {
			optimization_strategy = Cow::Owned(format!(
				"Copied as it is, because optimizing it failed: {reason}"
			));
		}

		// Stop taking chunks of processed data if some error happens, and store
		// the error that happened. After that, unwrap the successful chunks
		// so that they only contain the data
		let processed_pack_file_chunks = processed_pack_file_chunks
			.take_while(|chunk| {
				future::ready(if let Err(err) = chunk {
					detail_error!(
						"{}: error while processing the pack file: {}",
						pack_file_path.as_str(),
						error_chain(err)
					);
					optimization_error = Some(err.to_string());

					false
				} else {
					true
				})
			})
			.map(|chunk| BoxedDynAsByteSliceRef(chunk.unwrap().1));

		let squash_zip_error = squash_zip
			.add_file(
				&pack_file_path,
				processed_pack_file_chunks,
				!compress_already_compressed && pack_file_process_data.is_compressed,
				file_size_hint.try_into().unwrap_or(0),
				pack_file_process_data.listing_circumstances
			)
			.await
			.err()
			.map(|err| err.to_string());

		if let Some(squash_zip_error) = &squash_zip_error {
			detail_error!(
				"{}: error adding the file to the ZIP file: {squash_zip_error}",
				pack_file_path.as_str()
			);
		}

		optimization_error = optimization_error.or(squash_zip_error);
	}

	let all_ok = optimization_error.is_none();

	if let Some(tx) = pack_file_status_sender {
		tx.send(PackSquasherStatus::PackFileProcessed(PackFileStatus {
			path: pack_file_path,
			optimization_strategy,
			optimization_error,
			skipped: false,
			intentionally_skipped: false
		}))
		.await
		.ok();
	}

	ProcessOutcome::Done(all_ok)
}

/// The byte source of a pack file: either a file of the virtual filesystem, or data that
/// replaces it, which is already in memory.
enum PackFileRead<R> {
	Vfs(R),
	Memory(io::Cursor<Arc<[u8]>>)
}

impl<R: AsyncRead + Unpin> AsyncRead for PackFileRead<R> {
	fn poll_read(
		self: Pin<&mut Self>,
		cx: &mut Context<'_>,
		buf: &mut ReadBuf<'_>
	) -> Poll<io::Result<()>> {
		match self.get_mut() {
			Self::Vfs(read) => Pin::new(read).poll_read(cx, buf),
			Self::Memory(read) => Pin::new(read).poll_read(cx, buf)
		}
	}
}

/// Helper newtype that consumes a boxed trait object that implements `AsRef<[u8]> + Send` and
/// delegates both traits on the wrapped object.
#[repr(transparent)]
struct BoxedDynAsByteSliceRef(Box<dyn AsRef<[u8]> + Send>);

impl AsRef<[u8]> for BoxedDynAsByteSliceRef {
	fn as_ref(&self) -> &[u8] {
		(*self.0).as_ref()
	}
}
