//! The expanded approval card, drawn from the card model ([`super::model::Card`]).
//!
//! CONTRACT/agent-cli-approvals.md: the "Agent request" badge and the action as the heading, the waiting count and
//! shortcut, the compact From line with Copy ID, one aligned list of labelled facts (stacked in a narrow pane),
//! single-line values that scroll sideways within themselves, URLs and permission flags wrapping in full, commands and
//! prompts in bounded boxes that keep all their text, the Permissions chips, the notes, and the answer bar with Deny
//! apart at the right and the buttons wrapping in a narrow pane. A box or a sideways value that doesn't fit says how
//! much more there is (R-NXJE0), and so does the body, in a line above the answers (R-ZGZWJ); the old card did
//! neither. Ported from the old app's `ApprovalCard`, `Requester`, `CardDetail` and `PermissionChips` and their rules in
//! `app.css` (`.approval-card` and the rules after it, lines 8835-9147) at the reference commit.
//!
//! The region builds a [`Card`] from the pushed request and current custom agent registrations each time it draws
//! (R-PQBQ7). An answer in flight and the answer bar's pause arrive as [`CardState`]. Every value an agent wrote is
//! drawn as host text, each in its own element beside the app's words, never formatted into them, and one that can wrap
//! is a sentence of its own ([`wrapping`]).
//!
//! The card does not decide what an answer does: each answer button calls the region's `on_answer`, which sends it.
//!
//! NOTE: a press leaves the keyboard where the user put it (R-EN4P4). Every control added here has to opt in,
//! a button with [`Button::keeps_focus_on_press`], a scroll stop with [`focus::OnPress::Keep`].

use std::cell::Cell;
use std::rc::Rc;

use farhelm_proto::approvals::ApprovalAnswer;
use gpui::{
    AnyElement, App, Axis, ElementId, FocusHandle, FontWeight, InteractiveElement as _,
    IntoElement, ParentElement, RenderOnce, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled, Window, div, prelude::FluentBuilder as _, px, svg,
};

use super::model::{
    Answer, AnswerHelp, AnswerLabel, COPY, COPY_HELP, COPY_ID, Card, Chips, FROM_COPY_NAME,
    FROM_HOST, FROM_ID_LABEL, Fact, LeadNote, ON_HOST_ONLY, OWN_HOST_HELP, Requester, Shape, count,
    sentence_case,
};
use super::region::{BarWatch, bar_tracker};
use crate::actions::FOCUS_APPROVAL_SHORTCUT_NAME;
use crate::assets;
use crate::components::{
    Button, HoverHelp, More, MoreBelow, Ring, ScrollBox, StatusMark, Tier, copy_button, key_chip,
    more_mark, scroll_handle, scroll_stop_on_axis, units,
};
use crate::focus;
use crate::host_text::{self, HostSentence, HostText, Line};
use crate::theme::{self, Palette, metrics};

/// The card's widest: `min(660px, pane - 24px)` in the old layout script. The region applies the pane half.
pub const MAX_WIDTH: gpui::Pixels = px(660.);

/// At or below this card width labels stack above their values and the From line wraps (the old `@container
/// (max-width: 420px)` rule).
pub const NARROW_WIDTH: gpui::Pixels = px(420.);

/// A single frame's measurement. A missing value means the strip hasn't been laid out yet.
pub(super) type SummaryBounds = Rc<Cell<Option<gpui::Bounds<gpui::Pixels>>>>;

/// What the region knows that the request itself does not: where the card sits (its width and the waiting count) and
/// what the user did (an answer in flight or paused, and the last answer's refusal).
pub struct CardState {
    /// The card's width, for the narrow layout.
    pub width: gpui::Pixels,
    /// The fleet's waiting count, the collapsed requests included.
    pub waiting: usize,
    /// The answer bar is paused, or an answer to this request is in flight: every answer button is busy.
    pub busy: bool,
    /// The last answer's refusal, which leaves the request waiting.
    pub refusal: Option<HostText>,
    /// Scroll the body to the refusal as this frame is laid out. The region asks for it once per refusal, so that the
    /// user can scroll away again (R-ZGZWJ).
    pub reveal_refusal: bool,
    /// Where to record the heights of the fixed parts as they are drawn, for the region's placement; `None` where
    /// nothing places the card (tests, screenshot scenes).
    pub measure: Option<CardMeasure>,
    /// What starts the answers' pause again when they are drawn somewhere else, for the region; `None` where no pause
    /// runs (tests, screenshot scenes).
    pub bar_watch: Option<BarWatch>,
    /// Only a changed tab reading in a whole-region scroller needs a reveal. Capture the strip's own
    /// bounds so a wrapped answer bar can't displace the warning above the visible area.
    pub stop_summary_bounds: Option<SummaryBounds>,
    /// The body's scroll state, kept across frames by the region, through which a box Tab reaches below the body's fold
    /// is scrolled into view ([`crate::focus::scroll_region`]); `None` draws a plain scrolling body.
    pub body_scroll: Option<ScrollHandle>,
    /// In a short window the entire stack scrolls. A focused body
    /// keeps its stop but directs navigation to this outer handle.
    pub region_scroll: Option<ScrollHandle>,
    /// The region supplies Copy ID's handle so the shortcut and moves between cards land on the same harmless
    /// control (R-54J4H, R-613A0). Outside the region the button keeps its own handle.
    pub copy_id: Option<FocusHandle>,
}

/// The region reserves the last drawn heights of the header, From line and entire footer (R-83KZX).
/// The footer includes the overflow cue and, on Stop cards, the live tab summary (R-ZGZWJ).
/// A wrapped warning therefore takes space from the scrolling body before it can push the answers offscreen.
#[derive(Clone, Default)]
pub struct CardMeasure {
    header: Rc<Cell<gpui::Pixels>>,
    from: Rc<Cell<gpui::Pixels>>,
    answers: Rc<Cell<gpui::Pixels>>,
}

