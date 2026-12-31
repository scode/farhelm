//! The prompt strip identifies the session's agent and settings on the editor's top edge.
//!
//! The strip takes the place of both the editor's own rule and the line of settings that used to be under it
//! (R-QHC43). A picked command comes first while the menu is out of sight. Next come the agent, the model, the
//! effort and the permission mode. A host-accepted pick replaces the model and effort together. The reported pair stays
//! available in the menu and to assistive technology. When prompts are queued, their count stands at the far end.
//! A thin rule fills the gap, so the strip is the editor's edge at any width. The agent's context reading takes
//! only space the rule can spare once the rest of the strip fits.
//!
//! There is one strip. It is attached to the editor while the editor is in view. Where there is none to attach it to,
//! under an open form or once the agent takes no more prompts, the same strip stands alone at the bottom of the pane.
//!
//! ## Two shapes
//!
//! With room, each label stands before its value on one row. In a pane of [`STACK_AT`] or less, or where the row
//! doesn't fit, each label goes above its value. The labels are never cut: "Default" alone doesn't say which setting
//! is at its default. First take back the spacing and shrink the count. Then cut the picked command's name, and
//! then the values, longest first ([`Strip::fit`]). Where the selection qualifier would crowd out
//! the labels, it stays in the strip's accessible description alone. The launch name gives way last. Its mark can
//! move into the label row first. The group names the agent even when the whole segment has to disappear.
//!
//! The choice is made from the pane's width, never from the transcript's, which narrows when its scrollbar comes and
//! would make the strip's height and the scrollbar chase each other. Rows are made before the pane is laid out, so the
//! width is the last frame's. When it has changed enough to matter, the view draws again
//! ([`DirectAgentView::fit_composer`]). A view that has never been laid out has no width and takes one row. That is
//! seldom seen: until the agent's first snapshot there are no settings, and without settings the strip is one row at
//! any width.
//!
//! The strip's height is part of the editor's and the form's budgets, so [`StripFit`] is the one place that knows it.

use farhelm_proto::direct_agent::{ConfigOption, ContextSource, ContextUsage};
use gpui::{Bounds, PathBuilder};

use super::*;
use crate::assets::UI_FONT;

/// The queued prompts' count on the strip.
pub(crate) const QUEUED_ID: &str = "direct-agent-queued";
/// The editor's key hint, which can share a strip with the agent alone.
pub(crate) const HINT_ID: &str = "direct-agent-hint";
/// The elbow from the strip to the draft's first line.
pub(crate) const ELBOW_ID: &str = "direct-agent-elbow";
/// The pointed band carrying the launch identity and any settings.
pub(crate) const RIBBON_ID: &str = "direct-agent-ribbon";

/// The pane width, in pixels, at which every label stands above its value even if the row would fit.
const STACK_AT: f32 = 430.;

/// The least height of a strip of one row, spacing included.
const ROW_HEIGHT: f32 = 24.;

/// The room above and below the words of a strip of one row, and of one with stacked labels. A short pane takes it
/// back.
const ROW_PADDING: f32 = 2.;
const STACK_PADDING: f32 = 6.;

/// The size of the labels beside their values, and of everything small in a stacked strip. They are the app's own
/// words and keep the size of its controls, so large terminal text doesn't crowd out the values (R-Q52B9).
const LABEL_SIZE: Pixels = theme::metrics::TEXT_SM;
const SMALL_SIZE: Pixels = px(11.);

/// A line of [`SMALL_SIZE`] text.
const SMALL_LINE: f32 = 14.;

/// The largest size of a stacked strip's values in a pane too short for the usual spacing, and the line they are on.
/// That is the size of the compact controls, which the pinned warnings beside the strip have at every text size too.
/// Two lines at the largest text size would take the room of an answer or of the slash menu in the smallest pane.
const SHORT_SIZE: Pixels = theme::metrics::TEXT_MD;
const SHORT_LINE: f32 = 17.;

/// How many bytes of a value are measured. That is wider than any pane, so a value with more is cut either way.
const VALUE_MEASURED: usize = 4_096;

/// Between a label and its value on one row.
const LABEL_GAP: f32 = 6.;

/// The least of the rule that shows between the settings and the far end, and the space the far end keeps from it.
const RULE_LEAST: f32 = 6.;
const END_GAP: f32 = 6.;
const HINT_PADDING: f32 = 4.;

/// The pill for a picked command, named by the strip.
pub(crate) const PICK_ID: &str = "direct-agent-picked-command";
const PICK_GAP: f32 = 3.;
const PICK_PAD: f32 = 4.;
/// The pill keeps the menu's 13 px mark and room for `/…` when cut. Include the gap to the ribbon.
const PICK_SPACE: f32 = 13. + 2. * PICK_PAD + 2. * PICK_GAP;
const PICK_MIN: Pixels = px(PICK_SPACE + 18.);

const CONTEXT_ID: &str = "direct-agent-context";
const GAUGE_ID: &str = "direct-agent-context-gauge";
const SEGMENTS: usize = 8;

/// The editor's spacing from the strip above it and the pane's edge below it.
pub(super) const EDITOR_PADDING: (f32, f32) = (3., 9.);

/// Above and below a strip that stands alone.
pub(super) const STANDALONE_PADDING: f32 = 3.;

/// The elbow's stroke.
const ELBOW_STROKE: f32 = 2.;
/// Both the leading letter and the elbow use the draft gutter as their reference at any zoom.
const ELBOW_OFFSET: f32 = 0.26;

/// The spacing of the settings in pixels, and the size of what is drawn in it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spacing {
    /// Before the first label.
    first: f32,
    /// Before every other label.
    before: f32,
    /// After a value. The next setting's chevron is drawn here.
    after: f32,
    /// From the last value's spacing to the ribbon's tip.
    tail: f32,
    /// How far the ribbon's right end tapers.
    tip: f32,
    /// How far a chevron reaches left, up and down from its point.
    chevron: f32,
}

/// The spacing of the approved design, on one row, in a narrower pane, and with the ornament cut down to make room for
/// the values.
const FULL: Spacing = Spacing {
    first: 12.,
    before: 10.,
    after: 14.,
    tail: 9.,
    tip: 11.,
    chevron: 10.6,
};
const SNUG: Spacing = Spacing {
    first: 12.,
    before: 8.,
    after: 12.,
    ..FULL
};
const TIGHT: Spacing = Spacing {
    first: 6.,
    before: 4.,
    after: 6.,
    tail: 4.,
    tip: 6.,
    chevron: 5.,
};

/// Use the same spelling for a reported value, a pick and an unverified attempt. The host can shed
/// choices to fit a snapshot, so the exact ID may be the only name available.
pub(in crate::direct_agent) fn choice_label(option: Option<&ConfigOption>, id: &str) -> HostText {
    let name = option
        .and_then(|option| option.choices.iter().find(|choice| choice.id == id))
        .map_or(id, |choice| shown_name(&choice.name, id));
    HostText::from_host(name)
}

