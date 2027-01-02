//! The session view's terminals: the agent terminal and one per shell tab, all attached at once under one lease, with
//! the strip that chooses which one shows.
//!
//! `CONTRACT/terminal-tabs.md`: the view "supports additional terminal tabs: plain shells spawned in the session's
//! working directory" (R-DR3QM), which "survive client disconnects and supervisor restarts like the agent terminal"
//! (R-W8CDF), and "A tab whose process exits on its own is reaped silently" (R-X6VMT). Ported from the old app's
//! `tabs.rs` and the tab half of `session_view.rs` (reference commit `24bc0580`). Here's the TLDR of the mechanics:
//!
//! - **The tabs are the helm's list.** The set follows the open session's pushed row: its `tabs`, in creation order,
//!   each named "Terminal N" from its stored number or a fallback (R-PEVNX, [`farhelm_proto::tab_numbers`]). A tab
//!   opened from another client appears; one closed or reaped anywhere goes, and its terminal and stream with it. A
//!   reaped tab says nothing on its way out (its terminal's status line stays silent for a tab that was attached and
//!   then closed).
//! - **The main surface is the agent's kind's.** The main tab shows the session's agent terminal, or, for a directly
//!   integrated agent (`AgentKind::stream_kind`), its direct-agent surface ([`MainSurface`], `crate::direct_agent`),
//!   chosen from the pushed row and rebuilt if the row arrives after the set was made. The shell tabs are terminals
//!   either way and take the main surface's tunnel list. Upload notices an old view left go to what the pane shows,
//!   as for a terminal: the direct-agent surface has attachments of its own ([`MainSurface::attachments`]).
//! - **Replacing the agent leaves the set in place.** Even two successive chats have separate streams,
//!   editors and prompts. The main surface owns those. Keeping the set keeps the shell viewers attached
//!   and gives a tab still opening somewhere to deliver its early keystrokes.
//! - **The recovery card takes only the main tab's place.** When the agent's terminal is lost while shell tabs are
//!   listed, the session pane keeps the set and says that the card applies ([`TerminalSet::set_card`], R-S4T8H). The
//!   main surface then goes, stream and all, for a stand-in that attaches nothing ([`MainSurface::Card`]), and the
//!   strip and the shell tabs carry on; New terminal is unavailable. The pane draws the card itself, while the main tab
//!   is the one shown, and makes the real surface again in this same set when the terminal is back. Should the last
//!   shell tab go first, the set stays and draws no strip: it still knows that the close chord followed a tab.
//! - **Every terminal stays attached; choosing one only changes which is drawn.** The old app attached every tab at
//!   once and rejected attach-on-choose, since each switch would pay a full replay. Only the chosen terminal is drawn
//!   here; it hands its measured pane to the set, which fits the hidden ones to the same pane, so a hidden tab attaches,
//!   replays its history and keeps real rows and columns (and is resized with the window and the text size).
//! - **One lease for the view.** The main surface and every tab attach under one [`AttachmentLease`]. A recent
//!   conversation can outlive its set (R-CZFGC). New shell viewers must use the lease that came back with it or
//!   their first attach would displace it (R-CQ5K5). They share its tunnel list too, since tunnels belong to the
//!   session. A tunnel a tab opens shows in the top row's pill.
//! - **Each terminal attaches on its own.** A tab the set learns about opens its stream at its first fit, whatever the
//!   other terminals are doing, and a terminal whose stream stopped (a stalled viewer, a refused attach) waits for its
//!   own Reconnect. One UI holds the helm at a time, and a window that loses it goes inert as a whole, so there is no
//!   other window whose terminals a new tab's attach could take back (decided by the migration's orchestrator on
//!   2026-11-15).
//! - **At most 32 tabs are attached.** A bound on what the window builds from a tab list it did not write (the old
//!   app's `MAX_MOUNTED_TAB_ISLANDS`), not a feature limit: the strip lists every tab, and a tab past the bound shows
//!   that it is not attached instead of a terminal. The agent terminal does not count.
//! - **Focus.** Choosing a tab focuses its terminal through the focus coordinator, with the mark of the click; the
//!   chosen terminal is home (the session pane makes it so whenever the set changes). Closing or reaping the chosen
//!   tab makes its nearest earlier surviving tab home, or the agent terminal when there is none. A dialog or question
//!   that holds focus keeps it.
//!
//! - **New terminal and Close.** New terminal (`POST /api/sessions/{id}/tabs`) runs on the session's own operation key.
//!   It is refused with the session's other lifecycle commands (`session_list::menu::refused`, which covers the
//!   questions drawn in place), beside the recovery card, and while a question, dialog or menu holds the keyboard
//!   (R-DEXZZ, R-M0DN7, R-S4T8H); the helm's refusal shows on the session's row and header as "Open tab: " and the
//!   helm's words. An admitted open takes the keyboard at once. Once the reply names a listed tab (either order),
//!   that tab takes its place in the strip. The keyboard stays with the placeholder until the shell takes input
//!   or the wait ends (R-8E0C9). Each tab's × (`DELETE /api/sessions/{id}/tabs/{tab}`) runs on that
//!   tab's own key, so siblings close side by side. A close holds no lifecycle actions. It asks first under the ×,
//!   naming the tab and that its shell and everything it started die, unless **Skip session confirmations** is on
//!   (R-CR7XB: the switch skips "terminal-tab Close"). A refused close shows under the strip, on a line of that tab's
//!   own ("Problem closing Terminal 2: " and the helm's words), until its next close or Dismiss. The line goes with its tab.
//!   A refusal often comes just before the push that drops it. The host confirmed the shell ended, but not what
//!   it left running. So a refusal whose tab leaves the strip first or within a few seconds, or whose set does, becomes
//!   a window notice unless the user already dismissed the line ([`TerminalSet::remember_refused_close`], R-W9PAV).
//!   At the helm's deadline both operations instead leave a neutral line until the pushed result or Dismiss.
//!   A close names the tab on that line too. Dismiss hides the wait without affecting a late report in Notifications.
//!   A late open has no reply naming the new tab, so it never selects or focuses it
//!   (R-Z6GFB). After a discard the opening tab keeps the keyboard until the user leaves it, so the rest of
//!   a command can't land in the agent.
//!
//! - **The close chord closes only the tab on screen.** The shown tab can change with no press of the user's (its
//!   shell exits or another window closes it and the strip falls back to the tab on its left, or a remembered tab is
//!   restored as the tab list arrives), and GPUI can draw that change just to dispatch a key that was pressed against
//!   the frame before. So the strip records which tab it drew as shown, and the chord acts only once that record is on
//!   screen and still names the tab chosen when the key is handled. Otherwise the press does nothing, and on a Mac it
//!   does not fall back to deleting the session either; the user presses again once the new tab shows (R-M0DN7,
//!   R-TS3VJ, R-2TZ5M). A × carries its own drawn tab, so it needs no such record.
//!   Even once the new shell is on screen, the very next key may have been meant for the one that exited.
//!   The shortcut then asks once, even with confirmations skipped. Closing tabs in a row from this window
//!   needs no extra question ([`Takeover`], R-453WA).
//!
//! - **A tab's × sits at its left, and shows only when asked for.** It used to sit at the right of its tab, always
//!   shown, so the last tab's × sat right beside New terminal and a press meant for New terminal kept closing a shell
//!   (the maintainer's TODO entry, "Stop accidental terminal tab closes when creating a new terminal"). Now each shell
//!   tab starts with a fixed leading slot showing a terminal mark, and the × takes that same place, instead of the
//!   mark, on hover (unless disarmed), keyboard focus on the tab or its ×, an open question or a close in flight
//!   ([`TerminalSet::strip`]). Nothing moves when it shows. The × is always drawn, over the
//!   slot and transparent while it is not shown, so it keeps its place in Tab's order (the tab, then its ×) and its
//!   anchor for the question, and the strip's layout never depends on the pointer. The Agent tab has neither mark
//!   nor ×.
//!
//! - **Only the shell tabs scroll.** New terminal follows the last tab until the tabs overflow, then stays at the
//!   right while the main tab stays at the left (R-VH1YW). Clicking New terminal can put the new tab's ×
//!   under the pointer. Until the pointer leaves that tab, its × takes only keyboard input (R-Z8SP5).
//!   A strip too narrow for the main tab, New terminal and a control's width of shell tabs (a 650-pixel
//!   pane beside a tunnel pill, where the top row's fit leaves the strip less than the main tab's own width) puts
//!   everything back in the scrolling part instead, so every control stays reachable ([`StripLayout`]).
//!
//! - **The chosen tab is scrolled into view, once per choice.** A press, a shortcut, an opening tab, the shell that
//!   replaces it, a close's fallback or a restore arms one request, which the strip's next draw spends
//!   ([`TerminalSet::reveal_chosen`]); the wheel then moves the strip freely, since nothing is left to pull it back.
//!   A draw that moves the strip's visible part as it spends the request (its first, a change of layout or width, the
//!   overflow controls appearing or going) asks once more in the next, since GPUI places a reveal where the frame
//!   before left that part. A change of layout, which the strip makes itself when its width crosses a tier, reveals the
//!   chosen tab again, as it does a focused control. Keyboard focus reaching a strip control in the same frame takes
//!   precedence, and the request is dropped.
//!
//! - **Overflow controls show only while the shell tabs overflow.** When the shell tabs are wider than the room
//!   between the pinned main tab and New terminal, the strip fades whichever edge has tabs scrolled past it, and shows,
//!   before New terminal's divider, a back and a forward button that step the tabs by most of the strip's width (each
//!   disabled at its end) and an all-tabs button whose list holds every tab, the shown one ticked, to show one or close
//!   a shell tab ([`AllTabsMenu`]); the maintainer chose these for the overflowing-tabs plan. A tight strip drops the
//!   two scroll buttons first and keeps the all-tabs button ([`OverflowTier`]); one too tight for that beside a
//!   control's width of shell tabs keeps only the fades, as does a strip that scrolls everything. Whether the tabs
//!   overflow is decided from their own width against the room they would have without the controls, and while the
//!   controls show they give back to the strip's content width exactly what they take, so showing them changes neither
//!   the strip's width nor the answer ([`Overflow`]). Two keyboard details keep focus where the user can see and use
//!   it: a fade is not painted over the control keyboard focus is on ([`paint_edge_fades`]), and a step that disables
//!   the focused scroll button hands focus to the other one rather than letting it fall to the terminal
//!   ([`TerminalSet::scroll_step`]).
//!
//! - **The choice survives a new view.** Reopening a session or reconnecting to the helm shows the remembered shell
//!   tab if it has a terminal in the set. A deliberate selection or a close fallback updates the choice, and either
//!   can clear it by choosing Agent. A missing tab or a refused initial attach during restore leaves the choice
//!   intact for another opening. A temporary reconnect keeps trying the remembered tab.
//!   Opening a session the sidebar filters hid can precede its first row. If the user is still waiting when that row
//!   comes in, it supplies the initial tab list. The terminal shown after restoration receives upload notices left by
//!   the old view.
//!
//! A close question follows the tab's id, but only while its name still matches the question (R-2805S).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use farhelm_helm_client::terminal::AttachmentLease;
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::SessionRow;
use farhelm_proto::{StreamKind, TabInfo};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Bounds, Context, Entity, EntityId,
    FocusHandle, Global, HoverListenerMode, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, ParentElement as _, Pixels, Render, Role, ScrollHandle, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window, canvas, div,
    prelude::FluentBuilder as _, px, svg,
};

mod early;
#[cfg(test)]
mod tests;

use super::CellMetrics;
use super::attached::{AttachedTerminal, Hold, InitialTabAttach, NoticeHold, TerminalTarget};
use super::attachments::{self, Attachments, Carried};
use super::tunnels::{TunnelPill, Tunnels};
use crate::assets::Icon;
use crate::components::{
    Button, HoverHelp, IconButton, MenuItem, TERMINAL_TAB_CLOSE_SIDE, TERMINAL_TAB_INSET,
    TOOLBAR_ICON_GAP, Tier,
};
use crate::direct_agent::view::PaneMeasured;
use crate::direct_agent::{DirectAgentTarget, DirectAgentView};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Anchor, LayerId, Popover, Subject};
use crate::notices::{self, Notice, RefusedTabClose};
use crate::operations::{Command, OpKey, Outcome, Tone, Work};
use crate::prompt::{self, ActionFrame, Answer, Question, ShownAction};
use crate::session::{self, UiSession};
use crate::session_list::availability::{Blocker, SessionAvailability};
use crate::theme;
use crate::ticker::{self, Deadline};
use crate::voice::files::Stopped;

/// How many tabs are attached at most (the old app's `MAX_MOUNTED_TAB_ISLANDS`). See the module docs.
pub(crate) const MAX_ATTACHED_TABS: usize = 32;

/// Element id of the whole tab area, including the free width after New terminal when the tabs fit (R-VH1YW).
pub(crate) const STRIP_ID: &str = "session-terminal-tabs";

/// The element id of the strip's part that scrolls: the shell tabs, without the main tab before them or the divider
/// and New terminal after them, which stay put during scrolling. In a strip too narrow to pin those
/// ([`StripLayout::Scrolling`]), all of them ([`TerminalSet::strip`]).
pub(crate) const STRIP_TABS_ID: &str = "session-terminal-tabs-scroll";

/// The agent terminal's tab's element id.
pub(crate) const AGENT_TAB_ID: &str = "session-terminal-tab-agent";
/// The `exp` chip inside the Agent tab of an experimental agent's session ([`agent_tab_face`]).
pub(crate) const AGENT_TAB_EXP_ID: &str = "session-terminal-tab-agent-exp";

/// The element id of the box around the agent terminal's tab, which records the tab's laid-out width for
/// [`StripLayout::at`] (an element's bounds are known only to a scroll handle it tracks, and a [`Button`] tracks none).
/// Not under the tabs' own `session-terminal-tab-` prefix, which names buttons.
const AGENT_SLOT_ID: &str = "session-terminal-agent-slot";

/// The element id of the notice a tab past [`MAX_ATTACHED_TABS`] shows in place of a terminal.
pub(crate) const NOT_ATTACHED_ID: &str = "terminal-not-attached";

/// An unattached tab within the cap failed to measure its font. Closing other tabs only helps outside the cap.
fn not_attached_text(tabs: &[Tab], chosen: Option<&str>) -> String {
    let mut within_cap = tabs.iter().take(MAX_ATTACHED_TABS);
    if within_cap.any(|tab| Some(tab.id.as_str()) == chosen) {
        return "Couldn't load the terminal font for this tab.".to_owned();
    }
    format!(
        "This session has more than {MAX_ATTACHED_TABS} terminal tabs open. Close another tab to view this one."
    )
}

/// `.terminal-not-mounted`: `padding: 2em` at 14 pixels.
const NOT_ATTACHED_PAD: f32 = 28.;
/// `.terminal-not-mounted`: `font-size: 14px`.
const NOT_ATTACHED_TEXT_SIZE: f32 = 14.;

/// `.tab-strip`: `gap: 4px`.
const STRIP_GAP: f32 = 4.;

/// The narrowest the strip is drawn while the top row shows a tunnel pill, room permitting: the old app's
/// `.session-topbar:has(> .session-tunnel-pill) .tab-strip { flex: 0 1 auto; min-width: 112px }`, which kept a pill
/// from squeezing the strip to nothing.
///
/// It is a ceiling on the floor, not a guarantee: the top row's fit gives the strip less when the row cannot hold the
/// pill whole and the actions beside it, and its module docs (`session_pane::header`'s `fit`) give the rule and why.
/// The strip's own element keeps `min_w_0`: the floor is the top row's to apply, and no floor applies without a pill.
pub(crate) const STRIP_FLOOR_BESIDE_PILL: f32 = 112.;

/// `.tab-strip[inert]`: `opacity: 0.45`.
const INERT_OPACITY: f32 = 0.45;

/// The element id of the tab for shell tab `id`.
pub(crate) fn tab_element_id(id: &str) -> String {
    format!("session-terminal-tab-{id}")
}

/// The element id of shell tab `id`'s × button. The wrapper drawn around it names whether the × shows in its debug
/// selector, this id followed by `:shown` or `:hidden` ([`TerminalSet::strip`]), since the frame's record carries no
/// opacity.
pub(crate) fn close_element_id(id: &str) -> String {
    format!("session-terminal-close-{id}")
}

/// The element id of the box around shell tab `id`'s button and its ×, which listens for the pointer over either and
/// draws the tab's hover fill under both. Not under the tabs' own `session-terminal-tab-` prefix, which names buttons.
fn pill_element_id(id: &str) -> String {
    format!("session-terminal-pill-{id}")
}

/// The terminal mark in a shell tab's leading slot: one of the standard 14-unit action icons, as the × that takes its
/// place is, so the two swap without either moving.
const LEADING_ICON: f32 = 14.;

/// How far a focused button's ring reaches outside its edge (`components::button`'s ring: 2 pixels wide, 1 pixel
/// clear), which [`TerminalSet::reveal_close`] keeps in view beside a focused ×.
const RING_ROOM: f32 = 3.;

/// Where a shell tab's × sits from the tab's left edge: centered on the leading slot, which starts
/// [`TERMINAL_TAB_INSET`] in. The × is wider than the mark, so it starts left of the slot.
const CLOSE_LEFT: f32 = TERMINAL_TAB_INSET + LEADING_ICON / 2. - TERMINAL_TAB_CLOSE_SIDE / 2.;

/// A shell tab's face, drawn in place of its name's text ([`Button::content`]): the leading slot with the terminal
/// mark, then the name, as far apart as a button's icon and label ([`TOOLBAR_ICON_GAP`]). The slot is always laid
/// out, so the tab is as wide with the mark showing as with the × over it; `revealed` only makes the mark transparent
/// while the × shows in its place. `ink` is the tab's own ink
/// ([`Button::ink`]), since an SVG takes none from the button around it.
fn shell_tab_face(label: String, ink: Hsla, revealed: bool) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(TOOLBAR_ICON_GAP)
        .child(
            div()
                .flex_none()
                .size(px(LEADING_ICON))
                .opacity(if revealed { 0. } else { 1. })
                .child(
                    svg()
                        .path(Icon::Terminal.path())
                        .size(px(LEADING_ICON))
                        .text_color(ink),
                ),
        )
        .child(label)
}

/// Whether the pointer is over a shell tab's box (its button or its ×), as the box last reported it: one of the ×'s
/// reveal reasons. Element state under the tab's id, so a tab drawn again starts unhovered and a tab that scrolls or
/// closes away under a resting pointer cannot leave a × shown. Recorded from a hover listener that GPUI runs whatever
/// the last input was, unlike its hover styles, which stand down after a key press: a key typed while the pointer
/// rests on a tab must not hide the × the user is about to press. Local to the strip rather than shared with the
/// session list's `RowHover`, which does the same for a row's menu button, because only these two use it and they are
/// keyed by different things. A change redraws the strip.
#[derive(Clone)]
struct TabHover(Entity<bool>);

impl TabHover {
    /// Shell tab `id`'s hover state, made while the strip is drawn.
    fn of(id: &str, window: &mut Window, cx: &mut App) -> TabHover {
        TabHover(window.use_keyed_state(
            SharedString::from(format!("{}-hovered", pill_element_id(id))),
            cx,
            |_, _| false,
        ))
    }

    /// Record that the pointer is over the tab's box (`hovered`) or not; only a change redraws.
    fn set(&self, hovered: bool, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            if *state != hovered {
                *state = hovered;
                cx.notify();
            }
        });
    }

    /// Whether the pointer is over the tab's box.
    fn hovered(&self, cx: &App) -> bool {
        *self.0.read(cx)
    }
}

/// While true, the tab's × ignores hover and pointer presses. The reply can identify a keyboard open before
/// or after its first draw. Keep observing ordinary hover so clearing the guard restores the ×
/// under a resting pointer without waiting for another move (R-Z8SP5).
#[derive(Clone)]
struct CloseGuard(Entity<bool>);

impl CloseGuard {
    /// Release once, on a geometric exit or a reply identifying a keyboard open.
    fn release(&self, cx: &mut App) {
        self.0.update(cx, |guarded, cx| {
            if std::mem::take(guarded) {
                cx.notify();
            }
        });
    }

    /// A modal backdrop takes hover away without moving the pointer. Observe the visible tab directly
    /// until the first exit, including moves under a backdrop and departures from the window. The
    /// paint check also covers a tab that arrives or scrolls into place after the pointer moved away.
    fn watch_exit(self, scroll: ScrollHandle) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let visible = bounds.intersect(&scroll.bounds());
                if !visible.contains(&window.mouse_position()) {
                    window.defer(cx, move |_, cx| self.release(cx));
                    return;
                }
                let moved = self.clone();
                window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture && !visible.contains(&event.position) {
                        moved.release(cx);
                    }
                });
                window.on_mouse_event(move |_: &gpui::MouseExitEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture {
                        self.release(cx);
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }
}

/// The element id of the line under the strip saying why closing shell tab `id` was refused.
pub(crate) fn close_refusal_id(id: &str) -> String {
    format!("session-terminal-close-refusal-{id}")
}

/// New terminal's element id.
pub(crate) const ADD_ID: &str = "session-terminal-add";

/// `.tab-add`: a 24-pixel square.
pub(crate) const ADD_SIDE: f32 = 24.;

/// `.tab-add-divider`: 16 pixels high.
const ADD_DIVIDER_HEIGHT: f32 = 16.;

/// `.tab-add-divider`'s width: a 1-pixel rule.
const ADD_DIVIDER_WIDTH: f32 = 1.;

/// `.tab-add-divider`'s margin on each side, beyond the strip's gaps.
const ADD_DIVIDER_MARGIN: f32 = 2.;

/// The width New terminal takes outside the scrolling part: the gap before the divider, the divider and its
/// 2-pixel margins, the gap after it, and the button.
const PINNED_ADD_WIDTH: f32 =
    STRIP_GAP + ADD_DIVIDER_MARGIN + ADD_DIVIDER_WIDTH + ADD_DIVIDER_MARGIN + STRIP_GAP + ADD_SIDE;

/// The least width the scrolling shell tabs keep between the pinned main tab and the pinned New terminal (and the
/// all-tabs button, while they overflow: [`OverflowTier`]): a control's worth, so a focused tab or × is still
/// recognizable when scrolled into view (R-57121 keeps the top row reachable down to a 650-pixel pane). A strip
/// narrower than the main tab, New terminal and this together scrolls everything instead ([`StripLayout::at`]).
pub(crate) const PINNED_TABS_FLOOR: f32 = ADD_SIDE;

// ---- The overflow controls ------------------------------------------------------------------------------------------

/// The element id of the box holding the overflow controls (the scroll buttons and the all-tabs button), drawn between
/// the shell tabs and New terminal's divider only while the shell tabs overflow ([`Overflow`]).
pub(crate) const OVERFLOW_CONTROLS_ID: &str = "session-terminal-overflow-controls";

/// The button that scrolls the shell tabs back, toward the first, by a step ([`STEP_FRACTION`]).
pub(crate) const SCROLL_BACK_ID: &str = "session-terminal-scroll-back";

/// The button that scrolls the shell tabs forward, toward the last, by a step ([`STEP_FRACTION`]).
pub(crate) const SCROLL_FORWARD_ID: &str = "session-terminal-scroll-forward";

/// The all-tabs button, which opens or closes the list of every tab ([`AllTabsMenu`]).
pub(crate) const ALL_TABS_ID: &str = "session-terminal-all-tabs";

/// The all-tabs list's element id.
pub(crate) const ALL_TABS_MENU_ID: &str = "session-terminal-all-tabs-menu";

/// The element id of the all-tabs list's row that shows the main terminal.
pub(crate) const ALL_TABS_AGENT_ID: &str = "session-terminal-all-tabs-agent";

/// The element id of the all-tabs list's row that shows shell tab `id`. Not under the strip's own
/// `session-terminal-tab-` prefix, which names the strip's tab buttons.
pub(crate) fn all_tabs_row_id(id: &str) -> String {
    format!("session-terminal-all-tabs-tab-{id}")
}

/// The element id of the × beside shell tab `id`'s row in the all-tabs list.
pub(crate) fn all_tabs_close_id(id: &str) -> String {
    format!("session-terminal-all-tabs-close-{id}")
}

/// The width the strip's tiers count for the all-tabs button and the gap before it: a square the size of New terminal.
/// Only a threshold ([`OverflowTier::at`]): what the strip gives back while the controls show is their width as laid
/// out ([`Overflow`]).
pub(crate) const MENU_ROOM: f32 = STRIP_GAP + ADD_SIDE;

/// The width the two scroll buttons take with the gaps before them: two squares the size of New terminal.
const ARROWS_ROOM: f32 = 2. * (STRIP_GAP + ADD_SIDE);

/// The least width the shell tabs keep beside the scroll buttons: about one tab's (a "Terminal 1" tab is a little under
/// 100 pixels), so that a step is worth a press. A pinned strip with less room keeps only the all-tabs button
/// ([`OverflowTier`]).
const ARROWS_TABS_FLOOR: f32 = 96.;

/// How much of the shell tabs' visible width one press of a scroll button moves them: most of it, so the tab cut at the
/// far edge comes in whole while a little of what was shown stays, to keep the user's place.
const STEP_FRACTION: f32 = 0.8;

