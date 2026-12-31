//! Buttons, drawn as the old stylesheet's `.btn` tiers: ghost (the default), neutral, primary and danger, the outlined
//! danger of a permanent answer, plus the compact control that sits on the red banner, the ⋯ that opens a list row's
//! menu, the host rail's square entries, the removable filter chip, the button that reads as a link, the version
//! readout's controls that keep the look of their text, an entry of a navigation list such as Settings' sections, the
//! two swatches of the host settings' appearance picker, and a Hosts row's outlined inline Update.
//!
//! Either part of a split button is a button too ([`Button::split`]): the session header's Restart and Replace, a main
//! part and a caret joined by a one-pixel gap ([`BUTTON_JOIN_GAP`]), each its own control with its own focus and help.
//!
//! The session header's toolbar buttons also have a condensed look ([`Button::condensed`]), the old `.actions-compact`
//! rule, which the header takes only while its row cannot hold its actions at their ordinary size, with or without a
//! tunnel pill beside them. It changes only the box, the text size and the line height: names, help, focus and
//! activation stay as they are.
//!
//! A button shows its label's text, or other content in its place ([`Button::content`]: a host's mark, a mark beside a
//! host's name); the label is its accessible name either way. A button that is one of a set of choices says whether
//! it is the one in force ([`Button::pressed`]), as the rail's entries do.
//!
//! A button that opens something (a menu, a question) can say so with [`Button::expanded`]: assistive technology hears
//! whether what it opens is open, and while it is the button wears the old pressed look, the accent fill with the
//! inverse ink. A plain hover fill left behind after the pointer moves away would read as stale hover, not as "open";
//! the old header triggers and the row menu's ⋯ followed the same rule. A button that widens or narrows a region in
//! place rather than opening something over the page (the host rail's Expand control) reports the same state without
//! that look ([`Button::discloses`]).
//!
//! A button can also answer a secondary click (a right press, which macOS also makes of a Ctrl+click) with an action of
//! its own ([`Button::on_secondary_click`]): the host rail's avatars open their host's menu that way.
//!
//! A button activates on click, and on Enter or Space while it has keyboard focus (a held key does not repeat it:
//! R-9K1CK). Focus is the focus coordinator's: an enabled button is a tab stop tracked through [`focus::track`], which
//! applies the coordinator's click rule in place of GPUI's own focus-on-press. On Linux a click focuses it unless
//! [`Button::keeps_focus_on_press`] applies. On macOS a click leaves focus alone.
//! A disabled button is not a tab stop and takes no focus on a click (R-FSJA7: Tab stays within a dialog's "visible,
//! enabled controls"). A busy button ([`Button::busy`]) is the old app's `aria-disabled` control, different in that it
//! keeps focus, its place in Tab's order and its hover help, and does nothing when pressed. The old app used it for
//! two cases: an action in flight (a Save while the save runs, so the control the user chose stays focused while its
//! work runs, where disabling it would drop focus out of the dialog's controls), and an action that cannot run for a
//! reason its hover help explains (the session header's Restart for a session that cannot resume, whose reason must
//! stay reachable by pointer and keyboard alike).
//!
//! A button with words in the session list's heading band (its order title) takes that band's padding
//! ([`Button::heading`]), as the old sheet's `.session-heading .sort-title` rule gave it; the band's icon buttons are
//! fixed squares ([`Button::square`]). The marked bar that takes the band's place while sessions are marked draws its
//! Stop and Delete a little smaller than an ordinary button ([`Button::toolbar`]), as the old `.marked-bar` rule did.
//!
//! The focus ring is the old `:focus-visible` ring (a 2-pixel accent outline one pixel outside the button, shown only
//! after keyboard input) together with the hover fill, which the old sheet also gave a focused button so a ghost
//! button's box is visible to a keyboard user. A few tiers keep their resting fill under the ring instead, as their old
//! rules did; `Button::fill` lists them.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Pixels, RenderOnce,
    Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window, div,
    prelude::FluentBuilder as _, px, svg,
};

use super::{Handler, HoverHelp};
use crate::assets::Icon;
use crate::focus;
use crate::theme::{self, Palette, Token, metrics};

/// The old stylesheet's button tiers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tier {
    /// `.btn`: no fill, quiet text, a hover fill. Most toolbar and row controls.
    #[default]
    Ghost,
    /// A translucent tint for secondary actions such as Cancel. It reads against both panel and dialog backgrounds.
    Neutral,
    /// `.btn-primary`: the solid accent fill of an ordinary main action.
    Primary,
    /// `.btn-danger`: the solid red fill of a destructive confirmation.
    Danger,
    /// A destructive action in a row of ordinary controls. Reserve the solid danger fill for its confirmation.
    DangerGhost,
    /// `.btn-danger.btn-outline`: red text and a red outline on no fill, with a subdued red hover. The permanent answer
    /// beside a one-off danger answer (the YOLO confirmation's "Start, and don't ask again on this host" beside "Start
    /// YOLO session anyway"): a filled button draws the reflex click, and the answer that turns a question off for good
    /// keeps its red outline. A disabled button has the quieter outline and an opaque fill. A busy button keeps its
    /// idle outline and loses its hover.
    DangerOutline,
    /// `.btn-primary.btn-outline`: accent text and an accent outline on no fill, with the control hover fill. The
    /// permanent answer beside a one-off primary answer, for the same reason as [`Tier::DangerOutline`]: the host setup
    /// confirmation's "Set up, don't ask again" beside Set up. It keeps the same outlined disabled and busy states
    /// as [`Tier::DangerOutline`].
    PrimaryOutline,
    /// `.btn.banner-reclaim`: a compact ghost button for the red banner (the old terminal's "Take control"). It has a
    /// pale red outline and white text so it reads against the banner's fill, a darker red hover, and a white focus
    /// ring because the accent ring is not calibrated for a red background. Use it only on a red banner.
    OnBanner,
    /// `.session-row-menu`: the ghost ⋯ at the end of a list row, in the old toggle's box (`padding: 0 5px` around the
    /// glyph, at the row's 14-pixel text and `line-height: 1.4`, so 19.6 pixels high). `on_fill` is for the selected
    /// row's solid accent fill, where it draws in the inverse ink with an accent-family hover and an inverse focus ring
    /// (`.session-row.selected .session-row-menu` and `.session-row.selected :focus-visible`).
    RowMenu { on_fill: bool },
    /// `.host-rail .btn`: an entry of the host rail, a 40-pixel square with no padding around what it shows (a word
    /// or a host's mark, through [`Button::content`]), quiet ink, and the raised `--bg-2` under the pointer. Its chosen
    /// entry is drawn through [`Button::pressed`].
    Rail,
    /// `.btn.btn-neutral.host-filter-chip`: the neutral tier in a chip's tighter box (`padding: 4px 6px`) that may
    /// shrink to its row, so the host name inside it can be cut short. Its content lays out its own parts and does the
    /// cutting.
    Chip,
    /// `.inline-link`: a button that reads as a link in running text: the link color, underlined, with no fill, edge
    /// or padding. The focus ring is every control's.
    Link,
    /// Inline controls that keep the look of the text they sit in, such as the version check and its failure status.
    /// Keyboard focus draws a ring around their unfilled text box.
    Readout,
    /// The version readout while an installed update awaits restart. Its red tint stays visible with the menu open.
    /// While `pulsing`, the reminder deepens that tint (to a solid fill in light mode, which takes white ink) without
    /// moving the button or its menu anchor.
    UpdateReady { pulsing: bool },
    /// `.app-settings-navigation button`: an entry of a navigation list (Settings' sections), as wide as its list, its
    /// icon and label at the left 8 pixels apart, 13-pixel text on a 16-pixel line, a 28-pixel row around Settings'
    /// 20-pixel section tiles (`NAV_PAD`; the old sheet's row was 34 pixels high), the primary ink at rest, and the label
    /// cut short with an ellipsis rather than wrapped.
    /// The entry whose pane is shown is drawn through [`Button::pressed`], in this tier as the old sheet drew it: the
    /// accent fill with the accent edge, which the pointer does not change, and the inverse ring one pixel inside the
    /// edge (`outline-offset: -3px`).
    Nav,
    /// `.templates-quick-mark`: the bolt beside a template in the Templates list, a ghost with no fill at rest, its glyph
    /// in the quiet `--fg-2` until it holds ⚡, then in the warning amber (`lit`). The old sheet drew no fill under the
    /// pointer, only an edge; here the pointer gets the ghost tier's hover fill, the nearest look the button draws. A
    /// lit bolt is also reported pressed ([`Button::pressed`]), without the pressed fill: the amber glyph is its look.
    /// Under the keyboard ring a bolt, lit or not, has no fill, as the old one had none ([`Button::fill`]).
    QuickMark { lit: bool },
    /// A template's number-key cap has one width for both states so assigning a key never shifts its row's text.
    /// The unassigned cap has a dashed edge. The caller provides the monospace label through [`Button::content`].
    NumberKey { bound: bool },
    /// `.templates-row`: a template's row in the Templates list, a ghost as wide as its row (`width: 100%`) whose
    /// content (the template's name over its summary, given as [`Button::content`]) sits at its left, 10 by 12 pixels
    /// in, in the primary ink, with the control hover fill under the pointer. The row whose template the editor holds is
    /// drawn through [`Button::pressed`] with the accent fill and a more visible accent ink edge, one step up
    /// the accent family under the pointer, and the inverse ring inside the edge over the resting accent
    /// ([`Button::fill`]). The content draws its own lines, so a pressed row's summary takes `--on-accent-dim` there,
    /// not here. The Templates editor's "+ Add field" menu draws its entries in this tier too, left-aligned with the
    /// same hover fill.
    TemplateRow,
    /// `.launch-composer-browser > button`: one entry of the launcher's Browse listing (Use, Parent, or a folder), as
    /// wide as the listing and at least 38 pixels high, on the recessed `--well` fill with the `--border` edge, its
    /// words centered in the primary ink at 14 pixels and semibold, the look the old stylesheet shared with its native
    /// selects, with no hover fill. The old edge was 1.5 pixels and this one is the frame's 1.
    BrowseRow,
    /// `.templates-remove`: the ✕ that removes a field from a template, a ghost 30 pixels wide and 34 high (the height
    /// of the field's control beside it, so the ✕ is centered on the control), in the quiet `--fg-1` ink that turns
    /// `--danger` with the control hover fill under the pointer.
    FieldRemove,
    /// One of the host settings' icon choices. The 36-pixel square uses the ordinary button tint until chosen, when
    /// the accent fill and inverse ink distinguish the current icon. The keyboard ring leaves the resting fill in
    /// place. The caller draws the centered mark in the appropriate ink.
    IconChoice,
    /// `.session-tunnel-toggle`: the open-tunnels pill in the session's top row, the row's one distinctively colored
    /// control: the tunnel ink on the tunnel fill inside the tunnel edge, rounded to 8 pixels, padded 2 by 4 pixels at
    /// 11 pixels. Open ([`Button::expanded`]), it takes the accent fill with the inverse ink, as any open toggle does.
    Tunnel,
    /// `.tab`: one terminal of the session view's tab strip (the agent's or a shell tab's), a ghost in the old tab's box
    /// (`padding: 3px 10px` at 12 pixels) that never shrinks, so a long strip scrolls rather than squeezing its tabs.
    /// The shown terminal's tab is drawn through [`Button::pressed`], the accent fill with the inverse ink
    /// (`.tab.selected`); [`Button::fill`] has its one exception under the keyboard ring.
    TerminalTab,
    /// A shell tab's close button, drawn over the leading slot at the left of its tab in the session view's tab strip
    /// (`terminal::set`, which says why it sits there and not beside New terminal): a ghost square of
    /// [`TERMINAL_TAB_CLOSE_SIDE`] around the 14-pixel × that never shrinks. Under the pointer it warns before a press
    /// that ends a shell. On an ordinary tab (`on_fill: false`) it keeps the old `.tab-close` look: the quiet `--fg-1`
    /// ink that turns `--danger` on the subdued red fill (`--danger-bg-dim`). On the shown tab's solid accent fill
    /// (`on_fill: true`) neither of those reads, so it draws in the inverse ink with the solid danger fill under the
    /// pointer (the white-on-red of [`Tier::Danger`]) and the inverse focus ring, as [`Tier::RowMenu`] does on a
    /// selected row. Busy ([`Button::busy`]) while its tab closes, drawn at half opacity then and while disabled.
    TerminalTabClose { on_fill: bool },
    /// `.host-color-choice`: one of the host settings' color choices, a 26-pixel circle with 3 pixels around its
    /// content (the color's swatch), no fill or edge at rest and no hover fill. Chosen, it takes the accent fill inside
    /// an edge in the inverse ink.
    ColorChoice,
    /// `.btn.host-update-button`: a Hosts row's inline `↑ Update`, outlined in its own ink on no fill, in a compact box
    /// (`padding: 2px 5px`) that never shrinks, with the control hover fill. The ink carries the update's urgency
    /// without borrowing a filled tier: the warning amber for an optional update, the strong danger red for a
    /// `required` one (`[data-update-kind="required"]`). Drawn at half opacity while busy ([`Button::busy`]) or disabled.
    HostUpdate { required: bool },
    /// `.approval-waiting`: a waiting agent request's header below the expanded approval card, a full-width row on the
    /// raised `--bg-2` with the warning amber edge and the larger corner, `padding: 6px 12px`, the control hover fill,
    /// and the browser's default button text (about 13.3 pixels, as the old header set no size), its content laid out
    /// from the left by the caller ([`Button::content`]).
    Waiting,
}

