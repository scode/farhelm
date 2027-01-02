//! The prompt strip as a user sees it (R-QHC43, R-P2FZ3). The agent, settings and context share the editor's top edge.
//! The elbow ties them to the draft, which has a block caret.
//!
//! What fits where is a matter of text widths, so the tests of the layout use the real text system. They read a frame
//! back as [`Drawn`], the parts that keep their place as readings change. The context tests check what was
//! painted in the space between them. The choice of key hint and the pane above the strip are tested in `tests.rs`.

use farhelm_proto::direct_agent::{
    CompactOperation, CompactStatus, ContextSource, ContextUsage, QuestionRequest, SelectionPhase,
    UnverifiedSelection,
};
use gpui::{Bounds, Pixels, ScaledPixels};

use super::super::view::prompt_strip::{
    ELBOW_ID, HINT_ID, PICK_ID, QUEUED_ID, RIBBON_ID, setting_id,
};
use super::super::view::question_dock::{DOCK_ID, IDLE_AFTER};
use super::*;
use crate::launcher::view_tests::with_real_text_system;
use crate::session_list::tests::{texts_within, within};
use crate::terminal::TextSize;
use crate::theme;

/// The strip's words for each setting, in the order it shows them.
const LABELS: [&str; 3] = ["Model", "Effort", "Permissions"];

const AGENT: &str = "prompt-agent";
const MARK: &str = "prompt-agent-mark";
const CONTEXT: &str = "direct-agent-context";
const GAUGE: &str = "direct-agent-context-gauge";
const EXACT: &str = "Context · 442,500 of 1,048,576 tokens";

/// The transcript keeps its notice. Check just the strip, including names and values that may never be painted.
/// These fixtures have no setting or command of their own ending in `exp` or a separator.
#[track_caller]
pub(super) fn assert_unmarked(nodes: &[gpui::DriverNode]) {
    for node in within(nodes, STATUS_ID) {
        for words in node
            .texts
            .iter()
            .map(|line| &line.text)
            .chain(&node.label)
            .chain(&node.value)
        {
            let last = words.split_whitespace().next_back();
            assert!(!matches!(last, Some("exp" | "·")), "{words:?}");
        }
    }
}

/// The mockup's reading has a fractional percentage. Only the exact counts tell it apart from other readings at 42%.
fn sample() -> SessionMeta {
    SessionMeta {
        context: ContextUsage::new(442_500, 1_048_576),
        ..SessionMeta::default()
    }
}

/// Use the same pair for estimates and ordinary reports so a change in source alone is observable.
fn reading(used: u64, size: u64, source: ContextSource) -> SessionMeta {
    let mut usage = ContextUsage::new(used, size).expect("valid reading");
    usage.source = source;
    SessionMeta {
        context: Some(usage),
        ..SessionMeta::default()
    }
}

/// One setting as shown: its painted label, its painted value and the name assistive technology gets for the pair.
pub(super) type Pair = (String, String, String);

/// What [`Harness::settings_shown`] gives for a setting whose value is drawn whole.
pub(super) fn pair(label: &str, value: &str) -> Pair {
    (label.into(), value.into(), format!("{label}: {value}"))
}

/// A painted value without the direction isolates around host text, which draw as nothing (R-V21EK).
fn plain(text: &str) -> String {
    text.replace(['\u{2066}', '\u{2069}'], "")
}

/// Settings with these names for the model, the effort and the permission mode. The agent doesn't report a `None`.
/// Their IDs are `m`, `e` and `p`.
pub(crate) fn reported([model, effort, mode]: [Option<&str>; 3]) -> SessionMeta {
    let chosen = [
        ("m", ConfigCategory::Model, model),
        ("e", ConfigCategory::Effort, effort),
    ];
    SessionMeta {
        modes: mode
            .into_iter()
            .map(|name| ModeInfo {
                id: "p".into(),
                name: name.into(),
                description: None,
            })
            .collect(),
        current_mode: mode.map(|_| "p".into()),
        config_options: chosen
            .into_iter()
            .filter_map(|(id, category, name)| Some(option(id, category, id, &[(id, name?)])))
            .collect(),
        ..SessionMeta::default()
    }
}

/// A connected, idle agent that reports these settings.
fn showing<'a>(cx: &'a mut TestAppContext, settings: [&str; 3]) -> Harness<'a> {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        reported(settings.map(Some)),
    ));
    h
}

/// A setting's place on the strip.
#[derive(Clone, Debug, PartialEq)]
struct Placed {
    pair: Bounds<Pixels>,
    label: Bounds<Pixels>,
    value: Bounds<Pixels>,
    /// The value is drawn with an ellipsis.
    cut: bool,
}

/// The name and its mark move separately. Record the actual text as well as its box to catch a
/// shortened name that stayed shortened after the pane grew again.
#[derive(Clone, Debug, PartialEq)]
struct Identity {
    segment: Bounds<Pixels>,
    name: String,
    words: Bounds<Pixels>,
    mark: Option<Bounds<Pixels>>,
}

/// Where a frame drew the strip and what is on it.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    pane: Bounds<Pixels>,
    strip: Bounds<Pixels>,
    ribbon: Option<Bounds<Pixels>>,
    agent: Option<Identity>,
    /// The key hint can be truncated. A reading must leave even a partial hint alone.
    hint: Option<(Bounds<Pixels>, Vec<String>)>,
    settings: Vec<Placed>,
    queued: Option<Bounds<Pixels>>,
}

impl Drawn {
    /// Whether the labels are above their values. Panics if only some are.
    #[track_caller]
    fn stacked(&self) -> bool {
        let above = |placed: &Placed| placed.label.bottom() <= placed.value.top() + px(1.);
        let stacked = self.settings.iter().all(above);
        assert!(stacked || !self.settings.iter().any(above), "{self:?}");
        stacked
    }

    /// Check that nothing on the strip leaves it, meets its neighbor or is cut without need.
    #[track_caller]
    fn check(&self, case: &str) {
        let (strip, pane) = (self.strip, self.pane);
        assert_eq!(
            (strip.left(), strip.right()),
            (pane.left(), pane.right()),
            "{case}"
        );
        assert!(strip.bottom() <= pane.bottom(), "{case}: {self:?}");
        // Painted words are on whole device pixels, so allow each edge one.
        let inside = |inner: Bounds<Pixels>, outer: Bounds<Pixels>| {
            inner.left() >= outer.left() - px(1.)
                && inner.right() <= outer.right() + px(1.)
                && inner.top() >= outer.top() - px(1.)
                && inner.bottom() <= outer.bottom() + px(1.)
        };
        let mut from = strip.left();
        if let Some(agent) = &self.agent {
            assert!(inside(agent.segment, strip), "{case}: {self:?}");
            assert!(inside(agent.words, agent.segment), "{case}: {self:?}");
            if let Some(mark) = agent.mark {
                assert!(inside(mark, agent.segment), "{case}: {self:?}");
                assert!(!agent.name.ends_with('…'), "{case}: {self:?}");
                assert!(
                    mark.left() >= agent.words.right() - px(1.)
                        || mark.bottom() <= agent.words.top() + px(1.),
                    "{case}: {self:?}"
                );
            }
            from = agent.segment.right();
        }
        if let Some((hint, _)) = &self.hint {
            assert!(hint.left() >= from, "{case}: {self:?}");
        }
        for placed in &self.settings {
            assert!(placed.pair.left() >= from, "{case}: {self:?}");
            from = placed.pair.right();
            for words in [placed.label, placed.value] {
                assert!(inside(words, placed.pair), "{case}: {self:?}");
                assert!(inside(words, strip), "{case}: {self:?}");
            }
        }
        if let Some(queued) = self.queued {
            assert!(queued.left() > from, "{case}: {self:?}");
            assert!(inside(queued, strip), "{case}: {self:?}");
        }
        if self.settings.iter().any(|placed| placed.cut) {
            assert!(self.stacked(), "{case}: cut before stacking: {self:?}");
            let end = self
                .queued
                .map_or(self.right_edge(), |queued| queued.left());
            // The least rule, the spacing before the far end, and what rounding each value down leaves.
            assert!(
                end - from <= px(6. + 6. + 5.),
                "{case}: cut with room to spare: {self:?}"
            );
        }
    }

    /// The strip has the pane's 8 px inset on each side. A vacant slot after the last item would leave more.
    fn right_edge(&self) -> Pixels {
        self.strip.right() - px(8.)
    }
}