/// How wide each edge fade is at most: about a sixth of a tab, enough to read as "more this way" while a tab revealed
/// against the left edge keeps its name clear of it (at the right edge, where a tab's name ends about 11 pixels from
/// its end, the last few pixels of the name sit under the fade's faint end). A strip narrower than two fades gives each
/// half of it. A fade over the control keyboard focus is on is not painted ([`paint_edge_fades`]).
const FADE_WIDTH: f32 = 16.;

/// Widths closer than this count as equal: layout's floating-point noise, well under a pixel.
const WIDTH_EPS: f32 = 0.5;

/// How much room to spare the shell tabs need before the overflow controls go away again: a hair of hysteresis, so
/// layout's rounding at the boundary cannot alternate the two answers frame after frame ([`Overflow`]).
const HIDE_SLACK: f32 = 1.;

/// Which overflow controls a pinned strip draws while its shell tabs overflow ([`Overflow`]): the strip's width tiers
/// below the pinned layout's own ([`StripLayout`]). Chosen, like the layout, from the strip's and the main tab's widths
/// as last laid out, which do not depend on the controls (they give back what they take), so the tier settles within a
/// frame of a change of width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OverflowTier {
    /// No controls, only the edge fades: a pinned strip without room for the all-tabs button beside a control's width
    /// of shell tabs ([`PINNED_TABS_FLOOR`]), which the button would otherwise take, leaving a focused tab no room to be
    /// scrolled into view. It is the narrowest pinned band, [`MENU_ROOM`] wide, seen only in narrow panes; narrower
    /// still, the strip scrolls everything ([`StripLayout::Scrolling`]).
    NoRoom,
    /// The all-tabs button alone: the scroll buttons are dropped first, so a tight strip keeps the one control that
    /// reaches any tab in a press (the plan's "degrade gracefully" criterion).
    Menu,
    /// The back and forward buttons, then the all-tabs button.
    ArrowsAndMenu,
}

impl OverflowTier {
    /// The tier of a pinned strip `strip` wide whose main tab is `agent` wide: the scroll buttons too when the strip
    /// still leaves the shell tabs [`ARROWS_TABS_FLOOR`] beside every control, the all-tabs button alone when it leaves
    /// them [`PINNED_TABS_FLOOR`] beside that, and nothing otherwise. A zero strip width is a strip not laid out yet, as
    /// for [`StripLayout::at`], and gets every control.
    fn at(strip: Pixels, agent: Pixels) -> OverflowTier {
        let beside =
            |tabs: f32, controls: f32| agent + px(STRIP_GAP + tabs + controls + PINNED_ADD_WIDTH);
        if strip == px(0.) || strip >= beside(ARROWS_TABS_FLOOR, ARROWS_ROOM + MENU_ROOM) {
            OverflowTier::ArrowsAndMenu
        } else if strip >= beside(PINNED_TABS_FLOOR, MENU_ROOM) {
            OverflowTier::Menu
        } else {
            OverflowTier::NoRoom
        }
    }

    /// The width this tier's controls are taken to need, with the gap before them, until they have been laid out once.
    fn room(self) -> Pixels {
        match self {
            OverflowTier::NoRoom => px(0.),
            OverflowTier::Menu => px(MENU_ROOM),
            OverflowTier::ArrowsAndMenu => px(MENU_ROOM + ARROWS_ROOM),
        }
    }
}

/// Whether the strip shows its overflow controls, as it last decided, and the widths that decision and the strip's
/// width rest on ([`TerminalSet::settle_overflow`]).
///
/// Showing the controls must not change the answer, or they would come and go on alternate frames. They take width
/// from the shell tabs; and beside a tunnel pill the top row shares a short row between the strip and the pill in
/// proportion to their content widths (`session_pane::header`'s fit), so controls that only added to the strip's
/// content would also widen the strip, and the tabs might then fit without them. So while they show, the box around the
/// shell tabs is capped at the tabs' own width less the controls' (`max_w`, which bounds what the box contributes to
/// the strip's content width): the strip's content width, and so its width, stay what they are without the controls.
/// The answer then compares the tabs' own width, which nothing here changes, with the same room in either case: the
/// visible width while the controls are hidden, and that width with the controls' place while they show. Both widths
/// are measured as the strip is laid out, and a strip drawn with a cap from other widths than it then measures (a tab
/// opened, the controls first drawn) asks for one more frame before deciding, so every decision rests on a cap that
/// matched. Rounding at the boundary is absorbed by [`HIDE_SLACK`].
#[derive(Clone, Copy, Debug, PartialEq)]
struct Overflow {
    /// Whether the controls are drawn.
    shown: bool,
    /// The shell tabs' own width, from the first tab's start to the last tab's end, as last laid out.
    tabs: Pixels,
    /// The controls' width with the gap before them, as last laid out, and the tier they were drawn in then; `None`
    /// until they are first drawn. Used only for that tier: the other tier draws other controls, so after a change of
    /// tier with the controls hidden in between, the next show takes that tier's own estimate ([`OverflowTier::room`])
    /// rather than a width that would give the strip a wrong cap for a frame (and, beside a pill, a wrong width).
    controls: Option<(OverflowTier, Pixels)>,
}

/// What a strip drew of its overflow controls, for the layout check after it ([`TerminalSet::settle_overflow`]).
#[derive(Clone, Copy, Debug)]
struct DrawnOverflow {
    /// Whether the strip could draw the controls at all: pinned, with shell tabs, and room for them
    /// ([`OverflowTier::NoRoom`] has none). A scrolling strip never does.
    eligible: bool,
    /// Whether it drew them.
    shown: bool,
    /// Which of them it drew.
    tier: OverflowTier,
    /// The widths the cap on the shell tabs' box was computed from ([`Overflow`]): the tabs', then the controls'.
    tabs: Pixels,
    controls: Pixels,
    /// Whether the tabs were scrolled to their start and to their end as the scroll buttons were drawn
    /// ([`scroll_ends`]), each of which disables one of them.
    ends: (bool, bool),
}

/// Whether the strip's scrolling part is scrolled to its start and to its end, as `scroll` last placed it: where the
/// back and forward buttons have nothing to do, and the edge that needs no fade.
fn scroll_ends(scroll: &ScrollHandle) -> (bool, bool) {
    let offset = scroll.offset().x;
    let max = scroll.max_offset().x;
    (offset >= px(-WIDTH_EPS), offset <= -max + px(WIDTH_EPS))
}

/// Paint the strip's edge fades over its scrolling part, from `scroll` as this frame placed it: on the left while
/// something is scrolled out past the start, on the right while something is past the end, each from the strip's
/// `ground` to transparent. Read at paint time, after layout has clamped the offset and resolved any reveal, so a fade
/// never lags a scroll (`settings::frame`'s page rule does the same for its heading's edge). Paint only: the tabs under
/// a fade still take their presses.
///
/// A fade is left out while the control keyboard focus is on, one of the scrolling part's `focusable` controls, sits
/// under it with its focus ring. A control focus reaches is scrolled only just into view ([`TerminalSet::reveal_close`]
/// keeps a ×'s ring [`RING_ROOM`] from the edge, and a tab revealed as an item starts at the edge), which puts it under
/// the fade's opaque end: Shift+Tab back through an overflowing strip would otherwise land on ×s and tabs half painted
/// over, ring and all. The hint that more tabs lie that way matters less than seeing where focus is, and the scroll
/// buttons still say it.
fn paint_edge_fades(
    scroll: &ScrollHandle,
    ground: Hsla,
    focusable: &[FocusHandle],
    window: &mut Window,
    cx: &App,
) {
    // This frame's bounds: the coordinator records a control's as the frame is prepared, and this paints after that.
    let focused = focusable
        .iter()
        .find(|handle| handle.is_focused(window))
        .and_then(|handle| focus::control_bounds(handle, window, cx));
    let (left, right) = fade_edges(scroll.bounds(), scroll_ends(scroll), focused);
    let clear = ground.opacity(0.);
    // Each fade runs from the ground at the strip's edge to transparent inward: 90 degrees points right, 270 left.
    for (edge, angle) in [(left, 90.), (right, 270.)] {
        if let Some(edge) = edge {
            let fade = gpui::linear_gradient(
                angle,
                gpui::linear_color_stop(ground, 0.),
                gpui::linear_color_stop(clear, 1.),
            );
            window.paint_quad(gpui::fill(edge, fade));
        }
    }
}

/// Where [`paint_edge_fades`] paints, left then right, for a scrolling part laid out at `viewport` that is at its
/// start and its end as `ends` says ([`scroll_ends`]), while the control keyboard focus is on, if it is one of that
/// part's, is drawn at `focused`: a fade [`FADE_WIDTH`] wide (half the viewport, if that is less) along each edge
/// that has tabs scrolled past it, except one that would touch the focused control or its focus ring.
fn fade_edges(
    viewport: Bounds<Pixels>,
    (at_start, at_end): (bool, bool),
    focused: Option<Bounds<Pixels>>,
) -> (Option<Bounds<Pixels>>, Option<Bounds<Pixels>>) {
    let width = px(FADE_WIDTH).min(viewport.size.width / 2.);
    let ringed = focused.map(|bounds| bounds.dilate(px(RING_ROOM)));
    let unless_focused = |edge: Bounds<Pixels>| {
        (!ringed.is_some_and(|ringed| ringed.intersects(&edge))).then_some(edge)
    };
    let left = (!at_start)
        .then(|| {
            let mut edge = viewport;
            edge.size.width = width;
            edge
        })
        .and_then(unless_focused);
    let right = (!at_end)
        .then(|| {
            let mut edge = viewport;
            edge.origin.x = viewport.right() - width;
            edge.size.width = width;
            edge
        })
        .and_then(unless_focused);
    (left, right)
}

/// Which of the strip's controls stay put while the shell tabs scroll: its width tiers. Chosen from widths that do not
/// depend on the layout ([`StripLayout::at`]), so the strip settles on one within a frame of any change of width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StripLayout {
    /// Only the shell tabs scroll. New terminal follows them, so it reaches the right end as they fill the strip
    /// (R-VH1YW).
    Pinned,
    /// Everything in the scrolling part, in the same order: the main tab, the shell tabs, the divider and New terminal.
    /// For a strip too narrow to pin the ends and still leave the shell tabs a control's width, where a pinned end would
    /// leave some control no room to be scrolled into view.
    ///
    /// There is no middle tier with New terminal still pinned and only the main tab scrolling, although that would keep
    /// New terminal in place in more strips: the band it would cover includes the strip's floor beside a tunnel pill
    /// ([`STRIP_FLOOR_BESIDE_PILL`], 112 pixels), where a pinned New terminal would leave the shell tabs about 75
    /// pixels, less than one tab, while scrolling everything shows a whole tab.
    Scrolling,
}

impl StripLayout {
    /// The layout of a strip `strip` wide whose main tab is `agent` wide, as each was last laid out, with or without
    /// shell tabs: pinned when the strip holds the main tab, New terminal and (when there are shell tabs) a gap and a
    /// control's width of them ([`PINNED_TABS_FLOOR`]) between, else scrolling. Without shell tabs there is nothing to
    /// give scrolling room to, so the two pinned ends need only fit. The overflow controls are not counted here: they
    /// have tiers of their own inside the pinned layout ([`OverflowTier`]), so that they never move New terminal out of
    /// its pinned place at a width where it had one before them.
    ///
    /// Neither width depends on the layout, which is what keeps the layout from flipping back: the main tab is the
    /// same button wherever it sits, and the strip's content is the same items and gaps in either layout (the pinned
    /// layout's scrolling part takes its leading gap only when it has a shell tab, [`TerminalSet::strip`]), so the top
    /// row gives the strip the same width either way. A zero strip width is taken for a strip not laid out yet and
    /// pins; a strip really laid out at zero width (only in a pane narrower than the 650 pixels R-57121 keeps the row
    /// whole for, where clipping is allowed) shows no tab either way.
    fn at(strip: Pixels, agent: Pixels, shell_tabs: bool) -> StripLayout {
        let tabs_room = if shell_tabs {
            STRIP_GAP + PINNED_TABS_FLOOR
        } else {
            0.
        };
        if strip == px(0.) || strip >= agent + px(tabs_room + PINNED_ADD_WIDTH) {
            StripLayout::Pinned
        } else {
            StripLayout::Scrolling
        }
    }

    /// How many of the scrolling part's items come before the first shell tab's: the main tab's, when it scrolls too.
    /// Shell tab `n` is the scrolling part's item `n` plus this.
    fn first_tab_item(self) -> usize {
        match self {
            StripLayout::Pinned => 0,
            StripLayout::Scrolling => 1,
        }
    }
}

/// Where the request to scroll the chosen tab into view stands ([`TerminalSet::reveal_chosen`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChosenReveal {
    /// Nothing to do: the last request was spent (or dropped because keyboard focus reached a strip control in the
    /// same frame), so the wheel is free to move the strip.
    Done,
    /// A choice was made (even one that kept the tab shown) or restored; the strip's next draw scrolls to it. Whoever
    /// arms it also notifies, so that draw comes.
    Wanted,
    /// Asked for in a frame that then moved the scrolling part's viewport (a strip drawn for the first time, a change
    /// of layout, a change of width): GPUI places a reveal against the viewport where the frame before put it, so that
    /// reveal may have landed for a viewport no longer there. Or the strip is about to change layout, which moves its
    /// tabs whether or not a reveal was asked for. The strip's layout check sets it and asks for the next frame itself,
    /// which asks once more, against the viewport this frame left; it repeats only while each frame moves the viewport
    /// again or changes layout ([`TerminalSet::strip`]).
    Again,
}

/// The close question's first line (the old app's `CLOSE_TAB_CONSEQUENCE`): closing asks whatever the shell runs,
/// since the window cannot see what that is, and the close kills it either way.
pub(crate) const CLOSE_TAB_CONSEQUENCE: &str =
    "Closing kills this terminal's shell and every process it started:";

/// `.tab-error`: the refusal line's padding, vertical then horizontal.
const REFUSAL_PAD: (f32, f32) = (4., 10.);

/// Whether **Skip session confirmations** is on now. Only a draw reads it: the × and the close chord act on the value
/// the frame they were pressed against was drawn with, never a newer one the user has not seen (R-DT3YT).
fn skips_questions(cx: &App) -> bool {
    session::current_store(cx).is_some_and(|store| {
        crate::session_list::menu::skips_questions(store.read(cx).collections())
    })
}

/// Whether shell tab `id`'s close is in flight.
fn closing(key: &str, id: &str, cx: &App) -> bool {
    session::current_operations(cx).is_some_and(|operations| {
        operations
            .read(cx)
            .in_flight(&OpKey::tab(key, id))
            .is_some()
    })
}

/// Close shell tab `id` (named `label` now) at once when `skips` is true. Both the × and the shortcut
/// use **Skip session confirmations** as drawn in the frame the press acted on (R-CR7XB, R-DT3YT),
/// except that the shortcut passes false if an exit just revealed this tab (R-453WA).
/// When `skips` is false, ask first under `anchor`
/// (the × itself, or the all-tabs button for a × in the all-tabs list, which has closed by then).
///
/// An anchor that is gone opens the question in the middle of the window rather than not at all, which is what
/// [`prompt::ask_anchored`] alone would do, since it refuses an undrawn anchor. For the strip's own × that changes
/// nothing in practice, as the press came from a drawn ×. The check can lag by a frame: [`Anchor::drawn_bounds`] still
/// reports an element's last bounds during the one frame that no longer draws it, so an anchor gone in that frame still
/// gets the anchored question, which closes as its anchor goes.
///
/// A press while this tab's question is already open does nothing: a press on a question's own anchor does not close it
/// (R-GQ2XD), so without that a double-click on the × would stack a second copy to answer. Another tab's × replaces the
/// question. Its press in the strip falls outside the question and has closed it already; the all-tabs list can open
/// over the question, as that hangs from the list's own button, so there it is closed here.
///
/// The question acts on the tab's id. Its place can change while it is open, but a new name withdraws the question
/// (R-2805S). For example, a tab with no stored number can take over the name of one that just closed. The set records
/// the question's layer ([`TerminalSet::asking`]), so the strip's × stays shown while its question is open, even once
/// the pointer has left the tab for the question.
fn ask_to_close(
    set: &Entity<TerminalSet>,
    id: &str,
    label: &str,
    skips: bool,
    anchor: &Anchor,
    window: &mut Window,
    cx: &mut App,
) {
    let open = set
        .read(cx)
        .asking
        .clone()
        .filter(|(_, layer)| layers::is_open(*layer, window, cx));
    // The shortcut can ask despite Skip. Its anchor must not bypass that
    // question just because the button itself still sees Skip (R-Z8SP5).
    if open.as_ref().is_some_and(|(asked, _)| asked == id) {
        return;
    }
    if skips {
        set.update(cx, |set, cx| set.close_tab(id, label, cx));
        return;
    }
    if let Some((_, layer)) = open {
        layers::close(layer, window, cx);
    }
    let mark = Mark::take(cx);
    let question = Question::new(
        format!("Close {label}?"),
        Answer::new(
            "Confirm close",
            HoverHelp::tooltip(format!(
                "Close {label} and stop its shell and running processes"
            )),
            Tier::Danger,
        ),
        id.to_owned(),
    )
    .line(CLOSE_TAB_CONSEQUENCE)
    .line(label.to_owned())
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip("Keep the tab open"),
        Tier::Neutral,
    ));
    let confirmed = set.downgrade();
    let confirmed_label = label.to_owned();
    let on_confirm = move |id: String, _: &mut Window, cx: &mut App| {
        let _ = confirmed.update(cx, |set, cx| set.close_tab(&id, &confirmed_label, cx));
    };
    // The anchor can outlive the tab and a tab can outlive its name. Check both id and name
    // even for a question opened without an anchor ([`AllTabsMenu::close_tab`]).
    let about = id.to_owned();
    let asked_label = label.to_owned();
    let subject = Some(Subject::when(set.clone(), move |set, _| {
        !set.tabs
            .iter()
            .any(|tab| tab.id == about && tab.label == asked_label)
    }));
    let asked = if anchor.drawn_bounds().is_some() {
        prompt::ask_anchored(
            question,
            anchor.clone(),
            subject,
            &mark,
            on_confirm,
            window,
            cx,
        )
    } else {
        prompt::ask(question, subject, &mark, on_confirm, window, cx)
    };
    if let Some(layer) = asked {
        set.update(cx, |set, cx| {
            set.asking = Some((id.to_owned(), layer));
            cx.notify();
        });
    }
}

/// The main tab's label and hover help for session `key`, in the strip and in the all-tabs list alike, and whether its
/// agent is an experimental integration, whose tab carries the `exp` chip ([`agent_tab_face`], R-X7A0R). A shell
/// session's main terminal runs the shell itself, and its row already says "No agent", so its tab names the shell rather
/// than an agent that is not there. A row not listed yet keeps the agent wording. The help names no particular agent,
/// since what it says holds for every experimental integration (R-48XTJ). The recovery card takes the main
/// tab's place even while a shell tab is shown, so the help then describes the card (R-S4T8H).
fn main_tab_words(key: &str, card: bool, cx: &App) -> (&'static str, &'static str, bool) {
    let shell = session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .is_some_and(|row| row.info.launch.is_shell())
    });
    let experimental = !shell && crate::direct_agent::is_experimental(key, cx);
    let label = if shell { "Shell" } else { "Agent" };
    let help = match (card, experimental) {
        (true, true) => "Show recovery options for this agent (experimental)",
        (true, false) => "Show recovery options for this session",
        (false, true) => "Show the session's agent view (experimental)",
        (false, false) if shell => "Show the session's shell",
        (false, false) => "Show the session's agent terminal",
    };
    (label, help, experimental)
}

/// Explain why New terminal is disabled on the recovery card using the session's restart
/// offers (R-S4T8H). A named conversation can make
/// Restart with… available even when plain Restart is not. A missing row settles neither question.
fn new_terminal_card_help(key: &str, cx: &App) -> &'static str {
    let cannot_restart = session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .is_some_and(|row| {
                !crate::session_list::restart::offered(row)
                    && crate::launcher::entry::restart_with_unavailable(key, cx).is_some()
            })
    });
    if cannot_restart {
        "Can't open a new shell tab. This session isn't running and can't be restarted."
    } else {
        "Can't open a new shell tab until this session is running again"
    }
}

/// The Agent tab's face for an experimental agent: its label and a small dim `exp` inside the button, so the chip
/// takes the tab's own height and press target rather than a row of its own (R-HD5JQ: no steady-state height lost) and
/// widens the tab by one short word (R-57121's 650 px top row keeps its fit).
fn agent_tab_face(label: String, ink: Hsla) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(4.))
        .child(label)
        .child(
            div()
                .id(AGENT_TAB_EXP_ID)
                .debug_selector(|| AGENT_TAB_EXP_ID.into())
                .text_xs()
                .text_color(ink.opacity(0.6))
                .child("exp"),
        )
}

/// Typing belongs to one New terminal press until its own shell takes input (R-8E0C9). The press
/// identifies it even out of sight, before we know which shell that is. The same focus handle
/// survives a refusal so Enter can't fall through to the agent.
struct Opening {
    mark: Mark,
    /// Last choice of this placeholder, including a return after choosing a different tab.
    selected: Mark,
    window: AnyWindowHandle,
    title: Option<HostText>,
    ending_count: u64,
    input: early::Input,
    /// Only the reply can identify the tab. Once listed, losing it ends the wait.
    id: Option<String>,
    listed: bool,
    /// Shells known before the press can't be the new one (R-NQFDG). A short
    /// row can omit the remembered tab, and an earlier reply can beat its row.
    preexisting: HashSet<String>,
    /// A close can start or a shell exit between the row and the reply. In the former
    /// case the user called off their typing. In the latter we owe them an explanation.
    closed: HashSet<String>,
    /// Only the request owns the slot. After settlement every discard can report immediately.
    unseen: std::rc::Weak<Cell<Option<UnseenTyping>>>,
    /// The left neighbor at removal. That neighbor can go too before we learn which shell was ours.
    gone: HashMap<String, Option<String>>,
    /// The unavailable card has covered the explanation since the discard.
    covered: bool,
    focus: FocusHandle,
    dismiss: FocusHandle,
    progress: OpeningProgress,
}

/// A close overtook the open reply locally. Keep just enough to tell whether
/// the user called the typing off, even if the entire set goes before the reply.
struct UnseenTyping {
    closed: HashSet<String>,
    title: Option<HostText>,
}

/// Only Pending accepts input. An unsuccessful reply can still explain a discard.
#[derive(Clone, Copy, PartialEq)]
enum OpeningProgress {
    /// Waiting for the reply, the row, or the terminal's first connection.
    Pending,
    Discarded,
    /// The helm stopped holding the reply but still waits for the host (R-Z6GFB). The shell may yet join the
    /// strip, and no reply will say which tab it is, so this state never resolves itself. Its words must stay true
    /// after the shell has arrived or failed.
    Delayed,
    /// A 500 or 504. The helm may have lost the host's answer, or the host may have failed the open for certain
    /// (R-068V0 separates the two), and the status can't tell these apart. So the words claim neither, and the
    /// header gives the reason.
    Unconfirmed,
    /// The helm said the open failed.
    Failed,
}

impl Opening {
    /// Before the reply the row can narrow down the candidates but can't identify our shell.
    fn could_be(&self, id: &str) -> bool {
        match &self.id {
            Some(wanted) => wanted == id,
            None => !self.preexisting.contains(id),
        }
    }

    /// The real tab takes the placeholder's place in the strip before the keyboard changes hands.
    fn waiting_tab(&self) -> Option<&str> {
        self.id
            .as_deref()
            .filter(|_| self.listed && self.progress == OpeningProgress::Pending)
    }

    /// The strip and All tabs show the same selection without assigning it a shell number.
    fn words(&self) -> (&'static str, &'static str) {
        match self.progress {
            OpeningProgress::Pending => ("Opening…", "Opening a new terminal tab"),
            OpeningProgress::Discarded => (
                "Input discarded",
                "Couldn't send your input to the new terminal tab",
            ),
            OpeningProgress::Delayed => (
                "Open delayed",
                "The host didn't confirm the new terminal tab in time to switch to it",
            ),
            OpeningProgress::Unconfirmed => {
                ("Open problem", "The new terminal tab may not have opened")
            }
            OpeningProgress::Failed => ("Open failed", "Couldn't open the new terminal tab"),
        }
    }
}

impl TerminalSet {
    /// Changing tabs abandons a composition, as for a live terminal. A paste already requested
    /// still belongs to the old press, even if its clipboard read hasn't returned.
    fn leave_opening(&mut self, cx: &mut Context<Self>) {
        if let Some(mut opening) = self.opening.take() {
            crate::voice::controller::interrupt_target(cx.entity_id(), Stopped::Switched, cx);
            opening.input.leave();
            if !opening.input.is_empty() {
                self.hidden_openings.push(opening);
            }
        }
    }

    /// Dismiss calls off the wait. A second press of New terminal may have left another
    /// waiting tab underneath, so reveal it through the usual choice path. Landing on the agent
    /// that way isn't always the user's choice. If it stands in for a remembered shell that
    /// couldn't attach, the session must still return to that shell later (R-Z88Y9).
    fn dismiss_opening(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        if !self.inert
            && let Some(opening) = &mut self.opening
            && opening.mark == mark
        {
            opening.input = early::Input::default();
            // Until the new tab is listed nothing has replaced the remembered one. Afterwards
            // the record names the new tab and has to go back to what Dismiss reveals.
            let remembered = (!opening.listed && self.chosen.is_none())
                .then(|| {
                    cx.default_global::<ShownTerminals>()
                        .0
                        .get(&self.key)
                        .cloned()
                })
                .flatten();
            self.choose(self.chosen.clone(), &Mark::take(cx), window, cx);
            if let Some(id) = remembered {
                self.remember(Some(&id), cx);
            }
        }
    }

