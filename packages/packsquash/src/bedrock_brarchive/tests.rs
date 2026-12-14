use super::*;

#[test]
fn only_json_files_of_some_folders_go_to_archives_that_mirror_the_folder() {
	assert_eq!(
		target("entity/zombie.entity.json"),
		Some((
			"__brarchive/entity.brarchive".to_owned(),
			"zombie.entity.json".to_owned()
		))
	);
	assert_eq!(
		target("models/entity/a.GEO.JSON"),
		Some((
			"__brarchive/models/entity.brarchive".to_owned(),
			"a.GEO.JSON".to_owned()
		))
	);
	assert_eq!(
		target("subpacks/high/animations/a.json"),
		Some((
			"subpacks/high/__brarchive/animations.brarchive".to_owned(),
			"a.json".to_owned()
		))
	);

	for path in [
		"manifest.json",
		"blocks.json",
		"entity/a.png",
		"textures/entity/a.json",
		"sounds/sound_definitions.json",
		"texts/languages.json",
		"scripts/a.json",
		"functions/tick.json",
		"ui/a.json",
		"__brarchive/entity/a.json",
		"subpacks/high/manifest.json"
	] {
		assert!(target(path).is_none(), "{path}");
	}

	assert!(target(&format!("entity/{}.json", "a".repeat(243))).is_none());
	assert!(target(&format!("entity/{}.json", "a".repeat(242))).is_some());
}

#[test]
fn archives_follow_the_format_and_share_identical_content() {
	let entries = BTreeMap::from([
		("b.json".to_owned(), b"{\"a\":1}".to_vec()),
		("a.json".to_owned(), b"{\"a\":1}".to_vec()),
		("c.json".to_owned(), b"{}".to_vec())
	]);
	let archive = build(&entries).unwrap();

	assert_eq!(
		&archive[..8],
		&[0x7d, 0x27, 0x25, 0xb1, 0xa0, 0x52, 0x70, 0x26]
	);
	assert_eq!(u32::from_le_bytes(archive[8..12].try_into().unwrap()), 3);
	assert_eq!(u32::from_le_bytes(archive[12..16].try_into().unwrap()), 1);
	assert_eq!(archive.len(), 16 + 3 * 256 + 7 + 2);
	assert_eq!(archive[16], 6);
	assert_eq!(&archive[17..23], b"a.json");
	assert!(archive[23..16 + 248].iter().all(|byte| *byte == 0));
	assert_eq!(
		parse(&archive).unwrap(),
		vec![
			("a.json".to_owned(), b"{\"a\":1}".to_vec()),
			("b.json".to_owned(), b"{\"a\":1}".to_vec()),
			("c.json".to_owned(), b"{}".to_vec())
		]
	);
}

#[test]
fn broken_archives_are_not_read() {
	let archive = build(&BTreeMap::from([("a.json".to_owned(), b"{}".to_vec())])).unwrap();

	assert!(parse(&archive[..archive.len() - 1]).is_none());
	assert!(parse(&archive[..100]).is_none());

	let mut wrong_version = archive;
	wrong_version[12] = 2;
	assert!(parse(&wrong_version).is_none());
}