impl Harness<'_> {
    /// In a wide pane without a picked command, the agent should be drawn once and spoken once.
    /// A second label on the decorative mark or painted name would repeat it to a screen reader.
    #[track_caller]
    fn check_agent(&mut self, name: &str) {
        let nodes = test_support::frame(self.cx);
        let spoken: Vec<_> = within(&nodes, STATUS_ID)
            .into_iter()
            .filter_map(test_support::spoken)
            .filter(|words| words.contains(name))
            .collect();
        assert_eq!(spoken, [name]);
        let shown = texts_within(&nodes, AGENT);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].text.as_ref(), name);
    }

    /// The driver record omits descriptions, so look at the actual accessibility tree. In a narrow pane
    /// this can be the only place a user can still read the qualifier.
    fn strip_description(&mut self) -> Option<String> {
        test_support::redraw(self.cx);
        test_support::accessibility_tree(self.cx)
            .into_iter()
            .find(|node| node["element_id"] == STATUS_ID)
            .and_then(|node| node["aria"]["description"].as_str().map(str::to_owned))
    }

    /// The settings a fresh frame shows, from left to right.
    pub(super) fn settings_shown(&mut self) -> Vec<Pair> {
        let nodes = test_support::frame(self.cx);
        let mut pairs: Vec<_> = LABELS
            .iter()
            .filter_map(|label| {
                let id = setting_id(label);
                let node = nodes
                    .iter()
                    .find(|node| node.element_id.as_ref() == Some(&id))?;
                let texts = texts_within(&nodes, &id);
                let [label, value] = &texts[..] else {
                    panic!("{id} draws its label and its value: {texts:?}");
                };
                // The accessible control includes the timing cue. Only its inner
                // pair is guaranteed to contain exactly two text runs.
                let control = format!("prompt-control-{}", label.text);
                let target = nodes
                    .iter()
                    .find(|n| n.element_id.as_deref() == Some(control.as_str()))
                    .unwrap();
                let name = test_support::spoken(target).unwrap_or_default().to_owned();
                Some((
                    node.bounds.left(),
                    (label.text.to_string(), plain(&value.text), name),
                ))
            })
            .collect();
        pairs.sort_by(|a, b| f32::from(a.0).total_cmp(&f32::from(b.0)));
        pairs.into_iter().map(|(_, pair)| pair).collect()
    }

    /// Whether the elbow a fresh frame draws is lit, or `None` when it draws none.
    pub(super) fn elbow_lit(&mut self) -> Option<bool> {
        test_support::redraw(self.cx);
        let at = self.cx.debug_bounds(ELBOW_ID)?;
        let colors: Vec<_> = self.cx.update(|window, _| {
            let at = at.scale(window.scale_factor());
            test_support::painted_boxes(window)
                .into_iter()
                .filter(|painted| at.contains(&painted.bounds.center()))
                .filter_map(|painted| painted.edges)
                .map(|(color, _)| color)
                .collect()
        });
        let [color] = colors[..] else {
            panic!("one elbow is drawn: {colors:?}");
        };
        Some(color == theme::color(theme::PROMPT_ACCENT))
    }

    /// Check the strip's edge even when there's no context reading to measure. The queue or, with neither
    /// item present, the rule itself must reach the inset. A hidden placeholder would shorten the rule.
    fn strip(&mut self) -> Drawn {
        let nodes = test_support::frame(self.cx);
        let mark = self.cx.debug_bounds(MARK);
        let agent = self.cx.debug_bounds(AGENT).map(|segment| {
            let lines = texts_within(&nodes, AGENT);
            let [line] = lines.as_slice() else {
                panic!("one agent name: {lines:?}");
            };
            assert!(
                line.visible_bounds.size.width >= line.bounds.size.width - px(1.),
                "clipped name: {line:?}"
            );
            let glyphs = within(&nodes, AGENT)
                .into_iter()
                .filter(|node| node.type_name.ends_with("Svg"))
                .count();
            assert_eq!(glyphs, usize::from(mark.is_some()), "{segment:?}");
            Identity {
                segment,
                name: line.text.to_string(),
                words: line.bounds,
                mark,
            }
        });
        assert!(agent.is_some() || mark.is_none(), "mark without a name");
        let settings = LABELS
            .iter()
            .filter_map(|label| {
                let id = setting_id(label);
                nodes
                    .iter()
                    .any(|node| node.element_id.as_ref() == Some(&id))
                    .then(|| {
                        let texts = texts_within(&nodes, &id);
                        assert_eq!(texts.len(), 2, "{texts:?}");
                        assert_eq!(texts[0].text.as_ref(), *label, "a label is never cut");
                        assert!(
                            texts[0].visible_bounds.size.width
                                >= texts[0].bounds.size.width - px(1.),
                            "nor clipped: {texts:?}"
                        );
                        Placed {
                            pair: node_bounds(&nodes, &id),
                            label: texts[0].bounds,
                            value: texts[1].bounds,
                            cut: plain(&texts[1].text).ends_with('…'),
                        }
                    })
            })
            .collect();
        assert_unmarked(&nodes);
        let drawn = Drawn {
            pane: node_bounds(&nodes, VIEW_ID),
            strip: node_bounds(&nodes, STATUS_ID),
            ribbon: self.cx.debug_bounds(RIBBON_ID),
            agent,
            hint: nodes
                .iter()
                .find(|node| node.element_id.as_deref() == Some(HINT_ID))
                .map(|node| {
                    let words = texts_within(&nodes, HINT_ID)
                        .into_iter()
                        .map(|text| text.text.to_string())
                        .collect();
                    (node.bounds, words)
                }),
            settings,
            queued: self.cx.debug_bounds(QUEUED_ID),
        };
        if let Some(queued) = drawn.queued {
            assert_eq!(queued.right(), drawn.right_edge());
        } else if self.cx.debug_bounds(CONTEXT).is_none() {
            let rule = node_bounds(&nodes, "direct-agent-rule");
            assert!(rule.size.width > px(0.));
            assert_eq!(rule.right(), drawn.right_edge());
        }
        drawn
    }

    /// A clipped count could fit the pane even at full size. Check the whole line and its width in the
    /// small control face, allowing a pixel for rounding the layout to the display.
    #[track_caller]
    fn assert_small_queue(&mut self) {
        let line = self.only_line(QUEUED_ID);
        assert_eq!(line.text.as_ref(), "16 queued");
        assert_eq!(line.visible_bounds, line.bounds);
        let run = gpui::TextStyle {
            font_family: crate::assets::UI_FONT.into(),
            font_weight: gpui::FontWeight::MEDIUM,
            ..Default::default()
        }
        .to_run(line.text.len());
        let small = self.cx.update(|window, _| {
            window
                .text_system()
                .shape_line(line.text.clone(), px(11.), &[run], None)
                .width
        });
        assert!(
            (line.bounds.size.width - small).abs() <= px(1.),
            "{line:?} vs {small:?}"
        );
    }

    /// Set the text size, in points.
    pub(super) fn zoom(&mut self, points: u8) {
        self.cx.update(|_, cx| {
            let now = text_size::current(cx).points();
            text_size::step(points as i8 - now as i8, cx);
        });
        self.present();
        assert_eq!(self.read(|view, _| view.text_size()).points(), points);
    }

    /// The block carets a fresh frame draws. Kit's own caret under the block has the same color and is a pixel wide.
    fn blocks(&mut self) -> Vec<Bounds<ScaledPixels>> {
        test_support::redraw(self.cx);
        self.cx.update(|window, _| {
            let accent = theme::color(theme::PROMPT_ACCENT);
            let thin = px(3.).scale(window.scale_factor());
            test_support::painted_boxes(window)
                .into_iter()
                .filter(|painted| painted.bounds.size.width > thin)
                .filter(|painted| {
                    let fill = painted.fill.and_then(|fill| fill.as_solid());
                    fill.is_some_and(|fill| fill.alpha(1.) == accent)
                })
                .map(|painted| painted.bounds)
                .collect()
        })
    }

    /// The agent asks, and the form opens in the editor's place.
    fn open_form(&mut self, request: QuestionRequest) {
        self.choose();
        advance(self.cx, IDLE_AFTER);
        self.send(DirectAgentOutput::QuestionRequested(request));
        self.present();
        assert!(self.has_element(DOCK_ID), "the premise: the form opened");
        advance(self.cx, ASK_GUARD);
    }

    /// Put the open form away. It still waits.
    fn minimize_form(&mut self) {
        let minimize = node_bounds(
            &test_support::frame(self.cx),
            "direct-agent-question-minimize",
        );
        self.click_at(minimize.center());
        assert!(!self.has_element(DOCK_ID), "the premise: it was put away");
    }

    /// Make the surface one that only shows, as it is under the card of an unavailable session, or undo that.
    fn set_inert(&mut self, inert: bool) {
        let view = self.view.clone();
        self.cx
            .update(|_, cx| view.update(cx, |view, cx| view.set_inert(inert, cx)));
        settle(self.cx);
    }

    /// Check that a fresh frame draws the strip once, at the bottom of the pane, with nothing of an editor.
    #[track_caller]
    fn assert_alone(&mut self, case: &str) {
        self.check_agent("Antigravity");
        let shown = [
            pair("Model", "Neon"),
            pair("Effort", "Low"),
            pair("Permissions", "Auto"),
        ];
        assert_eq!(self.settings_shown(), shown, "{case}");
        let nodes = test_support::frame(self.cx);
        let strips = nodes
            .iter()
            .filter(|node| node.element_id.as_deref() == Some(STATUS_ID));
        assert_eq!(strips.count(), 1, "{case}");
        assert_unmarked(&nodes);
        let (pane, strip) = (node_bounds(&nodes, VIEW_ID), node_bounds(&nodes, STATUS_ID));
        assert!(
            strip.bottom() <= pane.bottom() && pane.bottom() - strip.bottom() <= px(4.),
            "{case}: {strip:?} in {pane:?}"
        );
        assert_eq!(self.elbow_lit(), None, "{case}");
        assert!(self.blocks().is_empty(), "{case}");
        assert!(!self.has_element(HINT_ID), "{case}");
    }
}

/// Why: "Default" alone doesn't say which setting is at its default, and a setting Farhelm made up or left over from an
/// earlier run would be worse than none (R-QHC43). A user finds one by its place, so the order never depends on what
/// else there is.
///
/// Spec: for each choice of the model, the effort and the permission mode, the strip shows just the ones the agent
/// reports, in that order, each under its label and in an element of its own whose name says both. With none the
/// agent still leads, beside the key hint unless the surface is inert and has no editor to hint at.
/// Each change comes over the live connection.
#[gpui::test]
fn the_strip_shows_only_what_the_agent_reports(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    let names = ["Gemini 4 Neon", "High", "Default"];
    for chosen in (0..8).chain([0]) {
        let given = std::array::from_fn(|at| (chosen & (1 << at) != 0).then_some(names[at]));
        h.send(DirectAgentOutput::SessionMetaUpdated(reported(given)));
        let expected: Vec<_> = LABELS
            .iter()
            .zip(given)
            .filter_map(|(label, name)| Some(pair(label, name?)))
            .collect();
        assert_eq!(h.settings_shown(), expected);
        h.check_agent("Antigravity");
        assert!(test_support::drawn(h.cx, RIBBON_ID));
        assert_eq!(h.has_element(HINT_ID), chosen == 0, "{given:?}");
        if chosen == 0 {
            h.set_inert(true);
            h.check_agent("Antigravity");
            assert!(!h.has_element(HINT_ID), "inert");
            h.set_inert(false);
            assert!(h.has_element(HINT_ID), "no longer inert");
        }
    }
}

/// The strip follows live metadata through a switch, including refusal and a different reported pair.
/// A missing effort belongs to the selected model. Borrowing the old effort would promise a setting
/// the host never accepted. Keep the draft in place and the reported pair available during work.
/// The agent is known even before settings arrive and stays put through all of these changes.
#[test]
fn the_strip_follows_the_hosts_selection() {
    with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        h.cx.simulate_accessibility_activation();
        h.check_agent("Codex");
        assert!(h.settings_shown().is_empty());
        let mut meta = models_with("a", &[("a", "A"), ("b", "B"), ("c", "C")]);
        meta.mid_turn_behavior = MidTurnBehavior::Steer;
        h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("First line\nSecond line");
        let draft = h.element_bounds(COMPOSER_ID);
        // Starting work moves the whole strip to make room for steering. Compare the
        // identity within the strip so that movement cannot mask a shift inside it.
        let relative = |drawn: Drawn| {
            let mut agent = drawn.agent.expect("the launch identifies Codex");
            agent.segment.origin.y -= drawn.strip.top();
            agent.words.origin.y -= drawn.strip.top();
            if let Some(mark) = &mut agent.mark {
                mark.origin.y -= drawn.strip.top();
            }
            agent
        };
        let identity = relative(h.strip());
        assert!(identity.mark.is_some());
        let check =
            |h: &mut Harness<'_>, model: &str, effort: Option<&str>, status: Option<&str>| {
                h.check_agent("Codex");
                assert_eq!(relative(h.strip()), identity);
                let mut expected = vec![pair("Model", model)];
                expected.extend(effort.map(|value| pair("Effort", value)));
                expected.push(pair("Permissions", "Guarded"));
                assert_eq!(h.settings_shown(), expected);
                assert_eq!(h.has_element("direct-agent-selection"), status.is_some());
                if let Some(status) = status {
                    let mark = h.only_line("direct-agent-selection");
                    assert_eq!(mark.text.as_ref(), status);
                    let strip = h.strip();
                    assert!(
                        strip.settings[strip.settings.len() - 2].pair.right() <= mark.bounds.left()
                    );
                    assert!(mark.bounds.right() <= strip.settings.last().unwrap().pair.left());
                    assert!(h.strip_description().unwrap().contains(status));
                }
                assert!(!h.has_element("direct-agent-next-settings"));
            };
        check(&mut h, "A", Some("Low"), None);
        let initial = meta.clone();
        meta.config_options[0].pending = Some("b".into());
        meta.selection_phase = Some(SelectionPhase::NextStart);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        check(&mut h, "B", None, None);
        assert_eq!(
            h.strip_description().as_deref(),
            Some(super::super::slash::PICK_NOTE)
        );
        assert_eq!(h.element_bounds(COMPOSER_ID), draft);
        meta.config_options[1].pending = Some("high".into());
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        check(&mut h, "B", Some("High"), None);
        h.send(turn_one_started());
        check(&mut h, "B", Some("High"), Some("Next turn"));
        assert!(h.has_element("direct-agent-model-timing"));
        assert_eq!(
            h.strip_description().unwrap(),
            format!(
                "Next turn. {} Current model: A. Current effort: Low.",
                super::super::slash::PICK_NOTE
            )
        );
        let busy = h.element_bounds(COMPOSER_ID);
        meta.selection_phase = Some(SelectionPhase::Checking);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        check(&mut h, "B", Some("High"), Some("Checking"));
        assert_eq!(h.element_bounds(COMPOSER_ID), busy);
        h.send(DirectAgentOutput::SessionMetaUpdated(initial.clone()));
        check(&mut h, "A", Some("Low"), None);
        assert_eq!(h.element_bounds(COMPOSER_ID), busy);

        for (id, label, effort, level) in [("b", "B", "high", "High"), ("c", "C", "low", "Low")] {
            h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
            let mut report = initial.clone();
            report.config_options[0].current = id.into();
            report.config_options[1].current = effort.into();
            h.send(DirectAgentOutput::SessionMetaUpdated(report));
            check(&mut h, label, Some(level), None);
            assert_eq!(h.strip_description(), None);
        }

        // An effort-only change keeps the model, even from an older host with no phase.
        meta.config_options[0].pending = None;
        meta.selection_phase = None;
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        check(&mut h, "A", Some("High"), Some("Pending"));
        for option in &mut meta.config_options {
            option.current = "Unknown".into();
            option.pending = None;
            option.choices.clear();
        }
        meta.unverified = Some(UnverifiedSelection {
            model: "b\u{202e}".into(),
            effort: Some("high".into()),
        });
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        check(&mut h, "b<U+202E>", Some("high"), Some("Unconfirmed"));
        meta.config_options[0].pending = Some("c".into());
        meta.selection_phase = Some(SelectionPhase::NextStart);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        check(&mut h, "c", None, Some("Next turn"));
    });
}