impl CardMeasure {
    /// What the card needs with its body at no height: the fixed parts, the card's top padding and border, and the
    /// gaps between its four rows.
    pub fn pinned(&self) -> gpui::Pixels {
        self.header.get() + self.from.get() + self.answers.get() + px(CARD_FRAME)
    }
}

/// The card's own frame around its rows: 12 pixels of top padding, three 8-pixel gaps between its four rows, and the
/// 2-pixel border above and below.
const CARD_FRAME: f32 = 12. + 3. * 8. + 2. * 2.;

/// What an answer button does when pressed: the region sends the answer.
pub type OnAnswer = Rc<dyn Fn(ApprovalAnswer, &mut Window, &mut App)>;

/// The old `.approval-card-row`'s label column.
const LABEL_WIDTH: gpui::Pixels = px(112.);

/// The card's text size: the old page's default, which `.approval-card` inherited.
const BODY_TEXT: gpui::Pixels = px(16.);

/// The card's line height: the old page's `line-height: normal` for 16-pixel Inter, as the reference screens measure
/// it. GPUI's own default is about 1.6 em, which made every row of the card a quarter taller than the old one.
const BODY_LINE: gpui::Pixels = px(19.4);

/// The line height of the card's 12-pixel parts (the From line, the badge, the count, the chips and their
/// descriptions): `normal` for 12-pixel Inter, as the host list's details measure it.
const SMALL_LINE: gpui::Pixels = px(15.);

/// A box's label line: `.approval-card-block-row dt`'s `line-height: 1.4` at [`BODY_TEXT`].
const BOX_LABEL_LINE: gpui::Pixels = px(22.4);

/// A box's line height: `.approval-card-block`'s `line-height: 1.6` at [`BODY_TEXT`]. It is the least height of a line,
/// so that an empty one is as tall as the others. GPUI rounds it to the screen's pixels just as it rounds the rows it
/// draws, so all rows are equally tall at every scale and the count of hidden ones holds.
const BOX_LINE: gpui::Pixels = px(25.6);

/// The room at the right end of a too long one-line value for the words that say how much of it is out of view
/// ("12345 more" at the mark's text size).
const MORE_WIDTH: gpui::Pixels = px(72.);

/// The least a long-text box gives way to when the region is short: `.approval-card-block`'s `min-height:
/// calc(3.2em + 14px)`, two of its lines and its padding, so a squeezed box still shows some of its text. Below that the
/// card's body scrolls instead.
pub(super) const BOX_MIN_HEIGHT: gpui::Pixels = px(3.2 * 16. + 14.);

/// A long address can fill the card without adding a single control.
/// Give that body a keyboard stop only when there's more to read.
/// Keep the stop outside the reported region so it never counts itself.
#[derive(IntoElement)]
struct CardBody {
    id: SharedString,
    body: gpui::Stateful<gpui::Div>,
    scroll: ScrollHandle,
    region: Option<ScrollHandle>,
}

impl RenderOnce for CardBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            body,
            scroll,
            region,
        } = self;
        let report = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-report").into()),
                cx,
                |_, _| focus::RegionReport::default(),
            )
            .read(cx)
            .clone();
        let handle =
            focus::control_handle(ElementId::Name(format!("{id}-focus").into()), window, cx);
        // Both measurements describe the preceding layout. A changed
        // extent needs another frame even when the controls stayed put.
        let overflows = scroll.max_offset().y >= px(1.);
        let measured = scroll.clone();
        let stop = div()
            .flex()
            .flex_col()
            .min_h_0()
            .flex_shrink_1()
            .child(focus::scroll_region(body, &scroll).report(&report))
            .on_children_prepainted(move |_, window, cx| {
                if (measured.max_offset().y >= px(1.)) != overflows {
                    window.defer(cx, |window, _| window.refresh());
                }
            })
            .id(ElementId::Name(id.clone()))
            .debug_selector(|| id.to_string());
        // Changing the layout must never move focus onto an answer.
        if handle.is_focused(window) || (region.is_none() && overflows && !report.get()) {
            scroll_stop_on_axis(
                stop,
                &id,
                &handle,
                region.as_ref().unwrap_or(&scroll),
                Axis::Vertical,
                focus::OnPress::Keep,
                Role::Region,
                "Request details".into(),
                Ring::default(),
                window,
                cx,
            )
        } else {
            stop
        }
    }
}

