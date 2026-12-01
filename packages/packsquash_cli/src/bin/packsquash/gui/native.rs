//! The window of PackSquash for Windows. It is a normal program window, drawn by FLTK, with
//! no browser. It is black, so it suits OLED screens.

use std::{
	cell::{Cell, RefCell},
	collections::VecDeque,
	env, fs,
	io::Write,
	rc::Rc,
	time::{Duration, Instant}
};

use fltk::{
	app,
	button::{Button, ToggleButton},
	dialog::{self, FileDialogType, NativeFileChooser},
	draw,
	enums::{Align, CallbackTrigger, Color, Event, Font, FrameType, Key},
	frame::Frame,
	group::{Scroll, ScrollType},
	input::{FloatInput, Input, IntInput},
	menu::{Choice, MenuItem},
	prelude::*,
	text::{Cursor, TextBuffer, TextEditor, WrapMode},
	window::Window
};

use super::{
	Shared, lock,
	model::{Kind, Model, word_length},
	options::{OPTIONS, TABLES, TABS},
	start
};
use crate::schedule::{self, Runner};

// Not `from_hex(0)`: that is the index 0 of FLTK, the foreground color
const BLACK: Color = Color::Black;
const PANEL: Color = Color::from_hex(0x0a0a0a);
const FIELD: Color = Color::from_hex(0x161616);
const HOVER: Color = Color::from_hex(0x222222);
const LINE: Color = Color::from_hex(0x1e1e1e);
const TEXT: Color = Color::from_hex(0xe8e8e8);
const MUTED: Color = Color::from_hex(0x848484);
const ACCENT: Color = Color::from_hex(0x4da3ff);
const WARNING: Color = Color::from_hex(0xf0a030);
const BAD: Color = Color::from_hex(0xe5534b);
const GOOD: Color = Color::from_hex(0x4cc26a);

const SIDE: i32 = 210;
const BAR: i32 = 68;
const HEAD_PLAIN: i32 = 140;
const SCHED_W: i32 = 270;
const SCHED_H: i32 = 64;
const HEAD_SCHEDULE: i32 = 108;
const PAD: i32 = 28;
const CONTROL: i32 = 300;
const SETTINGS_FILE: usize = TABS.len();
const MAX_PARTS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PartState {
	Idle,
	Waiting,
	Running,
	Done,
	Failed,
	Stopped
}

struct Tab {
	id: usize,
	model: Model,
	changed: Instant,
	state: PartState
}

struct Run {
	runner: Runner,
	queue: VecDeque<usize>,
	armed: Option<Instant>,
	frozen: Option<Instant>,
	text: String,
	failed: Vec<usize>
}

/// The parts of a schedule, one tab each. The settings of the open tab live in `Ui::model`. A tab
/// keeps its number when another one is deleted.
#[derive(Default)]
struct Plan {
	tabs: Vec<Tab>,
	active: usize,
	next_id: usize,
	parallel: usize,
	run: Option<Run>
}

struct Ui {
	model: RefCell<Model>,
	page: Cell<usize>,
	width: Cell<i32>,
	window: Window,
	nav: Vec<Button>,
	title: Frame,
	badge: Frame,
	status: Frame,
	status_id: Cell<u32>,
	scroll: Scroll,
	all: ToggleButton,
	all_label: Frame,
	warnings: Frame,
	toml: TextEditor,
	filling: Cell<bool>,
	edited: Cell<bool>,
	note: RefCell<(String, bool)>,
	valid: Cell<Option<bool>>,
	caret: Cell<(u32, bool)>,
	position: Frame,
	last_position: Cell<(i32, i32)>,
	events: RefCell<Vec<String>>,
	started: Instant,
	run: Button,
	stop: Button,
	buttons: Vec<Button>,
	state: Shared,
	was_running: Cell<bool>,
	use_cli: Cell<bool>,
	test: Cell<Option<i32>>,
	plan: RefCell<Plan>,
	optifine_widgets: RefCell<Vec<(fltk::widget::Widget, Option<Color>)>>,
	pause: Button,
	pausing: Cell<bool>,
	paused_shown: Cell<bool>,
	schedule_button: Button,
	tab_buttons: Vec<Button>,
	plus: Button,
	parallel_label: Frame,
	parallel_minus: Button,
	parallel_value: Frame,
	parallel_plus: Button,
	sched_buttons: Vec<Button>
}

fn anchor(x: i32, y: i32) {
	let mut frame = Frame::new(x, y, 1, 1, None);

	frame.set_frame(FrameType::NoBox);
}

fn wrap(text: &str, width: i32, size: i32) -> (String, i32) {
	draw::set_font(Font::Helvetica, size);

	let mut lines = Vec::new();
	let mut line = String::new();

	for word in text.split_whitespace() {
		let candidate = if line.is_empty() {
			word.to_string()
		} else {
			format!("{line} {word}")
		};

		if !line.is_empty() && draw::width(&candidate) as i32 > width {
			lines.push(std::mem::take(&mut line));
			line = word.to_string();
		} else {
			line = candidate;
		}
	}

	if !line.is_empty() {
		lines.push(line);
	}

	let count = lines.len().max(1) as i32;

	(lines.join("\n"), count)
}

fn label_bold(x: i32, y: i32, w: i32, h: i32, text: &str, size: i32, color: Color) -> Frame {
	let mut frame = label(x, y, w, h, text, size, color);

	frame.set_label_font(Font::HelveticaBold);

	frame
}

fn label(x: i32, y: i32, w: i32, h: i32, text: &str, size: i32, color: Color) -> Frame {
	let mut frame = Frame::new(x, y, w, h, None);

	frame.set_label(text);
	frame.set_label_size(size);
	frame.set_label_color(color);
	frame.set_label_font(Font::Helvetica);
	frame.set_align(Align::Inside | Align::Left | Align::Top);

	frame
}

fn flat(x: i32, y: i32, w: i32, h: i32, text: &str, color: Color, text_color: Color) -> Button {
	let mut button = Button::new(x, y, w, h, None);

	button.set_label(text);
	button.set_frame(FrameType::RFlatBox);
	button.set_down_frame(FrameType::RFlatBox);
	button.set_color(color);
	button.set_selection_color(ACCENT);
	button.set_label_color(text_color);
	button.set_label_size(13);
	button.clear_visible_focus();
	button.handle(move |button, event| match event {
		Event::Enter if button.active() => {
			button.set_color(if color == ACCENT { TEXT } else { HOVER });
			button.redraw();
			true
		}
		Event::Leave => {
			button.set_color(color);
			button.redraw();
			true
		}
		_ => false
	});

	button
}

fn toggle(x: i32, y: i32, on: bool) -> ToggleButton {
	let mut toggle = ToggleButton::new(x, y, 42, 22, None);

	toggle.set_value(on);
	toggle.clear_visible_focus();
	toggle.draw(|toggle| {
		let (x, y, w, h) = (toggle.x(), toggle.y(), toggle.w(), toggle.h());

		draw::draw_rect_fill(x, y, w, h, BLACK);
		draw::set_draw_color(match (toggle.value(), toggle.active()) {
			(true, true) => ACCENT,
			(true, false) => Color::from_hex(0x2c3b4a),
			(false, _) => Color::from_hex(0x303030)
		});
		draw::draw_pie(x, y, h, h, 0.0, 360.0);
		draw::draw_pie(x + w - h, y, h, h, 0.0, 360.0);
		draw::draw_rectf(x + h / 2, y, w - h, h);
		draw::set_draw_color(match (toggle.value(), toggle.active()) {
			(true, true) => BLACK,
			(true, false) => Color::from_hex(0x15202b),
			(false, true) => TEXT,
			(false, false) => Color::from_hex(0x666666)
		});

		let knob = h - 8;
		let left = if toggle.value() { x + w - h + 4 } else { x + 4 };

		draw::draw_pie(left, y + 4, knob, knob, 0.0, 360.0);
	});

	toggle
}

fn style_input(input: &mut impl InputExt) {
	input.set_color(FIELD);
	input.set_text_color(TEXT);
	input.set_cursor_color(TEXT);
	input.set_selection_color(ACCENT);
	input.set_text_size(13);
	input.set_frame(FrameType::FlatBox);
}

fn style_display(display: &mut impl DisplayExt, font: Font) {
	display.set_color(PANEL);
	display.set_text_color(TEXT);
	display.set_text_font(font);
	display.set_text_size(13);
	display.set_frame(FrameType::FlatBox);
	display.set_selection_color(ACCENT);
	display.set_scrollbar_size(10);
	display.wrap_mode(WrapMode::AtBounds, 0);
	display.set_buffer(TextBuffer::default());
}

