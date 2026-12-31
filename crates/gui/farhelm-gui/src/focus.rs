//! The focus coordinator: the one owner of keyboard focus, implementing `CONTRACT/keyboard-focus.md`.
//!
//! R-J71VR. Focus used to be decided one bug at a time, mostly in code that ran
//! when something finished later. Here every focus move goes through this module, which holds the one exemption from
//! the bans on GPUI's focus calls (`crates/gui/clippy.toml`); in GPUI a focus move also redraws the whole window and
//! drops pending keystrokes, one more reason for one owner. What it owns:
//!
//! - **"The user moved on."** Fresh keys and clicks advance the count. So does a request to quit that opens the exit
//!   warning ([`note_exit_request`]). Auto-repeat, a lone modifier, scrolling, pointer motion and switching apps leave
//!   it alone. Key presses are counted where GPUI shows
//!   every keystroke before any binding runs (the actions module's keystroke interceptor, which hands each key-down to
//!   [`note_press`] before anything else): a key that a binding handles, Farhelm's own Tab and Escape or GPUI Kit's
//!   editing keys in a text input, never reaches an ordinary key listener, and R-X3YRT counts every key press. A key an
//!   input method takes never becomes a keystroke, so the root counts it instead ([`note_ime_press`]), unless it is a
//!   held repeat. The same interceptor stops a repeat of a key press that closed a layer before any binding sees it,
//!   and it is not counted, although focus has moved since. A press caught after a menu closed itself still counts
//!   as moving on (R-B6QNX).
//!   Any other move of focus while a key is down (a session chosen from its row, a pressed button that goes away, a
//!   shell tab that exits) ends that key's repeats too, with no guard at the move itself: each press records what held
//!   focus as it began, and the interceptor asks [`key_held_from_elsewhere`] (R-TJPYT). Work
//!   that finishes later takes a [`Mark`] when the user starts it and asks [`has_moved_on`] before it moves focus or
//!   opens anything. The layer manager refuses to open a layer for a mark the user has moved on from, which is how
//!   "things the user did not start never open over what they are doing" is kept. The three public moves a feature
//!   makes after the user acted, [`choose_terminal`], [`focus_control`] and [`focus_in_layer`], take the mark of that
//!   action for the same reason. A fourth, [`move_within_control`], needs none and is the component layer's alone: it
//!   carries focus inside the control whose arrow key is being handled (a radio group, for one).
//! - **Home.** When nothing holds focus and no layer that holds focus is open, focus goes home, which R-S0XCJ and the
//!   rules after it define: the selected session's terminal (a directly integrated agent's surface in its session),
//!   Welcome's Start a session in the main pane when there are no sessions (R-R9CNH, including while busy), a
//!   stopped session's card when the selected session has stopped, and the other places R-C6Q1P names. The views that
//!   own those set it: [`set_home`] in general, and [`choose_terminal`] when the user chooses a session (its terminal
//!   becomes home and takes focus). Only when none of them is on screen does focus rest on the window's root view,
//!   which is not a tab stop, so a key press still starts inside Farhelm's key context. "On screen" is literal: a home
//!   the frame on screen does not draw counts as none ([`drawn_home`]), since focus on an undrawn handle takes no keys
//!   at all, and after every frame a window resting on its root goes home once that frame draws it ([`settle_home`]).
//!   When the focused shell tab closes, the terminal set chooses the nearest earlier surviving tab or the main
//!   terminal. The session pane makes that terminal home, so the ordinary home move transfers focus.
//! - **The dialog stack's trap and restore**, together with the layer manager, which records who opened each layer and
//!   what was focused at the time. Tab and Shift+Tab inside a dialog stay there. Closing a layer normally returns focus to
//!   where it was before it opened (R-DK175), or home or a control its opener named instead ([`ReturnTo`]; the button
//!   that opened it gets focus back only if it held focus then, which a macOS click never gives it). A card's dialog
//!   closing over a confirmation or menu follows R-EN4P4 even when the card never held focus. So does a card dialog
//!   or warning when the opener is missing or would put unsaved work one Enter away from loss. When the focused
//!   control disappears inside a dialog or menu, focus moves to the closest remaining control there (by the controls'
//!   last drawn positions), and to the layer itself only when no control is left. A menu traps Tab like a dialog
//!   (R-KR9GC: "Inside a dialog or menu focus stays inside"). A popover that never takes focus (a list floating under
//!   the field the user types in) is not a layer for any of this: it traps nothing and gives nothing back, and while
//!   only such a popover is open, focus moves on the page as if nothing were open ([`layers::focus_layer_open`]). A
//!   popover that takes focus but lets Tab through (R-Z7T07's tunnel list, [`layers::Popover::traps_tab`]) is a layer
//!   for all of it but the trap: Tab walks its controls as if they stood right after its toggle in the page, and on out
//!   of it ([`walk_through`]), and the layer manager closes it once focus has left it.
//!   Inside the topmost layer, the app moves focus to another control of the layer (because of the user's action
//!   there, a result that arrived later, or a question the prompt draws inline in the dialog opening and closing) only
//!   through [`focus_in_layer`], and between the parts of one control through [`move_within_control`].
//!
//!   [`attach`] checks screen-reader focus requests at the window boundary. A later repair would leave time for
//!   an input method to commit text to a covered editor (R-XBPQ5). [`undo_stray_focus`] still handles actual escapes.
//! - **The one move waiting for a frame.** A control the user's action makes appear (the launcher's flags field once
//!   Custom is chosen, for one) is not drawn while the action is handled, so [`focus_in_layer`] keeps a move to it as
//!   the window's one pending move and makes it once a frame has drawn the control inside the layer.
//!   [`LayerTarget::AfterLayout`] uses the same slot when a form changes size and the old bounds would leave the
//!   target clipped. The hook is the
//!   position record every control already draws ([`record_position`] and [`track`]): when the pending target records
//!   itself while a frame is prepared, the coordinator queues the move with `window.defer`, which GPUI runs once that
//!   frame is drawn and on screen, where the layer's containment can be read.
//!   Nothing polls, and area code never schedules a focus move on a frame itself. Any later focus move but the
//!   coordinator's own recovery drops it (another move the app makes, Tab, a click that focuses a control, a layer
//!   opening), and so do a layer that took focus closing with focus returned, and the user moving on since its mark.
//!   Even before the first draw, closing a dialog with focus on its starting control returns focus and drops the move.
//! - **Where recovery goes for one frame.** An action that may remove the control holding focus, in a dialog whose rule
//!   sends focus somewhere other than the closest remaining control, states that from the action with
//!   [`recover_in_layer_to`]: the launcher's template shortcuts send it to the search box (R-RW94D). So does code
//!   applying an update that takes such a control away (a finished build's button, a leftover's Delete). Whether the
//!   control survived is known only once the next frame is drawn, so the coordinator keeps the preference for that one
//!   frame: the root view's element arms it while the frame is prepared and queues its end with `window.defer`
//!   ([`arm_preferred`]), and the recovery GPUI runs in that frame's focus phase, when the frame no longer draws the
//!   focused control, goes to the preferred target if the user has not moved on. The same moves that drop the pending
//!   move drop it, so area code never waits on a frame for this either.
//! - **Which press focuses an element.** [`track`] and its button variant [`track_button`] suppress GPUI's
//!   own focus-on-press (GPUI focuses any tracked element on a press of any mouse button, a move no lint could see)
//!   and apply the coordinator's rule instead: on Linux a click focuses the control it lands on; on macOS it does
//!   not, as in WebKit there; a right or middle press focuses no button or other [`OnPress::Control`] on either. An
//!   element that takes focus when pressed (a terminal, a dialog's empty space) takes it from a press of any mouse
//!   button, as the old terminal did on every mousedown, but only from a press that gave focus to nothing inside it
//!   ([`OnPress::Focus`]), so a click into a dialog's text field stays in the field. A press of any mouse button that
//!   no element took (the page's empty space) sends focus home ([`root`]). `track_focus` itself is banned
//!   outside this module. The macOS half is ported from the old app, which ran in WebKit. On Linux the old desktop app
//!   built against WebKitGTK but was released only for the Mac, so there is no shipped behavior to keep, and a click
//!   follows the platform.
//! - **Which controls Tab reaches** ([`TabReach`]). On macOS, Tab follows the system's Keyboard navigation setting
//!   except for answers to destructive questions, prompt settings (R-QHC43) and walks inside the approval region
//!   (R-HHRNV). With it off, Tab otherwise skips buttons. Option-Tab or turning the setting on reaches every control. Linux has no setting and
//!   Tab reaches every control there. The desktop binary supplies how to read the setting ([`follow_tab_reach`]), and the
//!   coordinator reads it on every Tab and Shift+Tab press, as WebKit follows the setting's change at once: the user
//!   can flip it from the keyboard (Control-F7 by default) without leaving the app. The migration's orchestrator
//!   decided this on 2026-11-13, under the rule that the GPUI app ports the old one rather than redesigning it: the Mac
//!   keeps the old app's behavior, and Linux follows the GTK and Qt convention.
//! - **Whether focus shows as the keyboard's** ([`last_input_was_keyboard`]): the old `:focus-visible`, which the
//!   focus ring and the hover help focus shows follow. A key press sets it and a mouse press clears it; pointer
//!   movement, which clears GPUI's own flag, leaves it alone.
//! - **Scrolling the focused control into view.** When the keyboard (Tab, Shift+Tab, a menu's arrows, Home and End
//!   under R-D7J94) or the app (a layer returning focus, [`focus_control`], [`focus_in_layer`], the recovery when a
//!   focused control vanishes) moves focus onto a control inside a scrolling container, the container scrolls the
//!   least distance that shows the whole control, as a browser's scroll-into-view does. R-W4PPP means little if Tab
//!   reaches a control the user cannot see. A container opts in by drawing through [`scroll_region`]. Every one around
//!   the control scrolls as far as needed, innermost first, and only vertically. A pointer press that focuses a control
//!   does not scroll (browsers do not either, and it would move what the user is clicking), and neither does pointer
//!   hover in a menu; but when the pressed control then goes away, the recovery that moves focus to the closest
//!   remaining one scrolls that one into view, as any recovery does. Virtualized lists keep their own reveal: their
//!   rows are not all drawn, so a row Tab has not reached may have no position to scroll to. A region whose content
//!   holds nothing focusable has nothing for this to reveal; it gets a stop of its own from the component layer
//!   (`components::ScrollBox`, `components::DialogFrame::scroll_stop`), which a region can tell whether it needs
//!   ([`ScrollRegion::report`]).
//!
//!   The same [`scroll_region`] also follows edits in a focused text field. A growing box can be taller than the
//!   region, so an edit reveals just the typing line (R-D4YBF).
//!
//!   A control focused before it is first drawn (a layer's start, or a control [`focus_control`] focuses in the same
//!   update that shows it) has no position yet and is not scrolled to, and [`move_within_control`] scrolls nothing. A
//!   move to another control of the open dialog goes through [`focus_in_layer`], which moves and scrolls only once a
//!   frame has drawn the control, whether a result arrives later or the user's action there shows the control: the
//!   launcher's Custom choice, for one, moves focus into the flags field it shows (R-17G3N). Nothing here scrolls to a
//!   layer's start below the fold (the select's list does it for itself, asking [`reveal_control`] for its start after
//!   its first frame); R-SD38R's archive global confirmation, whose actions are brought into view when it opens, will
//!   need it.
//!
//! NOTE: Agent approval cards (the layer manager's approval region, [`layers::install_approval_region`]) are the one
//! place outside the topmost layer that keeps Tab in where focus may be while one is open
//! ([`layers::focus_allowed_on`], which [`invariant_violation`] and [`undo_stray_focus`] ask). A dialog closing behind
//! a card leaves focus on it. See [`walk`] for Tab's boundary (R-EN4P4), [`recover_lost_focus`] for moving on to
//! another card (R-613A0), and [`return_from_card`] for the return shared with Escape (R-P1QYF).

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Bounds, Context, Div, Element, ElementId,
    Entity, FocusHandle, Global, GlobalElementId, InspectorElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Pixels, ScrollHandle, StatefulInteractiveElement, Styled, Subscription, WeakEntity,
    WeakFocusHandle, Window, WindowId, canvas, px,
};

use crate::actions::{
    self, Dismiss, FocusNext, FocusNextControl, FocusPrevious, FocusPreviousControl,
};
use crate::bootstrap::{installed, installed_mut};
use crate::layers;

/// Whether a click focuses the control it lands on, on this platform. WebKit on macOS does not focus a button on click,
/// and the old app behaved accordingly there; on Linux, where the old app was never released and the new one follows
/// its platform, a click does.
pub const CLICK_FOCUSES_CONTROLS: bool = !cfg!(target_os = "macos");

/// Which controls a plain Tab reaches. Option-Tab always reaches every control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabReach {
    /// Every focusable control, buttons included: Linux, and macOS with the system's Keyboard navigation setting on.
    EveryControl,
    /// With Keyboard navigation off (the macOS default), Tab skips buttons except for
    /// answers to destructive questions, prompt settings (R-QHC43) and walks within the approval region (R-HHRNV).
    TextFieldsAndPopups,
}

/// Where the coordinator asks which controls Tab reaches. The desktop binary supplies it, because reading a platform
/// setting needs platform code the GUI crates do not carry.
pub type TabReachSource = Rc<dyn Fn() -> TabReach>;

/// The platform rules the coordinator applies, kept as app state so a test can apply another platform's rule: the Mac
/// rules would otherwise be untestable on Linux, where the suite runs most.
struct Rules {
    click_focuses_controls: bool,
    /// Asked on every Tab and Shift+Tab press; without one, Tab reaches every control.
    tab_reach_source: Option<TabReachSource>,
}

impl Global for Rules {}

/// Apply the click rule of the platform that does `focuses` (a test seam: the suite runs on Linux, and the macOS rule
/// needs a test too). Requires [`install`]: a test that forgot it fails here rather than silently keeping the default.
#[cfg(test)]
pub(crate) fn set_click_focuses_controls(focuses: bool, cx: &mut App) {
    cx.global_mut::<Rules>().click_focuses_controls = focuses;
}

/// The platform's click policy, including the test harness's choice of Mac or Linux behavior.
pub(crate) fn click_focuses_controls(cx: &App) -> bool {
    installed::<Rules>(cx).map_or(CLICK_FOCUSES_CONTROLS, |rules| rules.click_focuses_controls)
}

/// Follow `source` for which controls Tab reaches: it is asked on every Tab and Shift+Tab press, so a change to the
/// setting applies to the next press. The bootstrap calls this with what the host supplies, after [`install`], which
/// it requires.
pub fn follow_tab_reach(source: TabReachSource, cx: &mut App) {
    if let Some(rules) = installed_mut::<Rules>(cx) {
        rules.tab_reach_source = Some(source);
    }
}

/// Which controls a plain Tab reaches right now: the source's answer, or every control without one.
fn tab_reach(cx: &App) -> TabReach {
    installed::<Rules>(cx)
        .and_then(|rules| rules.tab_reach_source.as_ref())
        .map_or(TabReach::EveryControl, |source| source())
}

/// This platform's click rule, and Tab reaching every control until a host supplies the setting to follow.
fn default_rules() -> Rules {
    Rules {
        click_focuses_controls: CLICK_FOCUSES_CONTROLS,
        tab_reach_source: None,
    }
}

// ---- "The user moved on" ---------------------------------------------------------------------------------------------

/// The app-wide input count, the recent presses used to guard layer handoffs, whether the latest key is held, and when
/// the click being completed began.
#[derive(Default)]
struct MovedOn {
    /// Goes up with each fresh key press, key an input method took and click ([`has_moved_on`]), and with each request
    /// to quit that opens the exit warning ([`note_exit_request`]).
    count: u64,
    /// The last fresh key press that got past the closing guard and when it arrived, until a click. [`Closing`]
    /// keeps it past the key's own handling because a close can run later in the same update, from an event the
    /// key made a control emit (a text field's Enter reporting Submitted).
    last_press: Option<(KeyDownEvent, Instant)>,
    /// One guard across a handoff, whether a key caused it or a menu closed itself (R-B6QNX).
    closing: Option<Closing>,
    /// Whether the latest key-down is a held repeat, until a click ([`key_held`], R-7H6BW). Set for every key-down,
    /// before anything can return early, so no key-down leaves another's flag behind. Separate from [`Closing`], which
    /// guards a focus handoff, while this answers handlers that act on a key in place.
    held: bool,
    /// Up and Down share actions with Option-Tab. Only the arrows make an explicit menu choice
    /// for Enter (R-P2EH0), including held repeats that never replace `last_press`.
    menu_arrow: bool,
    /// What held focus as the latest press began, a fresh key's, a click's or a key's that an input method took, for
    /// [`focus_as_the_press_began`] and [`key_held_from_elsewhere`]. `None` when nothing held focus then. Weak, so a
    /// record nobody asks about keeps no control alive.
    press_began: Option<WeakFocusHandle>,
    /// The count the latest press of the primary mouse button made, for [`press_began_after`]. Only that button's,
    /// since it alone clicks a control, and another button can go down and up while it is held.
    primary_press: u64,
    /// The input count at the first press of the current mouse sequence.
    /// Later clicks and intervening keys still advance the ordinary count.
    click_sequence: u64,
    /// A pointer dismissal can uncover a different control anywhere in the window. The
    /// dismissed button itself is gone by the time the next press of the sequence arrives.
    absorb_clicks: bool,
    /// Whether a mouse button came up since the latest press of any kind. A click runs on a release, and other input may
    /// have come since its button went down, so the count alone can't say when the click began. Any button's release,
    /// because GPUI completes a held primary press on the first one that comes up.
    releasing: bool,
}

impl Global for MovedOn {}

/// The inclusive interval for fresh presses under R-B6QNX. Held repeats have no deadline.
const CLOSING_REPEAT: Duration = Duration::from_millis(500);

/// R-B6QNX has two different starting points. A key that closes a layer or cancels dictation starts the interval
/// when it goes down. A menu can disappear long after the last press, or without one, so its close starts the clock.
/// A swallowed tap never resets either deadline unless it cancels a new hold.
///
/// These handoffs keep only held repeats:
///
/// - A close that leaves a layer holding focus open, such as Escape closing a dialog over another: focus goes back to
///   a control the user is still working in, and the next tap of Escape is a fresh press. This is what
///   keeps Escape pressed twice in quick succession backing out of two layers, while a held Escape closes one layer and
///   then reaches nothing, not every layer below and the terminal's program after them. The old app's window covered
///   only the case where focus fell to the page.
/// - A close after which a layer opens ([`enter_layer`]), such as a menu item opening its question: the new layer starts
///   where the next press is meant to go.
/// - Escape closing a layer that takes no focus, such as a list under a launcher field: focus never left the control
///   below, where a new Escape is meant. One that counts as a menu gets the full guard ([`layers::Dismissal`]).
/// - A key that ends an armed launch sequence (R-22S0V). No layer closes, since the sequence never takes focus, so the
///   sequence's own handler arms this. The user may let go of the prefix's Cmd or Ctrl before its letter, which is why a
///   held repeat is matched by its key alone.
/// - Tab or Shift+Tab out of a session header's caret menu ([`layers::close_on_tab`]), which closes the menu and
///   returns focus where it was before the menu opened: the key is navigation that happens to close the menu, and
///   R-TB8SP's caret rule means a second Tab to go on from there to the next control.
/// - Escape that cancels a drag or a Shift sweep in the session list. No layer closes here either; the gesture's own
///   handler arms this, so the rest of the hold does not clear the marked sessions (R-7PYY6, R-AE8SZ).
///
/// Any other fresh key press, a click or input-method text ends it.
enum Closing {
    Key {
        /// Includes the native key, so a held repeat still matches after the user releases a modifier.
        press: KeyDownEvent,
        /// Executor time when the key went down, even if the close ran later.
        at: Instant,
        /// Whether a fresh Escape within the interval counts as a repeat too.
        fresh_presses: bool,
        /// A user can let go of the dictation modifier between Escape taps.
        voice_escape: bool,
    },
    AutoClosed {
        /// Executor time when the menu closed, independent of the last press.
        at: Instant,
        /// Initially the key held across the close, including walking keys R-TJPYT lets through. A fresh press
        /// swallowed here replaces it, since that press began at the new focus and R-TJPYT cannot catch its repeats.
        caught: Option<KeyDownEvent>,
    },
}