/// Farhelm's word for a setting and the agent's own name for its value.
struct Setting {
    command: Option<slash::Builtin>,
    label: &'static str,
    value: HostText,
    timing: Option<&'static str>,
    launch_bypass: bool,
    permission_current: Option<HostText>,
}

impl Setting {
    /// The value's id. The pair is named under [`Setting::pair_id`].
    fn value_id(&self) -> ElementId {
        ElementId::Name(format!("direct-agent-value-{}", self.label).into())
    }

    fn pair_id(&self) -> SharedString {
        setting_id(self.label)
    }

    fn sentence(&self) -> HostSentence {
        self.value_words(HostSentence::new(self.value_id()))
    }

    /// Keep Farhelm's launch warning outside the agent's text isolates
    /// in the visible, measured and spoken forms of the same value.
    fn value_words(&self, mut words: HostSentence) -> HostSentence {
        if self.launch_bypass {
            words = words.text("YOLO · ");
        }
        words.host(&self.value)
    }

    /// The room the value takes when it is drawn whole, in whole pixels.
    ///
    /// This measures the very text that is drawn, direction isolates included (R-V21EK). GPUI puts an ellipsis on text
    /// that is wider than its box, so a box measured without them would cut a value that fits, wherever they take room.
    fn value_width(&self, size: Pixels, window: &Window) -> Pixels {
        let face = gpui::TextStyle {
            font_family: TERMINAL_FONT.into(),
            font_weight: gpui::FontWeight::NORMAL,
            ..Default::default()
        };
        self.sentence()
            .shaped(&face, size, VALUE_MEASURED, window)
            .width
            .ceil()
    }

    /// What assistive technology hears for the pair, with the whole value however little of it is drawn.
    fn accessible_name(&self) -> SharedString {
        let mut words =
            self.value_words(HostSentence::new(self.pair_id()).text(format!("{}: ", self.label)));
        if self.label == PERMISSIONS
            && let Some(timing) = self.timing
        {
            words = words.text(format!(". {timing}."));
            if let Some(current) = &self.permission_current {
                words = words.text(" Current mode: ").host(current);
            }
        }
        words.accessible_name()
    }
}

const MODEL: &str = "Model";
const EFFORT: &str = "Effort";
/// The agent's mode. Every agent this surface draws today uses its modes for permissions alone. One whose modes mean
/// something else has to say so in its adapter before its mode may stand under this word (R-QHC43).
const PERMISSIONS: &str = "Permissions";

/// The id of the pair labeled `label`.
pub(crate) fn setting_id(label: &str) -> SharedString {
    format!("direct-agent-setting-{label}").into()
}

/// The mark and words of the row the user chose. Read them from the draft even if the agent no longer lists the row.
struct Pick {
    agent: slash::AgentOrigin,
    origin: slash::Origin,
    command: HostSentence,
    /// Include the origin in the accessible name and hover help even if the visible line only fits the command.
    words: HostSentence,
    /// Room for the whole pill in the strip's small label face, independent of the terminal text size.
    width: Pixels,
}

impl Pick {
    /// A choice has no mark of its own in the menu. Here the menu's gone, so name the command it belongs to as well.
    fn new(agent: slash::AgentOrigin, row: &slash::Entry, window: &Window) -> Self {
        let words = HostSentence::new("direct-agent-pick-words").text("/");
        let command = match row {
            slash::Entry::Restore(_) => words.text("clear"),
            slash::Entry::Builtin(command) => words.text(command.name()),
            slash::Entry::Agent { name, .. } => words.host(name),
            slash::Entry::Choice {
                command, id, name, ..
            } => slash::choice_words(words.text(command.name()).text(" "), id, name),
        };
        let origin = row.origin().unwrap_or(slash::Origin::Farhelm);
        let words = command
            .clone()
            .prepend_text(format!("{} ", agent.name(origin)));
        let face = gpui::TextStyle {
            font_family: UI_FONT.into(),
            ..Default::default()
        };
        let width = px(PICK_SPACE)
            + words
                .shaped(&face, SMALL_SIZE, VALUE_MEASURED, window)
                .width
                .ceil();
        Self {
            agent,
            origin,
            command,
            words,
            width,
        }
    }

    /// If even the owner's name would be cut, let the mark say whose it is and give the command the remaining room.
    fn draw(
        self,
        width: Pixels,
        help: bool,
        clearance: Option<Rc<crate::components::HelpClearance>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (icon, ink) = self.agent.mark(self.origin, false, &theme::DARK);
        let words = self.words;
        let help = help.then(|| {
            HoverHelp::sentence(words.clone().with_id("direct-agent-pick-help")).avoiding(clearance)
        });
        let prefix = text_width(
            window,
            UI_FONT,
            format!("{} /…", self.agent.name(self.origin)).into(),
            SMALL_SIZE,
            gpui::FontWeight::NORMAL,
        );
        let room = width - px(PICK_SPACE);
        let visible = if width < self.width && room < prefix {
            self.command
        } else {
            words
        };
        let pill = div()
            .id(PICK_ID)
            .flex_none()
            .flex()
            .items_center()
            .gap(px(PICK_GAP))
            .mr(px(PICK_GAP))
            .px(px(PICK_PAD))
            .rounded_full()
            .bg(theme::color(theme::DARK.bg_0))
            .font_family(UI_FONT)
            .text_size(SMALL_SIZE)
            .line_height(px(SMALL_LINE))
            .text_color(theme::color(theme::DARK.fg_1))
            .child(crate::components::command_glyph(icon, ink))
            .child(
                div()
                    .flex_none()
                    .w(room)
                    .truncate()
                    .child(visible.named_by_parent()),
            );
        with_hover_help(
            pill,
            &PICK_ID.into(),
            help.as_ref(),
            false,
            None,
            window,
            cx,
        )
        .into_any_element()
    }
}

const AGENT_ID: &str = "prompt-agent";
const MARK_SIZE: f32 = 15.;
const MARK_GAP: f32 = 6.;

/// The stacked shape already has a label line. Moving the mark there costs no extra height.
#[derive(Clone, Copy, Debug, PartialEq)]
enum MarkPosition {
    Beside,
    Above,
    Hidden,
}

/// Only the visual segment participates in fitting. The accessible name always comes from the launch.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AgentFit {
    name: &'static str,
    /// Room for the name alone, before the mark and the join.
    width: Pixels,
    mark: MarkPosition,
}

impl AgentFit {
    /// After taking back the mark, keep a recognizable prefix or leave the whole segment out.
    /// The last few pixels are more useful to a setting or the command than to a bare ellipsis.
    fn shortened(mut self, excess: Pixels, size: Pixels, window: &Window) -> Option<Self> {
        if excess > px(0.) {
            self.mark = MarkPosition::Hidden;
            self.width -= excess.ceil();
            // The strip uses the terminal's fixed-width face. Leave two letters before the ellipsis.
            if self.width < terminal_width(window, "XX…".into(), size, gpui::FontWeight::BOLD) {
                return None;
            }
        }
        Some(self)
    }