    /// Before the reply, any shell first known since the press could be ours.
    /// Both × buttons need the same mark while closing it would lose typing (R-XY93X).
    fn close_discards(&self, id: &str, skips: bool) -> bool {
        skips
            && self
                .opening
                .iter()
                .chain(&self.hidden_openings)
                .any(|opening| {
                    opening.progress == OpeningProgress::Pending
                        && !opening.input.is_empty()
                        && opening.could_be(id)
                })
    }

    /// A close counts at admission, even if it later fails. Before the reply the tab can
    /// be closed by its × but we can't tell yet whether the user meant this opening.
    fn cancel_closed(&mut self, id: &str, cx: &mut Context<Self>) {
        for opening in self.opening.iter_mut().chain(&mut self.hidden_openings) {
            // Typing may still arrive between this press and the open reply.
            if opening.id.is_none()
                && opening.could_be(id)
                && matches!(
                    opening.progress,
                    OpeningProgress::Pending | OpeningProgress::Discarded
                )
            {
                opening.closed.insert(id.to_owned());
            }
        }
        self.hidden_openings.retain(|o| o.id.as_deref() != Some(id));
        if let Some(opening) = &mut self.opening
            && opening.id.as_deref() == Some(id)
        {
            opening.input = early::Input::default();
            self.set_choice(Some(id.to_owned()), cx);
            self.take_carried(cx);
            cx.notify();
        }
    }

    /// Do the check both on notification and at intake and delivery. An operation can
    /// have started and finished by the time GPUI delivers its first notification.
    fn can_hold(&self, opening: &Opening, cx: &App) -> bool {
        !self.parked
            && !self.inert
            && opening.progress == OpeningProgress::Pending
            && session::current_ui_session(cx) == Some(self.session.entity_id())
            && session::current_operations(cx)
                .is_some_and(|ops| ops.read(cx).ending_count(&self.key) == opening.ending_count)
    }

    /// Empty openings still show a connecting shell. If an operation started in the
    /// meantime, the first attempt to type will explain why it couldn't be sent.
    fn check_openings(&mut self, cx: &mut Context<Self>) {
        let discard: Vec<_> = self
            .opening
            .iter()
            .chain(&self.hidden_openings)
            .filter(|o| !o.input.is_empty() && !self.can_hold(o, cx))
            .map(|o| o.mark)
            .collect();
        for mark in discard {
            self.discard_opening(mark, cx);
        }
    }

    /// A discard ends the entire command (R-8E0C9). Only the visible placeholder
    /// survives to explain that. Late replies can add a reason but can't resume typing.
    fn discard_opening(&mut self, mark: Mark, cx: &mut Context<Self>) {
        if let Some(opening) = &mut self.opening
            && opening.mark == mark
        {
            if opening.progress == OpeningProgress::Pending {
                // A failed open under the unavailable card needn't have lost any input.
                opening.covered = self.inert && !opening.input.is_empty();
                opening.input = early::Input::default();
                opening.progress = OpeningProgress::Discarded;
                self.chosen_reveal.set(ChosenReveal::Wanted);
                crate::voice::controller::interrupt_target(cx.entity_id(), Stopped::Switched, cx);
                cx.notify();
            }
        } else if let Some(index) = self.hidden_openings.iter().position(|o| o.mark == mark) {
            let opening = self.hidden_openings.swap_remove(index);
            self.report_unseen(opening, cx);
            cx.notify();
        }
    }

    /// A reset can keep the old view alive through the last frame. Its notices
    /// mustn't surface in the new window session.
    fn report_unseen(&self, opening: Opening, cx: &mut App) {
        if (!opening.input.is_empty() || opening.covered)
            && session::current_ui_session(cx) == Some(self.session.entity_id())
        {
            // Freeze the candidate closes at the loss. A later close can't call
            // it off. No input, clipboard read or terminal survives for the reply.
            if !opening.closed.is_empty()
                && let Some(unseen) = opening.unseen.upgrade()
            {
                unseen.set(Some(UnseenTyping {
                    closed: opening.closed,
                    title: opening.title,
                }));
            } else {
                notices::post(Notice::discarded_typing(opening.title), cx);
            }
        }
    }

    /// The session is leaving or the recovery card took the entire pane. Neither
    /// a waiting tab nor a message hidden under the unavailable card can speak for itself.
    fn end_openings(&mut self, cx: &mut Context<Self>) {
        if let Some(opening) = self.opening.take() {
            crate::voice::controller::interrupt_target(cx.entity_id(), Stopped::Switched, cx);
            self.report_unseen(opening, cx);
        }
        for opening in std::mem::take(&mut self.hidden_openings) {
            self.report_unseen(opening, cx);
        }
    }

    /// Match a reply to its press, wherever the user is now. Even a discarded
    /// placeholder needs the id so its shell's × can dismiss it.
    fn opened(&mut self, mark: Mark, id: String, cx: &mut Context<Self>) {
        let Some(opening) = self
            .opening
            .iter_mut()
            .chain(&mut self.hidden_openings)
            .find(|o| o.mark == mark)
        else {
            return;
        };
        let closed = opening.closed.contains(&id);
        let gone = std::mem::take(&mut opening.gone);
        opening.preexisting = HashSet::new();
        opening.closed.clear();
        opening.id = Some(id.clone());
        if closed {
            if self.tabs.iter().any(|tab| tab.id == id) && !self.confirmed_closed.contains(&id) {
                self.cancel_closed(&id, cx);
            } else {
                self.hidden_openings.retain(|o| o.mark != mark);
                if self.opening.as_ref().is_some_and(|o| o.mark == mark) {
                    self.opening = None;
                    crate::voice::controller::interrupt_target(
                        cx.entity_id(),
                        Stopped::Switched,
                        cx,
                    );
                    self.replace_gone_choice(self.predecessor_at_reply(&id, gone), true, cx);
                    self.take_carried(cx);
                }
            }
        } else if gone.contains_key(&id) {
            let shown = self.opening.as_ref().is_some_and(|o| o.mark == mark);
            self.opening_gone(mark, cx);
            // The row that would normally arm the close guard already came and went.
            if shown && self.opening.is_none() {
                self.replace_gone_choice(self.predecessor_at_reply(&id, gone), false, cx);
                self.take_carried(cx);
            }
        } else {
            self.follow_openings(cx);
        }
        cx.notify();
    }

    /// Recover the same fallback a timely reply would have picked. The tab under
    /// Dismiss can be anywhere in the strip. Only the old order tells us what was
    /// immediately to the left, and each removal since then may have changed that.
    fn predecessor_at_reply(
        &self,
        id: &str,
        mut gone: HashMap<String, Option<String>>,
    ) -> Option<String> {
        let mut candidate = id.to_owned();
        while let Some(previous) = gone.remove(&candidate) {
            candidate = previous?;
        }
        // A close can already have succeeded while its button is still in the strip.
        if self.confirmed_closed.contains(&candidate) {
            self.previous_surviving_tab(&candidate, |_| true)
        } else {
            Some(candidate)
        }
    }

    /// The next ordinary fallback handles an empty wait. A command that couldn't
    /// be sent needs its explanation even after the shell's button has disappeared.
    fn opening_gone(&mut self, mark: Mark, cx: &mut Context<Self>) {
        if let Some(opening) = &mut self.opening
            && opening.mark == mark
        {
            if opening.listed {
                opening.listed = false;
                self.remember(self.chosen.clone().as_deref(), cx);
            }
            if let Some(opening) = &self.opening
                && opening.progress == OpeningProgress::Pending
                && opening.input.is_empty()
            {
                self.leave_opening(cx);
                return;
            }
        }
        self.discard_opening(mark, cx);
    }

    /// Either half of the reply/row pair can come first. Once paired, remember a
    /// visible choice and scroll to it now. Delivery mustn't scroll a second time.
    fn follow_openings(&mut self, cx: &mut Context<Self>) {
        let mut discard = Vec::new();
        let mut check = Vec::new();
        for opening in self.opening.iter_mut().chain(&mut self.hidden_openings) {
            let Some(id) = &opening.id else { continue };
            let Some(tab) = self.tabs.iter().find(|tab| &tab.id == id) else {
                continue;
            };
            if opening.progress != OpeningProgress::Pending || opening.listed {
                continue;
            }
            if tab.ever_shown {
                discard.push(opening.mark);
                continue;
            }
            opening.listed = true;
            check.push(id.clone());
        }
        if let Some(id) = check
            .iter()
            .find(|new| self.opening.as_ref().and_then(Opening::waiting_tab) == Some(new.as_str()))
        {
            self.remember(Some(id), cx);
            self.takeover = None;
            self.chosen_reveal.set(ChosenReveal::Wanted);
        }
        for mark in discard {
            self.discard_opening(mark, cx);
        }
        for id in check {
            self.check_terminal(&id, cx);
        }
    }

    /// Readiness comes from a terminal notification or the reply naming a terminal
    /// that's already live. Checking questions and moving focus need the window, so
    /// finish in one update after the notifying entity and window have been released.
    fn check_terminal(&self, id: &str, cx: &mut Context<Self>) {
        let Some(opening) = self
            .opening
            .iter()
            .chain(&self.hidden_openings)
            .find(|o| o.waiting_tab() == Some(id))
        else {
            return;
        };
        if self
            .tabs
            .iter()
            .find(|tab| tab.id == id)
            .and_then(|tab| tab.terminal.as_ref())
            .is_some_and(|terminal| terminal.read(cx).waiting_for_input())
        {
            return;
        }
        let handle = opening.window;
        let mark = opening.mark;
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, move |_, window, cx| {
                let _ = weak.update(cx, |set, cx| set.finish_opening(mark, window, cx));
            });
        });
    }

    /// Take the input once, before exposing a live keyboard. Hidden delivery must
    /// leave the user's current choice, focus, scroll position and dictation alone.
    fn finish_opening(&mut self, mark: Mark, window: &mut Window, cx: &mut Context<Self>) {
        if self.parked || session::current_ui_session(cx) != Some(self.session.entity_id()) {
            return;
        }
        let Some(opening) = self
            .opening
            .iter()
            .chain(&self.hidden_openings)
            .find(|o| o.mark == mark)
        else {
            return;
        };
        let Some(id) = opening.waiting_tab() else {
            return;
        };
        let Some(tab) = self.tabs.iter().find(|tab| tab.id == id) else {
            return;
        };
        let terminal = tab.terminal.clone();
        let ready = terminal
            .as_ref()
            .is_some_and(|term| term.read(cx).ready_for_input(cx));
        if !opening.input.is_empty()
            && (!ready
                || !self.can_hold(opening, cx)
                || opening.input.pending_paste()
                || layers::question_open(window, cx))
        {
            self.discard_opening(mark, cx);
            return;
        }
        let shown = self.opening.as_ref().is_some_and(|o| o.mark == mark);
        let opening = if shown {
            let id = id.to_owned();
            let Some(opening) = self.opening.take() else {
                return;
            };
            self.chosen = Some(id);
            if let Some(term) = &terminal
                && ready
            {
                crate::voice::controller::handoff_opening(cx.entity_id(), term.entity_id(), cx);
            } else {
                crate::voice::controller::interrupt_target(cx.entity_id(), Stopped::Switched, cx);
            }
            if !self.inert {
                // Typing advances the mark, but the placeholder still owns this focus.
                let selected = if opening.focus.is_focused(window) {
                    Mark::take(cx)
                } else {
                    opening.selected
                };
                match self.home(cx) {
                    Some(home) => focus::choose_terminal(&home, &selected, window, cx),
                    None => focus::set_home(None, window, cx),
                }
            }
            self.take_carried(cx);
            opening
        } else {
            let Some(index) = self.hidden_openings.iter().position(|o| o.mark == mark) else {
                return;
            };
            self.hidden_openings.swap_remove(index)
        };
        // Even a hidden delivery changes which × buttons can discard input.
        cx.notify();
        if let Some(term) = terminal
            && ready
        {
            opening.input.deliver(&term, shown, cx);
        }
    }
}

/// Says how much of the terminals' notices is held back now; shared by every terminal of the set (see
/// [`AttachedTerminal::hold_notices`]).
pub(crate) type SharedHold = Rc<dyn Fn(&App) -> Hold>;

/// How long after a close was refused its tab, or the whole set, leaving the window still turns the refusal into a
/// notice. The push that drops the tab usually follows within a second, and one the helm retried after a failed read
/// within about three. Longer would bring back a refusal the user has read under the strip when the tab goes for a
/// reason of its own, which should be silent (R-X6VMT).
/// A tab that goes within this interval after a refusal or timeout also counts as closed
/// here, so the shortcut can close the next shell without asking (R-453WA).
const REFUSED_CLOSE_KEPT: Duration = Duration::from_millis(3500);

/// What the close shortcut would act on now that the shown shell tab has gone.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Takeover {
    /// Cmd+W would delete the session, even when the user closed the last tab themselves.
    Main,
    /// A close from this window lets the user keep closing tabs in a row. Only an unexpected
    /// switch to another shell needs a question (R-453WA).
    ShellTabAfterExit,
}

/// A refused close whose tab the strip still lists, kept for [`REFUSED_CLOSE_KEPT`] in case the tab or the set goes and
/// takes the refusal's line with it.
struct RefusedClose {
    /// The tab's id.
    tab: String,
    /// The notice to post then. Made as the refusal came, since a reset drops the store that holds its words.
    notice: Notice,
    /// Forgets the refusal once the time is up.
    _forget: Deadline,
}

/// One shell tab, in the helm's order.
struct Tab {
    /// If the user got here before the reply, later keys may already have gone to this shell.
    ever_shown: bool,
    /// The helm's id for it, never parsed.
    id: String,
    /// The strip, All tabs and close questions all use the same name. Even an unnumbered tab
    /// gets one, and it can depend on the numbers of tabs later in the list (R-PEVNX).
    label: String,
    /// Its terminal, while it is among the first [`MAX_ATTACHED_TABS`].
    terminal: Option<Entity<AttachedTerminal>>,
    /// Follows the first attachment for restoration and for typing behind another tab.
    _attach: Option<Subscription>,
    /// Its button's focus handle in the strip, kept with the tab so focus stays on its button as tabs come and go.
    focus: FocusHandle,
    /// Its ×'s focus handle, kept with the tab for the same reason, and so the strip can tell when the × holds focus
    /// ([`TerminalSet::reveal_focused`]).
    close_focus: FocusHandle,
    /// Protect the first hover independently of whether this tab ends up selected.
    guard: CloseGuard,
}

/// A control in the strip that keyboard focus can rest on, as [`TerminalSet::reveal_focused`] tells them apart: each
/// is revealed once when focus reaches it, and a tab and its × share one item of the strip but are revealed
/// differently (the item's start, or the × a few pixels into it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StripControl {
    /// The Agent tab: pinned before the scrolling part, where focus reaching it scrolls nothing, or, in a strip too
    /// narrow to pin it ([`StripLayout::Scrolling`]), the scrolling part's first item.
    Agent,
    /// Shell tab `n`'s button, the item that holds it and its × (item `n`, after the main tab's when that scrolls too:
    /// [`StripLayout::first_tab_item`]).
    Tab(usize),
    /// Shell tab `n`'s ×, over the start of that same item.
    Close(usize),
    /// New terminal: pinned after the scrolling part, where focus reaching it scrolls nothing, or, in a strip too
    /// narrow to pin it, the scrolling part's last item, after the divider.
    Add,
}

/// The last chosen shell tab in each session, including the fallback after
/// a close. The app owns the choice across pane remounts and helm resets.
/// Tab ids are never reused, so a missing restore target can stay remembered.
#[derive(Default)]
struct ShownTerminals(HashMap<String, String>);

impl Global for ShownTerminals {}

/// Remember shell tab `id` as session `key`'s shown one, as a choice in an earlier view would, so the session's next
/// view restores it. For tests outside this module that need a fresh pane to open on a remembered tab, where choosing
/// it in an earlier view would draw that view's strip first.
#[cfg(test)]
pub(crate) fn remember_shown(key: &str, id: &str, cx: &mut App) {
    cx.default_global::<ShownTerminals>()
        .0
        .insert(key.to_owned(), id.to_owned());
}

/// Forget which shell tab session `key` last showed, so that it opens on the main tab next time, whether its set is new
/// or was parked ([`TerminalSet::returned`]). For opening a session to show something that is only there.
pub(crate) fn forget_shown(key: &str, cx: &mut App) {
    cx.default_global::<ShownTerminals>().0.remove(key);
}

/// Which boundary an automatic restore is waiting for. Carried upload notices wait too so they go to the final
/// visible terminal, or to the notice center if the user leaves while the restore is pending.
enum Restore {
    WaitingForRow(Mark),
    Attaching(String),
}

/// The shell tab the strip drew as the shown one, with what the close chord needs the user to have seen of it: its
/// name in that draw (a question about a stale name closes at once in [`ask_to_close`]), and whether its ×
/// was enabled then. The last is what keeps a press made while the × showed a close in
/// flight from acting on a later draw that re-enabled it (the helm refused that close, say) before that draw is on
/// screen (R-XEHXG, R-TS3VJ). It also carries whether that draw skipped the close question, so the chord asks, or
/// closes without asking, as the × the user saw would have (R-DT3YT, R-CR7XB).
#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawnTab {
    id: String,
    label: String,
    closable: bool,
    skips_questions: bool,
}

/// What the strip drew for the close chord ([`TerminalSet::close_shown`]): the shown shell tab, or `None` for the main
/// terminal, and whether the strip was drawn inert (a card covering the session). The set's own `inert` turns as soon
/// as the session pane syncs, a frame before the card is on screen, so a chord in that frame must go by what the user
/// still sees: the strip, whose shown tab it closes, not the card, under which the Mac's Cmd+W deletes the session
/// (R-M0DN7, R-TS3VJ, R-2TZ5M).
#[derive(Clone, Debug, PartialEq, Eq)]
struct DrawnChoice {
    opening: bool,
    inert: bool,
    tab: Option<DrawnTab>,
}

/// The direction a shortcut moves through the session's tab strip.
#[derive(Clone, Copy)]
pub(crate) enum TabStep {
    Previous,
    Next,
}

/// What the session's main tab shows: its agent's terminal, or a directly integrated agent's surface (see "The main
/// surface is the agent's kind's" in the module docs), or the session's recovery card in place of either. Cheap to
/// clone: it holds entities and handles.
///
/// The set and the session view ask the main surface only what every kind answers (its focus, its stream's recovery,
/// its tunnels); what only a terminal has (a screen, a size) is asked of [`MainSurface::terminal`], and what the card
/// lacks (attachments) is optional.
#[derive(Clone)]
pub enum MainSurface {
    Terminal(Entity<AttachedTerminal>),
    DirectAgent(Entity<DirectAgentView>),
    /// The recovery card stands here (R-S4T8H). Nothing is attached: the session pane draws the card, and this holds
    /// only where focus rests on it and the session's tunnels, which outlive the agent's terminal.
    Card {
        focus: FocusHandle,
        tunnels: Entity<Tunnels>,
    },
}

impl MainSurface {
    /// The surface's focus handle, for the focus coordinator ([`focus::choose_terminal`], [`focus::set_home`]).
    pub fn focus_handle(&self, cx: &App) -> FocusHandle {
        match self {
            MainSurface::Terminal(terminal) => terminal.read(cx).focus_handle().clone(),
            MainSurface::DirectAgent(view) => view.read(cx).focus_handle().clone(),
            MainSurface::Card { focus, .. } => focus.clone(),
        }
    }

    /// The agent terminal, when the main surface is one.
    pub fn terminal(&self) -> Option<&Entity<AttachedTerminal>> {
        match self {
            MainSurface::Terminal(terminal) => Some(terminal),
            MainSurface::DirectAgent(_) | MainSurface::Card { .. } => None,
        }
    }

    /// The direct-agent surface, when the main surface is one. The session shortcuts' composition check reads its
    /// prompt editor and its form's text field through this (`SessionPane::surface_is_composing`, R-VDCN9).
    pub fn direct_agent(&self) -> Option<&Entity<DirectAgentView>> {
        match self {
            MainSurface::Terminal(_) | MainSurface::Card { .. } => None,
            MainSurface::DirectAgent(view) => Some(view),
        }
    }

    /// Only a listed agent can disprove the identity of a live surface. In particular, filtering
    /// the row out of the list doesn't take a retained chat back to its first agent.
    fn replaced(&self, key: &str, cx: &App) -> bool {
        let Some(listed) = session::listed_agent(key, cx) else {
            return false;
        };
        let showing = match self {
            Self::Terminal(view) => view.read(cx).agent_instance(),
            Self::DirectAgent(view) => view.read(cx).agent_instance(),
            Self::Card { .. } => return false,
        };
        showing != listed.as_deref()
    }

    /// Retire before the successor takes the lease, even if the last frame still holds this view.
    fn retire_replaced(&self, cx: &mut App) {
        match self {
            Self::Terminal(view) => view.update(cx, |view, cx| view.retire_replaced(cx)),
            Self::DirectAgent(view) => view.update(cx, |view, cx| view.retire_replaced(cx)),
            Self::Card { .. } => {}
        }
    }

    /// Which stream the surface shows, `None` for the recovery card, to tell whether another kind is wanted.
    fn kind(&self) -> Option<StreamKind> {
        match self {
            MainSurface::Terminal(_) => Some(StreamKind::Grid),
            MainSurface::DirectAgent(_) => Some(StreamKind::DirectAgent),
            MainSurface::Card { .. } => None,
        }
    }

    /// The view that can receive uploads and recordings. The recovery card takes neither.
    fn view_id(&self) -> Option<EntityId> {
        match self {
            MainSurface::Terminal(terminal) => Some(terminal.entity_id()),
            MainSurface::DirectAgent(view) => Some(view.entity_id()),
            MainSurface::Card { .. } => None,
        }
    }

    /// Make the surface inert, or not ([`AttachedTerminal::set_inert`], [`DirectAgentView::set_inert`]).
    fn set_inert(&self, inert: bool, cx: &mut App) {
        match self {
            MainSurface::Terminal(terminal) => {
                terminal.update(cx, |terminal, cx| terminal.set_inert(inert, cx))
            }
            MainSurface::DirectAgent(view) => view.update(cx, |view, cx| view.set_inert(inert, cx)),
            MainSurface::Card { .. } => {}
        }
    }

    /// A card is about to replace this surface. End uploads now, before the set chooses where their
    /// interruptions go. Give recordings the reason first, while they still belong to the queue (R-3J7J9).
    fn agent_ended(&self, cx: &mut App) {
        match self {
            MainSurface::Terminal(terminal) => terminal.update(cx, |terminal, cx| {
                terminal.leave_voice_target(Stopped::AgentEnded, cx)
            }),
            MainSurface::DirectAgent(view) => {
                view.update(cx, |view, cx| view.interrupt_voice(Stopped::AgentEnded, cx))
            }
            MainSurface::Card { .. } => {}
        }
        if let (Some(id), Some(uploads)) = (self.view_id(), self.attachments(cx))
            && uploads.read(cx).is_attached(id)
        {
            uploads.update(cx, |uploads, cx| uploads.hand_over(cx));
        }
    }

    /// Skip what is left of the surface's reconnect wait, if it is coming back by itself.
    fn reconnect_now(&self, cx: &mut App) {
        match self {
            MainSurface::Terminal(terminal) => {
                terminal.update(cx, |terminal, cx| terminal.reconnect_now(cx))
            }
            MainSurface::DirectAgent(view) => view.update(cx, |view, cx| view.reconnect_now(cx)),
            MainSurface::Card { .. } => {}
        }
    }

    /// The surface's uploads and their strip: the agent terminal's, or the direct-agent surface's, and none for the
    /// card. Upload notices an old view left go here while the main tab is shown ([`TerminalSet::take_carried`]).
    fn attachments(&self, cx: &App) -> Option<Entity<Attachments>> {
        match self {
            MainSurface::Terminal(terminal) => Some(terminal.read(cx).attachments().clone()),
            MainSurface::DirectAgent(view) => Some(view.read(cx).attachments().clone()),
            MainSurface::Card { .. } => None,
        }
    }

    /// The session's tunnel list, which the surface reads and the shell tabs share.
    fn tunnels(&self, cx: &App) -> Entity<Tunnels> {
        match self {
            MainSurface::Terminal(terminal) => terminal.read(cx).tunnels().clone(),
            MainSurface::DirectAgent(view) => view.read(cx).tunnels().clone(),
            MainSurface::Card { tunnels, .. } => tunnels.clone(),
        }
    }

    /// The pill for the session's open tunnels, for the session's top row; `None` while there are none.
    pub(crate) fn tunnel_pill(&self, window: &mut Window, cx: &mut App) -> Option<TunnelPill> {
        match self {
            MainSurface::Terminal(terminal) => {
                terminal.update(cx, |terminal, cx| terminal.tunnel_pill(window, cx))
            }
            MainSurface::DirectAgent(view) => {
                view.update(cx, |view, cx| view.tunnel_pill(window, cx))
            }
            MainSurface::Card { tunnels, .. } => super::tunnels::pill(tunnels, window, cx),
        }
    }