impl Closing {
    /// Ignore the text a key would type. A held repeat is the closing press going on whatever its modifiers are now: a
    /// Mac reports the ones held at that moment, so a Cmd let go before its letter would turn the rest of the hold into a
    /// plain letter. On a layout that switches while Cmd is down (Dvorak - QWERTY Command) that letter even has another
    /// name, so the physical key decides ([`crate::actions::same_key`]). A fresh press must be the same chord, or it is a
    /// new gesture, except that releasing the dictation modifier can turn the second Escape into plain Escape.
    fn repeated_by(&self, down: &KeyDownEvent, now: Instant) -> bool {
        let press = match self {
            Self::Key { press, .. }
            | Self::AutoClosed {
                caught: Some(press),
                ..
            } => press,
            Self::AutoClosed { caught: None, .. } => return false,
        };
        if down.is_held {
            return crate::actions::same_key(press, down.native_key.as_ref(), &down.keystroke);
        }
        let Self::Key {
            at,
            fresh_presses: true,
            voice_escape,
            ..
        } = self
        else {
            return false;
        };
        let (first, second) = (&press.keystroke, &down.keystroke);
        let same_chord = first.key == second.key
            && (first.modifiers == second.modifiers
                || *voice_escape && !second.modifiers.modified());
        same_chord && now.saturating_duration_since(*at) <= CLOSING_REPEAT
    }
}

/// Remember the key press that closed a layer just now, if a key press did: the last fresh press since the last
/// click. The layer manager's close calls this through [`return_to`], once per layer that held focus and returned it,
/// after the closed layers have left the stack, so [`layers::focus_layer_open`] says whether a layer holding focus is
/// still open. `held_only` is whether the closer asked to swallow only the press's held repeats (Tab out of a caret
/// menu). R-B6QNX's self-closing menus bypass this key-based timing in [`return_to`].
/// Cancelling dictation with Escape arms this same guard, since another tap
/// would otherwise reach the agent just as it would after a dialog closed. A key that ends an armed launch sequence
/// arms it from the sequence's handler, with `held_only` set (R-22S0V), as does Escape cancelling a drag or a Shift
/// sweep in the session list (R-7PYY6). The layer manager calls this directly for a dismissed layer that takes no
/// focus. Escape leaving an approval card uses the same guard (R-P1QYF).
///
/// The press is the last one, not one known to be in flight: GPUI has no hook at the end of a key's handling, and a
/// close the key causes may run later in the same update (an event a control emits). Outside R-7W585, a layer closing
/// on its own after a key press (a reply, its subject going) is therefore taken as closed by that press. This is
/// harmless because the interval starts at the press. An old press swallows only a key still held from it, meant for
/// the layer that went. A press is recorded before anything acts on it ([`note_press`]), so a layer the key capture's
/// handler closes, inside the interceptor, is taken as closed by it, not by the press before.
pub(crate) fn note_closing(held_only: bool, window: &Window, cx: &mut App) {
    let fresh_presses = !held_only && !layers::focus_layer_open(window, cx);
    if let Some(moved) = installed_mut::<MovedOn>(cx)
        && let Some((press, at)) = moved.last_press.clone()
    {
        let fresh_presses = fresh_presses && press.keystroke.key == "escape";
        moved.closing = Some(Closing::Key {
            press,
            at,
            fresh_presses,
            voice_escape: false,
        });
    }
}

/// Guard from the Escape that actually cancelled a modifier hold. Even
/// a held repeat or a tap swallowed by a previous guard can do that.
/// Neither updates `last_press`, which may refer to another key entirely.
pub(crate) fn note_voice_escape(down: &KeyDownEvent, at: Instant, cx: &mut App) {
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        moved.closing = Some(Closing::Key {
            press: down.clone(),
            at,
            fresh_presses: true,
            voice_escape: true,
        });
    }
}

/// A point in the user's input, taken when they start something that may finish later.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark(u64);

impl Mark {
    /// The user's input as of now. Take it when the user starts the work, not when the work finishes: a mark taken late
    /// says the user has not moved on, which is exactly the lie the rule exists to prevent.
    pub fn take(cx: &App) -> Self {
        Mark(installed::<MovedOn>(cx).map_or(0, |moved| moved.count))
    }

    /// Identifies the current series of clicks, even for a tab that was
    /// hidden when it began. Compare for equality only. A keyboard tab
    /// switch needn't break a double-click, but a new pointer press does.
    pub(crate) fn click_sequence(cx: &App) -> Self {
        Mark(installed::<MovedOn>(cx).map_or(0, |moved| moved.click_sequence))
    }

    /// The input mark used by the window-start exceptions. Welcome and the first announcement batch take it when
    /// they first see the UI session. SSH sign-in takes it when the window is made, before the initial snapshot can
    /// arrive. A key or click after the mark prevents an automatic open.
    ///
    /// Like [`Mark::take`], this captures the current input count. Its name makes the exceptions easy to find.
    pub fn at_ui_session_start(cx: &App) -> Self {
        Self::take(cx)
    }
}

/// Whether the user pressed a key, typed through an input method, clicked inside Farhelm or asked to quit and got the
/// exit warning since `mark` was taken. Once they have, a result may not move focus, open anything or switch sessions; it
/// shows up where it belongs instead.
pub fn has_moved_on(mark: &Mark, cx: &App) -> bool {
    Mark::take(cx) != *mark
}

/// Recheck a pending request even when the input that cancelled it didn't change the view.
/// Input bookkeeping can change without a new press, so check [`has_moved_on`] in the callback.
pub(crate) fn observe_input<V: 'static>(
    cx: &mut Context<V>,
    changed: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<MovedOn>(changed)
}

/// Whether the press being handled now began after `mark` was taken. For a control that must ignore a press aimed at
/// what it showed before: take the mark when the frame with the current words or value is on screen, and ask here
/// from the control's own handler.
///
/// It differs from [`has_moved_on`] only while a click is handled. A click runs when the button comes up, and the user
/// may have pressed a key between the two halves. That key is newer than `mark`, but the click still began before it,
/// so a release is judged by when the primary button went down. A key acts as it goes down, and GPUI sends a screen
/// reader's press as a whole mouse click, so both count as beginning when they arrive.
///
/// Means nothing outside the handling of a press. True in an app without a coordinator, where nothing counts presses.
pub(crate) fn press_began_after(mark: &Mark, cx: &App) -> bool {
    let Some(moved) = installed::<MovedOn>(cx) else {
        return true;
    };
    let began = if moved.releasing {
        moved.primary_press
    } else {
        moved.count
    };
    began > mark.0
}

/// Whether the press being handled is the user's first input since `mark` was taken. For a handler that must know that
/// nothing else was pressed between a change on screen and the key it is handling. [`has_moved_on`] can't tell it: a
/// key-down is counted before its handler runs ([`note_press`]), so the key itself already counts as moving on.
///
/// Also true when no input was counted at all, as when a menu bar item runs the action with no key-down.
pub(crate) fn is_first_input_since(mark: &Mark, cx: &App) -> bool {
    Mark::take(cx).0.saturating_sub(mark.0) <= 1
}

/// Whether the interceptor should pass a key through or swallow it, and why.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum PressGuard {
    Pass,
    Repeat,
    /// Only a fresh press caught after a menu disappears needs the extra report under R-0Y33Y.
    AutoClosed,
    /// The key raced an attempted move behind a layer before the next frame settled.
    RejectedFocus,
}

/// Record a key-down for "the user moved on" and as the keyboard in use ([`last_input_was_keyboard`]), and say whether
/// it is swallowed by [`Closing`] or a focus refusal ([`allow_external_focus`]). Return the event time even
/// for a swallowed or held key so [`note_voice_escape`] can time a cancellation. Every key-down marks the keyboard
/// in use. Each fresh press other than a repeated closing key advances the count. A lone modifier arrives without
/// a key-down.
///
/// The actions module's keystroke interceptor, which sees every key before GPUI matches a binding, calls this before
/// it does anything else with the key (hands it to the key capture, queues a physical-key row's action), and stops a
/// swallowed key itself once the key capture has had it. Recording first is what lets a layer the key capture's
/// handler closes, which it does inside the interceptor, be taken as closed by this press. It is also why a fresh press
/// can record what holds focus here: nothing the key does has moved focus yet.
pub(crate) fn note_press(
    down: &KeyDownEvent,
    into_session: bool,
    window: &mut Window,
    cx: &mut App,
) -> (PressGuard, Instant) {
    note_input(true, window, cx);
    let rejected = state(window, cx)
        .and_then(|state| state.read(cx).retained_focus.take())
        .is_some_and(|generation| generation == window.focus_generation());
    let now = cx.background_executor().now();
    let focused = window.focused(cx);
    let Some(moved) = installed_mut::<MovedOn>(cx) else {
        return (PressGuard::Pass, now);
    };
    // Recorded before the closing guard and before anything else can return early, so a swallowed repeat counts as
    // held too and no key-down leaves another's flag behind.
    moved.held = down.is_held;
    moved.menu_arrow = !down.keystroke.modifiers.modified()
        && matches!(down.keystroke.key.as_str(), "up" | "down");
    moved.releasing = false;
    if moved
        .closing
        .as_ref()
        .is_some_and(|closing| closing.repeated_by(down, now))
    {
        return (PressGuard::Repeat, now);
    }
    if down.is_held {
        return (
            if rejected {
                PressGuard::RejectedFocus
            } else {
                PressGuard::Pass
            },
            now,
        );
    }
    if let Some(Closing::AutoClosed { at, caught }) = &mut moved.closing
        && into_session
        && !down.keystroke.modifiers.modified()
        && matches!(down.keystroke.key.as_str(), "escape" | "enter")
        && now.saturating_duration_since(*at) <= CLOSING_REPEAT
    {
        // This is new input (R-X3YRT). A launch finishing now must leave the user where they are.
        moved.count += 1;
        *caught = Some(down.clone());
        return (PressGuard::AutoClosed, now);
    }
    // Any other fresh press ends the closing press's repeats, as in the old app ("any unrelated press retires the
    // submit gesture"), and becomes the press a layer closing now was closed by.
    moved.closing = None;
    moved.last_press = Some((down.clone(), now));
    moved.count += 1;
    moved.press_began = focused.map(|handle| handle.downgrade());
    if rejected {
        // Focus never moved, so key_held_from_elsewhere cannot recognize the repeats.
        // Use only the held-key part of the closing guard, leaving every fresh press alone.
        note_closing(true, window, cx);
        return (PressGuard::RejectedFocus, now);
    }
    (PressGuard::Pass, now)
}

/// The platform can deliver a close or menu command without the key or click that caused it.
/// Count the request before opening the exit warning so an earlier launch can't take focus
/// from Cancel or change the selected session. Leave actual key and pointer state alone.
pub(crate) fn note_exit_request(cx: &mut App) {
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        moved.count += 1;
    }
}

/// A click that removed a session outcome can expose another row or a card action (R-6V6DF).
/// Catch later presses at the root, where the start of the next independent sequence is seen too.
pub(crate) fn absorb_remaining_clicks(cx: &mut App) {
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        moved.absorb_clicks = true;
    }
}

/// Page capture listeners run before the root's window listener can stop propagation.
/// They can already see the terminal or chat a dismissal uncovered. Check the event's
/// count too, since on a fresh press [`note_click`] hasn't cleared the flag yet.
pub(crate) fn absorbs_click(event: &MouseDownEvent, cx: &App) -> bool {
    event.click_count > 1 && installed::<MovedOn>(cx).is_some_and(|moved| moved.absorb_clicks)
}

/// Every click advances the count and retires the keyboard handoff guard. `focused` is what held focus as the press
/// began, before any element handled it, kept for [`focus_as_the_press_began`].
fn note_click(event: &MouseDownEvent, focused: Option<FocusHandle>, cx: &mut App) {
    let Some(moved) = installed_mut::<MovedOn>(cx) else {
        return;
    };
    moved.count += 1;
    moved.releasing = false;
    if event.click_count <= 1 {
        moved.click_sequence = moved.count;
        moved.absorb_clicks = false;
    }
    if event.button == MouseButton::Left {
        moved.primary_press = moved.count;
    }
    moved.press_began = focused.map(|handle| handle.downgrade());
    // A layer the click closes has no closing key to guard.
    moved.last_press = None;
    moved.closing = None;
    moved.held = false;
    moved.menu_arrow = false;
}

/// An input method took a key, so it never reaches [`note_press`]. Unless it is a held repeat (`held`), it advances the
/// count: someone writing through an input method has moved on like anyone else who types (R-8E0C9).
///
/// Record that it was pressed where focus is, or the record would still name wherever an earlier key was pressed.
/// Backspace held through the end of a composition starts in the input method and goes on as ordinary repeats, which
/// [`key_held_from_elsewhere`] would then swallow. Like any other key it also ends the repeats of a press that closed a
/// layer ([`Closing`]). Both hold for a held repeat too, since a repeat the input method takes has typed already.
///
/// On Wayland this stands for text, not a key, and `held` is always false (R-X3YRT).
fn note_ime_press(held: bool, window: &Window, cx: &mut App) {
    let focused = window.focused(cx);
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        if !held {
            moved.count += 1;
        }
        moved.releasing = false;
        moved.closing = None;
        moved.press_began = focused.map(|handle| handle.downgrade());
    }
}

/// A mouse button came up, noted before any control handles the click this completes ([`press_began_after`]). A release
/// is no new input: it neither advances the count nor ends the keyboard handoff guard.
fn note_release(cx: &mut App) {
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        moved.releasing = true;
    }
}

/// What held focus as the user's latest press began, a click, a fresh key press or a key that an input method took:
/// `None` when nothing held focus then, or when it has gone since.
///
/// For a question asked by a click whose press moved focus without giving it to any control, when "where it was before
/// the question opened" is to mean before the click: on macOS a press on a button focuses nothing, so a dialog that
/// takes focus on a press it does not keep ([`OnPress::Focus`], the dialogs R-K8WN2 does not list) takes it from the
/// control in use. Checkout Trash's "Delete all" questions (R-SD38R) use this when the dialog itself holds
/// focus. The release that completes the click adds no input, so the answer holds through the click's own
/// handler. A key press on the dialog instead records the dialog itself.
pub(crate) fn focus_as_the_press_began(cx: &App) -> Option<FocusHandle> {
    let moved = installed::<MovedOn>(cx)?;
    moved.press_began.as_ref()?.upgrade()
}

/// Whether the key being handled now is an auto-repeat of a held key rather than a fresh press (R-7H6BW). For a handler
/// that must act once per press but runs from an action GPUI dispatches on every repeat and that carries no event of
/// its own: a key binding's action runs before any key listener could read `is_held` (R-RP3S2, "Bindings beat
/// listeners"). Kit's text-field Escape in the agent composer (R-DBDAA), the composer's arrows on a waiting request's
/// options (R-K1HWE) and Kit's Cut in a launcher field on a Mac (R-V68XJ) ask here. The keystroke interceptor records
/// each key-down here ([`note_press`]) before any binding runs, keys the key capture consumes and repeats the closing
/// guard swallows included, so inside a binding's action the answer is the key that dispatched it.
///
/// It is the latest key-down's, until a click: the interceptor never sees a key's release, so an action dispatched with
/// no key behind it (an Edit menu item, say) after a held key was let go, and before any other press or click, reads
/// as held. GPUI's replay of a held-back chord key never reaches the interceptor, so a replayed key's action reads the
/// key-down before it. False when the app state was never installed.
pub(crate) fn key_held(cx: &App) -> bool {
    installed::<MovedOn>(cx).is_some_and(|moved| moved.held)
}

/// Whether the key being handled now is a held repeat of a key that was pressed while something else held focus. A held
/// key counts only where it was first pressed (R-TJPYT): Enter held a little too long on a session's row opens the
/// session, and without this the rest of the hold would go to that session's agent.
///
/// It compares where focus is now with where it was as the latest fresh press began, so it needs no word from whatever
/// moved focus, and covers a pressed control that went away (its handle is gone, or no longer the focused one). Nothing
/// focused both then and now counts as no move. It does not check that the repeat is of the latest key pressed: a key
/// already down when Farhelm became active was pressed somewhere else too. A click answers no: it is a new gesture, and
/// whoever clicks while holding a key gets that key's repeats where they clicked.
///
/// It can only judge what the platform marks as held. A single ASCII character that a Wayland input method commits
/// arrives as a fresh press every time (R-K1HWE), so with one that commits plain letters itself, a held letter can still
/// type after focus has moved. Enter, Backspace and the walking keys never arrive that way.
///
/// This says nothing about which keys may go on after a move. The keystroke interceptor (`actions::intercept`), its one
/// caller, lets the ones that walk through controls do so. Beside it, [`Closing`] still guards what this cannot see:
/// the after-close interval (R-B6QNX), the rest of a press caught there, and a held Tab that closed a menu.
pub(crate) fn key_held_from_elsewhere(window: &Window, cx: &App) -> bool {
    let Some(moved) = installed::<MovedOn>(cx) else {
        return false;
    };
    if !moved.held || moved.last_press.is_none() {
        return false;
    }
    match (&moved.press_began, window.focused(cx)) {
        (Some(began), Some(focused)) => began.upgrade() != Some(focused),
        (None, None) => false,
        _ => true,
    }
}

// ---- Per-window state ------------------------------------------------------------------------------------------------

/// A one-shot wake for the update readout, deferred until the current input dispatch can finish.
type ActivityWaiter = Box<dyn FnOnce(&mut Window, &mut App)>;