    /// The extra room in front of the settings, accounting for the first label's change of inset.
    /// With no settings the segment itself closes the ribbon, including its pointed end.
    fn extra(self, spacing: Spacing, inset: Pixels, alone: bool) -> Pixels {
        let join = if alone {
            spacing.tail
        } else {
            spacing.before - spacing.first
        };
        let mark = if self.mark == MarkPosition::Beside {
            MARK_SIZE + MARK_GAP
        } else {
            0.
        };
        inset + self.width + px(mark + spacing.after + join)
    }
}

/// What the strip says in this frame.
pub(super) struct Strip {
    pick: Option<Pick>,
    agent: slash::AgentOrigin,
    settings: Vec<Setting>,
    description: Option<SharedString>,
    /// `2 queued`, or nothing.
    queued: Option<String>,
    /// The editor's keys, only where there is no pick, setting or queue to show.
    hint: Option<&'static str>,
    context: Option<ContextUsage>,
    context_owner: &'static str,
    help: bool,
    clearance: Option<Rc<crate::components::HelpClearance>>,
}

/// How a [`Strip`] is laid out at one width and text size.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct StripFit {
    /// The pill including its gap to the settings. Zero when the menu speaks for the pick or there is no pick.
    pick: Pixels,
    agent: Option<AgentFit>,
    /// Follow the center of the elbow's stroke as the terminal text size changes.
    inset: Pixels,
    /// Each label is above its value.
    stacked: bool,
    /// Use the smaller control text for the count before cutting the command or any setting.
    queued_small: bool,
    spacing: Option<Spacing>,
    /// Pending permissions and model choices have independent lifetimes.
    show_timing: bool,
    /// The width of each value, and of the label over it in a stacked strip.
    cells: Vec<Pixels>,
    /// The size of the values and the count unless it uses the smaller control text.
    text: Pixels,
    /// The height of the strip's words alone and with its spacing.
    height: (Pixels, Pixels),
    /// None leaves the exact reading accessible on the rule.
    context: Option<ContextFit>,
}

/// Room for the percentage, with the gauge only where all eight segments fit (R-3VV6W).
#[derive(Clone, Copy, Debug, PartialEq)]
struct ContextFit {
    cell: Pixels,
    gauge: bool,
    segment: Pixels,
    gap: Pixels,
    /// The reading was invalidated since this frame was drawn, even if another has already arrived.
    withdraw_help: bool,
    /// A replacement can draw before the old owner's deferred dismissal.
    /// Give it a separate bounds tracker so it cannot revive a stale card.
    owner: &'static str,
}

impl ContextFit {
    /// Reserve room for the estimate mark even on a reported count. A change in source alone
    /// must leave the gauge in place. The caller allowed for the minimum rule and the usual
    /// gap to the queue count, if present.
    fn fit(spare: Pixels, text: Pixels, has_end: bool, window: &Window) -> Option<Self> {
        let width = |words: &'static str| {
            terminal_width(window, words.into(), text, gpui::FontWeight::NORMAL)
        };
        let cell = width("0");
        let extra = if has_end { cell - px(END_GAP) } else { px(0.) };
        let label = cell + width("Context ~100%") + extra;
        if spare < label {
            return None;
        }
        // Dimensions at the strip's default 13 px. Keep edges on whole pixels at other sizes too.
        let segment = (text * (5. / 13.)).round();
        let gap = (text * (2. / 13.)).round();
        let gauge = spare >= label + cell + segment * SEGMENTS as f32 + gap * (SEGMENTS - 1) as f32;
        Some(Self {
            cell,
            gauge,
            segment,
            gap,
            withdraw_help: false,
            owner: CONTEXT_ID,
        })
    }
}

/// Given a valid pair (R-MG4R6), widen before multiplying so even the last token of a
/// u64-sized window distinguishes 99% from 100%.
fn percent(usage: ContextUsage) -> usize {
    (100 * u128::from(usage.used) / u128::from(usage.size)) as usize
}

/// Round the *displayed* percentage to the nearest segment. Only an empty or full reading gets an empty or full bar.
fn filled(percent: usize) -> usize {
    match percent {
        0 => 0,
        100 => SEGMENTS,
        _ => ((percent * SEGMENTS + 50) / 100).clamp(1, SEGMENTS - 1),
    }
}

/// Hover and assistive technology get the same counts and the same qualification. Even when
/// the percentage rounds down to zero, keep the full numerator here.
fn context_label(usage: ContextUsage) -> SharedString {
    let grouped = |n: u64| {
        let mut digits = n.to_string();
        let len = digits.len();
        for offset in (3..len).step_by(3) {
            digits.insert(len - offset, ',');
        }
        digits
    };
    let (title, note) = match usage.source {
        ContextSource::Reported => ("Context", ""),
        ContextSource::CodexEstimate => ("Estimated context", ""),
        ContextSource::ClaudeEstimate => (
            "Estimated context",
            ". Based on Claude’s effective context window.",
        ),
    };
    format!(
        "{title} · {} of {} tokens{note}",
        grouped(usage.used),
        grouped(usage.size)
    )
    .into()
}

/// A single hover target and accessible label. The counts stay frozen while open, but a request that arrives
/// under the pointer still gets its space back.
fn context_reading(
    usage: ContextUsage,
    fit: ContextFit,
    text: Pixels,
    help: bool,
    clearance: Option<Rc<crate::components::HelpClearance>>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let percent = percent(usage);
    let color = match percent {
        // The terminal's bright red has too little contrast against its own background at the strip's text size.
        90.. => theme::color(theme::DARK.danger),
        75.. => tone_color(Tone::Warning),
        _ => tone_color(Tone::Dim),
    };
    let label = context_label(usage);
    let marker = match usage.source {
        ContextSource::Reported => "",
        ContextSource::CodexEstimate | ContextSource::ClaudeEstimate => "~",
    };
    let group = div()
        .id(CONTEXT_ID)
        .debug_selector(|| CONTEXT_ID.into())
        .role(Role::Label)
        .aria_label(label.clone())
        .flex_none()
        .ml(fit.cell)
        .flex()
        .items_center()
        .gap(fit.cell)
        .whitespace_nowrap()
        .text_color(color)
        .when(fit.gauge, |group| {
            let lit = filled(percent);
            group.child(
                div()
                    .debug_selector(|| GAUGE_ID.into())
                    .flex_none()
                    .flex()
                    .gap(fit.gap)
                    .children((0..SEGMENTS).map(|i| {
                        div()
                            .w(fit.segment)
                            .h((text * (9. / 13.)).round())
                            .rounded(px(1.))
                            .bg(if i < lit {
                                color
                            } else {
                                theme::color(theme::DARK.border)
                            })
                    })),
            )
        })
        .child(format!("Context {marker}{percent}%"));
    let help = help.then(|| HoverHelp::tooltip(label).avoiding(clearance));
    with_hover_help(
        group,
        &fit.owner.into(),
        help.as_ref(),
        false,
        None,
        window,
        cx,
    )
    .into_any_element()
}

