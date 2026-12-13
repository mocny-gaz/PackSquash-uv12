use std::path::Path;

use super::*;
use crate::mcchanges::tests::{temp_dir, write_file};
use crate::vfs::os_fs::OsFilesystem;

async fn scan(pack_dir: &Path, files: &[&str]) -> BedrockObfuscation {
	for path in files {
		write_file(pack_dir, path, b"{}");
	}

	BedrockObfuscation::scan(
		&OsFilesystem,
		pack_dir,
		IteratorTraversalOptions::default(),
		true,
		false
	)
	.await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn json_files_of_the_folders_that_the_game_reads_by_identifier_get_random_names() {
	let pack_dir = temp_dir();
	let obfuscation = scan(
		pack_dir.path(),
		&[
			"animations/a.animation.json",
			"animations/sub/b.json",
			"attachables/c.json",
			"models/entity/d.geo.json",
			"render_controllers/e.json",
			"entity/f.json",
			"animation_controllers/g.json",
			"loot_tables/h.json",
			"functions/i.mcfunction",
			"sounds/sound_definitions.json",
			"manifest.json",
			"models/blocks/j.json"
		]
	)
	.await;

	let mut names = HashSet::new();

	for (old, directory) in [
		("animations/a.animation.json", "animations"),
		("animations/sub/b.json", "animations/sub"),
		("attachables/c.json", "attachables"),
		("models/entity/d.geo.json", "models/entity"),
		("render_controllers/e.json", "render_controllers"),
		("entity/f.json", "entity"),
		("animation_controllers/g.json", "animation_controllers")
	] {
		let new = obfuscation.renamed(old).unwrap();
		let name = new.strip_prefix(&format!("{directory}/")).unwrap();

		assert_eq!(name.len(), NAME_LENGTH + ".json".len(), "{new}");
		assert!(name.ends_with(".json"));
		assert!(names.insert(new.to_owned()));
	}

	for kept in [
		"loot_tables/h.json",
		"functions/i.mcfunction",
		"sounds/sound_definitions.json",
		"manifest.json",
		"models/blocks/j.json"
	] {
		assert!(obfuscation.renamed(kept).is_none(), "{kept}");
	}

	assert!(
		obfuscation
			.notice()
			.unwrap()
			.starts_with("7 files are renamed to random names, 0 of them textures and sounds")
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn names_are_different_on_every_run_and_never_take_an_existing_file() {
	let pack_dir = temp_dir();
	let files: Vec<String> = (0..200)
		.map(|index| format!("attachables/{index}.json"))
		.collect();
	let files: Vec<&str> = files.iter().map(String::as_str).collect();

	let first = scan(pack_dir.path(), &files).await;
	let second = BedrockObfuscation::scan(
		&OsFilesystem,
		pack_dir.path(),
		IteratorTraversalOptions::default(),
		true,
		false
	)
	.await;

	assert_ne!(
		first.renamed("attachables/0.json"),
		second.renamed("attachables/0.json")
	);

	let new_names: HashSet<_> = first.renames.values().collect();

	assert_eq!(new_names.len(), 200);
	assert!(new_names.iter().all(|name| !files.contains(&name.as_str())));
}

async fn scan_with_content(pack_dir: &Path, files: &[(&str, &str)]) -> BedrockObfuscation {
	for (path, content) in files {
		write_file(pack_dir, path, content.as_bytes());
	}

	BedrockObfuscation::scan(
		&OsFilesystem,
		pack_dir,
		IteratorTraversalOptions::default(),
		true,
		false
	)
	.await
}

fn rewritten_json(obfuscation: &BedrockObfuscation, path: &str) -> serde_json::Value {
	serde_json::from_slice(&obfuscation.rewritten(path).unwrap()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn referenced_textures_and_sounds_are_renamed_and_their_references_follow() {
	let pack_dir = temp_dir();
	let obfuscation = scan_with_content(
		pack_dir.path(),
		&[
			("textures/custom/a.png", "x"),
			("textures/custom/a.tga", "x"),
			("textures/custom/unused.png", "x"),
			("textures/blocks/stone.png", "x"),
			("sounds/custom/s.ogg", "x"),
			(
				"textures/terrain_texture.json",
				r#"{"texture_data": {"a": {"textures": "textures/custom/a"}, "stone": {"textures": "textures/blocks/stone"}}}"#
			),
			(
				"sounds/sound_definitions.json",
				r#"{"x": {"sounds": [{"name": "sounds/custom/s"}]}}"#
			)
		]
	)
	.await;

	let new_a = obfuscation.renamed("textures/custom/a.png").unwrap();
	let new_s = obfuscation.renamed("sounds/custom/s.ogg").unwrap();
	let new_a_stem = new_a.strip_suffix(".png").unwrap();

	assert_eq!(
		obfuscation.renamed("textures/custom/a.tga"),
		Some(format!("{new_a_stem}.tga").as_str())
	);
	assert!(new_a.starts_with("textures/custom/") && new_s.starts_with("sounds/custom/"));
	assert!(obfuscation.renamed("textures/custom/unused.png").is_none());
	assert!(obfuscation.renamed("textures/blocks/stone.png").is_none());
	assert_eq!(
		rewritten_json(&obfuscation, "textures/terrain_texture.json"),
		serde_json::json!({"texture_data": {"a": {"textures": new_a_stem}, "stone": {"textures": "textures/blocks/stone"}}})
	);
	assert_eq!(
		rewritten_json(&obfuscation, "sounds/sound_definitions.json"),
		serde_json::json!({"x": {"sounds": [{"name": new_s.strip_suffix(".ogg").unwrap()}]}})
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn references_with_an_extension_are_updated_with_it() {
	let pack_dir = temp_dir();
	let obfuscation = scan_with_content(
		pack_dir.path(),
		&[
			("textures/ui/d.png", "x"),
			(
				"ui/screen.json",
				r#"{"icon": {"texture": "textures/ui/d.png"}}"#
			)
		]
	)
	.await;

	let new = obfuscation.renamed("textures/ui/d.png").unwrap();

	assert_eq!(
		rewritten_json(&obfuscation, "ui/screen.json"),
		serde_json::json!({"icon": {"texture": new}})
	);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn files_with_doubtful_references_keep_their_names() {
	let pack_dir = temp_dir();
	let obfuscation = scan_with_content(
		pack_dir.path(),
		&[
			("textures/t/script.png", "x"),
			("textures/t/embedded.png", "x"),
			("textures/t/case.png", "x"),
			("textures/t/key.png", "x"),
			("textures/folder/inside.png", "x"),
			("textures/sets/color.png", "x"),
			("textures/sets/block.texture_set.json", r#"{"color": "color"}"#),
			("textures/ok/ok.png", "x"),
			("scripts/main.js", r#"const icon = "textures/t/script";"#),
			(
				"entity/e.json",
				r#"{"molang": "v.x = 'textures/t/embedded'", "other": "textures/T/case", "textures/t/key": 1, "dir": "textures/folder/", "sets": "textures/sets/color", "ok": "textures/ok/ok"}"#
			)
		]
	)
	.await;

	for kept in [
		"textures/t/script.png",
		"textures/t/embedded.png",
		"textures/t/case.png",
		"textures/t/key.png",
		"textures/folder/inside.png",
		"textures/sets/color.png"
	] {
		assert!(obfuscation.renamed(kept).is_none(), "{kept}");
	}

	assert!(obfuscation.renamed("textures/ok/ok.png").is_some());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn references_in_json_files_that_do_not_parse_are_found_in_their_text() {
	let pack_dir = temp_dir();
	let obfuscation = scan_with_content(
		pack_dir.path(),
		&[
			("textures/t/broken.png", "x"),
			("textures/t/fine.png", "x"),
			("ui/a.json", "{ not json \"textures/t/broken\" "),
			("ui/b.json", r#"{"t": "textures/t/fine"}"#)
		]
	)
	.await;

	assert!(obfuscation.renamed("textures/t/broken.png").is_none());
	assert!(obfuscation.renamed("textures/t/fine.png").is_some());
}

fn identifier_pack(pack_dir: &Path, extra: &[(&str, &str)]) {
	for (path, data) in [
		(
			"models/entity/a.geo.json",
			r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.mob"}, "bones": []}]}"#
		),
		(
			"models/entity/b.geo.json",
			r#"{"format_version": "1.8.0", "geometry.child:geometry.mob": {"bones": []}, "geometry.humanoid": {"bones": []}}"#
		),
		(
			"animations/a.json",
			r#"{"animations": {"animation.mob.walk": {}, "animation.humanoid.base_pose": {}}}"#
		),
		(
			"animation_controllers/a.json",
			r#"{"animation_controllers": {"controller.animation.mob.move": {"states": {"default": {"animations": ["walk"]}}}}}"#
		),
		(
			"render_controllers/a.json",
			r#"{"render_controllers": {"controller.render.mob": {"geometry": "Geometry.default"}}}"#
		),
		(
			"entity/a.json",
			r#"{"minecraft:client_entity": {"description": {"identifier": "x:mob", "geometry": {"default": "geometry.mob", "other": "geometry.child:geometry.mob"}, "animations": {"walk": "animation.mob.walk", "move": "controller.animation.mob.move", "base": "animation.humanoid.base_pose"}, "scripts": {"animate": ["move", {"walk": "q.is_moving"}]}, "render_controllers": [{"controller.render.mob": "q.x"}]}}}"#
		)
	]
	.into_iter()
	.chain(extra.iter().copied())
	{
		write_file(pack_dir, path, data.as_bytes());
	}
}

async fn identifier_scan(pack_dir: &Path) -> BedrockObfuscation {
	BedrockObfuscation::scan(
		&OsFilesystem,
		pack_dir,
		IteratorTraversalOptions::default(),
		true,
		false
	)
	.await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn identifiers_defined_in_the_pack_are_renamed_everywhere_they_are_used() {
	let pack_dir = temp_dir();
	identifier_pack(pack_dir.path(), &[]);

	let obfuscation = identifier_scan(pack_dir.path()).await;
	let json = |path: &str| -> String {
		String::from_utf8(obfuscation.rewritten(path).unwrap().to_vec()).unwrap()
	};
	let entity = json("entity/a.json");

	assert_eq!(obfuscation.renamed_identifiers, 5);

	for old in [
		"geometry.mob",
		"animation.mob.walk",
		"controller.animation.mob.move",
		"controller.render.mob"
	] {
		for path in [
			"models/entity/a.geo.json",
			"animations/a.json",
			"animation_controllers/a.json",
			"render_controllers/a.json",
			"entity/a.json"
		] {
			if let Some(data) = obfuscation.rewritten(path) {
				assert!(
					!String::from_utf8_lossy(&data).contains(&format!("\"{old}\"")),
					"{path}: {old}"
				);
			}
		}
	}

	assert!(entity.contains("animation.humanoid.base_pose"));
	assert!(!entity.contains("geometry.mob"));
	assert!(entity.contains("\"walk\":\"animation."));
	assert!(entity.contains("\"q.is_moving\""));
	assert!(json("render_controllers/a.json").contains("Geometry.default"));
	assert!(json("animations/a.json").contains("animation.humanoid.base_pose"));
	assert!(json("models/entity/b.geo.json").contains("geometry.humanoid"));
	assert!(!json("models/entity/b.geo.json").contains("geometry.child"));

	let geometry = |text: &str| {
		let value: Value = serde_json::from_str(text).unwrap();
		value["minecraft:client_entity"]["description"]["geometry"]["default"]
			.as_str()
			.unwrap()
			.to_owned()
	};
	let new_geometry = geometry(&entity);
	assert!(new_geometry.starts_with("geometry.") && new_geometry.len() == 9 + NAME_LENGTH);
	assert!(json("models/entity/a.geo.json").contains(&new_geometry));
	assert!(json("models/entity/b.geo.json").contains(&format!(":{new_geometry}\"")));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn identifiers_that_scripts_commands_or_longer_strings_mention_are_kept() {
	let pack_dir = temp_dir();
	identifier_pack(
		pack_dir.path(),
		&[
			(
				"functions/a.mcfunction",
				"playanimation @s animation.mob.walk"
			),
			(
				"entity/b.json",
				r#"{"a": "q.x('controller.animation.mob.move')", "b": "Geometry.MOB"}"#
			),
			("scripts/main.js", "play('controller.render.mob')")
		]
	);

	let obfuscation = identifier_scan(pack_dir.path()).await;

	let entity = String::from_utf8(obfuscation.rewritten("entity/a.json").unwrap().to_vec()).unwrap();

	assert_eq!(obfuscation.renamed_identifiers, 1);
	assert!(entity.contains("\"animation.mob.walk\"") && entity.contains("\"geometry.mob\""));
	assert!(entity.contains("\"controller.animation.mob.move\""));
	assert!(!entity.contains("geometry.child"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn bones_are_renamed_only_when_every_use_is_known() {
	let pack_dir = temp_dir();

	for (path, data) in [
		(
			"models/entity/a.geo.json",
			r#"{"format_version": "1.12.0", "minecraft:geometry": [{"description": {"identifier": "geometry.mob"}, "bones": [{"name": "tail_one"}, {"name": "tail_two", "parent": "tail_one"}, {"name": "body"}, {"name": "wing_a"}, {"name": "fin_a"}, {"name": "glob_leg"}, {"name": "Case_a"}, {"name": "case_a"}]}]}"#
		),
		(
			"animations/a.json",
			r#"{"animations": {"animation.mob.idle": {"bones": {"tail_one": {"rotation": [1, 0, 0]}, "tail_two": {}, "body": {}, "wing_a": {}}}}}"#
		),
		(
			"render_controllers/a.json",
			r#"{"render_controllers": {"controller.render.mob": {"part_visibility": [{"wing_a": "q.x"}], "materials": [{"*": "Material.default"}, {"glob_*": "Material.other"}]}}}"#
		),
		("scripts/main.js", "log('fin_a')")
	] {
		write_file(pack_dir.path(), path, data.as_bytes());
	}

	let obfuscation = identifier_scan(pack_dir.path()).await;
	let json = |path: &str| -> Value {
		serde_json::from_slice(&obfuscation.rewritten(path).unwrap()).unwrap()
	};
	let geometry = json("models/entity/a.geo.json");
	let bones = &geometry["minecraft:geometry"][0]["bones"];
	let names: Vec<&str> = bones
		.as_array()
		.unwrap()
		.iter()
		.map(|bone| bone["name"].as_str().unwrap())
		.collect();

	assert_eq!(obfuscation.renamed_bones, 2);
	assert!(names[0].len() == NAME_LENGTH && names[1].len() == NAME_LENGTH);
	assert_eq!(bones[1]["parent"], names[0]);
	assert_eq!(
		names[2..],
		["body", "wing_a", "fin_a", "glob_leg", "Case_a", "case_a"]
	);

	let animation = json("animations/a.json");
	let animated = animation["animations"]
		.as_object()
		.unwrap()
		.values()
		.next()
		.unwrap()["bones"]
		.as_object()
		.unwrap();

	assert!(animated.contains_key(names[0]) && animated.contains_key(names[1]));
	assert!(animated.contains_key("body") && animated.contains_key("wing_a"));
	assert!(!animated.contains_key("tail_one"));
}