/// One window's focus state. Kept per window: multi-window support is a watch-list item, and the one thing it asks of
/// the foundations now is that focus and overlays are not shared between windows.
pub struct WindowFocus {
    home: Option<WeakFocusHandle>,
    /// Repeating a request for the current button leaves the guard armed. Moving away
    /// and back ends it, even when the same button holds focus again (R-2J825).
    retained_focus: Cell<Option<u64>>,
    /// The root view's own handle: it holds focus when nothing else does. GPUI routes a key press from the focused
    /// element up, and with nothing focused it starts at the window's root element, above Farhelm's key context, so
    /// without this Tab and Escape would reach GPUI Kit's bindings instead of Farhelm's.
    root: WeakFocusHandle,
    /// Where each focusable control was last drawn and what kind it is, recorded as frames are prepared: what "the
    /// closest remaining control" is measured against when the focused one disappears, and how Tab knows a button.
    /// Entries for controls no longer drawn stay until pruned; only controls drawn in the current frame are ever chosen.
    controls: Vec<Recorded>,
    /// An editor can remain alive behind a different section. Keep the registration only
    /// while the editor draws it, independently of the target field's lifetime.
    card_fallbacks: Vec<WeakEntity<CardFallback>>,
    /// Only the displayed home can forward a page return to a prompt or question.
    card_home: Option<WeakEntity<CardHome>>,
    /// When to next drop the entries of released controls, so the list stays near the number drawn.
    prune_at: usize,
    /// The focused control and where it was when last drawn, so the closest one to it can take over if it disappears.
    /// Kept with its handle: the position is used only when that control is the one that vanished, never as a stand-in
    /// for some other element that held focus without recording a position.
    last_focused: Option<(WeakFocusHandle, Bounds<Pixels>)>,
    /// What held focus when focus was last seen where the open layers allow it, noted only while one of them keeps Tab
    /// in: what [`undo_stray_focus`] returns focus to. One left from a layer that has closed is harmless, since it is
    /// used only if the layers open then allow it.
    in_layers: Option<WeakFocusHandle>,
    /// Whether the last allowed focus was on a card. By the time GPUI reports the loss the frame no longer
    /// draws the control, so we can't ask which container it was in then.
    on_card: bool,
    /// The last page control, kept through a visit to the cards and layers opened from them. Remember
    /// it on the page because a screen reader can enter the region without going through [`apply`].
    pre_card_focus: Option<WeakFocusHandle>,
    /// Keep the return policy through the first uncovered frame (R-EN4P4). Ordinary recovery could
    /// pick Delete, and even the same button may now delete without asking.
    card_return: Option<CardReturn>,
    /// The [`scroll_region`]s around the element being prepared, innermost last. Filled and emptied within each region's
    /// own prepaint, so it is empty between frames; a control recorded while it is not empty sits in its last entry.
    regions_open: Vec<ScrollHandle>,
    /// How many tab stops [`record`] has seen, ever: a region that reports ([`ScrollRegion::report`]) reads it before
    /// and after preparing its content, and a difference means its content holds a tab stop. Wraps rather than
    /// overflows; only a difference within one prepaint is ever read.
    recorded: u64,
    /// Where a closing layer last returned focus ([`return_to`]), and the user's input as of that return: a press that
    /// closed a menu on its way to a dialog's empty space moved focus to the menu's opener, and [`press_was_taken`]
    /// must not read that move as the press giving focus to a control. Compared by mark, so it speaks for the press (or
    /// key) that made the return: any later input that counts as the user moving on leaves it stale. One that does not
    /// count (a double click's second press) still matches it, and [`press_was_taken`] then falls through to its rule
    /// about a press on the focused control, which decides as it would have without the note.
    returned: Option<(Mark, WeakFocusHandle)>,
    /// Whether the user's latest press in this window was a key rather than a mouse button, which is what
    /// [`last_input_was_keyboard`] answers. Starts false, as GPUI's own flag does.
    keyboard: bool,
    /// The last press in this window, independent of whether it moved focus or counted toward [`Mark`].
    last_activity: Option<Instant>,
    /// One pending update reminder can wait for a press without polling or keeping a ticker handle.
    activity_waiter: Option<ActivityWaiter>,
    /// The menu item the pointer last moved focus onto, until any other move through [`apply`].
    pointer_landing: Option<PointerLanding>,
    /// Only the current selection may authorize a key while its row is out of view.
    menu_choice: Option<MenuChoice>,
    /// The move [`focus_in_layer`] is waiting to make once a frame draws its target ([`Pending`]). One per window: a
    /// newer move replaces it, [`apply`] drops it with every focus move but recovery, and [`return_to`] when a layer
    /// that took focus closes and focus is returned, even from its undrawn starting control.
    pending: Option<Pending>,
    /// Where recovery goes in the next frame instead of the closest remaining control, as [`recover_in_layer_to`] asked
    /// ([`Preferred`]). One per window, as [`Self::pending`] is: a newer call replaces it, [`apply`] drops it with
    /// every focus move but recovery, [`return_to`] when a layer closes, and the end of the frame it speaks for drops
    /// it whether or not recovery ran then ([`arm_preferred`]).
    preferred: Option<Preferred>,
}

/// The pointer's focus move can reach GPUI's key dispatch before the drawn highlight reaches the window.
#[derive(Clone)]
struct PointerLanding {
    control: WeakFocusHandle,
    shown: Rc<Cell<bool>>,
}

/// A [`focus_in_layer`] move waiting for the target's next draw, either its first or the first with
/// fresh bounds. The weak reference lets the target go away while the move is pending.
struct Pending {
    target: WeakFocusHandle,
    /// The mark of the user's action the move answers: still checked when the move is made.
    chosen: Mark,
}

/// A [`recover_in_layer_to`] preference: should the control holding focus vanish in the next frame, recovery inside
/// `layer` goes to `target` rather than to the closest remaining control. Weak, as [`Pending`] is.
struct Preferred {
    target: WeakFocusHandle,
    /// The topmost layer's container when the preference was asked for: a recovery in any other layer ignores it.
    layer: WeakFocusHandle,
    /// The mark of the user's action that asked for it, or one taken as an update was applied: a key or click
    /// since leaves recovery its own choice (R-8E0C9).
    chosen: Mark,
    /// Whether the frame it speaks for is being drawn: set while that frame is prepared, which also queues the
    /// preference's end once that frame is done ([`arm_preferred`]).
    drawing: bool,
}

/// One recorded control: its handle, where it was last drawn, its kind, and the scroll regions around it then.
struct Recorded {
    control: WeakFocusHandle,
    bounds: Bounds<Pixels>,
    kind: ControlKind,
    /// Outermost first, innermost last, as [`WindowFocus::regions_open`] held them; empty outside every region.
    regions: Vec<Enclosing>,
}

/// A [`scroll_region`] around a recorded control, with its vertical scroll offset when the control was recorded. The
/// difference from its offset now is how far the control has moved since the frame on screen: a reveal scrolls without
/// drawing, so a second focus move before the next frame would otherwise measure the control where it no longer is.
struct Enclosing {
    handle: ScrollHandle,
    offset_y: Pixels,
}

/// The drawn control determines both Tab reach and where focus can return from a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlKind {
    /// A text field or pop-up: always in Tab's order.
    Field,
    /// Drawn for recovery and scrolling, never part of the Tab walk or nearest-control search.
    ReturnStop,
    Button(ButtonFocus),
}

/// A card's dialog can return to Delete if it asks first, but never to a button that
/// immediately discards work (R-DK175). Ordinary card recovery skips both (R-XY93X).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ButtonFocus {
    pub(crate) danger: bool,
    pub(crate) discards: bool,
    /// A destructive question keeps all its answers in the restricted Mac Tab order,
    /// including the harmless ones. The prompt settings use it too (R-QHC43).
    pub(crate) always_tab: bool,
}

impl ControlKind {
    /// Use the control's current marks. A banner can restyle Discard as a neutral action.
    fn destructive(self) -> bool {
        matches!(self, Self::Button(button) if button.danger || button.discards)
    }
}

/// Where each window's focus state lives, by window. Weak, so a closed window's state goes with its root view.
#[derive(Default)]
struct Windows(HashMap<WindowId, WeakEntity<WindowFocus>>);

impl Global for Windows {}

/// Install the app-wide state. The bootstrap calls this before any window opens. Key presses reach the counter through
/// the actions module's keystroke interceptor ([`note_press`]), so a press is recorded before anything acts on it.
pub fn install(cx: &mut App) {
    cx.set_global(MovedOn::default());
    cx.set_global(Windows::default());
    // Until the host says otherwise, Tab reaches every control: the rule wherever there is no setting to follow.
    cx.set_global(default_rules());
}

/// What a root view keeps to have the coordinator look after its window: the window's focus state and the listener that
/// recovers focus when its holder disappears. Dropping it detaches the coordinator from the window.
pub struct Attachment {
    root: FocusHandle,
    _state: Entity<WindowFocus>,
    _lost: Subscription,
    _activation: Subscription,
}

/// Attach the coordinator to the root view's window. Every root view does this once, from its constructor, through
/// [`crate::root::attach`], and draws through [`crate::root::wrap`], which applies [`root`].
pub fn attach<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> Attachment {
    // Check external requests only. A layer taking its initial focus can precede the frame
    // that establishes which controls it contains.
    window.set_a11y_focus_filter(allow_external_focus);
    // Not a tab stop: Tab moves from the root to the first control and never back to the root.
    let root = cx.focus_handle().tab_stop(false);
    let state = cx.new(|_| WindowFocus {
        home: None,
        retained_focus: Cell::new(None),
        root: root.downgrade(),
        controls: Vec::new(),
        card_fallbacks: Vec::new(),
        card_home: None,
        prune_at: 64,
        last_focused: None,
        returned: None,
        in_layers: None,
        on_card: false,
        pre_card_focus: None,
        card_return: None,
        regions_open: Vec::new(),
        recorded: 0,
        keyboard: false,
        last_activity: None,
        activity_waiter: None,
        pointer_landing: None,
        menu_choice: None,
        pending: None,
        preferred: None,
    });
    let id = window.window_handle().window_id();
    if let Some(windows) = installed_mut::<Windows>(cx) {
        windows.0.retain(|_, state| state.upgrade().is_some());
        windows.0.insert(id, state.downgrade());
    }
    let lost = cx.on_focus_lost(window, |_, window, cx| {
        recover_lost_focus(window, cx);
        reveal_focused(window, cx);
        // GPUI calls this listener while it finishes a frame, when a redraw request is ignored and a focus move made
        // here schedules no frame of its own. The move takes effect for keys at once, but the drawn frame keeps saying
        // nothing is focused (no focus events, no ring, the test bridge reporting no focus) until something else
        // redraws, which in an idle window can be never: dismissing the connection-lost banner left it that way. So
        // ask for one more frame once this one is done; it also draws the scroll the reveal above may have made.
        window.defer(cx, |window, _| window.refresh());
    });
    // After the window's first frame exists, not inside its construction (a cookbook trap).
    window.defer(cx, |window, cx| {
        // An already active window need not get another activation.
        // By now its session pane has registered the voice shortcut.
        actions::voice_activated(window, cx);
        recover(window, cx);
    });
    Attachment {
        root,
        _state: state,
        _lost: lost,
        // A release can go to another application. Never carry a held
        // dictation key across that gap.
        _activation: cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                actions::voice_activated(window, cx);
            } else {
                actions::voice_blur(window, cx);
            }
        }),
    }
}

fn state(window: &Window, cx: &App) -> Option<Entity<WindowFocus>> {
    let id = window.window_handle().window_id();
    installed::<Windows>(cx)?.0.get(&id)?.upgrade()
}

/// Keep a covered target from receiving even an input-method commit that bypasses the
/// interceptor. A key arriving before the next frame settles must also miss the control
/// that kept focus, which might be a destructive answer (R-XBPQ5, R-2J825).
fn allow_external_focus(handle: &FocusHandle, window: &Window, cx: &mut App) -> bool {
    if layers::focus_allowed_on(handle, window, cx) {
        return true;
    }
    if let Some(state) = state(window, cx)
        && window.focused(cx).is_some()
    {
        state
            .read(cx)
            .retained_focus
            .set(Some(window.focus_generation()));
        // Rejection alone doesn't dirty the window. Request the frame that retires the
        // guard, since the focus request and a racing key arrive in separate updates.
        window.defer(cx, |window, _| window.refresh());
    }
    false
}

/// Set the window's home: where focus goes whenever nothing holds it and no layer that holds focus is open. The
/// selected session's terminal is home (R-S0XCJ); `None` leaves the window without one. If nothing
/// holds focus now, it goes home at once if the frame on screen draws home, and otherwise once a frame does
/// ([`settle_home`]). A card return waiting for that frame keeps its place
/// even if the session announces home again. Home never takes focus from a control that holds it.
pub fn set_home(home: Option<&FocusHandle>, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    state.update(cx, |state, _| state.home = home.map(FocusHandle::downgrade));
    if holds_nothing(window, cx)
        && !layers::focus_layer_open(window, cx)
        && !window
            .focused(cx)
            .is_some_and(|handle| pending_card_return(&handle, window, cx))
    {
        recover(window, cx);
        reveal_focused(window, cx);
    }
}

/// The user chose a session, so its terminal `terminal` becomes home and takes focus (R-CAC7H:
/// "Choosing a session, including the one already selected, focuses its terminal"), taking it from whatever control
/// holds it, such as the session's row the user clicked.
///
/// `chosen` is the mark taken when the user chose. A choice that completes later (the terminal finishing loading, an
/// open the helm accepts after a reply) passes the mark from the moment of choosing; once the user has moved on since,
/// the terminal only becomes home, and takes focus only if nothing holds it (R-QTNR6: the session filter typed into
/// meanwhile keeps focus when the terminal arrives). With a layer that holds focus open the same holds, since focus never leaves the
/// topmost dialog or menu for the page behind it: a dialog that chose a session (the quick switcher) closes itself
/// first, or closing it returns focus to its opener rather than to the terminal.
pub fn choose_terminal(terminal: &FocusHandle, chosen: &Mark, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    if has_moved_on(chosen, cx) || layers::focus_layer_open(window, cx) {
        set_home(Some(terminal), window, cx);
        return;
    }
    state.update(cx, |state, _| {
        state.home = Some(terminal.downgrade());
        // Even if the first frame never draws this terminal, the user has left the cards.
        state.on_card = false;
        state.pre_card_focus = None;
    });
    apply_and_reveal(Move::To(terminal), window, cx);
}

/// Move focus to the control `target` on the page as the result of something the user did, at once or once a result
/// arrives. Every focus move the app makes on the page because of the user's action goes through here, including one
/// onto the control they acted on when the press itself focuses nothing (Hosts on macOS); a terminal they chose goes
/// through [`choose_terminal`] instead. The host rail's All taking focus in place of a filter chip the user removed is
/// one example. It is [`choose_terminal`]'s rule without the home change: `chosen` is the mark taken when the user
/// acted, and once they have moved on since, or while a layer that holds focus is open (focus never leaves the topmost
/// dialog or menu for the page behind it; a popover that never takes focus does not count), it does nothing. Inside the
/// open dialog, [`focus_in_layer`] is the move.
pub fn focus_control(target: &FocusHandle, chosen: &Mark, window: &mut Window, cx: &mut App) {
    if state(window, cx).is_none()
        || has_moved_on(chosen, cx)
        || layers::focus_layer_open(window, cx)
    {
        return;
    }
    apply_and_reveal(Move::To(target), window, cx);
}

/// The waiting-approval shortcut can cross a dialog's focus boundary without dismissing it (R-54J4H).
pub(crate) fn focus_approval_card(window: &mut Window, cx: &mut App) {
    if let Some(target) = layers::approval_landing(window, cx) {
        apply_and_reveal(Move::To(&target), window, cx);
    }
}

/// A focused waiting header is about to disappear. Its card supplies Copy ID before it has a position
/// (R-613A0), so the region also asks for a reveal once that first frame has drawn it.
pub(crate) fn focus_chosen_approval(copy_id: &FocusHandle, window: &mut Window, cx: &mut App) {
    if !layers::above_approval_region_open(window, cx) {
        apply_and_reveal(Move::To(copy_id), window, cx);
    }
}

/// Most actions can use the position on screen. An action that resizes the
/// scroll region must use the position recorded with the new viewport.
pub enum LayerTarget<'a> {
    Current(&'a FocusHandle),
    /// The caller also invalidates the form so the target gets recorded again.
    AfterLayout(&'a FocusHandle),
}

impl<'a> From<&'a FocusHandle> for LayerTarget<'a> {
    fn from(handle: &'a FocusHandle) -> Self {
        Self::Current(handle)
    }
}

/// Move focus to `target`, a control inside the topmost layer that holds focus (a dialog, or a menu above it), because
/// of something the user did there, and scroll it into view as after Tab. A handle moves at once if drawn there.
/// A new control or [`LayerTarget::AfterLayout`] waits for the next draw of that control.
/// Every move to another control of the open dialog or menu
/// goes through here, whether it answers the user's action at once or a result that arrives later, and whether
/// `target` was already drawn or the action makes it appear, and whether the action opens or closes a question drawn
/// inline in the dialog: choosing Custom in the launcher, for example, moves focus into the permission flags field that
/// the same choice shows.
///
/// [`focus_control`]'s rule for the topmost layer instead of the page: `chosen` is the mark taken when the user acted,
/// and it does nothing once they have moved on since (a key press or a click), with no layer that holds focus open (the
/// user's dialog closed), or when `target` is drawn in the frame on screen but outside the topmost such layer (on the
/// page behind it, or in a dialog another layer now covers). Once the layer is drawn it also checks that focus is
/// inside it, which the focus invariant then guarantees: a defensive check, so a broken state never lets the move pull
/// focus.
///
/// A `target` not drawn in the frame on screen (the flags field, shown only once Custom is chosen) has no position to
/// scroll to and is not known to be inside the layer yet, so the coordinator keeps the move as the window's one pending
/// move and makes it, with the same checks, once a frame has drawn `target`: the caller just calls this from its
/// action and never schedules anything itself (no `window.defer` for a focus move in area code). The same holds when
/// the layer itself is not drawn yet, because it opened in the same update (Settings opened at agent trust with the
/// agent's read already answered): the move waits for the frame that draws the layer and its target. The pending move
/// is dropped if the user moves on since `chosen`, if any other focus move happens first (a newer call to this, the
/// keyboard, a layer opening or closing; not the coordinator's recovery when the focused control vanishes, so an action
/// that replaces the control holding focus still lands on its target), or if the frame that draws `target` draws it
/// outside the layer. A pending target must be a Tab stop. Only Tab stops are guaranteed to report their
/// position, which tells the coordinator the frame has drawn the target.
pub fn focus_in_layer<'a>(
    target: impl Into<LayerTarget<'a>>,
    chosen: &Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let (target, after_layout) = match target.into() {
        LayerTarget::Current(handle) => (handle, false),
        LayerTarget::AfterLayout(handle) => (handle, true),
    };
    let Some(state) = state(window, cx) else {
        return;
    };
    match in_layer(target, chosen, window, cx) {
        InLayer::Move if !after_layout => apply_and_reveal(Move::To(target), window, cx),
        InLayer::Move | InLayer::Wait => {
            debug_assert!(
                target.tab_stop,
                "a pending focus_in_layer target must be a Tab stop"
            );
            state.update(cx, |state, _| {
                state.pending = Some(Pending {
                    target: target.downgrade(),
                    chosen: *chosen,
                });
            });
        }
        InLayer::Refuse => {}
    }
}