impl StripFit {
    /// Stream delivery has no window. Save the withdrawal on the last drawn meter so the
    /// next frame can dismiss its hover even if a new reading already fits there.
    pub(super) fn withdraw_context_help(&mut self) {
        if let Some(context) = &mut self.context {
            context.withdraw_help = true;
        }
    }

    /// Withdraw help in the frame the pill or context group goes away. A request may arrive in that same batch.
    pub(super) fn replace(&mut self, next: Self, window: &mut Window, cx: &mut App) {
        if let Some(old) = self.context
            && (old.withdraw_help || next.context.is_none())
        {
            crate::components::withdraw_hover_help(old.owner, window, cx);
        }
        if self.pick > px(0.) && next.pick == px(0.) {
            crate::components::withdraw_hover_help(PICK_ID, window, cx);
        }
        if self.agent.is_some()
            && self.agent.map(|agent| agent.name) != next.agent.map(|agent| agent.name)
        {
            crate::components::withdraw_hover_help(AGENT_ID, window, cx);
        }
        *self = next;
    }

    /// The strip's height, with its spacing or, in a short pane, without.
    pub(super) fn height(&self, padded: bool) -> Pixels {
        if padded { self.height.1 } else { self.height.0 }
    }
}

/// The widths of a strip's words at one text size, without any spacing.
struct Measured {
    /// Each setting's label beside its value, the same label above it, and the value.
    settings: Vec<(Pixels, Pixels, Pixels)>,
    agent: Option<AgentFit>,
    /// The queue count in the strip's usual face and the smaller control face. Both are zero for an empty queue.
    queued: Pixels,
    queued_small: Pixels,
}

/// The line of a stacked value of this size. It has the spacing of the design at the default size, and at the largest
/// still enough for a letter's descender. No text as small as [`SHORT_SIZE`] needs more than [`SHORT_LINE`].
fn value_line(text: Pixels) -> Pixels {
    let line = (text * 1.4).ceil();
    if text > SHORT_SIZE {
        line
    } else {
        line.min(px(SHORT_LINE))
    }
}

/// Divide `room` among values that want `wanted[i].1` but may not go below their label's `wanted[i].0`, cutting the
/// longest first: every value keeps what it wants up to one common width. Where not even the labels fit, they keep
/// their widths, since a cut label no longer says what its value is.
fn share(room: Pixels, wanted: &[(Pixels, Pixels)]) -> Vec<Pixels> {
    let at = |most: Pixels| {
        wanted
            .iter()
            .map(move |(label, value)| (*value).min(most).max(*label))
    };
    let total = |most: Pixels| at(most).fold(px(0.), |sum, width| sum + width);
    let (mut low, mut high) = (px(0.), room.max(px(0.)));
    if total(high) <= room {
        return at(high).collect();
    }
    // The total grows with the common width, so halve the range. Ten halvings of a pane's width leave less than a pixel
    // or two, and the ones after that cost nothing.
    for _ in 0..16 {
        let middle = (low + high) / 2.;
        if total(middle) <= room {
            low = middle;
        } else {
            high = middle;
        }
    }
    at(low.floor()).collect()
}

impl Strip {
    /// The elbow starts below the pill or ribbon. Without either it comes from the middle of the rule.
    pub(super) fn has_leading_item(&self) -> bool {
        self.pick.is_some() || self.agent.short_name().is_some() || !self.settings.is_empty()
    }

    fn measure(&self, secondary: Pixels, window: &Window) -> Measured {
        let small = |text: &str| {
            text_width(
                window,
                UI_FONT,
                text.to_owned().into(),
                SMALL_SIZE,
                gpui::FontWeight::MEDIUM,
            )
        };
        Measured {
            agent: self.agent.short_name().map(|name| AgentFit {
                name,
                width: terminal_width(window, name.into(), secondary, gpui::FontWeight::BOLD),
                mark: MarkPosition::Beside,
            }),
            settings: self
                .settings
                .iter()
                .map(|setting| {
                    (
                        text_width(
                            window,
                            UI_FONT,
                            setting.label.into(),
                            LABEL_SIZE,
                            gpui::FontWeight::MEDIUM,
                        ),
                        small(setting.label),
                        setting.value_width(secondary, window),
                    )
                })
                .collect(),
            queued: self.queued.as_ref().map_or(px(0.), |words| {
                terminal_width(
                    window,
                    words.clone().into(),
                    secondary,
                    gpui::FontWeight::NORMAL,
                )
            }),
            queued_small: self.queued.as_deref().map_or(px(0.), small),
        }
    }