/// The expanded card for `card`.
pub fn card(card: &Card, state: &CardState, on_answer: OnAnswer, cx: &App) -> AnyElement {
    let palette = theme::palette(cx);
    let narrow = state.width <= NARROW_WIDTH;
    let id = |part: &str| SharedString::from(format!("approval-{}-{part}", card.id));
    let facts = div().flex().flex_col().flex_none().gap(px(5.)).children(
        card.facts
            .iter()
            .map(|fact| row(card, fact, narrow, palette)),
    );
    let boxes = card
        .boxes
        .iter()
        .enumerate()
        .filter_map(|(index, fact)| long_text(card, index, fact));
    let lead = card.lead_note.as_ref().map(|note| lead_note(card, note));
    let notes = card.notes.iter().map(|words| note(words));
    let mut parts = vec![facts.into_any_element()];
    parts.extend(boxes.map(IntoElement::into_any_element));
    parts.extend(lead.map(IntoElement::into_any_element));
    parts.extend(notes.map(IntoElement::into_any_element));
    // Follow the actual offers so a direct Allow never appears to change a setting. Bare notes don't reach
    // assistive technology. Keep these consequences in the reading order before the answers (R-R6TZG).
    for (part, words) in card.grant_notes() {
        parts.push(
            div()
                .id(ElementId::Name(id(part)))
                .role(Role::Label)
                .aria_label(words.clone())
                .text_size(metrics::TEXT_SM)
                .line_height(SMALL_LINE)
                .flex_none()
                .child(words)
                .into_any_element(),
        );
    }
    // The refusal ends the body just above the overflow line and any Stop summary. It stays near the
    // answers even when the whole region scrolls (R-ZGZWJ). The old card announced it
    // (`role="alert"`): it arrives after the user pressed, away from the button.
    if let Some(reason) = &state.refusal {
        // The scroll handle takes a child by its place among the body's children, so ask before the refusal is pushed.
        if state.reveal_refusal
            && let Some(handle) = &state.body_scroll
        {
            handle.scroll_to_item(parts.len());
        }
        let refusal = div()
            .id(ElementId::Name(id("refusal")))
            .role(Role::Alert)
            .flex_none()
            .text_color(theme::color(palette.danger))
            .child(prose(id("refusal-reason"), reason));
        parts.push(refusal.into_any_element());
    }
    let body = div()
        .id(ElementId::Name(id("body")))
        .flex()
        .flex_col()
        .flex_shrink_1()
        .min_h_0()
        .gap(px(8.))
        .overflow_y_scroll()
        .children(parts);
    let body = match &state.body_scroll {
        Some(handle) => CardBody {
            id: id("body-stop"),
            body,
            scroll: handle.clone(),
            region: state.region_scroll.clone(),
        }
        .into_any_element(),
        None => body.into_any_element(),
    };
    div()
        .id(ElementId::Name(id("card")))
        .role(Role::Group)
        .aria_label(card.heading.clone())
        .flex()
        .flex_col()
        .flex_shrink_1()
        .min_h_0()
        .w(state.width)
        .max_w(MAX_WIDTH)
        .gap(px(8.))
        .pt(px(12.))
        .px(px(12.))
        .overflow_hidden()
        .bg(theme::color(palette.bg_2))
        .border_2()
        .border_color(theme::color(palette.warn))
        .rounded(metrics::RADIUS_MD)
        .shadow(crate::layers::menu_shadow(palette))
        // Use the page's default size for the request. The From line, badge, count, chips and grant
        // explanations use smaller type to leave more room for the text being approved.
        .text_size(BODY_TEXT)
        .line_height(BODY_LINE)
        .text_color(theme::color(palette.fg_0))
        .child(measured(
            header(card, state, palette),
            state.measure.as_ref().map(|measure| measure.header.clone()),
        ))
        .child(measured(
            from_line(card, state, palette),
            state.measure.as_ref().map(|measure| measure.from.clone()),
        ))
        .child(body)
        .child(measured(
            // Measure the footer together, but track button movement on the answer bar alone.
            div()
                .flex()
                .flex_col()
                .flex_none()
                .child(overflow_line(id("more"), state, palette))
                .children(card.stop_tab_summary.as_ref().map(|summary| {
                    stop_summary(
                        id("stop-tab-summary"),
                        summary,
                        state.stop_summary_bounds.clone(),
                        palette,
                    )
                }))
                .child(answer_bar(card, state, on_answer, palette)),
            state
                .measure
                .as_ref()
                .map(|measure| measure.answers.clone()),
        ))
        .into_any_element()
}

/// `part`, its height recorded in `height` as it is drawn when the region measures the card.
fn measured(part: impl IntoElement, height: Option<Rc<Cell<gpui::Pixels>>>) -> AnyElement {
    match height {
        Some(height) => div()
            .relative()
            .flex_none()
            .child(part)
            .child(super::region::height_tracker(height))
            .into_any_element(),
        None => part.into_any_element(),
    }
}

// ---- The header and the From line ----------------------------------------------------------------------------------

/// Keep the shortcut with the waiting count inside the measured header. When the pair wraps below a long
/// heading, that extra line has to count toward the region's minimum height (R-83KZX).
fn header(card: &Card, state: &CardState, palette: &Palette) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .px(px(6.))
                .py(px(2.))
                .border_1()
                .border_color(theme::color(palette.warn))
                .rounded(metrics::RADIUS_SM)
                .bg(theme::color(palette.warn_badge_bg))
                .text_color(theme::color(palette.warn))
                .text_size(metrics::TEXT_SM)
                .line_height(SMALL_LINE)
                .font_weight(FontWeight::BOLD)
                .child("Agent request"),
        )
        .child(
            // The old heading was an `h2`.
            div()
                .id(ElementId::Name(SharedString::from(format!(
                    "approval-{}-heading",
                    card.id
                ))))
                .role(Role::Heading)
                .aria_label(card.heading.clone())
                .min_w_0()
                .font_weight(FontWeight::SEMIBOLD)
                .child(card.heading.clone()),
        )
        .child(
            div()
                .ml_auto()
                .flex()
                .flex_wrap()
                .min_w_0()
                .items_center()
                .gap(px(8.))
                .text_color(theme::color(palette.fg_dim))
                .text_size(metrics::TEXT_SM)
                .line_height(SMALL_LINE)
                .child(div().child(count(state.waiting)))
                .child(key_chip(
                    FOCUS_APPROVAL_SHORTCUT_NAME,
                    palette.fg_1,
                    palette,
                )),
        )
}

