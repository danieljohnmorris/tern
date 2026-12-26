//! The thinking-effort ring: `off` and `auto` stay distinct, and thinking
//! sliders keep `off` at the empty start even when omp lists `auto` first.

use serde_json::json;
use stencil_ui::NodeId;

use crate::support::Pane;

/// The effort glyph `id`, drawn.
fn glyph(pane: &Pane, id: &str) -> NodeId {
	pane.el(id).unwrap_or_else(|| panic!("effort glyph {id}"))
}

/// A descendant of `el` with class `class`.
fn part(pane: &Pane, el: NodeId, class: &str) -> NodeId {
	let ui = &pane.app.ui;
	let mut stack = ui.children(el).to_vec();
	while let Some(n) = stack.pop() {
		if ui.has_class(n, class) {
			return n;
		}
		stack.extend(ui.children(n).iter().copied());
	}
	panic!("no .{class} under the glyph");
}

fn shown(pane: &Pane, el: NodeId) -> bool {
	!pane.app.ui.has_class(el, "sf-hidden")
}

fn attr(pane: &Pane, el: NodeId, name: &str) -> Option<String> {
	pane
		.app
		.ui
		.attr(el, name)
		.and_then(|v| v.text())
		.map(|v| v.into_owned())
}

#[test]
fn off_and_auto_draw_distinct_unfilled_rings() {
	let mut pane = Pane::new();
	pane.frame(json!([
		["add", "main", "s1", null, {"id": "main", "k": "col", "c": [
			{"id": "off", "k": "effort", "p": {"level": "off"}},
			{"id": "auto", "k": "effort", "p": {"level": "auto"}},
			{"id": "min", "k": "effort", "p": {"level": "minimal"}}
		]}]
	]));
	pane.sync();

	let off = glyph(&pane, "off");
	assert_eq!(attr(&pane, off, "data-level").as_deref(), Some("off"));
	assert_eq!(attr(&pane, off, "aria-valuenow").as_deref(), Some("0"));
	assert!(!pane.app.ui.has_class(off, "unknown"));
	assert!(shown(&pane, part(&pane, off, "slash")), "off slashes the empty ring");
	assert!(!shown(&pane, part(&pane, off, "pip")));
	assert!(!shown(&pane, part(&pane, off, "arc")));

	let auto = glyph(&pane, "auto");
	assert_eq!(attr(&pane, auto, "data-level").as_deref(), Some("auto"));
	assert_eq!(attr(&pane, auto, "aria-valuenow").as_deref(), Some("0"));
	assert!(pane.app.ui.has_class(auto, "unknown"));
	assert!(!shown(&pane, part(&pane, auto, "slash")));
	assert!(shown(&pane, part(&pane, auto, "pip")), "auto marks the dashed ring");
	assert!(!shown(&pane, part(&pane, auto, "arc")));

	let min = glyph(&pane, "min");
	assert!(!shown(&pane, part(&pane, min, "slash")));
	assert!(!shown(&pane, part(&pane, min, "pip")));
	assert!(shown(&pane, part(&pane, min, "arc")));
}