    /// Lay the strip out for a pane `width` wide. The far end's room is set aside first, so a long value never pushes
    /// the queue's count out of the pane. `padded` says whether the pane has room for the usual spacing. It decides
    /// neither the shape nor the two heights, so that the answer can depend on both.
    pub(super) fn fit(
        &self,
        width: Pixels,
        metrics: CellMetrics,
        padded: bool,
        window: &Window,
    ) -> StripFit {
        let secondary = secondary_size(metrics);
        let row = (
            metrics.line_height().max(px(17.)),
            (metrics.line_height() + px(ROW_PADDING)).max(px(ROW_HEIGHT)),
        );
        let short = secondary.min(SHORT_SIZE);
        let stack = (
            px(SMALL_LINE) + value_line(short),
            px(SMALL_LINE) + value_line(secondary) + px(STACK_PADDING),
        );
        // Before the first layout there is no width yet. The row is what most panes end up with.
        let room = if width > px(0.) {
            width - px(2. * PANE_PADDING)
        } else {
            px(f32::MAX)
        };
        let end = |width: Pixels| {
            px(RULE_LEAST)
                + if width > px(0.) {
                    width + px(END_GAP)
                } else {
                    px(0.)
                }
        };
        let context = |spare, text| {
            self.context.filter(|_| width > px(0.))?;
            let mut fit = ContextFit::fit(spare, text, self.queued.is_some(), window)?;
            fit.owner = self.context_owner;
            Some(fit)
        };
        let pick = self.pick.as_ref().map_or(px(0.), |pick| pick.width);
        let measured = self.measure(secondary, window);
        let inset = metrics.char_width() * 2. * ELBOW_OFFSET + px(ELBOW_STROKE / 2.);
        let extra = |agent: Option<AgentFit>, spacing| {
            agent.map_or(px(0.), |agent| {
                agent.extra(spacing, inset, self.settings.is_empty())
            })
        };
        if self.settings.is_empty() {
            // The hint may truncate. It never competes with a pick or queue count, but like
            // either of them it gets room before the optional context reading.
            let hint = self.hint.map_or(px(0.), |words| {
                metrics.char_width() * 2.
                    + px(2. * HINT_PADDING)
                    + terminal_width(window, words.into(), secondary, gpui::FontWeight::NORMAL)
            });
            let mut agent = measured.agent;
            let mut spacing = FULL;
            if pick + hint + extra(agent, spacing) + end(measured.queued) > room {
                spacing = TIGHT;
            }
            let queued_small =
                self.queued.is_some() && pick + extra(agent, spacing) + end(measured.queued) > room;
            let count = if queued_small {
                measured.queued_small
            } else {
                measured.queued
            };
            let spare = room - end(count);
            // A pill and a queue can both precede the first settings snapshot. There is
            // no label row to take the mark, so reclaim its width before cutting the name.
            let budget = spare - pick.min(PICK_MIN);
            if extra(agent, spacing) > budget {
                agent = agent.and_then(|mut identity| {
                    identity.mark = MarkPosition::Hidden;
                    identity.shortened(extra(Some(identity), spacing) - budget, secondary, window)
                });
            }
            let spare = spare - extra(agent, spacing);
            let pick = pick.min(spare.max(PICK_MIN));
            return StripFit {
                pick,
                agent,
                inset,
                spacing: agent.map(|_| spacing),
                height: row,
                queued_small,
                text: secondary,
                context: context(spare - hint - pick, secondary),
                ..StripFit::default()
            };
        }
        let timing = self
            .settings
            .iter()
            .filter_map(|setting| setting.timing)
            .fold(px(0.), |width, words| {
                width
                    + px(LABEL_GAP)
                    + text_width(
                        window,
                        UI_FONT,
                        words.into(),
                        SMALL_SIZE,
                        gpui::FontWeight::MEDIUM,
                    )
            });
        let around =
            |spacing: Spacing| {
                let count = self.settings.len() as f32;
                px(spacing.first
                    + (count - 1.) * spacing.before
                    + count * spacing.after
                    + spacing.tail)
            };
        let with_status = |spacing: Spacing| around(spacing) + timing;
        let sum = |widths: &[Pixels]| widths.iter().fold(px(0.), |sum, width| sum + *width);

        if width > px(STACK_AT) || width == px(0.) {
            let cells: Vec<Pixels> = measured
                .settings
                .iter()
                .map(|(_, _, value)| *value)
                .collect();
            let labels = measured
                .settings
                .iter()
                .fold(px(0.), |sum, (label, _, _)| sum + *label + px(LABEL_GAP));
            let words = pick + labels + sum(&cells) + end(measured.queued);
            for spacing in [FULL, SNUG] {
                let occupied = words + with_status(spacing) + extra(measured.agent, spacing);
                if occupied <= room {
                    return StripFit {
                        pick,
                        agent: measured.agent,
                        inset,
                        stacked: false,
                        queued_small: false,
                        spacing: Some(spacing),
                        show_timing: true,
                        cells,
                        text: secondary,
                        height: row,
                        context: context(room - occupied, secondary),
                    };
                }
            }
        }

        let text = if padded { secondary } else { short };
        let measured = if text == secondary {
            measured
        } else {
            self.measure(text, window)
        };
        let wanted: Vec<(Pixels, Pixels)> = measured
            .settings
            .iter()
            .map(|(_, label, value)| (*label, *value))
            .collect();
        let whole: Vec<Pixels> = wanted
            .iter()
            .map(|(label, value)| (*label).max(*value))
            .collect();
        let above = measured.agent.map(|agent| AgentFit {
            mark: MarkPosition::Above,
            ..agent
        });
        for (spacing, queued_small, count, agent) in [
            (SNUG, false, measured.queued, measured.agent),
            (TIGHT, false, measured.queued, measured.agent),
            (TIGHT, false, measured.queued, above),
            (TIGHT, true, measured.queued_small, above),
        ] {
            let occupied =
                pick + sum(&whole) + with_status(spacing) + end(count) + extra(agent, spacing);
            if occupied <= room {
                return StripFit {
                    pick,
                    agent,
                    inset,
                    stacked: true,
                    queued_small,
                    spacing: Some(spacing),
                    show_timing: true,
                    cells: whole,
                    text,
                    height: stack,
                    context: context(room - occupied, text),
                };
            }
        }
        // The settings get their full widths before the command gets more than its mark and an ellipsis.
        // A qualifier can give way, but never a label, the queue count or the command mark.
        // Keep its words in the accessible description even at the pane's width floor.
        let minimum = wanted
            .iter()
            .fold(pick.min(PICK_MIN), |sum, (label, _)| sum + *label);
        let mut available = room - with_status(TIGHT) - end(measured.queued_small);
        let show_timing = available >= minimum + extra(above, TIGHT);
        if !show_timing {
            available = room - around(TIGHT) - end(measured.queued_small);
        }
        let excess = minimum + extra(above, TIGHT) - available;
        let agent = above.and_then(|agent| agent.shortened(excess, text, window));
        available -= extra(agent, TIGHT);
        let pick = pick.min((available - sum(&whole)).max(PICK_MIN));
        StripFit {
            pick,
            agent,
            inset,
            stacked: true,
            queued_small: true,
            spacing: Some(TIGHT),
            show_timing,
            cells: share(available - pick, &wanted),
            text,
            height: stack,
            context: None,
        }
    }

