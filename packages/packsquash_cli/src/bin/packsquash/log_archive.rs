use std::{
	env, fs,
	path::{Path, PathBuf}
};

use log::{info, warn};
use packsquash::pack_archive::ArchiveWriter;

use crate::{debug_log, schedule::PartRecord};

fn pack(archive: &Path, files: &[(String, PathBuf)]) -> Result<(), String> {
	let mut writer = ArchiveWriter::create(archive).map_err(|error| error.to_string())?;

	for (name, path) in files {
		writer
			.add_file(name, path)
			.map_err(|error| error.to_string())?;
	}

	writer.finish().map_err(|error| error.to_string())
}

/// Packs the debug log of a run that is not part of a schedule in a tar.gz that is named like the log.
pub fn pack_single_log() {
	if env::var_os("PACKSQUASH_IN_SCHEDULE").is_some() || !debug_log::is_active() {
		return;
	}

	debug_log::flush();

	let Some(path) = debug_log::path() else {
		return;
	};
	let archive = path.with_extension("tar.gz");
	let name = path.file_name().map_or_else(
		|| "debug.log".to_string(),
		|name| name.to_string_lossy().into_owned()
	);

	match pack(&archive, &[(name, path.clone())]) {
		Ok(()) => {
			if fs::remove_file(&path).is_ok() {
				info!("The debug log is packed in {}", archive.display());
			} else {
				info!("The debug log is also packed in {}", archive.display());
			}
		}
		Err(error) => warn!(
			"The debug log could not be packed in {}: {error}",
			archive.display()
		)
	}
}

fn summary(history: &[PartRecord], slots: usize, computer_threads: usize) -> String {
	let mut text = format!(
		"PackSquash schedule summary\nParts: {}\nParts that run at the same time: {slots}\nThreads of the computer that this program can use: {computer_threads}\n\n",
		history.len()
	);

	for part in history {
		let result = if part.stopped {
			"stopped by the user".to_string()
		} else {
			format!("exit code {}", part.code)
		};
		let log = part.log.as_ref().filter(|path| path.is_file()).map_or_else(
			|| "no log".to_string(),
			|path| {
				format!(
					"log part-{}/{}",
					part.number,
					path.file_name().unwrap_or_default().to_string_lossy()
				)
			}
		);

		text.push_str(&format!(
			"Part {}: {result}, {:.1} s, {} threads at the start, {} threads at the end, {log}\n",
			part.number, part.seconds, part.threads_at_start, part.threads_at_end
		));
	}

	text
}

/// Packs the part logs, the schedule file and a summary in `packsquash-schedule-1.tar.gz` (then
/// 2, and so on, so schedules do not overwrite each other) next to the log of the first part.
/// Nothing is made if no part wrote a log.
pub fn pack_schedule(
	history: &[PartRecord],
	schedule_text: &str,
	slots: usize,
	computer_threads: usize
) -> Option<PathBuf> {
	let logs: Vec<(usize, &PathBuf)> = history
		.iter()
		.filter_map(|part| {
			part.log
				.as_ref()
				.filter(|path| path.is_file())
				.map(|path| (part.number, path))
		})
		.collect();
	let first = logs.first()?;
	let directory = first
		.1
		.parent()
		.filter(|directory| !directory.as_os_str().is_empty())
		.unwrap_or_else(|| Path::new("."));
	let archive = (1..)
		.map(|number| directory.join(format!("packsquash-schedule-{number}.tar.gz")))
		.find(|path| !path.exists())?;

	let packed_logs: Vec<PathBuf> = logs.iter().map(|(_, path)| (*path).clone()).collect();
	let result = tempfile::tempdir()
		.map_err(|error| error.to_string())
		.and_then(|temp| {
			let schedule_path = temp.path().join("schedule.toml");
			let summary_path = temp.path().join("summary.txt");

			fs::write(&schedule_path, schedule_text).map_err(|error| error.to_string())?;
			fs::write(&summary_path, summary(history, slots, computer_threads))
				.map_err(|error| error.to_string())?;

			let mut files = vec![
				("summary.txt".to_string(), summary_path),
				("schedule.toml".to_string(), schedule_path),
			];

			for (number, path) in logs {
				files.push((
					format!(
						"part-{number}/{}",
						path.file_name().unwrap_or_default().to_string_lossy()
					),
					path.clone()
				));
			}

			pack(&archive, &files)
		});

	match result {
		Ok(()) => {
			for path in &packed_logs {
				let _ = fs::remove_file(path);
			}

			info!(
				"The logs of the schedule are packed in {}",
				archive.display()
			);
			Some(archive)
		}
		Err(error) => {
			warn!(
				"The logs of the schedule could not be packed in {}: {error}",
				archive.display()
			);
			None
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn record(number: usize, log: Option<PathBuf>) -> PartRecord {
		PartRecord {
			number,
			code: 0,
			stopped: false,
			threads_at_start: 2,
			threads_at_end: 4,
			seconds: 1.25,
			log
		}
	}

	#[test]
	fn the_summary_tells_what_happened_to_each_part() {
		let directory = tempfile::tempdir().unwrap();
		let log = directory.path().join("packsquash-debug-a.part-1.log");

		fs::write(&log, "log").unwrap();

		let mut stopped = record(2, None);

		stopped.stopped = true;

		let text = summary(&[record(1, Some(log)), stopped], 2, 8);

		assert!(text.contains("Parts: 2\nParts that run at the same time: 2\n"));
		assert!(text.contains("Part 1: exit code 0, 1.2 s, 2 threads at the start, 4 threads at the end, log part-1/packsquash-debug-a.part-1.log\n"));
		assert!(text.contains(
			"Part 2: stopped by the user, 1.2 s, 2 threads at the start, 4 threads at the end, no log\n"
		));
	}

	#[test]
	fn schedules_in_the_same_place_do_not_overwrite_each_other() {
		let directory = tempfile::tempdir().unwrap();
		let log = directory.path().join("packsquash-debug-a.part-1.log");

		fs::write(&log, "log").unwrap();

		let history = [record(1, Some(log))];
		let first = pack_schedule(&history, "[schedule]\n", 1, 4).unwrap();

		assert!(!history[0].log.as_ref().unwrap().exists());

		fs::write(history[0].log.as_ref().unwrap(), "log").unwrap();

		let second = pack_schedule(&history, "[schedule]\n", 1, 4).unwrap();

		assert_eq!(first, directory.path().join("packsquash-schedule-1.tar.gz"));
		assert_eq!(
			second,
			directory.path().join("packsquash-schedule-2.tar.gz")
		);
		assert!(first.is_file() && second.is_file());
	}

	#[test]
	fn no_archive_is_made_when_no_part_wrote_a_log() {
		assert!(pack_schedule(&[record(1, None)], "[schedule]\n", 1, 4).is_none());
	}
}
