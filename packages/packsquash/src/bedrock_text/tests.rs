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
		true,
		true,
		true,
		true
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