    /// Center the launch name across both rows unless its decorative mark takes the label row.
    /// Its hover help must leave the same room for answers as the rest of the strip's help.
    fn identity(
        &self,
        agent: AgentFit,
        fit: &StripFit,
        spacing: Spacing,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let above = agent.mark == MarkPosition::Above;
        let mark = (agent.mark != MarkPosition::Hidden).then(|| {
            let (icon, ink) = self.agent.mark(slash::Origin::Agent, false, &theme::DARK);
            // A stacked mark must fit the label line even when the pane has shed its padding.
            let size = px(if above { SMALL_LINE } else { MARK_SIZE });
            div()
                .debug_selector(|| "prompt-agent-mark".into())
                .flex_none()
                .size(size)
                .child(
                    gpui::svg()
                        .path(icon.path())
                        .size(size)
                        .text_color(theme::color(ink)),
                )
        });
        let name = div()
            .flex_none()
            .w(agent.width)
            .font_weight(gpui::FontWeight::BOLD)
            .text_color(theme::color(theme::PROMPT_ACCENT))
            .when(fit.stacked, |name| name.line_height(value_line(fit.text)))
            .truncate()
            .child(agent.name);
        let alone = self.settings.is_empty();
        let segment = div()
            .id(AGENT_ID)
            .debug_selector(|| AGENT_ID.into())
            .relative()
            .flex_none()
            .h_full()
            .pl(fit.inset)
            .pr(px(spacing.after + if alone { spacing.tail } else { 0. }))
            .flex()
            .items_center()
            .child(
                canvas(
                    |_, _, _| (),
                    move |mut bounds, (), window, _| {
                        // The inset chevron's point stands two pixels into the next setting.
                        if !alone {
                            bounds.size.width += px(2.);
                        }
                        let tip = if alone { spacing.tip } else { spacing.chevron };
                        paint_ground(bounds, tip, None, theme::PROMPT_AGENT, window);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .map(|segment| {
                if above {
                    segment
                        .flex_col()
                        .justify_center()
                        .children(mark)
                        .child(name)
                } else {
                    segment
                        .flex_row()
                        .gap(px(MARK_GAP))
                        .child(name)
                        .children(mark)
                }
            });
        let help = self
            .help
            .then(|| HoverHelp::tooltip(agent.name).avoiding(self.clearance.clone()));
        with_hover_help(
            segment,
            &AGENT_ID.into(),
            help.as_ref(),
            false,
            None,
            window,
            cx,
        )
        .into_any_element()
    }

    /// Draw the strip, `height` tall, across the pane. `gutter` is the draft's, which the rule crosses before a key
    /// hint so that the elbow has something to come from.
    pub(super) fn draw(
        self,
        targets: settings_menu::Targets,
        fit: &StripFit,
        height: Pixels,
        gutter: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let rule = || div().h(px(1.)).bg(theme::color(theme::DARK.border));
        let ribbon = fit.spacing.map(|spacing| {
            let identity = fit
                .agent
                .map(|agent| self.identity(agent, fit, spacing, window, cx));
            ribbon(
                identity,
                &self.settings,
                fit,
                spacing,
                height,
                targets,
                window,
            )
        });
        let queued = self.queued.map(|words| {
            div()
                .id(QUEUED_ID)
                .debug_selector(|| QUEUED_ID.into())
                .role(Role::Label)
                .aria_label(words.clone())
                .flex_none()
                .ml(fit.context.map_or(px(END_GAP), |fit| fit.cell))
                .whitespace_nowrap()
                .when(fit.queued_small, |count| {
                    count
                        .font_family(UI_FONT)
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_size(SMALL_SIZE)
                        .line_height(px(SMALL_LINE))
                })
                .child(words)
        });
        let line = rule()
            .flex_1()
            .min_w(px(RULE_LEAST))
            .id("direct-agent-rule")
            .when_some(
                self.context.filter(|_| fit.context.is_none()),
                |line, usage| line.role(Role::Label).aria_label(context_label(usage)),
            );
        // The pill speaks for the command owner, which may differ from the session agent.
        // Name both in reading order even if space hides all or part of either.
        let name = match (self.pick.as_ref(), self.agent.short_name()) {
            (Some(pick), Some(agent)) => {
                Some(pick.words.clone().text(", ").text(agent).accessible_name())
            }
            (None, Some(agent)) => Some(agent.into()),
            (Some(pick), None) => Some(pick.words.accessible_name()),
            (None, None) => self.description.as_ref().map(|_| "Prompt settings".into()),
        };
        let pill = self
            .pick
            .map(|pick| pick.draw(fit.pick, self.help, self.clearance.clone(), window, cx));
        let reading = self.context.zip(fit.context).map(|(usage, context)| {
            context_reading(
                usage,
                context,
                fit.text,
                self.help,
                self.clearance,
                window,
                cx,
            )
        });
        div()
            .id(STATUS_ID)
            .debug_selector(|| STATUS_ID.into())
            .when_some(name, |strip, name| strip.role(Role::Group).aria_label(name))
            .when_some(self.description, |strip, text| strip.aria_description(text))
            .flex_none()
            .w_full()
            .h(height)
            .px(px(PANE_PADDING))
            .flex()
            .flex_row()
            .items_center()
            .overflow_hidden()
            .text_size(fit.text)
            .text_color(tone_color(Tone::Dim))
            .children(pill)
            .children(ribbon)
            .when_some(self.hint, |strip, hint| {
                strip.child(rule().flex_none().w(gutter)).child(
                    div()
                        .min_w_0()
                        .px(px(HINT_PADDING))
                        .truncate()
                        .child(HostSentence::new(HINT_ID).text(hint)),
                )
            })
            .child(line)
            .children(reading)
            .children(queued)
            .into_any_element()
    }
}

/// Timing belongs to the setting's hit area. Keep each label and value together
/// when they stack, with no chevron between them and their timing cue.
fn ribbon(
    identity: Option<AnyElement>,
    settings: &[Setting],
    fit: &StripFit,
    spacing: Spacing,
    height: Pixels,
    targets: settings_menu::Targets,
    window: &mut Window,
) -> gpui::Div {
    let mut pairs = Vec::with_capacity(settings.len() + 1);
    let last = settings.len().saturating_sub(1);
    for (index, setting) in settings.iter().enumerate() {
        let qualifier = setting.timing.filter(|_| fit.show_timing);
        let another = settings[index + 1..]
            .iter()
            .any(|s| s.timing.is_some() && s.label != PERMISSIONS);
        let label = div()
            .flex_none()
            .whitespace_nowrap()
            .font_family(UI_FONT)
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(theme::color(theme::DARK.fg_dim))
            .child(setting.label);
        let value = div()
            .w(fit.cells.get(index).copied().unwrap_or_default())
            .whitespace_nowrap()
            .truncate()
            .font_weight(gpui::FontWeight::NORMAL)
            .text_color(tone_color(Tone::Plain))
            .child(setting.sentence().named_by_parent());
        let id = setting.pair_id();
        let pair = div()
            .id(ElementId::Name(id.clone()))
            .debug_selector(move || id.to_string())
            .relative()
            .flex_none()
            .h_full()
            .flex()
            .pl(px(if index == 0 && identity.is_none() {
                spacing.first
            } else {
                spacing.before
            }))
            .pr(px(spacing.after
                + if index == last && qualifier.is_none() {
                    spacing.tail
                } else {
                    0.
                }))
            .map(|pair| {
                if fit.stacked {
                    pair.flex_col()
                        .justify_center()
                        .child(label.text_size(SMALL_SIZE).line_height(px(SMALL_LINE)))
                        .child(value.line_height(value_line(fit.text)))
                } else {
                    pair.flex_row()
                        .items_center()
                        .gap(px(LABEL_GAP))
                        .child(label.text_size(LABEL_SIZE))
                        .child(value)
                }
            })
            .when(index > 0 || identity.is_some(), |pair| {
                pair.child(chevron(spacing.chevron, index == 0))
            });
        let joined = index > 0 || identity.is_some();
        let target = div()
            .id(ElementId::Name(
                format!("prompt-control-{}", setting.label).into(),
            ))
            .role(Role::Label)
            .aria_label(setting.accessible_name())
            .flex()
            .flex_none()
            .relative()
            .h_full()
            .items_center()
            .when_some(
                targets.highlight(setting.command, window),
                |target, edge| {
                    let tip = if index == last {
                        spacing.tip
                    } else {
                        spacing.chevron
                    };
                    let notch = joined.then_some(spacing.chevron);
                    target
                        .child(
                            canvas(
                                |_, _, _| (),
                                move |mut bounds, (), window, _| {
                                    // The inner join stands two pixels into the next field.
                                    // The final tip ends exactly at the ribbon boundary.
                                    if index != last {
                                        bounds.size.width += px(2.);
                                    }
                                    paint_ground(
                                        bounds,
                                        tip,
                                        notch,
                                        theme::DARK.control_hover,
                                        window,
                                    );
                                },
                            )
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full(),
                        )
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(theme::metrics::RADIUS_SM)
                                .right(px(tip))
                                .h(edge)
                                .bg(theme::color(theme::PROMPT_ACCENT)),
                        )
                },
            )
            .child(pair)
            .when_some(qualifier, |target, words| {
                target.child(
                    div()
                        .id(if setting.label == PERMISSIONS {
                            "direct-agent-permission-timing"
                        } else if another {
                            "direct-agent-model-timing"
                        } else {
                            "direct-agent-selection"
                        })
                        .relative()
                        .flex_none()
                        .h_full()
                        .flex()
                        .items_center()
                        .pr(px(LABEL_GAP + if index == last { spacing.tail } else { 0. }))
                        .whitespace_nowrap()
                        .font_family(UI_FONT)
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_size(SMALL_SIZE)
                        .line_height(px(SMALL_LINE))
                        .text_color(theme::color(theme::DARK.fg_dim))
                        .child(words),
                )
            });
        pairs.push(targets.bind(target, setting.command));
    }
    div()
        .debug_selector(|| RIBBON_ID.into())
        .relative()
        .flex_none()
        .h(height)
        .flex()
        .flex_row()
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, (), window, _| {
                    paint_ground(bounds, spacing.tip, None, theme::DARK.bg_0, window)
                },
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
        .children(identity)
        .children(pairs)
}

/// Every segment ends in a point. The first has a round leading edge,
/// and each subsequent highlight fits around the previous segment's point.
fn paint_ground(
    bounds: Bounds<Pixels>,
    tip: f32,
    notch: Option<f32>,
    color: theme::Token,
    window: &mut Window,
) {
    let round = theme::metrics::RADIUS_SM;
    let (left, top, right, bottom) = (bounds.left(), bounds.top(), bounds.right(), bounds.bottom());
    let shoulder = right - px(tip);
    let mut path = PathBuilder::fill();
    let start = notch.map_or(left + round, |reach| left + px(2.) - px(reach));
    path.move_to(point(start, top));
    path.line_to(point(shoulder, top));
    path.line_to(point(right, bounds.center().y));
    path.line_to(point(shoulder, bottom));
    path.line_to(point(start, bottom));
    if notch.is_some() {
        path.line_to(point(left + px(2.), bounds.center().y));
    } else {
        path.curve_to(point(left, bottom - round), point(left, bottom));
        path.line_to(point(left, top + round));
        path.curve_to(point(left + round, top), point(left, top));
    }
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, theme::color(color));
    }
}