/// Two identical drafts can run different commands. Once the menu closes the strip must tell them apart, even when
/// the agent stops listing its command. The pill names the command's owner and the ribbon names the
/// session's agent, even when they differ. At 320 px with large text the strip must still speak both
/// names and the selection qualifier even when the visible strip can't fit all three.
#[test]
fn the_strip_names_the_pick_even_when_the_pill_is_cut() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let meta = SessionMeta {
            commands: vec![command("clear", None)],
            ..SessionMeta::default()
        };
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/clear");
        assert_eq!(h.menu_rows().len(), 2);
        keys(h.cx, "down up");
        let away = test_support::center(h.cx, AFTER_ID);
        h.click_at(away);
        assert!(!h.menu_open());
        assert_eq!(plain(&h.only_line(PICK_ID).text), "Farhelm /clear");
        assert_eq!(h.only_line(AGENT).text.as_ref(), "Antigravity");
        assert!(h.element_bounds(PICK_ID).right() < h.element_bounds(AGENT).left());
        assert_eq!(
            test_support::label(h.cx, STATUS_ID).as_deref(),
            Some("Farhelm /clear, Antigravity")
        );
        h.choose();
        assert!(h.editor_focused());
        keys(h.cx, "ctrl-c");
        assert!(!h.has_element(PICK_ID));
        assert!(h.has_element(HINT_ID));

        h.type_in("/clear");
        assert_eq!(h.menu_rows().len(), 2);
        keys(h.cx, "down");
        assert!(h.menu_open());
        assert!(!h.has_element(PICK_ID));
        keys(h.cx, "tab");
        assert!(
            h.menu_open(),
            "the agent's /clear still has a competing row"
        );
        keys(h.cx, "escape");
        assert!(!h.menu_open());
        assert_eq!(h.read(|view, cx| view.draft(cx)).as_deref(), Some("/clear"));
        let expected = format!("{} /clear", agent_name());
        assert_eq!(plain(&h.only_line(PICK_ID).text), expected);
        let spoken = format!("{expected}, Antigravity");
        assert_eq!(test_support::label(h.cx, STATUS_ID), Some(spoken.clone()));
        assert!(!h.has_element(HINT_ID));

        // Without settings the pill competes with the agent and the count alone.
        h.send(turn_one_started());
        h.send(queue_updated(&["waiting"; 16], 1));
        h.zoom(TextSize::MAX);
        h.pane_width(320.);
        let alone = h.strip();
        assert_eq!(alone.pane.size.width, px(320.));
        assert!(alone.settings.is_empty());
        h.assert_small_queue();
        alone.check("command before settings");
        let agent = alone.agent.expect("a name fits without the settings");
        assert!(h.element_bounds(PICK_ID).right() <= agent.segment.left());
        assert_eq!(test_support::label(h.cx, STATUS_ID), Some(spoken.clone()));

        // The settings now compete with the pick. This update also withdraws the agent's /clear.
        h.send(DirectAgentOutput::SessionMetaUpdated(reported(
            ["Gemini 4 Neon", "High", "Default"].map(Some),
        )));
        let drawn = h.strip();
        assert_eq!(drawn.pane.size.width, px(320.));
        assert_eq!(drawn.settings.len(), 3);
        assert!(drawn.queued.is_some());
        assert!(
            drawn.agent.is_none(),
            "the premise: no room for a prefix: {drawn:?}"
        );
        h.assert_small_queue();
        drawn.check("agent command");
        let pill = h.element_bounds(PICK_ID);
        assert!(pill.left() >= drawn.strip.left() && pill.right() < drawn.settings[0].pair.left());
        let line = h.only_line(PICK_ID);
        assert!(
            line.visible_bounds.size.width > px(0.) && line.text.ends_with('…'),
            "{line:?}"
        );
        assert_eq!(test_support::label(h.cx, STATUS_ID), Some(spoken.clone()));
        // A little more room buys a recognizable prefix before it buys a mark. Omitting the
        // name at every crowded width would still pass the test at the width floor.
        h.pane_width(405.);
        let wider = h.strip();
        wider.check("name before mark");
        let identity = wider.agent.expect("room for part of the name");
        assert!(
            identity.name.starts_with("An") && identity.name.ends_with('…'),
            "{identity:?}"
        );
        assert!(identity.mark.is_none());
        assert_eq!(test_support::label(h.cx, STATUS_ID), Some(spoken.clone()));
        h.pane_width(320.);
        h.cx.simulate_accessibility_activation();
        let mut meta = reported(["Unknown", "Unknown", "Guarded"].map(Some));
        meta.unverified = Some(UnverifiedSelection {
            model: "a-long-model-id".into(),
            effort: Some("high".into()),
        });
        let draft = h.element_bounds(COMPOSER_ID);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        let compact = h.strip();
        assert!(compact.stacked());
        assert_eq!(compact.strip, drawn.strip);
        assert_eq!(compact.settings.len(), 3);
        compact.check("unconfirmed pick");
        h.assert_small_queue();
        assert_eq!(h.element_bounds(COMPOSER_ID), draft);
        assert!(!h.has_element("direct-agent-selection"));
        assert_eq!(test_support::label(h.cx, STATUS_ID), Some(spoken));
        assert_eq!(h.strip_description().unwrap(), "Unconfirmed.");
    });
}

/// A choice belongs to Farhelm even though the agent supplied its name and ID. The strip repeats both in the
/// menu's escaped spelling, since two choices can have the same name and only their IDs tell them apart.
#[test]
fn a_picked_choice_names_farhelm_and_escapes_the_agents_words() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let meta = SessionMeta {
            config_options: vec![option(
                "model",
                ConfigCategory::Model,
                "one",
                &[("one", "Small"), ("p\u{200b}", "Pro\u{202e}")],
            )],
            ..SessionMeta::default()
        };
        h.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/model ");
        assert_eq!(h.menu_rows().len(), 2);
        keys(h.cx, "down");
        let away = test_support::center(h.cx, AFTER_ID);
        h.click_at(away);
        assert!(!h.menu_open());
        let expected = "Farhelm /model Pro<U+202E> (p<U+200B>)";
        assert_eq!(plain(&h.only_line(PICK_ID).text), expected);
        assert_eq!(
            test_support::label(h.cx, STATUS_ID).as_deref(),
            Some("Farhelm /model Pro<U+202E> (p<U+200B>), Antigravity")
        );
    });
}

/// Why: the strip is one or two lines at any width, and what is on it must be readable or say that it was cut. Agents
/// choose their names, so those can be far wider than the pane (R-QHC43, R-3WZ1J).
///
/// Spec: from the narrowest pane to a wide one and back, at the smallest, default and largest text sizes,
/// the strip fits ordinary, long, short, blank or escaped names with 16 queued prompts or none. Nothing overlaps.
/// Labels stay whole. Values can be cut only once the labels are above them and no room is left. The names
/// assistive technology gets stay whole. Neither a redraw nor the pane's previous width changes the layout.
#[test]
fn everything_on_the_strip_fits_at_any_width() {
    for queued in [16, 0] {
        assert_strip_fits(queued);
    }
}

/// The check of [`everything_on_the_strip_fits_at_any_width`] with this many prompts queued.
fn assert_strip_fits(queued: usize) {
    let names = [
        ["Gemini 4 Neon", "High", "Default"],
        [
            "Gemini 4 Neon with a name that goes on and on",
            "Extremely high effort",
            "Ask before every single thing",
        ],
        ["Neon", "Low", "Auto"],
        ["", "x\u{202E}y\u{200B}z", "   "],
    ];
    let spoken = |names: [&str; 3]| match names {
        ["", ..] => ["m", "x<U+202E>y<U+200B>z", "p"].map(str::to_owned),
        names => names.map(str::to_owned),
    };
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let queued: Vec<String> = (1..=queued).map(|n| format!("prompt {n}")).collect();
        let queued: Vec<&str> = queued.iter().map(String::as_str).collect();
        h.attach(holding(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            &queued,
        ));
        let widths = [320., 405., 429., 430., 431., 900.];
        for points in [TextSize::MIN, TextSize::DEFAULT.points(), TextSize::MAX] {
            h.zoom(points);
            for names in names {
                h.send(DirectAgentOutput::SessionMetaUpdated(reported(
                    names.map(Some),
                )));
                let mut widening = Vec::new();
                for width in widths {
                    h.pane_width(width);
                    let case = format!("{names:?} in {width} px at {points}");
                    let drawn = h.strip();
                    assert_eq!(
                        test_support::label(h.cx, STATUS_ID).as_deref(),
                        Some("Antigravity"),
                        "{case}"
                    );
                    assert_eq!(drawn.settings.len(), 3, "{case}");
                    assert_eq!(drawn.queued.is_some(), !queued.is_empty(), "{case}");
                    drawn.check(&case);
                    assert_eq!(h.strip(), drawn, "{case}: a second frame");
                    assert!(width > 430. || drawn.stacked(), "{case}: {drawn:?}");
                    let heard: Vec<_> = h.settings_shown().into_iter().map(|pair| pair.2).collect();
                    let whole: Vec<_> = LABELS
                        .iter()
                        .zip(spoken(names))
                        .map(|(label, name)| format!("{label}: {name}"))
                        .collect();
                    assert_eq!(heard, whole, "{case}");
                    widening.push(drawn);
                }
                for (width, wider) in widths.into_iter().zip(&widening).rev() {
                    h.pane_width(width);
                    assert_eq!(
                        &h.strip(),
                        wider,
                        "{names:?} back in {width} px at {points}"
                    );
                }
            }
        }
    });
}

/// Why: a value that has all the room it wants must be drawn whole even next to one that doesn't (R-QHC43). GPUI cuts
/// what is wider than its box, and what it draws has direction isolates around the agent's name (R-V21EK). A box
/// measured without them cuts every value where they take room, as they do in this test's text system.
///
/// Spec: in a pane too narrow for all three, a long model name is cut, and the effort and the permission mode, each
/// shorter than that but wider than its label, are whole. In a wide pane so is the model's.
#[gpui::test]
fn only_a_value_without_room_is_cut(cx: &mut TestAppContext) {
    let long = "Gemini 4 Neon with a name that goes on and on and on and on and on and on and on";
    let mut h = showing(cx, [long, "Very high", "Ask every time"]);
    h.pane_width(600.);
    let shown = h.settings_shown();
    let [model, effort, mode] = &shown[..] else {
        panic!("three settings are shown: {shown:?}");
    };
    assert!(model.1.ends_with('…'), "the premise: {model:?}");
    assert_eq!(model.2, format!("Model: {long}"));
    assert_eq!(effort, &pair("Effort", "Very high"));
    assert_eq!(mode, &pair("Permissions", "Ask every time"));
    h.pane_width(2_000.);
    assert_eq!(h.settings_shown()[0], pair("Model", long));
}