impl Tier {
    /// A new tier needs an explicit decision about focus return from a card (R-EN4P4)
    /// and whether offering this answer keeps the whole question in the Mac Tab order (R-HHRNV).
    pub(crate) fn is_destructive(self) -> bool {
        match self {
            Self::Danger | Self::DangerGhost | Self::DangerOutline => true,
            Self::Ghost
            | Self::Neutral
            | Self::Primary
            | Self::PrimaryOutline
            | Self::OnBanner
            | Self::RowMenu { .. }
            | Self::Rail
            | Self::Chip
            | Self::Link
            | Self::Readout
            | Self::UpdateReady { .. }
            | Self::Nav
            | Self::QuickMark { .. }
            | Self::NumberKey { .. }
            | Self::TemplateRow
            | Self::BrowseRow
            | Self::FieldRemove
            | Self::IconChoice
            | Self::Tunnel
            | Self::TerminalTab
            | Self::TerminalTabClose { .. }
            | Self::ColorChoice
            | Self::HostUpdate { .. }
            | Self::Waiting => false,
        }
    }
}

/// The [`Tier::QuickMark`] box's padding, vertical then horizontal (`.templates-quick-mark`: `10px 5px`).
const QUICK_MARK_PAD: (f32, f32) = (10., 5.);
/// The [`Tier::Tunnel`] pill's padding, vertical then horizontal (`.session-tunnel-toggle`: `2px 4px`).
const TUNNEL_PAD: (f32, f32) = (2., 4.);
/// The [`Tier::TerminalTab`] box's padding, vertical then horizontal (`.tab`: `3px 10px`).
const TERMINAL_TAB_PAD: (f32, f32) = (3., 10.);
/// How far a [`Tier::TerminalTab`] button's content starts from its left edge: its side padding and its edge. A shell
/// tab's owner lines its close button up with the leading slot there.
pub(crate) const TERMINAL_TAB_INSET: f32 = TERMINAL_TAB_PAD.1 + EDGE;
/// The [`Tier::TerminalTabClose`] square's side, its edge included: the 14-pixel × with 2 pixels around it inside the
/// edge, 5 pixels shorter than the 25-pixel tab it sits on, so the tab's fill shows around it.
pub(crate) const TERMINAL_TAB_CLOSE_SIDE: f32 = 20.;
/// The [`Tier::NumberKey`] box's padding on every side.
const NUMBER_KEY_PAD: f32 = 4.;
/// Leaves 18 pixels for the widest label at 10 pixels of text, including the Mac command glyph and a digit.
const NUMBER_KEY_WIDTH: f32 = 28.;
/// The [`Tier::FieldRemove`] box: `.templates-remove`'s `width: 30px; height: 34px`.
const FIELD_REMOVE_SIZE: (f32, f32) = (30., 34.);
/// The [`Tier::TemplateRow`] box's padding, vertical then horizontal (`.templates-row`: `10px 12px`).
const TEMPLATE_ROW_PAD: (f32, f32) = (10., 12.);
/// The inset to a template row's first line, including the button's one-pixel border.
pub(crate) const TEMPLATE_ROW_VERTICAL_INSET: f32 = TEMPLATE_ROW_PAD.0 + 1.;
/// The [`Tier::BrowseRow`] box's least height (`min-height: 38px`).
const BROWSE_ROW_MIN_HEIGHT: f32 = 38.;

/// The [`Tier::RowMenu`] box's height: 14-pixel text at `line-height: 1.4`.
const ROW_MENU_HEIGHT: f32 = 19.6;
/// The [`Tier::RowMenu`] box's horizontal padding.
const ROW_MENU_PAD_X: f32 = 5.;
/// The [`Tier::Rail`] box's side (`.host-rail .btn`'s `width` and `height`).
const RAIL_SIZE: f32 = 40.;
/// The [`Tier::Chip`] box's padding, vertical then horizontal.
const CHIP_PAD: (f32, f32) = (4., 6.);
/// A 20-pixel Settings tile and four pixels of vertical padding make a 28-pixel navigation row.
const NAV_PAD: (f32, f32) = (4., 8.);
/// The [`Tier::Nav`] label's line height.
const NAV_LINE_HEIGHT: f32 = 16.;
/// The [`Tier::IconChoice`] square's side (`.host-icon-choice`'s `max-width: 36px` with `aspect-ratio: 1`).
const ICON_CHOICE_SIZE: f32 = 36.;
/// The [`Tier::HostUpdate`] box's padding, vertical then horizontal.
const HOST_UPDATE_PAD: (f32, f32) = (2., 5.);
/// The [`Tier::Waiting`] row's padding, vertical then horizontal.
const WAITING_PAD: (f32, f32) = (6., 12.);
/// The [`Tier::Waiting`] row's text size: a browser's default for a button that sets none (13.333 pixels).
const WAITING_TEXT: f32 = 13.333;
/// The [`Tier::ColorChoice`] circle's side and the room around its swatch.
const COLOR_CHOICE_SIZE: f32 = 26.;
const COLOR_CHOICE_PAD: f32 = 3.;

/// A heading button with words' padding, vertical then horizontal (`.session-heading .sort-title`: `padding: 2px 0`),
/// so the order title's words start at the band's own edge.
const HEADING_WORDS_PAD: (f32, f32) = (2., 0.);

/// The open session's actions and the marked sessions bar share this geometry. The line, padding and transparent
/// edge make the 26-pixel height together so the control stays centered in either surface.
const TOOLBAR_PAD: (f32, f32) = (3., 10.);
/// The ordinary toolbar's text size, also used by the number between its magnifiers.
pub(crate) const TOOLBAR_TEXT: Pixels = px(12.5);
const TOOLBAR_LINE: f32 = 18.;
const TOOLBAR_ICON: Pixels = px(14.);
pub(crate) const TOOLBAR_ICON_GAP: Pixels = px(6.);
/// Gap between adjacent toolbar controls. The parts of a joined control use `BUTTON_JOIN_GAP` inside it.
pub(crate) const TOOLBAR_ACTION_GAP: Pixels = px(8.);