/// The compact From line: the host, the quoted title and the shortened ID, each its own element with its full text on
/// hover, and Copy ID (`.approval-card-from`).
///
/// The parts are labelled values, not live statuses, so they carry [`Role::Label`] as the session pane's details do;
/// and they keep the card's full-contrast ink, as the old spans inherited it, rather than a status mark's quiet one.
///
/// Each part's name holds its field and its whole value, because a label's name is all a screen reader gets of it: named
/// "From host" alone, the card would not say which host asks. A title is quoted in its name as it is on screen, so that
/// a session titled "title unknown" cannot pass for the app's own words (R-V4DS0, R-3PVQA). Each part's hover help only
/// repeats its value, so it is not also the part's description.
fn from_line(card: &Card, state: &CardState, palette: &Palette) -> impl IntoElement {
    let from: &Requester = &card.from;
    let width = state.width;
    let narrow = width <= NARROW_WIDTH;
    let id = |part: &str| SharedString::from(format!("approval-{}-from-{part}", card.id));
    let full = HostText::identity(from.id.as_str());
    let host_name = HostSentence::new(id("host-name"))
        .text("From host: ")
        .line(&Line::Sentence(from.host.clone()))
        .accessible_name();
    let host = StatusMark::new(
        id("host"),
        host_name,
        // Escaping even a short alias can push its distinguishing suffix past the
        // eight-line limit for short help. Show the whole name on hover (R-3PVQA).
        HoverHelp::paragraphs([from.host.clone().with_id(id("host-help"))]),
        Role::Label,
        "",
    )
    .ink(palette.fg_0)
    .content(
        div()
            .font_weight(FontWeight::BOLD)
            .child(from.host.clone().with_id(id("host-label")).label_element()),
    )
    .described(false);
    // The second host value means the recipe has a place or an exact name beside it. Two
    // sandboxes can share everything up to the last few characters of that exact name.
    // Leave room for “From” beside the host and let the title move to the next line.
    let wrap_host = from.host.host_parts().nth(1).is_some();
    let host = if wrap_host { host } else { host.truncate() };
    let title = match &from.title {
        Some(title) => StatusMark::new(
            id("title"),
            HostSentence::new(id("title-name"))
                .text("From session: “")
                .host(title)
                .text("”")
                .accessible_name(),
            HoverHelp::sentence(HostSentence::new(id("title-help")).host(title)),
            Role::Label,
            "",
        )
        .ink(palette.fg_0)
        .content(host_text::element(title))
        .described(false)
        .truncate()
        .into_any_element(),
        // Without quotation marks, here and on screen: these are the app's words, not a title.
        None => div()
            .id(ElementId::Name(id("title")))
            .role(Role::Label)
            .aria_label("From session: title unknown")
            .child("title unknown")
            .into_any_element(),
    };
    // Only the drawing is short: the accessible name and the hover carry the complete reference in the strict spelling.
    let name = HostSentence::new(id("id-name"))
        .text(format!("{FROM_ID_LABEL}: "))
        .mono(&full)
        .accessible_name();
    let short = StatusMark::new(
        id("id"),
        name,
        HoverHelp::paragraphs([HostSentence::new(id("id-help")).mono(&full)]),
        Role::Label,
        "",
    )
    .ink(palette.fg_0)
    .content(host_text::element(&HostText::identity_abbreviated(
        from.id.as_str(),
    )))
    .described(false)
    .monospace();
    div()
        .flex()
        .flex_none()
        .when(narrow || wrap_host, |line| line.flex_wrap())
        .items_center()
        .gap(px(6.))
        .min_w_0()
        .pb(px(8.))
        .border_b_1()
        .border_color(theme::color(palette.border_row))
        .text_size(metrics::TEXT_SM)
        .line_height(SMALL_LINE)
        .child("From")
        .child(
            div()
                .min_w_0()
                .max_w(gpui::relative(if wrap_host {
                    0.75
                } else if narrow {
                    0.36
                } else {
                    0.22
                }))
                .child(host),
        )
        .child("·")
        .child(
            // In a narrow card the title starts at 42% of the line and the line wraps (the old narrow rule's
            // `flex-basis: 42%`), so the ID and Copy ID move under it rather than squeezing the title to a letter.
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .when(narrow || wrap_host, |slot| {
                    slot.flex_basis(gpui::relative(0.42))
                })
                .when(from.title.is_some(), |slot| slot.child("“"))
                .child(div().min_w_0().child(title))
                .when(from.title.is_some(), |slot| slot.child("”")),
        )
        .child(
            // One line that scrolls sideways (`.approval-from-id`): the shortened ID keeps an escape spelling whole,
            // so it can still outgrow its slot, and wrapping would split the spelling the shortening protects. The
            // narrow cap is the old `calc(100% - 75px)` of the line, which is the card less its 12-pixel padding and
            // 2-pixel border on each side.
            div()
                .id(ElementId::Name(id("id-scroll")))
                .min_w_0()
                .when(narrow, |slot| slot.max_w(width - px(2. * (12. + 2.) + 75.)))
                .when(!narrow, |slot| slot.max_w(gpui::relative(0.28)))
                .overflow_x_scroll()
                .whitespace_nowrap()
                .child(short),
        )
        .child(
            copy_button(
                id("copy"),
                COPY_ID,
                HoverHelp::tooltip(COPY_HELP),
                from.id.clone(),
            )
            .accessible_name(FROM_COPY_NAME)
            .compact()
            .keeps_focus_on_press()
            .when_some(state.copy_id.as_ref(), |copy, handle| copy.focus(handle)),
        )
}

// ---- Facts -----------------------------------------------------------------------------------------------------------

/// One labelled fact (`.approval-card-row`): the label in its column, or above the value in a narrow card.
fn row(card: &Card, fact: &Fact, narrow: bool, palette: &Palette) -> AnyElement {
    let label = div()
        .flex_none()
        .when(!narrow, |label| label.w(LABEL_WIDTH))
        .text_color(theme::color(palette.fg_dim))
        .child(fact.label());
    let value = div().flex_1().min_w_0().child(value(card, fact, palette));
    div()
        .flex()
        .when(narrow, |row| row.flex_col().gap(px(2.)))
        .when(!narrow, |row| row.flex_row().gap(px(8.)))
        .min_w_0()
        .child(label)
        .child(value)
        .into_any_element()
}