/// The same model can run under different agents. Even a model the agent didn't list must leave the launch
/// name alone. Use identical settings and find the transition on the actual fonts, since the two names take
/// different room. An implementation that measured only the settings would stack at the same width for both.
#[test]
fn the_whole_ribbon_decides_when_to_stack() {
    let mut boundaries = Vec::new();
    for (launch, name) in [
        (LaunchHarness::CodexDirect, "Codex"),
        (LaunchHarness::AntigravityAcp, "Antigravity"),
    ] {
        with_real_text_system(|cx| {
            let mut h = harness_with_sessions(cx, direct_sessions_for(launch), vec![]);
            h.attach(snapshot(vec![], None, vec![]));
            h.check_agent(name);
            let before = h.strip();
            assert!(before.settings.is_empty() && before.hint.is_some());
            before.check(name);
            let mut meta = reported([Some("Other"), Some("xhigh"), Some("Default")]);
            let model = "a-model-with-an-unlisted-id";
            meta.config_options[0].current = model.into();
            h.send(DirectAgentOutput::SessionMetaUpdated(meta));
            h.check_agent(name);
            assert_eq!(
                h.settings_shown(),
                [
                    pair("Model", model),
                    pair("Effort", "xhigh"),
                    pair("Permissions", "Default")
                ]
            );
            let full = h.strip();
            full.check(name);
            assert!(!full.stacked(), "the premise: {full:?}");
            let agent = full.agent.unwrap();
            let mark = agent.mark.expect("room for the mark");
            assert!(
                (mark.left() - agent.words.right() - px(6.)).abs() <= px(1.),
                "{agent:?}"
            );
            assert!((mark.size.width - px(15.)).abs() <= px(1.), "{mark:?}");
            // The elbow's left border is its two-pixel vertical stroke.
            let elbow = test_support::bounds(h.cx, ELBOW_ID);
            assert!(
                (agent.words.left() - elbow.left() - px(1.)).abs() <= px(1.),
                "{agent:?} {elbow:?}"
            );

            let mut at = |width: u16| {
                h.pane_width(f32::from(width));
                let frame = h.strip();
                frame.check(name);
                frame
            };
            let (mut low, mut high) = (431, 900);
            assert!(
                at(low).stacked(),
                "the premise: the long model forces stacking"
            );
            while high - low > 1 {
                let middle = u16::midpoint(low, high);
                if at(middle).stacked() {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            for (width, stacked) in [(high, false), (low, true), (high, false)] {
                let frame = at(width);
                assert_eq!(frame.stacked(), stacked, "{name} at {width}: {frame:?}");
                assert_eq!(frame.agent.unwrap().name, name);
                assert!(frame.settings.iter().all(|setting| !setting.cut));
            }
            boundaries.push(high);
        });
    }
    assert!(boundaries[0] < boundaries[1], "{boundaries:?}");
}

/// Why: the strip took the place of the editor's rules and of a padded line below the editor, and one point of doing so
/// was to give the room back to the conversation. A strip that grew by a few pixels with each fix would lose that.
///
/// Spec: at the default text size the strip is 24 px tall with each label beside its value, and 37 px with the labels
/// above. With a single short setting it switches between 431 and 430 px. In a wide pane the strip and a one-line
/// draft take at least ten pixels less than what they replaced: two lines, their 28 px of padding, and two rules.
#[test]
fn the_strip_takes_less_room_than_what_it_replaced() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            reported([Some("Neon"), None, None]),
        ));
        for (width, stacked, height) in [
            (900., false, 24.),
            (431., false, 24.),
            (430., true, 37.),
            (429., true, 37.),
            (320., true, 37.),
        ] {
            h.pane_width(width);
            let drawn = h.strip();
            assert_eq!(drawn.stacked(), stacked, "{width}: {drawn:?}");
            assert_eq!(drawn.strip.size.height, px(height), "{width}");
            assert!(drawn.settings.iter().all(|placed| !placed.cut), "{width}");
        }
        h.pane_width(900.);
        let drawn = h.strip();
        let line = h.read(|view, cx| {
            CellMetrics::measure(view.text_size(), cx)
                .unwrap()
                .line_height()
        });
        let replaced = line * 2. + px(28. + 2.);
        let taken = drawn.pane.bottom() - drawn.strip.top();
        assert!(replaced - taken >= px(10.), "{taken:?} for {replaced:?}");
    });
}

/// Why: the elbow says that the settings belong to the draft, so it has to end where the draft begins. It is a mark on
/// the editor, not text in it, and must not scroll away with the first line (R-P2FZ3).
///
/// Spec: with and without settings, the elbow goes from the strip to the middle of a one-line draft, left of the text,
/// at the height of the caret. As the draft grows to several lines and then past the editor's height, and as it is
/// scrolled back to its start, the elbow keeps its place under the strip, the strip moves up with the draft's top and
/// the editor's end stays where it was.
#[test]
fn the_elbow_stays_at_the_drafts_first_line() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["Neon", "Low", "Auto"]);
        h.choose();
        for with_settings in [true, false] {
            if !with_settings {
                h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
            }
            let place = |h: &mut Harness<'_>| {
                let strip = h.strip().strip;
                let elbow = test_support::bounds(h.cx, ELBOW_ID);
                let end = node_bounds(&test_support::frame(h.cx), COMPOSER_ID).bottom();
                ((elbow.top() - strip.top(), elbow.size), strip.top(), end)
            };
            let (first, top, end) = place(&mut h);
            let elbow = test_support::bounds(h.cx, ELBOW_ID);
            let strip = h.strip().strip;
            assert!(elbow.top() < strip.bottom() && elbow.bottom() > strip.bottom());
            let blocks = h.blocks();
            let [caret] = blocks[..] else {
                panic!("the premise: one caret: {blocks:?}");
            };
            let scale = h.cx.update(|window, _| window.scale_factor());
            let middle = caret.center().y.as_f32() / scale;
            // The elbow's own stroke is 2 px, and its middle is on the line's.
            let elbows = f32::from(elbow.bottom()) - 1.;
            assert!((middle - elbows).abs() <= 1.5, "{middle} and {elbows}");
            assert!(f32::from(elbow.right()) < caret.left().as_f32() / scale);

            let mut above = top;
            for lines in [2, 30] {
                for _ in 1..lines {
                    keys(h.cx, "a shift-enter");
                }
                let (elbow, top, bottom) = place(&mut h);
                assert_eq!(elbow, first, "{lines} lines");
                assert!(top < above, "{lines} lines: the draft grew upwards");
                assert_eq!(bottom, end, "{lines} lines");
                above = top;
            }
            // The draft is taller than its editor now, and its start scrolls into view.
            for _ in 0..40 {
                keys(h.cx, "up");
            }
            assert_eq!(place(&mut h), (first, above, end), "scrolled to the start");
            h.cx.dispatch_action(crate::actions::SelectAllInTerminal);
            keys(h.cx, "backspace");
            assert_eq!(place(&mut h), (first, top, end), "cleared again");
        }
    });
}

/// Why: where there is no editor there is nothing for an elbow to point at or a caret to stand in, but the settings are
/// still true and a user may be deciding by them. A second strip, or one that vanished, would both be wrong (R-QHC43,
/// R-YC4WY).
///
/// Spec: while a form is open, while the surface is inert and once the agent has exited, the strip is drawn once at the
/// bottom of the pane with the same settings and no elbow, block caret or key hint. The form takes the editor's place
/// even while the hidden editor has focus. Once the form is put away, and once the surface is no longer inert, the
/// strip is back on the editor.
#[gpui::test]
fn the_strip_stands_alone_where_there_is_no_editor(cx: &mut TestAppContext) {
    let mut h = showing(cx, ["Neon", "Low", "Auto"]);
    h.choose();
    assert_eq!(h.elbow_lit(), Some(true));
    assert_eq!(h.blocks().len(), 1);

    h.open_form(questions::export_format("q1"));
    assert!(
        h.editor_focused(),
        "the premise: the hidden editor has focus"
    );
    h.assert_alone("an open form");
    h.minimize_form();
    assert_eq!(h.elbow_lit(), Some(true));
    assert_eq!(h.blocks().len(), 1);

    h.set_inert(true);
    h.assert_alone("inert");
    h.set_inert(false);
    assert_eq!(h.elbow_lit(), Some(true));

    h.send(DirectAgentOutput::Exited {
        code: Some(0),
        signal: None,
    });
    h.assert_alone("exited");
}

/// Why: a form can wait with no turn running. The elbow and the hidden `Ready` say that nothing waits for the user, so
/// taking that state for idle would leave the pane without a word about the question (R-F20D9, R-S4ME6).
///
/// Spec: when the agent of an idle session asks and the form is put away, the activity line is drawn and doesn't say
/// `Ready`, on screen or to assistive technology.
#[gpui::test]
fn a_form_that_waits_between_turns_is_not_idle(cx: &mut TestAppContext) {
    let mut h = showing(cx, ["Neon", "Low", "Auto"]);
    h.choose();
    assert!(h.idles(), "the premise");
    h.open_form(questions::export_format("q1"));
    h.minimize_form();
    assert!(!h.activity_painted().is_empty());
    let (_, heard) = h.exposed(ACTIVITY_LINE_ID).expect("the line");
    assert!(!heard.is_some_and(|heard| heard.contains(ACTIVITY_READY.words)));
}

/// Why: the block is where the next character goes. One that stayed behind, or stood next to a selection, would point
/// at a place where typing does something else (R-P2FZ3).
///
/// Spec: the focused editor draws one block, also after typing. With text selected there is none, and none once focus
/// has gone to the transcript. Coming back brings it back.
#[gpui::test]
fn the_block_caret_shows_only_where_typing_goes(cx: &mut TestAppContext) {
    let mut h = showing(cx, ["Neon", "Low", "Auto"]);
    assert!(h.blocks().is_empty(), "the premise: no focus yet");
    h.choose();
    assert_eq!(h.blocks().len(), 1);
    h.type_in("hello");
    assert_eq!(h.blocks().len(), 1);
    keys(h.cx, "shift-left");
    assert!(h.blocks().is_empty(), "a selection");
    keys(h.cx, "right");
    assert_eq!(h.blocks().len(), 1);
    keys(h.cx, "shift-tab");
    assert!(!h.editor_focused(), "the premise: focus left");
    assert!(h.blocks().is_empty(), "no focus");
    h.choose();
    assert_eq!(h.blocks().len(), 1);
}

// ---- Context on the strip ----------------------------------------------------------------------------------------

impl Harness<'_> {
    /// Which parts of the reading made it onto the strip. A visible reading must fit in full, even at the very
    /// first width that draws it. The hint, ribbon and queue are measured from the frame, independently of the fit.
    #[track_caller]
    fn context_parts(&mut self, expected: &str) -> (bool, bool) {
        let drawn = self.strip();
        let nodes = test_support::frame(self.cx);
        let words: Vec<_> = texts_within(&nodes, STATUS_ID)
            .into_iter()
            .filter(|text| text.text.starts_with("Context"))
            .collect();
        let gauge = self.cx.debug_bounds(GAUGE);
        let Some(group) = self.cx.debug_bounds(CONTEXT) else {
            assert!(words.is_empty() && gauge.is_none(), "{words:?} {gauge:?}");
            return (false, false);
        };
        let [text] = words.as_slice() else {
            panic!("expected one reading, saw {words:?}")
        };
        assert_eq!(text.text.as_ref(), expected);
        assert!(
            text.visible_bounds.size.width >= text.bounds.size.width - px(1.),
            "{text:?}"
        );
        let start = drawn
            .ribbon
            .into_iter()
            .chain(drawn.hint.as_ref().map(|(at, _)| *at))
            .map(|at| at.right())
            .fold(drawn.strip.left(), Pixels::max);
        let end = if let Some(queued) = drawn.queued {
            // The gap is a cell at the reading's size, even if the count uses the small control face.
            let cell = self.read(|view, cx| {
                let size = TextSize::new(view.text_size().points() - 1);
                CellMetrics::measure(size, cx).unwrap().char_width().ceil()
            });
            queued.left() - cell
        } else {
            drawn.right_edge()
        };
        assert!(group.left() >= start, "{group:?} overlaps {start:?}");
        assert_eq!(group.right(), end, "{group:?} {drawn:?}");
        assert!(
            (text.bounds.right() - end).abs() <= px(1.),
            "{group:?} {end:?} {text:?}"
        );
        assert!(
            group.top() >= drawn.strip.top() && group.bottom() <= drawn.strip.bottom(),
            "{group:?} {:?}",
            drawn.strip
        );
        if let Some(at) = gauge {
            assert!(
                group.left() <= at.left() && at.right() < text.bounds.left(),
                "{at:?} {text:?}"
            );
        }
        (true, gauge.is_some())
    }

    /// The reading travels with a plain label even when there is no room for any of it on screen. Check the tree
    /// GPUI sends to the platform, since the driver's role alone can't tell whether the label interrupts the user.
    #[track_caller]
    fn heard_context(&mut self, expected: Option<&str>) {
        test_support::redraw(self.cx);
        let tree = test_support::accessibility_tree(self.cx);
        let readings: Vec<_> = tree
            .iter()
            .filter_map(|node| {
                let aria = &node["aria"];
                let words = aria["value"].as_str().filter(|words| {
                    words.starts_with("Context") || words.starts_with("Estimated context")
                })?;
                assert_eq!(aria["role"], "Label");
                assert!(
                    matches!(aria["live"].as_str(), None | Some("Off")),
                    "{aria}"
                );
                Some(words)
            })
            .collect();
        assert_eq!(readings, expected.as_slice());
    }
}