fn style_scrollbar(scroll: &mut Scroll) {
	for mut bar in [scroll.scrollbar(), scroll.hscrollbar()] {
		bar.set_color(BLACK);
		bar.set_selection_color(Color::from_hex(0x3a3a3a));
		bar.set_slider_frame(FrameType::RFlatBox);
		bar.set_frame(FrameType::FlatBox);
	}

	// The mouse wheel moves the content by the line size of the scroll bar, so doubling it makes
	// scrolling twice as fast
	let mut bar = scroll.scrollbar();
	let line = bar.linesize();

	bar.set_linesize(line * 2);
}

fn set_status(ui: &Rc<Ui>, text: &str, color: Color, clear_later: bool) {
	let id = ui.status_id.get() + 1;
	let mut status = ui.status.clone();

	ui.status_id.set(id);
	status.set_label_color(color);
	status.set_label(text);
	status.redraw();

	if clear_later {
		let ui = ui.clone();

		app::add_timeout3(5.0, move |_| {
			if ui.status_id.get() == id {
				let mut status = ui.status.clone();

				status.set_label("");
				status.redraw();
			}
		});
	}
}

fn message(ui: &Rc<Ui>, text: &str, color: Color) {
	set_status(ui, text, color, true);
}

fn browse(kind: FileDialogType, title: &str) -> Option<String> {
	let mut chooser = NativeFileChooser::new(kind);

	chooser.set_title(title);
	chooser.show();

	let path = chooser.filename();

	(!path.as_os_str().is_empty()).then(|| path.to_string_lossy().into_owned())
}

/// The buttons that choose a path, for the options that are paths.
fn path_buttons(key: &str) -> &'static [(&'static str, FileDialogType)] {
	match key {
		"pack_directory" | "bulk_input_directory" | "mcchanges_path" => &[
			("Folder", FileDialogType::BrowseDir),
			("File", FileDialogType::BrowseFile)
		],
		"bulk_output_directory" => &[("Folder", FileDialogType::BrowseDir)],
		"output_file_path" | "log_file" | "bulk_report_file" => {
			&[("Browse", FileDialogType::BrowseSaveFile)]
		}
		_ => &[]
	}
}

/// Called after a setting changed.
fn changed(ui: &Rc<Ui>) {
	let mut plan = ui.plan.borrow_mut();
	let active = plan.active;

	if let Some(tab) = plan.tabs.get_mut(active) {
		tab.changed = Instant::now();
	}

	drop(plan);
	show_badge(ui);
}

fn show_badge(ui: &Rc<Ui>) {
	let count = ui.model.borrow().warnings().len();
	let mut badge = ui.badge.clone();
	let text = match count {
		0 => String::new(),
		1 => "1 warning, see Settings file".to_string(),
		count => format!("{count} warnings, see Settings file")
	};

	if badge.label() != text {
		badge.set_label(&text);
		badge.redraw();
	}

	if ui.page.get() == SETTINGS_FILE {
		show_warnings(ui);
	}

	apply_mods(ui);
}

/// The time of a part that was not edited in this window.
fn long_ago() -> Instant {
	Instant::now()
		.checked_sub(Duration::from_secs(3600))
		.unwrap_or_else(Instant::now)
}

impl Plan {
	fn on(&self) -> bool {
		!self.tabs.is_empty()
	}
}

/// The text that a part runs: the open tab is read from the window, the others from their settings.
fn part_text(ui: &Rc<Ui>, tabs: &[Tab], active: usize, index: usize) -> String {
	if index != active {
		tabs[index].model.to_toml(false)
	} else if ui.page.get() == SETTINGS_FILE && ui.edited.get() {
		current_text(ui)
	} else {
		ui.model.borrow().to_toml(false)
	}
}

/// Puts the numbers of the tabs in a message of the schedule file reader, which counts the parts.
fn by_id(message: &str, ids: &[usize]) -> String {
	let name = |number: &str| {
		number
			.parse::<usize>()
			.ok()
			.and_then(|number| ids.get(number.wrapping_sub(1)))
			.map_or_else(|| number.to_string(), |id| format!("Schedule {id}"))
	};

	let renamed = if let Some(rest) = message.strip_prefix("Parts ") {
		rest.split_once(" and ").and_then(|(first, rest)| {
			let (second, rest) = rest.split_once(' ')?;

			Some(format!("{} and {} {rest}", name(first), name(second)))
		})
	} else {
		message.strip_prefix("Part ").and_then(|rest| {
			let (number, rest) = rest.split_once(':')?;

			Some(format!("{}:{rest}", name(number)))
		})
	};

	renamed.unwrap_or_else(|| message.to_string())
}

/// The passes options that are high enough to make a pause wait long, for the parts that run.
fn slow_passes(ui: &Rc<Ui>) -> Vec<&'static str> {
	let plan = ui.plan.borrow();
	let live = ui.model.borrow();
	let mut keys: Vec<&'static str> = Vec::new();

	for (index, tab) in plan.tabs.iter().enumerate() {
		if tab.state == PartState::Running {
			let model = if index == plan.active {
				&*live
			} else {
				&tab.model
			};

			keys.extend(slow_keys(model));
		}
	}

	if !plan.on() {
		keys.extend(slow_keys(&live));
	}

	keys.sort_unstable();
	keys.dedup();
	keys
}

fn slow_keys(model: &Model) -> Vec<&'static str> {
	[
		"zip_compression_iterations",
		"image_data_compression_iterations",
		"nbt_compression_iterations"
	]
	.into_iter()
	.filter(|key| {
		OPTIONS
			.iter()
			.position(|option| option.key == *key)
			.is_some_and(|index| {
				let default: u32 = OPTIONS[index].default.parse().unwrap_or(0);

				model
					.text(index)
					.parse::<u32>()
					.is_ok_and(|value| value > default * 2)
			})
	})
	.collect()
}

fn toggle_pause(ui: &Rc<Ui>) {
	let scheduled = ui.plan.borrow().run.is_some();

	if !scheduled && !lock(&ui.state).running {
		return;
	}

	let pausing = !ui.pausing.get();
	let slow = if pausing { slow_passes(ui) } else { Vec::new() };

	ui.pausing.set(pausing);
	ui.paused_shown.set(false);
	note(
		ui,
		if pausing {
			"Pause pressed"
		} else {
			"Resume pressed"
		}
	);

	if scheduled {
		let mut plan = ui.plan.borrow_mut();
		let Plan { tabs, run, .. } = &mut *plan;

		if let Some(run) = run.as_mut() {
			let now = Instant::now();

			run.runner.pause(pausing);

			if pausing {
				run.frozen = Some(now);
			} else if let Some(frozen) = run.frozen.take() {
				let gap = now - frozen;

				run.armed = run.armed.map(|armed| armed + gap);

				for tab in tabs
					.iter_mut()
					.filter(|tab| tab.state == PartState::Waiting)
				{
					tab.changed += gap;
				}
			}
		}
	} else if let Some(stdin) = lock(&ui.state)
		.child
		.as_mut()
		.and_then(|child| child.stdin.as_mut())
	{
		let _ = writeln!(stdin, "{}", if pausing { "pause" } else { "resume" });
	}

	if !pausing {
		set_status(ui, "Going on", MUTED, true);
	} else if slow.is_empty() {
		set_status(ui, "Pausing, finishing the current files", MUTED, false);
	} else {
		let list = slow.join(", ");

		set_status(
			ui,
			&format!(
				"Pausing, finishing the current files. This could take longer because of unfinished {list} passes. Lower {list} to make it faster"
			),
			WARNING,
			false
		);
	}
}

fn tick_pause(ui: &Rc<Ui>) {
	let (running, paused) = {
		let state = lock(&ui.state);

		(state.running, state.paused)
	};
	let (scheduled, all_paused) = {
		let plan = ui.plan.borrow();

		(
			plan.run.is_some(),
			plan.run
				.as_ref()
				.is_some_and(|run| run.runner.all_paused() || run.runner.is_idle())
		)
	};
	let active = running || scheduled;
	let mut button = ui.pause.clone();
	let label = if ui.pausing.get() { "Resume" } else { "Pause" };

	if button.label() != label {
		button.set_label(label);
	}

	if active != button.active() {
		if active {
			button.activate();
		} else {
			button.deactivate();
		}
	}

	if !active {
		if ui.pausing.get() {
			ui.pausing.set(false);
			ui.paused_shown.set(false);
		}

		return;
	}

	if ui.pausing.get() && !ui.paused_shown.get() && (if scheduled { all_paused } else { paused }) {
		ui.paused_shown.set(true);
		set_status(ui, "Paused", ACCENT, false);
	}
}

fn show_if(widget: &mut dyn WidgetExt, on: bool) {
	if on {
		widget.show();
	} else {
		widget.hide();
	}
}