/// The app's own words in a fact's value, as a label named with the row's own label: a bare string is in no accessibility
/// tree, and these rows include what Allow costs (R-R6TZG, R-VC2HW).
fn own_words(id: SharedString, label: &str, words: SharedString) -> impl IntoElement + use<> {
    div()
        .id(ElementId::Name(id))
        .role(Role::Label)
        .aria_label(format!("{label}: {words}"))
        .child(words)
}

/// `value` on its own, for the places on the card where a value an agent wrote can wrap: as a [`HostSentence`] of that
/// one part, not a bare [`host_text::element`]. The sentence's isolate keeps the value left to right whatever letter it
/// starts with (R-V21EK), so the user reads what Allow agrees to in the order it runs. It also names the value for a
/// screen reader, which bare text does not.
///
/// This is for a command, a flag or an address, which reads left to right. A message, a name or a reason is [`prose`].
fn wrapping(id: impl Into<ElementId>, value: &HostText) -> HostSentence {
    HostSentence::new(id).host(value)
}

/// [`wrapping`] for words an agent wrote to be read. They keep the direction of their first letter, or a Hebrew message
/// that names two files would show them swapped, and the user would agree to the opposite of what it says.
fn prose(id: impl Into<ElementId>, value: &HostText) -> HostSentence {
    wrapping(id, value).by_first_letter()
}

/// A fact's value, laid out as its shape says.
fn value(card: &Card, fact: &Fact, palette: &Palette) -> AnyElement {
    let id = SharedString::from(format!("approval-{}-fact-{}", card.id, fact.key()));
    let line = |value| FactLine {
        id: id.clone(),
        label: fact.label().into(),
        value,
    };
    let identity = |raw: &str| line(HostText::identity(raw));
    match fact {
        // A mutable display name sits next to a registration ID. Speak the
        // field with the name, but let the name choose its own direction.
        Fact::Value("custom agent", text) => {
            let name = HostSentence::new(id.clone())
                .text(format!("{}: ", fact.label()))
                .host(text)
                .accessible_name();
            let drawn = prose(SharedString::from(format!("{id}-name")), text);
            div()
                .id(ElementId::Name(id))
                .role(Role::Label)
                .aria_label(name)
                .child(drawn.named_by_parent())
                .into_any_element()
        }
        Fact::Value(_, text) => match fact.shape() {
            Shape::OneLine => line(text.clone()).into_any_element(),
            Shape::WrappedMono => div()
                .font_family(assets::TERMINAL_FONT)
                .child(wrapping(id, text))
                .into_any_element(),
            Shape::Chip => chip(host_text::element(text), false, palette),
            Shape::Wrapped => prose(id, text).into_any_element(),
        },
        // The app's own words, sentence-cased as the old card showed them ("Generated", "None"). The old card set them
        // in italics; they stay upright here because the app bundles no italic face (a recorded deviation), and asking
        // for one would let the platform substitute another family.
        Fact::Words(_, words) => {
            let shown = own_words(id, &fact.label(), sentence_case(words).into());
            match fact.shape() {
                Shape::Chip => chip(shown, false, palette),
                Shape::OneLine | Shape::WrappedMono | Shape::Wrapped => shown.into_any_element(),
            }
        }
        Fact::Composed(_, words) => {
            own_words(id, &fact.label(), words.clone().into()).into_any_element()
        }
        Fact::Identity(_, raw) => identity(raw).into_any_element(),
        Fact::CopyIdentity(_, raw) => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .min_w_0()
            .child(div().flex_1().min_w_0().child(identity(raw)))
            .child(
                copy_button(
                    SharedString::from(format!("{id}-copy")),
                    COPY,
                    HoverHelp::tooltip(COPY_HELP),
                    raw.clone(),
                )
                // A full-size button, as the old target-ID Copy was (`.btn`); only the From line's Copy ID is compact.
                .accessible_name(fact.copy_name().unwrap_or_default())
                .keeps_focus_on_press(),
            )
            .into_any_element(),
        Fact::Permission(chips) => permission(id, &fact.label(), chips, palette),
        Fact::Box(..) => div().into_any_element(),
    }
}

/// How wide a one-line value and the line it stands on were when last laid out: what decides whether the value is too
/// long, and how much of it is out of view.
#[derive(Clone, Copy, Default, PartialEq)]
struct LineExtent {
    /// The whole value.
    text: gpui::Pixels,
    /// The whole line, [`MORE_WIDTH`] included when it is set aside.
    line: gpui::Pixels,
}

impl LineExtent {
    /// Whether the value is longer than its line. It is judged against the whole line, so that setting
    /// [`MORE_WIDTH`] aside can never be what makes a value too long. Less than a pixel is layout rounding.
    fn too_long(self) -> bool {
        self.text - self.line >= px(1.)
    }

    /// How many of `count` characters lie right of the visible part with the value scrolled `scrolled` to the left.
    /// The hidden share of the width is taken for the hidden share of the characters. That is exact while they are all
    /// equally wide, as the monospace face draws most paths and every ID, and approximate for a value with wider ones
    /// (CJK, emoji). It is never zero while a pixel or more is hidden.
    fn characters_after(self, scrolled: gpui::Pixels, count: usize) -> usize {
        if !self.too_long() || count == 0 {
            return 0;
        }
        let shown = (self.line - MORE_WIDTH).max(px(0.));
        // Scrolled past the start, the distance is negative until the next layout corrects it.
        let scrolled = scrolled.max(px(0.));
        units(self.text - shown - scrolled, self.text / count as f32).min(count)
    }
}