/// Find the first whole-pixel width that shows a part of the reading. Use the agent and key hint alone
/// so there is just one transition per part. Stacking settings can free space when the pane narrows.
fn first_width(h: &mut Harness<'_>, part: &'static str) -> u16 {
    let mut shows = |width: u16| {
        h.pane_width(f32::from(width));
        h.present();
        h.cx.debug_bounds(part).is_some()
    };
    let (mut low, mut high) = (320, 1600);
    assert!(
        !shows(low) && shows(high),
        "the premise: {part} comes into view"
    );
    while high - low > 1 {
        let middle = u16::midpoint(low, high);
        if shows(middle) {
            high = middle;
        } else {
            low = middle;
        }
    }
    high
}

/// A usage tick must never borrow space from settings or the hint. Compare each layout with its own baseline,
/// then straddle each transition by one pixel. Even a single digit must give way wherever ~100% wouldn't fit.
/// Feed both launches the same readings to check that only the queue moves context off the right edge.
#[test]
fn context_uses_only_the_space_left_on_the_strip() {
    for (agent, queue) in [LaunchHarness::AntigravityAcp, LaunchHarness::CodexDirect]
        .into_iter()
        .flat_map(|agent| [(agent, false), (agent, true)])
    {
        with_real_text_system(|cx| {
            let mut h = harness_with_sessions(cx, direct_sessions_for(agent), Vec::new());
            h.cx.simulate_resize(gpui::size(px(2000.), px(720.)));
            h.cx.simulate_accessibility_activation();
            // Check the first line before a full queue can scroll it out of view.
            h.attach(snapshot(Vec::new(), None, Vec::new()));
            assert!(h.idles());
            assert!(h.paints(EXPERIMENTAL_NOTICE), "{agent:?}");
            h.strip();
            h.send(turn_one_started());
            if queue {
                h.send(queue_updated(&["waiting"; 16], 1));
            }
            for points in [TextSize::DEFAULT.points(), TextSize::MAX] {
                h.zoom(points);
                for meta in [
                    SessionMeta::default(),
                    reported([
                        Some("Gemini 4 Neon with a long name"),
                        Some("Very high"),
                        Some("Ask every time"),
                    ]),
                ] {
                    for width in [320., 430., 431., 2000.] {
                        let case = format!("{agent:?}, {points} pt, {width} px, queue {queue}");
                        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
                        h.pane_width(width);
                        h.present();
                        let before = h.strip();
                        assert_eq!(before.queued.is_some(), queue, "{case}");
                        if queue
                            && width == 320.
                            && points == TextSize::MAX
                            && !before.settings.is_empty()
                        {
                            h.assert_small_queue();
                        }
                        assert_eq!(
                            before.hint.is_some(),
                            !queue && meta.config_options.is_empty(),
                            "{case}"
                        );
                        before.check(&case);
                        h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
                            context: sample().context,
                            ..meta.clone()
                        }));
                        assert_eq!(h.strip(), before, "{case}");
                        let parts = h.context_parts("Context 42%");
                        if width == 2000. {
                            assert_eq!(parts, (true, true), "{case}");
                        }
                        h.heard_context(Some(EXACT));
                    }
                }
                if !queue {
                    h.send(DirectAgentOutput::SessionMetaUpdated(sample()));
                    let words = first_width(&mut h, CONTEXT);
                    let gauge = first_width(&mut h, GAUGE);
                    assert!(words < gauge);
                    for (width, expected) in [
                        (words - 1, (false, false)),
                        (words, (true, false)),
                        (gauge - 1, (true, false)),
                        (gauge, (true, true)),
                    ] {
                        h.pane_width(f32::from(width));
                        h.present();
                        for (percent, source, label) in [
                            (0, ContextSource::Reported, "Context 0%"),
                            (100, ContextSource::Reported, "Context 100%"),
                            (100, ContextSource::CodexEstimate, "Context ~100%"),
                        ] {
                            h.send(DirectAgentOutput::SessionMetaUpdated(reading(
                                percent, 100, source,
                            )));
                            assert_eq!(h.context_parts(label), expected, "{points} pt, {width} px");
                        }
                    }
                }
            }
        });
    }
}

/// Empty segments matter just as much as filled ones. Inspect the boxes GPUI actually painted, left to right,
/// through both color thresholds and a drop from full. One token short of a full u64::MAX window catches rounding
/// through floating point, which would read 100% instead of 99%.
#[test]
fn context_keeps_its_eight_segments_through_changes_of_level() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        assert!(h.idles());
        let dim = theme::color(theme::TERMINAL.ansi[7]).opacity(0.8);
        let amber = theme::color(theme::TERMINAL.ansi[3]);
        let red = theme::color(theme::DARK.danger);
        for (used, size, percent, count, ink) in [
            (0, 100, 0, 0, dim),
            (442_500, 1_048_576, 42, 3, dim),
            (7_499, 10_000, 74, 6, dim),
            (75, 100, 75, 6, amber),
            (8_999, 10_000, 89, 7, amber),
            (90, 100, 90, 7, red),
            (u64::MAX - 1, u64::MAX, 99, 7, red),
            (u64::MAX, u64::MAX, 100, 8, red),
            (1, 100, 1, 1, dim),
        ] {
            h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
                context: ContextUsage::new(used, size),
                ..SessionMeta::default()
            }));
            assert_gauge(&mut h, percent, count, ink);
        }
    });
}

/// Check each segment's painted fill. A correct percentage alone can hide a stale gauge or warning color.
#[track_caller]
fn assert_gauge(h: &mut Harness<'_>, percent: u8, count: usize, ink: gpui::Hsla) {
    let empty = theme::color(theme::DARK.border);
    assert_eq!(
        h.context_parts(&format!("Context {percent}%")),
        (true, true)
    );
    let gauge = test_support::bounds(h.cx, GAUGE);
    assert_eq!(gauge.size, gpui::size(px(54.), px(9.)));
    let mut boxes = h.cx.update(|window, _| {
        let at = gauge.scale(window.scale_factor());
        test_support::painted_boxes(window)
            .into_iter()
            .filter(|b| at.contains(&b.bounds.center()) && b.bounds.size.width < at.size.width)
            .filter_map(|b| Some((b.bounds.left().as_f32(), b.fill?.as_solid()?)))
            .collect::<Vec<_>>()
    });
    boxes.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(boxes.len(), 8, "{percent}%: {boxes:?}");
    for (i, (_, color)) in boxes.into_iter().enumerate() {
        assert_eq!(
            color,
            if i < count { ink } else { empty },
            "{percent}% segment {i}"
        );
    }
}

/// Codex can finish a turn while the desktop is disconnected. The idle snapshot must replace the
/// last live reading even if the agent never sends another update. While a turn runs, even a long
/// queue on a narrow strip must keep its count and leave the exact reading accessible.
#[test]
fn codex_context_survives_reattach_and_idle() {
    with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        h.cx.simulate_resize(gpui::size(px(PANE.0), px(640.)));
        h.cx.simulate_accessibility_activation();
        let mut meta = SessionMeta {
            mid_turn_behavior: MidTurnBehavior::Steer,
            ..reported(["Codex", "Low", "Guarded"].map(Some))
        };
        h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
        assert!(h.idles());
        h.heard_context(None);
        h.send(turn_one_started());
        h.send(queue_updated(&["waiting"; 16], 1));
        assert_eq!(h.only_line(QUEUED_ID).text.as_ref(), "16 queued");
        let dim = theme::color(theme::TERMINAL.ansi[7]).opacity(0.8);
        for (used, percent, count, ink) in [
            (42_000, 42, 3, dim),
            (75_000, 75, 6, theme::color(theme::TERMINAL.ansi[3])),
            (90_000, 90, 7, theme::color(theme::DARK.danger)),
        ] {
            meta.context = ContextUsage::new(used, 100_000);
            h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
            assert_gauge(&mut h, percent, count, ink);
            assert_eq!(h.only_line(QUEUED_ID).text.as_ref(), "16 queued");
        }
        h.pane_width(320.);
        h.present();
        assert_eq!(h.context_parts(""), (false, false));
        h.heard_context(Some("Context · 90,000 of 100,000 tokens"));
        let queued = h.only_line(QUEUED_ID);
        assert_eq!(queued.text.as_ref(), "16 queued");
        // Intersecting with the clip rectangle rounds fractional text
        // widths. Compare the edges so that rounding can't look like clipping.
        assert_eq!(queued.visible_bounds.origin, queued.bounds.origin);
        assert_eq!(queued.visible_bounds.right(), queued.bounds.right());
        assert_eq!(queued.visible_bounds.bottom(), queued.bounds.bottom());

        h.fake().drop_proven_link();
        settle(h.cx);
        h.heard_context(None);
        h.pane_width(PANE.0);
        meta.context = ContextUsage::new(42_000, 100_000);
        h.attach(advertising(
            snapshot(vec![turn_one_started(), turn_one_done()], None, vec![]),
            meta,
        ));
        assert!(h.idles());
        assert_gauge(&mut h, 42, 3, dim);
        let exact = "Context · 42,000 of 100,000 tokens";
        h.heard_context(Some(exact));
        let at = test_support::center(h.cx, GAUGE);
        h.rest_on(at);
        assert!(!h.tooltip_shown());
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        assert!(test_support::drawn(h.cx, "tooltip-card"));
        let shown =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                .unwrap();
        assert_eq!(shown.text.as_ref(), exact);
    });
}

/// A user reading the exact counts needs to know whether they were estimated. Keep that qualification
/// with the counts already on hover, even as a new report changes the strip and its accessible label.
#[test]
fn context_estimates_keep_the_source_with_the_frozen_counts() {
    for (agent, source, expected) in [
        (
            LaunchHarness::CodexDirect,
            ContextSource::CodexEstimate,
            "Estimated context · 34,498 of 258,400 tokens",
        ),
        (
            LaunchHarness::ClaudeDirect,
            ContextSource::ClaudeEstimate,
            "Estimated context · 34,498 of 258,400 tokens. Based on Claude’s effective context window.",
        ),
    ] {
        with_real_text_system(|cx| {
            let mut h = harness_with_sessions(cx, direct_sessions_for(agent), vec![]);
            h.cx.simulate_resize(gpui::size(px(PANE.0), px(640.)));
            h.cx.simulate_accessibility_activation();
            h.attach(advertising(
                snapshot(vec![], None, vec![]),
                reading(34_498, 258_400, source),
            ));
            assert!(h.idles());
            h.pane_width(320.);
            h.present();
            assert_eq!(h.context_parts(""), (false, false));
            h.heard_context(Some(expected));
            h.pane_width(PANE.0);
            h.present();
            assert_eq!(h.context_parts("Context ~13%"), (true, true));
            h.heard_context(Some(expected));
            assert_eq!(h.hover_help(CONTEXT), expected);
            h.send(DirectAgentOutput::SessionMetaUpdated(reading(
                34_498,
                258_400,
                ContextSource::Reported,
            )));
            assert_eq!(h.context_parts("Context 13%"), (true, true));
            let shown =
                h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                    .unwrap();
            assert_eq!(shown.text.as_ref(), expected);
            h.rest_on(gpui::point(px(1.), px(1.)));
            assert!(!h.tooltip_shown());
            let reported = "Context · 34,498 of 258,400 tokens";
            h.heard_context(Some(reported));
            assert_eq!(h.hover_help(CONTEXT), reported);
        });
    }
}