/// Every button's line height but where a tier or look sets its own: `.btn`'s `line-height: 1.4` at its 12-pixel text,
/// 16.8 pixels rounded to 17.
const LINE: f32 = 17.;
/// The edge ordinary button tiers draw, transparent where the tier has no edge color (`.btn`'s
/// `border: 1px solid`). The render draws it with `border_1`; this names it for [`Button::toolbar_height`].
const EDGE: f32 = 1.;

/// A compact button's padding, vertical then horizontal: `.titlebar-actions .btn`'s `padding: 2px 8px`, the session
/// header's actions.
const COMPACT_PAD: (f32, f32) = (2., 8.);
/// A compact button's gap between its icon and its label: the header's main buttons' `gap: 4px`.
const COMPACT_GAP: f32 = 4.;
/// A compact button's icon: `.action-glyph`'s 13 pixels.
const COMPACT_ICON: f32 = 13.;
/// A compact split button caret's side padding: `.header-action-caret`'s `padding: 2px 4px`.
const CARET_PAD_X: f32 = 4.;

/// A condensed button's padding on every side: `.actions-compact .titlebar-actions .btn`'s `padding: 2px`. A
/// [`Condensed::Words`] button keeps it above and below only.
const CONDENSED_PAD: f32 = 2.;
/// A [`Condensed::Words`] button's text size, its line height and its gap between icon and label: the old rule's
/// `font-size: 11px` and `gap: 2px`, and `.btn`'s `line-height: 1.4` at that size (15.4 pixels, rounded as the ordinary
/// 16.8 is to 17). Such a button is therefore 2 pixels shorter than an ordinary one, as the old one was 1.4 pixels
/// shorter. The gap is public for content a condensed button shows in place of its label (the header's "Stopping…").
const CONDENSED_TEXT: f32 = 11.;
const CONDENSED_LINE: f32 = 15.;
pub const CONDENSED_GAP: Pixels = px(2.);

/// The session header's geometry a button is drawn in, if any ([`Button::compact`], [`Button::condensed`]): one field,
/// so a condensed button is always a compact one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compact {
    Ordinary,
    Condensed(Condensed),
}

/// How a compact button gives up width while the session header's row is short of it ([`Button::condensed`]). The old
/// stylesheet had two rules under `.actions-compact`, and which one a header button took depended on its class, so the
/// owner says which applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condensed {
    /// `.titlebar-actions .btn { padding: 2px }`: 2 pixels of padding all round, the text, icon and gap unchanged. Every
    /// header button the next rule does not name (an environment session's Suspend or Resume).
    Padding,
    /// The rule for `.header-stop`, `.restart-primary`, `.header-replace`, `.header-clone`, `.header-delete` and
    /// `.header-action-caret`: 11-pixel text, no padding at the sides (2 pixels above and below remain from the rule
    /// before), and 2 pixels between the icon and the label.
    Words,
}

/// Which part of a split button a button is ([`Button::split`]): the session header's Restart and Replace, whose main
/// part performs the ordinary action and whose caret opens a menu of that action and its "with…" variant (R-3TSBX). The
/// two parts square their inner corners and sit one pixel apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitPart {
    /// The main part: its right corners are square.
    Main,
    /// The caret: its left corners are square, and an icon-only caret in the compact geometry keeps 4 pixels at its
    /// sides (`.header-action-caret`'s `padding: 2px 4px`) rather than the square an icon-only button gets. `muted`
    /// draws a neutral caret in the retired look while it is not open, for a menu none of whose choices can run now;
    /// unlike [`Button::busy`] it still opens its menu, which is where the reasons are (the old
    /// `[data-actions-unavailable="true"]` rule, a visual state rather than a disabled one).
    Caret { muted: bool },
}

/// The side facing a neighboring control in a joined row. The outward corners keep the button's ordinary radius.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum JoinSide {
    Left,
    Right,
}

/// The space between the square edges of a split button or the terminal text size controls.
pub(crate) const BUTTON_JOIN_GAP: Pixels = px(1.);

/// A button with a visible text label (and optionally a leading icon).
#[derive(IntoElement)]
pub struct Button {
    on_dark: bool,
    id: SharedString,
    label: SharedString,
    help: HoverHelp,
    role: Role,
    tier: Tier,
    icon: Option<Icon>,
    /// Animation step for a spinner that occupies the leading icon's slot while work is pending.
    spinner_step: Option<u8>,
    show_label: bool,
    /// The alternate label that needs to fit in the same box.
    reserved_label: Option<SharedString>,
    /// Only [`super::copy_button`] uses the button's own confirmation (R-5AS7H).
    pub(super) copy_text: Option<SharedString>,
    /// The accessible name, when it says more than the visible label ([`Button::accessible_name`]).
    accessible_name: Option<SharedString>,
    disabled: bool,
    /// Whether the button's action is in flight or cannot run: drawn as unavailable, ignoring activation, but still
    /// focusable ([`Button::busy`]).
    busy: bool,
    /// Whether the button's action would be refused now: drawn as unavailable, but still pressed ([`Button::refused`]).
    refused: bool,
    /// The session header's tighter geometry ([`Button::compact`]), condensed or not ([`Button::condensed`]).
    compact: Option<Compact>,
    /// The list heading band's padding for a button with words ([`Button::heading`]).
    heading: bool,
    /// The session and marked bars' ordinary geometry ([`Button::toolbar`]).
    toolbar: bool,
    /// Whether what the button opens is open; `None` for a button that opens nothing.
    expanded: Option<bool>,
    /// Whether the button's choice is the one in force; `None` for a button that is not a choice.
    pressed: Option<bool>,
    /// Whether a pressed button wears the quieter look ([`Button::quiet`]).
    quiet: bool,
    /// Whether a press leaves keyboard focus where it was ([`Button::keeps_focus_on_press`]).
    keeps_focus: bool,
    /// Whether the later presses of a double-click do nothing at all ([`Button::first_click_only`]).
    first_click_only: bool,
    /// Answers to a destructive question keep their place in the restricted Mac Tab order.
    always_tab: bool,
    /// A press throws away a recording, unsent answer or unsaved edits (R-XY93X).
    discards: bool,
    /// What the button shows in place of its label's text, when it shows more than words.
    content: Option<AnyElement>,
    /// A mark drawn over the button's corner, placed by its caller ([`Button::badge`]).
    badge: Option<AnyElement>,
    /// A fixed square side in place of the tier's padding ([`Button::square`]).
    side: Option<Pixels>,
    /// The part of a split button this is, if it is one ([`Button::split`]).
    split: Option<SplitPart>,
    /// The side whose corners flatten to face the next cell.
    joined: Option<JoinSide>,
    /// Whether an open button ([`Button::expanded`]) wears the open look; false for a disclosure
    /// ([`Button::discloses`]).
    open_look: bool,
    /// Whether a [`Tier::Rail`] entry is a row as wide as the expanded rail ([`Button::rail_row`]).
    rail_row: bool,
    on_click: Option<Handler>,
    /// What a secondary click does ([`Button::on_secondary_click`]).
    on_secondary: Option<SecondaryHandler>,
    /// Keys the owner takes before the button's own Enter and Space ([`Button::on_key_down`]).
    on_key: Option<KeyHandler>,
    focus: Option<FocusHandle>,
}

/// A button owner's own key handler ([`Button::on_key_down`]).
type KeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;

/// A button owner's secondary-click handler ([`Button::on_secondary_click`]).
type SecondaryHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;

/// The accessible name of a control that can't act now, `label` with `reason`, a sentence in the app's words, after it.
/// The control itself reports that it is unavailable, but not why, and its hover help reaches the user only as a
/// description, so the name gives the reason: "Uninstall: wait for the pending launch to finish". It does not say
/// "unavailable" itself, which the Linux app adds to the name (R-R6TZG).
pub(crate) fn unavailable_name(label: &str, reason: &str) -> String {
    let mut reason = reason.to_owned();
    if let Some(first) = reason.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    format!("{label}: {reason}")
}

impl Button {
    /// Keep the fill, ink and keyboard ring legible on a surface that stays dark
    /// when the rest of the window switches to light appearance.
    pub(crate) fn on_dark(mut self, on_dark: bool) -> Self {
        self.on_dark = on_dark;
        self
    }