/// Shows the tabs, the buttons of the schedule mode and what the state of the parts allows.
fn refresh(ui: &Rc<Ui>) {
	{
		let plan = ui.plan.borrow();
		let on = plan.on();
		let (w, count) = (ui.window.w(), plan.tabs.len() as i32);
		let left = SIDE + PAD;
		let region = w - PAD - 190 - left;
		let tab_width = ((region - 44) / count.max(1)).clamp(40, 112) - 4;
		let mut x = left;

		for (index, button) in ui.tab_buttons.iter().enumerate() {
			let mut button = button.clone();

			if let Some(tab) = plan.tabs.get(index) {
				button.resize(x, 14, tab_width, 32);
				button.set_label(&if tab_width >= 84 {
					format!("Schedule {}", tab.id)
				} else {
					tab.id.to_string()
				});
				button.set_color(if index == plan.active { FIELD } else { BLACK });
				button.set_label_color(match tab.state {
					PartState::Running => ACCENT,
					PartState::Done => GOOD,
					PartState::Failed => BAD,
					PartState::Stopped => MUTED,
					PartState::Idle | PartState::Waiting => TEXT
				});
				button.show();
				button.redraw();
				x += tab_width + 4;
			} else {
				button.hide();
			}
		}

		let mut plus = ui.plus.clone();

		plus.resize(x, 14, 36, 32);
		show_if(&mut plus, on && plan.tabs.len() < MAX_PARTS);

		let mut schedule_button = ui.schedule_button.clone();

		schedule_button.resize(left, 14, SCHED_W, SCHED_H);
		show_if(&mut schedule_button, !on);

		let right = w - PAD;

		ui.parallel_plus.clone().resize(right - 30, 17, 30, 26);
		ui.parallel_value.clone().resize(right - 62, 21, 32, 18);
		ui.parallel_minus.clone().resize(right - 94, 17, 30, 26);
		ui.parallel_label.clone().resize(right - 168, 21, 70, 18);

		let mut value = ui.parallel_value.clone();

		value.set_label(&plan.parallel.to_string());

		for widget in [
			&mut ui.parallel_plus.clone() as &mut dyn WidgetExt,
			&mut ui.parallel_minus.clone(),
			&mut value,
			&mut ui.parallel_label.clone()
		] {
			show_if(widget, on);
		}

		let scheduled = plan.run.is_some();
		let busy = scheduled || lock(&ui.state).running;
		let (mut run, mut stop) = (ui.run.clone(), ui.stop.clone());

		show_if(&mut stop, !on);

		for button in &ui.sched_buttons {
			show_if(&mut button.clone(), on);
		}

		if busy {
			run.deactivate();
		} else {
			run.activate();
		}

		for button in &ui.sched_buttons[..2] {
			let mut button = button.clone();

			if scheduled {
				button.activate();
			} else {
				button.deactivate();
			}
		}

		let locked = plan
			.tabs
			.get(plan.active)
			.is_some_and(|tab| tab.state == PartState::Running);
		let (mut scroll, mut toml) = (ui.scroll.clone(), ui.toml.clone());

		if locked {
			scroll.deactivate();
			toml.deactivate();
		} else {
			scroll.activate();
			toml.activate();
		}
	}

	layout(ui);
	ui.window.clone().redraw();
}

fn open_tab(ui: &Rc<Ui>) {
	ui.edited.set(false);
	go(ui, ui.page.get());
	show_badge(ui);
	refresh(ui);
}

fn switch(ui: &Rc<Ui>, index: usize) {
	{
		let mut plan = ui.plan.borrow_mut();

		if index >= plan.tabs.len() || index == plan.active {
			return;
		}

		let active = plan.active;

		plan.tabs[active].model = ui
			.model
			.replace(std::mem::take(&mut plan.tabs[index].model));
		plan.active = index;
		note(ui, &format!("opened Schedule {}", plan.tabs[index].id));
	}

	open_tab(ui);
}

fn add_part(ui: &Rc<Ui>) {
	{
		let mut plan = ui.plan.borrow_mut();

		if plan.tabs.len() >= MAX_PARTS {
			drop(plan);
			message(
				ui,
				&format!("A schedule has at most {MAX_PARTS} parts"),
				WARNING
			);
			return;
		}

		let id = plan.next_id.max(1);
		let scheduled = plan.run.is_some();
		let state = if scheduled {
			PartState::Waiting
		} else {
			PartState::Idle
		};

		if plan.tabs.is_empty() {
			plan.next_id = 2;
			plan.tabs.push(Tab {
				id,
				model: Model::default(),
				changed: Instant::now(),
				state
			});
			plan.active = 0;
		} else {
			let active = plan.active;

			plan.tabs[active].model = ui.model.replace(Model::default());
			plan.next_id = id + 1;
			plan.tabs.push(Tab {
				id,
				model: Model::default(),
				changed: Instant::now(),
				state
			});
			plan.active = plan.tabs.len() - 1;

			if let Some(run) = plan.run.as_mut() {
				run.queue.push_back(id);
			}
		}

		note(ui, &format!("added Schedule {id}"));
	}

	open_tab(ui);
}

fn delete_part(ui: &Rc<Ui>) {
	{
		let mut plan = ui.plan.borrow_mut();
		let active = plan.active;

		if plan.tabs[active].state == PartState::Running {
			drop(plan);
			message(ui, "Stop this part first", WARNING);
			return;
		}

		let id = plan.tabs.remove(active).id;

		if let Some(run) = plan.run.as_mut() {
			run.queue.retain(|queued| *queued != id);
		}

		if plan.tabs.is_empty() {
			plan.run = None;
		} else {
			let now = active.min(plan.tabs.len() - 1);

			plan.active = now;

			let next = std::mem::take(&mut plan.tabs[now].model);

			ui.model.replace(next);
		}

		note(ui, &format!("deleted Schedule {id}"));
	}

	open_tab(ui);
}

fn stop_part(ui: &Rc<Ui>) {
	let mut plan = ui.plan.borrow_mut();
	let active = plan.tabs[plan.active].id;
	let running: Vec<usize> = plan
		.tabs
		.iter()
		.filter(|tab| tab.state == PartState::Running)
		.map(|tab| tab.id)
		.collect();
	let target = if running.contains(&active) {
		Some(active)
	} else if running.len() == 1 {
		running.first().copied()
	} else {
		None
	};

	match (target, plan.run.as_mut()) {
		(Some(id), Some(run)) => run.runner.stop(id),
		_ => {
			drop(plan);
			message(ui, "Open the part that runs, then stop it", WARNING);
		}
	}
}

fn stop_schedule(ui: &Rc<Ui>) {
	let mut plan = ui.plan.borrow_mut();

	if let Some(run) = plan.run.as_mut() {
		run.queue.clear();
		run.runner.stop_all();
	}

	for tab in &mut plan.tabs {
		if tab.state == PartState::Waiting {
			tab.state = PartState::Idle;
		}
	}
}

fn set_parallel(ui: &Rc<Ui>, more: bool) {
	let mut plan = ui.plan.borrow_mut();

	plan.parallel = if more {
		(plan.parallel + 1).min(MAX_PARTS)
	} else {
		plan.parallel.saturating_sub(1)
	};
	drop(plan);
	refresh(ui);
}

/// The text of the whole schedule, as a file that the terminal runs too.
fn schedule_text(ui: &Rc<Ui>) -> String {
	let plan = ui.plan.borrow();
	let parts: Vec<String> = (0..plan.tabs.len())
		.map(|index| part_text(ui, &plan.tabs, plan.active, index))
		.collect();

	schedule::export(&parts, plan.parallel)
}

fn schedule_run(ui: &Rc<Ui>) {
	if ui.plan.borrow().run.is_some() {
		message(ui, "The schedule is running", WARNING);
		return;
	}

	let ids: Vec<usize> = ui.plan.borrow().tabs.iter().map(|tab| tab.id).collect();
	let parsed = match schedule::parse(&schedule_text(ui)) {
		Ok(parsed) => parsed,
		Err(errors) => {
			let errors: Vec<String> = errors
				.iter()
				.map(|error| by_id(error.lines().next().unwrap_or_default(), &ids))
				.collect();

			note(
				ui,
				&format!(
					"Run pressed, but the schedule is not right: {}",
					errors.join("; ")
				)
			);
			message(ui, &errors[0], BAD);
			return;
		}
	};

	for warning in &parsed.warnings {
		println!("{}", by_id(warning, &ids));
	}

	note(ui, "Run pressed, the schedule starts");

	{
		let mut plan = ui.plan.borrow_mut();
		let runner = Runner::new(plan.parallel, Some(window_state(ui, false)));

		for tab in &mut plan.tabs {
			tab.state = PartState::Waiting;
		}

		plan.run = Some(Run {
			runner,
			queue: ids.into(),
			armed: None,
			frozen: None,
			text: parsed.source,
			failed: Vec::new()
		});
	}

	refresh(ui);
}