/// One-line facts expose their full escaped value to assistive technology. When the value overflows, the
/// surrounding frame gets a named tab stop and keeps the focus ring outside the moving content, and the line's right end
/// says how many characters are still out of view (R-NXJE0). The words stand in a slot that is there while the value is
/// too long for the line, blank at the end of the scroll, so the value never moves or changes width as it scrolls.
#[derive(IntoElement)]
struct FactLine {
    id: SharedString,
    label: SharedString,
    value: HostText,
}

impl RenderOnce for FactLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { id, label, value } = self;
        // As on the Permissions row, one label says both the field and its value. The optional scroll region has
        // only the short field label.
        let name = HostSentence::new(id.clone())
            .text(format!("{label}: "))
            .mono(&value)
            .accessible_name();
        let count = value.drawn_characters();
        let scroll = scroll_handle(format!("{id}-offset"), window, cx);
        let extent = window
            .use_keyed_state(
                ElementId::Name(format!("{id}-extent").into()),
                cx,
                |_, _| Rc::new(Cell::new(LineExtent::default())),
            )
            .read(cx)
            .clone();
        let too_long = extent.get().too_long();
        let hidden = extent.get().characters_after(-scroll.offset().x, count);
        let mark = more_mark(
            format!("{id}-more"),
            &label,
            More::Characters(hidden),
            theme::palette(cx).fg_0,
        );
        let measured = scroll.clone();
        let frame = div()
            .flex()
            .min_w_0()
            .on_children_prepainted(move |_, window, cx| {
                // The extent is known only after layout. What is drawn from it leaves the extent as it is, so one more
                // frame settles it.
                let shown = measured.bounds().size.width;
                let new = LineExtent {
                    text: shown + measured.max_offset().x,
                    line: if too_long { shown + MORE_WIDTH } else { shown },
                };
                extent.set(new);
                if new.too_long() != too_long
                    || new.characters_after(-measured.offset().x, count) != hidden
                {
                    window.defer(cx, |window, _| window.refresh());
                }
            })
            .id(ElementId::Name(id.clone()))
            .child(
                div()
                    .id("value")
                    .role(Role::Label)
                    .aria_label(name)
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .font_family(assets::TERMINAL_FONT)
                    .overflow_x_scroll()
                    .whitespace_nowrap()
                    .track_scroll(&scroll)
                    // The full value has to contribute its width to the scroll extent.
                    .child(host_text::element(&value).flex_none()),
            )
            .when(too_long, |frame| {
                frame.child(
                    div()
                        .flex()
                        .flex_none()
                        .justify_end()
                        .w(MORE_WIDTH)
                        .children(mark),
                )
            });
        frame.when(too_long, |frame| {
            let handle =
                focus::control_handle(ElementId::Name(format!("{id}-focus").into()), window, cx);
            scroll_stop_on_axis(
                frame,
                &id,
                &handle,
                &scroll,
                Axis::Horizontal,
                focus::OnPress::Keep,
                Role::Region,
                label,
                Ring::default(),
                window,
                cx,
            )
        })
    }
}

/// A permission chip draws the warning color for launches treated as YOLO.
fn chip(content: impl IntoElement, warning: bool, palette: &Palette) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .px(px(6.))
        .py(px(1.))
        .border_1()
        .rounded(metrics::RADIUS_SM)
        .text_size(metrics::TEXT_SM)
        .line_height(SMALL_LINE)
        .when(warning, |chip| {
            chip.border_color(theme::color(palette.warn))
                .text_color(theme::color(palette.warn))
                .bg(theme::color(palette.warn_chip_bg))
        })
        .when(!warning, |chip| {
            chip.border_color(theme::color(palette.border))
        })
        .child(content)
        .into_any_element()
}

/// The Permissions row names its chips and warnings as one static fact so a
/// screen reader can read everything the card says about consent before the answers.
fn permission(id: SharedString, label: &str, chips: &Chips, palette: &Palette) -> AnyElement {
    let trust_description = chips.trust_description();
    let trust = chips.trust;
    let mut accessible_text = format!("{label}. {}. {}.", chips.kind.label(), chips.description());
    if let Some(trust) = trust {
        accessible_text.push(' ');
        accessible_text.push_str(trust);
        accessible_text.push('.');
        if let Some(description) = trust_description {
            accessible_text.push(' ');
            accessible_text.push_str(description);
        }
    }
    let shield = svg()
        .path(chips.icon().path())
        .size(px(12.))
        .flex_none()
        .text_color(theme::color(chips.ink(palette)));
    let line = div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap(px(8.))
        .child(chip(
            div()
                .flex()
                .items_center()
                .gap(px(4.))
                .child(shield)
                .child(chips.kind.label()),
            chips.warning(),
            palette,
        ))
        .child(
            // At most the line's width, so a long description wraps under the chip instead of running past the card.
            div()
                .min_w_0()
                .max_w_full()
                .text_size(metrics::TEXT_SM)
                .line_height(SMALL_LINE)
                .child(chips.description().to_owned()),
        );
    let trust_line = trust.map(|label| {
        div()
            .flex()
            .flex_wrap()
            .items_baseline()
            .gap(px(8.))
            .mt(px(5.))
            .child(chip(div().child(label), false, palette))
            .when_some(trust_description, |line, description| {
                line.child(
                    // The whole warning needs to fit within a narrow approval card.
                    div()
                        .min_w_0()
                        .max_w_full()
                        .text_size(metrics::TEXT_SM)
                        .line_height(SMALL_LINE)
                        .child(description),
                )
            })
    });
    div()
        .id(ElementId::Name(id))
        .role(Role::Label)
        .aria_label(accessible_text)
        .flex()
        .flex_col()
        .child(line)
        .children(trust_line)
        .into_any_element()
}

