use std::path::Path;

use super::*;
use crate::mcchanges::tests::{temp_dir, write_file};
use crate::vfs::os_fs::OsFilesystem;

async fn scan(pack_dir: &Path, files: &[(&str, &str)]) -> BedrockText {
	for (path, content) in files {
		write_file(pack_dir, path, content.as_bytes());
	}

	BedrockText::scan(
		&OsFilesystem,
		pack_dir,
		IteratorTraversalOptions::default(),
		BedrockTextOptions {
			minify_functions: true,
			minify_lang_files: true,
			minify_scripts: true,
			convert_wav: true,
			convert_tga: true,
			remove_vanilla_copies: false,
			convert_fsb: false,
			brarchive: false
		}
	)
	.await
}

fn text(bedrock_text: &BedrockText, path: &str) -> Option<String> {
	bedrock_text
		.rewritten(path)
		.map(|data| String::from_utf8(data.to_vec()).unwrap())
}

#[test]
fn functions_lose_comments_empty_lines_and_indentation() {
	assert_eq!(
		minify_function(
			"\u{feff}# Greets\n\n  say hi  \r\n\t# more\nscoreboard players add @a a 1\n"
		),
		"say hi\nscoreboard players add @a a 1"
	);
}

#[test]
fn language_files_only_lose_empty_lines_and_whole_line_comments() {
	assert_eq!(
		minify_lang("## Title\na.b=Hello  \t## trailing\n\n   \nc=Spaces \r\n  ## indented\n"),
		"a.b=Hello  \t## trailing\nc=Spaces \r\n"
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn only_files_that_get_smaller_are_rewritten() {
	let pack_dir = temp_dir();
	let bedrock_text = scan(
		pack_dir.path(),
		&[
			("functions/a.mcfunction", "# c\nsay a\n"),
			("functions/b.mcfunction", "say b"),
			("texts/en_US.lang", "## c\nk=v\n"),
			("texts/de_DE.lang", "k=v\n"),
			("textures/a.png", "# not text\n")
		]
	)
	.await;

	assert_eq!(
		text(&bedrock_text, "functions/a.mcfunction").unwrap(),
		"say a"
	);
	assert!(bedrock_text.rewritten("functions/b.mcfunction").is_none());
	assert_eq!(text(&bedrock_text, "texts/en_US.lang").unwrap(), "k=v\n");
	assert!(bedrock_text.rewritten("texts/de_DE.lang").is_none());
	assert!(bedrock_text.rewritten("textures/a.png").is_none());
	assert!(bedrock_text.notices().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn long_paths_get_a_notice() {
	let pack_dir = temp_dir();
	let long = format!("textures/blocks/{}.png", "a".repeat(70));
	let bedrock_text = scan(pack_dir.path(), &[(&long, "x"), ("textures/b.png", "x")]).await;

	assert_eq!(bedrock_text.notices().len(), 1);
	assert!(bedrock_text.notices()[0].starts_with("1 files have a path longer than 80 characters"));
	assert!(bedrock_text.notices()[0].ends_with(&long));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn wav_files_with_an_ogg_twin_or_a_named_extension_are_kept() {
	let pack_dir = temp_dir();
	let bedrock_text = scan(
		pack_dir.path(),
		&[
			("sounds/a.wav", "x"),
			("sounds/a.ogg", "x"),
			("sounds/b.WAV", "x")
		]
	)
	.await;

	assert!(bedrock_text.keeps_wav("sounds/a.wav"));
	assert!(!bedrock_text.keeps_wav("sounds/b.WAV"));
	assert!(
		bedrock_text.notices()[0]
			.starts_with("2 WAV files are converted to Ogg Vorbis, which is lossy")
	);

	let named = temp_dir();
	let bedrock_text = scan(
		named.path(),
		&[
			("sounds/c.wav", "x"),
			(
				"sounds/sound_definitions.json",
				"{\"x\": {\"sounds\": [\"sounds/C.WAV\"]}}"
			)
		]
	)
	.await;

	assert!(bedrock_text.keeps_wav("sounds/c.wav"));
	assert!(bedrock_text.notices()[0].starts_with("The WAV files stay as they are"));
}

#[test]
fn minified_scripts_still_parse_and_keep_their_syntax() {
	const SCRIPT: &str = "import * as mc from \"@minecraft/server\";\nimport { system } from '@minecraft/server';\nconst a = 10, b = 2\nconst c = a / b / 2 // division\nlet re = /ab+c/gi.test(\"abbc\")\nclass Foo extends Map { #x = 1; static y = 2; get x() { return this.#x } async *gen() { yield* [1, 2] } }\nexport const f = async (x) => { await null; return x?.y ?? `t${a}\\n${`n${b}`}`; }\nlabel: for (const k of [1, 2, 3]) { if (k === 2) continue label; }\nvar o = { 'a-b': 1, [c]: 2, ...{ d: 3 } }\nb\n++a\nsystem.runInterval(() => mc.world.sendMessage(`${c}`), 20)\n";

	let minified = minify_script(SCRIPT);

	assert!(minified.len() < SCRIPT.len());
	assert!(!minified.contains('\n'));

	let allocator = oxc_allocator::Allocator::default();
	let reparsed =
		oxc_parser::Parser::new(&allocator, &minified, oxc_span::SourceType::mjs()).parse();

	assert!(!reparsed.diagnostics.has_errors(), "{minified}");
	assert!(minified.contains("/ab+c/gi") && minified.contains("#x") && minified.contains("static"));
	assert_eq!(minify_script(&minified), minified);
}