    /// The surface as a child to draw. Empty for the card: the session pane draws that, and only the unavailable card
    /// ever lies over this.
    fn element(&self) -> AnyElement {
        match self {
            MainSurface::Terminal(terminal) => terminal.clone().into_any_element(),
            MainSurface::DirectAgent(view) => view.clone().into_any_element(),
            MainSurface::Card { .. } => div().into_any_element(),
        }
    }
}

/// The pushed row decides the main surface. A quick switch can beat the query that brings it back.
/// In that gap, prefer the kind of an active upload to a placeholder terminal. Making a terminal
/// for a chat would retire its queue before the row could correct the choice (R-DYVZK).
fn main_kind(key: &str, cx: &App) -> StreamKind {
    session::current_store(cx)
        .and_then(|store| {
            store
                .read(cx)
                .collections()
                .get::<SessionRow>(key)
                .map(|row| row.info.agent_kind.stream_kind())
        })
        .or_else(|| attachments::active_kind(key, cx))
        .unwrap_or(StreamKind::Grid)
}

/// What a recent visit keeps when no work protects the whole set. Dropping the set releases the shell viewers
/// and the strip. The conversation keeps receiving output on its own stream.
pub(crate) struct RetainedDirect {
    view: Entity<DirectAgentView>,
    lease: AttachmentLease,
}

impl RetainedDirect {
    /// The pane checks the identity even when only the direct attachment survived a switch.
    pub(crate) fn view(&self) -> &Entity<DirectAgentView> {
        &self.view
    }

    /// A recent conversation stays live while hidden. Rebuild it under its own lease without
    /// reopening any shell viewers that were released on departure.
    pub(crate) fn replace(&mut self, key: &str, session: &Entity<UiSession>, cx: &mut App) {
        let Some(metrics) = CellMetrics::measure(super::text_size::current(cx), cx) else {
            return;
        };
        self.view.update(cx, |view, cx| view.retire_replaced(cx));
        let open = session.read(cx).direct_agent_opener();
        let target = DirectAgentTarget {
            session: key.to_owned(),
            lease: self.lease.clone(),
        };
        self.view = cx.new(|cx| DirectAgentView::new(session, target, metrics, open, cx));
        self.view.update(cx, |view, cx| view.tab_hidden(cx));
    }
}

/// The open session's terminals. See the module docs.
pub struct TerminalSet {
    /// The UI session the terminals were made under, whose opener each new one takes.
    session: WeakEntity<UiSession>,
    /// The session's key.
    key: String,
    /// The view's lease, shared by every terminal of the set.
    lease: AttachmentLease,
    /// The main tab's surface: the agent terminal or a directly integrated agent's surface, attached, or the stand-in
    /// for the recovery card, which attaches nothing.
    main: MainSurface,
    /// The direct view can move to another set. Only its current set should fit tabs from its layout.
    _measured: Option<Subscription>,
    /// Whether the recovery card has the main tab's place ([`Self::set_card`]).
    card: bool,
    /// The session pane's focus handle for its cards, where focus rests while the recovery card has the main tab's
    /// place.
    card_focus: FocusHandle,
    /// The shell tabs, in the helm's order.
    tabs: Vec<Tab>,
    /// The chosen tab's id, `None` for the agent terminal. Only ever a listed tab's.
    chosen: Option<String>,
    /// Successful sibling closes can arrive before the roster changes. These
    /// ids are ineligible for selection until the roster drops them.
    confirmed_closed: HashSet<String>,
    /// The next close shortcut may have been meant for the tab that just went. Keep the input
    /// mark with its replacement so a press ignored before the redraw can still ask on retry.
    takeover: Option<(Takeover, Mark)>,
    /// The pending restore for this opening. An explicit choice takes precedence even if it chooses this same tab.
    restore: Option<Restore>,
    /// The hold every terminal's notices answer to.
    hold: SharedHold,
    /// The Agent tab's focus handle in the strip.
    agent_focus: FocusHandle,
    /// New terminal's focus handle in the strip, held here so the strip can tell when it holds focus.
    add_focus: FocusHandle,
    /// The strip's sideways scroll, and the control it last scrolled into view for keyboard focus: a control Tab
    /// reaches is scrolled into view once, so the wheel can still move the strip while it holds focus. A `Cell` because
    /// the strip is built while the header draws, from a shared reference, and asking the scroll handle to reveal a
    /// control then is how GPUI expects it (the handle acts on it when it lays the strip out).
    scroll: ScrollHandle,
    /// The control last scrolled into view (see `scroll`), and the strip's layout then: a control is revealed again
    /// when the layout changes under focus, since that moves it (the main tab and New terminal between a pinned end and
    /// the scrolling part, a shell tab by the main tab's width), as when a tunnel pill narrows the strip. Cleared by the
    /// strip's layout check when the frame that revealed a control moved the viewport the reveal was placed against,
    /// so the next frame reveals it again ([`TerminalSet::strip`]).
    revealed: Cell<Option<(StripControl, StripLayout)>>,
    /// The layout the strip was last built in, which is the layout of the item bounds `scroll` holds until the next
    /// frame is laid out: [`TerminalSet::reveal_close`] reads those bounds directly, so it numbers the items by this,
    /// not by the layout the next frame will take ([`TerminalSet::layout`]). `None` before the first draw.
    drawn_layout: Cell<Option<StripLayout>>,
    /// Whether the chosen tab still needs scrolling into view ([`TerminalSet::reveal_chosen`]): armed wherever the
    /// choice changes, spent by the strip's next draw. A `Cell` for the same reason as `revealed`, and so the strip's
    /// layout check, which runs while the frame is prepared, can ask once more.
    chosen_reveal: Cell<ChosenReveal>,
    /// The whole strip's bounds as last laid out, every control together: the width the top row gave the strip, which
    /// does not depend on the strip's layout, so deciding from it cannot flip the choice back ([`StripLayout::at`]).
    /// Its scroll position is never used.
    strip_bounds: ScrollHandle,
    /// The main tab's bounds as last laid out, through the box around it ([`AGENT_SLOT_ID`]): its width is part of what
    /// pinning it costs ([`StripLayout::at`]), and is the same wherever it sits. Its scroll position is never used.
    agent_bounds: ScrollHandle,
    /// Whether the overflow controls show and the widths behind that ([`Overflow`]): decided by the strip's layout
    /// check, which runs while the frame is prepared, hence a `Cell`.
    overflow: Cell<Overflow>,
    /// The overflow controls' bounds as last laid out, through their box ([`OVERFLOW_CONTROLS_ID`]): their width is
    /// what the strip gives back while they show ([`Overflow`]). Its scroll position is never used.
    controls_bounds: ScrollHandle,
    /// The all-tabs button's focus handle, held here so its list can name it as its toggle, as a menu's toggle is
    /// named: closing the list returns focus to the button only if it held focus as the list opened (R-CVYYR, R-DK175).
    all_tabs_focus: FocusHandle,
    /// The back and forward scroll buttons' focus handles, held here so a step that reaches one end can hand focus
    /// from the button it disables to the other ([`TerminalSet::scroll_step`]).
    scroll_focus: [FocusHandle; 2],
    /// The all-tabs list's layer, while it may be open. Never cleared, only replaced, as `asking` is: the layer
    /// manager says whether it is still open whenever the strip draws.
    all_tabs: Option<LayerId>,
    /// Whether the terminals are inert ([`TerminalSet::set_inert`]), which new tabs take on too.
    inert: bool,
    /// The tab whose close question was asked last, by id, and the question's layer: while that layer is open, the
    /// tab's × stays shown ([`TerminalSet::strip`]) and asks nothing more ([`ask_to_close`]). Never cleared, only
    /// replaced: the layer manager says whether the layer is still open, so a question answered, cancelled or dismissed
    /// some other way needs no bookkeeping here. Only the last one matters, since another tab's × closes the open
    /// question before it asks its own. The session header keeps its questions the same way
    /// (`session_pane::header`'s `asked`).
    asking: Option<(String, LayerId)>,
    /// Each listed shell tab's × anchor, by tab id, as the strip last drew it: the close shortcut asks its question
    /// under the shown tab's × as the × itself does ([`TerminalSet::close_shown`]), and an [`Anchor`] is made only while
    /// the strip draws (it is element state), so the strip keeps them here. A `RefCell` because the strip is built from a
    /// shared reference while the header draws, as `revealed` is. Replaced whole at every draw, so a tab no longer listed
    /// drops out.
    close_anchors: RefCell<HashMap<String, Anchor>>,
    /// Which terminal the strip last drew as shown: a shell tab, or `None` for the main terminal. The close chord has
    /// no element of its own to carry what it was pressed against, as a × does, so it reads this instead
    /// ([`TerminalSet::close_shown`]), and [`ShownAction::shown`] admits it only once that frame is on screen, not
    /// merely drawn (R-TS3VJ). The same choice drawn again keeps its snapshot until the set is parked
    /// ([`TerminalSet::park`]), so an unrelated redraw (a hover, a terminal's output) never makes the chord wait a
    /// frame; a new choice, the shown tab's new name, or its × turning busy or available again starts a new one
    /// ([`DrawnTab`]), and so does the strip turning inert or live ([`DrawnChoice`]). A `RefCell` for the same reason
    /// as `close_anchors`.
    shown_choice: RefCell<ActionFrame<DrawnChoice>>,
    /// Closes refused or timed out a moment ago, at most one per tab ([`Self::remember_refused_close`]).
    refused_closes: Vec<RefusedClose>,
    /// Whether the session pane holds the set out of view for another session ([`Self::park`]).
    parked: bool,
    /// The placeholder on screen. While it is up, `chosen` is where Dismiss returns.
    opening: Option<Opening>,
    /// Only presses with typing (including a paste being read) survive another choice.
    hidden_openings: Vec<Opening>,
    _ending: Subscription,
    /// Protect unidentified arrivals between admission of a pointer open and its reply.
    /// One bit suffices because the session's operation key serializes pointer and keyboard opens.
    opening_by_pointer: bool,
    /// A 500 can mean the supervisor link broke after sending the open. A 504 leaves the host working.
    /// Either way, for the rest of this view an unidentified arrival could be that shell. A keyboard
    /// reply can lift the guard, even after the first draw.
    pointer_open_unresolved: bool,
    /// Activation source by id for replies still awaiting a row. A later press supersedes the focus choice but cannot arm
    /// an earlier tab's ×. A shell that exits before ever being listed leaves its id here until the view
    /// closes, since an unrelated push can't tell us whether the tab is gone or simply hasn't arrived.
    opened_by_pointer: HashMap<String, bool>,
    /// Follows the pushed row's tab list.
    _tabs_follow: session::ObservingCurrent,
    /// Routes upload notices left by retired terminals, including a tab closed in this set.
    _carried: Subscription,
    /// Posts what `refused_closes` still holds when the set goes, whatever made it go.
    _released: Subscription,
}

impl TerminalSet {
    /// The terminals of the session filed under `key`, made for `session`: the agent terminal at `metrics`, or the
    /// recovery card's stand-in when `card` says that the card applies ([`Self::set_card`]), and the session's tabs as
    /// the store lists them. Restore the remembered tab only after its terminal is available to draw and focus. Every
    /// terminal holds back as much of its notices as `hold` says. `card_focus` is where focus rests on the card.
    pub fn new(
        session: &Entity<UiSession>,
        key: String,
        metrics: CellMetrics,
        hold: SharedHold,
        card_focus: FocusHandle,
        card: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let lease = AttachmentLease::new();
        let main = if card {
            MainSurface::Card {
                focus: card_focus.clone(),
                tunnels: Tunnels::for_session(&key, cx),
            }
        } else {
            Self::make_main(session, &key, &lease, metrics, &hold, false, cx)
        };
        Self::assemble(session, key, hold, card_focus, lease, main, cx)
    }

    /// Keep the direct view and its lease together, whether the pane releases the set on departure or later
    /// when protected work settles. The pane owns the decision to keep them and the cleanup on departure.
    pub(crate) fn retain_direct(&self) -> Option<RetainedDirect> {
        Some(RetainedDirect {
            view: self.main.direct_agent()?.clone(),
            lease: self.lease.clone(),
        })
    }

    /// Return to the same conversation without opening another direct stream. The pane parked it live, has
    /// ruled out a recovery card and knows of no change of kind. A missing row can only delay tab restoration.
    pub(crate) fn with_retained(
        session: &Entity<UiSession>,
        key: String,
        hold: SharedHold,
        card_focus: FocusHandle,
        retained: RetainedDirect,
        cx: &mut Context<Self>,
    ) -> Self {
        let RetainedDirect { view, lease } = retained;
        Self::assemble(
            session,
            key,
            hold,
            card_focus,
            lease,
            MainSurface::DirectAgent(view),
            cx,
        )
    }

    /// Restore the strip and shell tabs the same way on every new set. The main surface and lease must already
    /// be settled here, since the first roster can include the very tab the pane will show.
    fn assemble(
        session: &Entity<UiSession>,
        key: String,
        hold: SharedHold,
        card_focus: FocusHandle,
        lease: AttachmentLease,
        main: MainSurface,
        cx: &mut Context<Self>,
    ) -> Self {
        let tabs_follow = session::observe_current(cx, |set: &mut Self, cx| set.follow_tabs(cx));
        let operations = session.read(cx).operations().clone();
        let ending = cx.observe(&operations, |set: &mut Self, _, cx| {
            set.check_openings(cx);
        });
        let carried = cx.observe_global::<Carried>(|set, cx| set.take_carried(cx));
        let released = cx.on_release(|set, cx| set.post_refused_closes(|_| true, cx));
        let restore = cx
            .try_global::<ShownTerminals>()
            .is_some_and(|shown| shown.0.contains_key(&key))
            .then(|| Restore::WaitingForRow(Mark::take(cx)));
        let mut set = TerminalSet {
            session: session.downgrade(),
            key,
            lease,
            card: matches!(main, MainSurface::Card { .. }),
            main,
            _measured: None,
            card_focus,
            tabs: Vec::new(),
            chosen: None,
            confirmed_closed: HashSet::new(),
            takeover: None,
            restore,
            hold,
            agent_focus: cx.focus_handle().tab_stop(true),
            add_focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            revealed: Cell::new(None),
            drawn_layout: Cell::new(None),
            chosen_reveal: Cell::new(ChosenReveal::Done),
            strip_bounds: ScrollHandle::new(),
            agent_bounds: ScrollHandle::new(),
            overflow: Cell::new(Overflow {
                shown: false,
                tabs: px(0.),
                controls: None,
            }),
            controls_bounds: ScrollHandle::new(),
            all_tabs_focus: cx.focus_handle().tab_stop(true),
            scroll_focus: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            all_tabs: None,
            inert: false,
            asking: None,
            close_anchors: RefCell::new(HashMap::new()),
            shown_choice: RefCell::new(ActionFrame::default()),
            refused_closes: Vec::new(),
            parked: false,
            opening: None,
            hidden_openings: Vec::new(),
            _ending: ending,
            opening_by_pointer: false,
            pointer_open_unresolved: false,
            opened_by_pointer: HashMap::new(),
            _tabs_follow: tabs_follow,
            _carried: carried,
            _released: released,
        };
        set.observe_direct(cx);
        set.follow_tabs(cx);
        set.take_carried(cx);
        set
    }