fn tick_schedule(ui: &Rc<Ui>) {
	let mut lines: Vec<(String, Color)> = Vec::new();
	let mut countdown = None;
	let mut dirty = false;
	let mut finished = None;

	{
		let mut plan = ui.plan.borrow_mut();
		let Plan {
			tabs, run, active, ..
		} = &mut *plan;
		let Some(run) = run.as_mut() else {
			return;
		};

		for done in run.runner.poll(run.queue.len()) {
			let failed = !done.stopped && done.code != 0;

			dirty = true;

			if let Some(tab) = tabs.iter_mut().find(|tab| tab.id == done.number) {
				tab.state = if done.stopped {
					PartState::Stopped
				} else if failed {
					PartState::Failed
				} else {
					PartState::Done
				};
			}

			if failed {
				run.failed.push(done.number);
				println!(
					"Schedule {} failed with the exit code {}.",
					done.number, done.code
				);
				lines.push((
					format!(
						"Schedule {} failed with the exit code {}",
						done.number, done.code
					),
					BAD
				));
			}
		}

		while run.frozen.is_none() && run.runner.has_slot() {
			let Some(&id) = run.queue.front() else {
				break;
			};
			let Some(position) = tabs.iter().position(|tab| tab.id == id) else {
				run.queue.pop_front();
				continue;
			};
			let now = Instant::now();
			let armed = *run.armed.get_or_insert(now);
			let ready = (armed + Duration::from_secs(3))
				.max(tabs[position].changed + Duration::from_secs(10));

			if now < ready {
				countdown = Some(format!(
					"Schedule {id} starts in {} s",
					(ready - now).as_secs() + 1
				));
				break;
			}

			let text = part_text(ui, tabs, *active, position);

			run.queue.pop_front();
			run.armed = None;
			dirty = true;

			match run.runner.start(id, &text, run.queue.len() + 1) {
				Ok(_) => {
					tabs[position].state = PartState::Running;
					lines.push((format!("Schedule {id} started"), MUTED));
				}
				Err(error) => {
					tabs[position].state = PartState::Failed;
					run.failed.push(id);
					lines.push((error, BAD));
				}
			}
		}

		if run.queue.is_empty() && run.runner.is_idle() {
			let history = run.runner.take_history();

			crate::log_archive::pack_schedule(
				&history,
				&run.text,
				run.runner.slots(),
				run.runner.computer_threads()
			);
			finished = Some(std::mem::take(&mut run.failed));
		}
	}

	if let Some(failed) = finished {
		ui.plan.borrow_mut().run = None;
		dirty = true;

		if failed.is_empty() {
			lines.push(("The schedule is done".to_string(), GOOD));
		} else {
			let list: Vec<String> = failed.iter().map(|id| format!("Schedule {id}")).collect();

			println!(
				"The schedule is done. These parts failed: {}.",
				list.join(", ")
			);
			lines.push((
				format!("The schedule is done. Failed: {}", list.join(", ")),
				BAD
			));
		}
	}

	if let Some(text) = countdown.filter(|text| ui.status.label() != *text) {
		set_status(ui, &text, MUTED, false);
	}

	if let Some((text, color)) = lines.last() {
		message(ui, text, *color);
	}

	if dirty {
		refresh(ui);
	}
}

/// The text of the Settings file page, which is what the program runs when it was edited by hand.
fn current_text(ui: &Rc<Ui>) -> String {
	if ui.page.get() == SETTINGS_FILE {
		ui.toml
			.buffer()
			.map_or_else(String::new, |buffer| buffer.text())
	} else {
		ui.model.borrow().to_toml(ui.all.value())
	}
}

/// Shows the warnings, and what is wrong with the text if it was edited.
fn show_warnings(ui: &Rc<Ui>) {
	let mut lines_of_text = Vec::new();
	let (note, is_error) = ui.note.borrow().clone();

	if !note.is_empty() {
		lines_of_text.push(note);
	}

	lines_of_text.extend(ui.model.borrow().warnings());

	let mut warning_frame = ui.warnings.clone();
	let (shown, lines) = if lines_of_text.is_empty() {
		(
			"No warnings. Edit this text by hand, or paste a settings file here.".to_string(),
			1
		)
	} else {
		let (text, lines) = wrap(
			&lines_of_text.join("\n\n"),
			ui.window.w() - SIDE - 2 * PAD,
			12
		);

		(text, lines + lines_of_text.len() as i32)
	};

	warning_frame.set_label_color(if is_error {
		BAD
	} else if lines_of_text.is_empty() {
		MUTED
	} else {
		WARNING
	});
	if warning_frame.label() != shown {
		warning_frame.set_label(&shown);
		warning_frame.redraw();
	}

	place(ui, lines);
}

/// Writes the settings as text in the editor of the Settings file page.
fn fill_text(ui: &Rc<Ui>) {
	let text = ui.model.borrow().to_toml(ui.all.value());
	let toml = ui.toml.clone();

	ui.filling.set(true);

	if let Some(mut buffer) = toml.buffer() {
		buffer.set_text(&text);
	}

	ui.filling.set(false);
	ui.edited.set(false);
	ui.valid.set(None);
	*ui.note.borrow_mut() = (String::new(), false);
	show_warnings(ui);
}

fn page_name(page: usize) -> &'static str {
	if page == SETTINGS_FILE {
		"Settings file"
	} else {
		TABS[page]
	}
}

/// Remembers what the person did in the window. The debug log of the next run has it, so a
/// log that someone sends tells what led to the run.
fn note(ui: &Rc<Ui>, text: &str) {
	let mut events = ui.events.borrow_mut();

	events.push(format!("{:.0}s {text}", ui.started.elapsed().as_secs_f32()));

	if events.len() > 60 {
		events.remove(0);
	}
}

/// What the window knows about the settings and itself, in one line for the debug log. The parts
/// are separated by " | ".
fn window_state(ui: &Rc<Ui>, verbatim: bool) -> String {
	let model = ui.model.borrow();
	let changed = OPTIONS
		.iter()
		.enumerate()
		.filter(|(index, _)| model.changed(*index))
		.map(|(_, option)| option.key)
		.collect::<Vec<_>>();
	let (width, height) = app::screen_size();

	[
		"window=native, drawn by FLTK".to_string(),
		format!("window program version={}", env!("CARGO_PKG_VERSION")),
		format!("window process id={}", std::process::id()),
		format!("page={}", page_name(ui.page.get())),
		format!("window size={}x{}", ui.window.w(), ui.window.h()),
		format!(
			"screen={width:.0}x{height:.0}, scale={}",
			app::screen_scale(0)
		),
		format!(
			"options text={}",
			if verbatim {
				"the Settings file text, as edited by hand"
			} else {
				"made from the settings of the pages"
			}
		),
		format!(
			"options changed from the defaults ({})={}",
			changed.len(),
			changed.join(", ")
		),
		format!("warnings={:?}", model.warnings()),
		format!("note about the text={:?}", ui.note.borrow().0),
		format!("write every option={}", ui.all.value()),
		format!("events={}", ui.events.borrow().join("; "))
	]
	.join(" | ")
}

/// The text of the editor changed by hand or by a paste: it becomes the settings if it is valid.
fn apply_text(ui: &Rc<Ui>, text: &str) {
	ui.edited.set(true);

	let result = ui.model.borrow_mut().import(text);

	*ui.note.borrow_mut() = match result {
		Ok(unknown) if unknown.is_empty() => (String::new(), false),
		Ok(unknown) => (
			format!(
				"These are not options of this window. They are still run while you stay on this page: {}",
				unknown.join(", ")
			),
			false
		),
		Err(error) => (
			format!(
				"This text is not valid, so the settings are not changed: {}",
				error.lines().next().unwrap_or_default()
			),
			true
		)
	};

	let valid = !ui.note.borrow().1;

	if ui.valid.get() != Some(valid) {
		ui.valid.set(Some(valid));
		note(
			ui,
			&if valid {
				"Settings file text edited by hand: valid".to_string()
			} else {
				format!("Settings file text edited by hand: {}", ui.note.borrow().0)
			}
		);
	}

	changed(ui);
}

/// The height of the top of the window. The big Schedule button needs more room than the tabs.
fn head(ui: &Rc<Ui>) -> i32 {
	if ui.plan.borrow().on() {
		HEAD_SCHEDULE
	} else {
		HEAD_PLAIN
	}
}

fn place(ui: &Rc<Ui>, warning_lines: i32) {
	let (w, h) = (ui.window.w(), ui.window.h());
	let x = SIDE + PAD;
	let top = head(ui) + 40;
	let warning_height = warning_lines.max(1) * 16 + 8;
	let mut warnings = ui.warnings.clone();
	let mut toml = ui.toml.clone();
	let warnings_box = (x, top, w - SIDE - 2 * PAD, warning_height);
	let toml_box = (
		x,
		top + warning_height + 8,
		w - SIDE - 2 * PAD,
		(h - BAR - top - warning_height - 8 - 12).max(40)
	);

	// Resizing the editor while the person types makes FLTK draw the caret twice, so it is only
	// resized when its place really changed
	let mut moved = false;

	if (warnings.x(), warnings.y(), warnings.w(), warnings.h()) != warnings_box {
		moved = true;
		warnings.resize(
			warnings_box.0,
			warnings_box.1,
			warnings_box.2,
			warnings_box.3
		);
	}

	if (toml.x(), toml.y(), toml.w(), toml.h()) != toml_box {
		toml.resize(toml_box.0, toml_box.1, toml_box.2, toml_box.3);
		moved = true;
	}

	// FLTK does not clear the place that a widget left, which leaves a copy of its first line and of
	// its caret behind, so the whole window is drawn again when the editor really moved
	if moved {
		ui.window.clone().redraw();
	}
}