#[test]
fn a_thinking_slider_puts_off_at_zero_when_omp_lists_auto_first() {
	let mut pane = Pane::new();
	pane.frame(json!([
		["add", "layer", "s1", null, {"id": "layer", "k": "col"}],
		["add", "pk", "layer", null, {"id": "pk", "k": "picker", "p": {
			"title": "Models",
			"items": [{"id": "demo/demo", "label": "demo"}],
			"level": {
				"label": "Thinking",
				"steps": [
					{"id": "auto", "label": "Auto"},
					{"id": "off", "label": "Off"},
					{"id": "minimal", "label": "Min"},
					{"id": "low", "label": "Low"},
					{"id": "medium", "label": "Med"},
					{"id": "high", "label": "High"},
					{"id": "xhigh", "label": "XHigh"}
				],
				"value": "off"
			}
		}}]
	]));
	pane.sync();
	pane.sync();

	let ui = &pane.app.ui;
	let level = ui
		.query_all(".pk-level")
		.expect("selector")
		.into_iter()
		.find(|&n| ui.is_attached(n) && !ui.has_class(n, "sf-hidden"))
		.expect("thinking slider");
	assert_eq!(attr(&pane, level, "data-heat").as_deref(), Some("0"), "off stays heat 0");
	let track = part(&pane, level, "pk-lv-track");
	assert_eq!(attr(&pane, track, "aria-valuenow").as_deref(), Some("0"), "off is the first step");
	assert_eq!(attr(&pane, track, "aria-valuetext").as_deref(), Some("Off"));
	let ring = part(&pane, level, "sf-effort");
	assert_eq!(attr(&pane, ring, "data-level").as_deref(), Some("off"));
	assert!(shown(&pane, part(&pane, ring, "slash")));
	assert!(!shown(&pane, part(&pane, ring, "pip")));

	pane.frame(json!([["set", "pk", {"level": {
		"label": "Thinking",
		"steps": [
			{"id": "auto", "label": "Auto"},
			{"id": "off", "label": "Off"},
			{"id": "minimal", "label": "Min"},
			{"id": "low", "label": "Low"},
			{"id": "medium", "label": "Med"},
			{"id": "high", "label": "High"},
			{"id": "xhigh", "label": "XHigh"}
		],
		"value": "auto"
	}}]]));
	pane.sync();
	let ui = &pane.app.ui;
	let level = ui
		.query_all(".pk-level")
		.expect("selector")
		.into_iter()
		.find(|&n| ui.is_attached(n) && !ui.has_class(n, "sf-hidden"))
		.expect("thinking slider");
	assert_eq!(attr(&pane, level, "data-heat").as_deref(), Some("0"), "auto stays heat 0");
	let track = part(&pane, level, "pk-lv-track");
	assert_eq!(attr(&pane, track, "aria-valuenow").as_deref(), Some("1"), "auto sits beside off");
	assert_eq!(attr(&pane, track, "aria-valuetext").as_deref(), Some("Auto"));
	let ring = part(&pane, level, "sf-effort");
	assert_eq!(attr(&pane, ring, "data-level").as_deref(), Some("auto"));
	assert!(ui.has_class(ring, "unknown"));
	assert!(!shown(&pane, part(&pane, ring, "slash")));
	assert!(shown(&pane, part(&pane, ring, "pip")));
}

#[test]
fn a_thinking_slider_without_auto_still_starts_at_off() {
	let mut pane = Pane::new();
	pane.frame(json!([
		["add", "layer", "s1", null, {"id": "layer", "k": "col"}],
		["add", "pk", "layer", null, {"id": "pk", "k": "picker", "p": {
			"title": "Models",
			"items": [{"id": "demo/demo", "label": "demo"}],
			"level": {
				"label": "Thinking",
				"steps": [
					{"id": "off", "label": "Off"},
					{"id": "high", "label": "High"}
				],
				"value": "off"
			}
		}}]
	]));
	pane.sync();
	pane.sync();
	let ui = &pane.app.ui;
	let track = ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(attr(&pane, track, "aria-valuenow").as_deref(), Some("0"));
	let level = ui.query_all(".pk-level").expect("selector")[0];
	assert_eq!(attr(&pane, level, "data-heat").as_deref(), Some("0"));
}