/// A frozen reading from before compaction would contradict the outcome. Withdraw it at the start,
/// even when the replacement arrives before the desktop has drawn the busy state. A success
/// without a reading leaves the meter absent until fresh counts arrive.
#[test]
fn compacting_withdraws_even_frozen_context_help() {
    for (same_batch, has_reading) in [(false, false), (false, true), (true, true)] {
        with_real_text_system(|cx| {
            let mut h =
                harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
            h.cx.simulate_resize(gpui::size(px(PANE.0), px(640.)));
            h.cx.simulate_accessibility_activation();
            h.attach(advertising(snapshot(vec![], None, vec![]), sample()));
            assert_eq!(h.hover_help(CONTEXT), EXACT);
            let update = |status, meta: SessionMeta| {
                DirectAgentOutput::SessionMetaUpdated(SessionMeta {
                    compact_supported: true,
                    compact: Some(CompactOperation {
                        request_id: "compact-1".into(),
                        status,
                    }),
                    ..meta
                })
            };
            let start = update(CompactStatus::Running, SessionMeta::default());
            let finish = update(
                CompactStatus::Succeeded,
                if has_reading {
                    reading(34_498, 258_400, ContextSource::CodexEstimate)
                } else {
                    SessionMeta::default()
                },
            );
            if same_batch {
                h.cx.update(|_, cx| {
                    h.view.update(cx, |view, cx| {
                        view.deliver_batch_now(vec![start, finish], cx)
                    });
                });
                settle(h.cx);
            } else {
                h.send(start);
                assert_eq!(h.context_parts(""), (false, false));
                h.heard_context(None);
                assert!(!h.tooltip_shown());
                h.send(finish);
            }
            h.present();
            // A warm hover can open the replacement's help immediately
            // under a stationary pointer. Only the new counts may appear.
            if let Some(card) =
                h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
            {
                assert!(
                    has_reading,
                    "unexpected help without a reading: {}",
                    card.text
                );
                assert_eq!(
                    card.text.as_ref(),
                    "Estimated context · 34,498 of 258,400 tokens",
                    "stale help after compact, same batch = {same_batch}"
                );
            }
            if has_reading {
                assert_eq!(h.context_parts("Context ~13%"), (true, true));
                h.heard_context(Some("Estimated context · 34,498 of 258,400 tokens"));
            } else {
                assert_eq!(h.context_parts(""), (false, false));
                h.heard_context(None);
                h.send(DirectAgentOutput::SessionMetaUpdated(sample()));
                assert_eq!(h.context_parts("Context 42%"), (true, true));
                h.heard_context(Some(EXACT));
            }
        });
    }
}

/// Once someone starts reading the help, incoming samples must leave it alone. Hovering again, even over the
/// gauge instead of the percentage, should give the new exact counts. The longest possible counts still fit.
#[test]
fn context_help_freezes_until_the_next_hover() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.cx.simulate_resize(gpui::size(px(PANE.0), px(640.)));
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            sample(),
        ));
        let check = |h: &mut Harness<'_>, expected: &str| {
            test_support::redraw(h.cx);
            let shown =
                h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                    .unwrap();
            assert_eq!(shown.text.as_ref(), expected);
            let card = test_support::bounds(h.cx, "tooltip-card");
            let window = h.cx.update(|window, _| window.visual_viewport_bounds());
            assert_eq!(card.intersect(&window), card);
        };
        let words = texts_within(&test_support::frame(h.cx), STATUS_ID);
        let label = words
            .iter()
            .find(|text| text.text == "Context 42%")
            .unwrap();
        h.rest_on(label.bounds.center());
        assert!(!h.tooltip_shown());
        advance(h.cx, crate::layers::HOVER_DELAY);
        check(&mut h, EXACT);
        h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            context: ContextUsage::new(u64::MAX, u64::MAX),
            ..SessionMeta::default()
        }));
        assert!(h.paints("Context 100%"));
        check(&mut h, EXACT);
        h.rest_on(gpui::point(px(1.), px(1.)));
        assert!(!h.tooltip_shown());
        let at = test_support::center(h.cx, GAUGE);
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        check(
            &mut h,
            "Context · 18,446,744,073,709,551,615 of 18,446,744,073,709,551,615 tokens",
        );
    });
}

/// The session can be identified before it reports context or commands. Its help still
/// needs the answer row's clearance when nothing else on the strip needs it.
#[test]
fn the_agent_name_leaves_permission_answers_uncovered() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(vec![], None, vec![]));
        h.choose();
        h.resize(420.);
        h.present();
        let at = test_support::center(h.cx, AGENT);
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        assert!(test_support::drawn(h.cx, "tooltip-card"));
        h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
            "r1", None,
        )));
        h.present();
        assert!(h.has_element(ASK_BAR_ID));
        assert!(!test_support::drawn(h.cx, "tooltip-card"));
        h.rest_on(gpui::point(px(1.), px(1.)));
        let at = test_support::center(h.cx, AGENT);
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        assert!(!test_support::drawn(h.cx, "tooltip-card"));
    });
}

/// A question can arrive under an already open tooltip. Both the current and a fresh hover must leave room
/// for an answer. Usage itself should still be visible, including when the strip stands alone under the form.
#[test]
fn context_yields_to_requests_and_forms() {
    for form in [false, true] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(advertising(
                snapshot(Vec::new(), None, Vec::new()),
                sample(),
            ));
            h.choose();
            h.resize(420.);
            h.present();
            let at = test_support::center(h.cx, CONTEXT);
            h.rest_on(at);
            advance(h.cx, crate::layers::HOVER_DELAY);
            let tip =
                h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                    .unwrap();
            assert_eq!(tip.text.as_ref(), EXACT);
            h.present();
            assert!(test_support::drawn(h.cx, "tooltip-card"));
            if form {
                h.open_form(questions::export_format("q1"));
            } else {
                h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
                    "r1", None,
                )));
                h.present();
                assert!(h.has_element(ASK_BAR_ID));
            }
            // The open form moves the strip to the bottom of the pane. A footer button can now be under
            // the stationary pointer, and its own help is legitimate. The context card must be gone either way.
            if test_support::drawn(h.cx, "tooltip-card") {
                let shown =
                    h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                        .unwrap();
                assert_ne!(
                    shown.owner, tip.owner,
                    "form={form}, still showing {}",
                    shown.text
                );
                assert_ne!(shown.text.as_ref(), EXACT, "form={form}");
                assert!(
                    form && test_support::bounds(h.cx, DOCK_ID).contains(&at),
                    "unexpected help at the old strip position: {}",
                    shown.text
                );
            }
            h.rest_on(gpui::point(px(1.), px(1.)));
            assert_eq!(h.context_parts("Context 42%"), (true, true));
            let at = test_support::center(h.cx, CONTEXT);
            h.rest_on(at);
            advance(h.cx, crate::layers::HOVER_DELAY);
            h.present();
            assert!(!test_support::drawn(h.cx, "tooltip-card"));

            h.minimum_pane();
            h.zoom(TextSize::MAX);
            let nodes = test_support::frame(h.cx);
            let controls = node_bounds(&nodes, if form { DOCK_ID } else { ASK_OPTIONS_ID });
            assert!(controls.bottom() <= node_bounds(&nodes, STATUS_ID).top());
            assert_eq!(controls.intersect(&node_bounds(&nodes, VIEW_ID)), controls);
            let before = h.strip();
            h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
            assert_eq!(h.strip(), before);
        });
    }
}

/// Losing the reading and getting a request in one delivery leaves no context group to track.
/// Check the first paint, since deferred cleanup of the old owner would hide a one-frame overlap.
#[test]
fn a_request_never_paints_under_the_previous_readings_help() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            sample(),
        ));
        h.choose();
        h.present();
        let at = test_support::center(h.cx, CONTEXT);
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        let card = test_support::bounds(h.cx, "tooltip-card");
        let view = h.view.clone();
        h.cx.update(|window, cx| {
            // The same card could fall back to the pointer if all we cleared were its old coordinates.
            let size = card.scale(window.scale_factor()).size;
            let painted = |window: &gpui::Window| {
                test_support::painted_boxes(window)
                    .iter()
                    .any(|b| b.bounds.size == size && b.fill.is_some())
            };
            assert!(painted(window));
            window.set_driver_enabled(true);
            view.update(cx, |view, cx| {
                view.deliver_batch_now(
                    vec![
                        DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()),
                        DirectAgentOutput::PermissionRequested(three_way_ask("r1", None)),
                    ],
                    cx,
                );
            });
            window.draw(cx).clear(cx);
            let nodes = window.driver_nodes();
            assert!(node_bounds(nodes, ASK_BAR_ID).intersects(&card));
            assert!(
                !nodes
                    .iter()
                    .any(|node| node.element_id.as_deref() == Some(CONTEXT))
            );
            assert!(!painted(window));
        });
        settle(h.cx);
        assert!(!h.tooltip_shown());
    });
}

/// With a draft, the question waits above the attachment rows. A wrapped card fits below Answer until
/// a permission request takes priority and trims the chips to one row. The pointer never leaves the strip.
#[test]
fn context_help_uses_the_space_below_a_minimized_question() {
    use super::super::view::CHIPS_ID;

    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.remount_with_chips("", 32);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            SessionMeta {
                context: ContextUsage::new(u64::MAX, u64::MAX),
                ..SessionMeta::default()
            },
        ));
        h.choose();
        h.pane_width(650.);
        h.send(DirectAgentOutput::QuestionRequested(
            questions::export_format("q1"),
        ));
        h.present();
        assert!(!h.has_element(DOCK_ID));
        let nodes = test_support::frame(h.cx);
        let row = node_bounds(&nodes, "direct-agent-activity-row");
        assert!(
            nodes
                .iter()
                .any(|node| node.element_id.as_deref() == Some("direct-agent-question-answer"))
        );
        let chips = test_support::bounds(h.cx, CHIPS_ID);
        let at = test_support::center(h.cx, CONTEXT);
        h.rest_on(at);
        advance(h.cx, crate::layers::HOVER_DELAY);
        h.present();
        let card = test_support::bounds(h.cx, "tooltip-card");
        assert!(card.top() >= row.bottom());
        assert!(card.intersects(&chips));
        let shown =
            h.cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                .unwrap();
        assert_eq!(
            shown.text.as_ref(),
            "Context · 18,446,744,073,709,551,615 of 18,446,744,073,709,551,615 tokens",
        );

        h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
            "r1", None,
        )));
        h.present();
        assert!(test_support::bounds(h.cx, CONTEXT).contains(&at));
        assert!(test_support::bounds(h.cx, ASK_BAR_ID).intersects(&card));
        // The tooltip can still own the hover. It's the actual painted card that must yield.
        assert!(!test_support::drawn(h.cx, "tooltip-card"));
    });
}

/// The strip outlives its connection. A retained reading must disappear from the screen and the accessible
/// label at disconnect, through catch-up and on exit. Both a snapshot and a live replacement can omit it.
#[test]
fn context_belongs_to_the_live_attachment() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.cx.simulate_accessibility_activation();
        let idle = || snapshot(Vec::new(), None, Vec::new());
        let absent = |h: &mut Harness<'_>| {
            assert_eq!(h.context_parts(""), (false, false));
            h.heard_context(None);
        };
        let present = |h: &mut Harness<'_>| {
            assert_eq!(h.context_parts("Context 42%"), (true, true));
            h.heard_context(Some(EXACT));
        };
        h.attach(in_phase(
            DirectAgentPhase::Starting,
            advertising(idle(), sample()),
        ));
        absent(&mut h);
        h.send(phase_changed(DirectAgentPhase::Ready));
        h.send(DirectAgentOutput::SessionMetaUpdated(sample()));
        present(&mut h);
        h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
        absent(&mut h);
        h.send(DirectAgentOutput::SessionMetaUpdated(sample()));
        present(&mut h);

        h.fake().drop_proven_link();
        settle(h.cx);
        absent(&mut h);
        h.fake().attach();
        h.fake().announce();
        settle(h.cx);
        assert!(h.read(|view, _| view.awaiting_snapshot()));
        absent(&mut h);
        deliver(&mut h.fake(), idle());
        h.fake().replay_complete();
        h.present();
        assert!(h.idles());
        absent(&mut h);
        h.fake().drop_proven_link();
        settle(h.cx);
        h.attach(advertising(idle(), sample()));
        present(&mut h);
        h.send(DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        });
        absent(&mut h);
    });
}

/// The settings have a shared stop before Transcript. Preserve the user's
/// single Shift+Tab from the editor to the transcript (R-7Q1B1).
///
/// Spec: with the agent, all three settings and context shown, Shift+Tab goes from the editor to the transcript
/// and Tab back to the editor and then out of the surface.
#[test]
fn the_strip_keeps_transcript_next_to_the_editor() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(Vec::new(), None, Vec::new()),
            SessionMeta {
                context: sample().context,
                ..reported(["Neon", "Low", "Auto"].map(Some))
            },
        ));
        h.choose();
        assert!(h.editor_focused());
        h.check_agent("Antigravity");
        assert!(h.paints("Context 42%"));
        keys(h.cx, "shift-tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        keys(h.cx, "tab");
        assert!(h.editor_focused());
        keys(h.cx, "tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(AFTER_ID));
    });
}