fn layout(ui: &Rc<Ui>) {
	let (w, h) = (ui.window.w(), ui.window.h());
	let mut title = ui.title.clone();
	let mut badge = ui.badge.clone();
	let mut status = ui.status.clone();
	let mut scroll = ui.scroll.clone();
	let mut all = ui.all.clone();
	let mut all_label = ui.all_label.clone();

	let head = head(ui);

	title.resize(SIDE + PAD, head - 50, 400, 32);
	badge.resize(w - PAD - 360, head - 42, 360, 20);
	scroll.resize(SIDE, head, w - SIDE, h - head - BAR);
	all.resize(SIDE + PAD, head + 4, 42, 22);
	all_label.resize(SIDE + PAD + 54, head + 6, 400, 18);
	ui.position.clone().resize(w - PAD - 160, head + 6, 160, 18);

	let on = ui.plan.borrow().on();
	let y = h - BAR + 26;
	let mut x = SIDE + PAD;

	let mut run = ui.run.clone();
	let mut stop = ui.stop.clone();

	run.resize(x, y, 90, 30);
	x += 98;

	if on {
		for (button, width) in ui.sched_buttons.iter().zip([72, 96, 84]) {
			button.clone().resize(x, y, width, 30);
			x += width + 6;
		}

		ui.pause.clone().resize(x, y, 70, 30);
		x += 70 + 22;
	} else {
		stop.resize(x, y, 76, 30);
		x += 76 + 8;
		ui.pause.clone().resize(x, y, 76, 30);
		x += 76 + 22;
	}

	let (width, step) = if on { (62, 66) } else { (78, 86) };

	for (index, button) in ui.buttons.iter().enumerate() {
		let mut button = button.clone();
		let last = index == ui.buttons.len() - 1;

		if last {
			button.resize(w - PAD - 100, y, 100, 30);
		} else {
			button.resize(x, y, width, 30);
			x += step;
		}
	}

	status.resize(SIDE + PAD, h - BAR + 4, w - SIDE - 2 * PAD, 18);

	if ui.page.get() == SETTINGS_FILE {
		show_warnings(ui);
	}
}

fn go(ui: &Rc<Ui>, page: usize) {
	if ui.page.get() != page {
		note(ui, &format!("page {}", page_name(page)));
	}

	ui.page.set(page);

	for (index, button) in ui.nav.iter().enumerate() {
		let mut button = button.clone();
		let selected = index == page;

		button.set_color(if selected { PANEL } else { BLACK });
		button.set_label_color(if selected { ACCENT } else { TEXT });
		button.redraw();
	}

	let mut title = ui.title.clone();
	let mut scroll = ui.scroll.clone();
	let mut all = ui.all.clone();
	let mut all_label = ui.all_label.clone();
	let mut position = ui.position.clone();
	let mut warnings = ui.warnings.clone();
	let mut toml = ui.toml.clone();

	title.set_label(match page {
		SETTINGS_FILE => "Settings file",
		page => TABS[page]
	});

	for widget in [
		&mut scroll as &mut dyn WidgetExt,
		&mut all,
		&mut all_label,
		&mut position,
		&mut warnings,
		&mut toml
	] {
		widget.hide();
	}

	if page < TABS.len() {
		scroll.show();
		build_rows(ui);
	} else if page == SETTINGS_FILE {
		all.show();
		all_label.show();
		position.show();
		warnings.show();
		toml.show();
		fill_text(ui);
	}

	ui.window.clone().redraw();
}

fn build_rows(ui: &Rc<Ui>) {
	let mut scroll = ui.scroll.clone();
	let page = ui.page.get();
	let width = scroll.w() - 12 - 2 * PAD;
	let label_width = width - CONTROL - 24;
	let mut y = scroll.y() + 8;

	ui.width.set(ui.window.w());
	ui.optifine_widgets.borrow_mut().clear();
	scroll.clear();
	scroll.begin();

	// FLTK measures the scroll position from the first child, so one that sits at the corner
	// keeps it 0
	anchor(scroll.x(), scroll.y());

	let note = match page {
		1 => {
			"Archive input, bulk mode, the debug log, the sky and asset options and a blank mcchanges_version need the fork build that has those features. Bulk mode ignores output_file_path."
		}
		3..=5 => "Each group becomes its own table. Change the pattern to limit it to some files.",
		_ => ""
	};

	if !note.is_empty() {
		let (text, lines) = wrap(note, width, 12);

		label(scroll.x() + PAD, y, width, lines * 16, &text, 12, MUTED);
		y += lines * 16 + 12;
	}

	let mut last_table = None;

	for (index, option) in OPTIONS
		.iter()
		.enumerate()
		.filter(|(_, option)| option.tab == page)
	{
		if option.table != last_table {
			if let Some((table, _, name)) = option
				.table
				.and_then(|table| TABLES.iter().find(|(key, ..)| *key == table))
			{
				y += 6;
				label_bold(scroll.x() + PAD, y, width, 24, name, 17, TEXT);
				y += 32;
				label(
					scroll.x() + PAD,
					y + 6,
					190,
					20,
					"Applies to files matching",
					12,
					MUTED
				);

				let mut glob = Input::new(scroll.x() + PAD + 200, y, width - 200, 28, None);

				style_input(&mut glob);
				glob.set_value(ui.model.borrow().glob(table));
				glob.set_trigger(CallbackTrigger::Changed);

				let (ui, table) = (ui.clone(), *table);

				glob.set_callback(move |input| {
					ui.model.borrow_mut().set_glob(table, &input.value());
					changed(&ui);
				});
				y += 44;
			}

			last_table = option.table;
		}

		let start = y;

		y = build_row(ui, &scroll, index, y, width, label_width);

		if option.key.contains("optifine") {
			for position in 0..scroll.children() {
				if let Some(widget) = scroll.child(position)
					&& (start..y).contains(&widget.y())
				{
					ui.optifine_widgets.borrow_mut().push((widget, None));
				}
			}
		}
	}

	anchor(scroll.x(), y + 12);
	scroll.end();
	scroll.redraw();
	apply_mods(ui);
}

/// Greys the OptiFine options when `optimise_mods` leaves OptiFine out. They are not written then.
fn apply_mods(ui: &Rc<Ui>) {
	let off = ui.model.borrow().optifine_off();

	for (widget, saved) in ui.optifine_widgets.borrow_mut().iter_mut() {
		if off && saved.is_none() {
			*saved = Some(widget.label_color());
			widget.set_label_color(Color::from_hex(0x4a4a4a));
			widget.deactivate();
			widget.redraw();
		} else if !off && let Some(color) = saved.take() {
			widget.set_label_color(color);
			widget.activate();
			widget.redraw();
		}
	}
}

fn wire_input<I: InputExt + 'static>(
	input: &mut I,
	ui: &Rc<Ui>,
	index: usize,
	key: &Frame,
	paint: &Rc<dyn Fn(&mut Frame)>
) {
	let range = OPTIONS[index].range;
	let numeric = OPTIONS[index].kind != Kind::Text;
	let (ui, mut key, paint) = (ui.clone(), key.clone(), paint.clone());

	style_input(input);
	input.set_value(ui.model.borrow().text(index));
	input.set_trigger(CallbackTrigger::Changed);
	input.set_callback(move |input| {
		let value = input.value();

		ui.model.borrow_mut().set_text(index, &value);

		let out = numeric
			&& value.trim().parse::<f64>().is_ok_and(|number| {
				range.0.is_some_and(|min| number < min) || range.1.is_some_and(|max| number > max)
			});

		input.set_text_color(if out { BAD } else { TEXT });
		input.redraw();
		(*paint)(&mut key);
		changed(&ui);
	});
}