    /// A terminal of this set: the agent's for `tab` `None`, else that tab's, sharing `tunnels` (the agent terminal's,
    /// for a tab) when given. It tells the set the pane it measures, so the set can fit the others.
    #[allow(
        clippy::too_many_arguments,
        reason = "called from the constructor, before the set exists to carry these"
    )]
    fn make(
        session: &Entity<UiSession>,
        key: &str,
        tab: Option<String>,
        lease: &AttachmentLease,
        metrics: CellMetrics,
        hold: &SharedHold,
        inert: bool,
        tunnels: Option<Entity<Tunnels>>,
        cx: &mut Context<Self>,
    ) -> Entity<AttachedTerminal> {
        let open = session.read(cx).terminal_opener();
        // A Restart detaches only the agent's terminal, so a tab keeps showing its own reconnect card: a tab's drop
        // during the Restart is its own outage, and holding its card would hide it until the helm answered.
        let agent = tab.is_none();
        let target = TerminalTarget {
            session: key.to_owned(),
            tab,
            lease: lease.clone(),
        };
        let set = cx.weak_entity();
        let hold = hold.clone();
        cx.new(|cx| {
            let mut terminal =
                AttachedTerminal::sharing(session, target, metrics, open, tunnels, false, cx);
            let notices: NoticeHold = Box::new(move |cx| match hold(cx) {
                Hold::ReconnectCard if !agent => Hold::Nothing,
                held => held,
            });
            terminal.hold_notices(notices);
            let shown = Some(cx.entity_id());
            terminal.on_measured(Rc::new(move |pane, scale, cx| {
                let _ = set.update(cx, |set, cx| set.measured(shown, pane, scale, cx));
            }));
            if inert {
                terminal.set_inert(true, cx);
            }
            terminal
        })
    }

    /// The main surface for session `key`, of the kind its pushed row asks for ([`main_kind`]): the agent terminal,
    /// made as a tab's is ([`TerminalSet::make`]), or a direct-agent surface under the same lease and hold, which
    /// tells the set the pane it measures as a terminal does.
    fn make_main(
        session: &Entity<UiSession>,
        key: &str,
        lease: &AttachmentLease,
        metrics: CellMetrics,
        hold: &SharedHold,
        inert: bool,
        cx: &mut Context<Self>,
    ) -> MainSurface {
        match main_kind(key, cx) {
            StreamKind::Grid => MainSurface::Terminal(Self::make(
                session, key, None, lease, metrics, hold, inert, None, cx,
            )),
            StreamKind::DirectAgent => {
                let open = session.read(cx).direct_agent_opener();
                let target = DirectAgentTarget {
                    session: key.to_owned(),
                    lease: lease.clone(),
                };
                MainSurface::DirectAgent(cx.new(|cx| {
                    let mut view = DirectAgentView::new(session, target, metrics, open, cx);
                    if inert {
                        view.set_inert(true, cx);
                    }
                    view
                }))
            }
        }
    }

    /// Bind a fresh or returning conversation to this set's notice policy and shell tabs. Replace the
    /// subscription whenever the main surface changes, including when a card takes its place.
    fn observe_direct(&mut self, cx: &mut Context<Self>) {
        self._measured = self.main.direct_agent().map(|view| {
            let hold = self.hold.clone();
            view.update(cx, |view, _| {
                view.hold_notices(Box::new(move |cx| hold(cx)))
            });
            cx.subscribe(view, |set, view, measured: &PaneMeasured, cx| {
                if !set.parked && set.shows_main() && view.read(cx).still_shown(measured) {
                    set.measured(Some(view.entity_id()), measured.pane, measured.scale, cx);
                }
            })
        });
    }

    /// The main tab's surface.
    pub fn main(&self) -> &MainSurface {
        &self.main
    }

    /// The agent terminal, for tests written against a terminal main surface; panics on a direct-agent one.
    #[cfg(test)]
    pub fn agent(&self) -> &Entity<AttachedTerminal> {
        self.main
            .terminal()
            .expect("the session's main surface is a terminal")
    }

    /// Count the strip items the layout pass will actually measure, including the local tab.
    fn shell_items(&self) -> usize {
        self.tabs.len() + usize::from(self.local_tab().is_some())
    }

    /// A listed shell occupies its own slot while typing waits. Only a placeholder without
    /// such a slot needs a separate button at the end of the strip.
    fn local_tab(&self) -> Option<&Opening> {
        self.opening.as_ref().filter(|o| o.waiting_tab().is_none())
    }

    /// The strip, both tab shortcuts and All tabs must agree even while Dismiss would
    /// still reveal a different tab.
    fn strip_choice(&self) -> Option<&str> {
        match &self.opening {
            Some(opening) => opening.waiting_tab(),
            None => self.chosen.as_deref(),
        }
    }

    /// Whether the main tab is the one drawn now (no shell tab chosen).
    pub fn shows_main(&self) -> bool {
        self.opening.is_none() && self.chosen.is_none()
    }

    /// Whether the recovery card has the main tab's place, shown or not ([`Self::set_card`]).
    pub(crate) fn holds_card(&self) -> bool {
        self.card
    }

    /// Whether the main tab is the one drawn now and the recovery card has its place.
    pub(crate) fn shows_card(&self) -> bool {
        self.card && self.shows_main()
    }

    /// The terminal drawn now: the chosen tab's, or the agent terminal; `None` while a tab past [`MAX_ATTACHED_TABS`]
    /// is chosen, the chosen tab's font could not be measured, or the main tab is shown and is no terminal.
    pub fn shown(&self) -> Option<&Entity<AttachedTerminal>> {
        if self.opening.is_some() {
            return None;
        }
        match &self.chosen {
            None => self.main.terminal(),
            Some(id) => self
                .tabs
                .iter()
                .find(|tab| &tab.id == id)
                .and_then(|tab| tab.terminal.as_ref()),
        }
    }

    /// Where focus rests in this set: the shown surface's handle, `None` while nothing is shown.
    pub fn home(&self, cx: &App) -> Option<FocusHandle> {
        if let Some(opening) = &self.opening {
            return Some(opening.focus.clone());
        }
        match &self.chosen {
            None => Some(self.main.focus_handle(cx)),
            Some(_) => self
                .shown()
                .map(|terminal| terminal.read(cx).focus_handle().clone()),
        }
    }

    /// Every terminal of the set: the agent terminal first, when the main surface is one, then the attached tabs' in
    /// order. A direct-agent main surface is not among them, nor is the recovery card's stand-in.
    pub fn terminals(&self) -> impl Iterator<Item = &Entity<AttachedTerminal>> {
        self.main
            .terminal()
            .into_iter()
            .chain(self.tabs.iter().filter_map(|tab| tab.terminal.as_ref()))
    }

    /// Every surface of the set skips what is left of its reconnect wait: the session view's answer to the host
    /// answering again (`session_pane`, "The unavailable card").
    pub fn reconnect_now(&mut self, cx: &mut Context<Self>) {
        self.main.reconnect_now(cx);
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .filter_map(|tab| tab.terminal.clone())
            .collect();
        for terminal in tabs {
            terminal.update(cx, |terminal, cx| terminal.reconnect_now(cx));
        }
    }

    /// Tab `id`'s button's focus handle in the strip, for tests that move keyboard focus there.
    #[cfg(test)]
    pub fn tab_focus(&self, id: &str) -> Option<FocusHandle> {
        self.tabs
            .iter()
            .find(|tab| tab.id == id)
            .map(|tab| tab.focus.clone())
    }

    /// The listed tabs' ids, in order, for tests.
    #[cfg(test)]
    pub fn tab_ids(&self) -> Vec<String> {
        self.tabs.iter().map(|tab| tab.id.clone()).collect()
    }

    /// The chosen tab's id, `None` for the agent terminal, for tests.
    #[cfg(test)]
    pub fn chosen(&self) -> Option<&str> {
        self.chosen.as_deref()
    }

    /// An inert set keeps drawing its terminals but cannot be the target of a recording.
    pub fn is_inert(&self) -> bool {
        self.inert
    }

    /// Show tab `id`'s terminal (`None` for the agent's) and focus it, with `mark` taken at the press that chose it,
    /// through the focus coordinator, which also makes it home. Only live entries in the current strip can be chosen.
    /// An explicit Agent choice clears the memory even when Agent is already shown as a fallback.
    pub fn choose(
        &mut self,
        id: Option<String>,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(wanted) = &id
            && (self.confirmed_closed.contains(wanted)
                || !self.tabs.iter().any(|tab| &tab.id == wanted))
        {
            return;
        }
        // A deliberate choice supersedes the shell revealed by an exit.
        if matches!(self.takeover, Some((Takeover::ShellTabAfterExit, _))) {
            self.takeover = None;
        }
        // Notified even when the choice stays: the reveal it armed needs a draw of the strip, and a press that moves no
        // focus (one already on the tab, or a macOS click, which leaves a button unfocused) would cause none.
        if id.is_none() || self.opening.as_ref().and_then(Opening::waiting_tab) != id.as_deref() {
            self.set_choice(id, cx);
        }
        cx.notify();
        self.take_carried(cx);
        // The unavailable card owns focus until recovery.
        if self.inert {
            return;
        }
        match self.home(cx) {
            Some(home) => focus::choose_terminal(&home, mark, window, cx),
            None => focus::set_home(None, window, cx),
        }
    }

    /// Cycle the main tab, whatever stands there, and the shell tabs with mounted terminals. The choice brings its tab
    /// into view as every choice does ([`Self::reveal_chosen`]), by its place in the strip, which still counts
    /// confirmed closes and tabs beyond the attach limit.
    pub(crate) fn step(
        &mut self,
        direction: TabStep,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.inert || self.home(cx).is_none() {
            return;
        }
        let mut live = vec![None];
        live.extend(
            self.tabs
                .iter()
                .filter(|tab| tab.terminal.is_some() && !self.confirmed_closed.contains(&tab.id))
                .map(|tab| Some(tab.id.as_str())),
        );
        if self.local_tab().is_some() {
            let id = match direction {
                TabStep::Previous => live.last().copied().flatten().map(str::to_owned),
                TabStep::Next => None,
            };
            self.choose(id, mark, window, cx);
            return;
        }
        if live.len() == 1 {
            return;
        }
        let current = live
            .iter()
            .position(|&id| id == self.strip_choice())
            .unwrap_or(0);
        let target = match direction {
            TabStep::Previous => (current + live.len() - 1) % live.len(),
            TabStep::Next => (current + 1) % live.len(),
        };
        let id = live[target].map(str::to_owned);
        self.choose(id, mark, window, cx);
    }

    /// A deliberate choice or close fallback replaces the restore target and
    /// its saved selection together. Initial-attach refusals use their own path.
    /// Either way the chosen tab is scrolled into view at the strip's next draw ([`Self::reveal_chosen`]), even when the
    /// choice did not change: a press on a tab half scrolled out shows it whole. The caller notifies, which brings that
    /// draw.
    fn set_choice(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        self.remember(id.as_deref(), cx);
        self.show_tab(id, cx);
    }

    /// A reset should return to a listed shell as soon as its button is selected,
    /// even if the placeholder still has the keyboard.
    fn remember(&mut self, id: Option<&str>, cx: &mut Context<Self>) {
        self.restore = None;
        let shown = cx.default_global::<ShownTerminals>();
        match id {
            Some(id) => {
                shown.0.insert(self.key.clone(), id.to_owned());
            }
            None => {
                shown.0.remove(&self.key);
            }
        }
    }

    /// Show the nearest surviving predecessor. Closing tabs in a row through Farhelm stays
    /// unasked, but switching to the session's Delete on a Mac always warrants a question.
    fn replace_gone_choice(
        &mut self,
        fallback: Option<String>,
        closed_here: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(opening) = &self.opening {
            // The user hasn't seen a tab disappear under the keyboard, so leave `takeover` alone.
            // Dismiss and leaving the session use this choice. Once the new tab is listed it owns
            // the record. Until then a new view must find the fallback, not the dead tab (R-5H8MK).
            if !opening.listed {
                self.remember(fallback.as_deref(), cx);
            }
            self.chosen = fallback;
            return;
        }
        self.takeover = match &fallback {
            None => Some((Takeover::Main, Mark::take(cx))),
            Some(_) if !closed_here => Some((Takeover::ShellTabAfterExit, Mark::take(cx))),
            Some(_) => None,
        };
        self.set_choice(fallback, cx);
        // If the fallback is still waiting, Dismiss there mustn't restore the dead tab.
        if self.opening.is_some() {
            self.chosen = None;
        }
    }

    /// Whether the Mac's Cmd+W being handled is the first input since the shown shell tab went and the main terminal,
    /// or the recovery card standing in for it, took its place (R-X3S14). It was then most likely meant for that tab
    /// (its `exit` just typed, or a double tap), so the caller asks before it deletes the session, whatever **Skip
    /// session confirmations** says.
    ///
    /// Only that shortcut may call this, since the press counts as no input of its own here: the next Cmd+W is still
    /// the first. A press can do nothing, because the main terminal or the header's Delete is not on screen yet
    /// (R-M0DN7), and the user then presses again; that press must ask too. A press that does ask loses nothing by it,
    /// since answering or dismissing the question is input.
    pub(crate) fn cmd_w_follows_a_tab(&mut self, cx: &App) -> bool {
        self.follows_takeover(Takeover::Main, cx)
    }

    /// Ignore the shortcut's own key-down, even if the press cannot act yet (R-M0DN7).
    /// On a Mac both handlers run for the same key, so each must leave the other's mark alone.
    fn follows_takeover(&mut self, target: Takeover, cx: &App) -> bool {
        let Some((taken, mark)) = self.takeover else {
            return false;
        };
        if taken != target {
            return false;
        }
        self.takeover =
            crate::focus::is_first_input_since(&mark, cx).then(|| (target, Mark::take(cx)));
        self.takeover.is_some()
    }

    /// The card replaces the whole set. Stop taking carried lines now, even if the last frame keeps
    /// one of the shell tabs alive long enough to see the interruption.
    pub(crate) fn agent_ended(&mut self, cx: &mut Context<Self>) {
        self.park(cx);
        self.end_main(cx);
    }

    /// A replacement without a running agent can go straight to the recovery card. Its uploads
    /// still belong to this session, even though there's no new view to take them yet.
    fn end_main(&self, cx: &mut App) {
        if self.main.replaced(&self.key, cx) {
            self.main.retire_replaced(cx);
        } else {
            self.main.agent_ended(cx);
        }
    }

    /// The pane is showing this set again after keeping it out of view. It normally returns on the tab it left on. If
    /// that choice has been forgotten since ([`forget_shown`]), return on the main tab. No focus moves here: the
    /// pane gives the opened session's terminal focus itself.
    pub(crate) fn returned(&mut self, cx: &mut Context<Self>) {
        let on_shell = self.chosen.is_some() || self.restore.is_some();
        let remembered = cx
            .default_global::<ShownTerminals>()
            .0
            .contains_key(&self.key);
        if on_shell && !remembered {
            self.set_choice(None, cx);
            cx.notify();
        }
        self.take_carried(cx);
    }

    /// Whether the shown shell tab went so recently that a Cmd+W on a Mac can still be meant for it
    /// ([`Self::cmd_w_follows_a_tab`]). The session pane then keeps the set, which alone remembers that, although the
    /// recovery card leaves it nothing to show (R-X3S14). The opening tab counts too: it is still selected when the pane
    /// asks this, and [`Self::set_card`] drops it right after.
    pub(crate) fn just_lost_shown_tab(&self, cx: &App) -> bool {
        self.opening.is_some()
            || matches!(&self.takeover, Some((Takeover::Main, mark)) if crate::focus::is_first_input_since(mark, cx))
    }

    /// Switch the drawn surface, including during automatic restoration. The hidden one stays mounted and live, but
    /// misses any mouse moves and releases until it's drawn again. End its gesture and invalidate its pending voice
    /// prompts as soon as the choice changes.
    /// The caller notifies so the strip can reveal the chosen tab even when restoring a saved choice.
    fn show_tab(&mut self, id: Option<String>, cx: &mut Context<Self>) {
        if self.chosen != id {
            self.hide_shown_surface(cx);
        }
        self.leave_opening(cx);
        if let Some(wanted) = id.as_deref()
            && let Some(index) = self
                .hidden_openings
                .iter()
                .position(|o| o.waiting_tab() == Some(wanted))
        {
            let mut opening = self.hidden_openings.swap_remove(index);
            opening.selected = Mark::take(cx);
            self.opening = Some(opening);
            // Dismiss on a second opening can restore the first one. Keep Dismiss
            // useful there too, even though its original predecessor may be gone.
            if self.chosen == id {
                self.chosen = self.previous_surviving_tab(wanted, |_| true);
            }
        } else {
            if let Some(tab) = self
                .tabs
                .iter_mut()
                .find(|tab| Some(&tab.id) == id.as_ref())
            {
                tab.ever_shown = true;
            }
            self.chosen = id;
        }
        self.chosen_reveal.set(ChosenReveal::Wanted);
    }

    /// Opening hides the active surface once. Replacing the placeholder must not invalidate the
    /// direct agent's presentation a second time or finish a gesture on an already hidden terminal.
    fn hide_shown_surface(&self, cx: &mut Context<Self>) {
        if !self.hide_shown_terminal(cx)
            && self.shows_main()
            && let Some(view) = self.main.direct_agent()
        {
            view.update(cx, |view, cx| view.tab_hidden(cx));
        }
    }

    /// Tell the terminal the set draws, if it draws one, that it goes out of view while it may stay mounted
    /// ([`AttachedTerminal::tab_hidden`]). Returns whether there was one: `false` when a directly integrated agent's
    /// transcript is shown instead, or nothing yet.
    ///
    /// Both ways out of view take this, another tab ([`Self::show_tab`]) and another session whose switch leaves this
    /// set parked (`session_pane`). A terminal nobody draws misses the rest of a held press, so a link or a selection
    /// pressed before would otherwise finish on return (R-DVRZ1).
    pub(crate) fn hide_shown_terminal(&self, cx: &mut Context<Self>) -> bool {
        let Some(terminal) = self.shown() else {
            return false;
        };
        terminal.update(cx, |terminal, cx| terminal.tab_hidden(cx));
        true
    }

    /// A sidebar departure takes every tab out of reach, including the ones hidden
    /// before the switch. Save their reading places here, since parking
    /// can also mean the agent ended without the user leaving (R-SA04J).
    /// A set kept for pending work gets another handoff at release.
    pub(crate) fn leave_session(&self, cx: &mut App) {
        if let Some(view) = self.main.direct_agent() {
            view.update(cx, |view, cx| view.leave_session(cx));
        }
        for terminal in self.terminals() {
            terminal.update(cx, |terminal, cx| terminal.leave_session(cx));
        }
    }

    /// A protected set keeps its shell viewers attached. A background replay can
    /// take the place saved on departure or return to live output. Before dropping
    /// those viewers, hand back the place each one now owns (R-SA04J).
    pub(crate) fn remember_shell_places(&self, cx: &mut App) {
        for terminal in self.tabs.iter().filter_map(|tab| tab.terminal.as_ref()) {
            terminal.update(cx, |terminal, cx| terminal.remember_place(cx));
        }
    }

    /// The session pane is leaving this set. It can keep the set, just its direct view or neither. Until [`Self::unpark`],
    /// nobody sees what the set would draw, so a refused close becomes a window notice at once, those just refused
    /// included ([`Self::remember_refused_close`]). Leaving the session also ends every wait for typing,
    /// even behind another tab. Keep only the choice a reset would restore.
    ///
    /// It also forgets which terminal the user was last shown. The strip usually returns exactly as it was left, and
    /// drawing it would then reuse the old record as already on screen. A close shortcut pressed before the returning
    /// frame shows would end a shell the user has not seen again (R-M0DN7, R-TS3VJ). Forgotten, the record counts only
    /// once that frame is on screen. Only a set that leaves the screen may forget it: a set still drawn keeps its
    /// record, which is how [`Self::close_shown`] tells a tab that has just gone from a main terminal the user was
    /// looking at.
    pub(crate) fn park(&mut self, cx: &mut Context<Self>) {
        if let Some(opening) = &self.opening
            && opening.listed
        {
            self.chosen.clone_from(&opening.id);
        }
        self.end_openings(cx);
        self.parked = true;
        self.shown_choice.borrow_mut().clear();
        self.post_refused_closes(|_| true, cx);
    }

    /// The session pane shows the set again: undoes [`Self::park`]'s hold. The pane makes a new focus handle for its
    /// cards whenever it mounts a session, so it hands over the one that counts now.
    pub(crate) fn unpark(&mut self, card_focus: FocusHandle) {
        self.parked = false;
        self.card_focus = card_focus;
    }

    /// The session pane says whether the open session's recovery card applies, and so takes the main tab's place
    /// (R-S4T8H). The pane decides, since it also decides whether the set stays at all. The agent's surface goes, its
    /// stream with it, or is made again in this set, under its lease and beside the shell tabs, which keep theirs.
    pub(crate) fn set_card(&mut self, card: bool, cx: &mut Context<Self>) {
        if self.card == card {
            return;
        }
        self.card = card;
        // The card takes the opening tab's place, so the next Cmd+W may still be meant for that tab (R-X3S14).
        if card && self.tabs.is_empty() {
            if self.opening.is_some() {
                self.takeover = Some((Takeover::Main, Mark::take(cx)));
            }
            self.end_openings(cx);
        }
        if card {
            self.end_main(cx);
        }
        self.follow_main_kind(cx);
        // Failures an earlier surface had shown waited for this one.
        self.take_carried(cx);
        cx.notify();
    }

    /// Return the nearest earlier tab in the old strip that still appears in the roster and has no confirmed close.
    /// The old strip supplies the closing tab's position. `None` shows the main terminal.
    fn previous_surviving_tab(
        &self,
        closed: &str,
        still_listed: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let index = self.tabs.iter().position(|tab| tab.id == closed)?;
        self.tabs[..index]
            .iter()
            .rev()
            .find(|tab| !self.confirmed_closed.contains(&tab.id) && still_listed(&tab.id))
            .map(|tab| tab.id.clone())
    }

    /// Make every terminal inert, or not ([`AttachedTerminal::set_inert`]), tabs the set learns about later included;
    /// the strip is drawn dimmed and takes no presses meanwhile (R-WHJ9X: a terminal "keeps its last screen and tab
    /// strip dimmed and inert beneath the card"). Inert terminals hold no focus, so focus one of them held goes home
    /// through the focus coordinator. The session pane's unavailable card calls it while it shows over the set
    /// (`session_pane::unavailable`), and makes itself home meanwhile.
    pub fn set_inert(&mut self, inert: bool, cx: &mut Context<Self>) {
        if self.inert == inert {
            return;
        }
        self.inert = inert;
        if inert {
            self.check_openings(cx);
            if let Some(opening) = &mut self.opening {
                // With no committed typing the wait survives, but the card took
                // focus. Don't carry an unfinished composition through it.
                opening.input.leave();
                crate::voice::controller::interrupt_target(
                    cx.entity_id(),
                    Stopped::Disconnected,
                    cx,
                );
            }
        } else if let Some(opening) = &mut self.opening {
            opening.covered = false;
        }
        self.main.set_inert(inert, cx);
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .filter_map(|tab| tab.terminal.clone())
            .collect();
        for terminal in tabs {
            terminal.update(cx, |terminal, cx| terminal.set_inert(inert, cx));
        }
        cx.notify();
    }

    /// Decide whether this tab starts disarmed, consuming its recorded source if known.
    /// An unidentified row cannot settle a pending pointer open, since
    /// another tab (including a late arrival after a timeout) may have reached the strip first.
    fn disarm_new_tab(&mut self, id: &str) -> bool {
        self.opened_by_pointer
            .remove(id)
            .unwrap_or(self.opening_by_pointer || self.pointer_open_unresolved)
    }

    /// The pushed shell tabs in strip order. A missing row says nothing about which tabs remain.
    fn listed_tabs(&self, cx: &App) -> Option<Vec<TabInfo>> {
        let store = session::current_store(cx)?;
        let row = store.read(cx).collections().get::<SessionRow>(&self.key)?;
        Some(row.info.tabs.clone())
    }

    /// Bring the tabs in line with the pushed row: keep the terminals of tabs still listed, make terminals for new
    /// ones, and choose a predecessor from the old order when the selected tab disappears.
    fn follow_tabs(&mut self, cx: &mut Context<Self>) {
        let listed = self.listed_tabs(cx);
        // An omitted row tells us nothing about its terminals. A real row, including one listing no tabs, settles
        // the roster and any remembered choice. The pane itself closes if the listing proves the session gone.
        let Some(listed) = listed else {
            return;
        };
        // With no listed shell the recovery card stands alone (R-S4T8H), in the opening tab's place (R-X3S14).
        if self.card && listed.is_empty() {
            if self.opening.is_some() {
                self.takeover = Some((Takeover::Main, Mark::take(cx)));
                cx.notify();
            }
            self.end_openings(cx);
        }
        self.follow_main_kind(cx);
        let waiting_for_row = self
            .restore
            .take_if(|restore| matches!(restore, Restore::WaitingForRow(_)));
        // Most pushes change something else about the row (its activity, its status): nothing to do then. A tab whose
        // terminal could not be made (the font did not measure) is tried again at the next change of the list.
        // A placeholder can learn its number without any ids changing. Compare the names
        // we draw so the store remains the sole owner of the pushed numbers (R-H800G).
        let labels: Vec<_> = farhelm_proto::tab_numbers(&listed)
            .into_iter()
            .map(|shown| format!("Terminal {shown}"))
            .collect();
        let unchanged = listed.len() == self.tabs.len()
            && listed
                .iter()
                .zip(&labels)
                .zip(&self.tabs)
                .all(|((info, label), tab)| info.id == tab.id && *label == tab.label);
        if unchanged {
            if waiting_for_row.is_some() {
                self.take_carried(cx);
            }
            return;
        }
        let Some(session) = self.session.upgrade() else {
            return;
        };
        let listed_ids: HashSet<&str> = listed.iter().map(|tab| tab.id.as_str()).collect();
        self.confirmed_closed
            .retain(|id| listed_ids.contains(id.as_str()));
        // A row can come and go before the open answers. Retain that evidence only
        // for the duration of the outstanding request.
        let mut gone = Vec::new();
        for opening in self.opening.iter_mut().chain(&mut self.hidden_openings) {
            if let Some(id) = &opening.id {
                if opening.listed && !listed_ids.contains(id.as_str()) {
                    gone.push(opening.mark);
                }
            } else if matches!(
                opening.progress,
                OpeningProgress::Pending | OpeningProgress::Discarded
            ) {
                // Even after a discard the shell's × can end this placeholder.
                let mut previous = None;
                for tab in &self.tabs {
                    if !listed_ids.contains(tab.id.as_str()) {
                        opening
                            .gone
                            .insert(tab.id.clone(), previous.map(str::to_owned));
                    }
                    previous = Some(tab.id.as_str());
                }
            }
        }
        for mark in gone {
            let waiting = self
                .opening
                .as_ref()
                .filter(|o| o.mark == mark)
                .and_then(Opening::waiting_tab)
                .map(str::to_owned);
            self.opening_gone(mark, cx);
            if let Some(id) = waiting
                && self.opening.is_none()
            {
                // Treat the empty placeholder exactly as the tab on screen below.
                self.chosen = Some(id);
            }
        }
        if let Some(chosen) = &self.chosen
            && !listed_ids.contains(chosen.as_str())
        {
            let fallback = self.previous_surviving_tab(chosen, |id| listed_ids.contains(id));
            // A close can end the shell but fail to confirm cleanup.
            let closed_here = closing(&self.key, chosen, cx)
                || session::current_operations(cx).is_some_and(|operations| {
                    operations
                        .read(cx)
                        .recently_closed_tab(&OpKey::tab(&self.key, chosen), cx)
                });
            self.replace_gone_choice(fallback, closed_here, cx);
        }
        self.post_refused_closes(|tab| !listed_ids.contains(tab), cx);
        // By id, so a long list from the supervisor costs one lookup per tab.
        let mut old: HashMap<String, Tab> = std::mem::take(&mut self.tabs)
            .into_iter()
            .map(|tab| (tab.id.clone(), tab))
            .collect();
        let metrics = crate::terminal::CellMetrics::measure(super::text_size::current(cx), cx);
        for (index, (TabInfo { id, .. }, label)) in listed.into_iter().zip(labels).enumerate() {
            // Keep the attachment and focus even when only the label changed.
            let mut tab = if let Some(mut tab) = old.remove(&id) {
                tab.label = label;
                tab
            } else {
                Tab {
                    guard: CloseGuard(cx.new(|_| self.disarm_new_tab(&id))),
                    id,
                    label,
                    ever_shown: false,
                    terminal: None,
                    _attach: None,
                    focus: cx.focus_handle().tab_stop(true),
                    close_focus: cx.focus_handle().tab_stop(true),
                }
            };
            if tab.terminal.is_none()
                && index < MAX_ATTACHED_TABS
                && let Some(metrics) = metrics
            {
                let terminal = Self::make(
                    &session,
                    &self.key,
                    Some(tab.id.clone()),
                    &self.lease,
                    metrics,
                    &self.hold,
                    self.inert,
                    Some(self.main.tunnels(cx)),
                    cx,
                );
                let tab_id = tab.id.clone();
                tab._attach = Some(cx.observe(&terminal, move |set, terminal, cx| {
                    set.follow_tab_attach(&tab_id, &terminal, cx);
                }));
                // Not fitted here: the notify below redraws the shown terminal, whose measured pane fits it (`measured`).
                tab.terminal = Some(terminal);
            }
            // Remember the trusted display name with its stream. A failure can arrive while
            // this session's row is filtered out, and the warning can outlive the tab.
            if let Some(terminal) = &tab.terminal {
                terminal.update(cx, |terminal, _| {
                    terminal.tab_label = Some(tab.label.clone());
                });
            }
            self.tabs.push(tab);
        }
        // Tabs left in `old` are gone. End their uploads (R-DYVZK) before routing carried
        // lines below, even if the last frame still holds the terminal or the store observer runs later.
        for terminal in old.into_values().filter_map(|tab| tab.terminal) {
            let uploads = terminal.read(cx).attachments().clone();
            if uploads.read(cx).is_attached(terminal.entity_id()) {
                uploads.update(cx, |uploads, cx| uploads.hand_over(cx));
            }
        }
        if let Some(Restore::WaitingForRow(mark)) = waiting_for_row
            && !focus::has_moved_on(&mark, cx)
        {
            let chosen = cx
                .try_global::<ShownTerminals>()
                .and_then(|shown| shown.0.get(&self.key))
                .filter(|wanted| {
                    self.tabs
                        .iter()
                        .take(MAX_ATTACHED_TABS)
                        .any(|tab| &tab.id == *wanted && tab.terminal.is_some())
                })
                .cloned();
            self.restore = chosen.clone().map(Restore::Attaching);
            self.show_tab(chosen, cx);
        }
        self.follow_openings(cx);
        self.take_carried(cx);
        cx.notify();
    }

    /// Follow both waits. Only the tab chosen automatically can settle restoration. If its first attach is refused, the main
    /// terminal becomes home and receives the notices. Keep the remembered choice for the next opening.
    fn follow_tab_attach(
        &mut self,
        tab: &str,
        terminal: &Entity<AttachedTerminal>,
        cx: &mut Context<Self>,
    ) {
        self.check_terminal(tab, cx);
        if !matches!(&self.restore, Some(Restore::Attaching(wanted)) if wanted == tab) {
            return;
        }
        match terminal.read(cx).initial_tab_attach() {
            InitialTabAttach::Pending => return,
            InitialTabAttach::Refused => {
                // Often the first sign that the tab's shell ended. Its row then goes later, with the main terminal
                // already chosen, so the mark has to be taken here ([`Self::replace_gone_choice`]).
                self.takeover = Some((Takeover::Main, Mark::take(cx)));
                self.show_tab(None, cx);
            }
            InitialTabAttach::Settled => {}
        }
        self.restore = None;
        self.take_carried(cx);
        cx.notify();
    }

    /// Deliver old upload results once the remembered tab's attach settles, to what the pane shows: the chosen tab's
    /// terminal, or the main surface (an agent terminal or a direct-agent surface alike) when no tab is chosen. A tab
    /// past the attach limit has no visible strip, so the hidden main surface takes them then, but only as hidden: it
    /// can keep failures already shown, while interruptions wait for a visible surface or a departure. The recovery
    /// card takes nothing: failures already shown wait for the next surface, and the session pane reports
    /// interruptions in window notices while the card is shown (`SessionPane::report_unmounted_uploads`).
    fn take_carried(&mut self, cx: &mut Context<Self>) {
        // A parked set can lose a shell tab in the background. Leave its lines for the return
        // ([`Self::returned`]) and its interruptions for the notice center.
        if self.parked || self.restore.is_some() || self.opening.is_some() {
            return;
        }
        // One push can close the last shell and put the recovery card in the main tab. If follow_tabs
        // runs before the pane syncs, the fallback still looks like a terminal. Giving it the interruption
        // now would count it as shown and leave nothing for the window notice (R-6YTCT). Retirement
        // replaces every tab. A recovery card leaves a surviving shell free to take the lines.
        if let Some(store) = session::current_store(cx)
            && let Some(row) = store.read(cx).collections().get::<SessionRow>(&self.key)
            && (crate::session_list::retired::is(row)
                || (self.shows_main() && crate::session_pane::card::shows_row(&self.key, row, cx)))
        {
            return;
        }
        let (attachments, shown) = match (&self.chosen, self.shown()) {
            (None, _) => (self.main.attachments(cx), true),
            (Some(_), Some(terminal)) => (Some(terminal.read(cx).attachments().clone()), true),
            (Some(_), None) => (self.main.attachments(cx), false),
        };
        let Some(attachments) = attachments else {
            return;
        };
        attachments.update(cx, |attachments, cx| attachments.take_carried(shown, cx));
    }

    /// The pane owns a parked set's settlement watch. It must replace that watch along with
    /// the view, so the set's own follower only handles the open session.
    fn follow_main_kind(&mut self, cx: &mut Context<Self>) {
        if !self.parked {
            self.follow_agent(cx);
        }
    }

    /// Change just the main surface, preserving the strip, open tabs, pending tab and focus.
    /// The pane calls this for protected chats only after ruling out a change away from chat.
    pub(crate) fn follow_agent(&mut self, cx: &mut Context<Self>) {
        let wanted = (!self.card).then(|| main_kind(&self.key, cx));
        if wanted == self.main.kind() && !self.main.replaced(&self.key, cx) {
            return;
        }
        let main = if self.card {
            MainSurface::Card {
                focus: self.card_focus.clone(),
                tunnels: self.main.tunnels(cx),
            }
        } else {
            let (Some(session), Some(metrics)) = (
                self.session.upgrade(),
                CellMetrics::measure(super::text_size::current(cx), cx),
            ) else {
                return;
            };
            // The pane's follower can run after ours. Never open a stream for a row that
            // already calls for the recovery card.
            if crate::session_pane::card::shows(&self.key, cx) {
                return;
            }
            self.main.retire_replaced(cx);
            Self::make_main(
                &session,
                &self.key,
                &self.lease,
                metrics,
                &self.hold,
                self.inert,
                cx,
            )
        };
        if self.parked || !self.shows_main() {
            match &main {
                MainSurface::Terminal(view) => view.update(cx, |view, cx| view.tab_hidden(cx)),
                MainSurface::DirectAgent(view) => view.update(cx, |view, cx| view.tab_hidden(cx)),
                MainSurface::Card { .. } => {}
            }
        }
        let old = std::mem::replace(&mut self.main, main);
        self.observe_direct(cx);
        if let Some(target) = old.view_id() {
            let why = if self.card {
                Stopped::AgentEnded
            } else {
                Stopped::Disconnected
            };
            crate::voice::controller::interrupt_target(target, why, cx);
        }
        cx.notify();
    }

    /// The shown terminal `shown` measured its pane, as it does after every frame it is drawn in: fit every other
    /// terminal of the set to it. So a tab that appears is fitted, and attaches, after the next frame; a resize of the
    /// window or the text size reaches the hidden tabs the same way. `None` means a card or placeholder
    /// supplied the size in place of a terminal.
    fn measured(
        &mut self,
        shown: Option<EntityId>,
        pane: Bounds<Pixels>,
        scale: f32,
        cx: &mut Context<Self>,
    ) {
        let hidden: Vec<_> = self
            .terminals()
            .filter(|terminal| Some(terminal.entity_id()) != shown)
            .cloned()
            .collect();
        for terminal in hidden {
            terminal.update(cx, |terminal, cx| terminal.fit_hidden(pane, scale, cx));
        }
    }

    /// The strip for the top row's left region: the agent terminal's tab pinned at the strip's left end, then one tab
    /// per shell tab, each choosing its terminal and with its × over the leading slot at its left, in a part that
    /// scrolls sideways when it runs out of room, then a divider and New terminal (R-VH1YW)
    /// (R-57121: "only the tab strip takes the remaining width, and its tabs scroll horizontally when needed"). A strip
    /// too narrow to pin both ends puts them in the scrolling part instead ([`StripLayout`]).
    ///
    /// Only the strip grows into free width. Both it and its scrolling part keep their content width as a basis, so
    /// that beside a tunnel pill a short row takes width from the strip and the pill in proportion to their content, as
    /// the old app's `.tab-strip { flex: 0 1 auto }` did, down to the strip's floor (`session_pane::header`'s fit). That
    /// content width is the same in either layout (the same items and gaps either way), so the strip's width, which
    /// decides the layout, does not depend on the layout.
    ///
    /// Each tab is a button reporting whether its terminal is the one shown (pressed), as the old strip's were, not a
    /// tab list, which could not hold the close buttons beside them. A tab, ×, or New terminal that keyboard focus
    /// reaches while scrolled out of view is scrolled into it ([`TerminalSet::reveal_focused`]), and so is the chosen
    /// tab once each time the choice changes ([`TerminalSet::reveal_chosen`]).
    ///
    /// While the shell tabs overflow, the scrolling part's edges fade where tabs are scrolled past them
    /// ([`paint_edge_fades`]), and the overflow controls sit between it and the divider
    /// ([`TerminalSet::overflow_controls`]); the layout check after the frame decides whether they show next frame
    /// ([`TerminalSet::settle_overflow`]).
    ///
    /// A shell tab's × replaces its terminal mark while the pointer is over the tab's box (unless inert or disarmed,
    /// R-Z8SP5), keyboard focus is on the tab or its ×, its close question is open ([`TerminalSet::asking`]), or its
    /// close is in flight (see the module docs for why it moved there). How it is drawn holds three invariants:
    ///
    /// - **It is always drawn.** Only its opacity follows the reveal. Mounting it only on hover would change the strip's
    ///   elements with the pointer, which GPUI's frame cannot take (a hover read while laying out and again while
    ///   painting can disagree; `components::copy_field` has the rule against `group_hover` layout changes), and would
    ///   take the × out of Tab's order and its question's anchor out of the frame until the pointer came back.
    /// - **It is drawn over the tab, as the tab's sibling, not inside it.** Inside the button it would be a control in a
    ///   control. Drawn after the tab, it comes after it in Tab's order. Its box stops a primary press there, before
    ///   the × can arm a click if disarmed and afterwards otherwise. The tab under it never gets the same press (the
    ///   pattern `components::mark_toggle` documents). The gaps between tabs stay empty background for the macOS title
    ///   band's drag.
    /// - **Nothing moves when it shows.** The tab lays out its leading slot whether the mark or the × shows, and the ×
    ///   is placed absolutely over that slot, so tabs, the divider and New terminal keep their places.
    ///
    /// The box around a tab and its × listens for the pointer over either and draws an ordinary tab's hover fill
    /// itself, so the fill stays whole while the pointer is on the ×, and after a key press, when GPUI's own hover
    /// styles stand down.
    ///
    /// `None` once the recovery card stands alone: it has the main tab's place and no shell tab is left (R-S4T8H).
    pub fn strip(
        set: &Entity<TerminalSet>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let this = set.read(cx);
        if this.card && this.shell_items() == 0 {
            this.close_anchors.borrow_mut().clear();
            this.drawn_layout.set(None);
            // What this frame shows all the same, for the close chord ([`Self::close_shown`]): without it the record
            // would go on naming the last shell tab, and the chord would do nothing for good.
            this.shown_choice.borrow_mut().capture(
                DrawnChoice {
                    opening: false,
                    inert: this.inert,
                    tab: None,
                },
                (),
                window,
            );
            return None;
        }
        let key = this.key.clone();
        let chosen = this.strip_choice().map(str::to_owned);
        let inert = this.inert;
        let card = this.card;
        // Read once per draw: every × and the close chord's snapshot act on this frame's value.
        let skips = skips_questions(cx);
        let asking = this.asking.clone();
        let layout = this.layout();
        let opening = this.local_tab().map(Opening::words);
        let shell_tabs = this.shell_items() > 0;
        // The scroll handle's item bounds are still the last frame's, laid out in the layout that frame was built in.
        let last_drawn = this.drawn_layout.replace(Some(layout));
        let last_layout = last_drawn.unwrap_or(layout);
        // Focus first: a control the keyboard just reached is where the user is looking, so a choice made in the same
        // frame does not scroll it back out ([`Self::reveal_chosen`]).
        let focus_revealed = this.reveal_focused(window, layout, last_layout);
        let chosen_requested = this.reveal_chosen(layout, focus_revealed, last_drawn.is_some());
        // Any reveal asked for above is placed against this viewport, where the last frame put the scrolling part; the
        // layout check below compares it with where this frame puts it.
        let placed_against = this.scroll.bounds();
        // The overflow controls as the last layout check left them ([`Overflow`]), and the cap that keeps the strip's
        // width what it is without them.
        let tier = OverflowTier::at(
            this.strip_bounds.bounds().size.width,
            this.agent_bounds.bounds().size.width,
        );
        let overflow = this.overflow.get();
        let eligible = layout == StripLayout::Pinned && shell_tabs && tier != OverflowTier::NoRoom;
        let drawn = DrawnOverflow {
            eligible,
            shown: eligible && overflow.shown,
            tier,
            tabs: overflow.tabs,
            controls: overflow
                .controls
                .filter(|(measured_in, _)| *measured_in == tier)
                .map_or_else(|| tier.room(), |(_, width)| width),
            ends: scroll_ends(&this.scroll),
        };
        let cap = drawn
            .shown
            .then(|| drawn.tabs + px(STRIP_GAP) - drawn.controls);
        let mut close_anchors = HashMap::new();
        let listed: Vec<_> = this
            .tabs
            .iter()
            .map(|tab| {
                (
                    tab.id.clone(),
                    tab.label.clone(),
                    tab.focus.clone(),
                    tab.close_focus.clone(),
                    tab.guard.clone(),
                )
            })
            .collect();
        let agent_focus = this.agent_focus.clone();
        let add_focus = this.add_focus.clone();
        // The controls that scroll, which a fade must not paint over while one holds focus ([`paint_edge_fades`]).
        let mut fade_guarded: Vec<FocusHandle> = listed
            .iter()
            .flat_map(|(_, _, focus, close_focus, _)| [focus.clone(), close_focus.clone()])
            .collect();
        if layout == StripLayout::Scrolling {
            fade_guarded.extend([agent_focus.clone(), add_focus.clone()]);
        }
        let scroll = this.scroll.clone();
        let strip_bounds = this.strip_bounds.clone();
        let agent_bounds = this.agent_bounds.clone();
        let (strip_bounds_now, agent_bounds_now) = (strip_bounds.clone(), agent_bounds.clone());
        let scroll_now = scroll.clone();
        let palette = theme::palette(cx);
        // `revealed` is `None` for the Agent tab, which has no leading slot, and otherwise whether a shell tab's ×
        // shows over its slot now.
        let (main_label, main_help, main_experimental) = main_tab_words(&key, card, cx);
        let tab = |id: String,
                   label: String,
                   help: String,
                   value: Option<String>,
                   focus: &FocusHandle,
                   revealed: Option<bool>| {
            let set = set.clone();
            let pressed = opening.is_none() && chosen == value;
            let button = Button::new(
                id,
                label.clone(),
                HoverHelp::tooltip(help).below(),
                Role::Button,
            )
            .tier(Tier::TerminalTab)
            .pressed(pressed)
            .disabled(inert)
            .focus(focus)
            .on_click(move |_, window, cx| {
                let mark = Mark::take(cx);
                let value = value.clone();
                set.update(cx, |set, cx| set.choose(value, &mark, window, cx));
            });
            match revealed {
                None if main_experimental => {
                    let ink = theme::color(button.ink(palette));
                    button
                        .content(agent_tab_face(label, ink))
                        .into_any_element()
                }
                None => button.into_any_element(),
                Some(revealed) => {
                    let ink = theme::color(button.ink(palette));
                    button
                        .content(shell_tab_face(label, ink, revealed))
                        .into_any_element()
                }
            }
        };
        // The box records the main tab's width wherever it sits, for the next frame's layout ([`StripLayout::at`]).
        let main_tab = div()
            .id(AGENT_SLOT_ID)
            .flex_none()
            .track_scroll(&agent_bounds)
            .child(tab(
                AGENT_TAB_ID.to_owned(),
                main_label.to_owned(),
                main_help.to_owned(),
                None,
                &agent_focus,
                None,
            ))
            .into_any_element();
        // The scrolling part's items: the shell tabs, after the main tab when it scrolls too.
        let (mut items, pinned_main) = match layout {
            StripLayout::Pinned => (Vec::new(), Some(main_tab)),
            StripLayout::Scrolling => (vec![main_tab], None),
        };
        for (id, label, focus, close_focus, guard) in listed {
            let closing = closing(&key, &id, cx);
            let selected = opening.is_none() && chosen.as_deref() == Some(id.as_str());
            let anchor = Anchor::for_element(
                SharedString::from(format!("{}-close-anchor", tab_element_id(&id))),
                window,
                cx,
            );
            close_anchors.insert(id.clone(), anchor.clone());
            let hover = TabHover::of(&id, window, cx);
            let disarmed = *guard.0.read(cx);
            // An inert strip takes no presses, so the pointer over it reveals nothing; a question or a close already
            // under way still shows whose it is.
            let hovered = hover.hovered(cx) && !inert;
            let asked = asking
                .as_ref()
                .is_some_and(|(asked, layer)| *asked == id && layers::is_open(*layer, window, cx));
            let revealed = (hovered && !disarmed)
                || focus.is_focused(window)
                || close_focus.is_focused(window)
                || asked
                || closing;
            let close = {
                let set = set.clone();
                let (id, label, anchor) = (id.clone(), label.clone(), anchor.clone());
                let help = if disarmed && !revealed {
                    // The mark identifies the terminal. Pressing it would do neither a switch nor a close.
                    label.clone()
                } else if disarmed {
                    format!(
                        "Close {label} and stop its shell and running processes. To click here, move the pointer off the tab and back first."
                    )
                } else {
                    format!("Close {label} and stop its shell and running processes")
                };
                let close = IconButton::new(
                    close_element_id(&id),
                    Icon::Close,
                    format!("Close {label}"),
                    HoverHelp::tooltip(help).below(),
                    Role::Button,
                )
                .tier(Tier::TerminalTabClose { on_fill: selected })
                .discards(set.read(cx).close_discards(&id, skips))
                .focus(&close_focus)
                .disabled(inert)
                .busy(closing)
                // Without a question the first click's close can finish and slide the next tab's × under the pointer
                // before the second click of a double-click lands, which would end a second shell. With a question no
                // later click can answer it (R-45WFZ), so nothing closes.
                .first_click_only(skips)
                .on_click(move |_, window, cx| {
                    ask_to_close(&set, &id, &label, skips, &anchor, window, cx)
                });
                // A press while the question is open does nothing, so it must not take the keyboard out of the question
                // either: Enter after a double-click still answers it (R-KR9GC).
                if asked {
                    close.keeps_focus_on_press()
                } else {
                    close
                }
            };
            let close_selector = close_element_id(&id);
            // The × over the tab's leading slot: placed by a box that takes no input, around a box as large as the ×
            // that stops the press and is the question's anchor.
            let close = div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(px(CLOSE_LEFT))
                .flex()
                .items_center()
                .child(
                    div()
                        .relative()
                        .flex_none()
                        .opacity(if revealed { 1. } else { 0. })
                        // Tests read the reveal here, since the frame's record carries no opacity. The closure runs
                        // only in builds that record selectors, so other builds never format the string.
                        .debug_selector(move || {
                            format!(
                                "{close_selector}:{}",
                                if revealed { "shown" } else { "hidden" }
                            )
                        })
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(close)
                        .child(anchor.track())
                        // Last child gets the first bubble listener, ahead of the button's focus and click.
                        // Stopping capture instead would hide the press from the window's outside-press handlers.
                        // Leave hover intact for the mark's help. Even when focus reveals the ×, only the
                        // keyboard can activate it until the pointer leaves (R-Z8SP5).
                        .when(disarmed, |slot| {
                            slot.child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .cursor_default()
                                    .on_any_mouse_down(|_, window, cx| {
                                        window.prevent_default();
                                        cx.stop_propagation();
                                    }),
                            )
                        }),
                );
            items.push(
                div()
                    .relative()
                    .flex_none()
                    .rounded(theme::metrics::RADIUS_SM)
                    .id(SharedString::from(pill_element_id(&id)))
                    .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
                    .when(disarmed, |pill| {
                        pill.child(guard.watch_exit(scroll.clone()))
                    })
                    .on_hover(move |hovered, _, cx| hover.set(*hovered, cx))
                    // The shown tab's accent fill is its own, and the tab draws its hover accent under the pointer.
                    .when(hovered && !selected, |pill| {
                        pill.bg(theme::color(palette.control_hover))
                    })
                    .child(tab(
                        tab_element_id(&id),
                        label.clone(),
                        format!("Switch to {label}"),
                        Some(id.clone()),
                        &focus,
                        Some(revealed),
                    ))
                    .child(close)
                    .into_any_element(),
            );
        }
        if let Some((label, help)) = opening {
            items.push(
                Button::new(
                    "terminal-opening-tab",
                    label,
                    HoverHelp::tooltip(help),
                    Role::Button,
                )
                .tier(Tier::TerminalTab)
                .pressed(true)
                .disabled(true)
                .into_any_element(),
            );
        }
        set.read(cx).close_anchors.replace(close_anchors);
        // What this frame shows, for the close chord ([`Self::close_shown`]).
        let this = set.read(cx);
        let drawn_choice = chosen.as_ref().and_then(|id| {
            let tab = this.tabs.iter().find(|tab| &tab.id == id)?;
            Some(DrawnTab {
                id: id.clone(),
                label: tab.label.clone(),
                closable: !inert && !this.confirmed_closed.contains(id) && !closing(&key, id, cx),
                skips_questions: skips,
            })
        });
        this.shown_choice.borrow_mut().capture(
            DrawnChoice {
                opening: opening.is_some(),
                inert,
                tab: drawn_choice,
            },
            (),
            window,
        );
        // `.tab-add-divider`: a 1-pixel rule that keeps creating a tab apart from choosing one.
        let divider = div()
            .flex_none()
            .w(px(ADD_DIVIDER_WIDTH))
            .h(px(ADD_DIVIDER_HEIGHT))
            .mx(px(ADD_DIVIDER_MARGIN))
            .bg(theme::color(palette.border_dim));
        // R-DEXZZ: "While a session has an open lifecycle confirmation or pending request, another lifecycle action,
        // New terminal or Clone on it is refused". Most of the session's questions hang from its row or header in a
        // layer that holds the keyboard, and a press elsewhere only closes that layer. The rest is the refusal its
        // other lifecycle commands share, which also covers the two questions drawn in place. A tab opened under one
        // of those, a Replace's YOLO question, would take the session's key from the Replace being confirmed.
        // Only a refusal that survives pressing elsewhere replaces the usual help (R-C1C20).
        // Ask the header's caret for the explanation, never for permission to open a tab.
        let refused = crate::session_list::menu::refused(&key, cx);
        let disabled = inert || card || refused || crate::layers::focus_layer_open(window, cx);
        let add = {
            let set = set.clone();
            IconButton::new(
                ADD_ID,
                Icon::Add,
                "New terminal",
                if card {
                    HoverHelp::tooltip(new_terminal_card_help(&key, cx))
                } else if refused {
                    let reason = SessionAvailability::for_live_dispatch(&key, cx)
                        .and_then(SessionAvailability::caret_reason)
                        .unwrap_or_else(|| Blocker::Busy.reason());
                    HoverHelp::tooltip(reason)
                } else {
                    // Shell exit closes the tab silently. Show the consequence before the user starts a job,
                    // in unclamped help so the warning survives wrapping in a narrow window.
                    HoverHelp::paragraphs([
                        HostSentence::new("new-terminal-action").text(format!(
                            "Open a new shell tab in this session's folder ({})",
                            crate::actions::NEW_TERMINAL_TAB_SHORTCUT_NAME
                        )),
                        HostSentence::new("new-terminal-exit").text(
                            "Exiting the new tab's shell can stop even detached jobs started in it.",
                        ),
                        HostSentence::new("new-terminal-tmux").text(
                            "If a tmux server first starts in the new tab, closing the tab or exiting its shell \
                             can end the server and work you started in it from another login.",
                        ),
                    ])
                }
                .below(),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .square(px(ADD_SIDE))
            .focus(&add_focus)
            .disabled(disabled)
            .on_click(move |event, window, cx| {
                let mark = Mark::take(cx);
                // A key can arrive between mouse down and up. Use this activation's source, not the window's
                // last input modality. The button sends a keyboard click for Enter and Space.
                TerminalSet::open_tab(
                    &set,
                    mark,
                    window,
                    !matches!(event, gpui::ClickEvent::Keyboard(_)),
                    cx,
                );
            })
        };
        // Keep the divider and New terminal together after the last tab, inside the scrolling part only in the
        // narrow layout (R-VH1YW).
        let mut pinned_add = Vec::new();
        let end = match layout {
            StripLayout::Pinned => &mut pinned_add,
            StripLayout::Scrolling => &mut items,
        };
        end.push(divider.into_any_element());
        end.push(add.into_any_element());
        let tabs = div()
            .id(STRIP_TABS_ID)
            .debug_selector(|| STRIP_TABS_ID.into())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(STRIP_GAP))
            .flex_initial()
            .min_w_0()
            // The gap after the pinned main tab belongs to the first shell tab: a scrolling part with nothing in it
            // takes none, so the strip's content is the same width in either layout ([`StripLayout::at`]).
            .when(pinned_main.is_some() && shell_tabs, |tabs| {
                tabs.ml(px(STRIP_GAP))
            })
            .overflow_x_scroll()
            .track_scroll(&scroll)
            .children(items);
        // The scrolling part sits in a box of its own that takes its place in the flow: the edge fades paint over it,
        // and while the overflow controls show, the box's cap gives back their width to the strip's content width
        // ([`Overflow`]). Like its contents it can shrink but leaves any spare width after New terminal.
        let fades = {
            let scroll = scroll.clone();
            let ground = theme::color(palette.bg_1);
            let focusable = fade_guarded;
            canvas(
                |_, _, _| (),
                move |_, (), window, cx| paint_edge_fades(&scroll, ground, &focusable, window, cx),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full()
        };
        let tabs = div()
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .flex_initial()
            .min_w_0()
            .when_some(cap, |tabs, cap| tabs.max_w(cap))
            .child(tabs)
            .child(fades);
        // While the controls show, keep them and New terminal flush right even when the strip widens. Otherwise
        // settle_overflow would measure only the capped tabs and controls, never see the extra room and keep the
        // controls up forever. Once they go, let New terminal follow the last tab again.
        let lead = match pinned_main {
            Some(main_tab) => div()
                .flex()
                .flex_row()
                .items_center()
                .flex_initial()
                .when(drawn.shown, |lead| lead.flex_auto())
                .min_w_0()
                .child(main_tab)
                .child(tabs)
                .into_any_element(),
            None => tabs.into_any_element(),
        };
        let controls = drawn
            .shown
            .then(|| TerminalSet::overflow_controls(set, &drawn, window, cx));
        let weak = set.downgrade();
        let strip = div()
            .on_children_prepainted(move |_, window, cx| {
                // The layout was chosen from the last frame's widths, and this frame's are known only now
                // (`track_scroll` records each box's before its children are prepainted, and the main tab's box is a
                // child). When they cross a tier's threshold (a tunnel pill appearing beside the strip in a narrow
                // pane, say), draw again with the new layout rather than wait for something else to redraw the row: a
                // pinned end in a strip too narrow for it leaves the shell tabs no room at all. Neither width depends
                // on the layout, so the second frame settles it.
                //
                // A reveal asked for in this frame, of the chosen tab or of a control focus reached, was placed
                // against the viewport the last frame left (`placed_against`), and is right only if this frame left
                // the scrolling part where that one did. When it did not (the strip's first frame, a change of layout,
                // a pill narrowing the strip), the reveal is asked for again in the next frame, which places it
                // against this frame's viewport. Only the sideways extent counts, since the reveal is sideways. A
                // frame that moves nothing asks nothing more, so this repeats only while the viewport keeps moving,
                // and the wheel is free once it stops.
                //
                // When the next frame takes the other layout, the chosen tab is revealed again there whether or not
                // this frame asked, as a focused control is (`revealed` is keyed by the layout): a strip narrowing
                // into the scrolling layout (a tunnel pill appearing a few frames after a pane opens, say) keeps the
                // offset it had, which in so narrow a strip leaves the tab just revealed past its end.
                //
                // The redraw is deferred to after this frame, since one asked for while the frame is prepared is
                // dropped (as `hosts::progress::card`'s tracker notes).
                let now = StripLayout::at(
                    strip_bounds_now.bounds().size.width,
                    agent_bounds_now.bounds().size.width,
                    shell_tabs,
                );
                let changed = now != layout;
                let viewport = scroll_now.bounds();
                let moved = viewport.left() != placed_against.left()
                    || viewport.right() != placed_against.right();
                let tier_now = OverflowTier::at(
                    strip_bounds_now.bounds().size.width,
                    agent_bounds_now.bounds().size.width,
                );
                let again = weak.upgrade().is_some_and(|set| {
                    let set = set.read(cx);
                    // A focused control is keyed by the layout too, so a change of layout reveals it again anyway.
                    let focus_again = focus_revealed && moved;
                    if focus_again {
                        set.revealed.set(None);
                    }
                    let reveal = &set.chosen_reveal;
                    // Evaluated whatever the reveal says, since it records this frame's widths.
                    let overflow = set.settle_overflow(drawn, tier_now);
                    // A reveal placed against a viewport that the overflow controls are about to narrow or widen
                    // would leave its tab cut at the edge, so it is asked for again too, until the strip settles.
                    // `moved` alone would not do here: this frame did not move the viewport, the next one will, and
                    // only a request carried into it lets that frame's `moved` ask once more against the viewport
                    // the controls leave.
                    if changed || ((moved || overflow) && chosen_requested) {
                        reveal.set(ChosenReveal::Again);
                    }
                    focus_again || reveal.get() == ChosenReveal::Again || overflow
                });
                if changed || again {
                    window.defer(cx, |window, _| window.refresh());
                }
            })
            .id(STRIP_ID)
            .debug_selector(|| STRIP_ID.into())
            .role(Role::Group)
            .aria_label("Terminals")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(STRIP_GAP))
            .flex_auto()
            .min_w_0()
            .overflow_x_hidden()
            .track_scroll(&strip_bounds)
            .when(inert, |strip| strip.opacity(INERT_OPACITY))
            .child(lead)
            .children(controls)
            .children(pinned_add);
        Some(strip.into_any_element())
    }

    /// The overflow controls `drawn` says to draw, in their box, which records their width in the set's
    /// `controls_bounds`: the back and forward buttons in the wider tier, then the all-tabs button, a chevron named for
    /// the count of shell tabs, which wears the pressed look while its list is open. Each is an ordinary button: a tab
    /// stop in the strip's order (after the shell tabs, before New terminal) while enabled. A scroll button is disabled
    /// at its end, as R-K22R4 has it; a step that disables the one holding focus hands focus to the other
    /// ([`Self::scroll_step`]). All of them are disabled while the set is inert.
    ///
    /// The all-tabs button's anchor is keyed by the session, as the tunnel pill's is: its list and a close question
    /// asked from that list hang from it, and belong to the session whose tabs they show.
    fn overflow_controls(
        set: &Entity<TerminalSet>,
        drawn: &DrawnOverflow,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let this = set.read(cx);
        let (inert, key, tab_count) = (this.inert, this.key.clone(), this.tabs.len());
        let open = this
            .all_tabs
            .is_some_and(|layer| layers::is_open(layer, window, cx));
        let all_tabs_focus = this.all_tabs_focus.clone();
        let controls_bounds = this.controls_bounds.clone();
        let [back_focus, forward_focus] = this.scroll_focus.clone();
        let (at_start, at_end) = drawn.ends;
        let arrow = |id: &'static str,
                     icon: Icon,
                     label: &str,
                     help: &str,
                     forward: bool,
                     end: bool,
                     focus: &FocusHandle| {
            let set = set.clone();
            IconButton::new(
                id,
                icon,
                label.to_owned(),
                HoverHelp::tooltip(help.to_owned()).below(),
                Role::Button,
            )
            .tier(Tier::Ghost)
            .square(px(ADD_SIDE))
            .focus(focus)
            .disabled(inert || end)
            .on_click(move |_, window, cx| TerminalSet::scroll_step(&set, forward, window, cx))
        };
        let anchor = Anchor::for_element(
            SharedString::from(format!("{ALL_TABS_ID}-anchor-{key}")),
            window,
            cx,
        );
        let toggled = anchor.clone();
        let words = if tab_count == 1 {
            "1 shell tab".to_owned()
        } else {
            format!("{tab_count} shell tabs")
        };
        let set_for_toggle = set.clone();
        // A chevron alone, a square like its neighbours: the count would make it twice as wide, and in a narrow pane
        // that width decides whether it fits at all ([`OverflowTier`]); the count is in its name and its help.
        let button = IconButton::new(
            ALL_TABS_ID,
            Icon::ChevronDown,
            format!("All tabs: {words}"),
            HoverHelp::tooltip(format!("Show all tabs ({words}) to switch or close one")).below(),
            Role::Button,
        )
        .tier(Tier::Ghost)
        .square(px(ADD_SIDE))
        .expanded(open)
        .disabled(inert)
        .focus(&all_tabs_focus)
        .on_click(move |_, window, cx| {
            TerminalSet::toggle_all_tabs(&set_for_toggle, toggled.clone(), window, cx)
        });
        div()
            .id(OVERFLOW_CONTROLS_ID)
            .debug_selector(|| OVERFLOW_CONTROLS_ID.into())
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(STRIP_GAP))
            .track_scroll(&controls_bounds)
            .when(drawn.tier == OverflowTier::ArrowsAndMenu, |controls| {
                controls
                    .child(arrow(
                        SCROLL_BACK_ID,
                        Icon::ChevronLeft,
                        "Scroll tabs back",
                        "Scroll tab bar left",
                        false,
                        at_start,
                        &back_focus,
                    ))
                    .child(arrow(
                        SCROLL_FORWARD_ID,
                        Icon::ChevronRight,
                        "Scroll tabs forward",
                        "Scroll tab bar right",
                        true,
                        at_end,
                        &forward_focus,
                    ))
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(button)
                    .child(anchor.track()),
            )
            .into_any_element()
    }

    /// Step the shell tabs back (`forward` false) or forward by [`STEP_FRACTION`] of their visible width, stopping at
    /// either end: a scroll button's press. A plain move of the strip's offset, as a wheel turn makes, so it leaves no
    /// reveal behind to pull the strip back, and the next draw shows it (no animation: the strip jumps, as the plan
    /// asks, with no repeat while held).
    ///
    /// A step that reaches the end disables the button pressed, and when that button holds focus (Tab and Space, or a
    /// click on Linux, where a press focuses), focus moves to the other scroll button, which the step has just given
    /// something to do. Left alone, the focus coordinator would recover the lost focus to the page's home, the
    /// session's terminal, and the user's next Space or Enter, still meant for the button, would go to the shell, where
    /// Enter runs whatever is on its command line.
    fn scroll_step(set: &Entity<TerminalSet>, forward: bool, window: &mut Window, cx: &mut App) {
        let this = set.read(cx);
        let step = this.scroll.bounds().size.width * STEP_FRACTION;
        let max = this.scroll.max_offset().x;
        let mut offset = this.scroll.offset();
        offset.x = if forward {
            offset.x - step
        } else {
            offset.x + step
        }
        .clamp(-max, px(0.));
        this.scroll.set_offset(offset);
        window.refresh();
        let (at_start, at_end) = scroll_ends(&this.scroll);
        let [back, forward_focus] = &this.scroll_focus;
        let (pressed, other, reached, other_has_room) = if forward {
            (forward_focus, back, at_end, !at_start)
        } else {
            (back, forward_focus, at_start, !at_end)
        };
        if reached && other_has_room && pressed.is_focused(window) {
            let other = other.clone();
            focus::focus_control(&other, &Mark::take(cx), window, cx);
        }
    }

    /// The strip's layout check for its overflow controls, once this frame has laid it out ([`Overflow`]): record the
    /// shell tabs' and the controls' widths, decide whether the controls show, and say whether the strip must be drawn
    /// again for what it found. `drawn` is what this frame drew, and `tier` the tier this frame's widths give.
    ///
    /// Hidden, they show once the tabs are wider than their visible width. Shown, they go once the tabs would fit in
    /// the room they had without them, the visible width and the controls' place, with [`HIDE_SLACK`] to spare; and
    /// before that, a frame whose cap came from other widths than it measured asks for another rather than decide,
    /// as does one whose tier changed or whose scroll buttons were drawn for an end that moved (a reveal or a wheel
    /// turn in the same frame), so neither the cap nor a button's state is stale for more than one frame. Not pinned,
    /// without shell tabs, or without room for them, the strip has no controls; a change of tier there still asks for
    /// another frame, since the next one may have room.
    fn settle_overflow(&self, drawn: DrawnOverflow, tier: OverflowTier) -> bool {
        let mut state = self.overflow.get();
        let viewport = self.scroll.bounds();
        let tabs = self.shell_tabs_width();
        let mut again = false;
        if !drawn.eligible {
            state.shown = false;
            // A pinned strip widening out of the tier with no room (a pill closing beside it, say) changes no layout,
            // and nothing else asks for the frame that would find its tabs overflowing and show the controls.
            again = tier != drawn.tier;
        } else if !drawn.shown {
            state.tabs = tabs;
            if tabs > viewport.size.width + px(WIDTH_EPS) {
                state.shown = true;
                again = true;
            }
        } else {
            let controls = self.controls_bounds.bounds();
            let width = controls.size.width + px(STRIP_GAP);
            state.tabs = tabs;
            state.controls = Some((drawn.tier, width));
            let cap_matched = (tabs - drawn.tabs).abs() < px(WIDTH_EPS)
                && (width - drawn.controls).abs() < px(WIDTH_EPS);
            if !cap_matched {
                again = true;
            } else if tabs <= controls.right() - viewport.left() - px(HIDE_SLACK) {
                state.shown = false;
                again = true;
            } else {
                again = tier != drawn.tier || scroll_ends(&self.scroll) != drawn.ends;
            }
        }
        self.overflow.set(state);
        again
    }

    /// The shell tabs' own width as the strip last laid them out, from the first tab's start to the last tab's end, which
    /// no cap or control changes ([`Overflow`]): read from the scrolling part's items while it holds only the shell
    /// tabs (the pinned layout), and from its scrollable width otherwise.
    fn shell_tabs_width(&self) -> Pixels {
        let count = self.shell_items();
        let ends = (count > 0 && self.scroll.children_count() == count)
            .then(|| {
                let first = self.scroll.bounds_for_item(0)?;
                let last = self.scroll.bounds_for_item(count - 1)?;
                Some(last.right() - first.left())
            })
            .flatten();
        ends.unwrap_or_else(|| self.scroll.bounds().size.width + self.scroll.max_offset().x)
    }

    /// The all-tabs button was pressed: close its list if it is open (which returns focus where it was before the list
    /// opened), else open it below the button, `anchor`, with focus on the shown tab's row, which it scrolls into view.
    /// The list keeps Tab inside it and returns focus as a menu a toggle opens does (to the button if it held focus as
    /// the list opened, R-DK175): it is a chooser the user
    /// opens, picks from and leaves, not a group of controls in the page's order like the tunnel list.
    fn toggle_all_tabs(
        set: &Entity<TerminalSet>,
        anchor: Anchor,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(open) = set
            .read(cx)
            .all_tabs
            .filter(|layer| layers::is_open(*layer, window, cx))
        {
            layers::close(open, window, cx);
            set.update(cx, |set, cx| {
                set.all_tabs = None;
                cx.notify();
            });
            return;
        }
        let mark = Mark::take(cx);
        let menu = cx.new(|cx| AllTabsMenu::new(set, anchor.clone(), cx));
        let start = menu.read(cx).start(set.read(cx));
        let toggle = set.read(cx).all_tabs_focus.clone();
        let layer = layers::open_popover(
            Popover::menu(menu.clone(), cx.focus_handle(), anchor, start)
                .returns_to(focus::ReturnTo::Control(toggle)),
            &mark,
            window,
            cx,
        );
        menu.update(cx, |menu, _| menu.layer = layer);
        set.update(cx, |set, cx| {
            set.all_tabs = layer;
            cx.notify();
        });
    }

    /// Scroll the strip to the control keyboard focus is on, once per control it reaches (see `revealed`): a tab, a
    /// tab's ×, or New terminal. Without this a control Tab reaches can hold focus while drawn wholly outside the
    /// strip's visible part, which happens readily beside a tunnel pill, where the top row may leave the strip only a
    /// few pixels (`session_pane::header`'s fit).
    ///
    /// The scrolling part's items are one per shell tab holding its button and its ×, which [`StripControl`] maps focus
    /// onto; the main tab sits before that part and New terminal after it, always in view, unless the strip is too
    /// narrow to pin them (`layout` [`StripLayout::Scrolling`]), when they are the part's first and last items, New
    /// terminal after the divider. A tab and an unpinned main tab or New terminal are scrolled to as items, which shows
    /// an item wider than the strip from its start; a × is revealed by [`Self::reveal_close`], from the item bounds the
    /// last frame left, which are numbered in that frame's layout, `last_layout`. Focus moving from a tab to its own ×
    /// still counts as reaching a new control. Returns whether it handled a newly focused control in the scrolling part
    /// (even one already in view), which a reveal of the chosen tab in the same frame then yields to
    /// ([`Self::reveal_chosen`]), and which the strip's layout check asks for again when the frame moves the viewport
    /// under it ([`Self::strip`]).
    fn reveal_focused(
        &self,
        window: &Window,
        layout: StripLayout,
        last_layout: StripLayout,
    ) -> bool {
        let focused = if self.agent_focus.is_focused(window) {
            Some(StripControl::Agent)
        } else if self.add_focus.is_focused(window) {
            Some(StripControl::Add)
        } else {
            self.tabs.iter().enumerate().find_map(|(n, tab)| {
                if tab.focus.is_focused(window) {
                    Some(StripControl::Tab(n))
                } else if tab.close_focus.is_focused(window) {
                    Some(StripControl::Close(n))
                } else {
                    None
                }
            })
        };
        // Every control moves when the layout changes under focus (the ends between pinned and scrolling, a shell tab
        // by the main tab's width), so it counts as a new control to reveal then, as when a tunnel pill narrows the
        // strip while New terminal holds focus.
        let focused = focused.map(|control| (control, layout));
        if focused == self.revealed.get() {
            return false;
        }
        self.revealed.set(focused);
        let first = layout.first_tab_item();
        let pinned = layout == StripLayout::Pinned;
        match focused.map(|(control, _)| control) {
            // Pinned outside the scrolling part, so always in view; otherwise its first item.
            Some(StripControl::Agent) if pinned => return false,
            Some(StripControl::Agent) => self.scroll.scroll_to_item(0),
            Some(StripControl::Tab(n)) => self.scroll.scroll_to_item(n + first),
            Some(StripControl::Close(n)) => self.reveal_close(n, last_layout, layout),
            // Pinned outside the scrolling part, so always in view; otherwise after the shell tabs and the divider.
            Some(StripControl::Add) if pinned => return false,
            Some(StripControl::Add) => self.scroll.scroll_to_item(self.shell_items() + first + 1),
            None => return false,
        }
        true
    }

    /// Ask the strip to scroll the chosen tab into view if the choice changed since it last did (`chosen_reveal`), for
    /// the strip being drawn now in `layout`, and report whether it asked. Wherever the choice changes it arms the
    /// request, and this spends it, so the chosen tab is brought into view once per choice and the wheel then moves the
    /// strip freely; R-VTMCW has the shortcuts bring their tab into view, and the same holds for a
    /// press, New terminal, a close's fallback and a restore. Choosing by a press never needs it for the tab pressed,
    /// which was in view to be pressed (unless half scrolled out), but the request is the same for every way of
    /// choosing, so there is one path to get right. A control keyboard focus reached in the same frame
    /// (`focus_revealed`) takes precedence: the request is dropped rather than scroll focus out of view.
    ///
    /// The main tab needs nothing while it is pinned. Otherwise the request is GPUI's own reveal of an item
    /// ([`ScrollHandle::scroll_to_item`]), which it resolves while laying out the scrolling part, against this frame's
    /// items but the viewport where the last frame put it. So a tab drawn in this frame for the first time (New
    /// terminal's) is revealed on the frame it first appears, whenever that frame leaves the viewport where it was.
    /// When the frame moves the viewport, the strip's layout check has the next frame ask again; and whenever the next
    /// frame takes the other layout, it asks there even if the choice was revealed long before, since the strip itself
    /// moved its tabs ([`ChosenReveal::Again`], [`Self::strip`]). A strip drawn for the first time
    /// (`drawn_before` false) has no viewport yet, and a reveal GPUI met there would be spent doing nothing, so that
    /// frame only asks for the next.
    fn reveal_chosen(&self, layout: StripLayout, focus_revealed: bool, drawn_before: bool) -> bool {
        let state = self.chosen_reveal.replace(ChosenReveal::Done);
        if state == ChosenReveal::Done || focus_revealed {
            return false;
        }
        let index = match self.strip_choice() {
            _ if self.local_tab().is_some() => Some(self.tabs.len() + layout.first_tab_item()),
            None => (layout == StripLayout::Scrolling).then_some(0),
            Some(id) => self
                .tabs
                .iter()
                .position(|tab| tab.id == id)
                .map(|n| n + layout.first_tab_item()),
        };
        let Some(index) = index else {
            return false;
        };
        if drawn_before {
            self.scroll.scroll_to_item(index);
        } else {
            self.chosen_reveal.set(ChosenReveal::Again);
        }
        true
    }

    /// The strip's layout for its next draw, from its and its main tab's widths as last laid out ([`StripLayout::at`]).
    /// Pinned, the main tab and New terminal stay in view however far the shell tabs scroll (R-VH1YW).
    /// A strip too narrow for that appears only beside a tunnel pill in the narrowest panes the top row
    /// supports; there everything scrolls, so every control can still be scrolled into view when focused. Before the
    /// strip's first layout its width is unknown, and it is pinned. The strip corrects a layout its new widths overturn
    /// in the next frame ([`TerminalSet::strip`]).
    fn layout(&self) -> StripLayout {
        StripLayout::at(
            self.strip_bounds.bounds().size.width,
            self.agent_bounds.bounds().size.width,
            self.shell_items() > 0,
        )
    }

    /// Scroll the strip so the × of the shell tab in its item `index` shows, with room for its focus ring, moving it
    /// only as far as that takes. A × already in view with its ring stays where it is, so Tab from a tab to its own ×
    /// does not shift the strip. Otherwise the strip moves the least that brings the × and its ring in from whichever
    /// side it was cut off; a strip too narrow for both lines the × itself up with its left edge, since beside a tunnel
    /// pill the top row may leave the strip only a few pixels (`session_pane::header`'s fit). Scrolling to the item
    /// would not do: an item wider than the strip shows from its start, and the × sits [`CLOSE_LEFT`] pixels into it.
    /// The item's place comes from the frame the strip was last drawn in (the scroll handle keeps it, placed as if
    /// unscrolled), so it is shell tab `tab`'s item in that frame's layout, `last_layout`, which differs from the next
    /// frame's (`layout`) in the frame after a change of tier; an item not drawn yet is scrolled to as usual, as the
    /// next frame numbers it.
    fn reveal_close(&self, tab: usize, last_layout: StripLayout, layout: StripLayout) {
        let Some(item) = self
            .scroll
            .bounds_for_item(tab + last_layout.first_tab_item())
        else {
            self.scroll.scroll_to_item(tab + layout.first_tab_item());
            return;
        };
        let viewport = self.scroll.bounds();
        let mut offset = self.scroll.offset();
        let close = item.left() + px(CLOSE_LEFT);
        let (from, to) = (
            close - px(RING_ROOM),
            close + px(TERMINAL_TAB_CLOSE_SIDE + RING_ROOM),
        );
        if to - from > viewport.size.width {
            offset.x = viewport.left() - close;
        } else if from + offset.x < viewport.left() {
            offset.x = viewport.left() - from;
        } else if to + offset.x > viewport.right() {
            offset.x = viewport.right() - to;
        } else {
            return;
        }
        self.scroll.set_offset(offset);
    }

    /// Open a shell tab in the session (New terminal), under the session's own key, so a pending lifecycle request
    /// refuses it and it holds the session's lifecycle actions while it runs. Only admission moves focus.
    /// A refusal shows on the session's row and header ("Open tab: " and the helm's
    /// words). Not keyed for retries: a duplicate tab is visible and closes on its own, and the button sends once per
    /// press. Record a pointer press as soon as the operation is admitted, since the strip can draw the new
    /// tab before this request gets its reply. Neither the shortcut nor Enter or Space needs that guard.
    ///
    /// Sends nothing while the set is inert, while the recovery card has the main tab's place (R-HHQBD: a tab opens
    /// only beside a running main terminal), or while the session's lifecycle commands are refused
    /// (`session_list::menu::refused`). A press can land before a frame draws New terminal unavailable, and an open
    /// question holds no key the operation store could refuse it by.
    fn open_tab(
        set: &Entity<TerminalSet>,
        mark: Mark,
        window: &mut Window,
        by_pointer: bool,
        cx: &mut App,
    ) {
        let key = set.read(cx).key.clone();
        if set.read(cx).inert || set.read(cx).card || crate::session_list::menu::refused(&key, cx) {
            return;
        }
        let (Some(operations), Ok(path)) = (
            session::current_operations(cx),
            ApiPath::api(&["sessions", &key, "tabs"]),
        ) else {
            return;
        };
        let command = Command::new(
            Work::TabOpen,
            Method::Post,
            path,
            None,
            "POST /api/sessions/[session]/tabs",
        );
        let weak = set.downgrade();
        let handle = window.window_handle();
        let unseen = Rc::new(Cell::new(None::<UnseenTyping>));
        let pending_notice = Rc::downgrade(&unseen);
        let owner = set.read(cx).session.entity_id();
        let started = operations.update(cx, |operations, cx| {
            operations.start(&OpKey::session(&key), command, cx, move |settled, cx| {
                let id = match &settled.outcome {
                    Outcome::Done(Some(body)) => body["tab"]["id"].as_str().map(str::to_owned),
                    _ => None,
                };
                // The set can already be gone. Only a positive match proves
                // cancellation. Keep a stale view out of the next UI session.
                if let Some(loss) = unseen.take()
                    && session::current_ui_session(cx) == Some(owner)
                    && id.as_ref().is_none_or(|id| !loss.closed.contains(id))
                {
                    notices::post(Notice::discarded_typing(loss.title), cx);
                }
                // A refusal below can itself discard a hidden opening. It must
                // report now, since there won't be another answer.
                drop(unseen);
                let Some(set) = weak.upgrade() else {
                    return;
                };
                set.update(cx, |set, _| {
                    if std::mem::take(&mut set.opening_by_pointer)
                        && matches!(&settled.outcome, Outcome::Refused(r) if matches!(r.status, 500 | 504))
                    {
                        set.pointer_open_unresolved = true;
                    }
                });
                let Some(id) = id else {
                    let progress = match &settled.outcome {
                        Outcome::Refused(refusal) if refusal.waiting_for_host() => {
                            OpeningProgress::Delayed
                        }
                        Outcome::Refused(refusal) if matches!(refusal.status, 500 | 504) => {
                            OpeningProgress::Unconfirmed
                        }
                        _ => OpeningProgress::Failed,
                    };
                    set.update(cx, |set, cx| {
                        set.discard_opening(mark, cx);
                        if let Some(opening) = &mut set.opening && opening.mark == mark {
                            opening.preexisting = HashSet::new();
                            opening.progress = progress;
                            cx.notify();
                        }
                    });
                    return;
                };
                if let Some(tab) = set.read(cx).tabs.iter().find(|tab| tab.id == id) {
                    if !by_pointer {
                        tab.guard.clone().release(cx);
                    }
                } else {
                    // The reply can beat the pushed row. Match the two by the helm's id.
                    set.update(cx, |set, _| {
                        set.opened_by_pointer.insert(id.clone(), by_pointer);
                    });
                }
                set.update(cx, |set, cx| set.opened(mark, id, cx));
            })
        });
        if let Err(not_started) = started {
            tracing::debug!(?not_started, "New terminal sent nothing");
        } else {
            set.update(cx, |set, cx| {
                // The previous placeholder can still identify a shell that
                // left the strip. Capture it before giving up the placeholder.
                let preexisting = set
                    .tabs
                    .iter()
                    .map(|tab| &tab.id)
                    .chain(set.opened_by_pointer.keys())
                    .chain(set.opening.as_ref().and_then(|o| o.id.as_ref()))
                    .chain(
                        cx.try_global::<ShownTerminals>()
                            .and_then(|shown| shown.0.get(&key)),
                    )
                    .cloned()
                    .collect();
                set.hide_shown_surface(cx);
                if let Some(id) = set.opening.as_ref().and_then(Opening::waiting_tab) {
                    set.chosen = Some(id.to_owned());
                } else if set.opening.as_ref().is_some_and(|o| o.listed) {
                    // After a discard the record still names the listed shell. This press gives
                    // that shell up, so the session has to return to the tab Dismiss would show
                    // (R-5H8MK).
                    let behind = set.chosen.clone();
                    set.remember(behind.as_deref(), cx);
                }
                set.leave_opening(cx);
                set.opening_by_pointer = by_pointer;
                set.restore = None;
                let focus = cx.focus_handle();
                set.opening = Some(Opening {
                    mark,
                    selected: mark,
                    window: handle,
                    title: session::title(&key, cx),
                    ending_count: operations.read(cx).ending_count(&key),
                    id: None,
                    listed: false,
                    preexisting,
                    closed: HashSet::new(),
                    unseen: pending_notice,
                    gone: HashMap::new(),
                    covered: false,
                    input: early::Input::default(),
                    focus: focus.clone(),
                    dismiss: cx.focus_handle().tab_stop(true),
                    progress: OpeningProgress::Pending,
                });
                set.chosen_reveal.set(ChosenReveal::Wanted);
                focus::choose_terminal(&focus, &mark, window, cx);
                cx.notify();
            });
        }
    }

    /// New terminal from its shortcut (R-C1C20: Cmd+T on a Mac, Ctrl+Shift+T on Linux): the press on New terminal, with
    /// that button's availability. Nothing happens while the set is inert (a card covers it), while the recovery card
    /// has the main tab's place, or while the session's lifecycle commands are refused (`session_list::menu::refused`:
    /// a request, its environment changing, or a question drawn in place). The main view has already refused while a
    /// dialog or menu holds the keyboard, which is the button's other refusal, or while the terminal composes. Silent
    /// either way, as R-M0DN7 asks: the button says why on hover, a chord has nowhere to.
    pub(crate) fn open_from_shortcut(set: &Entity<TerminalSet>, window: &mut Window, cx: &mut App) {
        let mark = Mark::take(cx);
        TerminalSet::open_tab(set, mark, window, false, cx);
    }

    /// Close the shown shell tab from a shortcut (R-453WA: Ctrl+Shift+W on Linux, Cmd+W on a Mac), as
    /// a press on its × does: asking under the ×, unless session confirmations are skipped. Returns whether the press
    /// was aimed at a shell tab, which is what the Mac's Cmd+W needs to know: aimed at a shell tab it closes that tab or
    /// does nothing, and only on the main terminal (or an inert strip, where no tab can be pressed, as the frame on
    /// screen drew it: [`DrawnChoice`]) does it fall back to deleting the session. So a press while that tab's close is
    /// already in flight, or already confirmed, does nothing rather than deleting the session behind it, and so does a
    /// press on a tab the frame on screen drew live after the set went inert: the session the tab belongs to has just
    /// become unavailable, so the close is refused rather than asked (R-2TZ5M), and the press is not turned into a
    /// Delete the user aimed at no session.
    ///
    /// A listed shell waiting for its first connection counts as shown. A separate opening
    /// or error button consumes the press but has no shell to close.
    /// The press acts only on the tab the user was shown (R-M0DN7, R-TS3VJ, R-2TZ5M, R-XEHXG): the strip's record of
    /// its shown tab (`shown_choice`) must be on screen, still name the tab chosen now, and have drawn that tab's ×
    /// enabled. Otherwise what the user last saw differs from what the press would act on: another tab, no tab (the
    /// shown one has gone, or the main terminal is chosen in a frame not yet on screen), or a busy × that the helm's
    /// refusal has since re-enabled in a frame not yet on screen. The press then does nothing, also on a Mac, where it
    /// must not fall back to deleting the session from a main terminal the user has not seen. A refused press is not
    /// replayed when the frame shows; the user presses again. The question, or the close it skips, names the tab as
    /// the shown frame named it, and asks or skips the question as that frame drew **Skip session confirmations**.
    /// If an exit just revealed another shell, the shortcut asks even with the switch on (R-453WA).
    ///
    /// The tab is scrolled into view first ([`Self::reveal_close`]) so that its question hangs from a × on screen: the
    /// anchor is the one the strip last drew, and its bounds follow the strip once it is laid out at its new offset, so
    /// the layer manager places the question under the revealed ×.
    pub(crate) fn close_shown(
        set: &Entity<TerminalSet>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let after_exit = set.update(cx, |set, cx| {
            set.follows_takeover(Takeover::ShellTabAfterExit, cx)
        });
        let this = set.read(cx);
        let drawn = this.shown_choice.borrow().current();
        let shown = drawn.as_ref().map(ShownAction::shown);
        // Inert as the user sees it: the strip's frame on screen says, and only with no strip drawn yet, or none since
        // the set was parked, does the set's own flag. A frame drawn but not yet on screen leaves it open, and the
        // press then does nothing below. Returning `false` is safe even with nothing drawn: the header's Delete refuses
        // a press before its own frame shows.
        match shown {
            Some(Some(choice)) if choice.inert => return false,
            None if this.inert => return false,
            _ => {}
        }
        // A local tab has no close target. Never reinterpret the chord as Delete on the Mac.
        if this.local_tab().is_some() || matches!(shown, Some(Some(choice)) if choice.opening) {
            return true;
        }
        let shown = shown.map(|choice| choice.map(|choice| &choice.tab));
        let Some(id) = this.strip_choice().map(str::to_owned) else {
            // The main terminal is chosen.
            return match shown {
                // No strip drawn yet, or none since the set was parked, or the frame on screen shows the main terminal
                // too.
                None | Some(Some(None)) => false,
                // The strip's last frame is not on screen yet, or it shows a shell tab that has since gone.
                Some(None | Some(Some(_))) => true,
            };
        };
        // The frame on screen drew the strip live, but the set has gone inert since (the session became unavailable a
        // frame before its card shows): the press was aimed at the shown shell tab, and that tab's target is
        // unavailable now, so it is refused rather than asked or closed, and never falls back to Delete.
        if this.inert {
            return true;
        }
        let Some(index) = this.tabs.iter().position(|tab| tab.id == id) else {
            return true;
        };
        // `confirmed_closed` never holds for the chosen tab on today's paths: the close's settle moves the choice off the
        // tab in the same update that confirms it, `choose` and the close fallbacks skip confirmed-closed tabs, and a
        // saved choice is restored only in the push that first lists this set's tabs, before any of their closes can
        // be confirmed. It stays as a guard against a later path that chooses such a tab, where this press would
        // otherwise ask about, or with confirmations skipped send again, the close of a tab already closed. Delete is
        // not at stake: with a tab chosen this returns true either way.
        if this.confirmed_closed.contains(&id) || closing(&this.key, &id, cx) {
            return true;
        }
        let Some((label, skips)) = shown
            .flatten()
            .and_then(Option::as_ref)
            .filter(|drawn| drawn.id == id && drawn.closable)
            .map(|drawn| (drawn.label.clone(), drawn.skips_questions))
        else {
            return true;
        };
        let Some(anchor) = this.close_anchors.borrow().get(&id).cloned() else {
            // The frame that showed the tab drew its ×, so this is only a guard: with nothing to hang a question from,
            // the next press finds it.
            return true;
        };
        // The scroll handle's bounds are the last drawn frame's, numbered in its layout; the next frame's layout, from
        // the widths that frame measured, can differ for one frame after the strip's width crosses a tier.
        let layout = this.layout();
        this.reveal_close(index, this.drawn_layout.get().unwrap_or(layout), layout);
        ask_to_close(set, &id, &label, skips && !after_exit, &anchor, window, cx);
        true
    }

    /// Close shell tab `id` (its × and, unless skipped, its question), under the tab's own key, so siblings close side by
    /// side. Its terminal goes when the pushed row stops listing it. A successful close remembers the fallback
    /// immediately so that terminal receives carried notices and another close can use the surviving strip.
    /// Only a timely refusal goes from the strip to a window notice ([`Self::remember_refused_close`]).
    /// Past the deadline the helm reports any problem in Notifications, even across a reset (R-W9PAV).
    fn close_tab(&mut self, id: &str, label: &str, cx: &mut Context<Self>) {
        let (Some(operations), Ok(path)) = (
            session::current_operations(cx),
            ApiPath::api(&["sessions", &self.key, "tabs", id]),
        ) else {
            return;
        };
        let command = Command::new(
            Work::TabClose,
            Method::Delete,
            path,
            None,
            "DELETE /api/sessions/[session]/tabs/[tab]",
        );
        let set = cx.weak_entity();
        let closed = id.to_owned();
        let owner = operations.downgrade();
        let attempt = OpKey::tab(&self.key, id);
        // The strip may already have reassigned the number in a frame the user
        // hasn't seen. A later notice needs the name they acted on.
        let label = Some(label.to_owned());
        let title = session::title(&self.key, cx);
        let started = operations.update(cx, |operations, cx| {
            operations.start(
                &OpKey::tab(&self.key, id),
                command,
                cx,
                move |settled, cx| {
                    // A second close can find the tab already gone. In that
                    // case forget even a previous attempt (R-453WA).
                    let gone = matches!(&settled.outcome, Outcome::Refused(r) if r.status == 404);
                    let until =
                        (!gone).then(|| cx.background_executor().now() + REFUSED_CLOSE_KEPT);
                    let _ = owner.update(cx, |ops, cx| ops.remember_tab_close(attempt, until, cx));
                    match &settled.outcome {
                        Outcome::Done(_) => {
                            let _ = set.update(cx, |set, cx| {
                                if set.tabs.iter().any(|tab| tab.id == closed) {
                                    set.confirmed_closed.insert(closed.clone());
                                }
                                if set.chosen.as_deref() == Some(closed.as_str()) {
                                    let fallback = set.previous_surviving_tab(&closed, |_| true);
                                    set.replace_gone_choice(fallback, true, cx);
                                    set.take_carried(cx);
                                    cx.notify();
                                }
                            });
                        }
                        // Not found: the supervisor no longer lists the tab or its session, or the helm no longer knows the
                        // session or its host. Either way the close was refused before it began, so it left no cleanup
                        // unconfirmed, and once the strip has dropped the tab too there is nothing to tell the user.
                        // (After a host is removed the tab may still run there, as everything on a forgotten host does,
                        // R-NJ35R.) This holds for a tab's Close only, not for a 404 to any other request (R-R73TB).
                        Outcome::Refused(refusal) if refusal.status == 404 => {}
                        Outcome::Refused(refusal) if refusal.waiting_for_host() => {}
                        Outcome::Refused(refusal) => {
                            let notice = Notice::TabCloseRefused(Rc::new(RefusedTabClose::new(
                                label,
                                title,
                                close_reason(&refusal.words, refusal.duplicate_identity.as_ref()),
                            )));
                            // A set that is gone shows nothing any more.
                            let shown = set
                                .update(cx, |set, cx| {
                                    set.remember_refused_close(&closed, &notice, cx)
                                })
                                .unwrap_or(false);
                            if !shown {
                                notices::post(notice, cx);
                            }
                        }
                        // Not an answer the route gives.
                        Outcome::Accepted(_) => {}
                    }
                },
            )
        });
        match started {
            // The user is trying again, so the last refusal has done its job. Its line goes too.
            Ok(()) => {
                self.cancel_closed(id, cx);
                self.refused_closes.retain(|refused| refused.tab != id);
            }
            Err(not_started) => tracing::debug!(?not_started, "a tab's close sent nothing"),
        }
    }

    /// Tab `id`'s close was refused. Returns whether the strip shows the reason, on that tab's line; if not, because
    /// the tab has gone or the set is parked, the caller posts `notice` now. A tab still listed may be about to go,
    /// since the helm answers before it refreshes the list, so its notice is kept for [`REFUSED_CLOSE_KEPT`] and posted
    /// if the tab or the set leaves the window by then ([`Self::post_refused_closes`]).
    fn remember_refused_close(
        &mut self,
        id: &str,
        notice: &Notice,
        cx: &mut Context<Self>,
    ) -> bool {
        // With no row for the session, as when its host's cap cuts an old one (R-CTQCG), the strip keeps its tabs.
        let listed = match self.listed_tabs(cx) {
            Some(listed) => listed.iter().any(|tab| tab.id == id),
            None => self.tabs.iter().any(|tab| tab.id == id),
        };
        if self.parked || !listed {
            return false;
        }
        let set = cx.weak_entity();
        let tab = id.to_owned();
        let forget = ticker::after(REFUSED_CLOSE_KEPT, cx, move |cx| {
            let _ = set.update(cx, |set, _| {
                set.refused_closes.retain(|refused| refused.tab != tab);
            });
        });
        self.refused_closes.push(RefusedClose {
            tab: id.to_owned(),
            notice: notice.clone(),
            _forget: forget,
        });
        true
    }

    /// Post the notices of the remembered refusals whose tab `gone` says has left the window.
    fn post_refused_closes(&mut self, gone: impl Fn(&str) -> bool, cx: &mut App) {
        for refused in self
            .refused_closes
            .extract_if(.., |refused| gone(&refused.tab))
        {
            notices::post(refused.notice, cx);
        }
    }

    /// One line per listed tab whose close was refused or is still waiting, in the strip's order.
    /// They stand above the shown terminal, or above the recovery card ([`Self::beside_card`]).
    /// Both need the same weak handle so a press can check the strip and cancel
    /// its pending notice without holding the set open after a session switch.
    fn refusals(&self, set: WeakEntity<Self>, cx: &App) -> Vec<AnyElement> {
        let palette = theme::palette(cx);
        let operations = session::current_operations(cx);
        self.tabs
            .iter()
            .filter_map(|tab| {
                let key = OpKey::tab(&self.key, &tab.id);
                let failure = operations.as_ref()?.read(cx).failure(&key)?.clone();
                let id = close_refusal_id(&tab.id);
                // Use the tab's current label while it is visible. A timeout is still waiting for
                // an answer, so distinguish tabs without calling it a failure (R-0AM7N).
                let ink = crate::session_list::outcome::outcome_ink(failure.tone, false, palette);
                let prefix = if matches!(failure.tone, Tone::ReplyBound(_)) {
                    format!("{}: ", tab.label)
                } else {
                    format!("Problem closing {}: ", tab.label)
                };
                let line = close_reason(&failure.message, failure.duplicate_identity.as_ref())
                    .with_id(SharedString::from(id.clone()))
                    .prepend_text(prefix);
                let text = div()
                    .text_size(theme::metrics::TEXT_SM)
                    .text_color(theme::color(ink))
                    .child(line);
                // The host card leaves the strip visible but inert. Recheck that at
                // the press too, since the host can go away before the next frame.
                let row = if self.inert {
                    text.pr(px(REFUSAL_PAD.1))
                } else {
                    let owner = set.clone();
                    let tab_id = tab.id.clone();
                    let pending_owner = set.clone();
                    let pending_tab = tab.id.clone();
                    crate::session_list::outcome::tab_outcome(
                        text,
                        key,
                        format!("session-terminal-close-dismiss-{}", tab.id),
                        failure,
                        tab.label.clone(),
                        move |cx, label| {
                            owner.upgrade().is_some_and(|set| {
                                let set = set.read(cx);
                                !set.inert
                                    && !set.parked
                                    && set.tabs.iter().any(|t| t.id == tab_id && t.label == label)
                            })
                        },
                        move |cx| {
                            // The refusal outlives the tab only to give the user a
                            // chance to read it. Dismiss has already done that.
                            let _ = pending_owner.update(cx, |set, _| {
                                set.refused_closes
                                    .retain(|refused| refused.tab != pending_tab);
                            });
                        },
                    )
                };
                Some(
                    row.debug_selector(move || id.clone())
                        .flex_none()
                        .py(px(REFUSAL_PAD.0))
                        .pl(px(REFUSAL_PAD.1))
                        .into_any_element(),
                )
            })
            .collect()
    }
}

