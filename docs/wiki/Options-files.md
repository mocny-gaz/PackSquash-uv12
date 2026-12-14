> [!IMPORTANT]
> **This document is for PackSquash version UV12-0.2.1**. Different versions may use
> incompatible sets of options. If you have to use an older version, something
> that we don't recommend or support, please refer to the documentation
> appropriate for that version:
>
> - [v0.4.0](https://github.com/ComunidadAylas/PackSquash/wiki/Options-files/daba53cb4368f0920cee5ca4560f5d4ba2e6032d).
> - [v0.3.1](https://github.com/ComunidadAylas/PackSquash/wiki/Options-files/0237e66d78cebfa2c3d131612eb2dcc5bf89d2ec).
> - [v0.3.0](https://github.com/ComunidadAylas/PackSquash/wiki/Options-files/1bf83590c971446817ca4a1ba718c98036a9f1b8).
> - [v0.2.1](https://github.com/ComunidadAylas/PackSquash/wiki/Options-files/ba9eb71a23ba0e446f8aec7ba0e2aa092641b6b0).

<!-- omit from toc -->
## Table of contents

- [Introduction](#introduction)
- [How to pass options](#how-to-pass-options)
- [Global options](#global-options)
  - [`pack_directory`](#pack_directory)
  - [`output_file_path`](#output_file_path)
  - [`recompress_compressed_files`](#recompress_compressed_files)
  - [`zip_compression_iterations`](#zip_compression_iterations)
  - [`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
  - [`work_around_minecraft_quirks`](#work_around_minecraft_quirks)
  - [`automatic_asset_types_mask_detection`](#automatic_asset_types_mask_detection)
  - [`optimise_mods`](#optimise_mods)
  - [`keep_unknown_files`](#keep_unknown_files)
  - [`optimise_unknown_files`](#optimise_unknown_files)
  - [`copy_failed_files`](#copy_failed_files)
  - [`skip_pack_icon`](#skip_pack_icon)
  - [`validate_pack_metadata_file`](#validate_pack_metadata_file)
  - [`fix_pack_metadata`](#fix_pack_metadata)
  - [`ignore_system_and_hidden_files`](#ignore_system_and_hidden_files)
  - [`pack_edition`](#pack_edition)
  - [`mcchanges_download`](#mcchanges_download)
  - [`mcchanges_nowifi`](#mcchanges_nowifi)
  - [`mcchanges_path`](#mcchanges_path)
  - [`mcchanges_version`](#mcchanges_version)
  - [`mcchanges_skip_lang`](#mcchanges_skip_lang)
  - [`optifine_sky_unused`](#optifine_sky_unused)
  - [`optifine_sky_merge`](#optifine_sky_merge)
  - [`optifine_sky_fix`](#optifine_sky_fix)
  - [`optifine_unused`](#optifine_unused)
  - [`inline_functions`](#inline_functions)
  - [`bedrock_minify_functions`](#bedrock_minify_functions)
  - [`bedrock_minify_lang`](#bedrock_minify_lang)
  - [`bedrock_minify_scripts`](#bedrock_minify_scripts)
  - [`bedrock_minify_manifest`](#bedrock_minify_manifest)
  - [`bedrock_wav_to_ogg`](#bedrock_wav_to_ogg)
  - [`bedrock_fsb_to_ogg`](#bedrock_fsb_to_ogg)
  - [`bedrock_tga_to_png`](#bedrock_tga_to_png)
  - [`round_numbers`](#round_numbers)
  - [`bedrock_obfuscation`](#bedrock_obfuscation)
  - [`bedrock_remove_unused`](#bedrock_remove_unused)
  - [`bedrock_brarchive`](#bedrock_brarchive)
  - [`bedrock_remove_vanilla_copies`](#bedrock_remove_vanilla_copies)
  - [`archive_depth`](#archive_depth)
  - [`archive_max_mib`](#archive_max_mib)
  - [`bulk_input_directory`](#bulk_input_directory)
  - [`bulk_output_directory`](#bulk_output_directory)
  - [`bulk_output_prefix`](#bulk_output_prefix)
  - [`bulk_output_suffix`](#bulk_output_suffix)
  - [`bulk_overwrite`](#bulk_overwrite)
  - [`bulk_backup`](#bulk_backup)
  - [`bulk_dry_run`](#bulk_dry_run)
  - [`bulk_report_file`](#bulk_report_file)
  - [`bulk_archive_extensions`](#bulk_archive_extensions)
  - [`bulk_scan_depth`](#bulk_scan_depth)
  - [`log`](#log)
  - [`log_file`](#log_file)
  - [`zip_spec_conformance_level`](#zip_spec_conformance_level)
  - [`size_increasing_zip_obfuscation`](#size_increasing_zip_obfuscation)
  - [`percentage_of_zip_structures_tuned_for_obfuscation_discretion`](#percentage_of_zip_structures_tuned_for_obfuscation_discretion)
  - [`never_store_squash_times`](#never_store_squash_times)
  - [`threads`](#threads)
  - [`spooling_buffers_size`](#spooling_buffers_size)
  - [`zip_comment`](#zip_comment)
- [Per-file options](#per-file-options)
  - [Audio files](#audio-files)
    - [`transcode_ogg`](#transcode_ogg)
    - [`two_pass_vorbis_optimization_and_validation`](#two_pass_vorbis_optimization_and_validation)
    - [`channels`](#channels)
    - [`sampling_frequency`](#sampling_frequency)
    - [`empty_audio_optimization`](#empty_audio_optimization)
    - [`bitrate_control_mode`](#bitrate_control_mode)
    - [`target_bitrate_control_metric`](#target_bitrate_control_metric)
    - [`ogg_obfuscation`](#ogg_obfuscation)
    - [`target_pitch`](#target_pitch)
  - [JSON files](#json-files)
    - [`minify_json`](#minify_json)
    - [`delete_bloat_keys`](#delete_bloat_keys)
    - [`always_allow_json_comments`](#always_allow_json_comments)
    - [`sort_json_object_keys`](#sort_json_object_keys)
  - [PNG files](#png-files)
    - [`image_data_compression_iterations`](#image_data_compression_iterations)
    - [`color_quantization_target`](#color_quantization_target)
    - [`color_quantization_dithering_level`](#color_quantization_dithering_level)
    - [`maximum_width_and_height`](#maximum_width_and_height)
    - [`skip_alpha_optimizations`](#skip_alpha_optimizations)
    - [`downsize_if_single_color`](#downsize_if_single_color)
    - [`png_obfuscation`](#png_obfuscation)
  - [Shader files](#shader-files)
    - [`shader_source_transformation_strategy`](#shader_source_transformation_strategy)
    - [`is_top_level_shader`](#is_top_level_shader)
    - [`shader_rename_locals`](#shader_rename_locals)
  - [Legacy language files](#legacy-language-files)
    - [`minify_legacy_language`](#minify_legacy_language)
    - [`strip_legacy_language_bom`](#strip_legacy_language_bom)
  - [Command function files](#command-function-files)
    - [`minify_command_function`](#minify_command_function)
  - [Properties files](#properties-files)
    - [`minify_properties`](#minify_properties)
  - [Compressed compound NBT tag files](#compressed-compound-nbt-tag-files)
    - [`nbt_compression_iterations`](#nbt_compression_iterations)
  - [Custom files](#custom-files)
    - [`force_include`](#force_include)
    - [`copy_as_is`](#copy_as_is)
- [Examples](#examples)
  - [Basic options file](#basic-options-file)
  - [Basic options file but tuned for extreme compression](#basic-options-file-but-tuned-for-extreme-compression)
  - [Basic options file with extraction protection](#basic-options-file-with-extraction-protection)
  - [Complex options file](#complex-options-file)

## Introduction

PackSquash requires options to be explicitly configured to function. These
options are read from [TOML v1.0.0](https://toml.io/en/v1.0.0) documents that
contain specific [keys](https://toml.io/en/v1.0.0#keys) and
[tables](https://toml.io/en/v1.0.0#table). TOML is expected to be easy for
humans to read and easy for programs to parse and generate.

The only required option is [`pack_directory`](#pack_directory). The following
sections describe in detail all the options you can customize. If they are too
dense for you, or you aren't sure how an option works, you may find the
[examples](#examples) at the end of this document useful to get started.

## How to pass options

PackSquash can parse TOML documents containing the options documented here from
two sources:

- From a file. The TOML document with options thus becomes the so-called options
  file. The path of the options file to read is passed as a command-line
  parameter. Options files are the recommended way for end-users to store,
  exchange, and make PackSquash use a set of options.
- From its standard input stream (usually, the user keyboard or pipe). This
  source is used if PackSquash is not passed a path in its command line
  parameters or if the path is a hyphen ("-"). Reading options from the standard
  input is suitable for making PackSquash consume the output of another program
  (piping) or advanced interactive usage.

You can also get a full list of supported command-line arguments via the
`--help` switch.

## Global options

The global options are [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair) that control what pack is
processed and how. They belong outside of any table (i.e., before any table
begins). PackSquash rejects options files that contain global options not
described in this section to improve extensibility. This section describes such
available options.

### `pack_directory`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: none (**required**)

The absolute or relative path to the directory where the pack that will be
optimized resides. It is not used in the [bulk mode](#bulk_input_directory).

The path can also be a file: an archive that holds the pack. PackSquash finds out
what the archive is by looking at its first bytes, not at its name, so
`my_pack.bin` and `my_pack.mcpack` work if they are ZIP files. These formats
work without any other program:

- ZIP (`.zip`, `.mcpack`, and a Java Edition pack that was zipped)
- 7z (`.7z`)
- TAR (`.tar`), alone or compressed with gzip (`.tar.gz`), xz (`.tar.xz`),
  Zstandard (`.tar.zst`) or bzip2 (`.tar.bz2`)

RAR files, and ZIP files that the ZIP reader of PackSquash can not read because of how they
are made (for example, split in several disks), need a helper program that PackSquash runs, if it is installed:
`bsdtar`, `tar`, `7z`, `7zz`, `7za` or `unrar`, in this order, until one works.
Windows 10 and later have `tar.exe`, which can read some RAR files. For the
others, install 7-Zip or `unrar` and add its folder to the `PATH` environment
variable.

The pack in the archive is the directory that has a `pack.mcmeta` file and an
`assets` or `data` directory, or the directory of a Bedrock Edition resource
pack `manifest.json`. It can be in a subdirectory of the archive. See
[`archive_depth`](#archive_depth). An archive can have
only one pack: PackSquash stops with an error that lists the packs if it finds
more.

PackSquash extracts the pack to a temporary directory, optimizes it from there,
and deletes the directory at the end. Links and files with unsafe names in the
archive are never extracted. The result is always a ZIP file, as for a
directory. Encrypted archives are not supported. The command-line program does
this. A program that uses the library directly has the `pack_archive` module for
it.

If you use a literal string (i.e., surround the path with single quotes, `'like
this'`) you won't need to escape any characters, but you won't be able to write
paths that contain a single quote. On the other hand, if you use basic strings
(i.e., surround the path by double quotes, `"like this"`), you will need to
escape double quotes, backslashes, and other special characters defined by the
TOML specification, but you will be able to write paths that contain a single
quote. For more details about how strings are parsed, please read the TOML
specification.

Example:

```toml
pack_directory = 'C:\path\to\pack'
```

### `output_file_path`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `pack.zip` (file `pack.zip` in the current working directory)

The absolute or relative path to the ZIP file that contains the optimized pack
that PackSquash will generate. This path must point to a file that may already
exist or not, but never to a directory.

If the ZIP file indicated by this path already exists, PackSquash may try to
open and use it to generate a new version, depending on the values of the
[`zip_spec_conformance_level`](#zip_spec_conformance_level) and
[`never_store_squash_times`](#never_store_squash_times) options. Please read
their description for more details.

Example:

```toml
output_file_path = 'C:\path\to\result\pack\zip\file\my_pack.zip'
```

### `recompress_compressed_files`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, this option makes PackSquash try to compress files whose contents are
already compressed before adding them to the generated ZIP file, after all the
file type-specific optimizations have been applied. This can squeeze in some
extra savings at the cost of noticeably increased pack processing times.
Currently, Ogg and PNG assets are the only already compressed files affected by
this option, but this may change in the future.

Example:

```toml
recompress_compressed_files = true
```

### `zip_compression_iterations`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) in the [0, 255] interval

**Default value**: `20`

The number of Zopfli compression iterations that PackSquash will do when
compressing a file of 1 MiB magnitude just before it is added to the generated
ZIP file. This affects files whose contents are not already compressed or all
files if [`recompress_compressed_files`](#recompress_compressed_files) is
enabled.

A higher number of iterations means that bigger files will be subject to more
compression iterations, which may lead to higher space savings but is slower.
Lower numbers imply that, in general, fewer compression iterations will be done,
which is quicker but reduces space savings.

Note that PackSquash calculates the exact number of iterations for a file
depending on its size, so this number of iterations only guides that
computation. More precisely, PackSquash targets a reference compression time, so
smaller files will be compressed more, and larger files will be compressed less.
Also, the file size is converted into a non-linear magnitude that grows slower
than the file size itself (in mathematical terms, the order of the function is
that of a fractional power, which is less than linear), and this magnitude is
what is really used to compute the number of iterations. A consequence of this
design is that PackSquash will be "hesitant" to reduce the number of iterations
for bigger files to meet the target time, exceeding it, but not by too much.

Unless set to zero, the number of iterations is clamped to the [1, 20] interval,
so using values outside that interval for this option will only change the
magnitude threshold where iterations start being reduced to meet a target time.

Zero is a special case: no file will be compressed, no matter its size. This is
useful to speed up the process without sacrificing file-specific optimization
techniques. It might also speed up the loading of your pack by Minecraft clients
because they won't have to decompress any file, which is a bottleneck,
especially with the advent of fast storage devices. The obvious downside is that
the generated ZIP files will likely be larger, which increases bandwidth
requirements. However, if the decompression speed is much greater than the
storage device speed (i.e., a beefy CPU is paired with a slow HDD, for example),
Minecraft clients may take longer to load the pack.

Example:

```toml
zip_compression_iterations = 5
```

### `automatic_minecraft_quirks_detection`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When this option is set to `true`, PackSquash will try to automatically deduce
an appropriate set of Minecraft quirks that affect how pack files can be
optimized by looking at the pack files. This automatic detection works fine in
most circumstances, but because quirks affect specific Minecraft versions, and
maybe only under some conditions, it might be inexact.

If you exactly know what quirks affect your pack and do not want PackSquash to
come up with its own set of quirks to work around, set this option to `false`,
and configure [`work_around_minecraft_quirks`](#work_around_minecraft_quirks)
accordingly. Otherwise, you can leave it set to `true`.

Please note that the automatic Minecraft quirks detection may validate and
process the contents of the `pack.mcmeta` file, even if
[`validate_pack_metadata_file`](#validate_pack_metadata_file) and
[`automatic_asset_types_mask_detection`](#automatic_asset_types_mask_detection)
are set to `false`. To prevent PackSquash from validating that file, these
options should be all set to `false`.

Example:

```toml
automatic_minecraft_quirks_detection = true
```

### `work_around_minecraft_quirks`

**Type**: [Array](https://toml.io/en/v1.0.0#array) of
[String](https://toml.io/en/v1.0.0#string)

**Default value**: `[]` (empty array; no quirks worked around, unless
[`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
is set to `true` and quirks were detected)

Some Minecraft versions have some quirks that limit how some files can be
compressed before they stop being interpreted correctly by the game. PackSquash
can work around these quirks, but doing so may come at the cost of reduced space
savings, increased processing times, or other undesirable consequences, so such
workarounds should only be done if a pack is affected by them. This option
allows to manually specify a comma-separated list of quirks that will be worked
around if
[`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
is set to `false`. The following quirks are supported:

- `grayscale_images_gamma_miscorrection`: older versions of Minecraft (probably
  all versions since 1.6 until 1.13 are affected) assume that grayscale images
  are in a fairly uncommon color space instead of the more common sRGB space
  presumed for the rest of color types. Because PackSquash can compress
  full-color images that only have gray pixels to actual grayscale format to
  save space, affected Minecraft versions display those images with colors that
  look "washed out". The workaround implemented for this quirk stops PackSquash
  from trying to reduce color images to grayscale format under any
  circumstances, which may hurt compression.
- `restrictive_banner_layer_texture_format_check`: older versions of Minecraft
  (probably all versions from 1.6 until 1.13 are affected) require banner and
  shield layer textures to be stored in RGBA format, or else the layers they
  represent won't be applied at all, even if the palette contains transparency
  data. PackSquash can convert images encoded in RGBA format to palette format
  to save space, triggering this quirky behavior in affected versions. This
  workaround stops PackSquash from changing the color format of the affected
  textures to a palette, which includes color quantization, as it is used to
  generate a palette. This incurs some space costs.
- `bad_entity_eye_layer_texture_transparency_blending`: Minecraft versions older
  than 24w40a (1.21.2) overlay entity layer textures in a way that does not
  rightly account for transparency, taking into account their color and not only
  their transparency values as blending coefficients to use for overlying that
  texture (see [MC-235953](https://bugs.mojang.com/browse/MC-235953)).
  PackSquash can change the color of transparent pixels, triggering this
  behavior. This workaround stops PackSquash from changing the color of
  transparent pixels and quantizing the pixels to a palette to reduce texture
  file size, as both optimizations do not guarantee that the color of
  transparent pixels will stay the same.
- `java8_zip_parsing`: the latest Minecraft versions, from 1.17 onwards, are
  compiled for Java 16+, which means that they do not support older Java
  versions. On the other hand, Java 8 was used almost ubiquitously with older
  Minecraft clients, especially in modded environments. However, a lot of things
  have changed in newer Java versions, including low-level details of how ZIP
  files are parsed. When a ZIP specification conformance level that adds
  extraction protection is used, this workaround tells PackSquash to use
  obfuscation techniques that work fine with Java 8. This comes at the cost of
  protection that is a bit different, but the small differences will extremely
  likely not matter in protection strength. Compressibility can be impacted
  negatively, though. This quirk does not have any effect if an affected ZIP
  specification conformance level is not chosen or if the Minecraft client is
  run using newer Java versions.
- `ogg_obfuscation_incompatibility`: not all Minecraft versions are compatible
  with the techniques PackSquash uses to obfuscate Ogg Vorbis files. Currently,
  only versions from 1.14 to 24w14a (1.20.5) reliably support obfuscated files;
  other versions may display console errors or even freeze when attempting to
  play obfuscated sounds. This workaround disables obfuscation for any Ogg
  Vorbis files generated by PackSquash, allowing the pack to work across all
  Minecraft versions, at the cost of no obfuscation. Note that, since multiple
  Minecraft versions share the same pack format, the autodetection code for this
  quirk will err on the safe side and consider slightly more Minecraft versions
  to be affected than necessary.
- `png_obfuscation_incompatibility`: not all Minecraft versions are compatible
  with the techniques PackSquash uses to obfuscate PNG files. Currently, only
  versions from 1.14 onwards support obfuscated textures; other versions may
  display errors when the affected textures are loaded. This workaround disables
  obfuscation for any PNG files generated by PackSquash, allowing the pack to
  work across all Minecraft versions, at the cost of no obfuscation.

When
[`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
is set to `true`, PackSquash will use an automatically detected set of quirks no
matter what, ignoring the value of this option.

Example:

```toml
work_around_minecraft_quirks = ['grayscale_images_gamma_miscorrection', 'restrictive_banner_layer_texture_format_check', 'bad_entity_eye_layer_texture_transparency_blending', 'java8_zip_parsing', 'ogg_obfuscation_incompatibility', 'png_obfuscation_incompatibility']
```

### `automatic_asset_types_mask_detection`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

By default, PackSquash will attempt to automatically deduce the appropriate set
of pack files to include in the generated ZIP by checking what Minecraft
versions it targets, according to the pack format version. This works fine in
most circumstances and saves space if the pack contains legacy or too new files
for the targeted Minecraft version, but it might be undesirable sometimes.

If you want PackSquash to include every pack file it recognizes and is enabled
in [`optimise_mods`](#optimise_mods) no matter what, set this option to `false`.
Otherwise, leave it set to `true` to let it exclude files that are known to be
not relevant.

When this option is set to `true`, the `pack.mcmeta` file may be read and
validated, even if [`validate_pack_metadata_file`](#validate_pack_metadata_file)
and
[`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
are set to `false`. To guarantee that file is not read no matter what, these
options should be all set to `false`.

Example:

```toml
automatic_asset_types_mask_detection = true
```

### `optimise_mods`

**Type**: [String](https://toml.io/en/v1.0.0#string) (`'auto'`) or
[Array](https://toml.io/en/v1.0.0#array) of
[String](https://toml.io/en/v1.0.0#string)

**Default value**: `'auto'`

Every folder of `assets` besides `minecraft` is another mod, and PackSquash
optimizes its files in the usual way. Some mods also get their own
optimizations, for the files that only they read. This option says which mods
get them:

- `'auto'` looks at the folders of the pack and picks the mods that it finds
  there. `assets/minecraft/optifine` or `assets/minecraft/mcpatcher` means
  OptiFine, and `assets/mtr` means Minecraft Transit Railway 3. The log says
  which mods it found and by which folder.
- An array replaces `'auto'`, whatever the folders are. An empty array (`[]`)
  means that only the vanilla files are optimized.

The following mods are supported:

- `OptiFine`: adds support for Java properties files used by several of its
  features (`.properties`) and Custom Entity Model files (`.jem`, `.jemc`,
  `.jpm`, and `.jpmc`). It also accepts and optimizes vanilla models in the
  custom item feature files directory.
- `Minecraft Transit Railway 3`: adds support for Blockbench modded entity model
  projects for custom train models (`.bbmodel` and `.bbmodelc`) in the `mtr`
  asset namespace.

Example:

```toml
optimise_mods = ['OptiFine', 'Minecraft Transit Railway 3']
```

This option was called `optimise_mods` in the past. The old name still works, and
PackSquash prints a warning when it sees it.

<sub><sup>This option is only supported if PackSquash was compiled with support
for mods, which always is the case if you use a PackSquash build downloaded from
this repository.</sup></sub>

### `keep_unknown_files`

The old name `include_unrecognized_asset_files` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

The original PackSquash only adds to the result the files that it recognizes, and skips the rest. This fork keeps
the files of the `assets` directory by default. To skip the unknown files, set this option to `false`.
When it is `false`, PackSquash skips the files that it does not recognize.
This keeps the result lean, but mods can read files that PackSquash does not know, so a
pack for a modded game can lose files that it needs. When this option is `true`, PackSquash
adds every file that is in a directory of the `assets` directory, like `assets/minecraft`
or `assets/some_mod`, to the result. The files that it does not recognize are copied as they
are, without any optimization. This includes the files in unknown directories, the files
with an extension that PackSquash does not know, and the files that are for another game
version than the one of the pack. The files that it recognizes are optimized as usual.

Files that are not in a directory of `assets`, like `assets/readme.txt`, a file in the root
of the pack, or any file of `data`, are skipped as usual. To add them, use the
`force_include` option of a file. This option has no effect on Bedrock Edition packs.

Example:

```toml
keep_unknown_files = true
```

### `optimise_unknown_files`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash applies the optimizations that do not depend on what a file is for to the
files that it does not know but includes. These are the files that
[`keep_unknown_files`](#keep_unknown_files) keeps, and the files that a file option with
`force_include = true` includes, like the files inside the directory of a pack overlay. The
optimizations are:

- JSON files (`.json` and `.mcmeta`) lose their insignificant white space. Strings and numbers stay
  byte for byte as they are. A file with comments, trailing commas or other errors is copied as it is.
- PNG files are recompressed. No pixel and no chunk is lost.

A file that does not get smaller is copied as it is. A file option with `copy_as_is = true` is never
optimized.

### `copy_failed_files`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If PackSquash can not optimize a file, it copies the file to the result as it is, says so
in a notice, and goes on, instead of making the whole pack fail. This happens, for example, with
an `.ogg` file that does not have Vorbis audio (it can be MP4 audio, or a format that a mod reads), a
`pack.png` that is not a PNG image, a PNG image that is bigger than the maximum size, or a `.json` or
`.lang` file that is not valid. The file is not optimized, so it is as good or as bad as it was.

This only works if the file fails before anything of it was written to the result, which is the
case for the errors above. A file that fails later still fails the pack. Set the option to
`false` to make every file that can not be optimized fail the pack, like the original PackSquash.

Example:

```toml
copy_failed_files = false
```

The same goes for a `pack.mcmeta` that does not pass the checks: the pack is squashed anyway, with a notice, and the game versions of the pack are not detected.

### `skip_pack_icon`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

Under some circumstances, the `pack.png` pack icon won't be shown in the
Minecraft UI, even if it is present. Therefore, skipping it will save space
without any side effects if the pack is to be used only under these
circumstances. If this option is set to `true`, the `pack.png` file that
contains the pack icon will not be added to the generated ZIP file.

In most older Minecraft versions, which include 1.16.3 and 1.17.1, pack icons
are not shown for server resource packs.

Example:

```toml
skip_pack_icon = true
```

### `validate_pack_metadata_file`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

This option controls whether the pack metadata file, `pack.mcmeta`, will be
validated (`true`) or not (`false`). Validating this file is a good thing in
most circumstances, and you should only disable this option if you are extremely
concerned about performance, need to add a `pack.mcmeta` file to the generated
ZIP file later, want to use PackSquash with folders that are not a Minecraft
pack, or similar reasons.

Even if this option is set to `false`, the `pack.mcmeta` may still be validated
if
[`automatic_minecraft_quirks_detection`](#automatic_minecraft_quirks_detection)
or
[`automatic_asset_types_mask_detection`](#automatic_asset_types_mask_detection)
are enabled. To guarantee that the pack metadata file is not validated no matter
what, both options should be set to `false`.

Example:

```toml
validate_pack_metadata_file = true
```

### `fix_pack_metadata`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When the `pack.mcmeta` file does not pass the checks because of a small mistake
that PackSquash knows, this option makes PackSquash repair it and write the
repaired file to the result. A `pack.mcmeta` that passes the checks is never
rewritten. These mistakes are repaired:

- JSON that the game accepts but a strict reader rejects: trailing commas,
  single quotes, names without quotes and a byte order mark.
- A decimal number that is a whole number, like `15.0` in `pack_format`, which is
  written as `15`.
- A list of more than two versions in `supported_formats`, which is written as
  the first and the last version.
- A `supported_formats` that `min_format` and `max_format` do not allow, which is
  removed, or one that they need and is missing, which is added together with
  `pack_format`.

A raw line break or tab inside a string, which the game accepts, is always
written as an escape in the result. This option only makes PackSquash tell about
it.

Every change is shown as a notice, and with [`log`](#log) set to `true` the debug
log has more detail about each one. This option only has effect when the
`pack.mcmeta` file is read, which
[`validate_pack_metadata_file`](#validate_pack_metadata_file) describes.

Example:

```toml
fix_pack_metadata = true
```

### `ignore_system_and_hidden_files`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

This option controls whether PackSquash will ignore system (i.e., whose name
signals they were generated by a ubiquitous and well-known program that is not
related to a Minecraft pack) and hidden files (i.e., whose name starts with a
dot), not printing status messages about them, nor even trying to process them.
If `true`, these files will be ignored. If `false`, these files will not be
treated specially and will be processed as normal. Ignoring these files is
usually a good thing to do unless your pack really contains files that are
filtered out by this option.

Example:

```toml
ignore_system_and_hidden_files = false
```

### `pack_edition`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `'auto'`

The edition of Minecraft the pack is for. Java Edition and Bedrock Edition packs
have a different structure and different file formats, so PackSquash needs to
know which one it is processing. These values are accepted:

- `'auto'`: a pack that has a `manifest.json` file at its root and no
  `pack.mcmeta` file is processed as a Bedrock Edition pack. Any other pack is
  processed as a Java Edition pack.
- `'java'`: the pack is a Java Edition resource or data pack.
- `'bedrock'`: the pack is a Bedrock Edition resource pack.

Bedrock Edition support has its own rules, which are described in [Bedrock
Edition packs](Bedrock-Edition-packs.md). The Java Edition specific options
(`optimise_mods`, `automatic_minecraft_quirks_detection`,
`work_around_minecraft_quirks`, `automatic_asset_types_mask_detection`, and
`optifine_sky_unused`) do not apply to Bedrock Edition packs.

Example:

```toml
pack_edition = 'bedrock'
output_file_path = 'pack.mcpack'
```

### `mcchanges_download`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When [`mcchanges_path`](#mcchanges_path) is not set, PackSquash finds the mcchanges jar (`mcchanges-java.jar`, or
`mcchanges-bedrock.jar` for a Bedrock pack) in the folder of the program, in the input folder and in the output
folder, and downloads the newest one from the Releases of mc-changes with `curl`, which Windows 10 and 11 have. A
jar that was found is only replaced when the newest one is newer. A downloaded jar is a temporary file, and PackSquash
deletes it when it ends. A jar that was found is never deleted.

If the download fails and a jar was found, the jar that was found is used. If there is none, PackSquash says so and
goes on without it, so the files that the game already has are not skipped. In the bulk mode, this happens once.

Set it to `false` to turn all of this off. If `mcchanges_path` is set, this option does nothing.

### `mcchanges_nowifi`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash does not use the network for the mcchanges jar: it only searches for it in the folder of the
program, in the input folder and in the output folder, and uses the one it finds. See
[`mcchanges_download`](#mcchanges_download).

### `mcchanges_path`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: not set

Most packs customize a few files of the vanilla game and leave the rest as they
were, but are often built from a full copy of the vanilla assets. This option
tells PackSquash where to find a mcchanges pack, usually the vanilla assets of
the game version the pack targets, to leave out of the result ZIP file every
pack file that is identical to the file with the same path in the mcchanges. The
game loads those files from the mcchanges anyway, so the result ZIP file is
smaller and behaves the same.

The path can point to a directory with the extracted contents of the mcchanges,
or to a ZIP file, such as the `.jar` file of a game version client. A mcchanges
can also hold many game versions, as described in
[`mcchanges_version`](#mcchanges_version).

The path can also be a folder that has the mcchanges jar from the downloads of the
[mc-changes](https://github.com/mocny-gaz/mc-changes) repository. PackSquash looks
for a file named exactly `mcchanges-java.jar` (for a Java Edition pack) or
`mcchanges-bedrock.jar` (for a Bedrock Edition pack) in the folder, and uses it if
it has a `mcchanges.json` file inside. It says so when it does. A folder that has a
`mcchanges.json` file itself is a mcchanges pack, and is used as it is, and a file
with another name is not looked for. Pack files are compared like this:

- Textures are compared by their size and pixels, so it does not matter how they
  were encoded. The color of fully transparent pixels is ignored, as it cannot
  be seen.
- JSON files are compared by their contents, so it does not matter how they are
  formatted or in which order their keys are written.
- Any other file is compared byte by byte.
- A texture and its animation metadata file (`.png.mcmeta`) are left out
  together, or kept together. Minecraft reads the animation metadata from the
  same pack that provides the texture, so leaving out only one of them would
  change how the texture looks.
- The `pack.mcmeta` and `pack.png` files are never left out.

Please note that:

- The mcchanges must be the same game version the pack is used with. Otherwise,
  the pack may lose files that differ between versions.
- If your pack will be used together with other packs that sit below it,
  leaving out a file that is identical to the vanilla one lets the file of the
  other pack show through, instead of restoring the vanilla look.
- Files in pack overlay directories are never compared with the mcchanges.
- Files that are left out are reported as skipped. The command-line interface
  only prints them in the trace log level.

Example:

```toml
mcchanges_path = 'C:\path\to\1.8.9.jar'
```

### `mcchanges_version`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: not set

A mcchanges pack can hold the assets of many game versions in a single file or
directory. This option selects which version PackSquash compares the pack with.
It is an error for mcchanges packs that do not hold many versions.

If this option is not set or is empty, PackSquash does not use one game version.
It compares each pack file with the file with the same path in every game version
of the mcchanges pack that changed that file (a version that did not change a file
has the same file as the version before it, so it is not compared again), and leaves
the pack file out if it is identical to the file of any of them. Only the files with
the same path are compared. This catches a file that is the same as it was in an
older version. A texture is compared together with its animation metadata, and a
language key is removed if it has the value that it has in any version.
PackSquash says that it does this.

The risk is the following: a file that is identical to an old version, but is
different in the game version that the pack is for, is left out, and the game then
loads its own file for that version. If you know the game version, set it, which
compares only with that version.

If this option is `auto`, PackSquash chooses one game version by itself: it
compares the pack with every version of the mcchanges pack, and uses the one that
has the most pack files identical to its files. If several versions have as many,
it uses the newest of them. PackSquash prints which version it chose, how many files
are identical to it, and the best version that has fewer. The pack files that
identify the pack (like `pack.mcmeta`) and the language files are not counted for
this choice. If no pack file is identical to a file of any version, PackSquash uses the
newest version, which leaves out no file, and says so.

For a mcchanges pack that does not hold many versions, an unset or empty option does
nothing, as before, and `auto` is an error.

A mcchanges pack holds several versions if it has a `mcchanges.json` file at its
root, with this structure:

```json
{
  "format": 1,
  "versions": ["1.8.9", "1.9", "1.9.4"],
  "removed": { "1.9": ["assets/minecraft/textures/blocks/deleted.png"] },
  "hashed": { "1.9": { "assets/minecraft/sounds/new.ogg": "sha1:0123abcd..." } }
}
```

- `versions` lists the versions from the oldest to the newest.
- Every version has a directory named after it, like `1.9/assets/minecraft/...`.
  The directory of the oldest version holds all of its files. The directory of
  any other version only holds the files that the version added or changed
  relative to the previous one.
- `removed` lists, for each version, the files that the version deleted relative
  to the previous one.
- `hashed` is optional. For each version, it lists files that the version added
  or changed, but whose contents are not stored, only their hash, written as
  `sha1:` or `sha256:` followed by the hexadecimal digest. It is used for audio
  files, which are big and which packs rarely copy. PackSquash leaves out the
  files of the pack that have that hash. A `sha1:` or `sha256:` token is compared
  byte for byte, so a re-encoded file does not match.
- A **hashes-only** mcchanges pack stores no files at all, only `hashed` tokens, which
  makes it much smaller. Besides `sha1:` and `sha256:`, a token can be:
  - `png:<width>x<height>:<digest>`: the SHA-256 digest of the RGBA8 pixels of a
    texture. A pack texture matches if it has the same size and pixels, the same
    way that PackSquash compares textures with a normal mcchanges pack. The
    color of fully transparent pixels is ignored.
  - `json:<digest>`: the SHA-256 digest of a JSON file written with sorted keys
    and no spaces. Formatting and key order do not matter. A file with a decimal
    number that is extremely small or big may not match, and is kept.
  - `langkeys:<digest>`: a language file. The `<path>.langkeys` file next to
    the files of the version holds a 12 byte hash of every key and value of the
    file, and the digest is the SHA-256 digest of that file. With these hashes
    PackSquash can still remove the keys that are identical to the game, as
    [`mcchanges_skip_lang`](#mcchanges_skip_lang)
    describes. A whole language file that is identical is dropped by that option.
  - `langfull:<digest>` and `langdelta:<digest>`: the compact form of `langkeys:`. The
    `<path>.langkeys` file next to the files of the version holds 8 byte hashes, and the
    digest is the SHA-256 digest of that file. A `langfull:` file lists the hashes of every
    entry (sorted). A `langdelta:` file only has the changes since the last version that
    mentions the same file: a little endian 32 bit number with the count of added hashes, the
    added hashes, and then the removed hashes. PackSquash starts at the selected version, goes
    back until a `langfull:` (or `langkeys:`) token, and applies the changes in order. A file
    with a wrong digest, or a change without its start, is not used. The hash of an entry is the
    first bytes of the SHA-256 digest of the key, a zero byte, and the value (the canonical JSON
    of the value for JSON files, the text after the equals sign for `.lang` files).

  A token that PackSquash does not understand never matches, so the file is kept.

To look up a file in the selected version, PackSquash checks the directory of
that version first, then the directories of the previous versions, and stops at
the first version that has the file or deleted it. This keeps a mcchanges pack
for many versions close to the size of a few full versions.

Ready-made hashes-only files for Java Edition and for Bedrock Edition are in the
Releases of the [mc-changes](https://github.com/mocny-gaz/mc-changes) repository
(`mcchanges-java.jar` and `mcchanges-bedrock.jar`). The `tools` folder of that
repository has the script that builds them. It compares each version with the
version right before it, and it can update an existing file when new game
versions come out. A hashes-only file holds no game files. A file with the game
files themselves (`mcchanges-full-*.jar`) belongs to Mojang, so keep it on your
computer and do not publish it. Archives with more than 65535 entries are
supported.

Example:

```toml
mcchanges_path = 'C:\path\to\mcchanges.jar'
mcchanges_version = '1.21.4'
```

### `mcchanges_skip_lang`

The old name `skip_language_keys_identical_to_mcchanges` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If a [mcchanges pack](#mcchanges_path) is set, language files lose the
entries that have the same value as the entry with the same key in the language
file of the mcchanges pack with the same path. This applies to the `.json` files
of modern versions and the `.lang` files of old ones, in the `lang` directory of
each namespace. The game falls back to the mcchanges pack for the removed
entries, so players see the same translations. Language files that end up with
no entries are left out of the result ZIP file.

Please note that:

- The remaining JSON entries are written without formatting, in their original
  order. Comments and blank lines of `.lang` files are kept.
- When a `.lang` file repeats a key, the game uses its last value, and so does
  PackSquash when deciding whether the key is identical to the mcchanges.
- Files that are not valid language files are left as they are.
- PackSquash may reuse files from a previous result ZIP file if they did not
  change. If you change the mcchanges pack, delete the previous ZIP file first.

This option has no effect if `mcchanges_path` is not set.

### `optifine_sky_unused`

The old name `skip_unused_optifine_sky_images` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

OptiFine custom sky entries are `.properties` files in `optifine/sky` that name
the image they use. Packs often ship sky images that no entry names, because
they are leftovers or because the entries that used them were removed. If
`true`, PackSquash leaves those unused images out of the result ZIP file. An
image counts as used if any sky entry mentions its file name. If the pack has no
sky entries at all, no image is considered unused.

This option has no effect unless [`optimise_mods`](#optimise_mods) contains
`'OptiFine'`.

Example:

```toml
optimise_mods = ['OptiFine']
optifine_sky_unused = true
```

### `optifine_sky_merge`

The old name `merge_identical_optifine_sky_images` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

Packs sometimes ship the same OptiFine custom sky image several times under
different names. If `true`, PackSquash merges the images of each `optifine/sky`
directory that have identical bytes into one:

- The first image in path order is kept. The other ones are left out of the
  result ZIP file.
- The sky entries (`.properties` files) of the same directory that mention a
  left out image are changed to mention the kept image. Only whole file names
  are replaced, so `b.png` is replaced in `source=./b.png`, but not in
  `source=ab.png`.
- An image is not merged if a sky entry in another directory mentions its file
  name, because that entry may mean another image.

Images that are identical but sit in different directories are different images,
and are not merged. [`optifine_sky_unused`](#optifine_sky_unused)
can be combined with this option. Unused images are then found after the merge.

This option has no effect unless [`optimise_mods`](#optimise_mods) contains
`'OptiFine'`.

Example:

```toml
optimise_mods = ['OptiFine']
optifine_sky_merge = true
```

### `optifine_sky_fix`

The old name `skip_optifine_sky_entries_with_missing_images` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

OptiFine custom sky entries are `.properties` files that name the image that they
draw. If the image is not in the pack, old versions of OptiFine ignore the entry,
but new versions draw the missing texture, a pink and black pattern, in the sky. This
also happens when a pack is converted to another version and an image is lost on the
way. When this option is enabled, PackSquash leaves out the entries whose image is a
file of the `assets/minecraft/optifine` directory that the pack does not have.

PackSquash finds the image like OptiFine does: `path/file.png` is relative to
`assets/minecraft`, `~/path/file.png` to `assets/minecraft/optifine`, `./path/file.png`
to the directory of the entry, and `namespace:path/file.png` to the namespace. An entry
without `source` uses `sky<n>.png` next to it. PackSquash does not guess: an entry is
kept if its image is somewhere that the game or another pack can provide (any
directory other than `assets/minecraft/optifine`, and other namespaces), or if its path
is written in a way that is not understood.

OptiFine loads the numbered entries of a directory (`sky1.properties`, `sky2.properties`,
and so on) in order, and stops at the first number that does not exist. Leaving out an
entry in the middle would hide the entries after it. So PackSquash only leaves out an
entry if every entry with a higher number is left out too. It tells you which entries
it left out, and which ones it kept for this reason.

**Do not use this option on a pack that is still being made.** If the image is going
to be added later, the entry is gone, and writing it again is lost work. Use it on
finished packs, or to fix the skies of a pack that was converted to another version.

This option has no effect unless `optimise_mods` contains OptiFine. It does not look at
other OptiFine files, like connected textures or custom items, only at custom skies.

Example:

```toml
optimise_mods = ['OptiFine']
optifine_sky_fix = true
```

### `optifine_unused`

The old name `skip_unused_optifine_entries` still works.

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash leaves out the OptiFine entries that are not connected to anything. OptiFine ignores them, so
they only make the pack bigger. This covers:

- Connected textures (`optifine/ctm`), custom items (`optifine/cit`), custom animations (`optifine/anim`), custom
  GUIs (`optifine/gui`) and custom colors (`optifine/colormap`) entries, and the same in `mcpatcher`, when all the
  files that they use are missing from the pack. An entry is kept if at least one of its files is in the pack, if it
  uses a file that the game or another pack can provide (like `textures/item/stick`), or if PackSquash can not tell
  for sure what it uses.
- The connected textures tiles with a number as the name (`5.png`) that no entry uses, when PackSquash can tell for
  sure what every entry of their directory uses.

Do not use it on a pack that is still being made: a file that is added later is not used by the entries that were
left out. The custom sky entries have their own options.

This option has no effect unless [`optimise_mods`](#optimise_mods) contains OptiFine.

### `inline_functions`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash replaces the calls to data pack functions that have a single command with that command, and
leaves those functions out of the pack. This saves the call, and the file. A function is inlined when all of this is
true:

- It has exactly one command, not counting comments and empty lines. The command is not a macro line (`$`), does not
  start with `/`, and does not use `return`.
- It is not in the `minecraft` namespace.
- Every mention of its name in the `.mcfunction`, `.json` and `.mcmeta` files of the pack is a line that is only a
  call, like `function pack:name` or `execute as @a run function pack:name`. A mention in a function tag, an
  advancement, a `schedule` command, a text component or a call under `execute store` keeps the function.
- Its command does not call another function that is inlined.

Function files that have a line that ends with a backslash are not changed. Binary files, like structures, are not
read, so a command block in a structure that calls a function that was left out will fail. The same happens with
other data packs, and with players, that call a function that was left out. Do not use it on a function that other
packs or players use. PackSquash tells how many functions it inlined, and the debug log (`log = true`) names each of
them.

Example:

```toml
inline_functions = true
```

### `bedrock_minify_functions`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash removes the comments, the empty lines and the indentation of
the `.mcfunction` files of Bedrock Edition packs. It does not read the commands.

### `bedrock_minify_lang`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash removes the empty lines and the lines that start with `##` of
the `.lang` files of Bedrock Edition packs. A comment after a text stays.

### `bedrock_minify_scripts`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash removes the comments and the white space of the `.js` and `.mjs` files
in the `scripts` folder of Bedrock Edition packs. The names of variables, functions and
properties stay, so a script that builds names as text, or that uses `eval`, keeps working.
A script with a syntax error stays as it is. The scripts are read as modules, like the game
does. A source map file of a script does not match the result.

### `bedrock_minify_manifest`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash minifies the `manifest.json` file of Bedrock Edition packs.
Some tools read that file as text, so it stays readable by default.

### `bedrock_wav_to_ogg`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash converts the `.wav` files of Bedrock Edition packs to Ogg
Vorbis. **This is lossy**: the sound loses some quality, and the file gets much
smaller. The game finds sounds by their path without the extension, so the
definitions keep working. A `.wav` file stays as it is if the pack has an `.ogg`
file with the same name, or if `sound_definitions.json` or `music_definitions.json`
names a `.wav` file with its extension. Test the result in the game.

### `bedrock_fsb_to_ogg`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash converts the FMOD sound banks (`.fsb` files) in the `sounds` folder
of Bedrock Edition packs to Ogg Vorbis. Bedrock Edition plays an `.ogg` file for the same
sound path, and the sound definitions name the path without the extension. PackSquash reads
FSB5 banks with one sound of 1 or 2 channels that use FADPCM (the codec of the vanilla
banks) or 16 bit PCM. Other banks stay as they are. The vanilla cat sounds (46 banks, 817 KB) become 185 KB, about
4 times smaller.

**This is lossy.** The sound is compressed twice, first by FADPCM and then by Vorbis, and
the loop points of the bank are dropped. A bank stays as it is when an `.ogg` file with the
same name exists, or when the sound definitions name a `.fsb` file with its extension.
Test the result in the game.

### `bedrock_tga_to_png`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash converts the `.tga` textures of Bedrock Edition packs to PNG,
when that makes them smaller. This is lossless: not a pixel changes. The game finds
textures by their path without the extension, so the references keep working.
PackSquash only reads TGA files it understands for sure: 24 or 32 bit color, or
8 bit gray, plain or run length encoded. A `.tga` file stays as it is if the pack
has a `.png` file with the same name, or if any JSON file of the pack mentions
`.tga`.

### `round_numbers`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash rounds the decimal numbers of model JSON files to 4 decimals,
and writes the numbers that become whole as integers. In Java Edition packs, this
affects block and item models and OptiFine models. In Bedrock Edition packs, it
affects the JSON files in the `models`, `animations` and `particles` folders. **This is
lossy**: a number changes by 0.00005 at most. Files from tools like Blockbench, which
write many decimals, lose the most size. Test the result in the game.

### `bedrock_obfuscation`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash obfuscates Bedrock Edition packs, so the files are hard to read
and edit, and the game still reads them:

- The JSON files of `animation_controllers`, `animations`, `attachables`, `entity`,
  `models/entity` and `render_controllers` get random names. The game does not use
  those names, because it finds the files by the identifier inside. This needs a
  `resources` module in the manifest. The new names are in the debug log.
- Every JSON file gets a comment full of blank lines before the JSON, every character
  of every string written as a `\uXXXX` escape, and 2000 blank lines and a no-break
  space after it. The game reads the first JSON value and ignores the rest.

- The textures (`png`, `tga`, `jpg`) under `textures/` and the sounds (`ogg`, `wav`,
  `fsb`, `mp3`) under `sounds/` get random names in the same folder, and every JSON
  string in the pack that names them (with or without the extension) is rewritten.
  A file keeps its name when it is not certain that every use is found:
  - no JSON file of the pack names it (it may replace a vanilla file),
  - its name is one of the vanilla Bedrock files,
  - a script, function or language file, or a JSON file that PackSquash can not read,
    has its path in the text,
  - a JSON string only contains its path, has other letter case, is a key, or is a
    folder path that starts with it,
  - a `.texture_set.json` file is in the same folder.

- The identifiers that the pack defines get random names too: `geometry.` identifiers,
  `animation.` names, `controller.animation.` names and `controller.render.` names, and
  the names of the bones of the geometries of the pack.
  Every JSON string or key that is exactly one of them is rewritten, including the
  `geometry.child:geometry.parent` form. An identifier keeps its name when it is not
  certain that every use is found:
  - it is a vanilla identifier,
  - a script, function or language file, or a JSON file that PackSquash can not read,
    has it in the text,
  - a JSON string has it inside a longer text, such as a Molang expression, or with
    other letter case,
  - the pack defines two identifiers that only differ in letter case.

  A bone name changes only when every use of it is a bone of a geometry of the pack, its
  `parent` or a bone of an animation. It stays when it is a bone name of the vanilla models
  (the game animates those bones), when any other JSON string or key has it, such as a
  render controller `part_visibility` or `materials`, when a wildcard like `leg*` matches it,
  when a script or function has it as a word, or when another bone only differs in letter
  case. Particle names, sound events and entity events are never renamed, because a
  behavior pack or a command names them.

  A behavior pack or a script that uses an identifier of this resource pack by its
  name, like `/playanimation` or a block geometry, is not changed. Do not use this
  option on a resource pack whose identifiers another pack uses.

`manifest.json` and `contents.json` stay as they are, and so does a world template.
**The obfuscation can not be undone**, because the names are gone. Test the result in
the game.

### `bedrock_remove_unused`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash leaves out the textures (`png`, `tga`, `jpg`) and sounds (`ogg`, `wav`,
`fsb`, `mp3`) in the `textures` and `sounds` folders of Bedrock Edition resource packs that no
file of the pack names. This only works for packs that have a `resources` module, and it needs
the same checks as [`bedrock_obfuscation`](#bedrock_obfuscation), so a file stays when:

- it has the name of a vanilla file, because it replaces that file,
- it is in a folder with a `.texture_set.json` file,
- a script, function, language or material file, or a JSON file that PackSquash can not
  read, has its path, or a folder that holds it, in the text,
- a JSON key or a JSON string that is not the exact path names it.

**This is lossy.** A file that a behavior pack, another pack or a script names at run time, by
building the path, is gone. Test the result in the game.

### `bedrock_brarchive`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash puts the processed JSON files of some folders of Bedrock Edition packs in
`.brarchive` archives, and leaves the loose files out. This is what the pack optimizer of Mojang does.
An archive is an uncompressed bundle of files, which the game loads faster than many small files, and
which compresses better in the ZIP file, because the ZIP file has one entry less for each JSON file.

The folders are `animation_controllers`, `animations`, `attachables`, `entity`, `models` and
`render_controllers`, and the archives are in the `__brarchive` folder, named after the folder they
replace. The `models/entity` folder gets its own archive, `__brarchive/models/entity.brarchive`. A
subpack gets its own `__brarchive` folder. Other files, like `manifest.json`, stay as they are.
`manifest.json` is minified, and gets the `pack_optimization_version` key that the optimizer of
Mojang adds to the header.

PackSquash reads the archives of the pack it optimizes, whether this option is `true` or not, so a pack that
already has archives can be optimized, and then be stored with or without archives.

**Only Minecraft Bedrock Edition 1.26.40 and newer find the files in the archives.** Older versions
see a pack without those files, so do not use this option for packs that must work in them. This
option does nothing for world templates. Test the result in the game, because PackSquash can not.

### `bedrock_remove_vanilla_copies`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash leaves out the textures (`png`, `tga`, `jpg`) in the `textures`
folder of Bedrock Edition packs that are byte for byte the same as the vanilla texture
with the same path. The game already has that texture, so the pack looks the same. PackSquash
knows the hashes of the textures of Minecraft Bedrock Edition 1.26.70.3, from the
[Mojang bedrock-samples](https://github.com/Mojang/bedrock-samples). A texture stays when
its folder has a `.texture_set.json` file.

If a newer game version changes a vanilla texture, a pack that copied the old one would
show the new one after PackSquash leaves the copy out. Copies of textures that did not
change are always safe.

### `archive_depth`

The old name `archive_pack_search_depth` still works.

**Type**: [Integer](https://toml.io/en/v1.0.0#integer), from 1 to 16

**Default value**: `4`

How many directory levels below the root of an archive PackSquash looks into to
find the pack, when [`pack_directory`](#pack_directory) is an archive. A pack in
the root of the archive is at level 0. With `4`, a pack in
`a/b/c/d/` is found, and a pack in `a/b/c/d/e/` is not. A higher value is slower
on archives with many directories. This option has no effect when
`pack_directory` is a directory. Only the command-line program reads it.

Example:

```toml
pack_directory = 'C:\path\to\pack.7z'
archive_depth = 6
```

### `archive_max_mib`

The old name `archive_max_extracted_mib` still works.

**Type**: [Integer](https://toml.io/en/v1.0.0#integer), from 1 to 1048576

**Default value**: `16384` (16 GiB)

The most data that PackSquash extracts from an archive, in MiB, when
[`pack_directory`](#pack_directory) is an archive. If the pack in the archive is
bigger, PackSquash stops with an error before it fills the disk. Extracting more
than 500000 entries is also an error. In the bulk mode, the limit is for each extraction: the
packs of an archive, and each group of archives inside it. This option has no effect when
`pack_directory` is a directory. Only the command-line program reads it.

Example:

```toml
pack_directory = 'C:\path\to\pack.zip'
archive_max_mib = 2048
```

### `bulk_input_directory`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: not set, so the bulk mode is off

When set, PackSquash squashes every pack that it finds in this directory, one after
the other, instead of the single pack of [`pack_directory`](#pack_directory). A pack
is a directory with a `pack.mcmeta` file and an `assets` or `data` directory (or a
Bedrock Edition resource pack), or an archive that has such a pack. See
`pack_directory` for the archive formats.

The path can also be a single archive file, of any format that `pack_directory`
accepts. Its name and extension do not matter. PackSquash squashes every pack that is in
it, and the results go next to the archive. A file that is not an archive is an error.

PackSquash searches the subdirectories too, up to [`bulk_scan_depth`](#bulk_scan_depth)
levels. It does not search inside a pack, and it does not follow links.

PackSquash also opens the archives that are inside an archive, and the ones inside
those, as many levels as [`bulk_scan_depth`](#bulk_scan_depth) allows (at most 32), when they are not part of a pack (a `.zip` inside a pack is a
file of that pack and is left alone). The file extensions that are opened are the ones of
[`bulk_archive_extensions`](#bulk_archive_extensions), and a file is read by its contents. They are
extracted a few at a time, and each one is deleted from the temporary directory when it is
done, so a big archive full of archives needs the space of the biggest group and not of everything.

Every pack gives a ZIP file. Next to its input, it is named `PREFIX` + the name of the pack +
`SUFFIX` + `.zip`, where the name of an archive has no extension. An archive that has one pack
and nothing else gives one ZIP file. Any other archive, with several packs or with archives inside,
gives one archive of the same kind as the input, named `PREFIX` + the name of the archive +
`SUFFIX` + its extension, like `squashed_big.7z` for `big.7z`. It has what the archive has: a pack
in the directory `a/b/Pack` of the archive is `a/b/Pack.zip` in the result, a pack in the root of the
archive is a file with the name of the archive, and an archive inside the archive, like
`a/inner.zip`, is handled the same way, as `a/inner.zip` or as the directory `a/inner`. Only the
first name has the prefix and the suffix.

ZIP, 7z, TAR, TAR.GZ (`.tgz`) and TAR.BZ2 (`.tbz2`, `.tbz`) archives are written, compressed as much as
possible: Deflate level 9 for ZIP, which Windows opens without other programs, and LZMA2 level 9 for 7z.
An input of any other kind, like RAR, gives a ZIP archive. With
[`bulk_output_directory`](#bulk_output_directory), all of this goes to that directory.

In the bulk mode, `pack_directory` and `output_file_path` are ignored. All the other
options, and the options of files, are used for every pack. If a pack fails, PackSquash
goes on with the next one, prints what failed, and exits with the code 1 at the end. The
line of every pack has its number, its name and where it is, like
`[3/204] Pack name (C:\packs\big.zip > folder\inner.zip > Pack name)`, and how big it
was and how big the result is. A pack that is a whole archive counts as the size of the archive file, and
any other pack as the size of its files. When archives are inside archives, the total is not known before
they are opened, so the lines only have the number.

Inputs whose name starts with the prefix and ends with the suffix are skipped, because
they are the results of an earlier run. This only applies if the prefix or the suffix
is not empty. Only the command-line program has the bulk mode.

Example:

```toml
bulk_input_directory = 'C:\path\to\packs'
```

### `bulk_output_directory`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: not set, so the results go next to their inputs

The directory where the bulk mode writes the results, like `'C:\squashed'`. It is created if it
does not exist. When the input is a directory, the results go in a folder of the output directory with the name of the
input directory, and keep the folders that the input has: a pack in `C:\packs\games\Pack` gives
`bulk_output_directory\packs\games\Pack.zip`. If the folder already exists, the results go in
`squashed_packs`, and a result that already exists gets the prefix `squashed_` too. is written next to the inputs, and [`bulk_overwrite`](#bulk_overwrite) does nothing. If the
directory is the input directory, it is the same as not setting it. It can be inside the input directory: it
is not searched for packs.

Example:

```toml
bulk_input_directory = 'C:\packs'
bulk_output_directory = 'C:\packs_squashed'
```

### `bulk_output_prefix`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `'squashed_'`, or `''` when [`bulk_output_directory`](#bulk_output_directory) is set

The text that every result file name starts with in the bulk mode. It can be empty. It
can not have characters that are not allowed in a file name, like `/` or `:`.

### `bulk_output_suffix`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `''`

The text that every result file name ends with, before `.zip`, in the bulk mode. Like the
prefix, it can be empty and it can not have `/` or `:`.

### `bulk_overwrite`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

In the bulk mode, replaces the original archive with the squashed pack. `pack.7z` is
replaced by `pack.zip`, and `pack.zip` by the new `pack.zip`. The prefix and the suffix
are not used for these. PackSquash writes the result to a temporary file first, and only
changes the original after the result is complete. It does not replace a file that is
not the original, and it does not replace a directory ever: the result of a directory
pack is always a new file next to it. An archive with several packs, or with archives
inside, is not replaced. It does nothing when [`bulk_output_directory`](#bulk_output_directory) is set.

### `bulk_backup`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

With [`bulk_overwrite`](#bulk_overwrite), keeps the original archive with the extra
extension `.original`, like `pack.7z.original`. If the file for the backup exists
already, that pack is not replaced. When `false`, the original is deleted after the
result is complete, and it is lost.

### `bulk_dry_run`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

In the bulk mode, only tells what would happen: which packs it finds, and where the
results would go. Nothing is extracted, squashed, written or changed. The archives inside
archives are not opened, so it only says that they are there.

### `bulk_report_file`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: not set

A text file where the bulk mode writes the same report that it prints: a line for each
pack, each skipped file with the reason, and the summary. It also works in a dry run.

### `bulk_archive_extensions`

**Type**: [String](https://toml.io/en/v1.0.0#string), the extensions separated by commas

**Default value**: `'zip,7z,rar,tar,gz,tgz,xz,txz,zst,tzst,bz2,tbz2,mcpack,mcaddon,mctemplate'`

The file extensions that the bulk mode opens as archives, to look for packs. The case and
the dots do not matter. `jar` is not in the list on purpose: the jar files of mods have a
`pack.mcmeta` file and an `assets` directory too, so they look like packs. A file with one
of these extensions is read by its contents, so a file that is not an archive is skipped. The
list is also the one for the archives that are inside archives.

### `bulk_scan_depth`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer), from 1 to 256

**Default value**: `32`

How many directory levels below [`bulk_input_directory`](#bulk_input_directory) the bulk
mode searches. A pack or an archive directly in the input directory is at level 1. It is
also how many levels deep the bulk mode looks for packs inside an archive, so a pack that
is 10 folders deep in a `.7z` file is found with a value of 10 or more. For archives, the
value of [`archive_depth`](#archive_depth) is used if it is higher.

The same number is how many archives can be inside each other: with `2`, an archive inside
an archive is opened, and one more level is skipped, with a line in the report that says so.
It can not be more than 32, whatever the value is.

### `log`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

When `true`, PackSquash writes a debug log: a text file with every detail of what it did
and decided, so that a problem can be understood and fixed without having the pack. Send
this file when something does not work as it should. See [`log_file`](#log_file) for where it
is written. The log is replaced in every run. PackSquash prints where it wrote it.

The log has, with the time of each line:

- The version and build of PackSquash, the operating system, the command line, the working
  directory, the temporary directory, the `PACKSQUASH_LOG` and `RUST_LOG` environment variables
  and the `PATH`, which says which helper programs can be found.
- The whole options file, as it is, and the options that only the command-line program reads.
- The pack: the edition (Java or Bedrock), the Minecraft quirks that it works around, the asset
  types that apply to the game versions of the pack metadata, and the overlay directories.
- Every pack file: where it is and its size, the asset types that match its path, which file
  options it tries and which one fits, and how it ended (optimized, copied as it is, skipped,
  or an error), with the reason.
- The mcchanges pack: where it is, what it is, the game version, and the layer that each pack
  file was found in. For each file, which entry it was compared with, the hash token of the
  mcchanges pack, the hash token that the pack file has for the same algorithm, and whether they
  are identical. Also the language keys that were removed, and how many pack files are identical
  to each game version when the version is chosen automatically.
- The OptiFine sky entries: the image that each one uses, how its path was resolved, and whether
  the image is in the pack.
- Archives: the first bytes of the file, which format they are, how many entries and files they
  have, which packs were found, which entries were not extracted because their name is not safe
  or because they are links, and the helper programs that were run, with what they printed.
- The bulk mode: what was searched and not searched, and what happened to each pack.
- Every error, with all the errors that caused it, and the technical details of each. For
  example, the kind of an input and output error and its code in the operating system, why a
  Vorbis audio file could not be read, why a PNG image could not be decoded, or why an archive
  could not be opened.
- The panics, with their backtrace, and the exit code at the end.

The log has the paths of your files and the text of your options file. Read it before you
publish it.

Example:

```toml
log = true
```

### `log_file`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `'packsquash-debug-NAME.log'` where the output is, where `NAME` is the
name of the input: the `pack_directory` (an archive without its extension), or the
[`bulk_input_directory`](#bulk_input_directory). Where the output is means the directory of
[`output_file_path`](#output_file_path), or in the bulk mode the
[`bulk_output_directory`](#bulk_output_directory), or the input directory if there is none

The path of the debug log file, if [`log`](#log) is `true`. A directory that does not exist is
created. A path with no directory is in the working directory. It is an error to set
this option when `log` is not `true`. Characters that a file name can not have are replaced
with `_` in `NAME`, and `NAME` has at most 60 characters. If the file can not be written, PackSquash says so and
goes on without a log.

Example:

```toml
log = true
log_file = 'C:\\path\\to\\debug.log'
```

### `zip_spec_conformance_level`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `pedantic`

PackSquash uses a custom ZIP compressor that is able to balance ZIP file
specification conformance and interoperability with increased performance, space
savings, compressibility, and protection against external programs being able to
extract files from it. This option lets you choose the ZIP specification
conformance level that is most suitable to your pack and situation. The
following levels are available:

- `pedantic`: the generated ZIP files will follow the ZIP file specification to
  the letter, with the objective that they can be used with virtually any ZIP
  file manipulation program. This is a safe and user-friendly default, but it
  has a big downside: PackSquash can't do anything that may render the ZIP files
  it generates unconventional. This means that identical files after file
  type-specific optimizations will not be stored only once (i.e., deduplicated),
  the generated ZIP files will not contain the metadata needed to reuse them in
  future runs to speed up execution, files will be able to be extracted from
  them as normal, and compressibility of the ZIP file internal structures will
  not be improved. Anyway, you still get file type-specific optimizations,
  Zopfli compression, and metadata removal in both the generated ZIP and the
  pack file, which usually have a big impact on pack sizes.
- `high`: similar to `pedantic`, but it allows storing the metadata needed to
  reuse the generated ZIP files in future PackSquash runs. This metadata is
  stored in a way that is compatible with the vast majority of ZIP file
  manipulation programs, although it technically does not conform to the ZIP
  file specification, so, while it is technically possible to find a program
  that rejects the file, in practice that is highly unlikely.
- `balanced`: like `high`, but enables deduplication of identical files in the
  generated ZIP file. This yields significant space savings if somewhat big
  files are repeated in your pack, like textures or sounds, although it also
  helps with smaller files. Some ZIP file manipulation programs will still
  properly work when files are deduplicated, while others will not, so while
  this has a significant impact on interoperability, how that matters to you
  depends on what programs you expect to use with the ZIP file.
- `disregard`: PackSquash will use every trick up its sleeve to give you every
  feature it offers, including extraction protection and improved internal ZIP
  file structures compressibility, without any consideration for
  interoperability whatsoever. The only constraint is that the pack works as
  usual within Minecraft.

The following table summarizes and compares what each available conformance
level offers.

|                                                                          |   `pedantic`  |       `high`                  |      `balanced`     | `disregard` |
| :----------------------------------------------------------------------: | :-----------: | :---------------------------: | :-----------------: | :---------: |
| File type-specific optimizations                                         |       ✔       |               ✔               |          ✔          |      ✔      |
| Zopfli compression                                                       |       ✔       |               ✔               |          ✔          |      ✔      |
| Metadata removal<sup>*1</sup>                                            |       ✔       |               ✔               |          ✔          |      ✔      |
| Identical file deduplication                                             |       ✘       |               ✘               |          ✔          |      ✔      |
| Extraction protection<sup>*2</sup>                                       |       ✘       |               ✘               |          ✘          |      ✔      |
| Improved internal ZIP file structures compressibility<sup>*3</sup>       |       ✘       |               ✘               |          ✘          |      ✔      |
| Programs that can safely manipulate the output ZIP file                  |      Any      | The vast majority of programs |   Select programs   | As few as possible |
| Potential distribution and storage issues<sup>*4</sup>                   |      None     |              None             |         Some        |  Some more  |
| Levels whose output ZIP files can be reused with this level<sup>*5</sup> |       —       | `high`, `balanced`  | `high`, `balanced`  | `disregard` |
| Appropriate for | Using PackSquash for the first time, pack archival and backup, permissively licensed packs, trusting the users of your pack, fostering collaboration and innovation | Similar use cases as `pedantic`, but you want to take advantage of reusing previous ZIP files | Similar use cases as `high`, but you want file deduplication too | Proprietary packs whose usage you want to limit, especially for public server resource packs; just getting the best optimization possible |

<sup>*1</sup> Metadata removal includes non-critical PNG headers, Vorbis
comments and ID3 tags, and filesystem metadata such as creation time,
modification time, permissions, and proprietary user. This improves privacy and
reduces file sizes.

<sup>*2</sup>
> [!IMPORTANT]
> Due to Minecraft limitations, extraction protection is done using techniques
> that are not considered secure by modern information security standards (more
> specifically, they do not hold the [Kerckhoffs's
> principle](https://en.wikipedia.org/wiki/Kerckhoffs%27s_principle)). In order
> words, it is not reasonable to expect strong security guarantees from this
> protection.

<sup>*3</sup> Compressibility improvements do not reduce the actual size of the
generated ZIP files. However, they may allow for higher savings if the generated
ZIP files are compressed again. This is useful when serving packs over an HTTP
server with static compression enabled because it reduces bandwidth
requirements, transparently compressing and decompressing the pack while it is
being downloaded.

<sup>*4</sup>
> [!WARNING]
> *While using progressively higher levels of ZIP specification non-conformance
> can be effective for optimizing a pack's size and protection, the possibly
> desirable fact that such generated files are not as easily readable by other
> programs can backfire in several ways*.
>
> Some ways that happened to users are outlined below:
>
> - Some hosting services attempt to read uploaded ZIP files for validation, and
>   if they cannot do so because the ZIP file is unreadable, the pack may be
>   rejected. For instance, [mc-packs.net](http://mc-packs.net) is a
>   known-affected hosting service, whereas Dropbox, AWS S3, Azure Blob Storage,
>   Cloudflare R2, and most other generic web and file hosting services are
>   unaffected.
> - Security software that scans ZIP files may flag such packs as suspicious
>   because the protection techniques used by PackSquash can also be exploited
>   by malicious actors in other programs to bypass security controls. Depending
>   on the security software configuration, the pack file may be deleted or made
>   unreadable, causing issues with pack transfer and/or loading. While this
>   typically isn't a problem for most users, who generally connect to the
>   Internet through residential ISP gateways and at most run Windows Defender,
>   some users may have stricter antivirus software, be connected to networks
>   with enhanced security measures (such as those in academic or corporate
>   environments, where DPI firewalls, proxies, and IDS/IPS systems are common),
>   or use services that perform these checks (e.g., attach the pack to an email
>   whose mail servers scan attachments with an affected antivirus solution).
>   See also [issue
>   #317](https://github.com/ComunidadAylas/PackSquash/issues/317) for more on
>   this.
> - Different Minecraft clients handle ZIP specification non-conformances
>   differently, meaning a pack that works fine on one client may be rejected by
>   another that has different mods, is configured differently, or is of a
>   different game version. While PackSquash usually hides such differences
>   effectively, and no known Minecraft mods alter the game decompression
>   routines, there's no guarantee that this will remain the case in the future.
> - If the original pack files are lost and no backups are available, recovering
>   the optimized files may be more challenging due to the difficulty in
>   extracting them reliably.
>
> In light of these potential drawbacks, we recommend thoroughly testing and
> analyzing how lower ZIP specification conformance levels might affect you and
> your users before deploying packs to production or a wider audience. It's also
> important to ensure you have the capacity to troubleshoot and address the
> consequences of the decision you make. For what it's worth, the authors of
> PackSquash have not found evidence of these negative effects causing
> widespread problems on several established servers.

<sup>*5</sup>
> [!IMPORTANT]
> In general, *you should be careful when you try to reuse a generated ZIP file
> to speed up the optimization of a pack if you do any modification to the
> options file, update PackSquash, move that file between devices, modify it
> outside of PackSquash, or the set of Minecraft quirks to work around changes*.
>
> Failure to follow this advice may lead to the generation of incorrect ZIP
> files in ways that may not be immediately obvious. Just changing the
> conformance level to another that is compatible with the level used in the
> previous run is fine, however. It is also okay to reuse a generated ZIP file
> as many times as desired if you don't change anything.
>
> These are the catches you should keep in mind:
> - First of all, you may set the
>   [`never_store_squash_times`](#never_store_squash_times) option to a value
>   that does not save the metadata needed to reuse ZIP files, independently of
>   the conformance level. You should not reuse ZIP files that were generated
>   with this option enabled (i.e., set to `true`) after you disable it (i.e.,
>   set it to `false`). Doing the opposite thing (i.e., from `false` to `true`)
>   is fine, but that will end up not reusing the ZIP file.
> - Any change to an option that affects how files are compressed or optimized
>   will not be applied for non-modified files because they will not be
>   processed again.
> - If the set of [Minecraft quirks](#work_around_minecraft_quirks) to work
>   around changes, either because PackSquash detects that the pack was upgraded
>   or downgraded to work with another Minecraft version or you've explicitly
>   set them to a different value, the change will not be applied for
>   non-modified files.
> - PackSquash quickly detects whether a file was modified or not by looking at
>   the modification timestamp provided by the filesystem and comparing it with
>   an encrypted timestamp stored in the ZIP file. The encryption key used is
>   device-specific (see the documentation on [system
>   identifiers](https://github.com/ComunidadAylas/PackSquash/wiki/Generated-ZIP-file-reuse-feature-design#system-identifiers)
>   for more information). If modification timestamps are not available or
>   reliable, this detection may not work as expected (this usually is not the
>   case unless you copy files between partitions or devices, though).
> - You should not modify otherwise reusable generated ZIP files outside of
>   PackSquash. Doing so may change the file structure or timestamp metadata in
>   ways that PackSquash doesn't expect. You can copy the generated file around
>   and read or extract files from it.
> - Some effort is made to make ZIP files generated in the current version of
>   PackSquash compatible with future versions, but this compatibility is by no
>   means guaranteed. It is best to start from scratch after updating PackSquash
>   unless you validate that the versions are compatible.
> - Reusing ZIP files that were generated with
>   [`size_increasing_zip_obfuscation`](#size_increasing_zip_obfuscation) set to
>   `false` after it is changed to `true`, and vice versa, is not safe. Trying
>   to do so will, in the best-case scenario, end up not reusing the ZIP file at
>   all, and in the worst-case scenario, corrupting data.

With these gotchas out of the way, to reuse a ZIP file that was previously
generated by PackSquash, it suffices to set
[`output_file_path`](#output_file_path) to the path of that file. The previous
version of the file will be overwritten after the pack is processed.

Example:

```toml
zip_spec_conformance_level = 'high'
```

### `size_increasing_zip_obfuscation`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If [`zip_spec_conformance_level`](#zip_spec_conformance_level) is set to
`disregard`, enabling this option will add more protections against inspecting,
extracting, or tampering with the generated ZIP file that will slightly increase
its size. This option does not affect whether protections that do not increase
the file size are added or not and does not have any effect if the conformance
level does not feature protection.

Example:

```toml
size_increasing_zip_obfuscation = true
```

### `percentage_of_zip_structures_tuned_for_obfuscation_discretion`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) in the [0, 100] interval

**Default value**: `0`

If [`zip_spec_conformance_level`](#zip_spec_conformance_level) is set to
`disregard`, this option sets the approximate probability for each internal
generated ZIP file structure to be stored in a way that favors additional
discretion of the fact that protection techniques were used, as opposed to a way
that favors increased compressibility of the result ZIP file. This option is
ignored for other conformance levels.

When this option is set to 0 (minimum value), every ZIP record will be stored
favoring increased compressibility. Conversely, when it is set to 100 (maximum
value), every ZIP record will be stored favoring increased discretion. Other
values combine increased discretion and compressibility.

Example:

```toml
percentage_of_zip_structures_tuned_for_obfuscation_discretion = 100
```

### `never_store_squash_times`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

This option controls whether PackSquash will refuse to store the metadata needed
to reuse previously generated ZIP files, and likewise not expect such data if
the output ZIP file already exists, thus not reusing its contents to speed up
the process in any way, no matter what the
[`zip_spec_conformance_level`](#zip_spec_conformance_level) is.

You might want to set this to `true` if you are concerned about the presence of
encrypted metadata in the generated ZIP files, do not care about potential
speedups in later runs, file modification timestamps are unreliable for some
reason, or do not want PackSquash to get and use a system ID in any way. In
fact, if PackSquash will not be run anymore on this pack, it is a good idea to
set this to `true`, as this improves compressibility a bit and removes the now
unnecessary metadata.

Example:

```toml
never_store_squash_times = true
```

### `threads`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) greater than zero

**Default value**: number of available physical CPU threads

The maximum number of concurrent threads that PackSquash will use to process the
pack files. Higher numbers can spawn more threads, so if your computer has
enough physical CPU threads, several files can be processed at once, improving
the speed substantially. However, you might want to use a lower number of
threads due to memory, power consumption, open file limitations or CPU time
limitation concerns. This number is tentative, meaning that PackSquash may spawn
extra threads for internal purposes.

Example:

```toml
threads = 4
```

### `spooling_buffers_size`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) greater than or equal to
zero

**Default value**: half of the available main memory reported by the operating
system / (number of available physical CPU threads + 1)

The maximum size of the in-memory buffers that temporarily hold data to be
written to the generated ZIP file, in MiB. Ideally, if the buffers are big
enough to hold the entire ZIP file and any additional scratch data, PackSquash
will work almost entirely in memory and not do any disk operation, which is
pretty fast. However, if some buffer grows bigger than this size threshold, it
has to be rolled over to disk, which usually is much slower to operate with than
main memory, because otherwise PackSquash could run out of available memory and
be forced to abort its execution, which is a bad thing. The default value is
meant to be an educated guess of the optimum value, taking into account the
installed physical memory (RAM), the size of the pagination file or swap, the
amount of memory currently used by other applications, that other applications
may be launched or increase their memory demands while PackSquash executes, and
the fact that PackSquash uses a buffer for each thread that processes packs +
one for the generated ZIP file.

If you run into out-of-memory errors while executing PackSquash, try
decrementing this value to be able to use it without such problems. Conversely,
if you observe that PackSquash disk usage suddenly rises notably and there is
enough available memory to spare, try incrementing this value for maximum
performance.

Example:

```toml
spooling_buffers_size = 128
```

### `zip_comment`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `''` (empty string; no comment)

The comment string that will be attached to the output ZIP file, which is
displayed by some ZIP file manipulation programs when examining the archive.
This string is limited to 65535 US-ASCII characters in size, must not contain
some special character sequences that are internally used by the ZIP format to
delimit its structures, and is guaranteed to be placed at the end of the output
ZIP file.

While it is also possible to attach text notes to a ZIP file by adding a file
with a well-known name to it, and doing so is required for non-text or complex
data that takes more than 65535 characters, comment strings are usually
displayed more prominently in user interfaces and more convenient for programs
to read, rendering them more suitable for purposes like storing important
user-facing notices and file tracking metadata.

Example:

```toml
zip_comment = 'Created with PackSquash'
```

## Per-file options

PackSquash supports customizing how several pack file types are compressed, on a
per-file basis, via [tables](https://toml.io/en/v1.0.0#table). Tables represent
a group of options that are applied to the files whose relative path matches a
[extended glob pattern
syntax](https://docs.rs/globset/0.4.8/globset/index.html#syntax) contained in
the table name.

For matching, the path component separator is normalized to a forward slash (/),
so the configuration files are operating system agnostic. Also, the `*` and `?`
metacharacters can never match a path separator. The backslash character may be
used to escape special characters.

For example, you can match any files inside a "music" or "ambience" folder that
have a non-empty name and an audio file extension with the following pattern:

```glob
**/{music,ambience}/?*.{og[ga],mp3,wav,flac}
```

Another example that matches the same files as before, but only when they are in
the "music" or "ambience" folders of a resource pack assets folder is:

```glob
assets/*/sounds/{music,ambience}/?*.{og[ga],mp3,wav,flac}
```

Keep in mind that if your pattern contains a dot or characters that are not
ASCII letters, ASCII digits, underscores, and dashes (A-Za-z0-9_-), you will
need to put them in a string (i.e., between single quotes, like `'this'`) when
writing the table name in the options file.

Of course, different file types require different options. PackSquash will
detect on the fly the file type the configuration you write is intended for. If
several patterns match a single file, PackSquash will use the first one that
customizes options appropriate for the file type, and if no pattern is
appropriate or no pattern matches, use default options. There is a list of
options you can change per file type below.

### Audio files

You can customize how PackSquash transcodes the audio files of a pack via the
following [key and value pairs](https://toml.io/en/v1.0.0#keyvalue-pair).

#### `transcode_ogg`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When `true`, Ogg files will be reencoded again to apply resampling, channel
mixing, pitch shifting, and bitrate reduction, which may degrade their quality,
but commonly saves quite a bit of space. If you change it to `false`, Ogg files
will be added to the generated ZIP file without being reencoded or modified.
Non-Ogg audio files will be reencoded no matter the value of this option.

Example:

```toml
transcode_ogg = false
```

#### `two_pass_vorbis_optimization_and_validation`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When `true`, an additional fast two-pass optimization and validation step will
be performed on the generated Ogg Vorbis file before it is added to the pack,
regardless of whether it has been transcoded. This enables PackSquash to ensure
that the audio file will work fine in Minecraft, losslessly reduce its size by
an average of 5%, and optionally obfuscate it to thwart its playback outside of
Minecraft (see also [`ogg_obfuscation`](#ogg_obfuscation)).

Due to how fast and unobtrusive this step is, it's usually best to leave it
enabled. Good reasons to disable it include troubleshooting and wanting a
slightly faster execution at the cost of missing out on the features described
above.

Example:

```toml
two_pass_vorbis_optimization_and_validation = true
```

#### `channels`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) greater than zero

**Default value**: number of channels of the input audio data

Specifies the number of audio channels that the processed audio file will have
in the generated ZIP file. Values different to 1 (mono) or 2 (stereo) make
little sense to use with current versions of Minecraft and are not allowed. As
per [MC-146721](https://bugs.mojang.com/browse/MC-146721), Minecraft computes
positional sound effects depending on whether sounds are mono or stereo, so even
though mono sounds are more space-efficient (because they contain half the
samples), downmixing stereo sounds to mono or upmixing mono sounds to stereo has
side effects.

It should be noted that, although mono files contain half the audio data than
stereo ones, this does not necessarily translate to half the space savings. The
Vorbis codec used in Ogg files employs [joint
encoding](https://en.wikipedia.org/wiki/Joint_encoding), which is pretty space-efficient for common sounds.

Example:

```toml
channels = 2
```

#### `sampling_frequency`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) greater than zero

**Default value**: `40050` (40.05 kHz) for stereo audio, `32000` (32 kHz) for
mono audio

Specifies the sampling frequency (i.e., number of samples per second) to which
the input audio file will be resampled (in Hertz, Hz). If this frequency is
higher than the sampling frequency of the input audio file, the resampling will
be skipped to avoid wasting space with redundant samples.

As per the [Nyquist-Shannon
theorem](https://en.wikipedia.org/wiki/Nyquist%E2%80%93Shannon_sampling_theorem),
for a given sampling frequency of 𝑥 Hz, only frequencies up to 𝑥 ÷ 2 Hz can be
recreated without aliasing artifacts, in general. Human speech typically employs
frequencies up to 6 kHz, so a sampling frequency of 12 kHz saves space while
still providing acceptable audio quality. However, other sounds (e.g., music)
have a broader frequency spectrum, up to 20 kHz (the generally accepted upper
limit of the human hearing range). Therefore, in any case, a frequency greater
than 40 kHz is wasteful for encoding audio that will be heard by humans and is
not meant to be edited any further. The default value is meant to sound faithful
to vanilla sounds that have a wide frequency spectrum while still providing
significant savings.

Example:

```toml
sampling_frequency = 44100
```

#### `empty_audio_optimization`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, empty audio files (i.e., with no audio data, or full of complete
silence) will be replaced with a special empty audio file that is optimized for
size and contains no audio data. This kind of file works fine in Minecraft and
most media players, but some may consider the lack of audio data an error.

This option is only honored if the audio file is being transcoded, which is
always the case when the `transcode_ogg` option is set to `true`.

Example:

```toml
empty_audio_optimization = false
```

#### `bitrate_control_mode`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `CQF`

The bitrate control mode used during transcoding. Different bitrate control
modes have different tradeoffs between audio quality, file size, bandwidth
predictability, and encoding speed. They also affect how the
[`target_bitrate_control_metric`](#target_bitrate_control_metric) is
interpreted, if specified. The available bitrate control modes are:

- `CQF` (Constant Quality Factor): the encoder will interpret the target metric
  as a quality factor and will try to keep the perceived subjective quality
  constant at all times. The encoder will have no hard pressures to limit the
  bitrate in any way, although the quality metric tends to be strongly
  correlated with an average bitrate for typical signals.
  - When in doubt, use this mode, as it provides an effective balance for most
    situations.
  - The quality factor (i.e., the target metric) is expected to be in the range
    [-2, 10], where -2 is the worst audio quality, and 10 is the best.
  - Some advantages of this bitrate control mode include:
    - It adapts well to different sampling frequencies and channel counts: the
      encoder knows that it needs fewer bits to encode mono signals than stereo
      signals of the same quality level, for example.
    - Unlike with bitrates, it's not possible to ask for unsupported quality
      levels.
    - Easy-to-encode audio segments are stored in minimal space, with consistent
      quality: there is no pressure to meet an average bitrate.
    - Performance is significantly higher than when using ABR or CABR modes,
      because the encoder bitrate management engine is not involved.
  - Some disadvantages of this bitrate control mode include:
    - The relationship between the quality factor and the actual average bitrate
      is difficult to predict accurately.
    - There are no guarantees against difficult to encode segments significantly
      bumping the average bitrate.
- `VBR` (Variable BitRate): the encoder will interpret the target metric as an
  approximate bitrate in kbit/s, internally translating it to a quality factor.
  Therefore, this mode is equivalent to CQF, but with the quality factor
  selected in a different way.
  - Some advantages of this bitrate control mode over CQF include:
    - The relationship between quality factor and actual average bitrate is
      easier to predict.
  - Some disadvantages of this bitrate control mode over CQF include:
    - The same bitrate may yield different quality levels for different audio
      signals, or be too high or too low for the quality factors that apply to
      the signal.
- `ABR` (Average BitRate): the encoder will interpret the target metric as an
  average bitrate in kbit/s, and will be coerced to maintain that bitrate for
  the entire audio signal by using a bitrate management engine. No specific
  subjective quality level will be targeted.
  - Some advantages of this bitrate control mode over CQF and VBR include:
    - The actual average stream bitrate is guaranteed to be very close to the
      specified average bitrate. Therefore, the resulting file sizes are more
      predictable.
    - The maximum instantaneous bitrate for an audio segment can be higher than
      the average for a small time window, as long as it doesn't affect the
      long-term average.
  - Some disadvantages of this bitrate control mode over CQF and VBR include:
    - Setting too low bitrates for the input signal may severely degrade audio
      quality, while setting too high bitrates may waste space on padding the
      data to maintain the average.
    - Easy-to-encode audio segments may be stored with more bits than necessary
      for a given quality level in order to maintain the average bitrate.
      Conversely, harder-to-encode segments may sound worse when the encoder is
      already outputting at a high bitrate, as it will be deprived of bits to
      devote to them. The resulting subjective quality will be more
      inconsistent.
    - Performance is significantly worse than when using CQF or VBR due to the
      bitrate management engine being engaged.
- `CABR` (Constrained Average BitRate): the encoder will interpret the target
  metric as a hard maximum bitrate and internally select a slightly lower
  average bitrate than the maximum to maintain. This mode is similar to ABR, but
  with the addition of a maximum bitrate.
  - Some advantages of this bitrate control mode over ABR include:
    - The actual average bitrate is guaranteed to never exceed the specified
      maximum bitrate, which limits the maximum file size with certainty.
  - Some disadvantages of this bitrate control mode over ABR include:
    - To ensure that the hard maximum bitrate is never exceeded, a lower average
      bitrate will be targeted, which provides headroom for hard-to-encode
      segments, but usually results in inferior quality.

Because the default value of `target_bitrate_control_metric` is a quality
factor, specifying it when selecting a bitrate control mode other than `CQF` is
required.

Example:

```toml
bitrate_control_mode = 'VBR'
```

#### `target_bitrate_control_metric`

**Type**: [Float](https://toml.io/en/v1.0.0#float)

**Default value**: `0.25` (quality factor, ≈68 kbit/s at 44.1 kHz) for stereo
audio, `0.0` (quality factor) for mono audio

The metric to use as a target for the specified bitrate control mode when
transcoding. Depending on the [selected bitrate control
mode](#bitrate_control_mode), this will be interpreted as a quality factor,
average bitrate, approximate bitrate, or maximum bitrate.

Example:

```toml
target_bitrate_control_metric = 48 # To be interpreted as a bitrate in kbit/s
```

#### `ogg_obfuscation`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, the generated Ogg Vorbis files will be mangled so that they will be
harder to play outside of Minecraft. The obfuscation technique used by
PackSquash is not robust against some scenarios or expert knowledge, but it does
not increase file size.

This option is only taken into account if
[`two_pass_vorbis_optimization_and_validation`](#two_pass_vorbis_optimization_and_validation)
is set to `true` and the
[`ogg_obfuscation_incompatibility`](#work_around_minecraft_quirks) quirk is not
being worked around.

Example:

```toml
ogg_obfuscation = true
```

#### `target_pitch`

**Type**: [Float](https://toml.io/en/v1.0.0#float)

**Default value**: `1.0`

Sets the in-game pitch shift coefficient that will result in the audio being
played back at its original speed, affecting the perceived pitch and tempo. This
coefficient is specified as an argument to the
[`playsound`](https://minecraft.gamepedia.com/Commands/playsound#Arguments)
command and other places where Minecraft accepts a sound pitch number. For
values smaller than 1, the audio stored in the generated ZIP file will be sped
up, so it has less duration, and the generated file is smaller. Conversely, for
values larger than 1, the audio file will be slowed down, be longer, and thus
bigger. A value that exactly is one does not modify the audio.

Changing the sampling frequency is a better way to save space than using this
option. The effect on audio quality and file size that this option has is
similar to lowering or increasing the sampling rate by the same factor. However,
because this option enforces the sound playback to be pitch-shifted for it to
sound right, this coefficient can be used as a shared secret, slowing down
ripping attempts. Nevertheless, the offered protection is weak: there is a
theoretical maximum of 2<sup>30</sup> keys (i.e., 32-bit IEEE 754 floating-point
numbers in (0, 2], the interval accepted by Minecraft), which by itself is not
difficult to brute force, and further practical considerations reduce the
keyspace significantly.

Example:

```toml
target_pitch = 1.5
```

### JSON files

You can customize how PackSquash optimizes the `.json`, `.jsonc` (JSON with
comments), `.mcmeta` and `.mcmetac` files of a pack with the following [key and
value pairs](https://toml.io/en/v1.0.0#keyvalue-pair). If
[`optimise_mods`](#optimise_mods) includes `OptiFine`, these options also apply to
`.jem`, `.jemc`, `.jpm`, and `.jpmc` files. If [`optimise_mods`](#optimise_mods)
includes `Minecraft Transit Railway 3`, these options also apply to custom model
files with `.bbmodel` and `.bbmodelc` extensions.

#### `minify_json`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When `true`, the JSON data will be minified, removing comments and unnecessary
whitespace to improve space savings. If this is changed to `false`, the JSON
will be prettified instead, reindenting it and adding spaces that make the
content easier to read by humans, which takes more space but ensures consistent
formatting. In any case, PackSquash will validate the JSON file.

Example:

```toml
minify_json = false
```

#### `delete_bloat_keys`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If this option is set to `true`, PackSquash will delete known-superfluous keys
from JSON files, like credits or metadata added by pack authoring tools, that
are completely ignored by Minecraft. This improves privacy and space savings. On
the contrary, when set to `false`, those keys will be left as-is in the JSON
file.

Example:

```toml
delete_bloat_keys = false
```

#### `always_allow_json_comments`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash will allow comments in JSON files whose usual extension
does not end with an extra `c` letter, which explicitly marks the file as having
an extended JSON format that may contain comments. If `false`, comments will
only be allowed in JSON files with those specific extensions: `.jsonc`,
`.mcmetac`, etc.

Example:

```toml
always_allow_json_comments = false
```

#### `sort_json_object_keys`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, PackSquash will recursively sort JSON object keys by their
lexicographic order. This improves consistency by ensuring equivalent key sets
are always enumerated in the same order, and thus also compressibility. If
`false`, the original key order is preserved, which may be preferable when
working with mods that improperly rely on key ordering, or in cases where key
sorting turns out to be a wrong heuristic for compressibility.

Note that PackSquash may still not sort the keys of JSON objects no matter the
value of this option if it detects that doing so would be inappropriate, due to
excessive resource usage or other reasons.

Example:

```toml
sort_json_object_keys = false
```

### PNG files

You can customize how PackSquash optimizes the PNG files of a pack with the
following [key and value pairs](https://toml.io/en/v1.0.0#keyvalue-pair).

#### `image_data_compression_iterations`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) in the [0, 255] interval

**Default value**: `5`

Sets the number of Zopfli compression iterations that PackSquash will do to
compress raw pixel data that amounts to a magnitude of 1 MiB. This option is
similar to [`zip_compression_iterations`](#zip_compression_iterations) and is
used to feed the same linear model but with parameters better suited for image
compression.

When the number of compression iterations drops to zero, which happens when this
option is set to zero or the texture is pretty big, a much faster DEFLATE
compression algorithm is used instead of Zopfli. This extra performance may come
at the cost of file size. On the other side, the number of iterations is limited
to a maximum of 15. Values greater than 15 are still useful for this setting
because they change the threshold where iterations start being reduced in order
to keep acceptable performance levels.

Example:

```toml
image_data_compression_iterations = 15
```

#### `color_quantization_target`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `auto`

Sets the color quantization target for an image, which affects whether the lossy
color quantization process is performed and how. Quantization is useful because
it replaces the colors in the image with those in a palette that can fit in a
certain bit depth, which helps save space considerably. Higher bit depths can
represent more color variety but take more space. Lower bit depths are more
space-efficient but may reduce color fidelity because fewer different colors can
be represented. The supported color quantization targets are as follows:

- `none`: no color quantization will be done at all. This means that PackSquash
  will only apply lossless optimizations to the image, not changing any visible
  colors in any way. Color quantization must be disabled on textures that are
  used as input data for custom shaders.
- `auto`: like `eight_bit_depth`, but the image will not be color-quantized if
  PackSquash determines that not doing so is more space-efficient.
- `eight_bit_depth`: the image will be reduced to at most 256 colors, which fit
  in 8 bits. This can only effectively be a lossy process if the input texture
  is more than 16x16 pixels because 16x16 pixels images contain at most 256
  colors.
- `four_bit_depth`: the image will be reduced to at most 16 colors, which fit in
  4 bits. This halves the per-color storage requirements compared with 8 bits.
  However, there is only so much you can do with just 16 colors. Textures that
  are bigger than 4x4 pixels and have color variety will be susceptible to
  quality loss.
- `two_bit_depth`: the image will be reduced to at most four colors, which fit
  in 2 bits. This halves the per-color storage requirements compared with 4
  bits. This quantization target is only practical for extremely simple textures
  or if you find posterization effects artistically fitting.
- `one_bit_depth`: the image will be reduced to at most two colors, which fit in
  1 bit. This quantization target is only practical for extremely simple
  textures or if you find posterization effects artistically fitting.

With the exception of `none`, all of the targets above use an image-specific
palette, and a configurable amount of
[dithering](https://en.wikipedia.org/wiki/Dither) (see the
[`color_quantization_dithering_level`](#color_quantization_dithering_level)
option). `auto` and `eight_bit_depth` provide a reasonably good quality while
yielding high space savings, even for big textures with plenty of color variety.

Example:

```toml
color_quantization_target = 'none'
```

#### `color_quantization_dithering_level`

**Type**: [Float](https://toml.io/en/v1.0.0#float) in the [0, 1] interval

**Default value**: `0.85`

The level of dithering that will be applied when quantizing colors. This option
has no effect if `color_quantization_target` is set to not perform color
quantization.

Dithering is a technique that improves the perceived color depth of
color-quantized images by diffusing the reduced number of available colors in
areas that lost color information. The dithered areas appear more as if they had
their original colors preserved, reducing color banding artifacts. However,
dithering can introduce noisy, hard-to-compress diffusion patterns.

In most images, especially natural-looking ones, color quantization saves enough
space to compensate for the decreased dithered areas compressibility, so lots of
dithering is a good idea because it gives better-looking results and still
reduces file sizes. Extreme counterexamples are big images composed of big
constant color blocks whose color is not in the quantized palette: here,
dithering would reduce compressibility a lot while yielding a worse look than
just completely replacing the color of the blocks, so reducing the dithering
level is warranted.

```toml
color_quantization_dithering_level = 1
```

#### `maximum_width_and_height`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer)

Ignored in this fork: images can have any size. The option is still accepted so that old options files keep working.

#### `skip_alpha_optimizations`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If set to `true`, this option prevents the color values of completely
transparent pixels from being changed to achieve better compression. This
optimization is visually lossless: completely transparent pixels are invisible
no matter their color, and images that lack an alpha channel are not affected.
However, if the image is meant to be used as data by custom shaders, edited
further or contains steganographic data, this optimization may have undesirable
side effects. Disabling alpha optimizations also reduces the time it takes to
optimize an image, at the cost of a maybe increased file size.

Example:

```toml
skip_alpha_optimizations = true
```

#### `downsize_if_single_color`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, single-color textures that are estimated to be safe to resize will be
downsized to the minimum resolution that maintains the maximum mipmap level.
This usually provides significant space savings without side effects for this
kind of textures, but in some cases, such as when using some modifications,
custom shaders, animated textures, or custom fonts, issues may occur.

Example:

```toml
downsize_if_single_color = true
```

#### `png_obfuscation`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, the generated PNG files will be mangled in a way that renders them
harder to view outside of Minecraft. The obfuscation technique used by
PackSquash is not robust against some scenarios or expert knowledge, but it does
not increase file size.

This option is only taken into account if the
[`png_obfuscation_incompatibility`](#work_around_minecraft_quirks) quirk is not
being worked around.

Example:

```toml
png_obfuscation = true
```

### Shader files

You can customize how PackSquash optimizes the `.vsh`, `.fsh`, and `.glsl` files
of a pack with the following [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair).

#### `shader_source_transformation_strategy`

**Type**: [String](https://toml.io/en/v1.0.0#string)

**Default value**: `minify`

Defines how the GLSL source code of shaders will be transformed to a more
optimized but semantically equivalent representation.

Please note that PackSquash may not be able to transform some shaders due to
technical limitations. When this happens, the optimization strategy text for
affected shaders will highlight that situation, and PackSquash will act as if
the `keep_as_is` strategy was selected. Some of these limitations might be
removed in the future, rendering PackSquash capable of transforming more shaders
according to the selected strategy.

The available source transformation strategies are:

- `minify`: minifies the shader source code (i.e., removes unnecessary
  whitespace, line breaks, comments and preprocessor directives) to save space
  and improve parsing performance.
- `prettify`: prettifies the shader (i.e., formats its source in an indented,
  human-readable form), while expanding and removing preprocessor directives and
  comments.
- `keep_as_is`: adds the source code as-is to the generated ZIP file, without
  removing comments or expanding preprocessor directives.

Example:

```toml
shader_source_transformation_strategy = 'keep_as_is'
```

#### `is_top_level_shader`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true` for every vertex and fragment shader, `false` for
include shaders

If `true`, PackSquash will consider this shader to be a top-level one (i.e.,
parsed by Minecraft as a translation unit and never included in other shaders).
When `false`, this shader will not be considered top-level.

The value of this option is only honored for vertex and fragment shaders. By
definition, include shaders never are top-level, so they can't be marked as
top-level via this option.

In the vast majority of scenarios, vertex and fragment shaders are not meant to
be included in other shaders (i.e., they are top-level). However, Minecraft
technically allows such inclusion to happen, and it is exceedingly difficult for
PackSquash to determine whether a vertex or fragment shader is being included by
other shader. PackSquash needs to know whether a shader is top-level to decide
whether it is appropriate to expand and remove preprocessor directives: if it is
not top-level but PackSquash thinks it is, removing preprocessor directives may
change the preprocessor behavior in the top-level shader, yielding potentially
different GLSL source code.

It is strongly recommended to only explicitly set this option to `false` for the
exceedingly rare cases where the default behavior generates semantically altered
GLSL code, as doing so will make it harder for PackSquash to optimize the
affected shaders. Otherwise, omitting it is the most appropriate course of
action.

Example:

```toml
is_top_level_shader = false
```

#### `shader_rename_locals`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, PackSquash renames the parameters and local variables of the
functions of minified top-level shaders to shorter names. Only shaders that
PackSquash can fully parse and rewrite are renamed, so a shader that uses
`#moj_import` is left as it is. A name that is also declared outside the
function, and every function that declares a structure or a variable in a
condition, is never renamed. The gain is small, because the names of uniforms,
inputs, outputs and functions stay the same.

Example:

```toml
shader_rename_locals = true
```

### Legacy language files

You can customize how PackSquash optimizes the `.lang` files used in older
resource packs with the following [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair). Please note that these files
are only optimized on resource packs that target Minecraft 1.12.2 or older
versions unless you set
[`automatic_asset_types_mask_detection`](#automatic_asset_types_mask_detection)
to `false`.

#### `minify_legacy_language`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, the legacy language file will be minified: empty lines and comments
will be removed. This saves space and improves parsing performance. If `false`,
the file will still be validated for errors but left as-is. Line endings are
normalized to Unix style (using a single LF character) no matter what.

Example:

```toml
minify_legacy_language = false
```

#### `strip_legacy_language_bom`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, the BOM in the first line of the file will be stripped. This usually
saves space and avoids user confusion, as the BOM is normally introduced
inadvertently, and Minecraft interprets the BOM as a part of the line.
Therefore, the BOM may undesirably become part of the key of the first language
string, causing it not to work or prevent a comment from being parsed as such.

However, if a pack relies on the BOM being there because it refers to the first
language string with a BOM, this behavior might have undesirable consequences.
In such cases, set this option to `false` to leave the BOM alone.

Example:

```toml
strip_legacy_language_bom = false
```

### Command function files

You can customize how PackSquash optimizes the `.mcfunction` files used in data
packs with the following [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair).

#### `minify_command_function`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

If `true`, the command function file will be minified: empty lines and comments
will be removed. This saves space and improves parsing performance. If `false`,
the file will still be validated for errors but left as-is. Line endings are
normalized to Unix style (using a single LF character) no matter what.

Example:

```toml
minify_command_function = false
```

### Properties files

You can customize how PackSquash optimizes the `.properties` files of a pack
with the following [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair). Please note that these files
only are processed if [`optimise_mods`](#optimise_mods) includes `OptiFine`.

<sub><sup>These options are only supported if PackSquash was compiled with
support for the OptiFine mod, which always is the case if you use a PackSquash
build downloaded from this repository.</sup></sub>

#### `minify_properties`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `true`

When `true`, the properties will be minified, which removes comments and
unnecessary whitespace to improve space savings. If you change this option to
`false`, the properties will not be changed at all, but they will still be
validated by PackSquash.

Example:

```toml
minify_properties = false
```

### Compressed compound NBT tag files

You can customize how PackSquash optimizes compressed compound NBT tag files,
such as [structure `.nbt` files](https://minecraft.wiki/w/Structure_file) in
data packs, with the following [key and value
pairs](https://toml.io/en/v1.0.0#keyvalue-pair).

#### `nbt_compression_iterations`

**Type**: [Integer](https://toml.io/en/v1.0.0#integer) in the [0, 255] interval

**Default value**: `15`

Sets the number of Zopfli compression iterations that PackSquash will do to
compress raw NBT data that amounts to a magnitude of 1 MiB. This option is
similar to [`zip_compression_iterations`](#zip_compression_iterations) and is
used to feed the same linear model but with parameters better suited for NBT
data compression.

When the number of compression iterations drops to zero, which happens when this
option is set to zero or the NBT file is pretty big, a faster Gzip compression
algorithm that is likely to generate bigger files will be used. On the other
side, the number of iterations is limited to a maximum of 20. Values greater
than 20 are still useful for this setting because they change the threshold
where iterations start being reduced in order to keep acceptable performance
levels.

Example:

```toml
nbt_compression_iterations = 20
```

### Custom files

Any unknown pack file can be marked as a custom file with the following [key and
value pairs](https://toml.io/en/v1.0.0#keyvalue-pair), making it possible to
customize how PackSquash deals with files that would otherwise be inevitably
skipped. Custom file options are ignored for files that belong to any known
type.

> [!NOTE]
> Be mindful that *this feature does not substitute proper support for files
> that are read by the game*: if you are using it to work around such a missing
> feature, please let us know by opening an issue or getting in touch over
> Discord.

#### `force_include`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, the custom file will be copied to the generated ZIP file as-is,
without any specific optimizations. A `false` value explicitly asks for the
default behavior of skipping the file.

Example:

```toml
force_include = true
```

#### `copy_as_is`

**Type**: [Boolean](https://toml.io/en/v1.0.0#boolean)

**Default value**: `false`

If `true`, the file is copied to the generated ZIP file exactly as it is: no
optimization, no minification, no validation and no change of its name. Unlike
`force_include`, this also works for files that PackSquash knows how to
optimize, like shaders, JSON files or textures. Unrecognized files are included,
as with `force_include`. A `false` value explicitly asks for the default behavior.

Use it for the few files that must stay byte for byte as they are, for example
because a mod or a tool reads them in a way that PackSquash does not expect.
PackSquash can still optimize how the file is stored in the ZIP file. If a file
is broken by PackSquash, please also report it, so it can be fixed for everyone.

Files that are copied as-is are not changed by
[`mcchanges_skip_lang`](#mcchanges_skip_lang)
or by the OptiFine custom sky options. Make sure that these options do not leave
out files that a copied file needs, like a sky image that a copied sky entry uses.
Do not combine `copy_as_is` with the options of a specific file type for the
same file.

This feature was requested in issues
[#338](https://github.com/ComunidadAylas/PackSquash/issues/338) and
[#368](https://github.com/ComunidadAylas/PackSquash/issues/368), using TOML
options instead of a separate ignore file.

Example:

```toml
['assets/minecraft/shaders/core/**']
copy_as_is = true
```

## Examples

You can run the examples proposed in this section by copying their contents to a
text file, saving it wherever you like, and then launching PackSquash with the
path to your options file as the first parameter. To do so, you can use a
command prompt or terminal.

On Windows, you can open a command prompt by following [these
instructions](https://www.wikihow.com/Open-the-Command-Prompt-in-Windows), and
then type a command like this (please remember to replace the example paths with
the appropriate ones):

```
"C:\path\to\your\packsquash\executable\packsquash.exe" "C:\path\to\your\settings\file.toml"
```

Alternatively, if you don't like to type commands in the Windows command prompt,
you can create a shortcut that does this for work for you or drag-and-drop the
file to the executable. Keep in mind that doing so might complicate
troubleshooting, as the PackSquash window will be immediately closed if
something goes wrong, and you won't be able to see the error messages that
PackSquash has shown.

Of course, you are free to modify these examples to suit your needs better or
even create your options files from scratch.

### Basic options file

This is a minimal valid options file. It only specifies the pack directory and
leaves the rest of the options set to their defaults. The generated ZIP file
will be saved at `pack.zip` in the current directory.

> [!TIP]
> We recommend starting with a minimal options file like this and adding options
> to it on an as-needed basis to keep the file smaller, more readable, and
> easier to upgrade to future PackSquash versions.

```toml
pack_directory = 'C:\path\to\pack'
```

### Basic options file but tuned for extreme compression

By default, PackSquash is designed to create quite small ZIP files using a
reasonable amount of computing power. However, it is possible to squeeze out
even more savings by changing some settings to be on the extreme side:

```toml
pack_directory = 'C:\path\to\pack'

recompress_compressed_files = true
zip_compression_iterations = 30
zip_spec_conformance_level = 'balanced'
skip_pack_icon = true

['**/*?.png']
image_data_compression_iterations = 15

['**/*?.nbt']
nbt_compression_iterations = 20
```

### Basic options file with extraction protection

This example is like [Basic options file](#basic-options-file), but it enables
PackSquash to do more aggressive ZIP file optimizations, including extraction
protection, described in the [`zip_spec_conformance_level` option
documentation](#zip_spec_conformance_level). However, it might be a bad idea to
do these optimizations blindly: they make the ZIP file more cumbersome to work
with, the extraction protection is not unbreakable, and they change how
PackSquash reuses previously generated ZIP files. Check out the mentioned option
documentation for more information.

```toml
pack_directory = 'C:\path\to\pack'
zip_spec_conformance_level = 'disregard'
```

### Complex options file

This example options file changes every option that PackSquash offers, just for
the sake of doing so. You will probably not need to do this in practice, and
some values may be outright inappropriate for you, but this is useful to see how
everything is grouped together.

> [!CAUTION]
> **Carelessly copying and pasting this example is a bad idea** and makes
> troubleshooting harder than you may realize at first sight: newer versions of
> PackSquash may adjust default values to be more optimal or introduce breaking
> changes to the available options, so by explicitly setting options without a
> valid reason, you increase the workload required to verify their relevance
> when switching PackSquash versions for no benefit. Please use this example
> only if you have a clear and justified reason to do so.

<details>
<summary>Click here to view this example</summary>

```toml
# Lines that start with # are comments, and PackSquash ignores them.
# You can also start a comment in the middle of a line with #, that
# spans until the end of the line

# Global options
pack_directory = 'C:\path\to\pack'
output_file_path = 'C:\path\to\result\pack\zip\file\my_pack.zip'
recompress_compressed_files = true
zip_compression_iterations = 5
automatic_minecraft_quirks_detection = true
# The value of this option is ignored due to automatic quirk detection
# being enabled, but this usually does not matter
work_around_minecraft_quirks = ['grayscale_images_gamma_miscorrection', 'restrictive_banner_layer_texture_format_check', 'bad_entity_eye_layer_texture_transparency_blending', 'java8_zip_parsing', 'ogg_obfuscation_incompatibility', 'png_obfuscation_incompatibility']
automatic_asset_types_mask_detection = true
optimise_mods = ['OptiFine', 'Minecraft Transit Railway 3']
skip_pack_icon = true
validate_pack_metadata_file = true
fix_pack_metadata = true
ignore_system_and_hidden_files = false
mcchanges_path = 'C:\path\to\mcchanges.jar'
mcchanges_version = '1.8.9'
mcchanges_skip_lang = true
optifine_sky_unused = true
optifine_sky_merge = true
zip_spec_conformance_level = 'high'
# These two are actually ignored due to the ZIP spec conformance level
size_increasing_zip_obfuscation = true
percentage_of_zip_structures_tuned_for_obfuscation_discretion = 100
never_store_squash_times = true
# System dependent values. PackSquash automatically uses appropriate
# defaults for your system, so usually you should not need to set
# these
threads = 4
spooling_buffers_size = 128 # MiB
zip_comment = 'Created with PackSquash'

# Per-file options below

# A special silence file that for some reason must be kept exactly as-is
# (usually not the case)
['assets/craftmine/sounds/special_silence.ogg']
empty_audio_optimization = false

# Audio several hours long that would take a lot of time to transcode,
# optimize and validate
['assets/craftmine/sounds/forest_soundscape.ogg']
transcode_ogg = false
two_pass_vorbis_optimization_and_validation = false

# Other Ogg files do not get transcoded
['**/*?.ogg']
transcode_ogg = false

# Lossless music files get pitch shifted, compressed with good quality,
# and obfuscated if allowed by the target Minecraft version
['**/*?.{flac,wav}']
ogg_obfuscation = true
channels = 2
sampling_frequency = 44100
target_pitch = 1.5
bitrate_control_mode = 'VBR'
target_bitrate_control_metric = 128

# JSON files with comments get prettified and nothing is removed from them
['**/*?.jsonc']
minify_json = false
delete_bloat_keys = false
sort_json_object_keys = false

# Do not allow comments in any JSON file.
# Comments may be an useful JSON extension for documentation purposes, so
# please avoid blindly copying and pasting this unless you really want to
# limit their usage to .jsonc, .jemc, .jpmc, .mcmetac and .bbmodelc files!
['**/*?.{json,jem,jpm,mcmeta,bbmodel}']
always_allow_json_comments = false

# Quantize big natural-looking image, doing the highest quality dither
['assets/craftmine/textures/landscape.png']
color_quantization_target = 'eight_bit_depth'
color_quantization_dithering_level = 1

# Compress other textures losslessly no matter what. Keep them small,
# but don't downsize them, and obfuscate them if the target Minecraft
# version supports it
['**/*?.png']
image_data_compression_iterations = 15
color_quantization_target = 'none'
skip_alpha_optimizations = true
downsize_if_single_color = false
png_obfuscation = true

# Don't minify shaders
['**/*?.{fsh,vsh,glsl}']
shader_source_transformation_strategy = 'keep_as_is'
# It usually is a bad idea to explicitly configure this option. Read
# its documentation for more details
#is_top_level_shader = false
shader_rename_locals = false

# Don't touch Minecraft 1.12.2 or older language files
['**/*?.lang']
minify_legacy_language = false
strip_legacy_language_bom = false

# Don't minify properties files
['**/*?.properties']
minify_properties = false

# Don't minify an example command function.
# Note that command functions are only accepted in data packs, and
# data packs do not contain other file types shown throughout this
# example file!
['data/craftmine/functions/main.mcfunction']
minify_command_function = false

# Compress NBT data with more iterations for better compression
['**/*?.nbt']
nbt_compression_iterations = 20

# Include copyright and authorship information files in any directory.
# More information:
# https://www.gnu.org/prep/maintain/html_node/License-Notices.html
# https://www.gnu.org/prep/maintain/html_node/Recording-Contributors.html
['**/{COPYING,AUTHORS}']
force_include = true
```

</details>