fn build_row(
	ui: &Rc<Ui>,
	scroll: &Scroll,
	index: usize,
	y: i32,
	width: i32,
	label_width: i32
) -> i32 {
	let option = &OPTIONS[index];
	let x = scroll.x() + PAD;
	let right = x + width - CONTROL;
	let mut hint = option.hint.to_string();

	if !option.default.is_empty() && option.kind != Kind::Bool && option.kind != Kind::Multi {
		if !hint.ends_with('.') {
			hint.push('.');
		}

		hint.push_str(&format!(" Default: {}.", option.default));
	}

	let (hint, hint_lines) = wrap(&hint, label_width, 12);
	let mut key = label_bold(x, y, label_width, 20, option.key, 14, TEXT);

	label(x, y + 22, label_width, hint_lines * 16, &hint, 12, MUTED);

	let paint: Rc<dyn Fn(&mut Frame)> = Rc::new({
		let ui = ui.clone();

		move |key: &mut Frame| {
			key.set_label_color(if ui.model.borrow().changed(index) {
				ACCENT
			} else {
				TEXT
			});
			key.redraw();
		}
	});

	(*paint)(&mut key);

	let mut control_height = 28;

	match option.kind {
		Kind::Bool => {
			let mut switch = toggle(right + CONTROL - 42, y + 2, ui.model.borrow().flag(index));
			let (ui, mut key, paint) = (ui.clone(), key.clone(), paint.clone());

			switch.set_callback(move |switch| {
				ui.model
					.borrow_mut()
					.set_text(index, if switch.value() { "true" } else { "false" });
				(*paint)(&mut key);
				changed(&ui);
			});
			control_height = 26;
		}
		Kind::Choice => {
			let mut choice = Choice::new(right, y, CONTROL, 28, None);

			choice.set_color(FIELD);
			choice.set_text_color(TEXT);
			choice.set_frame(FrameType::FlatBox);
			choice.set_down_frame(FrameType::FlatBox);
			choice.set_selection_color(ACCENT);
			choice.set_label_size(13);
			choice.set_text_size(13);
			choice.clear_visible_focus();

			for item in option.choices {
				choice.add_choice(item);
			}

			let current = ui.model.borrow().text(index).to_string();

			choice.set_value(
				option
					.choices
					.iter()
					.position(|item| *item == current)
					.map_or(0, |position| position as i32)
			);

			let (ui, mut key, paint) = (ui.clone(), key.clone(), paint.clone());

			choice.set_callback(move |choice| {
				if let Some(item) = choice.choice() {
					ui.model.borrow_mut().set_text(index, &item);
				}

				(*paint)(&mut key);
				changed(&ui);
			});
		}
		Kind::Multi => {
			let mut row = y;
			let switches: Rc<RefCell<Vec<(&'static str, ToggleButton)>>> = Rc::default();

			for item in option.choices {
				let mut switch = toggle(
					right,
					row + 1,
					ui.model
						.borrow()
						.items(index)
						.iter()
						.any(|chosen| chosen == *item)
				);

				label(right + 52, row + 2, CONTROL - 52, 20, item, 12, TEXT);

				switches.borrow_mut().push((*item, switch.clone()));

				let (ui, mut key, paint, item) = (ui.clone(), key.clone(), paint.clone(), *item);
				let switches = switches.clone();

				switch.set_callback(move |switch| {
					ui.model.borrow_mut().set_item(index, item, switch.value());

					for (name, other) in switches.borrow().iter() {
						let mut other = other.clone();
						let on = ui
							.model
							.borrow()
							.items(index)
							.iter()
							.any(|chosen| chosen == name);

						if other.value() != on {
							other.set_value(on);
							other.redraw();
						}
					}

					(*paint)(&mut key);
					changed(&ui);
				});
				row += 28;
			}

			control_height = (row - y).max(28);
		}
		Kind::Int | Kind::Float | Kind::Text => {
			let buttons = path_buttons(option.key);
			let field_width = CONTROL - buttons.len() as i32 * 66;

			match option.kind {
				Kind::Int => {
					let mut input = IntInput::new(right, y, field_width, 28, None);

					wire_input(&mut input, ui, index, &key, &paint);
				}
				Kind::Float => {
					let mut input = FloatInput::new(right, y, field_width, 28, None);

					wire_input(&mut input, ui, index, &key, &paint);
				}
				_ => {
					let mut input = Input::new(right, y, field_width, 28, None);
					let mut x = right + field_width + 6;

					wire_input(&mut input, ui, index, &key, &paint);

					for (name, kind) in buttons {
						let mut button = flat(x, y, 60, 28, name, FIELD, TEXT);
						let (ui, mut input, mut key, paint, kind) =
							(ui.clone(), input.clone(), key.clone(), paint.clone(), *kind);

						button.set_callback(move |_| {
							if let Some(path) = browse(kind, option.key) {
								input.set_value(&path);
								ui.model.borrow_mut().set_text(index, &path);
								input.redraw();
								(*paint)(&mut key);
								changed(&ui);
							}
						});
						x += 66;
					}
				}
			}
		}
	}

	let height = (22 + hint_lines * 16).max(control_height) + 16;
	let mut line = Frame::new(x, y + height - 8, width, 1, None);

	line.set_frame(FrameType::FlatBox);
	line.set_color(LINE);

	y + height + 4
}

/// Makes the caret of the editor blink like the one of Notepad, and shows where it is.
fn tick_editor(ui: &Rc<Ui>) {
	if ui.page.get() != SETTINGS_FILE {
		return;
	}

	let mut toml = ui.toml.clone();
	let (ticks, on) = ui.caret.get();
	let (ticks, on) = if !toml.has_focus() {
		(0, true)
	} else if ticks >= 5 {
		(0, !on)
	} else {
		(ticks + 1, on)
	};

	if (ticks, on) != ui.caret.get() {
		ui.caret.set((ticks, on));
		toml.show_cursor(on);
	}

	if let Some(buffer) = toml.buffer() {
		let at = toml.insert_position();
		let line = buffer.count_lines(0, at) + 1;
		let column = at - buffer.line_start(at) + 1;

		if ui.last_position.get() != (line, column) {
			ui.last_position.set((line, column));

			let mut position = ui.position.clone();

			position.set_label(&format!("Ln {line}, Col {column}"));
			position.redraw();
		}
	}
}

fn tick(ui: &Rc<Ui>) {
	tick_editor(ui);
	tick_schedule(ui);
	tick_pause(ui);

	let running = lock(&ui.state).running;

	if running != ui.was_running.get() {
		ui.was_running.set(running);

		let (mut run, mut stop) = (ui.run.clone(), ui.stop.clone());

		if running {
			run.deactivate();
			stop.activate();
		} else {
			run.activate();
			stop.deactivate();

			let code = lock(&ui.state)
				.log
				.rsplit("ended with the code ")
				.next()
				.and_then(|rest| rest.trim().trim_end_matches(']').parse::<i32>().ok());

			match code {
				Some(0) => message(ui, "Done", GOOD),
				Some(code) => message(
					ui,
					&format!("PackSquash ended with the code {code}. See the terminal"),
					BAD
				),
				None => ()
			}

			if env::var_os("PACKSQUASH_GUI_TEST").is_some() {
				println!(
					"Window test: PackSquash ended with the code {}",
					code.unwrap_or(-1)
				);
				ui.test.set(Some(code.unwrap_or(-1)));
				app::quit();
			}
		}
	}
}

fn run_now(ui: &Rc<Ui>) {
	if ui.plan.borrow().on() {
		schedule_run(ui);
		return;
	}

	let verbatim = ui.page.get() == SETTINGS_FILE && ui.edited.get();
	let text = if verbatim {
		current_text(ui)
	} else {
		ui.model.borrow().to_toml(false)
	};

	if text.starts_with("# pack_directory is required") {
		go(ui, 0);
		message(ui, "Choose the pack folder first", WARNING);
		note(ui, "Run pressed, but there is no pack directory");
		return;
	}

	note(ui, "Run pressed");

	match start(
		&ui.state,
		&text,
		true,
		"native",
		&window_state(ui, verbatim)
	) {
		Ok(()) => set_status(ui, "Running. The terminal shows the output", MUTED, false),
		Err(error) => {
			note(ui, &format!("Run failed to start: {error}"));
			message(ui, &error, BAD);
		}
	}
}

fn stop_now(ui: &Rc<Ui>) {
	note(ui, "Stop pressed or the window was closed");

	if let Some(child) = lock(&ui.state).child.as_mut() {
		let _ = child.kill();
	}

	if let Some(run) = ui.plan.borrow_mut().run.as_mut() {
		run.queue.clear();
		run.runner.stop_all();
	}
}

fn open_file(ui: &Rc<Ui>) {
	let Some(path) = browse(FileDialogType::BrowseFile, "Open an options file") else {
		return;
	};

	load(ui, &path);
}

fn load_schedule(ui: &Rc<Ui>, text: &str) {
	if ui.plan.borrow().run.is_some() {
		message(ui, "Stop the schedule first", WARNING);
		return;
	}

	let parsed = match schedule::parse(text) {
		Ok(parsed) => parsed,
		Err(errors) => {
			let error = errors[0].lines().next().unwrap_or_default();

			note(
				ui,
				&format!("opened a schedule, but it is not right: {error}")
			);
			message(ui, &format!("Could not open it: {error}"), BAD);
			return;
		}
	};
	let mut models = Vec::new();
	let mut unknown = Vec::new();

	for part in &parsed.parts {
		let mut model = Model::default();

		match model.import(part) {
			Ok(names) => unknown.extend(names),
			Err(error) => {
				message(ui, &format!("Could not open it: {error}"), BAD);
				return;
			}
		}

		models.push(model);
	}

	{
		let mut plan = ui.plan.borrow_mut();
		let mut models = models.into_iter();

		ui.model.replace(models.next().unwrap_or_default());

		plan.tabs = (1..=parsed.parts.len())
			.map(|id| Tab {
				id,
				model: Model::default(),
				changed: long_ago(),
				state: PartState::Idle
			})
			.collect();

		for (tab, model) in plan.tabs.iter_mut().skip(1).zip(models) {
			tab.model = model;
		}

		plan.active = 0;
		plan.next_id = parsed.parts.len() + 1;
		plan.parallel = parsed.parallel;
	}

	note(
		ui,
		&format!("opened a schedule of {} parts", parsed.parts.len())
	);

	if unknown.is_empty() {
		message(
			ui,
			&format!("Opened a schedule of {} parts", parsed.parts.len()),
			GOOD
		);
	} else {
		message(
			ui,
			&format!("Opened. Not known here: {}", unknown.join(", ")),
			WARNING
		);
	}

	open_tab(ui);
}

fn load(ui: &Rc<Ui>, path: &str) {
	let text = fs::read_to_string(path).map_err(|error| error.to_string());

	if let Some(text) = text
		.as_ref()
		.ok()
		.filter(|text| schedule::is_schedule(text))
	{
		load_schedule(ui, text);
		return;
	}

	let result = text.and_then(|text| ui.model.borrow_mut().import(&text));

	note(
		ui,
		&format!(
			"opened {path}: {}",
			match &result {
				Ok(unknown) if unknown.is_empty() => "all options known".to_string(),
				Ok(unknown) => format!("not known here: {}", unknown.join(", ")),
				Err(error) => format!("failed: {error}")
			}
		)
	);

	match result {
		Ok(unknown) if unknown.is_empty() => message(ui, "Opened", GOOD),
		Ok(unknown) => message(
			ui,
			&format!("Opened. Not known here: {}", unknown.join(", ")),
			WARNING
		),
		Err(error) => message(ui, &format!("Could not open it: {error}"), BAD)
	}

	go(ui, ui.page.get());
	changed(ui);
}

fn save_file(ui: &Rc<Ui>) {
	let whole = if ui.plan.borrow().on() {
		match dialog::choice2_default(
			"Save the whole schedule, or only this part?",
			"Cancel",
			"This part",
			"Schedule"
		) {
			Some(1) => false,
			Some(2) => true,
			_ => return
		}
	} else {
		false
	};

	let mut chooser = NativeFileChooser::new(FileDialogType::BrowseSaveFile);

	chooser.set_title(if whole {
		"Save the schedule"
	} else {
		"Save the options file"
	});
	chooser.set_preset_file(if whole {
		"schedule.toml"
	} else {
		"packsquash.toml"
	});
	chooser.show();

	let path = chooser.filename();

	if path.as_os_str().is_empty() {
		return;
	}

	let text = if whole {
		schedule_text(ui)
	} else {
		current_text(ui)
	};

	note(ui, &format!("save to {}", path.display()));

	match fs::write(&path, text) {
		Ok(()) => message(ui, "Saved", GOOD),
		Err(error) => message(ui, &format!("Could not save it: {error}"), BAD)
	}
}

/// Opens the window and waits until it is closed. Returns nothing if the person chose to go on
/// in the terminal.
pub fn run(options_file: Option<&str>) -> Option<i32> {
	// The terminal behind the window shows the output of PackSquash with its colors. The old
	// Windows console needs to be told to understand them
	#[cfg(windows)]
	if let Ok(mut console) = winapi_util::console::Console::stdout() {
		let _ = console.set_virtual_terminal_processing(true);
	}

	let app = app::App::default().with_scheme(app::Scheme::Base);

	app::background(0, 0, 0);
	app::background2(22, 22, 22);
	app::foreground(232, 232, 232);
	app::set_selection_color(77, 163, 255);
	app::set_visible_focus(false);
	app::set_font_size(13);

	#[cfg(windows)]
	{
		Font::set_font(Font::Helvetica, "Segoe UI");
		Font::set_font(Font::HelveticaBold, "Segoe UI");
		Font::set_font(Font::Courier, "Consolas");
	}

	let mut window = Window::default()
		.with_size(1120, 740)
		.with_label(&format!("PackSquash-uv12 {}", env!("CARGO_PKG_VERSION")));

	window.set_color(BLACK);
	window.size_range(1100, 620, 0, 0);

	let mut side = Frame::new(0, 0, SIDE, 740, None);

	side.set_frame(FrameType::FlatBox);
	side.set_color(PANEL);

	let mut brand = label_bold(22, 22, SIDE - 30, 28, "PackSquash-uv12", 18, TEXT);

	brand.set_label_color(ACCENT);
	label(22, 52, SIDE - 30, 16, env!("CARGO_PKG_VERSION"), 12, MUTED);

	let mut nav = Vec::new();

	for (index, name) in TABS.iter().chain(&["Settings file"]).enumerate() {
		let gap = if index >= TABS.len() { 14 } else { 0 };
		let mut button = Button::new(0, 100 + index as i32 * 42 + gap, SIDE, 38, None);

		button.set_label(&format!("   {name}"));
		button.set_align(Align::Left | Align::Inside);
		button.set_frame(FrameType::FlatBox);
		button.set_down_frame(FrameType::FlatBox);
		button.set_label_size(14);
		button.clear_visible_focus();
		nav.push(button);
	}

	let mut title = label_bold(SIDE + PAD, HEAD_PLAIN - 50, 400, 32, "", 22, TEXT);
	let mut badge = label(0, HEAD_PLAIN - 42, 360, 20, "", 12, WARNING);

	badge.set_align(Align::Inside | Align::Right | Align::Top);
	title.set_label_font(Font::HelveticaBold);

	let mut scroll = Scroll::new(SIDE, HEAD_PLAIN, 910, 600, None);

	scroll.set_frame(FrameType::FlatBox);
	scroll.set_color(BLACK);
	scroll.set_type(ScrollType::Vertical);
	style_scrollbar(&mut scroll);
	scroll.end();

	let all = toggle(SIDE + PAD, HEAD_PLAIN + 4, false);
	let all_label = label(
		SIDE + PAD + 54,
		HEAD_PLAIN + 6,
		400,
		18,
		"Write every option, not only the changed ones",
		13,
		TEXT
	);
	let mut position = label(SIDE + PAD + 700, HEAD_PLAIN + 6, 120, 18, "", 12, MUTED);

	position.set_align(Align::Inside | Align::Right | Align::Top);

	let warnings = label(SIDE + PAD, HEAD_PLAIN + 40, 600, 16, "", 12, WARNING);
	let mut toml = TextEditor::new(SIDE + PAD, HEAD_PLAIN + 80, 800, 400, None);

	style_display(&mut toml, Font::Courier);
	toml.set_cursor_color(TEXT);
	// A thin line, like the caret of Notepad, and it blinks (see `tick`)
	toml.set_cursor_style(Cursor::Simple);
	toml.show_cursor(true);

	let mut bar = Frame::new(SIDE, 740 - BAR, 910, BAR, None);

	bar.set_frame(FrameType::FlatBox);
	bar.set_color(PANEL);

	let run_button = flat(0, 0, 90, 30, "Run", ACCENT, BLACK);
	let mut stop_button = flat(0, 0, 76, 30, "Stop", FIELD, TEXT);

	stop_button.deactivate();

	let buttons = vec![
		flat(0, 0, 78, 30, "Open", FIELD, TEXT),
		flat(0, 0, 78, 30, "Save", FIELD, TEXT),
		flat(0, 0, 78, 30, "Copy", FIELD, TEXT),
		flat(0, 0, 78, 30, "Reset", FIELD, TEXT),
		flat(0, 0, 100, 30, "Use CLI", FIELD, TEXT),
	];
	let mut pause = flat(0, 0, 76, 30, "Pause", FIELD, TEXT);
	pause.deactivate();
	let mut schedule_button = flat(0, 0, SCHED_W, SCHED_H, "Schedule", ACCENT, BLACK);
	schedule_button.set_label_size(22);
	let tab_buttons: Vec<Button> = (0..MAX_PARTS)
		.map(|_| {
			let mut button = Button::new(0, 0, 104, 32, None);
			button.set_frame(FrameType::FlatBox);
			button.set_down_frame(FrameType::FlatBox);
			button.set_label_size(13);
			button.clear_visible_focus();
			button.hide();
			button
		})
		.collect();
	let mut plus = flat(0, 0, 36, 32, "+", FIELD, TEXT);
	plus.set_label_size(16);
	let mut parallel_label = label(0, 0, 66, 18, "Parallel", 12, MUTED);
	let mut parallel_minus = flat(0, 0, 22, 22, "-", FIELD, TEXT);
	let mut parallel_value = label(0, 0, 26, 18, "0", 13, TEXT);
	let mut parallel_plus = flat(0, 0, 22, 22, "+", FIELD, TEXT);
	let sched_buttons = vec![
		flat(0, 0, 72, 30, "Stop part", FIELD, TEXT),
		flat(0, 0, 96, 30, "Stop schedule", FIELD, TEXT),
		flat(0, 0, 84, 30, "Delete part", FIELD, TEXT),
	];
	plus.hide();
	parallel_label.hide();
	parallel_minus.hide();
	parallel_value.hide();
	parallel_plus.hide();
	for button in &sched_buttons {
		button.clone().hide();
	}
	let mut status = label(0, 0, 200, 20, "", 12, MUTED);

	status.set_align(Align::Inside | Align::Left | Align::Top);

	let mut corner = Frame::new(1119, 739, 1, 1, None);

	corner.hide();
	window.resizable(&corner);
	window.end();

	let ui = Rc::new(Ui {
		model: RefCell::new(Model::default()),
		page: Cell::new(0),
		width: Cell::new(0),
		window: window.clone(),
		nav,
		title,
		badge,
		status,
		status_id: Cell::new(0),
		scroll,
		all,
		all_label,
		warnings,
		toml,
		filling: Cell::new(false),
		edited: Cell::new(false),
		note: RefCell::new((String::new(), false)),
		valid: Cell::new(None),
		caret: Cell::new((0, true)),
		position,
		last_position: Cell::new((0, 0)),
		events: RefCell::new(Vec::new()),
		started: Instant::now(),
		run: run_button,
		stop: stop_button,
		buttons,
		state: Shared::default(),
		was_running: Cell::new(false),
		use_cli: Cell::new(false),
		test: Cell::new(None),
		plan: RefCell::new(Plan::default()),
		optifine_widgets: RefCell::new(Vec::new()),
		pause,
		pausing: Cell::new(false),
		paused_shown: Cell::new(false),
		schedule_button,
		tab_buttons,
		plus,
		parallel_label,
		parallel_minus,
		parallel_value,
		parallel_plus,
		sched_buttons
	});

	if let Some(mut buffer) = ui.toml.buffer() {
		let (edit_ui, edit_buffer) = (ui.clone(), buffer.clone());

		buffer.add_modify_callback(move |_, inserted, deleted, _, _| {
			if !edit_ui.filling.get() && (inserted > 0 || deleted > 0) {
				edit_ui.caret.set((0, true));
				apply_text(&edit_ui, &edit_buffer.text());
			}
		});
	}

	{
		let mut editor = ui.toml.clone();

		// The menu of the right button, with what the one of Notepad has
		editor.handle(|editor, event| {
			// Ctrl+Backspace and Ctrl+Delete remove a word, as in Notepad
			if event == Event::KeyDown && app::is_event_ctrl() {
				let forward = match app::event_key() {
					Key::BackSpace => false,
					Key::Delete => true,
					_ => return false
				};

				if let Some(mut buffer) = editor.buffer() {
					if buffer.selected() {
						buffer.remove_selection();
					} else {
						let at = editor.insert_position();
						let before = buffer.text_range(0, at).unwrap_or_default();
						let after = buffer.text_range(at, buffer.length()).unwrap_or_default();
						let length = word_length(&before, &after, forward) as i32;
						let (start, end) = if forward {
							(at, at + length)
						} else {
							(at - length, at)
						};

						buffer.remove(start, end);
						editor.set_insert_position(start);
					}
				}

				return true;
			}

			if event != Event::Push || app::event_mouse_button() != app::MouseButton::Right {
				return false;
			}

			let Some(mut buffer) = editor.buffer() else {
				return false;
			};
			let menu = MenuItem::new(&["Undo", "Cut", "Copy", "Paste", "Delete", "Select All"]);
			let selection = buffer.selection_text();

			match menu
				.popup(app::event_x(), app::event_y())
				.and_then(|item| item.label())
				.as_deref()
			{
				Some("Undo") => {
					let _ = buffer.undo();
				}
				Some("Cut") if !selection.is_empty() => {
					app::copy(&selection);
					buffer.remove_selection();
				}
				Some("Copy") if !selection.is_empty() => app::copy(&selection),
				Some("Paste") => app::paste_text(editor),
				Some("Delete") => buffer.remove_selection(),
				Some("Select All") => {
					let end = buffer.length();

					buffer.select(0, end);
				}
				_ => ()
			}

			true
		});
	}

	for (index, button) in ui.nav.iter().enumerate() {
		let mut button = button.clone();
		let ui = ui.clone();

		button.set_callback(move |_| go(&ui, index));
	}

	{
		let (mut run_button, mut stop_button) = (ui.run.clone(), ui.stop.clone());
		let (run_ui, stop_ui) = (ui.clone(), ui.clone());

		run_button.set_callback(move |_| run_now(&run_ui));
		stop_button.set_callback(move |_| stop_now(&stop_ui));
	}

	{
		let (mut open, mut save, mut copy, mut reset, mut cli) = (
			ui.buttons[0].clone(),
			ui.buttons[1].clone(),
			ui.buttons[2].clone(),
			ui.buttons[3].clone(),
			ui.buttons[4].clone()
		);
		let (open_ui, save_ui, copy_ui, reset_ui, cli_ui) =
			(ui.clone(), ui.clone(), ui.clone(), ui.clone(), ui.clone());

		open.set_callback(move |_| open_file(&open_ui));
		save.set_callback(move |_| save_file(&save_ui));
		copy.set_callback(move |_| {
			app::copy(&current_text(&copy_ui));
			message(&copy_ui, "Copied", GOOD);
			note(&copy_ui, "Copy pressed");
		});
		reset.set_callback(move |_| {
			*reset_ui.model.borrow_mut() = Model::default();
			go(&reset_ui, reset_ui.page.get());
			changed(&reset_ui);
			message(&reset_ui, "Reset", MUTED);
			note(&reset_ui, "Reset pressed");
		});
		cli.set_callback(move |_| {
			if cli_ui.was_running.get() || cli_ui.plan.borrow().run.is_some() {
				message(&cli_ui, "Stop PackSquash first", WARNING);
			} else {
				note(&cli_ui, "Use CLI pressed");
				cli_ui.use_cli.set(true);
				cli_ui.window.clone().hide();
			}
		});
	}

	{
		let mut buttons = vec![ui.schedule_button.clone(), ui.plus.clone()];
		for button in &mut buttons {
			let add_ui = ui.clone();
			button.set_callback(move |_| {
				if lock(&add_ui.state).running {
					message(&add_ui, "Stop PackSquash first", WARNING);
				} else {
					add_part(&add_ui);
				}
			});
		}
		for (index, button) in ui.tab_buttons.iter().enumerate() {
			let (mut button, tab_ui) = (button.clone(), ui.clone());
			button.set_callback(move |_| switch(&tab_ui, index));
		}
		let (mut pause, pause_ui) = (ui.pause.clone(), ui.clone());
		pause.set_callback(move |_| toggle_pause(&pause_ui));
		let actions: [fn(&Rc<Ui>); 3] = [stop_part, stop_schedule, delete_part];
		for (button, action) in ui.sched_buttons.iter().zip(actions) {
			let (mut button, action_ui) = (button.clone(), ui.clone());
			button.set_callback(move |_| action(&action_ui));
		}
		let (mut minus, mut more) = (ui.parallel_minus.clone(), ui.parallel_plus.clone());
		let (minus_ui, more_ui) = (ui.clone(), ui.clone());
		minus.set_callback(move |_| set_parallel(&minus_ui, false));
		more.set_callback(move |_| set_parallel(&more_ui, true));
	}
	{
		let mut all = ui.all.clone();
		let all_ui = ui.clone();

		all.set_callback(move |_| fill_text(&all_ui));
	}

	{
		let mut window = window.clone();
		let close_ui = ui.clone();
		let resize_ui = ui.clone();

		window.set_callback(move |window| {
			if app::event() == Event::Close {
				stop_now(&close_ui);
				window.hide();
			}
		});
		window.resize_callback(move |_, _, _, w, _| {
			refresh(&resize_ui);

			if resize_ui.page.get() < TABS.len() && (w - resize_ui.width.get()).abs() > 8 {
				build_rows(&resize_ui);
			}
		});
	}

	if let Some(path) = options_file {
		load(&ui, path);
	}

	note(&ui, "window opened");
	layout(&ui);
	go(&ui, 0);
	show_badge(&ui);
	refresh(&ui);

	let mut window = window;

	window.show();
	window.set_cursor(fltk::enums::Cursor::Default);

	let tick_ui = ui.clone();

	app::add_timeout3(0.1, move |handle| {
		tick(&tick_ui);
		app::repeat_timeout3(0.1, handle);
	});

	if env::var_os("PACKSQUASH_GUI_TEST").is_some() {
		let test_ui = ui.clone();

		app::add_timeout3(0.5, move |_| run_now(&test_ui));
	}

	app.run().ok()?;

	if let Some(code) = ui.test.get() {
		return Some(code);
	}

	(!ui.use_cli.get()).then_some(0)
}