/// A card's `index`th long text, or nothing for a fact that is not one.
fn long_text(card: &Card, index: usize, fact: &Fact) -> Option<LongText> {
    let Fact::Box(_, text) = fact else {
        return None;
    };
    Some(LongText {
        id: format!("approval-{}-box-{index}", card.id).into(),
        label: fact.label().into(),
        text: text.clone(),
        monospace: match fact.shape() {
            Shape::WrappedMono => true,
            Shape::OneLine | Shape::Wrapped | Shape::Chip => false,
        },
    })
}

/// A long text under its label, in a bounded box that keeps every line (`.approval-card-command` and
/// `.approval-card-block`): it shrinks toward two lines before the fact list needs to scroll, and grows to six. The box
/// is the shared keyboard-scrollable one ([`ScrollBox`]), a tab stop named for its label as the old labelled box was, so
/// the whole text is reachable without a pointer. Commands, resume commands and wrapper words are in the monospace face
/// (the old `pre`); a prompt keeps the interface face (`.approval-card-prompt`), being prose.
///
/// The label's row also says how many lines are below the visible part (R-NXJE0). Both of the box's height limits fall
/// between two lines, so without those words a cut-off command looks like a complete one. They stand on the label's row
/// because it never gives up height, so they come and go without moving anything.
///
/// Carriage returns stay visible even before a newline. Bash treats a backslash followed by CRLF differently from a
/// backslash followed by LF, so dropping the carriage return can make a separate command look like a continuation.
#[derive(IntoElement)]
struct LongText {
    id: SharedString,
    label: SharedString,
    text: HostText,
    monospace: bool,
}

impl RenderOnce for LongText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            text,
            monospace,
        } = self;
        let palette = theme::palette(cx);
        let scroll = scroll_handle(format!("{id}-offset"), window, cx);
        let hidden = ScrollBox::rows_below(&scroll, BODY_TEXT, window);
        let mark = more_mark(
            format!("{id}-more"),
            &label,
            More::Lines(hidden),
            palette.fg_0,
        );
        // Each line is host text of its own, so a line break the agent wrote stays a line break and every character on
        // the line is escaped as host text anywhere is. An empty line is only its height, with nothing to read out.
        let lines = div()
            .flex()
            .flex_col()
            .children(text.raw().split('\n').enumerate().map(|(index, line)| {
                div().min_h(BOX_LINE).when(!line.is_empty(), |row| {
                    let id = SharedString::from(format!("{id}-line-{index}"));
                    let line = HostText::from_host(line);
                    row.child(if monospace {
                        wrapping(id, &line)
                    } else {
                        prose(id, &line)
                    })
                })
            }));
        let text_box = ScrollBox::new(
            id,
            label.clone(),
            HoverHelp::tooltip("Scroll to read in full"),
            Role::Region,
            lines,
        )
        .scroll(&scroll)
        .keeps_focus_on_press()
        .min_height(BOX_MIN_HEIGHT)
        .max_height(px(9.6 * 16. + 14.));
        let text_box = if monospace {
            text_box.monospace()
        } else {
            text_box
        };
        div()
            .flex()
            .flex_col()
            .flex_shrink_1()
            .min_h(px(4.6 * 16. + 18.))
            .max_h(px(11. * 16. + 18.))
            .gap(px(4.))
            .on_children_prepainted(move |_, window, cx| {
                // How much is hidden is known only after layout, which the words above the box don't change.
                if ScrollBox::rows_below(&scroll, BODY_TEXT, window) != hidden {
                    window.defer(cx, |window, _| window.refresh());
                }
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_between()
                    .gap(px(8.))
                    .line_height(BOX_LABEL_LINE)
                    .text_color(theme::color(palette.fg_dim))
                    .child(label)
                    .children(mark),
            )
            .child(text_box)
    }
}

// ---- Notes -----------------------------------------------------------------------------------------------------------

/// A note in the app's words (`.approval-card-note`). Upright, not the old italics: see [`value`]'s note on the app's
/// words.
fn note(words: &'static str) -> impl IntoElement {
    div().flex_none().child(words)
}

/// Keep the requesting host isolated from the warning on both platforms, including in accessible text.
fn lead_note(card: &Card, lead: &LeadNote) -> AnyElement {
    match lead {
        LeadNote::RemoteLoopback { port, host, tunnel } => {
            let (before, after) = LeadNote::loopback_words(*port, *tunnel);
            div()
                .flex_none()
                .child(
                    HostSentence::new(SharedString::from(format!(
                        "approval-{}-loopback-note",
                        card.id
                    )))
                    .text(before)
                    .line(&Line::Sentence(host.clone()))
                    .text(after),
                )
                .into_any_element()
        }
        LeadNote::LocalNetwork => note(LeadNote::LOCAL_NETWORK).into_any_element(),
    }
}

// ---- The answer bar --------------------------------------------------------------------------------------------------

/// The height of the line above the answers, the same whether or not it says anything.
const MORE_BELOW_HEIGHT: gpui::Pixels = px(19.);

/// The line above the answers that says about how many lines of the card's body are below its visible part (R-ZGZWJ).
/// With the answers pinned, a first message or a command further down is easy to miss: nothing else on the card says
/// that the body goes on.
///
/// NOTE: the line is there on every card, blank when nothing is hidden. If it came and went, the answers would move
/// under the pointer. It could also never settle in a pane where the fixed parts fit only without it: with the line the
/// region takes the whole window, there the whole body shows, so the line goes and the region moves back.
///
/// The body's rows have different heights, so the number counts lines of the card's text and is approximate. It is
/// never zero while more than a pixel is hidden. In a window where the region scrolls as a whole, the body has its full
/// height and the line stays blank: the answers then come after all of the card's text (R-AVDHZ).
fn overflow_line(
    id: SharedString,
    state: &CardState,
    palette: &Palette,
) -> impl IntoElement + use<> {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(MORE_BELOW_HEIGHT)
        .children(state.body_scroll.clone().map(|scroll| MoreBelow {
            id,
            of: "Request",
            scroll,
            trailing: px(0.),
            row: BODY_LINE,
            ink: palette.fg_0,
        }))
}