    /// A button. `id` must be stable and unique among its siblings (it keys the button's element state, the tooltip
    /// owner among it, and the test bridge finds the button by it);
    /// `label` is its visible text and accessible name; `role` is what assistive technology and the test bridge see
    /// (usually [`Role::Button`], [`Role::MenuItem`] inside a menu).
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
    ) -> Self {
        Button {
            id: id.into(),
            label: label.into(),
            help,
            role,
            tier: Tier::default(),
            icon: None,
            spinner_step: None,
            show_label: true,
            reserved_label: None,
            copy_text: None,
            accessible_name: None,
            disabled: false,
            busy: false,
            refused: false,
            compact: None,
            heading: false,
            toolbar: false,
            expanded: None,
            pressed: None,
            quiet: false,
            on_dark: false,
            keeps_focus: false,
            first_click_only: false,
            always_tab: false,
            discards: false,
            content: None,
            badge: None,
            side: None,
            split: None,
            joined: None,
            open_look: true,
            rail_row: false,
            on_click: None,
            on_secondary: None,
            on_key: None,
            focus: None,
        }
    }

    /// Draw it in one of the stylesheet's tiers.
    pub fn tier(mut self, tier: Tier) -> Self {
        self.tier = tier;
        self
    }

    /// Keep this answer reachable even when Tab skips ordinary buttons (R-HHRNV).
    /// The button's own tier and discard mark still decide whether a card return is safe.
    pub(crate) fn destructive_question(mut self, destructive: bool) -> Self {
        self.always_tab = destructive;
        self
    }

    /// Mark immediate loss of work even on a danger button (R-XY93X). A card's dialog or warning
    /// distinguishes this from a Delete that asks first. Tab reach stays the same.
    pub(crate) fn discards(mut self, discards: bool) -> Self {
        self.discards = discards;
        self
    }

    /// A leading icon before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Put a spinner in the leading icon's slot. Its matching size and spacing let it replace the icon without
    /// moving the label or the neighboring controls.
    pub(crate) fn spinner(mut self, step: u8) -> Self {
        self.spinner_step = Some(step);
        self
    }

    /// An unavailable button: drawn dimmed (or with the retired fill for primary and danger) and ignoring activation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The old `aria-disabled` button: one whose action is in flight (a Save while the save runs) or cannot run for a
    /// reason its hover help explains (the session header's Restart for a session that cannot resume). Unlike
    /// [`Button::disabled`], it stays a tab stop, keeps focus and keeps its hover help, so the button the user pressed
    /// is still where focus is when the work settles, and a reason stays reachable. It ignores activation: Enter and
    /// Space stop at the button, as they do at an enabled one, instead of going on to whatever holds it. A busy neutral
    /// button shows `cursor: not-allowed`, as the old sheet gave the `aria-disabled` header Restart; no other tier
    /// does, since the old busy Save kept the button's cursor.
    ///
    /// Neutral, chip, primary and danger buttons take the retired tint and quiet ink. Ghost and outlined actions
    /// keep their existing rest looks. Assistive technology is told that the button is unavailable, as for a disabled
    /// one, but not why (R-R6TZG): a button that can say why does so in its name ([`Button::accessible_name`]).
    ///
    /// The look is applied on the next redraw, so a handler must still keep its own guard for a press that arrives
    /// before it (Rename's Save checks its draft).
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// A main action that would be refused now (the launcher's Launch while its draft is incomplete): drawn as
    /// unavailable, with the retired fill for primary and danger, but still focusable and still pressed, so a press
    /// runs the handler, which says why nothing happened. The old launcher's submit button was `aria-disabled` rather
    /// than `disabled` for exactly this (`create_form.rs` at reference commit `24bc0580`; R-ZVB57: "an
    /// incomplete attempt says why beside Launch, as does a refused Launch press").
    pub fn refused(mut self, refused: bool) -> Self {
        self.refused = refused;
        self
    }

    /// Override the visible label when the accessible name needs more context. By default the two match.
    pub fn accessible_name(mut self, name: impl Into<SharedString>) -> Self {
        self.accessible_name = Some(name.into());
        self
    }

    /// The compact geometry for inline controls. It uses 2-by-8 padding, a 13-pixel icon and a 4-pixel icon gap.
    pub fn compact(mut self) -> Self {
        self.compact.get_or_insert(Compact::Ordinary);
        self
    }

    /// Select the condensed geometry when the toolbar cannot fit its ordinary actions beside a tunnel. With `None`,
    /// a toolbar button gets the ordinary toolbar size and a compact button gets the ordinary compact size.
    pub fn condensed(mut self, condensed: Option<Condensed>) -> Self {
        self.compact = Some(condensed.map_or(Compact::Ordinary, Compact::Condensed));
        self
    }

    /// The button height the terminal text size group matches. The ordinary toolbar uses 26 pixels. Its condensed
    /// actions use 23 when only padding condenses, or 21 when the labels condense too.
    pub(crate) fn toolbar_height(condensed: Option<Condensed>) -> Pixels {
        let (line, pad) = match condensed {
            None => (TOOLBAR_LINE, TOOLBAR_PAD.0),
            Some(Condensed::Padding) => (LINE, CONDENSED_PAD),
            Some(Condensed::Words) => (CONDENSED_LINE, CONDENSED_PAD),
        };
        px(line + 2. * pad + 2. * EDGE)
    }

    /// The session list heading band's padding for a button that shows words or other content (the order title,
    /// `.session-heading .sort-title`): 2 pixels above and below and none at its sides, so its words line up with the
    /// band's edge. Hover help prefers the space below this band. The tier still gives the colors. The band's icon buttons (the old
    /// Templates and New) are 24-pixel squares instead ([`Button::square`]).
    pub fn heading(mut self) -> Self {
        self.heading = true;
        self.help_below()
    }

    /// The 26-pixel session toolbar size, shared with Stop and Delete in the marked sessions bar. A condensed look
    /// selected by [`Button::condensed`] takes precedence. Hover help opens below when there is room.
    pub fn toolbar(mut self) -> Self {
        self.toolbar = true;
        self.help_below()
    }

    /// Top-band controls and dialog answers show help below when the space is free.
    pub(crate) fn help_below(mut self) -> Self {
        self.help = self.help.below();
        self
    }

    /// The button opens something, and `expanded` says whether it is open now: `aria-expanded`, and the pressed look
    /// while it is (see the module docs). [`Tier::Readout`] and [`Tier::UpdateReady`] keep their own look. On a button
    /// that is also [`Button::pressed`], the pressed look wins.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Report `aria-expanded` on controls that keep their usual fill when they open, such as the host rail's Expand
    /// button and the launcher's Host picker. [`Button::expanded`] also applies the pressed look.
    pub fn discloses(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self.open_look = false;
        self
    }

    /// The button is one of a set of choices (the host rail's entries), and `pressed` says whether it is the one in
    /// force now: `aria-pressed`, which assistive technology hears as a toggle's state, and while pressed the old
    /// `[aria-pressed="true"]` look, the accent fill with the inverse ink and an inverse focus ring drawn inside the
    /// edge. A pressed button keeps that fill under the pointer and the keyboard ring (one step up the accent family),
    /// where the old sheet's later `.btn` hover and focus fills replaced it and left white ink on a light fill; a
    /// pressed `Tier::Nav` entry keeps its fill unchanged under the pointer, as the old section list did
    /// ([`Button::fill`] lists the pressed tiers that keep their resting fill under the ring).
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// While `quiet`, a pressed button wears a quieter look than the accent fill: the control hover fill, the primary
    /// ink and an accent edge, with its keyboard ring in the accent inside the edge, and the same fill under the
    /// pointer. The host rail's chosen entry wears it while Hosts management is shown, so that the filled Hosts control
    /// stays the one that marks the view on screen, as the old sheet drew it (the
    /// `.host-rail .btn[aria-pressed="true"]` rule under `.app-sidebar:has(.hosts-panel-toggle[aria-pressed="true"])`).
    /// It changes only the look: the button still reports itself pressed. It does nothing on a button that is not
    /// pressed.
    pub fn quiet(mut self, quiet: bool) -> Self {
        self.quiet = quiet;
        self
    }

    /// Show `content` in place of the label's text (a host's mark, or a mark beside a host's name), centered in the
    /// button's box. The label stays the button's accessible name, so content that a screen reader should not read
    /// twice needs no hiding; content holding host text draws it through the host-text element, as everywhere.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// Fit the wider of the two labels, centering the current label and icon together. A progress or
    /// confirmation label can be shorter or longer than the resting label without moving nearby controls.
    pub(crate) fn reserve_label(mut self, label: impl Into<SharedString>) -> Self {
        self.reserved_label = Some(label.into());
        self
    }

    /// Draw `badge` over the button, after its icon and content: a small corner mark such as the Hosts control's `↑`
    /// when some host has an update. The badge places itself (absolutely, against the button's own box, which is
    /// positioned for it) and draws its own look, since the old sheet gave each such mark its own rule. It is a picture
    /// only: what it means belongs in the button's accessible name and hover help, so the badge needs no role.
    pub fn badge(mut self, badge: impl IntoElement) -> Self {
        self.badge = Some(badge.into_any_element());
        self
    }

    /// Draw the button as a square of `side` with its icon or content centered, in place of its tier's padding and
    /// height: the Hosts heading's add button (`.hosts-heading .add-host-button`, a 24-pixel neutral square around the
    /// 14-pixel plus), which the tier's own padding would make 28 pixels. The tier still decides its colors and ring.
    /// For a button that shows an icon or content: a text label would be clipped to the square.
    pub fn square(mut self, side: Pixels) -> Self {
        self.side = Some(side);
        self
    }

    /// Draw a [`Tier::Rail`] entry as a row of the expanded rail (`html.host-rail-open .host-rail .btn`): as wide as the
    /// rail's column rather than the 40-pixel square, still 40 pixels high, its content laid out from the left. The
    /// content keeps its glyph in the rail's 40-pixel icon box ([`super::rail_entry`]), so the glyph stays where the
    /// collapsed square had it and only the label beside it is new. Ignored in every other tier.
    pub fn rail_row(mut self) -> Self {
        self.rail_row = true;
        self
    }

    /// Draw the button as one part of a split button. The owner lays out the gap between the two independent controls.
    pub fn split(mut self, part: SplitPart) -> Self {
        self.split = Some(part);
        self.joined(match part {
            SplitPart::Main => JoinSide::Right,
            SplitPart::Caret { .. } => JoinSide::Left,
        })
    }

    /// Square the edge facing the next cell while keeping this button's padding and behavior.
    fn joined(mut self, side: JoinSide) -> Self {
        self.joined = Some(side);
        self
    }

    /// Keys the owner handles while the button has focus, before the button's own Enter and Space activation: a key
    /// `handler` takes, by stopping its propagation, goes no further, and any other key goes on to the activation and
    /// past it. For a button that opens a list and drives it from the keyboard (the launcher's host picker, whose
    /// arrows browse its hosts, whose letters type ahead, and whose Enter picks while the list is open), the old
    /// buttons' own `onkeydown`. A disabled button takes no keys, so `handler` never runs for it; a busy one keeps focus
    /// and still hands its keys to `handler` (only its own activation stops), so a handler that must not act while the
    /// button is busy checks that itself.
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_key = Some(Rc::new(handler));
        self
    }

    /// A press leaves keyboard focus where it was instead of focusing the button, as the Linux click rule otherwise
    /// would (the focus coordinator's [`focus::OnPress::KeepControl`]); Tab still reaches it as it reaches any button.
    /// Nothing changes on macOS, where a click focuses no button anyway.
    ///
    /// For a button that must not take the keyboard from what the user is working in:
    ///
    /// - one that stands in for the window system's own, whose clicks never take focus: the Linux window's drawn title
    ///   bar (`desktop::linux_title_bar`; the migration's coordinator granted the exception on 2026-11-14);
    /// - one beside a field that the user goes on typing in: the SSH sign-in form's;
    /// - Copy and Dismiss over a terminal, so typing can continue there after either click (R-PQ114);
    /// - the terminal text size controls, for the same reason (R-V7ZBZ);
    /// - one whose own question is open beside it, which it does not ask again: a shell tab's × (`terminal::set`);
    /// - one in the approval area, so answering with the mouse leaves the keyboard alone (R-EN4P4).
    pub fn keeps_focus_on_press(mut self) -> Self {
        self.keeps_focus = true;
        self
    }

    /// Ignore the second and later clicks of a double-click. For a button that can appear under the pointer because of
    /// the click before, so that the rest of a double-click can't press something the user has not looked at yet:
    /// an answer of the question that click raised, or the close button of the tab that slid into a closed one's place.
    ///
    /// The press is refused, not the click it would complete. A check in the click handler would come too late on
    /// Linux, where the press has focused the button by then, so the user's next Enter or Space would do what the
    /// click was kept from doing. It could also miss a click: macOS reports a click count of 0 on a release that comes
    /// long after its press. Keys and a screen reader's press are never a later click.
    pub(crate) fn first_click_only(mut self, first_click_only: bool) -> Self {
        self.first_click_only = first_click_only;
        self
    }

    /// What activating the button does.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// What a secondary click does: a right press, which macOS's platform layer also makes of a Ctrl+left press (GPUI
    /// turns it into a right press before any element sees it). It runs on the press, as a context menu opens, takes the
    /// press so nothing behind the button sees it, and leaves keyboard focus where it was, as the coordinator leaves it
    /// for every press but the primary one. A disabled or busy button ignores it. The host rail's avatars open their
    /// host's menu this way (the old `oncontextmenu`).
    pub fn on_secondary_click(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_secondary = Some(Rc::new(handler));
        self
    }

    /// Use `handle` as the button's focus handle, so whoever owns it can make the button where focus starts (the prompt
    /// does, for its answers). Without it the button keeps its own handle in its element state.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Colors for this tier and state: (fill, hover fill, edge, text). Ghost buttons have no fill or edge at rest.
    pub(super) fn colors(&self, palette: &Palette) -> (Option<Token>, Token, Option<Token>, Token) {
        // Before the pressed looks: a lit bolt is reported pressed but keeps its own look.
        match self.tier {
            Tier::QuickMark { lit } => {
                let ink = if lit { palette.warn } else { palette.fg_2 };
                return (None, palette.control_hover, None, ink);
            }
            Tier::NumberKey { bound } => {
                let ink = if bound { palette.accent } else { palette.fg_2 };
                return (
                    None,
                    palette.control_hover,
                    Some(palette.border_dialog),
                    ink,
                );
            }
            _ => {}
        }
        if self.pressed == Some(true) && self.quiet {
            return (
                Some(palette.control_hover),
                palette.control_hover,
                Some(palette.accent),
                palette.fg_0,
            );
        }
        if self.pressed == Some(true) && self.tier == Tier::Nav {
            return (
                Some(palette.accent_fill),
                palette.accent_fill,
                Some(palette.accent_edge),
                palette.on_fill,
            );
        }
        if self.pressed == Some(true) && self.tier == Tier::TemplateRow {
            // In Dark appearance the usual edge is the same color as the fill. The stronger edge keeps the
            // selected template distinct from the dialog even when its editor has keyboard focus.
            return (
                Some(palette.accent_fill),
                palette.accent_fill_hover,
                Some(palette.accent),
                palette.on_fill,
            );
        }
        if self.pressed == Some(true) && self.tier == Tier::ColorChoice {
            return (
                Some(palette.accent_fill),
                palette.accent_fill,
                Some(palette.on_fill),
                palette.on_fill,
            );
        }
        if self.pressed == Some(true) {
            return (
                Some(palette.accent_fill),
                palette.accent_fill_hover,
                None,
                palette.on_fill,
            );
        }
        // After the pressed looks: a button that is both a choice in force and open (the host rail's Hosts while host
        // management shows) keeps its pressed look. The update pill keeps its red tint while its menu is open so it
        // still signals that a restart is pending.
        if self.expanded == Some(true)
            && self.open_look
            && !matches!(self.tier, Tier::Readout | Tier::UpdateReady { .. })
        {
            return (
                Some(palette.accent_fill_hover),
                palette.accent_fill_hover,
                None,
                palette.on_fill,
            );
        }
        let retired = (
            Some(palette.button_retired),
            palette.button_retired,
            None,
            palette.fg_2,
        );
        if self.muted_caret() {
            return retired;
        }
        let outlined_retired = (
            Some(palette.bg_2),
            palette.bg_2,
            Some(palette.border_dim),
            palette.fg_2,
        );
        match self.tier {
            Tier::Ghost
            | Tier::RowMenu { on_fill: false }
            | Tier::FieldRemove
            | Tier::TerminalTab => (None, palette.control_hover, None, palette.fg_1),
            Tier::TerminalTabClose { on_fill: false } => {
                (None, palette.danger_bg_dim, None, palette.fg_1)
            }
            Tier::TerminalTabClose { on_fill: true } => {
                (None, palette.danger_bg, None, palette.on_fill)
            }
            // Returned above, before the pressed looks.
            Tier::QuickMark { .. } | Tier::NumberKey { .. } => {
                (None, palette.control_hover, None, palette.fg_2)
            }
            Tier::RowMenu { on_fill: true } => {
                (None, palette.accent_fill_hover, None, palette.on_fill)
            }
            Tier::OnBanner => (
                None,
                palette.danger_fill_hover,
                Some(palette.danger_soft),
                palette.on_fill,
            ),
            // No hover change: the old entries were bare buttons, without the `.btn` hover fill.
            Tier::BrowseRow => (
                Some(palette.well),
                palette.well,
                Some(palette.border),
                palette.fg_0,
            ),
            Tier::Neutral | Tier::Chip if self.busy => retired,
            Tier::Neutral | Tier::Chip | Tier::IconChoice => (
                Some(palette.button_rest),
                palette.button_hover,
                None,
                palette.fg_0,
            ),
            Tier::Rail => (None, palette.bg_2, None, palette.fg_1),
            Tier::Waiting => (
                Some(palette.bg_2),
                palette.control_hover,
                Some(palette.warn),
                palette.fg_0,
            ),
            Tier::Nav | Tier::TemplateRow => (None, palette.control_hover, None, palette.fg_0),
            Tier::ColorChoice => (None, theme::TRANSPARENT, None, palette.fg_0),
            Tier::Tunnel => (
                Some(palette.tunnel_bg),
                palette.tunnel_bg,
                Some(palette.tunnel_border),
                palette.tunnel_fg,
            ),
            Tier::Link => (None, theme::TRANSPARENT, None, palette.link),
            Tier::Readout => (None, theme::TRANSPARENT, None, palette.fg_1),
            Tier::UpdateReady { pulsing: true } => (
                Some(palette.danger_wash_pulse),
                palette.danger_wash_pulse,
                None,
                palette.update_ready_pulse_ink,
            ),
            Tier::UpdateReady { pulsing: false } => (
                Some(palette.danger_wash),
                palette.danger_wash_hover,
                None,
                palette.danger_strong,
            ),
            Tier::HostUpdate { required } => {
                let ink = if required {
                    palette.danger_strong
                } else {
                    palette.warn
                };
                (None, palette.control_hover, Some(ink), ink)
            }
            Tier::Primary | Tier::Danger if self.disabled || self.busy || self.refused => retired,
            Tier::Primary => (
                Some(palette.accent_fill),
                palette.primary_button_hover,
                None,
                palette.on_fill,
            ),
            Tier::Danger => (
                Some(palette.danger_bg),
                palette.danger_button_hover,
                None,
                palette.on_fill,
            ),
            Tier::DangerGhost if self.disabled || self.busy => {
                (None, palette.bg_2, None, palette.fg_2)
            }
            Tier::DangerGhost => (None, palette.danger_bg_dim, None, palette.danger),
            Tier::DangerOutline if self.disabled => outlined_retired,
            Tier::DangerOutline => (
                None,
                palette.danger_bg_dim,
                Some(palette.danger),
                palette.danger,
            ),
            Tier::PrimaryOutline if self.disabled => outlined_retired,
            Tier::PrimaryOutline => (
                None,
                palette.control_hover,
                Some(palette.accent),
                palette.accent,
            ),
        }
    }

    /// A muted caret still opens its menu so the user can read why its choices are unavailable. Its quiet tint
    /// remains through hover and pointer down until the menu actually opens.
    fn muted_caret(&self) -> bool {
        self.expanded != Some(true)
            && self.tier == Tier::Neutral
            && self.split == Some(SplitPart::Caret { muted: true })
    }

    /// Pointer-down fill for the tinted and solid actions. Chosen options, open menus and muted carets keep their
    /// state colors. Busy and disabled buttons keep their resting fill even when their hover help is reachable.
    pub(super) fn held_fill(&self, palette: &Palette) -> Option<Token> {
        if self.disabled
            || self.busy
            || self.muted_caret()
            || self.pressed == Some(true)
            || (self.expanded == Some(true) && self.open_look)
        {
            return None;
        }
        match self.tier {
            Tier::Neutral | Tier::Chip | Tier::IconChoice => Some(palette.button_held),
            Tier::Primary if !self.refused => Some(palette.accent_fill_hover),
            Tier::Danger if !self.refused => Some(palette.danger_fill_hover),
            _ => None,
        }
    }

    /// The fill the button draws, from the fills [`Button::colors`] gives it: `hovered` says the pointer is over an
    /// active button, `focused` that an enabled one shows the keyboard ring. The pointer draws the hover fill, and so
    /// does the ring, which the old sheet gave every `.btn` (`.btn:focus-visible`) so a ghost button's box shows. These
    /// keep their resting fill under the ring instead, as the old sheet drew them (decided by the migration's
    /// orchestrator on 2026-11-16 for the tab and 2026-11-17 for the rest):
    ///
    /// - the shown terminal's tab, even with the pointer over it, so a keyboard user can still tell which terminal is
    ///   shown (`.tab.selected:focus-visible { background: var(--accent-fill) }`, which outranked its hover rule);
    /// - a template row and a host icon choice, chosen or not, whose old buttons were not `.btn` and whose focus rules
    ///   drew only the ring, so the pointer still draws their hover fill over it;
    /// - a quick-launch bolt, lit or not, also not a `.btn`, which drew no fill at all (the pointer still draws the
    ///   hover fill, the departure [`Tier::QuickMark`] describes);
    /// - the Settings section list's entries, the inline readout controls and the pending-update pill, where the ring
    ///   leaves the existing tint or text box visible.
    ///
    /// The unit tests call this directly to cover both the resting and hover background lookups. The focused version
    /// readout golden also checks that `render` keeps the pill's tint under its focus ring.
    pub(super) fn fill(&self, palette: &Palette, hovered: bool, focused: bool) -> Option<Token> {
        let (rest, hover, _, _) = self.colors(palette);
        match self.tier {
            Tier::TerminalTab if self.pressed == Some(true) && focused => rest,
            _ if hovered => Some(hover),
            _ if !focused => rest,
            Tier::Nav | Tier::Readout | Tier::UpdateReady { .. } | Tier::QuickMark { .. } => rest,
            Tier::TemplateRow | Tier::IconChoice => rest,
            _ => Some(hover),
        }
    }

    /// The ink the button draws its words and icon in, for content its owner draws in place of the label
    /// ([`Button::content`]) that must match it: a shell tab's leading terminal mark is an icon in that content, and an
    /// SVG takes no ink from its parent, so its owner reads the ink here rather than repeating the tier's choice.
    pub(crate) fn ink(&self, palette: &Palette) -> Token {
        self.colors(palette).3
    }

    /// The ink an active button turns under the pointer, where its tier changes it: a field's ✕
    /// (`.templates-remove:hover { color: var(--danger) }`, drawn as text) and an ordinary tab's × (`.tab-close:hover`,
    /// drawn as an icon) turn red, as a warning before a press that removes something. The render applies it to words
    /// and to an icon alike. The shown tab's × keeps its inverse ink, which the solid danger
    /// fill under it already sets apart, since the danger red would not read on that fill.
    pub(super) fn hover_ink(&self, palette: &Palette) -> Option<Token> {
        matches!(
            self.tier,
            Tier::FieldRemove | Tier::TerminalTabClose { on_fill: false }
        )
        .then_some(palette.danger)
    }
}