/// Why: the times on the activity line change every second. If the strip or the editor were measured from anything that
/// changes with them, a draft would twitch while the agent works (R-F20D9).
///
/// Spec: while a turn runs and its tool call passes the five seconds after which its own time shows, a dozen seconds go
/// by without the strip, the editor or the transcript changing their bounds.
#[test]
fn a_tick_moves_nothing() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let now = h.pin_timing();
        let turn = ActiveTurn {
            turn: 1,
            started_at_ms: now,
            uncertain: false,
        };
        h.attach(advertising(
            snapshot(vec![running_read("a")], Some(turn), Vec::new()),
            reported(["Neon", "Low", "Auto"].map(Some)),
        ));
        h.choose();
        let places = |h: &mut Harness<'_>| {
            let nodes = test_support::frame(h.cx);
            [STATUS_ID, COMPOSER_ID, TRANSCRIPT_STOP_ID].map(|id| node_bounds(&nodes, id))
        };
        let (before, words) = (places(&mut h), h.activity_painted());
        for second in 1..=12 {
            advance(h.cx, Duration::from_secs(1));
            assert_eq!(places(&mut h), before, "after {second} s");
        }
        assert_ne!(h.activity_painted(), words, "the premise: the times moved");
    });
}

/// Why: a user reads the start of a long answer and writes the next prompt while the agent still works. The point of
/// the design is that the draft and the settings stay where they are through all of it (R-P2FZ3), and that reading back
/// is not interrupted either (R-Q76YA). The approved animation shows it as its Scrollback scene. A picture can't.
///
/// Spec: with a turn running, output takes a conversation from a line to more than the pane holds, with a character
/// typed after each part, and the strip and the editor don't move. After scrolling back to the start, more output and
/// typing leave the first line where it is. The pill counts output alone, even as context changes. Pressing it shows
/// the newest line, and the strip, the editor and the whole draft are still there.
#[test]
fn reading_back_while_the_agent_writes_leaves_the_draft_alone() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            reported(["Neon", "Low", "Auto"].map(Some)),
        ));
        h.choose();
        let write = |h: &mut Harness<'_>, line: u32| {
            h.send(DirectAgentOutput::AssistantTextDelta {
                item_id: "reply".into(),
                revision: crate::direct_agent::tests::next_revision(),
                replace: false,
                observed_at_ms: None,
                text: format!("line {line}\n"),
            });
            h.type_in("x");
        };
        let places = |h: &mut Harness<'_>| {
            let nodes = test_support::frame(h.cx);
            [STATUS_ID, COMPOSER_ID].map(|id| node_bounds(&nodes, id))
        };
        write(&mut h, 1);
        assert_eq!(h.scroll().1, px(0.), "the premise: it starts short");
        let before = places(&mut h);
        for line in 2..=60 {
            write(&mut h, line);
            assert_eq!(places(&mut h), before, "line {line}");
        }
        assert!(h.scroll().1 > px(0.), "the premise: it no longer fits");
        assert_eq!(h.pill(), None, "the premise: the newest line is followed");

        h.wheel(100_000.);
        settle(h.cx);
        assert_eq!(h.scroll().0, px(0.), "the premise: back at the start");
        let first = h.row_bounds("line 1");
        let generation = h.read(|view, _| view.transcript().generation());
        h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta {
            context: sample().context,
            ..reported(["Neon", "Low", "Auto"].map(Some))
        }));
        assert!(h.paints("Context 42%"));
        assert_eq!(h.read(|view, _| view.transcript().generation()), generation);
        assert_eq!(h.row_bounds("line 1"), first);
        assert_eq!(h.pill().as_deref(), Some("↓ Latest"));
        assert_eq!(places(&mut h), before);
        assert!(h.editor_focused());
        for line in 61..=65 {
            write(&mut h, line);
            assert_eq!(h.row_bounds("line 1"), first, "line {line}");
            assert_eq!(places(&mut h), before, "line {line}");
        }
        assert_eq!(h.pill().as_deref(), Some("↓ 5 new lines"));

        click(h.cx, super::super::view::NEW_LINES_ID);
        let (offset, max) = h.scroll();
        assert_eq!(offset, -max, "at the newest line");
        assert_eq!(h.pill(), None);
        assert_eq!(places(&mut h), before);
        assert!(h.editor_focused());
        assert_eq!(h.read(|view, cx| view.draft(cx)), Some("x".repeat(65)));
    });
}

/// The same gesture must work on a clipped value and a full-width one.
/// Neither a preview nor a click may turn a draft into a slash command.
#[test]
fn hovering_and_picking_a_model_keeps_the_editor() {
    for (width, agent) in [
        (390., LaunchHarness::AntigravityAcp),
        (1050., LaunchHarness::CodexDirect),
    ] {
        with_real_text_system(|cx| {
            let mut h = harness_with_sessions(cx, direct_sessions_for(agent), vec![]);
            h.attach(advertising(
                snapshot(vec![], None, vec![]),
                models_with("a", &[("a", "Current long model name"), ("b", "Other")]),
            ));
            h.choose();
            h.pane_width(width);
            h.type_in("Check the tests too.");
            h.present();
            let at = h.strip().settings[0].pair.center();
            h.rest_on(at);
            assert!(!h.has_element("prompt-setting-menu"));
            advance(h.cx, Duration::from_millis(300));
            h.present();
            assert!(h.editor_focused());
            assert!(h.has_element("prompt-setting-menu"));
            h.click_row(&format!("strip-{}", choice_row("b")));
            assert_eq!(h.sent(), [set_config("model", "b")]);
            assert!(h.editor_focused());
            assert_eq!(
                h.read(|view, cx| view.draft(cx)).as_deref(),
                Some("Check the tests too.")
            );
            assert!(!h.has_element("prompt-setting-menu"));
        });
    }
}

/// The strip adds one stop, leaving Shift+Tab to Transcript intact.
/// Dismissing the menu returns to the setting. Choosing moves to the editor.
#[test]
fn the_settings_share_a_stop_before_transcript() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            models_with("a", &[("a", "A"), ("b", "B")]),
        ));
        h.choose();
        // With macOS keyboard navigation off, the setting still opens
        // a popup. It remains reachable when Tab skips ordinary buttons.
        h.cx.update(|_, cx| {
            crate::focus::set_click_focuses_controls(false, cx);
            crate::focus::follow_tab_reach(
                std::rc::Rc::new(|| crate::focus::TabReach::TextFieldsAndPopups),
                cx,
            );
        });
        h.type_in("Still composing");
        h.present();
        keys(h.cx, "shift-tab shift-tab right enter");
        h.present();
        keyboard(&mut h, "enter", true);
        assert!(h.sent().is_empty());
        assert!(h.has_element("prompt-setting-menu"));
        keys(h.cx, "escape");
        h.present();
        assert!(!h.has_element("prompt-setting-menu"));
        assert!(h.sent().is_empty());
        keys(h.cx, "enter down enter");
        h.present();
        assert_eq!(h.sent(), [set_config("effort", "high")]);
        assert!(h.editor_focused());
        assert_eq!(
            h.read(|view, cx| view.draft(cx)).as_deref(),
            Some("Still composing")
        );
    });
}

/// A passive menu must never intercept the editor's turn or queue shortcut.
/// A focused one must never pass Escape on to the running turn.
#[test]
fn a_setting_preview_leaves_escape_with_the_editor() {
    for queued in [false, true] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            let snapshot = snapshot(vec![], turn_one(), vec![]);
            let event = if queued {
                holding(snapshot, &["queued"])
            } else {
                snapshot
            };
            h.attach(advertising(event, settings()));
            h.choose();
            h.present();
            let at = h.strip().settings[0].pair.center();
            h.rest_on(at);
            advance(h.cx, Duration::from_millis(300));
            h.present();
            assert!(h.has_element("prompt-setting-menu"));
            h.press_without_moving("escape");
            // The snapshot already identifies the held prompt. Escape
            // can retract it directly without racing an in-flight send.
            assert_eq!(h.sent(), [if queued { retract(1) } else { stop(1) }]);
        });
    }
}

/// The first frame of a question belongs to the question. A held key that
/// used to point at a model must neither pick it nor answer the question.
#[test]
fn a_request_retires_the_open_setting() {
    for from_keyboard in [false, true] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.attach(advertising(
                snapshot(vec![], turn_one(), vec![]),
                settings(),
            ));
            h.choose();
            h.present();
            if from_keyboard {
                keys(h.cx, "shift-tab shift-tab enter");
            } else {
                let at = h.strip().settings[0].pair.center();
                h.click_at(at);
            }
            h.present();
            assert!(h.has_element("prompt-setting-menu"));
            h.send(DirectAgentOutput::PermissionRequested(three_way_ask(
                "request", None,
            )));
            assert!(!h.has_element("prompt-setting-menu"));
            keyboard(&mut h, "enter", true);
            assert!(h.sent().is_empty());
        });
    }
}

/// A fresh menu should scroll to the current choice, even when its name
/// collides with every other name. The ID is what Enter sends.
#[test]
fn a_long_setting_menu_starts_at_the_reported_id() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let ids: Vec<_> = (0..30).map(|i| format!("model{i}")).collect();
        let choices: Vec<_> = ids.iter().map(|id| (id.as_str(), "Shared")).collect();
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            models_with("model25", &choices),
        ));
        h.choose();
        h.pane_width(390.);
        h.present();
        let at = h.strip().settings[0].pair.center();
        h.click_at(at);
        h.present();
        let menu = h.element_bounds("prompt-setting-menu");
        h.pane_width(280.);
        h.present();
        assert!(h.element_bounds("prompt-setting-menu").size.width <= px(264.));
        h.pane_width(390.);
        h.present();
        assert_eq!(h.element_bounds("prompt-setting-menu"), menu);
        let selected = h.element_bounds(&format!("strip-{}", choice_row("model25")));
        assert!(selected.top() >= menu.top() && selected.bottom() <= menu.bottom());
        for _ in 0..5 {
            keys(h.cx, "down");
            h.present();
        }
        let first = h.element_bounds(&format!("strip-{}", choice_row("model0")));
        assert!(
            first.top() >= menu.top() && first.bottom() <= menu.bottom(),
            "{first:?} {menu:?}"
        );
        // The last row is not the end of the explanation. Page keys
        // must leave the arrow selection alone while revealing the note.
        keys(h.cx, "end");
        h.present();
        let note = h.element_bounds("setting-menu-note");
        assert!(note.bottom() <= menu.bottom() + px(1.), "{note:?} {menu:?}");
        keys(h.cx, "down enter");
        assert_eq!(h.sent(), [set_config("model", "model1")]);
    });
}

/// Withdrawal and reconnect can both put a new action under a held press.
/// Neither release can pick it, even when the replacement has the same name.
#[test]
fn a_setting_press_belongs_to_one_offer_on_one_connection() {
    for reconnect in [false, true] {
        with_real_text_system(|cx| {
            let mut h = harness(cx);
            let offer = |id| models_with("a", &[("a", "A"), (id, "B")]);
            let snapshot = || advertising(snapshot(vec![], None, vec![]), offer("b"));
            h.attach(snapshot());
            h.choose();
            h.type_in("Keep me");
            h.present();
            let target = h.strip().settings[0].pair.center();
            h.click_at(target);
            h.present();
            let at = h
                .element_bounds(&format!("strip-{}", choice_row("b")))
                .center();
            h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
            if reconnect {
                h.fake().drop_proven_link();
                h.fake().attach();
                deliver(&mut h.fake(), snapshot());
                h.fake().replay_complete();
                settle(h.cx);
            } else {
                h.send(DirectAgentOutput::SessionMetaUpdated(offer("replacement")));
            }
            h.present();
            h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
            settle(h.cx);
            assert!(!h.has_element("prompt-setting-menu"));
            assert!(h.sent().is_empty());
            assert_eq!(
                h.read(|view, cx| view.draft(cx)).as_deref(),
                Some("Keep me")
            );
            if !reconnect {
                assert_eq!(
                    test_support::label(h.cx, REFUSAL_ID).as_deref(),
                    Some(super::super::view::PICK_WITHDRAWN_TEXT)
                );
            }
        });
    }
}

