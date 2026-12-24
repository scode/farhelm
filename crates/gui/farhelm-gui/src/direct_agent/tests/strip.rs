//! The prompt strip as a user sees it (R-QHC43, R-P2FZ3): the agent's settings on the editor's top edge, the elbow that
//! ties them to the draft, and the block caret in it.
//!
//! What fits where is a matter of text widths, so the tests of the layout use the real text system. They read a frame
//! back as [`Drawn`], the strip's parts by position. Which hint the strip gives without settings, and what is in the
//! pane above it, is tested in `tests.rs`.

use farhelm_proto::direct_agent::QuestionRequest;
use gpui::{Bounds, Pixels, ScaledPixels};

use super::super::view::prompt_strip::{ELBOW_ID, HINT_ID, QUEUED_ID, RIBBON_ID, setting_id};
use super::super::view::question_dock::{DOCK_ID, IDLE_AFTER};
use super::*;
use crate::launcher::view_tests::with_real_text_system;
use crate::session_list::tests::texts_within;
use crate::terminal::TextSize;
use crate::theme;

/// The strip's words for each setting, in the order it shows them.
const LABELS: [&str; 3] = ["Model", "Effort", "Permissions"];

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

/// Where a frame drew the strip and what is on it.
#[derive(Clone, Debug, PartialEq)]
struct Drawn {
    pane: Bounds<Pixels>,
    strip: Bounds<Pixels>,
    ribbon: Option<Bounds<Pixels>>,
    settings: Vec<Placed>,
    /// The queue's count and the experimental mark.
    ends: Vec<Bounds<Pixels>>,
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
        for placed in &self.settings {
            assert!(placed.pair.left() >= from, "{case}: {self:?}");
            from = placed.pair.right();
            for words in [placed.label, placed.value] {
                assert!(inside(words, placed.pair), "{case}: {self:?}");
                assert!(inside(words, strip), "{case}: {self:?}");
            }
        }
        for end in &self.ends {
            assert!(end.left() > from, "{case}: {self:?}");
            assert!(inside(*end, strip), "{case}: {self:?}");
        }
        if let [queued, exp] = self.ends[..] {
            let beside = queued.right() <= exp.left();
            assert!(beside || queued.bottom() <= exp.top(), "{case}: {self:?}");
        }
        if self.settings.iter().any(|placed| placed.cut) {
            assert!(self.stacked(), "{case}: cut before stacking: {self:?}");
            let end = self
                .ends
                .iter()
                .map(|end| end.left())
                .fold(strip.right(), Pixels::min);
            // The least rule, the spacing before the far end, and what rounding each value down leaves.
            assert!(
                end - from <= px(6. + 6. + 5.),
                "{case}: cut with room to spare: {self:?}"
            );
        }
    }
}

impl Harness<'_> {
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
                let name = node.label.as_deref().unwrap_or_default().to_owned();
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

    /// The strip in a fresh frame.
    fn strip(&mut self) -> Drawn {
        let nodes = test_support::frame(self.cx);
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
        let ends = [QUEUED_ID, EXP_ID]
            .into_iter()
            .filter(|id| {
                nodes
                    .iter()
                    .any(|node| node.element_id.as_deref() == Some(id))
            })
            .map(|id| node_bounds(&nodes, id))
            .collect();
        Drawn {
            pane: node_bounds(&nodes, VIEW_ID),
            strip: node_bounds(&nodes, STATUS_ID),
            ribbon: self.cx.debug_bounds(RIBBON_ID),
            settings,
            ends,
        }
    }

    /// Set the text size, in points.
    fn zoom(&mut self, points: u8) {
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
/// reports, in that order, each under its label and in an element of its own whose name says both. With none there is
/// no ribbon, and the key hint stands, except while the surface is inert, since there is no editor for it to speak of.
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
        assert_eq!(test_support::drawn(h.cx, RIBBON_ID), chosen != 0);
        assert_eq!(h.has_element(HINT_ID), chosen == 0, "{given:?}");
        if chosen == 0 {
            h.set_inert(true);
            assert!(!h.has_element(HINT_ID), "inert");
            h.set_inert(false);
            assert!(h.has_element(HINT_ID), "no longer inert");
        }
    }
}

/// Why: the strip is one or two lines at any width, and what is on it must be readable or say that it was cut. Agents
/// choose their names, so those can be far wider than the pane (R-QHC43, R-3WZ1J).
///
/// Spec: from the narrowest pane to a wide one and back, at the smallest, the default and the largest text, with
/// ordinary, long, short, and blank or escaped names, 16 queued prompts or none, and the experimental mark: everything
/// is inside the strip and apart, no label is cut, and a value only once the labels are above the values and no room is
/// left. The names assistive technology gets are always whole. Drawing the frame again changes nothing, and neither
/// does the width the pane had before.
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
        let widths = [320., 405., 430., 431., 900.];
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
                    assert_eq!(drawn.settings.len(), 3, "{case}");
                    assert_eq!(
                        drawn.ends.len(),
                        if queued.is_empty() { 1 } else { 2 },
                        "{case}"
                    );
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

/// Why: the strip took the place of the editor's rules and of a padded line below the editor, and one point of doing so
/// was to give the room back to the conversation. A strip that grew by a few pixels with each fix would lose that.
///
/// Spec: at the default text size the strip is 24 px tall with each label beside its value, and 37 px with the labels
/// above, which short names switch to between 431 and 430 px. In a wide pane the strip and a draft of one line take at
/// least ten pixels less than what they replaced: two lines, their 28 px of padding, and two rules.
#[test]
fn the_strip_takes_less_room_than_what_it_replaced() {
    with_real_text_system(|cx| {
        let mut h = showing(cx, ["Neon", "Low", "Auto"]);
        for (width, stacked, height) in [
            (900., false, 24.),
            (431., false, 24.),
            (430., true, 37.),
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

/// Why: the settings are something to read, not controls. As tab stops they would stand between the user and the editor
/// (R-7Q1B1).
///
/// Spec: with all three settings shown, Shift+Tab goes from the editor to the transcript and Tab back to the editor and
/// then out of the surface.
#[gpui::test]
fn the_strip_adds_no_tab_stops(cx: &mut TestAppContext) {
    let mut h = showing(cx, ["Neon", "Low", "Auto"]);
    h.choose();
    keys(h.cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(h.cx).as_deref(),
        Some(TRANSCRIPT_STOP_ID)
    );
    keys(h.cx, "tab");
    assert!(h.editor_focused());
    keys(h.cx, "tab");
    assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(AFTER_ID));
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
/// typing leave the first line where it is and are counted on the pill. Pressing the pill shows the newest line, and
/// the strip, the editor and the whole draft are still there.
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