impl RenderOnce for Button {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(text) = self.copy_text.take() {
            let feedback = window.use_keyed_state(
                ElementId::Name(format!("{}-copy-feedback", self.id).into()),
                cx,
                |_, _| super::CopyFeedback::default(),
            );
            // Keep both labels in the measurement even while confirming. Some callers also give the button
            // a more specific accessible name ("Copy from session ID"), which must change with its label.
            if feedback.read(cx).confirming_text(&text) {
                self.reserved_label =
                    Some(std::mem::replace(&mut self.label, super::COPIED.into()));
                self.accessible_name = None;
            } else {
                self = self.reserve_label(super::COPIED);
            }
            self = self.on_click(move |_, _, cx| {
                super::copy_button::write(&text, cx);
                feedback.update(cx, |feedback, cx| feedback.confirm(&text, cx));
            });
        }
        let palette = if self.on_dark {
            &theme::DARK
        } else {
            theme::palette(cx)
        };
        let (_, _, edge, text) = self.colors(palette);
        let radius = match self.tier {
            Tier::ColorChoice => px(COLOR_CHOICE_SIZE / 2.),
            Tier::Waiting => metrics::RADIUS_MD,
            Tier::NumberKey { .. } => metrics::RADIUS_CAP,
            Tier::UpdateReady { .. } => px(5.),
            _ => metrics::RADIUS_SM,
        };
        let bordered = !matches!(
            self.tier,
            Tier::Link | Tier::Readout | Tier::UpdateReady { .. }
        );
        let focus = self.focus.clone().unwrap_or_else(|| {
            focus::control_handle(
                ElementId::Name(format!("{}-focus", self.id).into()),
                window,
                cx,
            )
        });
        let ring = focus::shows_ring(&focus, window, cx);
        // The lifecycle buttons' condensed look: smaller text and line, no side padding, a narrower gap.
        let words = self.compact == Some(Compact::Condensed(Condensed::Words));
        let toolbar = self.toolbar && !matches!(self.compact, Some(Compact::Condensed(_)));
        let caret = matches!(self.split, Some(SplitPart::Caret { .. }));
        // `.banner-reclaim` overrides `.btn`'s padding to fit inside the banner's 4-pixel band.
        let (pad_y, pad_x) = match self.tier {
            _ if self.heading => (px(HEADING_WORDS_PAD.0), px(HEADING_WORDS_PAD.1)),
            _ if toolbar => (
                px(TOOLBAR_PAD.0),
                px(if caret { CARET_PAD_X } else { TOOLBAR_PAD.1 }),
            ),
            Tier::OnBanner => metrics::BANNER_BUTTON_PAD,
            Tier::RowMenu { .. } => (px(0.), px(ROW_MENU_PAD_X)),
            // Condensed before the compact geometry it replaces, the caret's included.
            _ if words => (px(CONDENSED_PAD), px(0.)),
            _ if self.compact == Some(Compact::Condensed(Condensed::Padding)) => {
                (px(CONDENSED_PAD), px(CONDENSED_PAD))
            }
            _ if self.compact.is_some() && matches!(self.split, Some(SplitPart::Caret { .. })) => {
                (px(COMPACT_PAD.0), px(CARET_PAD_X))
            }
            Tier::Ghost | Tier::Neutral | Tier::Primary | Tier::Danger
                if self.compact.is_some() =>
            {
                (px(COMPACT_PAD.0), px(COMPACT_PAD.1))
            }
            Tier::Rail
            | Tier::Link
            | Tier::Readout
            | Tier::IconChoice
            | Tier::FieldRemove
            | Tier::TerminalTabClose { .. } => (px(0.), px(0.)),
            Tier::UpdateReady { .. } => (px(2.), px(7.)),
            Tier::ColorChoice => (px(COLOR_CHOICE_PAD), px(COLOR_CHOICE_PAD)),
            Tier::Chip => (px(CHIP_PAD.0), px(CHIP_PAD.1)),
            Tier::Nav => (px(NAV_PAD.0), px(NAV_PAD.1)),
            Tier::QuickMark { .. } => (px(QUICK_MARK_PAD.0), px(QUICK_MARK_PAD.1)),
            Tier::NumberKey { .. } => (px(NUMBER_KEY_PAD), px(NUMBER_KEY_PAD)),
            Tier::Tunnel => (px(TUNNEL_PAD.0), px(TUNNEL_PAD.1)),
            Tier::TerminalTab => (px(TERMINAL_TAB_PAD.0), px(TERMINAL_TAB_PAD.1)),
            Tier::TemplateRow => (px(TEMPLATE_ROW_PAD.0), px(TEMPLATE_ROW_PAD.1)),
            Tier::HostUpdate { .. } => (px(HOST_UPDATE_PAD.0), px(HOST_UPDATE_PAD.1)),
            Tier::Waiting => (px(WAITING_PAD.0), px(WAITING_PAD.1)),
            Tier::Ghost
            | Tier::Neutral
            | Tier::Primary
            | Tier::Danger
            | Tier::DangerGhost
            | Tier::DangerOutline
            | Tier::PrimaryOutline
            | Tier::BrowseRow => metrics::BUTTON_PAD,
        };
        // A fixed square centers what it shows instead of padding it.
        let (pad_y, pad_x) = if self.side.is_some() {
            (px(0.), px(0.))
        } else {
            (pad_y, pad_x)
        };
        let pressed = self.pressed == Some(true);
        let ring_color = match self.tier {
            // The quiet look's fill is light in the light palette, where the inverse ring would not show.
            _ if pressed && self.quiet => palette.accent,
            _ if pressed => palette.on_fill,
            Tier::OnBanner
            | Tier::RowMenu { on_fill: true }
            | Tier::TerminalTabClose { on_fill: true } => palette.on_fill,
            Tier::Ghost
            | Tier::Neutral
            | Tier::Primary
            | Tier::Danger
            | Tier::DangerGhost
            | Tier::DangerOutline
            | Tier::PrimaryOutline
            | Tier::Rail
            | Tier::Chip
            | Tier::Link
            | Tier::Readout
            | Tier::UpdateReady { .. }
            | Tier::Nav
            | Tier::QuickMark { .. }
            | Tier::NumberKey { .. }
            | Tier::TemplateRow
            | Tier::BrowseRow
            | Tier::FieldRemove
            | Tier::IconChoice
            | Tier::ColorChoice
            | Tier::Tunnel
            | Tier::TerminalTab
            | Tier::TerminalTabClose { on_fill: false }
            | Tier::HostUpdate { .. }
            | Tier::Waiting
            | Tier::RowMenu { on_fill: false } => palette.accent,
        };
        // An icon-only button is otherwise as high as its icon plus its padding and square; the row menu's box is the
        // old toggle's, set by its text line and its own side padding; a rail entry is a fixed square.
        let (pad_x, height) = match self.tier {
            _ if self.side.is_some() => (pad_x, self.side),
            _ if toolbar => (pad_x, Some(Self::toolbar_height(None))),
            Tier::RowMenu { .. } => (pad_x, Some(px(ROW_MENU_HEIGHT))),
            Tier::Rail => (pad_x, Some(px(RAIL_SIZE))),
            // The bolt keeps its tall, narrow box (`padding: 10px 5px`), not the square an icon-only button gets.
            Tier::QuickMark { .. } => (pad_x, None),
            Tier::IconChoice => (pad_x, Some(px(ICON_CHOICE_SIZE))),
            Tier::ColorChoice => (pad_x, Some(px(COLOR_CHOICE_SIZE))),
            Tier::TerminalTabClose { .. } => (pad_x, Some(px(TERMINAL_TAB_CLOSE_SIDE))),
            _ if self.show_label || self.content.is_some() => (pad_x, None),
            // A split button's caret keeps its own side padding, and takes its height from the main part beside it.
            _ if matches!(self.split, Some(SplitPart::Caret { .. })) => (pad_x, None),
            _ => (pad_y, None),
        };
        // A rail entry, an appearance choice and a button given a side are squares that never give up their width; an
        // expanded rail's row is as wide as its column instead.
        let rail_row = self.rail_row && self.tier == Tier::Rail;
        let square = self.side.is_some()
            || (self.tier == Tier::Rail && !rail_row)
            || matches!(
                self.tier,
                Tier::IconChoice | Tier::ColorChoice | Tier::TerminalTabClose { .. }
            );
        // `.btn.host-update-button`'s `flex: 0 0 auto`: the row's name gives way first.
        let rigid = matches!(
            self.tier,
            Tier::HostUpdate { .. } | Tier::TerminalTab | Tier::TerminalTabClose { .. }
        );
        let enabled = !self.disabled;
        // A busy button stays focusable (`enabled`), but nothing it does acts then (`active`).
        let active = enabled && !self.busy;
        let handler = self.on_click.clone().filter(|_| active);
        // A busy button still takes Enter and Space, doing nothing with them, so a press while busy does nothing at
        // all, rather than going on up to whatever holds the button, as it would from a button that does not take
        // them.
        let key_handler: Option<Handler> = if enabled && self.busy {
            Some(Rc::new(|_: &ClickEvent, _: &mut Window, _: &mut App| {}))
        } else {
            handler.clone()
        };