/// The join after the agent outlines the green point at any height. Between settings the
/// smaller inset strokes can keep their fixed slope even in a stacked strip.
fn chevron(reach: f32, outline: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            // The point stands a little inside the setting it leads to, which centers the mark between the two words.
            let tip = point(bounds.left() + px(2.), bounds.center().y);
            let half = bounds.size.height / 2.;
            let arm = if outline {
                point(px(reach), half)
            } else {
                let inset = px(reach).min(half);
                point(inset, inset)
            };
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(tip - arm);
            path.line_to(tip);
            path.line_to(tip - point(arm.x, -arm.y));
            if let Ok(path) = path.build() {
                window.paint_path(path, theme::color(theme::DARK.border_sidebar_edge));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

impl DirectAgentView {
    /// What the strip says now (R-QHC43). Only host metadata can change the settings. The highlight in the
    /// menu and the choice in the draft say nothing about what the host accepted.
    /// The strip speaks only for the editor. A drawn slash menu has its own key hint (R-P8XKC).
    /// Dictation hides both because Escape cancels the recording first (R-Y35VV).
    pub(super) fn prompt_strip(&self, window: &Window, cx: &App) -> Strip {
        let meta = self.transcript.meta();
        let idle = self.transcript.turn().is_none();
        let selection = slash::Selection::from_meta(meta, idle);
        let model = slash::option_for(slash::Builtin::Model, meta);
        let effort = slash::option_for(slash::Builtin::Effort, meta);
        let current_model = model.map(|option| option.current.as_str());
        let current_effort = effort.map(|option| option.current.as_str());
        let (model_id, effort_id) = match selection {
            Some(pick) => (pick.model.or(current_model), pick.effort),
            None => (current_model, current_effort),
        };
        // A phase describes the whole pair, even when only one ID changed.
        // Split a known next pick only if this snapshot proves which IDs
        // differ. An earlier unverified attempt removes that evidence.
        let split = selection.is_some_and(|p| p.qualifier == Some("Next turn"))
            && meta.unverified.is_none()
            && current_model.is_some()
            && (effort_id.is_none() || current_effort.is_some())
            && (model_id != current_model || (effort_id.is_some() && effort_id != current_effort));
        let settings: Vec<Setting> = [
            (
                MODEL,
                Some(slash::Builtin::Model),
                model_id.map(|id| choice_label(model, id)),
            ),
            (
                EFFORT,
                Some(slash::Builtin::Effort),
                effort_id.map(|id| choice_label(effort, id)),
            ),
            match meta.permissions.as_deref() {
                Some(offer) => {
                    let value = offer
                        .pending
                        .as_ref()
                        .map(|p| p.choice.as_str())
                        .or(offer.current.as_deref())
                        .map_or("Unknown", |id| slash::permission_label(offer, id))
                        .to_owned();
                    (
                        PERMISSIONS,
                        Some(slash::Builtin::Permission),
                        Some(HostText::from_host(value)),
                    )
                }
                None => (PERMISSIONS, None, self.current_mode()),
            },
        ]
        .into_iter()
        .filter_map(|(label, command, value)| {
            let show_selection = if split {
                (label == MODEL && model_id != current_model)
                    || (label == EFFORT && effort_id != current_effort)
            } else {
                label == EFFORT || (label == MODEL && effort_id.is_none())
            };
            Some(Setting {
                launch_bypass: label == PERMISSIONS
                    && meta
                        .permissions
                        .as_ref()
                        .is_some_and(|o| o.summary.launch_bypass),
                command,
                label,
                value: value?,
                permission_current: meta
                    .permissions
                    .as_deref()
                    .filter(|_| label == PERMISSIONS)
                    .and_then(|offer| {
                        offer
                            .current
                            .as_deref()
                            .map(|id| HostText::from_host(slash::permission_label(offer, id)))
                    }),
                timing: if label == PERMISSIONS {
                    meta.permissions
                        .as_deref()
                        .filter(|offer| offer.pending.is_some())
                        .map(|offer| {
                            if slash::next_turn(offer) {
                                "Next turn"
                            } else {
                                "Pending"
                            }
                        })
                } else if show_selection {
                    selection.and_then(|pick| pick.qualifier)
                } else {
                    None
                },
            })
        })
        .collect();
        // A steer still addresses the running turn. Keep the reported settings available when the
        // strip shows another choice, unless the host could no longer verify them.
        let description = selection.map(|pick| {
            let mut words = HostSentence::new("direct-agent-selection-description");
            if let Some(status) = pick.qualifier {
                words = words.text(status).text(".");
            }
            if pick.explain {
                if pick.qualifier.is_some() {
                    words = words.text(" ");
                }
                words = words.text(slash::PICK_NOTE);
            }
            if !idle && meta.unverified.is_none() {
                words = slash::with_current(words.text(" "), meta);
            }
            words.accessible_name()
        });
        let held = self.transcript.held().len();
        let queued = (held > 0).then(|| format!("{held} queued"));
        let editable = !self.inert && !self.editor_locked(cx);
        // Use the same test as Enter. A popover can still be open when it has no room to draw a row. Its room
        // comes from the last prepaint, so the pill and hint follow a change of room on the next frame drawn.
        let hint_fits = settings.is_empty() && queued.is_none() && editable;
        let pick = self.slash.draft.kind.pick();
        let menu = (pick.is_some() || hint_fits)
            .then(|| self.slash_shown_open(window, cx))
            .flatten();
        let pick = pick
            .filter(|_| menu.is_none())
            .map(|row| Pick::new(self.agent, row, window));
        // Match voice_key_down. Escape can discard speech even while the microphone
        // opens, but after Send it belongs to the menu or editor again.
        let hint = (pick.is_none()
            && menu.is_none()
            && hint_fits
            && !self.compacting()
            && !crate::voice::controller::active(cx)
            && !self.blocking_question()
            && !self.dock_open()
            && self.busy_steer().is_none())
        .then(|| {
            if self.transcript.turn().is_some() {
                // Escape is offered only for a turn the transcript shows. The key can interrupt earlier (R-DBDAA).
                "Enter sends · Shift+Enter new line · Esc cancels the turn"
            } else {
                "Enter sends · Shift+Enter new line"
            }
        });
        Strip {
            pick,
            agent: self.agent,
            settings,
            description,
            queued,
            hint,
            // A reconnect keeps the old transcript until the new attachment supplies its own snapshot.
            context: self.transcript.meta().context.filter(|_| {
                self.is_live()
                    && self.ready()
                    && self.closed().is_none()
                    && !self.transcript.meta().compacting()
            }),
            // Alternate only for replacement within a frame. Ordinary
            // readings keep the same hover and its frozen counts.
            context_owner: match self.strip_fit.context {
                Some(old) if !old.withdraw_help => old.owner,
                Some(old) if old.owner == CONTEXT_ID => "direct-agent-context-replacement",
                _ => CONTEXT_ID,
            },
            help: !self.inert,
            clearance: self.context_clearance.clone(),
        }
    }

    /// The rounded line from the strip down into the draft's gutter and across to its first line. It says that the
    /// settings belong to the draft, and it is lit once the agent takes prompts (R-0STE1). It is no part of what the
    /// editor scrolls, so it stays at the top of a long draft.
    ///
    /// `strip` is the strip's height and `from_rule` whether there is no ribbon for the elbow to come out of.
    pub(super) fn elbow(&self, strip: Pixels, from_rule: bool, padded: bool) -> AnyElement {
        let gutter = self.gutter();
        let top = if from_rule {
            strip / 2.
        } else {
            strip - px(1.)
        };
        let above = if padded { EDITOR_PADDING.0 } else { 0. };
        // Across the middle of the line, where the letters are.
        let bottom = strip + px(above + ELBOW_STROKE / 2.) + self.metrics.line_height() / 2.;
        div()
            .debug_selector(|| ELBOW_ID.into())
            .absolute()
            .top(top)
            .h(bottom - top)
            .left(px(PANE_PADDING) + gutter * ELBOW_OFFSET)
            .w(gutter * 0.48)
            .border_color(if self.ready() {
                theme::color(theme::PROMPT_ACCENT)
            } else {
                tone_color(Tone::Dim)
            })
            .border_l(px(ELBOW_STROKE))
            .border_b(px(ELBOW_STROKE))
            .rounded_bl(px(6.).min(gutter * 0.4))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gauge reports the same rounded-down percentage as the text. A window one token short of full must
    /// still read 99%, even where converting the counts to floating point would lose that last token.
    #[test]
    fn context_uses_the_displayed_percent_and_reserves_the_endpoints() {
        for (used, size, expected, segments) in [
            (0, 100, 0, 0),
            (9, 1000, 0, 0),
            (1, 100, 1, 1),
            (189, 1000, 18, 1),
            (19, 100, 19, 2),
            (442_500, 1_048_576, 42, 3),
            (749, 1000, 74, 6),
            (75, 100, 75, 6),
            (899, 1000, 89, 7),
            (90, 100, 90, 7),
            (u64::MAX - 1, u64::MAX, 99, 7),
            (u64::MAX, u64::MAX, 100, 8),
        ] {
            let usage = ContextUsage::new(used, size).expect("valid pair");
            let shown = percent(usage);
            assert_eq!(
                (shown, filled(shown)),
                (expected, segments),
                "{used} of {size}"
            );
        }
    }

    /// The percentage can hide a small nonzero count. Hover and screen readers retain every digit, with separators
    /// even beyond the range real models currently use.
    #[test]
    fn context_label_groups_the_actual_counts() {
        let usage = ContextUsage::new(1_000, u64::MAX).expect("valid pair");
        assert_eq!(
            &*context_label(usage),
            "Context · 1,000 of 18,446,744,073,709,551,615 tokens"
        );
    }

    /// Why: a value cut before it has to be, or a label cut at all, is what the strip exists to avoid (R-QHC43).
    ///
    /// Spec: with room for everything each value keeps its width, or its label's if that is wider. Short of room the
    /// longest value alone gives way, then the longest two evenly. A value never goes below its label, and labels that
    /// don't fit keep their widths.
    #[test]
    fn the_longest_value_gives_way_first() {
        let share = |room: f32, wanted: &[(f32, f32)]| -> Vec<f32> {
            let wanted: Vec<_> = wanted.iter().map(|(l, v)| (px(*l), px(*v))).collect();
            super::share(px(room), &wanted)
                .into_iter()
                .map(f32::from)
                .collect()
        };
        let wanted = [(30., 200.), (30., 20.), (60., 100.)];
        assert_eq!(share(330., &wanted), [200., 30., 100.]);
        for (room, exact) in [
            (280., [150., 30., 100.]),
            (190., [80., 30., 80.]),
            (100., [30., 30., 60.]),
        ] {
            let given = share(room, &wanted);
            let total: f32 = given.iter().sum();
            for (given, exact) in given.iter().zip(exact) {
                assert!((given - exact).abs() <= 1., "{room}: {given} for {exact}");
            }
            assert!(total <= room.max(120.), "{room}: {total}");
        }
    }
}