/// A diagonal crossing can leave the anchor before entering the menu.
/// Switching fields during that grace period must not restart the dwell.
#[test]
fn a_preview_switches_immediately_and_survives_the_gap() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["A", "Low", "Default"]);
        h.choose();
        h.present();
        let strip = h.strip();
        h.rest_on(strip.settings[0].pair.center());
        advance(h.cx, Duration::from_millis(300));
        h.present();
        let model = h.element_bounds("prompt-setting-menu");
        h.rest_on(strip.settings[1].pair.center());
        h.present();
        let effort = h.element_bounds("prompt-setting-menu");
        assert!(effort.size.width < model.size.width);
        let mut gap = strip.settings[1].pair.center();
        gap.y = effort.bottom() + px(1.);
        h.rest_on(gap);
        advance(h.cx, Duration::from_millis(200));
        h.rest_on(effort.center());
        advance(h.cx, Duration::from_millis(300));
        assert!(h.has_element("prompt-setting-menu"));
        assert!(h.editor_focused());
        assert!(h.sent().is_empty());
    });
}

/// An effort shared by two models is current only for the old one.
/// The row for the new model must keep its pending mark until confirmation,
/// even when the two IDs are byte-for-byte identical.
#[test]
fn the_same_effort_on_a_new_model_is_still_a_pick() {
    with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        let mut meta = models_with("a", &[("a", "A"), ("b", "B")]);
        meta.mid_turn_behavior = MidTurnBehavior::Steer;
        meta.config_options[0].pending = Some("b".into());
        meta.config_options[1].pending = Some("low".into());
        meta.selection_phase = Some(SelectionPhase::NextStart);
        h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
        h.choose();
        h.present();
        let at = h.strip().settings[1].pair.center();
        h.click_at(at);
        h.present();
        let label = |h: &mut Harness<'_>| {
            test_support::label(
                h.cx,
                &format!(
                    "strip-{}-choice-effort-6-effort-low",
                    super::super::slash::MENU_ID
                ),
            )
            .unwrap()
        };
        assert!(label(&mut h).contains("Next turn"));
        assert!(!label(&mut h).contains("Current"));
        meta.config_options[0].current = "b".into();
        for option in &mut meta.config_options {
            option.pending = None;
        }
        meta.selection_phase = None;
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.present();
        assert!(label(&mut h).contains("Current"));
        assert!(h.sent().is_empty());
    });
}

/// A fast pointer skips the gap entirely. GPUI may deliver the panel's
/// enter before the setting's leave in that single move.
#[test]
fn a_direct_move_to_a_choice_keeps_the_preview_open() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["A", "Low", "Default"]);
        h.choose();
        h.present();
        let at = h.strip().settings[0].pair.center();
        h.rest_on(at);
        advance(h.cx, Duration::from_millis(300));
        h.present();
        let row = test_support::center(h.cx, "prompt-setting-choice-0");
        h.rest_on(row);
        h.type_in("x");
        advance(h.cx, Duration::from_millis(350));
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("x"));
        h.present();
        assert!(h.has_element("prompt-setting-menu"));
        assert!(h.editor_focused());
    });
}

/// Selecting text in the editor is not a request to inspect a setting,
/// even when the drag pauses over the strip longer than the hover delay.
#[test]
fn dragging_out_of_the_editor_suppresses_the_setting_preview() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["A", "Low", "Default"]);
        h.choose();
        h.type_in("Select these words");
        h.present();
        let start = h.element_bounds(COMPOSER_ID).center();
        let at = h.strip().settings[0].pair.center();
        h.cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        h.cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        advance(h.cx, Duration::from_millis(350));
        assert!(!h.has_element("prompt-setting-menu"));
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        h.rest_on(start);
        h.rest_on(at);
        advance(h.cx, Duration::from_millis(300));
        assert!(h.has_element("prompt-setting-menu"));
    });
}

/// A window losing activation leaves keyboard navigation in place. A hidden
/// session instead retires its menu and returns with working controls.
#[test]
fn a_setting_survives_app_switching_but_not_a_hidden_tab() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["A", "Low", "Default"]);
        h.choose();
        h.present();
        let at = h.strip().settings[0].pair.center();
        h.click_at(at);
        for active in [false, true] {
            h.cx.update(|_, cx| crate::ticker::set_active_override(Some(active), cx));
            h.present();
            assert!(h.has_element("prompt-setting-menu"));
        }
        let view = h.view.clone();
        h.cx.update(|_, cx| view.update(cx, |v, cx| v.tab_hidden(cx)));
        h.present();
        assert!(!h.has_element("prompt-setting-menu"));
        h.click_at(at);
        h.present();
        assert!(h.has_element("prompt-setting-menu"));
        assert!(h.sent().is_empty());
    });
}

/// The user must be able to read why an existing setting cannot be changed
/// without Enter falling through to the draft or a guessed default.
#[test]
fn an_empty_setting_opens_an_explanation() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            models_with("custom", &[]),
        ));
        h.choose();
        h.type_in("Keep this draft");
        h.present();
        keys(h.cx, "shift-tab shift-tab enter");
        h.present();
        assert!(h.has_element("prompt-setting-menu"));
        assert!(h.cx.debug_bounds("prompt-setting-choice-0").is_none());
        keyboard(&mut h, "enter", true);
        keys(h.cx, "end escape");
        assert!(h.sent().is_empty());
        assert_eq!(
            h.read(|v, cx| v.draft(cx)).as_deref(),
            Some("Keep this draft")
        );
    });
}

/// Claude reports its model but can't switch it while running. The user must still see what the session runs on,
/// and the way to change it has to read the same in the setting's menu as after a typed command. Showing the values
/// must not bring the two commands into the slash menu.
#[test]
fn claude_shows_settings_it_cannot_switch() {
    with_real_text_system(|cx| {
        let sessions = direct_sessions_for(LaunchHarness::ClaudeDirect);
        let mut h = harness_with_sessions(cx, sessions, vec![]);
        let values = ["claude-opus-5-6", "high"];
        let mut meta = reported([Some(values[0]), Some(values[1]), None]);
        for (option, value) in meta.config_options.iter_mut().zip(values) {
            option.current = value.into();
            option.choices.clear();
        }
        h.attach(advertising(snapshot(vec![], None, vec![]), meta));
        h.choose();
        h.present();
        assert_eq!(
            h.settings_shown(),
            [pair("Model", "claude-opus-5-6"), pair("Effort", "high")]
        );
        h.type_in("/");
        let rows = h.menu_rows();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert!(rows[0].contains("/clear"), "{rows:?}");
        h.type_in("model");
        keys(h.cx, "enter");
        assert!(
            test_support::label(h.cx, super::REFUSAL_ID)
                .unwrap()
                .contains("Restart with")
        );
        keys(h.cx, "ctrl-c");
        h.present();
        keys(h.cx, "shift-tab shift-tab enter");
        h.present();
        assert!(h.has_element("prompt-setting-menu"));
        let help = test_support::label(h.cx, "prompt-setting-help").unwrap();
        assert!(help.contains("Restart with…"), "{help}");
        assert!(help.contains("Current: claude-opus-5-6."), "{help}");
        assert!(h.sent().is_empty());
    });
}

/// After the menu disappears a second press lands on the transcript.
/// Put a real foldable heading underneath and prove a fresh click still works.
#[test]
fn a_double_click_picks_once_and_leaves_the_work_folded() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let events = vec![
            long_reply(80),
            DirectAgentOutput::ToolCallStarted {
                diff_totals: None,
                omitted_parts: 0,
                started_at_ms: None,
                id: "read".into(),
                kind: ToolKind::Read,
                title: "main.rs".into(),
                locations: vec![],
                body: vec![],
            },
            DirectAgentOutput::ToolCallFinished {
                exit_code: None,
                diff_totals: None,
                omitted_parts: 0,
                finished_at_ms: None,
                id: "read".into(),
                outcome: ToolOutcome::Completed,
                body: None,
            },
            tagged_reply(1),
        ];
        h.attach(advertising(snapshot(events, None, vec![]), settings()));
        h.choose();
        h.present();
        let target = h.strip().settings[0].pair.center();
        h.click_at(target);
        h.present();
        let choice = h.element_bounds(&format!("strip-{}", choice_row("carbon")));
        let heading = test_support::center(h.cx, "direct-agent-select-80");
        h.wheel(f32::from(choice.center().y - heading.y));
        h.present();
        let mut at = test_support::center(h.cx, "direct-agent-select-80");
        at.x = choice.center().x;
        assert!(choice.contains(&at));
        let folded = h.rows().len();
        h.rest_on(at);
        h.click_times(at, 2);
        assert_eq!(h.sent(), [set_config("model", "carbon")]);
        assert_eq!(h.rows().len(), folded);
        h.click_times(at, 1);
        assert_eq!(h.rows().len(), folded + 1);
    });
}

/// A small move while toggling a menu can look like leaving the button
/// to GPUI. Only physically leaving the target should rearm its preview.
#[test]
fn a_toggle_stays_closed_until_the_pointer_leaves() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["A", "Low", "Default"]);
        h.choose();
        h.present();
        let mut at = h.strip().settings[0].pair.center();
        h.rest_on(at);
        h.click_at(at);
        h.present();
        assert!(h.has_element("prompt-setting-menu"));
        h.cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        at.x += px(1.);
        h.cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        h.cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        h.rest_on(at);
        advance(h.cx, Duration::from_millis(350));
        assert!(!h.has_element("prompt-setting-menu"));
        let away = h.element_bounds(COMPOSER_ID).center();
        h.rest_on(away);
        h.rest_on(at);
        advance(h.cx, Duration::from_millis(300));
        assert!(h.has_element("prompt-setting-menu"));
    });
}

/// A refusal is not acceptance. Keep the confirmed pair and let a fresh
/// activation retry the exact same option without consuming the draft.
#[test]
fn a_refused_strip_pick_can_be_retried() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(snapshot(vec![], None, vec![]), settings()));
        h.choose();
        h.type_in("Keep this");
        for attempt in 0..2 {
            h.present();
            let at = h.strip().settings[0].pair.center();
            h.click_at(at);
            h.present();
            h.click_row(&format!("strip-{}", choice_row("carbon")));
            assert_eq!(h.sent(), [set_config("model", "carbon")]);
            if attempt == 0 {
                h.send(DirectAgentOutput::Notice {
                    kind: NoticeKind::InputRefused,
                    text: "Unavailable".into(),
                });
            }
            assert_eq!(h.settings_shown()[0], pair("Model", "Gemini 4 Neon"));
            assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("Keep this"));
        }
    });
}

/// Two identical long labels need their distinct IDs even when wrapped.
/// Neither the label nor the ID can reverse the surrounding menu text.
#[test]
fn duplicate_setting_names_keep_their_escaped_ids() {
    with_real_text_system(|cx| {
        let mut h = harness(cx);
        let name = format!("{}\u{202e}", "Long model ".repeat(12));
        let meta = models_with("a", &[("a", &name), ("b\u{200b}", &name)]);
        h.attach(advertising(snapshot(vec![], None, vec![]), meta));
        h.choose();
        h.pane_width(390.);
        h.present();
        let at = h.strip().settings[0].pair.center();
        h.click_at(at);
        h.present();
        let row = format!("strip-{}", choice_row("b\u{200b}"));
        let label = test_support::label(h.cx, &row).unwrap();
        assert!(
            label.contains("<U+202E>") && label.contains("b<U+200B>"),
            "{label}"
        );
        keys(h.cx, "down enter");
        assert_eq!(h.sent(), [set_config("model", "b\u{200b}")]);
    });
}

/// A model reported during work can be a one-turn reroute. It does not
/// name the next turn's effort list until the host confirms a pending pair.
#[test]
fn effort_does_not_attribute_choices_to_a_rerouted_model() {
    with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        let mut meta = models_with("a", &[("a", "Rerouted")]);
        meta.mid_turn_behavior = MidTurnBehavior::Steer;
        h.attach(advertising(
            snapshot(vec![], turn_one(), vec![]),
            meta.clone(),
        ));
        h.choose();
        h.present();
        let at = h.strip().settings[1].pair.center();
        h.click_at(at);
        h.present();
        assert_eq!(
            test_support::label(h.cx, "prompt-setting-menu").as_deref(),
            Some("Effort")
        );
        keys(h.cx, "escape");
        meta.selection_phase = Some(SelectionPhase::NextStart);
        meta.config_options[0].pending = Some("a".into());
        meta.config_options[1].pending = Some("high".into());
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.present();
        let cue = h.element_bounds("direct-agent-selection");
        assert!(cue.left() >= h.strip().settings[1].pair.right());
        assert!(!h.has_element("direct-agent-model-timing"));
    });
}
