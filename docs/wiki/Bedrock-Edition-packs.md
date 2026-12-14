# Bedrock Edition packs

PackSquash can optimize Minecraft Bedrock Edition resource packs. This support was
requested in [issue #266](https://github.com/ComunidadAylas/PackSquash/issues/266).
It reuses the optimizers PackSquash has for Java Edition packs, but only the ones
that are safe for the Bedrock Edition formats. Everything else is copied untouched,
so the pack keeps working.

> [!IMPORTANT]
> The rules below were written from the documentation of the Bedrock Edition pack
> formats and tested with automated tests. They were not tested by loading a
> processed pack in the game. Please check your pack in the game before you
> distribute it.

## How to use it

Point `pack_directory` to the folder that holds `manifest.json`, and choose a
`.mcpack` file as the output. PackSquash detects the edition by itself, but you can
set [`pack_edition`](Options-files.md#pack_edition) to `'bedrock'` to be explicit.

```toml
pack_directory = 'my_bedrock_pack'
output_file_path = 'my_pack.mcpack'
pack_edition = 'bedrock'
```

A `.mcpack` file is a ZIP file with another extension. The pack files are at the
root of the ZIP file, not in a folder, which is also what PackSquash generates.

## What PackSquash does with each file

| File | What happens |
| :--- | :--- |
| `manifest.json` | Copied as-is, or minified with [`bedrock_minify_manifest`](Options-files.md#bedrock_minify_manifest). |
| `contents.json` | Copied as-is. |
| `pack_icon.png`, `bug_pack_icon.png` | Optimized as textures. [`skip_pack_icon`](Options-files.md#skip_pack_icon) leaves them out. |
| Any `.png` file | Losslessly optimized, with the PNG options of your options file. |
| Any `.json` file, and `blocks.json`, `sounds.json`, `biomes_client.json` | Minified. Comments are removed. The order of the keys is kept. |
| Any `.ogg` file | Optimized as Ogg Vorbis audio, with the audio options of your options file. |
| Any `.mcfunction` file | The comments, the empty lines and the indentation are removed, unless [`bedrock_minify_functions`](Options-files.md#bedrock_minify_functions) is `false`. |
| `.brarchive` files in `__brarchive` (and in `subpacks/*/__brarchive`) | The files they hold are read as if they were loose files in the folder they replace, so they are optimized like any other file, and stored as loose files, or in new archives if [`bedrock_brarchive`](Options-files.md#bedrock_brarchive) is `true`. An archive that can not be read, and the archives of world templates, are copied as they are. Entries without content are ignored. |
| `.js` and `.mjs` files in `scripts` | The comments and the white space are removed, and the names stay, unless [`bedrock_minify_scripts`](Options-files.md#bedrock_minify_scripts) is `false`. |
| Any `.lang` file | The empty lines and the lines that start with `##` are removed, unless [`bedrock_minify_lang`](Options-files.md#bedrock_minify_lang) is `false`. |
| Any `.wav` file | Copied as-is, or converted to Ogg Vorbis (**lossy**) with [`bedrock_wav_to_ogg`](Options-files.md#bedrock_wav_to_ogg). |
| Any `.tga` file | Converted to PNG when that makes it smaller, unless [`bedrock_tga_to_png`](Options-files.md#bedrock_tga_to_png) is `false`. Not a pixel changes. |
| JSON files in `models`, `animations` and `particles` | With [`round_numbers`](Options-files.md#round_numbers), the decimal numbers are rounded to 4 decimals (**lossy**). |
| Any other file in a folder (`.fsb`, `.material`...) | Copied as-is. |
| Any other file at the root of the pack (`README.txt`, `packsquash.toml`...) | Skipped, and reported as skipped. |

To include a file that PackSquash skips, or to copy a file as-is that PackSquash
would otherwise change, add it to your options file with `force_include`:

```toml
['README.txt']
force_include = true

['entity/lenient.json']
force_include = true
```

## Checks

If [`validate_pack_metadata_file`](Options-files.md#validate_pack_metadata_file) is
enabled, which is the default, PackSquash reads `manifest.json` and stops with an
error if it is not valid:

- `format_version` is an integer.
- `header` has a `name`, a `uuid` and a `version` (three numbers, or a semantic
  version string if `format_version` is 2).
- Every module has a `type`, a `uuid` and a `version`.
- No `uuid` is repeated, including the one in `header`. The game refuses to load
  packs that repeat them.

PackSquash only warns if `min_engine_version` is missing, if there is no
`resources` module, or if `format_version` is not 1 or 2.

## Differences with Java Edition packs

- **ZIP files:** `zip_spec_conformance_level` must be `'pedantic'`, which is the
  default. Other levels use ZIP file structures that were not checked with Bedrock
  Edition, so PackSquash refuses them.
- **Textures:** PackSquash never changes the color of transparent pixels. Some
  Bedrock textures use the alpha channel for other data, like the subsurface
  scattering of ray tracing textures. You can opt in with
  `skip_alpha_optimizations = false` in the PNG options of a file.
- **JSON:** comments are accepted in every `.json` file. Trailing commas are not
  valid JSON, so PackSquash reports an error. If the game accepts such a file,
  copy it as-is with `force_include`. Numbers are written in their shortest form
  (`2.50` becomes `2.5`, and `3e2` becomes `300.0`), which has the same value.
  Integers that do not fit in 64 bits lose precision.
- **Language files:** the Java Edition optimizer is not used, because the comment
  syntax differs. PackSquash only removes the empty lines and the lines that start
  with `##`. A comment after a text stays, and no text changes. A file that gets no
  smaller is copied as it is.
- **JSON that ends with junk:** the game reads the first JSON value of a file and ignores
  what follows, so PackSquash does too. Some packs hide their JSON behind a long
  comment, write every character as a `\uXXXX` escape and end the file with thousands
  of blank lines. PackSquash reads the value, writes it minified and drops the rest.
  On a real pack with 27 such files, that was 2.19 MB before and 66 KB after.
- **Obfuscation:** with [`bedrock_obfuscation`](Options-files.md#bedrock_obfuscation),
  PackSquash makes a pack hard to read and edit. The game finds the JSON files of
  `animation_controllers`, `animations`, `attachables`, `entity`, `models/entity` and
  `render_controllers` by the identifier inside, so they get random names. Every JSON
  file gets a comment of blank lines before it, every character of its strings written
  as a `\uXXXX` escape, and thousands of blank lines and a no-break space after it. The
  game reads the first JSON value and ignores the rest. The geometry, animation and
  controller identifiers and the bone names that the pack defines get random names too. `manifest.json` stays as it
  is, and so does a world template. Textures and sounds that a JSON file of the pack names
  get random names too, and those JSON files are rewritten to match. It can not be
  undone, because the names are gone. Test the result in the game.
- **Functions:** `.mcfunction` files lose the comments (lines that start with `#`),
  the empty lines and the indentation. PackSquash does not read the commands.
- **World templates:** if a module of the manifest has the type `world_template`,
  PackSquash copies every file of the pack as it is.
- **Long paths:** Bedrock Edition on consoles refuses to load a file with a path
  longer than 80 characters. PackSquash tells how many files have one, and names the
  longest.
- **Audio:** only `.ogg` files are optimized. Other audio formats are copied as-is
  and never converted. Ogg files with more than two channels are rejected.
- **Pack layers and mods:** pack overlays, quirks, OptiFine and Minecraft Transit
  Railway options do not apply.

## Using an mcchanges file

[`mcchanges_path`](Options-files.md#mcchanges_path) also works with Bedrock Edition
packs. It leaves out the files that are identical to the vanilla ones, which makes
the pack smaller. Download `mcchanges-bedrock.jar` from the Releases of the
[mc-changes](https://github.com/mocny-gaz/mc-changes) repository. It is built from
the official `Mojang/bedrock-samples` releases and holds only hashes. Then add it
to your options file, with one of the versions that it has:

```toml
mcchanges_path = 'mcchanges-bedrock.jar'
mcchanges_version = '1.26.50.4'
```

The `manifest.json`, `pack_icon.png` and `bug_pack_icon.png` files are never left
out. Language key removal only works for Java Edition language files. Sound files
(`.ogg`, `.fsb`, `.wav` and `.mp3`) are in the jar only as hashes, to save space:
PackSquash still leaves out the sound files of your pack that are identical to
the vanilla ones. Build the jar with `--audio full` to store the files, or with
`--audio none` to ignore them.