/// Should the user's action just handled, or the update just applied, remove the control holding focus inside the
/// topmost layer, focus goes to `target` rather than to the closest remaining control (R-KR9GC's general recovery): the
/// launcher's template shortcut whose edits retire the focused control sends focus to the launcher's search box this
/// way. For an update there is no action to answer, so `chosen` is a mark taken as the update is applied (R-RW94D).
///
/// Whether the focused control survives is known only once the next frame has drawn the result, and waiting for a frame
/// is the coordinator's job (R-RW94D), so the caller only states the preference, from its action or its update. The
/// coordinator applies it in its own recovery, in the focus phase of the next frame, when that frame no longer draws
/// the focused control, if the topmost layer is still the one asked in, `target` is drawn inside it, and the user has
/// not moved on since `chosen` (R-8E0C9: a key or click before that frame leaves recovery's choice). A focused control
/// that survives the frame keeps focus, and the preference ends with the frame either way, so a control removed by a
/// later frame recovers to the closest one as usual. Any other focus move drops it before then, as it drops a pending
/// [`focus_in_layer`] move, and so does a layer closing. One per window: a newer call replaces it. It does nothing
/// while no layer holds focus or focus is outside the topmost one, which has nothing to recover inside.
pub fn recover_in_layer_to(target: &FocusHandle, chosen: &Mark, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    if has_moved_on(chosen, cx) {
        return;
    }
    let Some(layer) = layers::top_container(window, cx) else {
        return;
    };
    if !layer.contains_focused(window, cx) {
        return;
    }
    prefer_recovery(&state, &layer, target, chosen, cx);
}

/// Hold a preference for one frame (R-RW94D). A layer close can put focus on a card outside `layer` just
/// before the frame that takes the card away. The layer still owns the preference if that happens.
fn prefer_recovery(
    state: &Entity<WindowFocus>,
    layer: &FocusHandle,
    target: &FocusHandle,
    chosen: &Mark,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.preferred = Some(Preferred {
            target: target.downgrade(),
            layer: layer.downgrade(),
            chosen: *chosen,
            drawing: false,
        });
    });
}

/// While a frame is prepared: a [`recover_in_layer_to`] preference asked for since the last frame speaks for this one.
/// Its end is queued to run once this frame is drawn, which is after the frame's focus phase has run any recovery
/// ([`recover`]), so the preference never outlives the frame it speaks for. The root view's element calls this on every
/// frame ([`root`]).
fn arm_preferred(window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let armed = state.update(cx, |state, _| match &mut state.preferred {
        Some(preferred) if !preferred.drawing => {
            preferred.drawing = true;
            true
        }
        _ => false,
    });
    if armed {
        window.defer(cx, |window, cx| {
            if let Some(state) = self::state(window, cx) {
                // Only the preference this frame spoke for: a newer call since is not drawing yet.
                state.update(cx, |state, _| {
                    state.preferred.take_if(|preferred| preferred.drawing);
                });
            }
        });
    }
}

/// The [`recover_in_layer_to`] target recovery inside `container` goes to, if the preference speaks for the frame
/// being finished and still holds: asked in `container`, `target` drawn inside it in that frame, and the user not moved
/// on. Taken either way while the frame is being drawn: one recovery answers it.
fn preferred_target(container: &FocusHandle, window: &Window, cx: &mut App) -> Option<FocusHandle> {
    let state = state(window, cx)?;
    let preferred = state.update(cx, |state, _| {
        state.preferred.take_if(|preferred| preferred.drawing)
    })?;
    if has_moved_on(&preferred.chosen, cx) || preferred.layer.upgrade().as_ref() != Some(container)
    {
        return None;
    }
    preferred
        .target
        .upgrade()
        .filter(|target| container.contains(target, window))
}

/// Focus the caller's return target after closing an editor. Use the mark
/// from the action that closed it or sent its save. A save reply can arrive
/// without a window, so use the editor's stored window then. The focus
/// coordinator can wait until the return target is drawn again.
pub(crate) fn focus_after_editor_close(
    target: &FocusHandle,
    chosen: &Mark,
    window: Option<&mut Window>,
    owner: AnyWindowHandle,
    cx: &mut App,
) {
    match window {
        Some(window) => focus_in_layer(target, chosen, window, cx),
        None => {
            let _ = owner.update(cx, |_, window, cx| {
                focus_in_layer(target, chosen, window, cx)
            });
        }
    }
}

/// What a [`focus_in_layer`] move may do now, judged against the frame on screen.
enum InLayer {
    /// The target is drawn inside the layer. It can take focus now unless the caller needs fresh bounds.
    Move,
    /// The target, or the layer itself, is not drawn yet: keep the move until a frame draws the target.
    Wait,
    /// Never: the user moved on, no layer that holds focus is open, focus is not in it, or the target is drawn outside
    /// it.
    Refuse,
}

/// Judge a move to `target` for `chosen` inside the topmost layer that holds focus. The same checks decide the move
/// when it is asked for and, for a pending one, once a frame has drawn its target. The layer is the topmost one at each
/// judgement, not the one the move was asked in: every way into another layer is a focus move that drops a pending
/// move. Returning focus on close also drops it, even before the first frame draws the starting control.
fn in_layer(target: &FocusHandle, chosen: &Mark, window: &Window, cx: &App) -> InLayer {
    if has_moved_on(chosen, cx) {
        return InLayer::Refuse;
    }
    let (Some(layer), Some(root)) = (layers::top_container(window, cx), root_handle(window, cx))
    else {
        return InLayer::Refuse;
    };
    // `contains` reads the frame on screen; the root contains everything drawn there, overlays included. A layer
    // opened in this update is not in it yet, nor is anything inside it, focus included.
    if !root.contains(&layer, window) {
        return InLayer::Wait;
    }
    if !layer.contains_focused(window, cx) {
        return InLayer::Refuse;
    }
    if layer.contains(target, window) {
        InLayer::Move
    } else if root.contains(target, window) {
        InLayer::Refuse
    } else {
        InLayer::Wait
    }
}

/// The window's root view's focus handle: it contains every element drawn in the frame on screen, overlays included.
/// Visible to the crate so tests can check that focus recovered onto the root itself.
pub(crate) fn root_handle(window: &Window, cx: &App) -> Option<FocusHandle> {
    state(window, cx)?.read(cx).root.upgrade()
}

/// Make the pending [`focus_in_layer`] move if it may move now, after a frame that drew its target. [`record`] queues
/// this with `window.defer` while the frame is prepared, so it runs once that frame is drawn and swapped in.
fn apply_pending(window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    // Taken, and put back only if it must go on waiting: a move made or refused is done.
    let Some(pending) = state.update(cx, |state, _| state.pending.take()) else {
        return;
    };
    let Some(target) = pending.target.upgrade() else {
        return;
    };
    match in_layer(&target, &pending.chosen, window, cx) {
        InLayer::Move => apply_and_reveal(Move::To(&target), window, cx),
        InLayer::Wait => state.update(cx, |state, _| state.pending = Some(pending)),
        InLayer::Refuse => {}
    }
}

/// Carry focus from `from` to `to`, two parts of one control, because the arrow key being handled on `from` moved the
/// control's own position there: a radio group's arrows, for one, move the choice and focus together, as native radios
/// do. Only the component layer's controls call it, and every move the app makes to another control goes through
/// [`focus_in_layer`] or [`focus_control`]. `pub(crate)` keeps it out of other crates only: area code lives in this
/// crate too, so the review gate is what holds the component-only rule.
///
/// It moves nothing unless `from` holds focus, so it only ever carries focus along from where it is and never takes it
/// from anywhere else; it needs no [`Mark`] of its own. Unlike [`focus_control`], it works inside a dialog. The caller
/// draws `to` inside the same control as `from`: the per-step focus invariant catches a caller that breaks this, and a
/// target not drawn in the next frame loses focus to the closest control left in the layer.
///
/// It carries focus along inside one control as part of the key the user just pressed there, so it scrolls nothing
/// into view and checks no mark.
pub(crate) fn move_within_control(
    from: &FocusHandle,
    to: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    if from.is_focused(window) {
        apply(Move::To(to), window, cx);
    }
}

/// Whether nothing holds focus in R-S0XCJ's sense: no element at all, or only the root view, which stands in for
/// "nothing" so that keys still reach Farhelm's bindings.
fn holds_nothing(window: &Window, cx: &App) -> bool {
    match window.focused(cx) {
        None => true,
        Some(focused) => state(window, cx)
            .and_then(|state| state.read(cx).root.upgrade())
            .is_some_and(|root| root == focused),
    }
}

fn home(window: &Window, cx: &App) -> Option<FocusHandle> {
    state(window, cx)?.read(cx).home.as_ref()?.upgrade()
}

/// The window's home, but only while the frame on screen draws it: a home that frame did not draw counts as no home.
///
/// Focus given to a handle the frame on screen does not draw is dead: GPUI reports it focused, so nothing recovers it,
/// but key dispatch for a focus id missing from the frame starts above the root's key context, so Tab, Escape and every
/// Farhelm binding do nothing until that handle is drawn again. GPUI's focus-lost report misses it whenever the frame
/// before drew nothing focused either. A home goes undrawn in ordinary use: one set before its first frame (the
/// session pane's interrupted card).
/// Desktop-integration found the dead keys with New as home (2026-11-15). [`settle_home`] moves a window resting on
/// its root to home once a frame draws it.
///
/// [`choose_terminal`] does not go through here: it focuses the chosen terminal at once, usually before its first
/// frame, which is safe, since the frame on screen then drew focus (on the row the user chose) and GPUI reports the
/// focus lost if the next frame does not draw the terminal.
pub(crate) fn drawn_home(window: &Window, cx: &App) -> Option<FocusHandle> {
    home(window, cx).filter(|home| is_drawn(home, window, cx))
}

/// Whether the frame on screen draws `handle`'s element, overlays included: the root contains every element drawn there
/// and nothing else, and the root itself counts as drawn.
fn is_drawn(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    root_handle(window, cx).is_some_and(|root| root.contains(handle, window))
}

/// Where focus rests when nothing else holds it and no layer that holds focus is open: home if the window has one and
/// the frame on screen draws it ([`drawn_home`]), its root otherwise.
fn resting_place(window: &Window, cx: &App) -> Option<FocusHandle> {
    drawn_home(window, cx).or_else(|| root_handle(window, cx))
}

/// After every frame: a window whose focus rests on its root (or on nothing) while no layer that holds focus is open,
/// and whose home that frame drew, sends focus home. This is how focus reaches a home that was not drawn when focus
/// last needed a resting place ([`drawn_home`]). The interrupted card can take focus on its first frame. A focused
/// control keeps focus unless the first frame after a card dialog closes reveals a newly discarding action or a safer
/// destination than the container (R-EN4P4).
///
/// GPUI can miss a loss when a control takes focus and disappears between frames with empty focus paths.
/// Recover if the handle we drew for is still current and the finished frame does not contain it.
///
/// While a layer that holds focus is open nothing goes home. What can be wrong then is focus outside the layers that
/// keep Tab in, and it goes back ([`undo_stray_focus`]). Only for the focus
/// this frame was drawn for: a move made since, a layer opening say, is the next frame's to judge.
///
/// The root view's own element queues it while every frame is prepared ([`root`]), so it runs once that frame is drawn
/// and reads it. The focus move asks for the frame that shows it, as every focus move does.
fn settle_home(frame_focus: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
    if let Some(state) = state(window, cx) {
        state.read(cx).retained_focus.set(None);
    }
    if frame_focus == window.focused(cx) {
        if frame_focus
            .as_ref()
            .is_some_and(|focus| !is_drawn(focus, window, cx))
        {
            recover_lost_focus(window, cx);
            reveal_focused(window, cx);
            return;
        }
        // Only this finished frame proves that the target survived the card dialog's close. The
        // prepaint observation in `root` still reads the frame before the layer closed.
        if let Some(focused) = frame_focus
            && let Some(state) = state(window, cx)
            && let Some(returned) = state
                .read(cx)
                .card_return
                .as_ref()
                .filter(|returned| returned.target == focused.downgrade())
        {
            // The marked Delete button can survive while the only row that needed
            // confirmation disappears. Judge the action drawn for the next Enter.
            let check_discard = returned.check_discard;
            state.update(cx, |state, _| state.card_return = None);
            // The root stood in for a page without a drawn neutral destination at close.
            // Only this first uncovered frame can tell us where a chat keeps Enter safe.
            if holds_nothing(window, cx)
                && !layers::focus_layer_open(window, cx)
                && let Some(home) = drawn_home(window, cx)
            {
                let target = chat_return(&home, window, cx).unwrap_or(home);
                apply(Move::Recover(&target), window, cx);
                reveal_focused(window, cx);
                return;
            }
            // A question under the dialog may also be drawing for the first time.
            // Only now can a safe return see its Cancel inside the container.
            let retry = discards(&focused, window, cx)
                || (!check_discard && layers::top_container(window, cx).as_ref() == Some(&focused));
            if retry && let Some(target) = card_return_target(Some(focused), None, window, cx) {
                apply(Move::Recover(&target), window, cx);
                reveal_focused(window, cx);
                return;
            }
        }
        undo_stray_focus(window, cx);
    }
    if layers::focus_layer_open(window, cx) || !holds_nothing(window, cx) {
        return;
    }
    let Some(home) = drawn_home(window, cx) else {
        return;
    };
    apply(Move::Recover(&home), window, cx);
    reveal_focused(window, cx);
}

/// Bring focus back if it is outside the open layers that keep Tab in ([`layers::focus_allowed_on`], R-XBPQ5), and say
/// whether it was. This is recovery for a move that got past the coordinator. The checks in [`attach`] and
/// [`track_as`] must prevent the move itself because composition can bypass the key interceptor.
///
/// Focus returns to the control that had it, not to the one closest to the control the request named, which could be
/// the destructive answer of a question focused on Cancel. Only when the control that had it is gone does recovery
/// choose. The return counts as a recovery, so a stray request does not drop a move the user's own action is waiting
/// for ([`Move::Recover`]).
///
/// Asked after every frame ([`settle_home`]), and by the keystroke interceptor before it lets a key through, because a
/// key can arrive between the frame and that check. Focus on a control the frame on screen does not draw is no stray:
/// it is a layer's start waiting for its first frame. Every time focus is where it may be, this notes the control.
pub(crate) fn undo_stray_focus(window: &mut Window, cx: &mut App) -> bool {
    let (Some(focused), Some(state)) = (window.focused(cx), state(window, cx)) else {
        return false;
    };
    if !is_drawn(&focused, window, cx) {
        return false;
    }
    if layers::focus_allowed_on(&focused, window, cx) {
        remember_focus(&focused, window, cx);
        return false;
    }
    let had_it = state
        .read(cx)
        .in_layers
        .as_ref()
        .and_then(WeakFocusHandle::upgrade)
        .filter(|handle| layers::focus_allowed_on(handle, window, cx));
    match had_it {
        Some(handle) => apply(Move::Recover(&handle), window, cx),
        None => recover_lost_focus(window, cx),
    }
    reveal_focused(window, cx);
    true
}

/// Undoing a stray request can take us back to the card itself. The layer keeps its own control separately,
/// for when that card goes away (R-EN4P4). On the page each newly observed control replaces the previous
/// candidate, so a later trip to the cards can never return to an older one.
fn remember_focus(focused: &FocusHandle, window: &Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let on_card = layers::approval_container(window, cx)
        .is_some_and(|region| region.contains(focused, window));
    // A tab-through popover can stay open with focus on its toggle, which belongs to the page.
    let trapped = layers::trap(window, cx).is_some();
    let in_layer = !on_card
        && (trapped
            || layers::top_container(window, cx).is_some_and(|top| top.contains(focused, window)));
    if in_layer {
        layers::remember_focus(focused, window, cx);
    }
    let keep_origin = on_card || (in_layer && layers::in_approval_layer(focused, window, cx));
    let weak = focused.downgrade();
    if !on_card
        && !in_layer
        && !state.read(cx).on_card
        && state.read(cx).pre_card_focus.as_ref() == Some(&weak)
    {
        return;
    }
    state.update(cx, |state, _| {
        state.on_card = on_card;
        if !keep_origin {
            state.pre_card_focus = (!in_layer).then(|| weak.clone());
        }
        if state
            .card_return
            .as_ref()
            .is_some_and(|returned| returned.target != weak)
        {
            state.card_return = None;
        }
        if trapped {
            state.in_layers = Some(weak);
        }
    });
}

// ---- The root's wiring -----------------------------------------------------------------------------------------------