/// Repeat the live consequence beside the answers because the user can scroll the original tab
/// count out of view while reading grant notes. Only the whole-region layout needs the bounds.
fn stop_summary(
    id: SharedString,
    summary: &super::model::StopTabSummary,
    capture: Option<SummaryBounds>,
    palette: &Palette,
) -> impl IntoElement {
    let (background, ink, border) = if summary.closes_tabs {
        (palette.warn_badge_bg, palette.warn, palette.warn_border)
    } else {
        (palette.bg_1, palette.fg_0, palette.border_row)
    };
    div()
        .id(ElementId::Name(id))
        .role(Role::Label)
        .aria_label(summary.text.clone())
        .relative()
        .flex_none()
        .mx(px(-12.))
        .px(px(12.))
        .py(px(5.))
        .border_t_1()
        .border_color(theme::color(border))
        .bg(theme::color(background))
        .text_color(theme::color(ink))
        .text_size(metrics::TEXT_SM)
        .line_height(SMALL_LINE)
        .child(summary.text.clone())
        .children(capture.map(|cell| {
            gpui::canvas(move |bounds, _, _| cell.set(Some(bounds)), |_, _, _, _| {})
                .absolute()
                .top_0()
                .left_0()
                .size_full()
        }))
}

/// The answer buttons, wrapping in a narrow pane, with the last (Deny or Dismiss) apart at the right
/// (`.approval-card-actions`). The region's tracker goes on this element and not on the line above it, so that it
/// follows the buttons alone.
fn answer_bar(
    card: &Card,
    state: &CardState,
    on_answer: OnAnswer,
    palette: &Palette,
) -> impl IntoElement {
    let last = card.answers.len().saturating_sub(1);
    div()
        .relative()
        .flex()
        .flex_none()
        .flex_wrap()
        .gap(px(8.))
        .mx(px(-12.))
        .py(px(10.))
        .px(px(12.))
        .border_t_1()
        .border_color(theme::color(palette.border_row))
        .bg(theme::color(palette.bg_1))
        .children(card.answers.iter().enumerate().map(|(index, answer)| {
            let button = answer_button(card, answer, state.busy, on_answer.clone());
            div()
                .min_w_0()
                .max_w_full()
                .when(index == last, |slot| slot.ml_auto())
                .child(button)
        }))
        .children(
            state
                .bar_watch
                .clone()
                .map(|watch| bar_tracker(watch, card.id.clone())),
        )
}

/// One answer button, with its words (naming the requesting host as host text where they do) and its help. The drawn
/// sentence is the button's own name, so it adds no label inside the button.
fn answer_button(card: &Card, answer: &Answer, busy: bool, on_answer: OnAnswer) -> Button {
    let id = SharedString::from(format!(
        "approval-{}-answer-{}",
        card.id,
        word(answer.answer)
    ));
    let help = match &answer.help {
        AnswerHelp::Words(words) => HoverHelp::tooltip(*words),
        // The host appears twice. Even one escaped alias can push the grant's
        // exclusions past the eight lines of short help (R-VVCRW).
        AnswerHelp::OwnHost(host) => {
            HoverHelp::paragraphs([HostSentence::new(SharedString::from(format!("{id}-help")))
                .text(OWN_HOST_HELP[0])
                .line(&Line::Sentence(host.clone()))
                .text(OWN_HOST_HELP[1])
                .line(&Line::Sentence(host.clone()))
                .text(OWN_HOST_HELP[2])])
        }
    };
    let (label, sentence) = match &answer.label {
        AnswerLabel::Words(words) => (SharedString::from(*words), None),
        AnswerLabel::OnHostOnly(host) => {
            let sentence = HostSentence::new(SharedString::from(format!("{id}-label")))
                .text(ON_HOST_ONLY.0)
                .line(&Line::Sentence(host.clone()))
                .text(ON_HOST_ONLY.1);
            (sentence.accessible_name(), Some(sentence))
        }
        AnswerLabel::FromHost(host) => {
            let sentence = HostSentence::new(SharedString::from(format!("{id}-label")))
                .text(FROM_HOST)
                .line(&Line::Sentence(host.clone()));
            (sentence.accessible_name(), Some(sentence))
        }
    };
    let chosen = answer.answer;
    let button = Button::new(id, label, help, Role::Button)
        .help_below()
        .tier(if answer.primary {
            Tier::Primary
        } else {
            Tier::Neutral
        })
        .busy(busy)
        .keeps_focus_on_press()
        // Slower accessibility double-click windows can outlast the 700 ms answer pause (R-6DGH0).
        .first_click_only(true)
        .on_click(move |_, window, cx| on_answer(chosen, window, cx));
    match sentence {
        Some(sentence) => button.content(sentence.named_by_parent()),
        None => button,
    }
}

/// An answer's word in its button's element id (kebab-case, unlike the wire's snake_case), which tests and the bridge
/// find the button by.
fn word(answer: ApprovalAnswer) -> &'static str {
    match answer {
        ApprovalAnswer::Allow => "allow",
        ApprovalAnswer::TunnelAndOpen => "tunnel-and-open",
        ApprovalAnswer::AlwaysAllow => "always-allow",
        ApprovalAnswer::AlwaysAllowOwnHost => "always-allow-own-host",
        ApprovalAnswer::Deny => "deny",
    }
}