        let gap = match (toolbar, self.compact) {
            (true, _) => TOOLBAR_ICON_GAP,
            (_, Some(Compact::Condensed(Condensed::Words))) => CONDENSED_GAP,
            (_, Some(_)) => px(COMPACT_GAP),
            (_, None) => px(6.),
        };
        let mut button = div()
            .id(ElementId::Name(self.id.clone()))
            .relative()
            // Tests find a control by its id; this records nothing outside test builds.
            .debug_selector(|| self.id.to_string())
            .role(self.role)
            .aria_label(
                self.accessible_name
                    .clone()
                    .unwrap_or_else(|| self.label.clone()),
            )
            // Not for a split button's muted caret: it still opens its menu, where each choice says why (R-CTR2H).
            .aria_disabled(self.disabled || self.busy || self.refused)
            .flex()
            .items_center()
            .justify_center()
            .gap(gap)
            .py(pad_y)
            .px(pad_x)
            .when_some(height, |button, height| button.h(height))
            .when_some(height.filter(|_| square), |button, side| {
                button.w(side).flex_none()
            })
            .when(rigid, |button| button.flex_none())
            .when(rail_row, |button| {
                button.w_full().flex_none().justify_start()
            })
            // A chip yields its width to the row it sits in (`min-width: 0; max-width: 100%`), and its content cuts
            // the host's name short.
            .when(self.tier == Tier::Chip, |button| {
                button.min_w_0().max_w_full()
            })
            .when_some(self.expanded, |button, expanded| {
                button.aria_expanded(expanded)
            })
            .when_some(self.pressed, |button, pressed| {
                button.aria_toggled(if pressed {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .rounded(radius)
            .when(self.joined == Some(JoinSide::Right), |button| {
                button.rounded_tr(px(0.)).rounded_br(px(0.))
            })
            .when(self.joined == Some(JoinSide::Left), |button| {
                button.rounded_tl(px(0.)).rounded_bl(px(0.))
            })
            // Inline controls sit on the text line. The update pill takes its box from padding and tint alone.
            .when(bordered, |button| button.border_1())
            .when(self.tier == Tier::Link, |button| button.underline())
            .text_size(metrics::TEXT_SM)
            .line_height(px(LINE))
            .when(
                // Menu rows keep their normal weight even when a popover builds them from buttons.
                !matches!(
                    self.tier,
                    Tier::Link
                        | Tier::Readout
                        | Tier::Nav
                        | Tier::TemplateRow
                        | Tier::BrowseRow
                        | Tier::Rail
                        | Tier::Waiting
                ) && !matches!(
                    self.role,
                    Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
                ),
                |button| button.font_weight(FontWeight::MEDIUM),
            )
            .when(words, |button| {
                button
                    .text_size(px(CONDENSED_TEXT))
                    .line_height(px(CONDENSED_LINE))
            })
            .when(toolbar, |button| {
                button.text_size(TOOLBAR_TEXT).line_height(px(TOOLBAR_LINE))
            })
            .text_color(theme::color(text))
            // A transparent edge where a tier has none keeps every tier the same size.
            .border_color(theme::color(edge.unwrap_or(theme::TRANSPARENT)))
            // `.tab-close:disabled { opacity: 0.5 }`: a × whose tab is closing, or that cannot be pressed, reads so. A
            // host's inline Update that waits for something reads like a disabled one, which is dimmed below.
            .when(
                matches!(self.tier, Tier::TerminalTabClose { .. }) && (self.busy || self.disabled)
                    || matches!(self.tier, Tier::HostUpdate { .. }) && self.busy,
                |button| button.opacity(0.5),
            )
            // `.session-tunnel-toggle`: `gap: 3px`, `font-size: 11px`, `line-height: 1.4`, `border-radius: 8px`.
            .when(self.tier == Tier::Tunnel, |button| {
                button
                    .gap(px(3.))
                    .text_size(px(11.))
                    .line_height(px(15.))
                    .rounded(px(8.))
            })
            .when(self.tier == Tier::Nav, |button| {
                button
                    .justify_start()
                    .gap(px(8.))
                    .min_w_0()
                    .text_size(metrics::TEXT_MD)
                    .line_height(px(NAV_LINE_HEIGHT))
            })
            // The waiting header fills the region's width and lays its content out from the left (`text-align:
            // left`), at the browser's default button size with its `normal` line height.
            .when(self.tier == Tier::Waiting, |button| {
                button
                    .justify_start()
                    .w_full()
                    .min_w_0()
                    .text_size(px(WAITING_TEXT))
                    .line_height(px(16.))
            })
            // A template's row fills its row's width and lays its lines out from the left (`text-align: left`); the
            // lines may shrink, so a long name or summary is cut rather than widening the list.
            .when(self.tier == Tier::TemplateRow, |button| {
                button.w_full().min_w_0().justify_start()
            })
            .when(matches!(self.tier, Tier::NumberKey { .. }), |button| {
                button
                    .w(px(NUMBER_KEY_WIDTH))
                    .when(self.tier == (Tier::NumberKey { bound: false }), |cap| {
                        cap.border_dashed()
                    })
            })
            .when(self.tier == Tier::BrowseRow, |button| {
                button
                    .w_full()
                    .min_w_0()
                    .min_h(px(BROWSE_ROW_MIN_HEIGHT))
                    .text_size(metrics::TEXT_ROW_TITLE)
                    .font_weight(FontWeight::SEMIBOLD)
            })
            .when(self.tier == Tier::FieldRemove, |button| {
                button
                    .w(px(FIELD_REMOVE_SIZE.0))
                    .h(px(FIELD_REMOVE_SIZE.1))
                    .flex_none()
            });
        // The fill away from the pointer, and (for an active button, below) the one under it: both from `fill`, which
        // says how keyboard focus changes each.
        let focused = ring && enabled;
        button = button.when_some(self.fill(palette, false, focused), |button, fill| {
            button.bg(theme::color(fill))
        });
        if ring && pressed {
            // A pressed button's ring is the inverse ink inside its edge (`outline-color: var(--on-fill);
            // outline-offset: -4px`), as the old rail drew it: the accent ring would not read against the accent fill.
            // The old navigation entries drew it a pixel further out (`outline-offset: -3px`). So did the chosen color
            // swatch, whose ring is round: a browser's outline follows the button's radius, so the old ring was a
            // circle inside the swatch's round edge. Here the ring box is the circle's side less the 1-pixel edge and
            // the inset on each side, and its radius is half that, or the ring is a small square cut into the circle.
            let (inset, radius) = match self.tier {
                Tier::Nav => (px(1.), metrics::RADIUS_SM - px(1.)),
                Tier::ColorChoice => (px(1.), px(COLOR_CHOICE_SIZE / 2. - 2.)),
                _ => (px(2.), px(1.)),
            };
            button = button.child(super::focus_ring(inset.into(), ring_color).rounded(radius));
        } else if ring {
            // The old `outline: 2px solid var(--accent); outline-offset: 1px`, drawn as a ring element because GPUI has
            // no outline: two pixels wide, one pixel clear of the button's edge.
            button = button.child(super::focus_ring(px(-3.).into(), ring_color).rounded(
                match self.tier {
                    Tier::NumberKey { .. } | Tier::Waiting => metrics::RADIUS_CAP + px(3.),
                    Tier::UpdateReady { .. } => radius + px(3.),
                    _ => metrics::RADIUS_SM + px(3.),
                },
            ));
        }
        // The hover ink reaches words through the box's own hover style, since text takes its ink from its parent,
        // but an icon is an SVG, which takes none: it gets the same ink from a group hover on the box (an ordinary
        // tab's ×). Color only, so the group hover changes no layout (`copy_field`'s rule).
        let hover_ink = self.hover_ink(palette).filter(|_| active);
        let icon_group: Option<SharedString> = hover_ink
            .filter(|_| self.icon.is_some() && self.spinner_step.is_none())
            .map(|_| format!("{}-hover-ink", self.id).into());
        if let Some(group) = &icon_group {
            button = button.group(group.clone());
        }
        if active {
            let hover_fill = self.fill(palette, true, focused);
            button = button.cursor_pointer().hover(move |style| {
                let style = match hover_fill {
                    Some(fill) => style.bg(theme::color(fill)),
                    None => style,
                };
                match hover_ink {
                    Some(ink) => style.text_color(theme::color(ink)),
                    None => style,
                }
            });
            if let Some(fill) = self.held_fill(palette) {
                button = button.active(move |style| style.bg(theme::color(fill)));
            }
        } else if enabled && self.busy && self.tier == Tier::Neutral {
            // The old sheet's `cursor: not-allowed` on the `aria-disabled` header Restart, which still answers the
            // hover. Only the neutral tier: the old busy Save (a primary) kept the button's cursor.
            button = button.cursor_not_allowed();
        } else if !enabled
            && matches!(
                self.tier,
                Tier::Ghost
                    | Tier::Neutral
                    | Tier::OnBanner
                    | Tier::RowMenu { .. }
                    | Tier::Rail
                    | Tier::Chip
                    | Tier::Link
                    | Tier::Readout
                    | Tier::UpdateReady { .. }
                    | Tier::Nav
                    | Tier::QuickMark { .. }
                    | Tier::NumberKey { .. }
                    | Tier::TemplateRow
                    | Tier::BrowseRow
                    | Tier::FieldRemove
                    | Tier::IconChoice
                    | Tier::ColorChoice
                    | Tier::HostUpdate { .. }
                    | Tier::Waiting
            )
        {
            button = button.opacity(0.5);
        }
        let icon_size = if self.compact.is_some() && !toolbar {
            px(COMPACT_ICON)
        } else {
            TOOLBAR_ICON
        };
        let glyph = if let Some(step) = self.spinner_step {
            Some(super::spinner_icon(step, icon_size, theme::color(text)).into_any_element())
        } else {
            self.icon.map(|icon| {
                svg()
                    .path(icon.path())
                    .size(icon_size)
                    .text_color(theme::color(text))
                    .when_some(icon_group.zip(hover_ink), |glyph, (group, ink)| {
                        glyph.group_hover(group, move |style| style.text_color(theme::color(ink)))
                    })
                    .into_any_element()
            })
        };
        if let Some(reserved) = self.reserved_label {
            // The column takes its width from both labels and its height from one. Include the icon slot
            // exactly once so the overlay can center icon and words as a group.
            let sizer = div()
                .invisible()
                .flex()
                .gap(gap)
                .children(glyph.as_ref().map(|_| div().size(icon_size)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(self.label.clone())
                        .child(div().h(px(0.)).overflow_hidden().child(reserved)),
                );
            let group = div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .gap(gap)
                .children(glyph)
                .child(self.label);
            button = button.child(
                div()
                    .relative()
                    .whitespace_nowrap()
                    .child(sizer)
                    .child(group),
            );
        } else {
            button = button.children(glyph);
            if let Some(content) = self.content {
                button = button.child(content);
            } else if self.show_label && self.tier == Tier::Nav {
                button = button.child(div().min_w_0().truncate().child(self.label));
            } else if self.show_label {
                button = button.child(self.label);
            }
        }
        if let Some(badge) = self.badge {
            button = button.child(badge);
        }
        if let Some(on_secondary) = self.on_secondary.clone().filter(|_| active) {
            button = button.on_mouse_down(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                on_secondary(event, window, cx);
            });
        }
        if self.first_click_only {
            // An element of its own over the button, border included, since GPUI hands a press to the topmost element
            // first. A listener on the button itself would run after GPUI had noted the press as the start of a click.
            let edge = if bordered { px(-1.) } else { px(0.) };
            button = button.child(div().absolute().inset(edge).on_mouse_down(
                MouseButton::Left,
                |event, window, cx| {
                    if event.click_count > 1 {
                        window.prevent_default();
                        cx.stop_propagation();
                    }
                },
            ));
        }
        // Rail and list help rings sit just inside these buttons' borders. A selected button uses the same
        // inverse ink for its ring as for its words so both remain visible against the accent fill.
        let list_help = matches!(
            self.help.placement,
            crate::layers::HelpPlacement::List { .. }
        );
        let help = if self.tier == Tier::Rail || list_help {
            let inset = if bordered { px(1.) } else { px(0.) };
            let mut help = self.help.ring_radius((radius - inset).max(px(0.)));
            if text == palette.on_fill {
                help = help.ring_on_fill();
            }
            if list_help { help } else { help.beside_rail() }
        } else {
            self.help
        };
        let help = help.unavailable(self.disabled || self.busy);
        let button =
            super::with_hover_help(button, &self.id, &help, true, Some(&focus), window, cx);
        let button = if enabled {
            let on_press = if self.keeps_focus {
                focus::OnPress::KeepControl
            } else {
                focus::OnPress::Control
            };
            let button = focus::track_button(
                button,
                &focus,
                on_press,
                focus::ButtonFocus {
                    danger: self.tier.is_destructive(),
                    discards: self.discards,
                    always_tab: self.always_tab,
                },
            );
            // Registered before the activation below, so the owner's handler sees each key first.
            match self.on_key {
                Some(on_key) => {
                    button.on_key_down(move |event, window, cx| on_key(event, window, cx))
                }
                None => button,
            }
        } else {
            // Not tracked, so neither Tab nor a click can focus it; a press of any mouse button is still this
            // control's, so it does not reach the page's empty-space handler and move focus.
            button.on_any_mouse_down(|_, window, _| window.prevent_default())
        };
        // The activating press never reaches the ordinary prevent_default handlers above.
        let button = button.child(crate::desktop::title_band::button_region(bordered));
        super::activate_on_click(
            super::activate_on_enter_or_space(button, key_handler),
            handler,
        )
    }
}

/// A button that shows only an icon. Its label is still required: it is the accessible name, and the hover help
/// carries the words a sighted user would otherwise lack.
#[derive(IntoElement)]
pub struct IconButton(Button);

impl IconButton {
    /// An icon-only button; see [`Button::new`] for the arguments.
    pub fn new(
        id: impl Into<SharedString>,
        icon: Icon,
        label: impl Into<SharedString>,
        help: HoverHelp,
        role: Role,
    ) -> Self {
        let mut button = Button::new(id, label, help, role).icon(icon);
        button.show_label = false;
        IconButton(button)
    }

    /// See [`Button::tier`].
    pub fn tier(self, tier: Tier) -> Self {
        IconButton(self.0.tier(tier))
    }

    /// Removing a row can discard typed text even when its icon has ordinary styling.
    pub(crate) fn discards(self, discards: bool) -> Self {
        IconButton(self.0.discards(discards))
    }

    /// See [`Button::disabled`].
    pub fn disabled(self, disabled: bool) -> Self {
        IconButton(self.0.disabled(disabled))
    }

    /// See [`Button::pressed`].
    pub fn pressed(self, pressed: bool) -> Self {
        IconButton(self.0.pressed(pressed))
    }

    /// See [`Button::busy`]: the Templates list's bolts keep focus while the mark's write is in flight.
    pub fn busy(self, busy: bool) -> Self {
        IconButton(self.0.busy(busy))
    }

    /// See [`Button::expanded`].
    pub fn expanded(self, expanded: bool) -> Self {
        IconButton(self.0.expanded(expanded))
    }

    /// See [`Button::on_click`].
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        IconButton(self.0.on_click(handler))
    }

    /// See [`Button::focus`].
    pub fn focus(self, handle: &FocusHandle) -> Self {
        IconButton(self.0.focus(handle))
    }

    /// See [`Button::square`].
    pub fn square(self, side: Pixels) -> Self {
        IconButton(self.0.square(side))
    }

    /// See [`Button::badge`]: the Hosts control's `↑`.
    pub fn badge(self, badge: impl IntoElement) -> Self {
        IconButton(self.0.badge(badge))
    }

    /// See [`Button::keeps_focus_on_press`].
    pub fn keeps_focus_on_press(self) -> Self {
        IconButton(self.0.keeps_focus_on_press())
    }

    /// See [`Button::first_click_only`]: a shell tab's close button.
    pub(crate) fn first_click_only(self, first_click_only: bool) -> Self {
        IconButton(self.0.first_click_only(first_click_only))
    }

    /// See [`Button::compact`]: the session header's split carets.
    pub fn compact(self) -> Self {
        IconButton(self.0.compact())
    }

    /// See [`Button::condensed`]: the session header's carets while its row is short of width.
    pub fn condensed(self, condensed: Option<Condensed>) -> Self {
        IconButton(self.0.condensed(condensed))
    }

    /// Use the session toolbar's height and icon size, with the compact look still available for a narrow pane.
    pub(crate) fn toolbar(self) -> Self {
        IconButton(self.0.toolbar())
    }

    /// See [`Button::split`].
    pub fn split(self, part: SplitPart) -> Self {
        IconButton(self.0.split(part))
    }

    /// Join a neighboring cell at this edge while keeping the ordinary icon-button geometry.
    pub(crate) fn joined(self, side: JoinSide) -> Self {
        IconButton(self.0.joined(side))
    }

    /// See [`Button::on_key_down`]: a caret that opens its menu with Down and Up.
    pub fn on_key_down(
        self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        IconButton(self.0.on_key_down(handler))
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.render(window, cx)
    }
}