/// Wire a root view's outermost element: Farhelm's key context, the root's focus handle, the focus actions, and the
/// clicks the moved-on counter, [`last_input_was_keyboard`] and hover help ([`layers::pointer_pressed`]) watch (key
/// presses the first two see through the keystroke interceptor). Clicks are seen through window-wide listeners, because
/// a dialog's veil occludes the root from the pointer: one for the press, and one for the release, without which
/// [`press_began_after`] would let a held click through once the user had also touched a key.
pub fn root(element: Div, attachment: &Attachment) -> Div {
    track_raw(element.key_context(actions::CONTEXT), &attachment.root)
        // A menu can take focus between pressing and releasing the trigger.
        // Its release still belongs to the window that started recording.
        .capture_key_up(actions::voice_key_up)
        .on_modifiers_changed(actions::voice_modifiers)
        .capture_ime_consumed_key(|event, window, cx| {
            note_ime_press(event.is_held, window, cx);
            actions::cancel_modifier_combo(window, cx);
        })
        // A press that no control took (the page's empty space) leaves nothing focused, as a click on a web page's
        // background did, and then focus rests where it rests: home if there is one. GPUI would otherwise focus the root
        // itself, and home would never get focus back. A dialog's veil keeps such presses from reaching here.
        //
        // Every mouse button, as in `track`: GPUI's focus-on-press takes a press of any of them, and with a listener
        // for the primary button alone a right or middle press on the page's empty space (the list's title, say) moved
        // focus off the terminal to the root, where the keys typed next reached nothing.
        .on_any_mouse_down(|_, window, cx| {
            if !window.default_prevented() {
                window.prevent_default();
                recover(window, cx);
            }
        })
        .on_action(|_: &FocusNext, window, cx| {
            let every = tab_reach(cx) == TabReach::EveryControl;
            step(true, every, window, cx);
        })
        .on_action(|_: &FocusPrevious, window, cx| {
            let every = tab_reach(cx) == TabReach::EveryControl;
            step(false, every, window, cx);
        })
        .on_action(|_: &FocusNextControl, window, cx| step(true, true, window, cx))
        .on_action(|_: &FocusPreviousControl, window, cx| step(false, true, window, cx))
        .on_action(|_: &Dismiss, window, cx| {
            if !layers::dismiss_top(window, cx) {
                cx.propagate();
            }
        })
        .child(
            canvas(
                // Prepared on every frame, since the root view is never replayed from a cache.
                |_, window, cx| {
                    let frame_focus = window.focused(cx);
                    // A control can take focus and disappear in the same update, e.g. returning from a tunnel
                    // warning as its request expires. Only the previous frame can still tell us it was on a card.
                    if let Some(focused) = &frame_focus
                        && is_drawn(focused, window, cx)
                        && layers::focus_allowed_on(focused, window, cx)
                    {
                        remember_focus(focused, window, cx);
                    }
                    window.defer(cx, move |window, cx| settle_home(frame_focus, window, cx));
                    arm_preferred(window, cx);
                },
                |_, _, window, _| {
                    layers::watch_press_departure(window);
                    window.on_mouse_event(|event: &MouseDownEvent, phase, window, cx| {
                        if phase == gpui::DispatchPhase::Capture {
                            // Every press, a double click's second one too: the ring goes with any click.
                            note_input(false, window, cx);
                            let focused = window.focused(cx);
                            note_click(event, focused, cx);
                            // Controls report hits, but only this listener also hears a press on empty space,
                            // which puts focus help away too (R-MJM9P).
                            layers::pointer_pressed(window, cx);
                            // Count even an absorbed click as moving on, then stop it before
                            // the bubble phase can start a click on a newly uncovered control.
                            if absorbs_click(event, cx) {
                                window.prevent_default();
                                cx.stop_propagation();
                            }
                        }
                    });
                    // Capture, because a control's click runs in the bubble phase of the same release.
                    window.on_mouse_event(|_: &MouseUpEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture {
                            note_release(cx);
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        )
}

// ---- Tracking focusable elements -------------------------------------------------------------------------------------

/// What a press with the pointer does to focus on a tracked element. The rule covers a press of every mouse button:
/// GPUI's own focus-on-press does not look at which mouse button went down, so [`track`] takes every press from it,
/// and a press of a mouse button the kind does not name below leaves focus where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnPress {
    /// A control (a button, a menu item): a primary press focuses it where the platform's click rule says so
    /// ([`pressed`]), and a press of any other mouse button never does. On macOS that is the old app's rule, where no
    /// click focused one (WebKit); on Linux, where no old app shipped, it is this app's decision: only the primary
    /// press is the button's. The restricted Mac Tab order skips ordinary buttons (R-HHRNV).
    /// A pop-up control (a select or combo box) must therefore not use this kind, or it
    /// drops out of Tab's order there.
    Control,
    /// A press leaves focus where it was, even when this control already has focus. It still follows
    /// the platform's button Tab order, which sets it apart from [`OnPress::Keep`]. Examples include
    /// an expanded submenu's trigger, a [`CopyField`](crate::components::CopyField) and a button drawn with
    /// [`Button::keeps_focus_on_press`](crate::components::Button::keeps_focus_on_press).
    KeepControl,
    /// An element that takes focus whenever it is pressed, with any mouse button and on every platform: a terminal,
    /// which a click types into, a pop-up control, or a dialog whose empty space takes focus (the dialogs R-K8WN2 does
    /// not list as keeping it on the control in use). Any mouse button as the old terminal focused itself on every
    /// mousedown, so the keys typed after a right or middle click into a full-screen program reach it. A tab stop of
    /// this kind counts as a text field or pop-up for [`TabReach`]: Tab always reaches it.
    ///
    /// Only a press that gave focus to nothing inside the element focuses it ([`press_was_taken`]): the innermost
    /// element a press focuses wins, as on a web page, so a click into a dialog's text field leaves the field focused.
    Focus,
    /// A press leaves focus where it is: a layer's container, whose empty space keeps focus on the control in use. A
    /// tab stop of this kind (a reply table's, an approval card's text, a terminal's upload strip) counts as a text
    /// field for [`TabReach`], as one of the [`OnPress::Focus`] kind does.
    Keep,
    /// Leave pointer focus alone like Keep, but retain bounds for revealing this non-Tab destination.
    KeepReturnStop,
}

/// Make `element` the element that `handle` focuses, with the coordinator, not GPUI, deciding what a press does
/// (`on_press`). Use [`track_button`] for buttons and menu items. GPUI focuses any element with `track_focus` on
/// mouse-down unless something prevents it first, a focus move outside the coordinator that no lint sees, so
/// `track_focus` is banned everywhere else.
///
/// A tab stop's position is recorded as frames are prepared, for "the closest remaining control" ([`record_position`]).
pub fn track<E: InteractiveElement + ParentElement>(
    element: E,
    handle: &FocusHandle,
    on_press: OnPress,
) -> E {
    let kind = match on_press {
        OnPress::Control | OnPress::KeepControl => ControlKind::Button(ButtonFocus::default()),
        OnPress::Focus | OnPress::Keep => ControlKind::Field,
        OnPress::KeepReturnStop => ControlKind::ReturnStop,
    };
    track_as(element, handle, on_press, kind)
}

/// [`track`] for buttons and menu items whose current presentation decides whether a return from a card
/// can land on them. Record it on every draw since a control can change while the card holds focus.
/// `always_tab` changes only keyboard traversal, leaving the click and return rules alone.
pub(crate) fn track_button<E: InteractiveElement + ParentElement>(
    element: E,
    handle: &FocusHandle,
    on_press: OnPress,
    button: ButtonFocus,
) -> E {
    track_as(element, handle, on_press, ControlKind::Button(button))
}

/// All tracked controls use the same press rule, regardless of how they participate in focus recovery.
fn track_as<E: InteractiveElement + ParentElement>(
    element: E,
    handle: &FocusHandle,
    on_press: OnPress,
    kind: ControlKind,
) -> E {
    let pressed_handle = handle.clone();
    // What held focus as a press on this element began, for [`press_was_taken`]. The capture phase reaches this element
    // before any element inside it has handled the press, and the bubble phase reaches it after all of them have. Only
    // an element that takes focus on a press needs it, so a button gets no capture listener.
    let at_press: Rc<Cell<Option<FocusHandle>>> = Rc::default();
    let element = track_raw(element, handle);
    let element = if on_press == OnPress::Focus {
        let recorded = at_press.clone();
        element.capture_any_mouse_down(move |_, window, cx| {
            recorded.replace(window.focused(cx));
        })
    } else {
        element
    };
    // Every mouse button, not only the primary one: GPUI's own focus-on-press takes a press of any of them. With a
    // listener for the primary button alone, right and middle presses went to GPUI, which focused whatever tracked
    // element was under the pointer (a button on either platform, a layer's container, a session row, the terminal or
    // a select without the coordinator's rule) behind the coordinator's back.
    let element = element.on_any_mouse_down(move |event, window, cx| {
        // Runs before GPUI's own focus-on-press, which a prevented default skips.
        window.prevent_default();
        // Capture may already have dismissed the menu. If the opener instead keeps it open until
        // release, neither the button nor a focusable ancestor may take focus in the meantime.
        // Leave the click itself alone so the opener can still toggle the menu.
        match on_press {
            OnPress::Control if event.button == MouseButton::Left => {
                pressed(&pressed_handle, window, cx)
            }
            OnPress::Control | OnPress::KeepControl | OnPress::Keep | OnPress::KeepReturnStop => {}
            OnPress::Focus => {
                let before = at_press.take();
                if !press_was_taken(&pressed_handle, before.as_ref(), event, window, cx)
                    && allow_external_focus(&pressed_handle, window, cx)
                {
                    apply(Move::To(&pressed_handle), window, cx);
                }
            }
        }
    });
    record_as(element, handle, kind)
}

/// Record where the tab stop `handle` focuses is drawn, for "the closest remaining control", without tracking its focus.
///
/// For a control whose focus something else tracks: GPUI Kit's text input tracks its own focus handle (its focus moves
/// on a click are the accepted exception, R-GRAV1), so [`track`] cannot wrap it, yet a text field is as much a
/// candidate for taking focus over as a button. `element` must draw where the control is (its wrapper). A handle that
/// is not a tab stop records nothing. The control counts as a text field for [`TabReach`]: it is in Tab's order on every
/// platform.
pub fn record_position<E: ParentElement>(element: E, handle: &FocusHandle) -> E {
    record_as(element, handle, ControlKind::Field)
}

/// [`record_position`] for a control of `kind`.
fn record_as<E: ParentElement>(element: E, handle: &FocusHandle, kind: ControlKind) -> E {
    // A menu can start on a button outside the Tab order. Its current mark still matters on return
    // from a card, including when a later draw clears a previous danger mark (R-XY93X).
    if !handle.tab_stop && kind == ControlKind::Field {
        return element;
    }
    let control = handle.downgrade();
    element.child(
        canvas(
            move |bounds, window, cx| record(&control, bounds, kind, window, cx),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// The one `track_focus` call in the GUI crates.
#[allow(
    clippy::disallowed_methods,
    reason = "the focus coordinator is the one owner of tracked focus"
)]
fn track_raw<E: InteractiveElement>(element: E, handle: &FocusHandle) -> E {
    element.track_focus(handle)
}

/// Move the Tab stop `element`, which already tracks `handle`, behind the controls inside it. Of a stop and its
/// contents, GPUI has the stop first.
///
/// A direct agent's transcript is such a stop, so that the controls in its rows don't come between it and the prompt
/// editor (R-7Q1B1). Tables also depend on visibility (see [`table_tab_stops`]).
///
/// GPUI orders stops by when they are painted, and its tab indexes can't express this: they order a stop among all of
/// the window's, and a tab group comes after every stop that is in none. So the element itself is painted as no stop,
/// and an empty child painted last takes its place in the order.
pub fn stop_after_contents<E: InteractiveElement + ParentElement>(
    element: E,
    handle: &FocusHandle,
) -> E {
    debug_assert!(handle.tab_stop, "only a Tab stop has a place in the order");
    // Whether a handle is a stop is kept once for all its clones, and a clone takes over what is true as it is made. So
    // the element's own clone is made while the handle is no stop, and stays one that isn't.
    let element = track_raw(element, &handle.clone().tab_stop(false));
    element.child(tab_position(handle))
}

/// Give a control a place in the Tab order apart from its visual position.
/// The settings ribbon sits below the transcript, but belongs just before
/// its scroll stop so Shift+Tab from the editor still reaches Transcript.
/// Track the actual control without a stop to avoid visiting it twice.
pub(crate) fn tab_position(handle: &FocusHandle) -> impl IntoElement + use<> {
    let handle = handle.clone().tab_stop(true);
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| paint_tab_position(&handle, bounds, window, cx),
    )
    .absolute()
    .size_0()
}

/// Register Copy before pan only where the table is visible (R-7Q1B1).
/// End and new output can move the viewport after render. A canvas covering
/// the whole table sees the final clip even when its header is offscreen.
/// Keep the focused control in the order so the next Tab starts there.
pub(crate) fn table_tab_stops<E: InteractiveElement + ParentElement>(
    table: E,
    copy: Option<&FocusHandle>,
    pan: Option<&FocusHandle>,
) -> E {
    let table = match pan {
        Some(handle) => track_raw(table, &handle.clone().tab_stop(false)),
        None => table,
    };
    let controls = [copy.cloned(), pan.cloned()];
    table.child(
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                let clip = window.content_mask().bounds;
                let visible = bounds.top() < clip.bottom() && bounds.bottom() > clip.top();
                for control in controls.iter().flatten() {
                    // A clone inherits the current shared flag. Restore it only
                    // after the real button and pan region painted as non-stops.
                    let handle = control.clone().tab_stop(true);
                    if visible || handle.is_focused(window) {
                        paint_tab_position(&handle, bounds, window, cx);
                    }
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Paint only the position. Prepaint would take keyboard and accessibility
/// ownership away from the control that actually handles the user's input.
fn paint_tab_position(
    handle: &FocusHandle,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    track_raw(gpui::div(), handle).interactivity().paint(
        None,
        None,
        bounds,
        None,
        window,
        cx,
        |_, _, _| {},
    );
}

/// Record where `control` (of `kind`) was drawn this frame, and whether it held focus there.
///
/// It is also the hook a pending [`focus_in_layer`] move waits on: when `control` is that move's target, the frame
/// being prepared draws it, and the move is queued to run once the frame is drawn ([`apply_pending`]). A `window.defer`
/// queued here runs after GPUI has swapped the new frame in, so the move reads the frame that drew its target; it
/// could not run any earlier, since containment is read only from a finished frame. A view replayed from the cache
/// runs no prepaint, but the frame that first draws a target is never a replay: drawing something new re-renders.
fn record(
    control: &WeakFocusHandle,
    bounds: Bounds<Pixels>,
    kind: ControlKind,
    window: &Window,
    cx: &mut App,
) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let awaited = state
        .read(cx)
        .pending
        .as_ref()
        .is_some_and(|pending| &pending.target == control);
    if awaited {
        window.defer(cx, apply_pending);
    }
    let Some(handle) = control.upgrade() else {
        return;
    };
    state.update(cx, |state, _| {
        // A button recorded solely for its kind mustn't suppress a scroll region's own Tab stop or
        // supply the origin for nearest-control recovery.
        if handle.tab_stop {
            state.recorded = state.recorded.wrapping_add(1);
            if handle.is_focused(window) {
                state.last_focused = Some((control.clone(), bounds));
            }
        }
        let regions: Vec<Enclosing> = state
            .regions_open
            .iter()
            .map(|handle| Enclosing {
                // Each region around the control has already applied this frame's (clamped) offset to its content.
                offset_y: handle.offset().y,
                handle: handle.clone(),
            })
            .collect();
        if let Some(entry) = state
            .controls
            .iter_mut()
            .find(|entry| &entry.control == control)
        {
            entry.bounds = bounds;
            entry.kind = kind;
            entry.regions = regions;
            return;
        }
        if state.controls.len() >= state.prune_at {
            state
                .controls
                .retain(|entry| entry.control.upgrade().is_some());
            state.prune_at = (state.controls.len() * 2).max(64);
        }
        state.controls.push(Recorded {
            control: control.clone(),
            bounds,
            kind,
            regions,
        });
    });
}

/// Where the tab stop `handle` was last drawn, inside its border, as [`record`] took it while the frame was prepared:
/// this frame's bounds once the page is prepared, which is when the layer manager places help against a focused
/// control. `None` for a handle that is no tab stop or was never drawn.
pub(crate) fn control_bounds(
    handle: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Option<Bounds<Pixels>> {
    if !handle.tab_stop {
        return None;
    }
    let state = state(window, cx)?;
    let control = handle.downgrade();
    let state = state.read(cx);
    let entry = state
        .controls
        .iter()
        .find(|entry| entry.control == control)?;
    Some(entry.bounds)
}

/// Where the tab stop `handle` was last drawn, and the visible box of each [`scroll_region`] around it, outermost
/// first. `None` for a control that was never drawn.
///
/// Scrolling can leave keyboard focus on a control these boxes cut off. They are the drawn ones on purpose: a requested
/// scroll offset can already refer to a reveal the user hasn't seen yet.
fn drawn_in_regions(
    handle: &FocusHandle,
    window: &Window,
    cx: &App,
) -> Option<(Bounds<Pixels>, Vec<Bounds<Pixels>>)> {
    let state = state(window, cx)?;
    let control = handle.downgrade();
    let entry = state
        .read(cx)
        .controls
        .iter()
        .find(|entry| entry.control == control)?;
    let views = entry.regions.iter().map(|region| region.handle.bounds());
    Some((entry.bounds, views.collect()))
}

/// Whether the enclosing scroll regions hid the entire tab stop when it was last drawn.
pub(crate) fn fully_clipped(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    drawn_in_regions(handle, window, cx).is_some_and(|(control, views)| {
        views
            .iter()
            .fold(control, |visible, view| visible.intersect(view))
            .is_empty()
    })
}

/// How far a control may reach past its region's edge and still count as wholly inside it: less than a pixel, for what
/// rounding a scroll offset leaves over.
const EDGE_TOLERANCE: Pixels = px(0.5);

/// Whether every enclosing scroll region showed the whole height of the tab stop when it was last drawn. `false` for a
/// control that was never drawn.
///
/// Regions scroll vertically only ([`scroll_into_view`]), so a width a region cuts off, which no reveal could bring in,
/// doesn't count. Neither does [`REVEAL_MARGIN`]: it makes a revealed control look right, and a control closer to the
/// edge than that has all its content in view. The recorded bounds leave out the control's own border, so that line may
/// be past the edge.
pub(crate) fn wholly_in_view(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    drawn_in_regions(handle, window, cx).is_some_and(|(control, views)| {
        views.iter().all(|view| {
            control.top() >= view.top() - EDGE_TOLERANCE
                && control.bottom() <= view.bottom() + EDGE_TOLERANCE
        })
    })
}

/// The control inside `container` that is drawn now and sits closest to where the focused control last was, or `None`
/// when that position is not known to belong to the control that vanished.
fn closest_control(
    container: &FocusHandle,
    eligible: impl Fn(ControlKind) -> bool,
    window: &Window,
    cx: &App,
) -> Option<FocusHandle> {
    let state = state(window, cx)?;
    let state = state.read(cx);
    let (last, bounds) = state.last_focused.as_ref()?;
    // The recorded control is still drawn in the layer, so it is not what lost focus: whatever did recorded no position,
    // and measuring from this one would pick a neighbor of the wrong control.
    if last
        .upgrade()
        .is_some_and(|handle| container.contains(&handle, window))
    {
        return None;
    }
    let lost = bounds.center();
    state
        .controls
        .iter()
        .filter(|entry| eligible(entry.kind))
        .filter_map(|entry| Some((entry.control.upgrade()?, entry.bounds.center())))
        // `contains` reads the frame just drawn, so a control not drawn in it is never chosen.
        .filter(|(control, _)| control.tab_stop && container.contains(control, window))
        .min_by(|(_, a), (_, b)| distance_squared(*a, lost).total_cmp(&distance_squared(*b, lost)))
        .map(|(control, _)| control)
}

/// The squared distance between two points: it orders by distance the same as the distance itself, without a root.
fn distance_squared(a: gpui::Point<Pixels>, b: gpui::Point<Pixels>) -> f32 {
    let (dx, dy) = (f32::from(a.x - b.x), f32::from(a.y - b.y));
    dx * dx + dy * dy
}

// ---- Scrolling the focused control into view -------------------------------------------------------------------------

/// When the keyboard or the app moves focus onto a control drawn inside `container`, scroll it so the whole control
/// shows (see the module docs for which moves count). A user edit in a focused text field also scrolls the container
/// as needed to show the typing line (R-D4YBF).
///
/// `handle` becomes the container's scroll state (`track_scroll`). Keep it across frames (in the view, or in keyed
/// element state), or the scroll position resets on every draw.
///
/// For a container that scrolls vertically and draws every control in it at its place, such as a dialog's body. What it
/// leaves out can't take focus and has space of its exact height instead (a direct agent's transcript). Not for a
/// virtualized list: it draws only the rows in view, so the row focus lands on next may have no position yet, and it
/// keeps its own reveal. Regions may nest (a dialog's body inside its card): each one around the control scrolls as
/// needed, innermost first. Style the container before wrapping it; the region adds no box of its own.
pub fn scroll_region<E>(container: E, handle: &ScrollHandle) -> ScrollRegion
where
    E: StatefulInteractiveElement + IntoElement,
{
    ScrollRegion {
        handle: handle.clone(),
        child: container.track_scroll(handle).into_any_element(),
        report: None,
    }
}

/// Where a region that reports ([`ScrollRegion::report`]) keeps, across frames, whether a tab stop was recorded inside
/// it the last time it was prepared ([`track`], [`record_position`]): a control with a tab stop, through which the
/// keyboard reaches the region too. A button counts whatever [`TabReach`] says, as R-HHRNV's "regions holding only
/// buttons need no extra tab stop" has it. A disabled control is not tracked, so it does not count. Kept in keyed
/// element state, like the region's scroll handle; it starts `false`, before the region has been prepared.
pub type RegionReport = Rc<Cell<bool>>;

/// A container drawn through [`scroll_region`]. Its only work is during prepaint: while its content is prepared, it is
/// the innermost open region, so every control recorded inside it (by [`track`] or [`record_position`]) notes it, and
/// every region outside it, as the containers to scroll. That is the element tree's own nesting, which a comparison of
/// drawn bounds could not give: a control scrolled out of view lies outside its container's bounds, and a dialog's
/// controls lie over the page's.
pub struct ScrollRegion {
    handle: ScrollHandle,
    child: AnyElement,
    report: Option<RegionReport>,
}

impl ScrollRegion {
    /// Have the region write into `report`, at each prepaint, whether its content holds a tab stop, for an owner whose
    /// drawing depends on that (`components::DialogFrame::scroll_stop`).
    ///
    /// That is known only once the frame is laid out, after its owner has rendered, so the owner draws from the
    /// previous frame's answer. When the answer changes, the region asks for one more frame (deferred until this one is
    /// done, since GPUI ignores a redraw asked for while it draws), so the owner catches up without waiting for
    /// something else to redraw an idle window. What the owner draws from it must not change it, or the frames would
    /// never settle: a stop of the region's own must record its focus outside the region, or it would count as a
    /// control the region holds and switch itself off.
    ///
    /// A view replayed from GPUI's cache inside the region would record no controls in that frame, and the region would
    /// report none; no view is cached in production (`cache.rs`).
    pub fn report(mut self, report: &RegionReport) -> Self {
        self.report = Some(report.clone());
        self
    }
}

impl Element for ScrollRegion {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // The container's own layout node: the region is laid out exactly as the container would be without it.
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let state = state(window, cx);
        let before = state.as_ref().map(|state| state.read(cx).recorded);
        if let Some(state) = &state {
            let handle = self.handle.clone();
            state.update(cx, |state, _| state.regions_open.push(handle));
        }
        self.child.prepaint(window, cx);
        if let Some(state) = &state {
            state.update(cx, |state, _| state.regions_open.pop());
        }
        // Every tab stop inside has recorded itself by now.
        if let (Some(report), Some(state)) = (&self.report, &state) {
            let holds_stops = Some(state.read(cx).recorded) != before;
            if report.replace(holds_stops) != holds_stops {
                window.defer(cx, |window, _| window.refresh());
            }
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Scroll every [`scroll_region`] around the focused control, innermost first, so the whole control shows, after a focus
/// move the keyboard or the app made; a pointer press itself never calls this. An outer region scrolls only for what
/// the inner ones could not show: a dialog's body scrolled to its field can itself lie partly outside the card, when
/// the card scrolls in a short window.
///
/// Measured against the frame on screen: the control's bounds and each region's as last drawn, moved by whatever the
/// regions have scrolled since ([`Enclosing`]). A control not drawn in that frame (the start of a layer that has just
/// opened, a control shown in the same update that focuses it) is left alone rather than scrolled to where it once was.
///
/// Asks for a frame when it scrolls, since nothing else may: a focus move already on the focused control redraws
/// nothing. From the focus-lost listener that request is ignored, and the listener asks for its own frame.
fn reveal_focused(window: &mut Window, cx: &mut App) {
    if let Some(focused) = window.focused(cx) {
        reveal_control(&focused, window, cx);
    }
}

/// Bring a drawn control into its scrolling regions without changing focus. This also prepares a popover whose
/// anchor is clipped, so it can open beside its own control in the next frame.
pub(crate) fn reveal_control(target: &FocusHandle, window: &mut Window, cx: &mut App) {
    if let Some(bounds) = control_bounds(target, window, cx) {
        reveal_bounds(target, bounds, window, cx);
    }
}

/// Reveal part of a drawn control (e.g. the line being edited) without moving focus. Give `bounds` in window
/// coordinates from the last drawn frame, even if a region has scrolled since. Each enclosing region sees the
/// movement already made by the inner ones. An undrawn control has no current regions, even if still recorded.
pub(crate) fn reveal_bounds(
    target: &FocusHandle,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    if !is_drawn(target, window, cx) {
        return;
    }
    let Some(state) = state(window, cx) else {
        return;
    };
    let state = state.read(cx);
    let Some(entry) = state
        .controls
        .iter()
        .find(|entry| entry.control.upgrade().as_ref() == Some(target))
    else {
        return;
    };
    // How far whatever lies inside all of `regions` has moved since the frame on screen.
    let moved = |regions: &[Enclosing]| {
        regions.iter().fold(px(0.), |sum, region| {
            sum + (region.handle.offset().y - region.offset_y)
        })
    };
    let mut control = bounds;
    control.origin.y += moved(&entry.regions);
    let mut scrolled = false;
    for level in (0..entry.regions.len()).rev() {
        let region = &entry.regions[level].handle;
        // A region moves with the regions outside it, not with its own scroll.
        let mut view = region.bounds();
        view.origin.y += moved(&entry.regions[..level]);
        let shift = scroll_into_view(region, view, control);
        control.origin.y += shift;
        scrolled |= shift != px(0.);
        // Only what this region shows is for the regions outside it to bring into view: a part it still clips (a
        // control taller than it, or one it could not scroll far enough) would make them scroll further than needed.
        if control.intersects(&view) {
            control = control.intersect(&view);
        }
    }
    if scrolled {
        window.refresh();
    }
}

/// How far beyond a control's recorded bounds a reveal also brings into view. Those bounds are the control's padding
/// box, because the element that records them is drawn inside the control and cannot see its border, and a button's
/// keyboard focus ring sits three pixels outside that box. Without the margin, a control revealed at the region's
/// edge shows with its border and ring cut off.
pub(crate) const REVEAL_MARGIN: Pixels = px(3.);

/// Scroll `region`, whose visible box is `view`, vertically by the least distance that puts `control` and
/// [`REVEAL_MARGIN`] around it inside that box, as far as the region can scroll, and return how far the content moved
/// (down is positive; zero when nothing changed). Both boxes are in the window's coordinates as they are now. A control
/// taller than the region shows from its top, as in a browser, unless it already fills the region: a table the reader
/// is halfway down stays where it is when Tab reaches it. Every region opted in today scrolls vertically only, and the
/// handle does not say which axes its container scrolls, so the horizontal offset is left alone.
///
/// A caller revealing a label (the Stop card's tab summary) can use its drawn bounds directly. This only changes
/// the offset. The caller must refresh the window if anything moved.
pub(crate) fn scroll_into_view(
    region: &ScrollHandle,
    view: Bounds<Pixels>,
    control: Bounds<Pixels>,
) -> Pixels {
    if control.top() <= view.top() && control.bottom() >= view.bottom() {
        return px(0.);
    }
    let control = control.dilate(REVEAL_MARGIN);
    let shift = if control.top() < view.top() || control.size.height > view.size.height {
        view.top() - control.top()
    } else if control.bottom() > view.bottom() {
        view.bottom() - control.bottom()
    } else {
        return px(0.);
    };
    let mut offset = region.offset();
    let scrolled = (offset.y + shift).clamp(-region.max_offset().y, px(0.));
    let applied = scrolled - offset.y;
    offset.y = scrolled;
    region.set_offset(offset);
    applied
}

// ---- Moving focus ----------------------------------------------------------------------------------------------------

/// The one focus move the coordinator makes, in one of four forms.
enum Move<'a> {
    To(&'a FocusHandle),
    /// A move to the handle that [`recover`] chose (the closest remaining control, or a [`recover_in_layer_to`]
    /// target), the one move that keeps a pending [`focus_in_layer`] move: when the control holding focus vanishes in
    /// the same frame that draws the pending move's target (an action that replaces the control it was pressed on, or
    /// an inline question taking the place of the button that asked it), focus is recovered inside the layer before the
    /// pending move runs, and that recovery must not cancel it.
    Recover(&'a FocusHandle),
    Next,
    Previous,
}

/// Every focus move in the GUI crates goes through here, and every one of them but a [`Move::Recover`] drops the
/// pending [`focus_in_layer`] move and the [`recover_in_layer_to`] preference: a newer move replaces them, and a layer
/// opening above is such a move too. A layer that took focus closing drops them in [`return_to`] when focus is
/// returned, whichever way it goes back.
#[allow(
    clippy::disallowed_methods,
    reason = "the focus coordinator is the one owner of focus moves"
)]
fn apply(target: Move, window: &mut Window, cx: &mut App) {
    // A move to the card can come before the frame that would have recorded the user's last move in the
    // dialog. Tab's intermediate stops don't count, so do this only for a move directly onto the card.
    if let Move::To(handle) = target
        && layers::approval_container(window, cx)
            .is_some_and(|region| region.contains(handle, window))
    {
        if let Some(previous) = window.focused(cx)
            && layers::focus_allowed_on(&previous, window, cx)
        {
            layers::remember_focus(&previous, window, cx);
        }
        // The layer returning focus may itself hold the last strong handle until it finishes closing.
        remember_focus(handle, window, cx);
    }
    if !matches!(target, Move::Recover(_))
        && let Some(state) = state(window, cx)
    {
        state.update(cx, |state, _| {
            state.pending = None;
            state.preferred = None;
            state.pointer_landing = None;
        });
    }
    match target {
        Move::To(handle) | Move::Recover(handle) => window.focus(handle, cx),
        Move::Next => window.focus_next(cx),
        Move::Previous => window.focus_prev(cx),
    }
}

/// [`apply`] for a move the keyboard or the app makes, which then scrolls the newly focused control into view
/// ([`reveal_focused`]). Moves made by a pointer press or by hover use [`apply`] alone.
fn apply_and_reveal(target: Move, window: &mut Window, cx: &mut App) {
    apply(target, window, cx);
    layers::close_unentered_submenu(window, cx);
    reveal_focused(window, cx);
}

/// Tab or Shift+Tab, and Option-Tab: the next or previous tab stop, staying inside the topmost layer when one is open
/// (R-FSJA7: every modal dialog keeps Tab within its controls, and R-KR9GC: inside a dialog or menu focus stays
/// inside), except a popover that lets Tab through, whose controls Tab walks in the page's order ([`walk_through`]),
/// and a walk starting in the approval region (R-EN4P4).
/// With `every` false, skip buttons without `always_tab` except on walks inside the approval region (R-HHRNV).
/// Option-Tab and [`TabReach::EveryControl`] pass `true`.
///
/// When no stop qualifies (a dialog of ordinary buttons only, with Tab reaching text fields only), focus stays where it
/// was: moving it to the dialog itself would let a following Enter press the dialog's main action from a Cancel the
/// user had chosen. Only focus that started outside the trap is taken to the trap's container.
///
/// Wherever focus ends up is then scrolled into view; the stops passed over on the way are not.
fn step(forward: bool, every: bool, window: &mut Window, cx: &mut App) {
    let menu = window
        .context_stack()
        .iter()
        .any(|context| context.contains(actions::MENU_CONTEXT));
    step_from(None, forward, every, window, cx);
    if menu {
        let arrow = installed::<MovedOn>(cx).is_some_and(|input| input.menu_arrow);
        let origin = if arrow {
            MenuMove::Arrow
        } else {
            MenuMove::Jump
        };
        record_menu_choice(origin, window, cx);
    }
}

/// Walk from the menu's container for Home or End (R-D7J94). GPUI orders it just before its children, so a
/// backward walk wraps to the last stop inside it. A submenu preview leaves the parent as the trap.
pub(crate) fn step_edge(first: bool, window: &mut Window, cx: &mut App) {
    let Some(trap) = layers::trap(window, cx) else {
        return;
    };
    if trap.contains_focused(window, cx) {
        step_from(Some(&trap), first, true, window, cx);
        record_menu_choice(MenuMove::Jump, window, cx);
    }
}

/// Jump directly to a known menu row, as for a typed match or the last tab before its Close button.
/// Repeating a jump reveals the row again without clearing a fresh pointer highlight's guard (R-RC5MA).
pub(crate) fn jump_to_menu_item(target: &FocusHandle, window: &mut Window, cx: &mut App) {
    if target.is_focused(window) {
        reveal_control(target, window, cx);
    } else {
        focus_in_layer(target, &Mark::take(cx), window, cx);
    }
    if target.is_focused(window) {
        record_menu_choice(MenuMove::Jump, window, cx);
    }
}

/// Mark the opening choice during first render so an immediate key can use it (R-G9FHQ).
/// Only scrolling needs to wait for layout. An early arrow away and back has its own Enter
/// rule, even when it returns to the starting row.
pub(crate) fn reveal_menu_start(
    start: FocusHandle,
    generation: u64,
    window: &mut Window,
    cx: &mut App,
) {
    if !start.is_focused(window) || generation != window.focus_generation() {
        return;
    }
    record_menu_choice(MenuMove::Opening, window, cx);
    window.defer(cx, move |window, cx| {
        if generation == window.focus_generation() {
            finish_menu_open(false, window, cx);
        }
    });
}

/// GPUI can lay out a menu for a page key before running the opening callback. Page from
/// the revealed position in that case, leaving the callback nothing to do. After paging,
/// clipping is deliberate and only an explicit arrow choice keeps its Enter exception.
pub(crate) fn finish_menu_open(paging: bool, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let Some(choice) = &state.read(cx).menu_choice else {
        return;
    };
    if choice.generation != window.focus_generation() {
        return;
    }
    if paging {
        choice.allow_early.set(false);
    }
    if choice.opening.take() {
        reveal_focused(window, cx);
    }
}

/// Only the opening move still needs layout. Only arrows let Enter confirm a clipped choice (R-P2EH0).
#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuMove {
    Opening,
    Arrow,
    Jump,
}

/// Until the reveal reaches the screen, even Space can arrive before the bounds reflect the move.
struct MenuChoice {
    generation: u64,
    arrow: bool,
    opening: Cell<bool>,
    allow_early: Rc<Cell<bool>>,
}

/// Keep the origin of a selection with the focus it produced. The next key can arrive before presentation.
fn record_menu_choice(origin: MenuMove, window: &Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    // A repeated jump to the same row can need a new reveal without changing focus generation.
    // Each presentation callback owns only its own flag.
    let allow_early = Rc::new(Cell::new(true));
    state.update(cx, |state, _| {
        state.menu_choice = Some(MenuChoice {
            generation: window.focus_generation(),
            arrow: origin == MenuMove::Arrow,
            opening: Cell::new(origin == MenuMove::Opening),
            allow_early: allow_early.clone(),
        });
    });
    crate::prompt::when_shown(window, move |_, _| allow_early.set(false));
}

/// Refuse a clipped row by default (R-G9KB0). Accessibility and focus recovery can land on
/// any row without passing through either a pointer or a keyboard handler.
pub(crate) fn menu_choice_clipped(enter: bool, window: &Window, cx: &App) -> bool {
    let allowed = state(window, cx).is_some_and(|state| {
        state.read(cx).menu_choice.as_ref().is_some_and(|choice| {
            choice.generation == window.focus_generation()
                && (choice.allow_early.get() || (enter && choice.arrow))
        })
    });
    !allowed
        && window
            .focused(cx)
            .is_some_and(|handle| fully_clipped(&handle, window, cx))
}

/// Start at the current control or at the menu boundary. Only the final landing counts for pointer help,
/// submenu dismissal and scrolling. In particular a trip through the container doesn't clear R-RC5MA's guard.
fn step_from(
    boundary: Option<&FocusHandle>,
    forward: bool,
    every: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let focus_state = state(window, cx);
    let pointer_landing = focus_state
        .as_ref()
        .and_then(|state| state.read(cx).pointer_landing.clone());
    let start = boundary.and_then(|_| window.focused(cx));
    if let Some(trap) = boundary {
        apply(Move::To(trap), window, cx);
    }
    walk(forward, every, window, cx);
    // With no stops the walk returns to its starting point. The container was only a way to enter the order.
    if let (Some(trap), Some(start)) = (boundary, start)
        && trap.is_focused(window)
    {
        apply(Move::To(&start), window, cx);
    }
    // The walk tries stops it may reject. A key that stays on the same item still needs its pointer highlight shown.
    if let (Some(state), Some(landing)) = (focus_state, pointer_landing)
        && landing.control.upgrade() == window.focused(cx)
    {
        state.update(cx, |state, _| state.pointer_landing = Some(landing));
    }
    layers::close_unentered_submenu(window, cx);
    reveal_focused(window, cx);
}

/// [`step_from`]'s focus move, without the scroll into view.
fn walk(forward: bool, every: bool, window: &mut Window, cx: &mut App) {
    let mut trap = layers::trap(window, cx);
    // R-HHRNV: restricted Tab gets approval buttons only from inside the region. Check
    // the destination too so leaving the cards doesn't admit page buttons.
    let approval = layers::approval_container(window, cx).filter(|region| {
        region.contains_focused(window, cx) && !layers::above_approval_region_open(window, cx)
    });
    // Over a dialog or menu, borrow the region's boundary. On the page the
    // walk can leave as usual. A raised warning keeps its own trap (R-EN4P4).
    if trap.is_some()
        && let Some(region) = &approval
    {
        trap = Some(region.clone());
    }
    if let Some(through) = layers::tab_through(window, cx)
        && walk_through(&through, trap.as_ref(), forward, every, window, cx)
    {
        return;
    }
    let start = window.focused(cx);
    let started_inside = trap
        .as_ref()
        .is_some_and(|trap| trap.contains_focused(window, cx));
    // GPUI's tab order is window-wide and knows nothing of buttons, so walk it until focus lands on a stop that
    // qualifies. The walk ends at the first stop seen twice, so it never cycles forever.
    let mut seen = vec![start.clone()];
    loop {
        apply(
            if forward { Move::Next } else { Move::Previous },
            window,
            cx,
        );
        let focused = window.focused(cx);
        let inside = trap
            .as_ref()
            .is_none_or(|trap| trap.contains_focused(window, cx));
        if inside
            && (every
                || !skip_button(focused.as_ref(), window, cx)
                || approval
                    .as_ref()
                    .is_some_and(|region| region.contains_focused(window, cx)))
        {
            return;
        }
        if seen.contains(&focused) {
            break;
        }
        seen.push(focused);
    }
    match (&trap, &start) {
        (Some(trap), _) if !started_inside => apply(Move::To(trap), window, cx),
        (_, Some(start)) => apply(Move::To(start), window, cx),
        (Some(trap), None) => apply(Move::To(trap), window, cx),
        (None, None) => recover(window, cx),
    }
}

/// Tab or Shift+Tab while focus is in a popover that lets Tab through, or on its place ([`layers::tab_through`]): walk
/// the page's order with the popover's controls standing right after its place, the order the old app had with the
/// list drawn inside the pill's element. Returns `false`, having moved nothing, when focus is in neither, and the
/// ordinary walk goes on.
///
/// GPUI's own order has the popover's controls after the whole page (overlays are painted last), so this order is
/// pieced together from GPUI's: into the popover, a step from its container, which GPUI orders just before the
/// popover's first control; out of it, its place, then GPUI's steps from there, passing over the popover's own
/// controls (they follow the place in GPUI's order too when the place is the page's last stop). So from the place,
/// Tab enters the popover's first control; from its last control, Tab reaches the control after the place; from its
/// first, Shift+Tab reaches the place; and from the place, Shift+Tab the control before it. Without a place, a step
/// out of the popover stays where GPUI put it. Buttons are skipped as `every` says, and a stop on the page outside
/// `trap` (the dialog the popover was opened in) never qualifies, as in [`walk`]. When nothing qualifies, focus stays
/// where it was.
fn walk_through(
    through: &layers::TabThrough,
    trap: Option<&FocusHandle>,
    forward: bool,
    every: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let container = &through.container;
    // A place no longer drawn has no position in the order.
    let place = through
        .place
        .as_ref()
        .filter(|place| is_drawn(place, window, cx) && !container.contains(place, window));
    let on_place = place.is_some_and(|place| place.contains_focused(window, cx));
    if !on_place && !container.contains_focused(window, cx) {
        return false;
    }
    // A stop in the popover qualifies whatever the trap is: the trap is a layer below the popover (the dialog it was
    // opened in), and the layer manager draws each layer apart, so the dialog's container never contains the
    // popover's controls.
    let qualifies = |window: &Window, cx: &App| {
        (container.contains_focused(window, cx)
            || trap.is_none_or(|trap| trap.contains_focused(window, cx)))
            && (every || !skip_button(window.focused(cx).as_ref(), window, cx))
    };
    let start = window.focused(cx);
    let mut seen = vec![start.clone()];
    // Walking the popover's own controls, until a step leaves them; then the page's, from the place.
    let mut in_popover = !on_place || forward;
    if on_place && forward {
        apply(Move::To(container), window, cx);
    }
    loop {
        apply(
            if forward { Move::Next } else { Move::Previous },
            window,
            cx,
        );
        let inside = container.contains_focused(window, cx);
        if in_popover && !inside {
            in_popover = false;
            // The walk on the page is a cycle of its own, from where it leaves the popover: the stops seen so far are
            // the popover's, and GPUI orders them after the whole page, so a walk that has to wrap past the page's
            // end (the place the page's last stop, or nothing after it qualifying) passes them again before it gets
            // round, and would otherwise stop there as if it had come full circle.
            seen.clear();
            if let Some(place) = place {
                apply(Move::To(place), window, cx);
                // Backward, the place is the first stop out of the popover; forward, the next step leaves it.
                if !forward && qualifies(window, cx) {
                    return true;
                }
                seen.push(window.focused(cx));
                continue;
            }
        }
        // On the page, the popover's controls are passed over: they stand after the place, already walked or not yet
        // reached.
        if in_popover == inside && qualifies(window, cx) {
            return true;
        }
        let focused = window.focused(cx);
        if seen.contains(&focused) {
            break;
        }
        seen.push(focused);
    }
    if let Some(start) = &start {
        apply(Move::To(start), window, cx);
    }
    true
}

/// Buttons the restricted Mac Tab order normally skips, including in popovers.
/// [`walk`] makes an exception for stops within the starting approval region.
fn skip_button(focused: Option<&FocusHandle>, window: &Window, cx: &App) -> bool {
    matches!(
        focused.and_then(|handle| control_kind(handle, window, cx)),
        Some(ControlKind::Button(button)) if !button.always_tab
    )
}

/// The most recent draw decides a control's kind. Callers checking a remembered handle must also check that
/// this frame still draws it, since the position records outlive the controls.
fn control_kind(handle: &FocusHandle, window: &Window, cx: &App) -> Option<ControlKind> {
    let weak = handle.downgrade();
    state(window, cx)?
        .read(cx)
        .controls
        .iter()
        .find(|entry| entry.control == weak)
        .map(|entry| entry.kind)
}

/// Inspect the same mark used by approval recovery, including on a button outside the Tab order.
#[cfg(test)]
pub(crate) fn is_destructive(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    control_kind(handle, window, cx).is_some_and(ControlKind::destructive)
}

/// A card dialog over an ordinary editor preserves its normal return unless that
/// destination would immediately lose work. Carry that distinction through the
/// first frame, when an opener still drawn at close can disappear or start discarding work.
struct CardReturn {
    target: WeakFocusHandle,
    check_discard: bool,
}

/// A disappearing button normally passes focus to the editor during render.
/// On the first frame back from a card, leave that move to the coordinator
/// so it can choose a destination where Enter cannot send a draft.
pub(crate) fn pending_card_return(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    state(window, cx).is_some_and(|state| {
        state
            .read(cx)
            .card_return
            .as_ref()
            .is_some_and(|returned| returned.target == handle.downgrade())
    })
}

/// Let tests distinguish a changed action on the same button from a replacement button.
#[cfg(test)]
pub(crate) fn discards_immediately(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    discards(handle, window, cx)
}

/// A danger button that asks first still qualifies for ordinary dialog return.
fn discards(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    matches!(control_kind(handle, window, cx), Some(ControlKind::Button(button)) if button.discards)
}

/// A control was pressed with the pointer: focus it where a click focuses controls (Linux), leave focus alone where it
/// does not (macOS). [`track`] calls this for [`OnPress::Control`] elements.
fn pressed(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    if click_focuses_controls(cx) && allow_external_focus(handle, window, cx) {
        apply(Move::To(handle), window, cx);
    }
}

/// Whether `press` already gave focus to something inside `element`, the [`OnPress::Focus`] element it reached, so that
/// element must leave focus where it is: `before` is what held focus as the press began. The press was taken when focus
/// is now inside the element and either moved there while the press was handled (GPUI Kit's text field focuses itself
/// on mouse-down; on Linux a button does on a primary press), or the press landed on the control that already holds
/// focus and is one this press focuses (a second click into a focused field, to place the caret; a button only for a
/// primary press where clicks focus controls, since a press of any other mouse button focuses none). Anything else is
/// a press on the element's empty space, and a right press on a focused button inside a dialog that takes focus moves
/// it to the dialog, as a primary press on a macOS button does.
///
/// Inside, because focus can also move elsewhere during the same press: GPUI runs every capture listener before any
/// bubble listener, and an open menu's or anchored question's press-outside close is a capture listener, which returns
/// focus to the menu's opener before the pressed element sees the press. A click into the terminal while a menu is
/// open must still focus the terminal. For the same reason a move that a closing layer made during this very press
/// (focus going back to the menu's opener, [`return_to`]) is not the press being taken: a press on a dialog's empty
/// space while a select's list inside the dialog is open closes the list and returns focus to the select, and the
/// dialog must still take focus as it does from any press on its empty space. Before that exception the dialog left
/// focus on the select, a press on empty space that acted as a press on the control.
///
/// Decided by what focus did rather than by whether the press was marked: GPUI's mark, a prevented default, is also
/// what [`track`] sets on every control to keep GPUI from focusing it, including a macOS button that a press leaves
/// unfocused, and a press on such a button falls through to the element around it, as a click on a button that takes
/// no focus did in WebKit. So no mark can tell a press a control took from one it did not, and every kind of control
/// is covered here rather than each wrapper having to remember to mark its presses.
///
/// Use bounds from the frame the user pressed on. Outside the Tab order only the first rule applies,
/// even for buttons recorded for their danger mark.
fn press_was_taken(
    element: &FocusHandle,
    before: Option<&FocusHandle>,
    press: &MouseDownEvent,
    window: &Window,
    cx: &App,
) -> bool {
    if !element.contains_focused(window, cx) {
        return false;
    }
    let now = window.focused(cx);
    let state = state(window, cx);
    // Focus a closing layer handed back during this press is where the press found it, not where the press put it.
    let handed_back = state.as_ref().is_some_and(|state| {
        state
            .read(cx)
            .returned
            .as_ref()
            .is_some_and(|(mark, place)| {
                *mark == Mark::take(cx) && place.upgrade().as_ref() == now.as_ref()
            })
    });
    if now.as_ref() != before && !handed_back {
        return true;
    }
    let (Some(now), Some(state)) = (now, state) else {
        return false;
    };
    if !now.tab_stop {
        return false;
    }
    let click_focuses = press.button == MouseButton::Left && click_focuses_controls(cx);
    state.read(cx).controls.iter().any(|entry| {
        entry.bounds.contains(&press.position)
            && (entry.kind == ControlKind::Field || click_focuses)
            && entry.control.upgrade().as_ref() == Some(&now)
    })
}

/// The pointer moved onto `item`, a control in a menu: it takes the menu's highlight, which is keyboard focus, so Up,
/// Down and Enter go on from where the pointer is. R-9GM3R: "A dropdown or context menu has one highlight, set by
/// whichever moved last (pointer or keys)". A menu item calls this when the pointer moves over it, on every platform
/// (the click rule in [`track`] is about presses, not this).
///
/// Only inside the topmost layer: a pointer crossing a menu that is covered, or the page behind an open menu, never
/// takes focus out of the layer on top. Pointer movement is not a press, so it does not count as the user moving on,
/// and it leaves [`last_input_was_keyboard`] alone; the move is recorded as the pointer's, so the item's help stays the
/// pointer's ([`focus_came_by_keyboard`]).
pub fn highlight(item: &FocusHandle, window: &mut Window, cx: &mut App) {
    let Some(top) = layers::top_container(window, cx) else {
        return;
    };
    if top.contains(item, window) && !item.is_focused(window) {
        apply(Move::To(item), window, cx);
        if let Some(state) = state(window, cx) {
            let shown = Rc::new(Cell::new(false));
            state.update(cx, |state, _| {
                state.pointer_landing = Some(PointerLanding {
                    control: item.downgrade(),
                    shown: shown.clone(),
                });
            });
            crate::prompt::when_shown(window, move |_, _| shown.set(true));
        }
    }
}

/// A keyboard activation can use the pointer's latest menu highlight once a frame has shown it.
/// Keyboard navigation clears that pointer landing and keeps its ordinary sequence of keys.
pub(crate) fn menu_highlight_shown(window: &Window, cx: &App) -> bool {
    state(window, cx).is_none_or(|state| {
        state
            .read(cx)
            .pointer_landing
            .as_ref()
            .is_none_or(|landing| {
                landing.shown.get() || landing.control.upgrade() != window.focused(cx)
            })
    })
}

/// Focus `handle` because a layer just opened and it is where that layer starts (the layer manager calls this).
///
/// Nothing is scrolled into view: the layer has not been drawn yet, so its start has no position to scroll to.
///
/// The layer can take fresh presses immediately (R-B6QNX), even if the user is still holding a key the guard took.
pub(crate) fn enter_layer(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    // A missing start control needs recovery in this layer, even before its first frame. Keep the
    // page origin for the trip back through the card that opened it.
    if let Some(state) = state(window, cx) {
        state.update(cx, |state, _| state.on_card = false);
    }
    if let Some(moved) = installed_mut::<MovedOn>(cx) {
        match &mut moved.closing {
            Some(Closing::Key { fresh_presses, .. }) => *fresh_presses = false,
            Some(Closing::AutoClosed { at, caught }) => {
                moved.closing = caught.take().map(|press| Closing::Key {
                    press,
                    at: *at,
                    fresh_presses: false,
                    voice_escape: false,
                });
            }
            None => {}
        }
    }
    apply(Move::To(handle), window, cx);
}

/// Put focus on `handle` with none of the coordinator's checks. Test builds only, for tests that need focus where no
/// keyboard or pointer path leaves it (on a dialog another layer covers, on nothing at all, or on a control outside an
/// open dialog). This deliberately bypasses the guard on real accessibility requests.
#[cfg(test)]
pub(crate) fn force_focus(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    apply(Move::To(handle), window, cx);
}

/// Where focus goes when a dialog or menu closes with focus inside it. Its opener chooses
/// ([`crate::layers::Dialog::returns_to`], [`crate::layers::Popover::returns_to`]); the variants below say "dialog"
/// for both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReturnTo {
    /// R-EN4P4 applies because a card's dialog exposed a question or menu.
    /// Openers must not request this directly. Only the close knows what is still underneath.
    Safe,
    /// A dialog or warning opened from an approval card over an ordinary editor or page.
    /// Only the layer manager knows its origin. Keep safe openers, even on the card.
    CardDialog,
    /// What held focus when the dialog opened: R-DK175, "Closing something the user opened returns focus to where it
    /// was before it opened". Every dialog but those below.
    Opener,
    /// The button that opened the dialog (Settings' gear, Add host, a session row's menu toggle), named by its opener.
    /// Closing still returns focus to where it was before the dialog opened (R-DK175, R-60DWB), so the button gets it
    /// back only when it held focus then: reached with Tab, or clicked where a click focuses it (Linux). On macOS a
    /// click leaves a button unfocused, and closing returns focus to whatever held it before the click (the terminal,
    /// say), exactly as [`ReturnTo::Opener`] would. The one other case that lands on the button is focus resting on it
    /// as the dialog closes, which only a popover that lets Tab through allows (Escape on the tunnel pill while its
    /// list is open, [`crate::layers::Popover::tab_through`]): focus stays where it is.
    ///
    /// The name exists for what else it carries. The layer manager reads it as a popover's place in the page's Tab
    /// order (the tunnel list's pill) and as a submenu's trigger, and it tells this module which control must never
    /// come back as the fallback: a named control that held focus as the dialog opened but is no longer drawn inside
    /// the topmost layer that holds focus once the dialog has closed (or on the page, when no such layer is left), say
    /// a row's ⋯ whose row went, makes focus recover as from a control that vanished, not land on a handle only the
    /// name keeps alive. Nothing focuses the button before the dialog opens: that move would cost a whole-window
    /// refresh, and the coordinator refuses it from inside another dialog.
    ///
    /// Until 2026-12 this returned focus to the button on every platform, as the old app did (`RETURN_FOCUS`); the
    /// spec tree's decision on R-DK175 dropped that for macOS clicks.
    Control(FocusHandle),
    /// The control the opener names, however the layer closes and whatever held focus when it opened, for a question
    /// about a control other than the one that asked it: the Templates dialog's leave question, which returns focus to
    /// the name field when focus was outside the editor (R-1AB5B, R-DK175,
    /// [`crate::prompt::Question::returns_to`]). Not for a dialog or menu returning focus to the button that opened it:
    /// that is [`ReturnTo::Control`]. The bulk Stop and Delete question returned to the marked bar's ⋯ this way until
    /// R-0Q647 came under R-DK175.
    ///
    /// The control only when it is drawn inside the topmost layer that holds focus once the layer has closed, or on the
    /// page when no such layer is left; otherwise it falls back to [`ReturnTo::Opener`], and when what held focus then
    /// is the named control itself, focus recovers as from a control that vanished.
    Always(FocusHandle),
    /// Home as it is when the dialog closes (the selected session's terminal), whatever held focus when it opened. For
    /// a dialog R-JV4T2 sends back to the terminal however it closes: the Rename editor opened with its shortcut, which
    /// may have been pressed while a row reached with Tab held focus.
    ///
    /// Home only once no other layer that holds focus is left open, since focus never leaves a dialog for the page
    /// behind it; with such a layer still open, or with no home, it falls back to [`ReturnTo::Opener`]. A home the
    /// frame on screen does not draw gets focus once a frame draws it, with focus on the window's root until then.
    Home,
    /// [`ReturnTo::Home`] when the user dismisses the layer (Escape, through the layer manager's dismissal), and
    /// [`ReturnTo::Opener`] when it closes any other way (an answer, a press outside a question, its subject going).
    /// R-M8STH, for the session header's Stop, Restart, Replace and Delete questions: "Escape cancels the session
    /// header's … question and returns focus to the terminal", while every other close returns focus to where it
    /// was before it opened.
    HomeOnEscape,
}

/// Which handoff R-B6QNX applies to a layer returning focus. The layer manager knows why it closed.
pub(crate) enum CloseGuard {
    Normal,
    HeldOnly,
    AutoClosed,
}

/// Return focus where `target` says because a layer closed, `opener` being what held focus when it opened, or recover
/// if that is gone (the layer manager calls this). `opener_on_card` selects R-EN4P4 even after the opener has gone.
/// [`ReturnTo::Safe`] requires the same safe order regardless of the opener's location or survival.
/// The layer below can name `instead` for a lost opener ([`layers::return_instead_to`]). Coming back from
/// a card, it must be harmless and the layer's own surviving safe control gets first refusal (R-EN4P4).
/// Arm R-B6QNX here, even if recovery will find the new session only on the next frame.
pub(crate) fn return_to(
    target: ReturnTo,
    opener: Option<&WeakFocusHandle>,
    opener_on_card: bool,
    instead: Option<&WeakFocusHandle>,
    guard: CloseGuard,
    window: &mut Window,
    cx: &mut App,
) {
    match guard {
        CloseGuard::AutoClosed if !layers::focus_layer_open(window, cx) => {
            let at = cx.background_executor().now();
            if let Some(moved) = installed_mut::<MovedOn>(cx) {
                let caught = moved.last_press.as_ref().map(|(press, _)| press.clone());
                moved.closing = Some(Closing::AutoClosed { at, caught });
            }
        }
        CloseGuard::Normal => note_closing(false, window, cx),
        CloseGuard::HeldOnly | CloseGuard::AutoClosed => note_closing(true, window, cx),
    }
    // A layer closing with focus returned ends any pending move made in it, also when focus returns through recovery
    // below, which would keep it.
    // So does it end a recovery preference asked in it: recovery after the close is in the layer below.
    if let Some(state) = state(window, cx) {
        state.update(cx, |state, _| {
            state.retained_focus.set(None);
            state.pending = None;
            state.preferred = None;
        });
    }
    let opener = opener.and_then(WeakFocusHandle::upgrade);
    let card_dialog = target == ReturnTo::CardDialog;
    let mut safe = target == ReturnTo::Safe;
    let (named, undrawn) = match target {
        // A mouse press can leave the prior control focused until the dialog opens. Keyboard entry
        // instead leaves the card as opener, so use the surface's memory of focus before that visit.
        ReturnTo::Safe => {
            let prior = opener.clone().filter(|_| !opener_on_card);
            (
                card_return_target(
                    prior,
                    instead.and_then(WeakFocusHandle::upgrade),
                    window,
                    cx,
                ),
                None,
            )
        }
        // A home the frame on screen does not draw takes no focus (see [`drawn_home`]): focus waits on the root and
        // goes home with the frame that draws it ([`settle_home`]). Returning to the opener instead would leave focus
        // on, say, a row reached with Tab, which nothing later corrects. Only a window with no home at all falls back
        // to the opener.
        ReturnTo::Home if !layers::focus_layer_open(window, cx) => match home(window, cx) {
            Some(_) => (resting_place(window, cx), None),
            None => (None, None),
        },
        // R-DK175: the button that opened the layer is where focus was before it opened only if it held focus then.
        // A macOS click focuses no button, so closing a layer opened that way returns to the opener, which is whatever
        // held focus before the click. Focus resting on the button now (Escape on a tab-through popover's place) stays.
        ReturnTo::Control(control)
            if opener.as_ref() != Some(&control) && !control.is_focused(window) =>
        {
            (None, None)
        }
        // `contains` reads the frame on screen, which still has the closed layer over the one below it. With no layer
        // left, the control must still be drawn on the page.
        ReturnTo::Control(control) | ReturnTo::Always(control)
            if match layers::top_container(window, cx) {
                Some(top) => top.contains(&control, window),
                None => is_drawn(&control, window, cx),
            } =>
        {
            (Some(control), None)
        }
        ReturnTo::Control(control) | ReturnTo::Always(control) => (None, Some(control)),
        // The layer manager turns `HomeOnEscape` into `Home` or `Opener` before it gets here; reaching here unturned,
        // it was not a dismissal.
        ReturnTo::Home | ReturnTo::Opener | ReturnTo::HomeOnEscape | ReturnTo::CardDialog => {
            (None, None)
        }
    };
    // A named control found not drawn is no fallback either, also when it is what held focus as the layer opened (the
    // click that opened a menu focused its toggle, on Linux, and then the toggle's row went). The name holds a strong
    // handle, which keeps that weak opener alive after the control's own state is gone, so focus would land on a
    // control that dies once the closed layer is dropped. GPUI reports focus lost only on a frame that goes from
    // drawing the focused element to not drawing it, and the frame on screen at the close may already lack it (a row's
    // removal closes its menu after the frame that drew neither), so nothing would report it.
    let opener = opener.filter(|opener| undrawn.as_ref() != Some(opener));
    let instead = instead
        .and_then(WeakFocusHandle::upgrade)
        .filter(|instead| {
            layers::top_container(window, cx).is_some_and(|top| top.contains(instead, window))
        });
    // Pass over an undrawn opener for a card dialog, a named replacement or an opener on a card. An
    // ordinary close leaves it to recovery: the frame on screen drew focus in the closing layer, so the next frame
    // reports the loss, and recovery takes the closest control. A card that is still drawn may be about to go
    // too. `apply` remembers where focus went before the next frame, so that loss also follows R-EN4P4.
    let opener = opener.filter(|opener| {
        (!card_dialog && !opener_on_card && instead.is_none()) || is_drawn(opener, window, cx)
    });
    if !safe && opener_on_card && opener.is_none() && named.is_none() {
        return_from_card(instead, window, cx);
        reveal_focused(window, cx);
        return;
    }
    // A safe return has already considered both fallbacks. Never try them again without the safety check.
    let place = if safe {
        named
    } else {
        named.or(opener).or_else(|| instead.clone())
    };
    let place = if card_dialog
        && place
            .as_ref()
            .is_some_and(|handle| discards(handle, window, cx))
    {
        safe = true;
        card_return_target(place, instead.clone(), window, cx)
    } else {
        place
    };
    match place {
        // If it is no longer drawn but the frame on screen drew it, GPUI reports the focus as lost on the next frame and
        // [`recover_lost_focus`] runs then. A control the frame on screen already lacks is not reported when that frame drew no
        // focus either, which is why the named control above must not come back as the opener.
        Some(place) => {
            // Noted for [`press_was_taken`]: a press that closed the layer did not give focus to `place`.
            if let Some(state) = state(window, cx) {
                let mark = Mark::take(cx);
                state.update(cx, |state, _| {
                    state.returned = Some((mark, place.downgrade()));
                    state.card_return =
                        (opener_on_card || safe || card_dialog).then(|| CardReturn {
                            target: place.downgrade(),
                            check_discard: card_dialog && !opener_on_card && !safe,
                        });
                });
            }
            apply(Move::To(&place), window, cx);
            // The update that takes `place` away may be applied but not drawn yet when a click closes the layer. The
            // next frame then loses `place`, and recovery must still go to the control named for that.
            if let Some(instead) = instead {
                let chosen = Mark::take(cx);
                if opener_on_card && !safe {
                    // A card is outside every layer, so the in-layer move would refuse this handoff.
                    if let (Some(state), Some(layer)) =
                        (state(window, cx), layers::top_container(window, cx))
                    {
                        prefer_recovery(&state, &layer, &instead, &chosen, cx);
                    }
                } else {
                    recover_in_layer_to(&instead, &chosen, window, cx);
                }
            }
        }
        None => recover_checking_discard(card_dialog, window, cx),
    }
    reveal_focused(window, cx);
}

/// A control vanished, possibly before we could undo a stray focus request. A press on the page's empty
/// space goes straight to [`recover`] instead, even if the card had focus.
fn recover_lost_focus(window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx)
        .filter(|state| state.read(cx).on_card || state.read(cx).card_return.is_some())
    else {
        recover(window, cx);
        return;
    };
    if state
        .read(cx)
        .card_return
        .as_ref()
        .is_some_and(|returned| returned.check_discard)
    {
        recover_checking_discard(true, window, cx);
        return;
    }
    // R-613A0. The caller reveals the chosen control once the frame has supplied its position.
    if state.read(cx).card_return.is_none()
        && last_input_was_keyboard(window, cx)
        && let Some(target) = layers::approval_landing(window, cx)
    {
        apply(Move::Recover(&target), window, cx);
    } else {
        return_from_card(None, window, cx);
    }
}

/// Escape gives the keyboard back without answering or dismissing anything (R-P1QYF).
pub(crate) fn leave_approval_card(window: &mut Window, cx: &mut App) {
    note_closing(false, window, cx);
    return_from_card(None, window, cx);
    reveal_focused(window, cx);
}

/// The editor knows which field leaves Enter harmless. The coordinator knows which layer
/// owns focus. Neither the opening control nor the closest button necessarily fits both.
struct CardFallback {
    target: WeakFocusHandle,
    named_only: bool,
}

/// Home can forward Enter to Submit. The question frame or transcript stop is safe
/// while this same chat owns home and draws it for that purpose. Retire the association
/// with the presentation, even when the view retains both focus handles.
struct CardHome {
    home: WeakFocusHandle,
    frame: WeakFocusHandle,
}

/// The active editor supplies this alternative while drawing. Passing home itself
/// marks an empty chat, whose draft may change before the next frame. Ordinary
/// session selection still takes the user to the active field, body or Submit.
pub(crate) fn card_home(
    home: &FocusHandle,
    frame: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let registration = window.use_keyed_state(frame, cx, |_, _| CardHome {
        home: home.downgrade(),
        frame: frame.downgrade(),
    });
    state.update(cx, |state, _| {
        state.card_home = Some(registration.downgrade())
    });
}

/// Register one neutral destination while drawing an editor that can discard writing.
/// Element state retires the registration even if the next page reuses the same field.
/// A cached draw retains it just as it retains the control's focus handle.
pub(crate) fn card_fallback(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    register_card_target(handle, false, window, cx);
}

/// A named replacement can precede an editor's fallback only when the editor knows
/// that Enter on it is harmless. This does not make it a default for any other return.
pub(crate) fn card_replacement(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    register_card_target(handle, true, window, cx);
}

/// Associate the guarantee with this presentation, including when a view is cached.
fn register_card_target(handle: &FocusHandle, named_only: bool, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    window.use_keyed_state(handle, cx, |_, cx| {
        let registration = cx.weak_entity();
        state.update(cx, |state, _| {
            state.card_fallbacks.retain(|old| old.upgrade().is_some());
            state.card_fallbacks.push(registration);
        });
        CardFallback {
            target: handle.downgrade(),
            named_only,
        }
    });
}

/// A page can show unrelated editors at once. Only a group containing the skipped
/// control may intercept a return home. A modal editor instead owns its whole layer.
/// If several still qualify, the last registered wins, since an editor opened inside another
/// normally registers after it.
fn editor_return(
    named: Option<&FocusHandle>,
    eligible: impl Fn(&FocusHandle) -> bool,
    window: &Window,
    cx: &App,
) -> Option<FocusHandle> {
    state(window, cx)?
        .read(cx)
        .card_fallbacks
        .iter()
        .filter_map(|entry| {
            let entry = entry.upgrade()?;
            let registration = entry.read(cx);
            let handle = registration.target.upgrade()?;
            (!registration.named_only || named == Some(&handle)).then_some(handle)
        })
        .filter(|handle| {
            eligible(handle)
                && !control_kind(handle, window, cx).is_some_and(ControlKind::destructive)
        })
        // On a tie this takes the last one.
        .max_by_key(|handle| Some(handle) == named)
}

/// Return from an approval card (R-EN4P4). Proximity alone could pick Delete even though the user left the
/// question on Cancel. Never remember the container as a control either. Enter on it can confirm (R-JM7S7).
/// R-BTVHC keeps the container fallback unreachable for a drawn question, even while an answer is in flight.
fn return_from_card(instead: Option<FocusHandle>, window: &mut Window, cx: &mut App) {
    if let Some(target) = card_return_target(None, instead, window, cx) {
        apply(Move::Recover(&target), window, cx);
    }
}

/// The same candidates serve a card leaving and a dialog closing. A close also has the exact
/// pre-click focus and needs the chosen handle for the next frame's loss check.
fn card_return_target(
    prior: Option<FocusHandle>,
    instead: Option<FocusHandle>,
    window: &mut Window,
    cx: &mut App,
) -> Option<FocusHandle> {
    let Some(container) = layers::top_container(window, cx) else {
        let previous = prior.or_else(|| {
            state(window, cx).and_then(|state| state.read(cx).pre_card_focus.as_ref()?.upgrade())
        });
        if let Some(control) = previous
            && is_drawn(&control, window, cx)
        {
            let kind = control_kind(&control, window, cx);
            if !kind.is_some_and(ControlKind::destructive) {
                // Escape can restore a control that only the old frame still draws.
                // Prepaint will already see focus off the card when that control goes.
                remember_page_return(&control, window, cx);
                return Some(control);
            }
            if let Some(group) =
                editor_return(None, |group| group.contains(&control, window), window, cx)
            {
                remember_page_return(&group, window, cx);
                return Some(group);
            }
        }
        return card_resting_place(window, cx);
    };
    // The covering layer's fallback arrives directly if the opener was already gone at close, or through
    // the one-frame preference if focus went back to the card just before it disappeared (R-RW94D).
    let instead = instead.or_else(|| preferred_target(&container, window, cx));
    let [previous, default] = layers::approval_return_controls(window, cx);
    let safe = |control: &FocusHandle| {
        control != &container
            && container.contains(control, window)
            && !control_kind(control, window, cx).is_some_and(ControlKind::destructive)
    };
    // If the editor supplies a neutral target, a replacement or neighbor such as Save
    // cannot stand in for it. Still honor a safe control the user actually left.
    let target = prior
        .filter(safe)
        .or_else(|| previous.filter(safe))
        .or_else(|| {
            editor_return(
                instead.as_ref(),
                |handle| handle != &container && container.contains(handle, window),
                window,
                cx,
            )
        })
        .or_else(|| instead.filter(safe))
        .or_else(|| default.filter(safe))
        .or_else(|| closest_control(&container, |kind| !kind.destructive(), window, cx))
        .unwrap_or(container);
    Some(target)
}

/// An opener that vanished leaves the same risk as one we skipped. Enter at ordinary
/// chat home can submit a prompt or an answer. Use the neutral stop drawn for that
/// chat, never a stale registration from a different session (R-EN4P4).
fn card_resting_place(window: &Window, cx: &mut App) -> Option<FocusHandle> {
    // Only an empty chat needs to wait for a draft that could arrive with
    // an upload before redraw. A terminal needs its very next key, even
    // one dispatched before settle_home runs.
    let target = drawn_home(window, cx)
        .and_then(|home| match chat_return(&home, window, cx) {
            None => Some(home),
            Some(target) if target != home => Some(target),
            Some(_) => None,
        })
        .or_else(|| root_handle(window, cx))?;
    remember_page_return(&target, window, cx);
    Some(target)
}

/// A question frame can itself disappear before the return settles. Keep
/// the same one-frame protection for that fallback as for the original control.
/// A newer focus move supersedes it in `remember_focus`.
fn remember_page_return(target: &FocusHandle, window: &Window, cx: &mut App) {
    if let Some(state) = state(window, cx) {
        state.update(cx, |state, _| {
            state.card_return = Some(CardReturn {
                target: target.downgrade(),
                check_discard: true,
            });
        });
    }
}

/// Only the chat that owns the drawn home can override it. A terminal
/// must not inherit a registration from a previously selected chat.
fn chat_return(home: &FocusHandle, window: &Window, cx: &App) -> Option<FocusHandle> {
    if let Some(registration) =
        state(window, cx).and_then(|state| state.read(cx).card_home.as_ref()?.upgrade())
        && registration.read(cx).home.upgrade().as_ref() == Some(home)
        && let Some(frame) = registration.read(cx).frame.upgrade()
        && is_drawn(&frame, window, cx)
    {
        return Some(frame);
    }
    None
}

/// Ordinary recovery, including a control vanishing *inside* a dialog (for a card, see [`return_from_card`]).
/// Focus goes home with no layer open. In the topmost layer it goes to the closest remaining control (R-KR9GC),
/// or the container if none is left. A [`recover_in_layer_to`] preference that still holds overrides that choice
/// for the frame it speaks for.
///
/// It scrolls nothing into view itself, because a press on the page's empty space recovers too and a pointer press
/// never scrolls; the keyboard and app paths that recover call [`reveal_focused`] afterwards.
fn recover(window: &mut Window, cx: &mut App) {
    recover_checking_discard(false, window, cx);
}

/// A vanished opener can leave Cancel closest to the card dialog. Check the same
/// candidate ordinary recovery would pick, preserving a harmless neighbor.
fn recover_checking_discard(check_discard: bool, window: &mut Window, cx: &mut App) {
    if let Some(container) = layers::top_container(window, cx) {
        let target = preferred_target(&container, window, cx)
            .or_else(|| closest_control(&container, |_| true, window, cx))
            .unwrap_or(container);
        if check_discard && discards(&target, window, cx) {
            return_from_card(None, window, cx);
        } else {
            apply(Move::Recover(&target), window, cx);
        }
    } else {
        let target = if check_discard {
            card_resting_place(window, cx)
        } else {
            resting_place(window, cx)
        };
        if let Some(resting) = target {
            apply(Move::Recover(&resting), window, cx);
        }
    }
}

/// The focus handle of a control drawn under `key` (keyed element state, so it lives as long as the control is drawn in
/// consecutive frames). A tab stop: controls are reached with Tab. `key` must differ from the control's own element id,
/// because GPUI keys element state by path and type.
pub fn control_handle(key: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(key, cx, |_, cx| {
            ControlFocus(cx.focus_handle().tab_stop(true))
        })
        .read(cx)
        .0
        .clone()
}

/// A control's focus handle, kept in its element state.
struct ControlFocus(FocusHandle);

/// Whether `handle` shows the keyboard focus ring: it holds focus and the user's last press was a key
/// ([`last_input_was_keyboard`]), as the old `:focus-visible` (a ring for the keyboard user who cannot see where they
/// are, not on every click).
pub fn shows_ring(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window) && last_input_was_keyboard(window, cx)
}

/// Whether the user's latest press in `window` was a key rather than a mouse button: the old app's `:focus-visible`
/// rule, which says whether focus shows its ring ([`shows_ring`]) and, with [`focus_came_by_keyboard`], whether focus
/// landing on a control shows that control's hover help. Farhelm code asks this, never GPUI's
/// `Window::last_input_was_keyboard`.
///
/// GPUI's flag answers another question. It turns false on any pointer movement, so a keyboard user who nudged the
/// mouse lost the ring at once, while the help their Tab had shown stayed up. The old app's ring went away on a press,
/// never on pointer movement, and so does this: a key-down sets it ([`note_press`]), a press of any mouse button clears
/// it ([`root`]), and pointer movement, the wheel and a modifier pressed alone leave it as it was. It starts false, as
/// GPUI's does, so nothing shows a ring before the first key. GPUI's own uses of its flag (hiding hover styles while
/// the keyboard is in use, its `focus_visible` styles) are left to it; the migration's orchestrator chose this over a
/// GPUI patch on 2026-11-16.
pub fn last_input_was_keyboard(window: &Window, cx: &App) -> bool {
    state(window, cx).is_some_and(|state| state.read(cx).keyboard)
}

/// When this window last received a mouse or keyboard press, on the same clock that drives the GUI's deadlines.
pub(crate) fn last_activity(window: &Window, cx: &App) -> Option<Instant> {
    state(window, cx).and_then(|state| state.read(cx).last_activity)
}

/// Wake the update readout on the next press in this window. The newest waiter owns the single slot.
pub(crate) fn on_next_activity(
    window: &Window,
    cx: &mut App,
    wake: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    if let Some(state) = state(window, cx) {
        state.update(cx, |state, _| state.activity_waiter = Some(Box::new(wake)));
    }
}

/// Whether focus in `window` counts as the keyboard's for hover help ([`layers::focus_drawn`]): the user's latest press
/// was a key, and the pointer did not put focus where it is. A menu item the pointer highlights after keyboard use
/// still shows its ring, as the old scripted focus matched `:focus-visible` then, but its help stays the pointer's, as
/// the old `tooltip.js` told that focus apart from the keyboard's (`menu-focus.js` at `24bc0580`).
pub fn focus_came_by_keyboard(window: &Window, cx: &App) -> bool {
    let Some(state) = state(window, cx) else {
        return false;
    };
    let state = state.read(cx);
    let by_pointer = state
        .pointer_landing
        .as_ref()
        .and_then(|landing| landing.control.upgrade());
    state.keyboard && by_pointer != window.focused(cx)
}

/// Record whether the user's latest press in `window` was a key, for [`last_input_was_keyboard`]. A change redraws the
/// window: rings and focus help read the flag as the frame is drawn, and GPUI redraws only when its own flag changes,
/// which a mouse press after a pointer move does not do. Any press updates the window's activity time, regardless of
/// whether it changes its last-input kind. Run the activity wake outside the coordinator and the dispatch stack.
fn note_input(keyboard: bool, window: &mut Window, cx: &mut App) {
    let Some(state) = state(window, cx) else {
        return;
    };
    let now = cx.background_executor().now();
    let (was, waiter) = state.update(cx, |state, _| {
        state.last_activity = Some(now);
        (
            std::mem::replace(&mut state.keyboard, keyboard),
            state.activity_waiter.take(),
        )
    });
    if let Some(wake) = waiter {
        window.defer(cx, wake);
    }
    if was != keyboard {
        window.refresh();
    }
}

/// What breaks the focus rules (R-8GH0R) in `window` right now, if anything: exactly one element holds focus (GPUI
/// holds at most one, so this checks that something does), the frame on screen draws it, and with a layer open that
/// keeps Tab in (a dialog, a menu, a question over the page) it is inside the topmost one, a layer opened above it, or
/// an approval card. The test harness runs this after every step.
///
/// Focus on an element the frame does not draw is the dead-keys state [`drawn_home`] describes: it holds focus in
/// GPUI's eyes, yet no key reaches Farhelm's bindings. That check holds only once the frame after a focus move is
/// drawn, as it is between test steps: inside an update, a move to a control the next frame will draw (a layer's
/// start) is not drawn yet.
pub fn invariant_violation(window: &Window, cx: &App) -> Option<String> {
    if state(window, cx).is_some() {
        match window.focused(cx) {
            None => return Some("nothing holds focus".to_string()),
            Some(focused) if !is_drawn(&focused, window, cx) => {
                return Some(
                    "focus is on an element the frame on screen does not draw".to_string(),
                );
            }
            Some(_) => {}
        }
    }
    (!layers::focus_is_where_layers_allow(window, cx)).then(|| {
        "a layer that keeps Tab inside it is open but focus is outside it, every layer above it and the approval \
         region"
            .to_string()
    })
}
