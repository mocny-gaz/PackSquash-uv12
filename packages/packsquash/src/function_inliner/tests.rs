use std::path::Path;

use super::*;
use crate::mcchanges::tests::{temp_dir, write_file};
use crate::vfs::os_fs::OsFilesystem;

const F: &str = "data/pack/function/";

async fn scan(pack_dir: &Path, files: &[(&str, &str)]) -> FunctionInliner {
	for (path, content) in files {
		write_file(pack_dir, path, content.as_bytes());
	}

	FunctionInliner::scan(&OsFilesystem, pack_dir, IteratorTraversalOptions::default()).await
}

fn rewritten(inliner: &FunctionInliner, path: &str) -> Option<String> {
	inliner
		.rewritten(path)
		.map(|data| String::from_utf8(data.to_vec()).unwrap())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn single_command_functions_are_inlined_into_their_calls() {
	let pack_dir = temp_dir();
	let inliner = scan(
		pack_dir.path(),
		&[
			(&format!("{F}tick.mcfunction"), "# Greets\nsay hi\n"),
			(
				&format!("{F}main.mcfunction"),
				"function pack:tick\nexecute as @a at @s run function pack:tick\nsay done\n"
			)
		]
	)
	.await;

	assert!(
		inliner
			.skip_reason(&format!("{F}tick.mcfunction"))
			.is_some()
	);
	assert!(
		inliner
			.skip_reason(&format!("{F}main.mcfunction"))
			.is_none()
	);
	assert_eq!(
		rewritten(&inliner, &format!("{F}main.mcfunction")).unwrap(),
		"say hi\nexecute as @a at @s run say hi\nsay done"
	);
	assert_eq!(inliner.notices().len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn functions_with_several_commands_or_macros_are_kept() {
	let pack_dir = temp_dir();
	let inliner = scan(
		pack_dir.path(),
		&[
			(&format!("{F}two.mcfunction"), "say a\nsay b\n"),
			(&format!("{F}macro.mcfunction"), "$say $(text)\n"),
			(&format!("{F}ret.mcfunction"), "return 1\n"),
			(
				&format!("{F}main.mcfunction"),
				"function pack:two\nfunction pack:macro {text:'a'}\nfunction pack:ret\n"
			)
		]
	)
	.await;

	assert!(inliner.skipped.is_empty());
	assert!(inliner.rewritten.is_empty());
	assert!(inliner.notices().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn functions_mentioned_anywhere_else_are_kept() {
	let pack_dir = temp_dir();
	let inliner = scan(
		pack_dir.path(),
		&[
			(&format!("{F}load.mcfunction"), "say loaded\n"),
			(&format!("{F}reward.mcfunction"), "say reward\n"),
			(&format!("{F}stored.mcfunction"), "say stored\n"),
			(&format!("{F}later.mcfunction"), "say later\n"),
			(
				"data/minecraft/tags/function/load.json",
				"{\"values\": [\"pack:load\"]}"
			),
			(
				"data/pack/advancement/a.json",
				"{\"rewards\": {\"function\": \"pack:reward\"}}"
			),
			(
				&format!("{F}main.mcfunction"),
				"function pack:load\nfunction pack:reward\n\
				execute store result score a b run function pack:stored\n\
				schedule function pack:later 1t\nfunction pack:later\n"
			)
		]
	)
	.await;

	assert!(inliner.skipped.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn a_function_that_calls_another_inlinable_function_is_kept() {
	let pack_dir = temp_dir();
	let inliner = scan(
		pack_dir.path(),
		&[
			(&format!("{F}outer.mcfunction"), "function pack:inner\n"),
			(&format!("{F}inner.mcfunction"), "say inner\n"),
			(&format!("{F}main.mcfunction"), "function pack:outer\n")
		]
	)
	.await;

	assert!(
		inliner
			.skip_reason(&format!("{F}outer.mcfunction"))
			.is_none()
	);
	assert!(
		inliner
			.skip_reason(&format!("{F}inner.mcfunction"))
			.is_some()
	);
	assert_eq!(
		rewritten(&inliner, &format!("{F}outer.mcfunction")).unwrap(),
		"say inner"
	);
}
