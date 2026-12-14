# Using the fork

This guide shows how to use [my fork of PackSquash](../../README.md). It covers
the quick start, which options are on by default, the mcchanges feature step by
step, and the common problems. Every option is described in full in
[Options files](../wiki/Options-files.md).

## Index

1. [Quick start](#quick-start)
2. [How options work](#how-options-work)
3. [What is on by default and what is not](#what-is-on-by-default-and-what-is-not)
4. [A pack in an archive](#a-pack-in-an-archive)
5. [Bulk: every pack in a folder](#bulk-every-pack-in-a-folder)
6. [Schedule: several runs one after another](#schedule-several-runs-one-after-another)
7. [mcchanges: leave out what the game already has](#mcchanges-leave-out-what-the-game-already-has)
8. [Language files](#language-files)
9. [Bedrock Edition packs](#bedrock-edition-packs)
10. [OptiFine custom skies](#optifine-custom-skies)
11. [Keep the files of mods](#keep-the-files-of-mods)
12. [Copy files untouched](#copy-files-untouched)
13. [Packs made hard to read](#packs-made-hard-to-read)
14. [Debug log](#debug-log)
15. [Common problems](#common-problems)
16. [Not built yet](#not-built-yet)

## Quick start

1. Download the program from the
   [Releases](https://github.com/mocny-gaz/PackSquash-uv12/releases) page. The
   zip holds `packsquash.exe`. A release also has the program alone, and a
   `SHA256SUMS.txt` file with the checksums.
2. Make a file named `packsquash.toml` with two lines:

   ```toml
   pack_directory = 'C:\packs\my_pack'
   output_file_path = 'C:\packs\my_pack.zip'
   ```

3. Open cmd and run the program with the options file as its only argument:

   ```
   packsquash.exe packsquash.toml
   ```

PackSquash writes the optimized ZIP file to `output_file_path`. Without any
other option, the fork squashes a pack like the original PackSquash does.

## The window

`packsquash --gui` opens the PackSquash window. On Windows it is a normal program window, black for OLED screens, with pages for the
options and a Settings file page. The Settings file page shows the options file and its warnings, and you can edit the text by hand or paste a whole settings file there. It is part of `packsquash.exe`: it needs
nothing else installed, and it does not use a browser. Set what you want and press Run. The options go to the same program, so it
does the same as `packsquash options.toml`.

- Double clicking `packsquash.exe` opens the window. `packsquash --gui options.toml` opens it with that file loaded.
- Starting `packsquash` in a terminal with no arguments still reads the options from the keyboard. The Use CLI button closes the
  window and gives you that terminal behavior. You press it once after each start, it is not a setting.
- The window has no log page. The terminal behind it shows the output of each run, and the window shows only whether it ended well.
- Save writes the options to a `.toml` file you can use later. Open reads one. Copy puts the options file on the clipboard. The
  window does not remember settings by itself, so save the ones you want to keep.
- Relative paths are relative to the folder where you started `packsquash --gui`.
- On Linux and macOS there is no program window yet. `--gui` opens a page in your browser, with a secret address that PackSquash
  prints, and it ends when you close the page or press Ctrl+C.

## How options work

- The options file is a [TOML](https://toml.io/en/v1.0.0) file.
- Global options go first, before any table. PackSquash rejects a global option
  that it does not know.
- Options for one kind of file go in a table. The table name is a glob that
  selects the files, like `['assets/minecraft/shaders/core/**']`.
- Write Windows paths in single quotes, like `'C:\amc\mcchanges-java.jar'`. In
  double quotes, the backslash is an escape character.
- Without a path argument, or with `-`, PackSquash reads the options from its
  standard input.
- `packsquash.exe --help` lists the command-line arguments.

## What is on by default and what is not

The options that this fork adds:

| Option | Default | What it does |
| :--- | :--- | :--- |
| `mcchanges_path` | not set, so **off** | Leaves out the pack files that are identical to the game files in this jar, ZIP file, or folder. |
| `mcchanges_download` | `true` | When `mcchanges_path` is not set, finds the mcchanges jar next to the program, in the input folder or in the output folder, and downloads the newest with curl. A downloaded jar is deleted at the end. `false` turns it off. |
| `mcchanges_nowifi` | `false` | Only searches for the jar, without the network. |
| `mcchanges_version` | not set, so **every version** | The game version to compare with. If it is not set or empty, each file is compared with the same file in every version that changed it. `auto` chooses the one best matching version. An error for any other path. |
| `mcchanges_skip_lang` | `true` | Removes language lines that have the value of the game. Works only when `mcchanges_path` is set. |
| `optifine_sky_unused` | `false` | Leaves out OptiFine sky images that no sky entry uses. Needs OptiFine in `optimise_mods`, which `auto` finds by itself. |
| `optifine_sky_merge` | `false` | Stores identical OptiFine sky images once. Needs OptiFine in `optimise_mods`, which `auto` finds by itself. |
| `optifine_sky_fix` | `false` | Leaves out OptiFine sky entries whose image is not in the pack. Needs OptiFine in `optimise_mods`, which `auto` finds by itself. Not for packs that are still being made. |
| `optifine_unused` | `false` | Leaves out OptiFine connected textures, custom items, animations, GUIs and colors entries whose files are missing, and unused connected textures tiles. Not for packs that are still being made. |
| `bedrock_minify_functions` | `true` | Bedrock Edition: removes the comments, the empty lines and the indentation of `.mcfunction` files. |
| `bedrock_minify_scripts` | `true` | Bedrock Edition: removes the comments and the white space of the scripts in `scripts`. The names stay. |
| `bedrock_minify_lang` | `true` | Bedrock Edition: removes the empty lines and the `##` comment lines of `.lang` files. |
| `bedrock_minify_manifest` | `false` | Bedrock Edition: minifies `manifest.json`. |
| `bedrock_obfuscation` | `false` | Bedrock Edition: random names for the JSON files that the game finds by identifier, for the textures and sounds that JSON files name and for the geometry, animation and controller identifiers and the bone names that the pack defines (their references are rewritten), all JSON strings as `\u` escapes, and blank line padding around the JSON. Can not be undone. |
| `bedrock_remove_vanilla_copies` | `false` | Bedrock Edition: leaves out the textures that are byte for byte the same as the vanilla ones (version 1.26.70.3). |
| `bedrock_remove_unused` | `false` | Bedrock Edition: leaves out the textures and sounds of resource packs that no file names. Files with a vanilla name stay. **Lossy.** |
| `bedrock_brarchive` | `false` | Bedrock Edition: puts the processed JSON files of `animation_controllers`, `animations`, `attachables`, `entity`, `models` and `render_controllers` in `.brarchive` archives. Needs Minecraft 1.26.40 or newer. |
| `round_numbers` | `false` | Rounds the decimal numbers of model JSON files to 4 decimals: Java models, and Bedrock `models`, `animations` and `particles`. **Lossy.** |
| `bedrock_tga_to_png` | `true` | Bedrock Edition: converts `.tga` textures to PNG when that makes them smaller. Lossless. A `.tga` that has a `.png` with the same name, or that a JSON file names, stays. |
| `bedrock_fsb_to_ogg` | `false` | Bedrock Edition: converts the FMOD sound banks (`.fsb`) with one FADPCM or PCM sound to Ogg Vorbis. **Lossy.** |
| `bedrock_wav_to_ogg` | `false` | Bedrock Edition: converts `.wav` files to Ogg Vorbis. **Lossy.** A `.wav` that has an `.ogg` with the same name, or that the sound definitions name with the extension, stays. |
| `inline_functions` | `false` | Replaces the calls to data pack functions that have one command with that command, and leaves those functions out. A function that is in a tag, an advancement, a `schedule`, a text component, a macro, or a call under `execute store` stays. Other packs and players that call a function that was left out will fail. |
| `shader_rename_locals` | `false` | Renames the parameters and local variables of minified shaders to shorter names. It is a file option, so it goes in a table like `['**/*?.{fsh,vsh,glsl}']`. A shader that uses `#moj_import` is not changed. |
| `pack_edition` | `'auto'` | `'auto'` treats a pack with `manifest.json` and no `pack.mcmeta` as a Bedrock Edition pack. Other values are `'java'` and `'bedrock'`. |
| `copy_as_is` (file option) | `false` | When `true`, copies the files that match the glob exactly as they are. |
| `keep_unknown_files` | `true` | Keeps every file in a folder of `assets` (any namespace, so mods work), copying the ones that PackSquash does not know. Set to `false` to skip them. |
| `optimise_unknown_files` | `true` | Minifies JSON and recompresses PNG files that PackSquash does not know but keeps, or that a file option force includes. Lossless. |
| `copy_failed_files` | `true` | A file that can not be optimized is copied as it is, with a notice, instead of failing the pack. |
| `archive_depth` | `4` | How many directory levels are searched for the pack when `pack_directory` is an archive. |
| `archive_max_mib` | `16384` | The most data, in MiB, that is extracted from an archive. |
| `bulk_input_directory` | not set, so **off** | Squashes every pack found in this folder. |
| `bulk_output_directory` | not set | Where the results go, with the same folders as the input and no prefix. |
| `bulk_output_prefix` | `'squashed_'` (`''` with `bulk_output_directory`) | Start of every result name in the bulk mode. |
| `bulk_output_suffix` | `''` | End of every result name, before `.zip`. |
| `bulk_overwrite` | `false` | Replaces the original archive with the result. Does nothing with `bulk_output_directory`. |
| `bulk_backup` | `true` | With `bulk_overwrite`, keeps the original as `NAME.original`. |
| `bulk_dry_run` | `false` | Only lists what would happen. |
| `bulk_report_file` | not set | Also writes the report to this file. |
| `bulk_archive_extensions` | `'zip,7z,rar,tar,gz,tgz,xz,txz,zst,tzst,bz2,tbz2,mcpack,mcaddon,mctemplate'` | Files with these extensions are opened as archives. `jar` is not in the list. The Bedrock Edition formats `.mcpack`, `.mcaddon` and `.mctemplate` are ZIP files, and their results keep the extension. |
| `bulk_scan_depth` | `32` | How many folder levels are searched, also inside archives. It is also how many archives can be inside each other (at most 32). |
| `log` | `false` | Writes a very detailed debug log file, to send when something goes wrong. |
| `log_file` | `'packsquash-debug-NAME.log'` where the output is | Where the debug log is written. NAME is the name of the input. Where the output is means the folder of `output_file_path`, or in the bulk mode the `bulk_output_directory` (the input folder if there is none). |

Things that are always on, with no option:

- Shaders with `#include` (Minecraft 26.3 and later) are accepted.
- Files that your options ask to leave out are not reported as warnings. They
  show up in the trace log level.
- A raw line break or tab inside a string of `pack.mcmeta` or another JSON file
  is accepted, like the game accepts it. JSON files that are really broken
  still fail.

Every other option keeps the default of the original PackSquash.

## A pack in an archive

`pack_directory` can be an archive file instead of a directory:

```toml
pack_directory = 'C:\packs\my_pack.7z'
output_file_path = 'C:\packs\my_pack.zip'
```

- Without other programs: ZIP, 7z, and TAR alone or with gzip, xz, Zstandard or bzip2
  (`.tar`, `.tar.gz`, `.tar.xz`, `.tar.zst`, `.tar.bz2`).
- RAR needs a helper program: `bsdtar`, `tar`, `7z`, `7zz`, `7za` or `unrar`. Windows 10 and
  later have `tar.exe`. If it can not read your file, install 7-Zip and add its folder to the
  `PATH`.
- PackSquash finds the format by looking inside the file. The name does not matter.
- The pack is the directory with `pack.mcmeta` and `assets` or `data`, or with a Bedrock
  `manifest.json`. It can be in a subfolder of the archive, up to `archive_depth`
  levels deep.
- One pack per run. If the archive has more, PackSquash lists them and stops.
- The pack is extracted to a temporary folder, which is deleted at the end. You need free disk
  space for the pack. Links and unsafe names in the archive are never extracted.
- The result is always a ZIP file.
- Archives with a password are not supported.

To look deeper, or to allow more data:

```toml
archive_depth = 6
archive_max_mib = 32768
```

## Bulk: every pack in a folder

Set `bulk_input_directory` and PackSquash squashes every pack that it finds there:

```toml
bulk_input_directory = 'C:\packs'
```

- A pack is a folder with `pack.mcmeta` and `assets` or `data`, or an archive that has one
  (see the section above for the formats). Subfolders are searched. A pack folder is not
  searched inside.
- `bulk_input_directory` can also be one archive file, like `C:\packs\big.7z`. Every pack in it
  is squashed, and the results go next to it. The name and extension do not matter.
- Every result is a ZIP file next to its input: `squashed_NAME.zip` by default. For an archive,
  NAME has no extension. `bulk_output_prefix` and `bulk_output_suffix` change the name.
- An archive with one pack gives one ZIP file. An archive with several packs, or with archives inside it,
  gives one archive of the same kind: a zip gives a zip, and a 7z, tar, tar.gz or tar.bz2 gives the same.
  Any other kind, like RAR, gives a zip. It is `squashed_ARCHIVE.7z` and has the same folders that the
  archive has: the pack `a/b/Pack` is `a/b/Pack.zip` inside it. It is compressed as much as possible.
- Archives inside archives are opened too, as many levels as `bulk_scan_depth` (at most 32), unless they are
  part of a pack. They are extracted a few at a time and deleted when done.
- To put the results somewhere else, set `bulk_output_directory`. They go in a folder with the name of the
  input folder, keep its folders and have no prefix (unless you set one). A name that is already taken gets
  `squashed_`. Nothing is written next to the inputs.
- Each line has the number, the name of the pack and where it is, then its size and the size of the
  result (a pack that is a whole archive counts as the size of the archive file, any other pack as the size of
  its files): `[3/204] Pack (C:\packs\big.zip > inner.zip > Pack) -> ... (12.50 MiB -> 3.10 MiB)`.
- Names that already look like a result are skipped, so a second run does not squash the
  results of the first one.
- All the other options, and the tables of file options, are used for every pack.
  `pack_directory` and `output_file_path` are ignored.
- If one pack fails, PackSquash goes on with the next. At the end it prints a summary, and the
  exit code is 1 if any pack failed.

See first what would happen, and keep a report:

```toml
bulk_input_directory = 'C:\packs'
bulk_dry_run = true
bulk_report_file = 'C:\packs\report.txt'
```

To replace the archives with the squashed packs, and keep each original as `NAME.ext.original`:

```toml
bulk_input_directory = 'C:\packs'
bulk_overwrite = true
```

`bulk_backup = false` deletes the originals instead. This can not be undone, so try the dry run
first. PackSquash never replaces a folder, a file that is not the original pack, or an archive with
several packs.

## Schedule: several runs one after another

A schedule file holds several options files in one file, and `packsquash schedule.toml` runs them one by one. Each one is a part. A file is a schedule when it has a `[schedule]` table and at least one `[[part]]` line.

```toml
[schedule]
parallel = 0

[[part]]
pack_directory = 'C:\packs\a'
zip_compression_iterations = 40

['**/*?.png']
image_data_compression_iterations = 15

[[part]]
bulk_input_directory = 'C:\packs\bulk'
```

- A `[[part]]` line starts a part, and everything under it is a normal options file. To make a part, paste an options file under a `[[part]]` line. Parts have no numbers or names in the file. PackSquash counts them from 1, and `[[part2]]` is an error.
- The `[schedule]` table can stand anywhere in the file. Its only option is `parallel`. With `0` or `1` the parts run one by one. With `2` or more, that many parts run at the same time, and a part that ends gives its place to the next one.
- The threads of the computer are shared. A part that starts gets the free threads divided by the parts that run beside it, and never more than its own `threads`. When only the last parts are left, a bulk part takes the free threads from its next pack on. A single pack keeps the threads it started with.
- On Windows, every part that runs at the same time opens its own console, so the output is not mixed in one console. The console of a part closes when the part ends, and the log has everything that it printed. On other systems the parts share the console, and each line starts with `[part N]`.
- Parts that run at the same time print their lines with `[part N]` in front on systems without that. Two of them with the same output are an error, so give each part its own `output_file_path`. For bulk parts, the output is the `bulk_output_directory` plus the name of the input folder, so two bulk parts with different input folders can share one `bulk_output_directory`. The same input is a warning.
- Each part runs as its own PackSquash run, with the same folder as the terminal. A part that fails does not stop the schedule. The terminal tells when a part fails, and the end lists all the failed parts.
- If something is wrong, PackSquash shows every problem at once and runs nothing. For example `Part 2: The pack_directory option is missing.`
- A part can have `pack_directory` or the bulk options, like a normal options file.

In the window:
- The Schedule button at the top turns the settings of the window into `Schedule 1`. The `+` adds a part with default settings. Every tab has its own full set of options. A tab keeps its number when another one is deleted.
- Run starts the schedule. Before a part starts, the window checks its settings. If you changed them in the last 10 seconds, it waits until 10 seconds passed since your last change. If not, it waits 3 seconds. You can edit a part until it starts. A running part is locked. The bottom line shows `Schedule 2 starts in 7 s`.
- Stop part stops the part that runs. Stop schedule stops everything. Delete part deletes the open tab, and deleting the last one leaves the schedule mode.
- A failed part turns red at once. The schedule goes on, and the console lists the failed parts when it is done.
- Parallel at the top right sets how many parts run at the same time. 0 is off.
- Pause works in the window for a single run, for a bulk run and for a schedule. PackSquash stops taking new files, finishes the files in progress, and then the window shows `Paused`. Resume goes on. The ZIP is the same as without a pause. Passes that are more than twice their default (`zip_compression_iterations`, `image_data_compression_iterations`, `nbt_compression_iterations`) can make the pause wait long, and the window names them. In a schedule, the countdown of the next part waits too.
- Save asks if you want this part or the whole schedule. Open reads a schedule file into tabs.

## mcchanges: leave out what the game already has

Many packs are built from a full copy of the vanilla assets and change only a
few files. The game loads its own copy of every file that the pack lacks. So a
pack file that is identical to the game file only adds size. With mcchanges,
PackSquash leaves those files out.

### 1. Get a jar

Download a ready jar from the Releases of the
[mc-changes](https://github.com/mocny-gaz/mc-changes) repository:

| File | What |
| :--- | :--- |
| `mcchanges-java.jar` | Java Edition, many game versions |
| `mcchanges-bedrock.jar` | Bedrock Edition, the newest releases |

These jars hold only fingerprints (hashes) of the game files, not the files.
The repository also has the script that builds and updates them, with its own
instructions.

A jar made with `--full` holds the game files of Mojang. Keep it on your
computer and do not publish it.

### 2. Set the options

```toml
pack_directory = 'C:\packs\my_pack'
output_file_path = 'C:\packs\my_pack.zip'
mcchanges_path = 'C:\amc\mcchanges-java.jar'
mcchanges_version = '1.21.4'
```

`mcchanges_version` is the game version that your pack is for. To see the
versions that a jar has, open `mcchanges.json` in the jar with any ZIP program
and read the `versions` list.

If you leave `mcchanges_version` out, PackSquash compares each file of your pack with the
file with the same path in every version of the jar that changed it, and leaves the file
out if it is identical to any of them. It says so. A file that is the same as it was in an
older version is left out, even if the game version of your pack has a different file.
Set the version yourself if you want a single version.

If you write `mcchanges_version = 'auto'`, PackSquash compares your pack with every
version of the jar and uses the one version that has the most files identical to
your pack. When two versions are equal, it uses the newer one. It prints what it
chose:

```
mcchanges_version is not set, so PackSquash compared the pack with the 87 game
versions of the mcchanges pack and chose 1.21.4, which has 412 identical pack
files. The next best version is 1.21.3 with 409. To use another version, set
mcchanges_version
```

The `auto` choice is the best match, not always your target version. Set the version
yourself when you know it. If no file of your pack is identical to a file of any version,
PackSquash says so and leaves out no file. Language files do not count for the
choice. The choice takes about as long as squashing without it.

### 3. Pick the right kind of `mcchanges_path`

| `mcchanges_path` points to | `mcchanges_version` |
| :--- | :--- |
| A folder that has `mcchanges-java.jar` (or `mcchanges-bedrock.jar` for Bedrock) with exactly that name, and no `mcchanges.json` of its own | Like the jar inside it. PackSquash says that it uses the jar |
| A jar from `mc-changes`, or any ZIP or folder with a `mcchanges.json` file at its root | Set it, or leave it out for the automatic choice |
| The client `.jar` of one game version, or a folder with its files | **Do not set it.** PackSquash fails if you do |

A folder like `C:\amc\` works if it has `mcchanges-java.jar` in it, with exactly that
name. If the jar has another name, point to the jar file itself.

### How PackSquash compares

- Textures: by size and pixels. The way a file is encoded does not matter.
- JSON files: by contents. Formatting and key order do not matter.
- Other files: byte for byte, or by hash.
- A texture and its `.png.mcmeta` file are left out together or kept together.
- `pack.mcmeta` and `pack.png` are never left out.
- Files in overlay directories are never compared.

### Things to know

- Use the game version of the pack. A wrong version can remove files that
  differ between versions.
- If other packs sit below yours, a file that you leave out lets their file show
  through, not the vanilla one.
- After you change the jar, delete the old result ZIP file before you run
  PackSquash again. It may reuse files from the old one.

## Language files

With `mcchanges_path` set, `.json` and `.lang` language files lose the lines
that have the same value as the game. The game uses its own value for them.
A language file with no line left is left out.

To keep all language lines, turn it off:

```toml
mcchanges_skip_lang = false
```

Files that you mark with `copy_as_is` are never changed by this option.

## Bedrock Edition packs

PackSquash checks `manifest.json`, optimizes textures, JSON files and Ogg audio,
minifies `.mcfunction` and `.lang` files, and copies the other files. A world
template is copied as it is. It tells you about paths over 80 characters, which
consoles do not load. With `pack_edition = 'auto'` it finds a Bedrock pack
by itself. Set `pack_edition = 'bedrock'` or `'java'` if it guesses wrong. For
`mcchanges_path`, use `mcchanges-bedrock.jar`. The rules are on the page
[Bedrock Edition packs](../wiki/Bedrock-Edition-packs.md). This part was tested
with automated tests, not in the game.

## OptiFine custom skies

Both options need OptiFine support:

```toml
optimise_mods = ['OptiFine']
optifine_sky_unused = true
optifine_sky_merge = true
```

- `optifine_sky_unused` leaves out sky images that no sky entry
  names.
- `optifine_sky_merge` keeps the first of several identical
  images in a directory and points the sky entries to it. Unused images are
  found after the merge.

A third option fixes the skies of finished packs:

```toml
optimise_mods = ['OptiFine']
optifine_sky_fix = true
```

If `sky3.properties` names `aurora.png` and the pack does not have that file, old
OptiFine versions ignore the entry, but new versions draw a pink and black texture.
This option leaves such entries out, and prints which ones. It also helps when a pack
is converted to another version.

**Do not use it on a pack that is still being made.** If the image is added later, the
entry has to be written again. PackSquash only checks images in
`assets/minecraft/optifine`, because the game or another pack can provide the others.
OptiFine stops loading entries at the first missing number, so an entry with a later
entry after it is kept, and PackSquash says so. Only custom skies are checked, not
connected textures or custom items.

## Keep the files of mods

The original PackSquash skips the files that it does not know. A pack for a modded game can have
files that only a mod reads, and it would drop them. The fork keeps them. A file that PackSquash
can not optimize (an `.ogg` that is not Vorbis, a `pack.png` that is not a PNG, an invalid `.json`)
is copied as it is, with a notice, and does not fail the pack (`copy_failed_files`).

This is on by default in this fork. To turn it off:

```toml
keep_unknown_files = false
```

Every file in a folder of `assets`, like `assets/minecraft` or `assets/some_mod`, is then
added to the result. Files that PackSquash does not know are copied as they are. Other files
are still optimized as usual. Files outside of `assets` are still skipped. The result can be
bigger, so use this only when a mod needs it.

## Copy files untouched

Use `copy_as_is` for files that must stay byte for byte as they are. It also
works for files that PackSquash knows how to optimize:

```toml
['assets/minecraft/shaders/core/**']
copy_as_is = true
```

Do not combine it with other options of the same file type for the same files.

## Packs made hard to read

You should know what a pack really contains, for example before you play on a server that sends
one. Some tools change a pack so that other programs can not read it, while Minecraft still can.
PackSquash reads such packs like Minecraft does, and writes clean files. This needs no option, and
it only touches files that are broken in one of the ways below. Files that are fine are not changed.

- **ZIP files** (`pack_directory` is a ZIP file, or a ZIP file is in a bulk folder). The entries are found
  with the central directory, the local headers are only used to find the data, and no CRC-32 is
  checked, like the ZIP reader of Java does. This reads ZIP files whose local headers disagree
  with the central directory (other names, sizes or CRC-32 values), that have junk in front, or that
  have fake directories. Only stored and deflated entries are read this way. Other ZIP files use the
  normal reader.
- **PNG files** with wrong or missing CRC-32 checksums or Adler-32 checksum, with split `IDAT` chunks,
  or with data after the end. The pixels were never changed, so the checksums are calculated again.
- **Ogg Vorbis files** with a first page that has another stream serial than the rest, granule
  positions moved to the negative numbers, bitrates set to -1, or wrong page checksums.
  The bitrates become 0, and they are not read by the game.
- **Bedrock Edition `.brarchive` files** are read as if their files were loose, see
  [`bedrock_brarchive`](https://github.com/mocny-gaz/PackSquash-uv12/wiki/Options-files#bedrock_brarchive).
- JSON escapes, padding and data after the first JSON value of Bedrock Edition files go away when
  the file is optimized.

Random names (as in `bedrock_obfuscation`) can not be undone, because the names are not stored.

Credits. The logic comes from these projects, with thanks to their authors:
[mcpack-deobfuscator](https://github.com/848488489-ff/mcpack-deobfuscator) by 848488489-ff (PNG and Ogg),
[ResourcePackDecryptor](https://github.com/Phoenix616/ResourcePackDecryptor) by Max Lee, Phoenix616
(reading ZIP files like Minecraft does), and [PackOBF](https://github.com/PackOBF/PackOBF) (PNG files
without checksums).

## Debug log

If something does not work as it should, turn on the debug log and send the file:

```toml
log = true
```

PackSquash writes `packsquash-debug-NAME.log` next to your options file, and prints where. NAME is the
name of the input: the pack directory, the archive without its extension, or `bulk_input_directory`
(`packsquash-debug-My Packs.log`). Characters that a file name can not have become `_`. The log
has the machine and the command line, your options file, every pack file with what was decided
and why, which hash of the mcchanges pack was compared with which file, and every error with
its causes (why an archive could not be opened, why a Vorbis file could not be read, and so
on). It is replaced in every run, so run again with `log = true` when the problem happens.
`log_file` sets another path. The log has the paths of your files, so read it before you share
it. The console output does not change.

The log also says how many threads the computer has, how many this program may use, and how many
the run really uses. At the end of a run, the log is packed in a `tar.gz` with the same name
(`packsquash-debug-NAME.tar.gz`). A part of a schedule has its number in the name of its log
(`packsquash-debug-NAME.part-1.log`), so parts with the same input do not overwrite each other's
logs, and the log says how many parts run together and how many threads the schedule gave to the
part. A schedule packs the logs of all its parts, the schedule file and a summary (the exit code,
the time and the threads of each part) in `packsquash-schedule-1.tar.gz`, next to the log of the
first part. The next schedule makes `packsquash-schedule-2.tar.gz`, so nothing is overwritten. There
is no option to copy the console to a file, because the log already has every message of the
console, and more.

## Common problems

When an error stops PackSquash, it prints a `How to fix` line for the likely causes, a link
to this page, and how to get more details. For the most details, turn on the
[debug log](#debug-log) with `log = true`. For more details on the console, set the log level
and run again. In cmd:

```
set PACKSQUASH_LOG=debug
packsquash.exe packsquash.toml
```

| What you see | Cause and fix |
| :--- | :--- |
| `mcchanges_version is set, but ...` and you set `auto` or a version for a plain game jar | `auto` and versions only work for a jar from `mc-changes`. Remove `mcchanges_version`. |
| `mcchanges_version is set, but the folder ... has no mcchanges.json file` | The folder has no `mcchanges-java.jar` (or `mcchanges-bedrock.jar`) with exactly that name. Rename the jar, or set `mcchanges_path` to the jar file itself, like `C:\amc\mcchanges-java.jar`. The message lists the jar files that the folder has. |
| `mcchanges_version is set, but the file ... has no mcchanges.json file inside` | The file is a game jar, not a jar from `mc-changes`. Remove `mcchanges_version`, or use `mcchanges-java.jar`. |
| `mcchanges_path ... can't be read` | The path does not exist, or PackSquash can not read it. Check the spelling. In cmd, `dir C:\amc\mcchanges-java.jar` must list the file. |
| The version is not found | The jar does not have that version. Read the `versions` list in `mcchanges.json`, or download the newest jar. |
| `control character found while parsing a string` | The pack has a raw line break or tab in a JSON string. Use a build that has this fix (after `0.5.0-fork.1`). |
| Files that you expected to be left out stay in | The version is wrong, or the file really differs from the game file. See which files are skipped: run `set PACKSQUASH_LOG=trace` in cmd, then run the program again. |
| The pack looks wrong in the game | Put the files back with `copy_as_is`, turn off `mcchanges_path`, and open an issue in this repository with the options file. |
| `is a file, but not an archive that PackSquash can read` | `pack_directory` points to a file that is not a ZIP, 7z, TAR or RAR archive. |
| `No pack was found in the archive` | The archive has no `pack.mcmeta` with `assets` or `data`, or the pack is deeper than 4 levels. Raise `archive_depth`. |
| `The archive ... has 2 packs` | One run squashes one pack. Extract the one you want, or make an archive with only that pack. |
| `this archive needs a helper program` | RAR files need `bsdtar`, `7z` or `unrar`. Install 7-Zip and add its folder to the `PATH`. |
| `PackSquash can not read this ZIP archive (Multi-disk ZIP files are not supported)` | The ZIP is made in a way that the built-in reader does not support. 7-Zip reads it: install it and add its folder to the `PATH`. |
| `The option bulk_... is set, but the bulk mode is off` | Set `bulk_input_directory` too. |
| `the result ... would replace a pack that is an input` | In the bulk mode, an empty prefix and suffix give a result with the name of an input ZIP file. Set a prefix or a suffix, or use `bulk_overwrite`. |
| `another pack already has the result ...` | Two packs in the same folder have the same name, like `X` and `X.zip`. Rename one. |
| `already exists and it is not the pack` | `bulk_overwrite` does not replace a file that is not the original. Move that file. |
| `the backup ... already exists` | A `NAME.ext.original` file is there from an earlier run. Move it, or set `bulk_backup = false`. |
| `the archive is too big` | The pack is bigger than `archive_max_mib`. Raise it. |

Report problems with the fork in
[this repository](https://github.com/mocny-gaz/PackSquash-uv12/issues), not in
the original one.

## Not built yet

These are planned and are in no release. See [TASKS.md](TASKS.md):

- A simple dark GUI that writes the options file.