#[test]
fn a_missing_thinking_value_keeps_the_previous_step_instead_of_off() {
	let mut pane = Pane::new();
	let steps = json!([
		{"id": "auto", "label": "Auto"},
		{"id": "off", "label": "Off"},
		{"id": "minimal", "label": "Min"},
		{"id": "low", "label": "Low"},
		{"id": "medium", "label": "Med"},
		{"id": "high", "label": "High"},
		{"id": "xhigh", "label": "XHigh"}
	]);
	pane.frame(json!([
		["add", "layer", "s1", null, {"id": "layer", "k": "col"}],
		["add", "pk", "layer", null, {"id": "pk", "k": "picker", "p": {
			"title": "Models",
			"items": [{"id": "demo/demo", "label": "demo"}],
			"level": {"label": "Thinking", "steps": steps, "value": "medium"}
		}}]
	]));
	pane.sync();
	pane.sync();
	let track = pane.app.ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(attr(&pane, track, "aria-valuetext").as_deref(), Some("Med"));

	pane.frame(json!([["set", "pk", {"level": {
		"label": "Thinking",
		"steps": [
			{"id": "auto", "label": "Auto"},
			{"id": "off", "label": "Off"},
			{"id": "minimal", "label": "Min"},
			{"id": "low", "label": "Low"},
			{"id": "medium", "label": "Med"},
			{"id": "high", "label": "High"},
			{"id": "xhigh", "label": "XHigh"}
		],
		"value": "not-a-level"
	}}]]));
	pane.sync();
	let track = pane.app.ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(
		attr(&pane, track, "aria-valuetext").as_deref(),
		Some("Med"),
		"an unknown value keeps Medium rather than falling back to Off"
	);
}

#[test]
fn an_unknown_thinking_value_on_first_draw_does_not_select_off() {
	let mut pane = Pane::new();
	pane.frame(json!([
		["add", "layer", "s1", null, {"id": "layer", "k": "col"}],
		["add", "pk", "layer", null, {"id": "pk", "k": "picker", "p": {
			"title": "Models",
			"items": [{"id": "demo/demo", "label": "demo"}],
			"level": {
				"label": "Thinking",
				"steps": [
					{"id": "auto", "label": "Auto"},
					{"id": "off", "label": "Off"},
					{"id": "minimal", "label": "Min"},
					{"id": "low", "label": "Low"},
					{"id": "medium", "label": "Med"},
					{"id": "high", "label": "High"}
				],
				"value": "not-a-level"
			}
		}}]
	]));
	pane.sync();
	pane.sync();
	let track = pane.app.ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(
		attr(&pane, track, "aria-valuetext").as_deref(),
		Some("Auto"),
		"an unknown value on the first draw does not claim the program is Off"
	);
}

#[test]
fn a_hidden_thinking_level_keeps_its_step_by_id() {
	let mut pane = Pane::new();
	let steps = json!([
		{"id": "auto", "label": "Auto"},
		{"id": "off", "label": "Off"},
		{"id": "minimal", "label": "Min"},
		{"id": "low", "label": "Low"},
		{"id": "medium", "label": "Med"},
		{"id": "high", "label": "High"}
	]);
	pane.frame(json!([
		["add", "layer", "s1", null, {"id": "layer", "k": "col"}],
		["add", "pk", "layer", null, {"id": "pk", "k": "picker", "p": {
			"title": "Models",
			"items": [{"id": "demo/demo", "label": "demo"}],
			"level": {"label": "Thinking", "steps": steps, "value": "medium"}
		}}]
	]));
	pane.sync();
	pane.sync();
	let track = pane.app.ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(attr(&pane, track, "aria-valuetext").as_deref(), Some("Med"));

	// Hide the level for a frame: the steps clear, the kept id must survive.
	pane.frame(
		json!([["set", "pk", {"level": {"label": "Thinking", "steps": [], "value": "medium"}}]]),
	);
	pane.sync();
	pane.frame(json!([["set", "pk", {"level": {
		"label": "Thinking",
		"steps": [
			{"id": "auto", "label": "Auto"},
			{"id": "off", "label": "Off"},
			{"id": "minimal", "label": "Min"},
			{"id": "low", "label": "Low"},
			{"id": "medium", "label": "Med"},
			{"id": "high", "label": "High"}
		],
		"value": "not-a-level"
	}}]]));
	pane.sync();
	let track = pane.app.ui.query_all(".pk-lv-track").expect("selector")[0];
	assert_eq!(
		attr(&pane, track, "aria-valuetext").as_deref(),
		Some("Med"),
		"a hide/show cycle keeps Medium rather than clamping onto another step"
	);
}