/// The strip and banner name the tab at different times but must show the same reason.
/// Both embed these parts in a sentence with its own label and element id.
fn close_reason(
    words: &HostText,
    duplicate: Option<&farhelm_proto::ui_channel::DuplicateIdentityRefusal>,
) -> HostSentence {
    match duplicate {
        Some(dup) => crate::host_text::duplicate_identity_sentence("close-reason", dup),
        None => HostSentence::new("close-reason").host(words),
    }
}

impl TerminalSet {
    /// What goes under the strip while the recovery card is shown in the main tab's place (R-S4T8H): the refused
    /// closes' lines, then `card` in the rest. The session pane draws this instead of the set, since the card is its
    /// own.
    ///
    /// The card's box is the one a terminal would have, so it is measured for the shell tabs as a shown terminal's
    /// pane is ([`Self::measured`]). Nothing else gives them a size here, and a tab without one stays unattached until
    /// the user chooses it: the tab shortcuts skip it, and its shell keeps the size it had before a window resize.
    pub(crate) fn beside_card(set: &Entity<Self>, card: AnyElement, cx: &App) -> AnyElement {
        let refusals = set.read(cx).refusals(set.downgrade(), cx);
        let measure = Self::measure_hidden(set.downgrade());
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(refusals)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(card)
                    .child(measure),
            )
            .into_any_element()
    }

    /// Supply the first size even when no terminal is drawn. Otherwise a shell
    /// waiting behind its own placeholder could never start its first attachment.
    fn measure_hidden(set: WeakEntity<Self>) -> impl IntoElement {
        // Handed over after the frame, as a terminal's own measurement is: a notify during paint would be lost.
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let scale = window.scale_factor();
                window.defer(cx, move |_, cx| {
                    let _ = set.update(cx, |set, cx| set.measured(None, bounds, scale, cx));
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

impl Render for TerminalSet {
    /// The refused closes' lines ([`Self::refusals`]), then the placeholder or terminal. Even the
    /// not-attached notice must supply a size for a new shell that is waiting out of sight.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        // Like a live terminal, forget an unfinished accent or marked range on
        // losing focus. Committed input and outstanding pastes still belong here.
        if let Some(opening) = &mut self.opening
            && (!opening.focus.is_focused(window) || !ticker::is_active(window, cx))
        {
            opening.input.composition = Default::default();
        }
        let shown = if let Some(opening) = &self.opening {
            self.render_opening(opening, window, cx)
                .relative()
                .child(Self::measure_hidden(cx.weak_entity()))
        } else {
            match (self.chosen.is_none(), self.shown()) {
                (true, _) => div().flex_1().min_h_0().child(self.main.element()),
                (false, Some(terminal)) => div().flex_1().min_h_0().child(terminal.clone()),
                (false, None) => {
                    let text =
                        SharedString::from(not_attached_text(&self.tabs, self.chosen.as_deref()));
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(Self::measure_hidden(cx.weak_entity()))
                        .child(
                            div()
                                .id(NOT_ATTACHED_ID)
                                .debug_selector(|| NOT_ATTACHED_ID.into())
                                .role(Role::Label)
                                .aria_label(text.clone())
                                .p(px(NOT_ATTACHED_PAD))
                                .text_size(px(NOT_ATTACHED_TEXT_SIZE))
                                .text_color(theme::color(palette.fg_dim))
                                .child(text),
                        )
                }
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .children(self.refusals(cx.weak_entity(), cx))
            .child(shown)
    }
}

// ---- The all-tabs list ----------------------------------------------------------------------------------------------

/// The all-tabs list's width: room for a tab's name, the tick before it and the × after it.
const ALL_TABS_MENU_WIDTH: f32 = 240.;

/// The all-tabs list below the strip's all-tabs button ([`TerminalSet::toggle_all_tabs`]): a row for the main terminal,
/// then one per shell tab in the strip's order, the shown one ticked ([`MenuItem::choice`]), and beside each shell
/// tab's row a × of its own. The × is the row's sibling, not inside its button: a control inside a control is what the
/// strip's tabs avoid too, and the tunnel list lays its rows out the same way. Up and Down walk the rows and their ×s
/// (the menu context of [`layers::panel`]). Home and End go to the first and last tab rows (R-D7J94). End skips
/// the trailing × so End then Enter switches tabs even when a close would go through without asking.
/// A list longer than the window scrolls, with the shown tab's row scrolled into view as it opens.
///
/// To assistive technology it is a group of buttons, not a menu, as the tunnel list is: a menu could not hold the ×
/// buttons. So each row is a button that reports itself pressed when its tab is the one shown, as the strip's tabs do
/// ([`MenuItem::reported_pressed`]); the selected state a select's option reports is not announced on a button, which
/// would leave the tick unspoken.
///
/// Choosing a row closes the list, which returns focus where it was before the list opened (the all-tabs button, if it
/// held focus then), and then shows that tab as a press on
/// its tab would, so the strip scrolls it into view ([`TerminalSet::choose`]). A × closes the list first and then asks
/// whether to close the tab as the strip's × does ([`ask_to_close`]), hung under the all-tabs button, since the row it
/// was pressed on is gone with the list and the tab itself may be scrolled out of view. It reads the set as it draws, so
/// a tab opened or closed meanwhile appears or goes, and a tab whose close is in flight shows its × busy.
pub(crate) struct AllTabsMenu {
    set: WeakEntity<TerminalSet>,
    /// The all-tabs button's anchor, which a close question asked from a row hangs from.
    toggle: Anchor,
    /// The main terminal's row's focus handle.
    agent: FocusHandle,
    /// Each shell tab's row's focus handle and its ×'s, by tab id; a tab listed while the list is open gets them as
    /// the list draws.
    rows: HashMap<String, (FocusHandle, FocusHandle)>,
    /// The list's vertical scroll, through which the focus coordinator brings a row the keyboard reaches into view.
    scroll: ScrollHandle,
    /// The row to scroll into view at the list's first draw (the shown tab's, where focus starts), taken by that draw.
    reveal: Option<usize>,
    /// The list's layer, so a row can close it.
    layer: Option<LayerId>,
}

impl AllTabsMenu {
    /// The list of `set`'s tabs, below the all-tabs button's `toggle` anchor, with a focus handle for every row.
    fn new(set: &Entity<TerminalSet>, toggle: Anchor, cx: &mut Context<Self>) -> Self {
        let rows = set
            .read(cx)
            .tabs
            .iter()
            .map(|tab| {
                (
                    tab.id.clone(),
                    (
                        cx.focus_handle().tab_stop(true),
                        cx.focus_handle().tab_stop(true),
                    ),
                )
            })
            .collect();
        let this = set.read(cx);
        let reveal = match this.strip_choice() {
            None => Some(0),
            Some(id) => this.tabs.iter().position(|tab| tab.id == id).map(|n| n + 1),
        };
        AllTabsMenu {
            set: set.downgrade(),
            toggle,
            agent: cx.focus_handle().tab_stop(true),
            rows,
            scroll: ScrollHandle::new(),
            reveal,
            layer: None,
        }
    }

    /// Where focus starts: the shown tab's row, or the main terminal's.
    fn start(&self, set: &TerminalSet) -> FocusHandle {
        set.strip_choice()
            .and_then(|id| self.rows.get(id))
            .map_or_else(|| self.agent.clone(), |(row, _)| row.clone())
    }

    /// Close the list if it is still open, which returns focus where it was before the list opened, and hand back the
    /// set: what every
    /// row does before it acts.
    fn close(
        menu: &WeakEntity<AllTabsMenu>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<(Entity<TerminalSet>, Anchor)> {
        let menu = menu.upgrade()?;
        let (set, toggle, layer) = {
            let menu = menu.read(cx);
            (menu.set.upgrade(), menu.toggle.clone(), menu.layer)
        };
        if let Some(layer) = layer {
            layers::close(layer, window, cx);
        }
        let set = set?;
        set.update(cx, |set, cx| {
            set.all_tabs = None;
            cx.notify();
        });
        Some((set, toggle))
    }

    /// A row was chosen: close the list, then show tab `id` (`None` for the main terminal) and focus its terminal, with
    /// a mark taken after the close, so the list's own focus return does not count as the user having moved on.
    fn choose(
        menu: &WeakEntity<AllTabsMenu>,
        id: Option<String>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((set, _)) = AllTabsMenu::close(menu, window, cx) else {
            return;
        };
        let mark = Mark::take(cx);
        set.update(cx, |set, cx| set.choose(id, &mark, window, cx));
    }

    /// A row's × was pressed for tab `id`, named `label` in the list: close the list, then ask (or close, when
    /// confirmations were skipped as the list drew it, `skips`) under the all-tabs button, which is still drawn while
    /// the tabs overflow; or in the middle of the window, if the button went with the list ([`ask_to_close`]).
    fn close_tab(
        menu: &WeakEntity<AllTabsMenu>,
        id: &str,
        label: &str,
        skips: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some((set, toggle)) = AllTabsMenu::close(menu, window, cx) else {
            return;
        };
        ask_to_close(&set, id, label, skips, &toggle, window, cx);
    }
}

impl Render for AllTabsMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = layers::panel(cx)
            .id(ALL_TABS_MENU_ID)
            .debug_selector(|| ALL_TABS_MENU_ID.into())
            .role(Role::Group)
            .aria_label("All terminal tabs")
            .w(px(ALL_TABS_MENU_WIDTH).min(window.viewport_size().width - px(16.)))
            .max_h(crate::notices_bell::window_cap(window))
            .overflow_y_scroll();
        let Some(set) = self.set.upgrade() else {
            return focus::scroll_region(panel, &self.scroll).into_any_element();
        };
        let menu = cx.weak_entity();
        let (key, chosen, opening, inert, card, tabs) = {
            let set = set.read(cx);
            let tabs: Vec<_> = set
                .tabs
                .iter()
                .map(|tab| (tab.id.clone(), tab.label.clone()))
                .collect();
            (
                set.key.clone(),
                set.strip_choice().map(str::to_owned),
                set.local_tab().map(Opening::words),
                set.inert,
                set.card,
                tabs,
            )
        };
        // Read once per draw, as the strip does: a row's × acts on the value this list was drawn with.
        let skips = skips_questions(cx);
        let (main_label, main_help, _) = main_tab_words(&key, card, cx);
        let agent = {
            let menu = menu.clone();
            MenuItem::choice(
                ALL_TABS_AGENT_ID,
                main_label,
                HoverHelp::tooltip(main_help),
                Role::Button,
                opening.is_none() && chosen.is_none(),
            )
            .reported_pressed()
            .disabled(inert)
            .focus(&self.agent)
            .on_click(move |_, window, cx| AllTabsMenu::choose(&menu, None, window, cx))
            .into_any_element()
        };
        let mut rows = vec![agent];
        let mut last_tab = self.agent.clone();
        for (id, label) in tabs {
            let (row, close) = self
                .rows
                .entry(id.clone())
                .or_insert_with(|| {
                    (
                        cx.focus_handle().tab_stop(true),
                        cx.focus_handle().tab_stop(true),
                    )
                })
                .clone();
            let closing = closing(&key, &id, cx);
            let choose = {
                let (menu, id) = (menu.clone(), id.clone());
                MenuItem::choice(
                    all_tabs_row_id(&id),
                    label.clone(),
                    HoverHelp::tooltip(format!("Switch to {label}")),
                    Role::Button,
                    opening.is_none() && chosen.as_deref() == Some(id.as_str()),
                )
                .reported_pressed()
                .disabled(inert)
                .focus(&row)
                .on_click(move |_, window, cx| {
                    AllTabsMenu::choose(&menu, Some(id.clone()), window, cx)
                })
            };
            last_tab = row;
            let close = {
                let (menu, id, label) = (menu.clone(), id.clone(), label.clone());
                IconButton::new(
                    all_tabs_close_id(&id),
                    Icon::Close,
                    format!("Close {label}"),
                    HoverHelp::tooltip(format!(
                        "Close {label} and stop its shell and running processes"
                    ))
                    .beside_menu(),
                    Role::Button,
                )
                .square(px(ADD_SIDE))
                .discards(set.read(cx).close_discards(&id, skips))
                .focus(&close)
                .disabled(inert)
                .busy(closing)
                .on_click(move |_, window, cx| {
                    AllTabsMenu::close_tab(&menu, &id, &label, skips, window, cx)
                })
            };
            rows.push(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(div().flex_1().min_w_0().child(choose))
                    .child(div().flex_none().mr(px(4.)).child(close))
                    .into_any_element(),
            );
        }
        if let Some((label, help)) = opening {
            rows.push(
                MenuItem::choice(
                    "session-terminal-all-tabs-opening",
                    label,
                    HoverHelp::tooltip(help),
                    Role::Button,
                    true,
                )
                .reported_pressed()
                .disabled(true)
                .into_any_element(),
            );
        }
        // Rows that went with their tabs drop their handles.
        let listed: HashSet<String> = set.read(cx).tabs.iter().map(|tab| tab.id.clone()).collect();
        self.rows.retain(|id, _| listed.contains(id));
        if let Some(row) = self.reveal.take() {
            self.scroll.scroll_to_item(row);
        }
        // Take End before the panel's ordinary handler. Keep the rows as direct children so scroll_to_item
        // above can still address the shown tab by its index.
        let panel = panel.capture_key_down(move |event, window, cx| {
            if event.keystroke.key == "end" && !event.keystroke.modifiers.modified() {
                cx.stop_propagation();
                focus::jump_to_menu_item(&last_tab, window, cx);
            }
        });
        focus::scroll_region(panel.children(rows), &self.scroll).into_any_element()
    }
}
