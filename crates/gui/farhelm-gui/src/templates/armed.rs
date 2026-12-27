//! The armed quick-launch sequence in the window: the prefix that arms it, the keys it takes, the pill it shows, what
//! cancels it, and what Enter does with it.
//!
//! `CONTRACT/templates-quick-launch.md`, with R-NJ651 for the prefix and R-KD04V for the reset. The model,
//! with no GPUI types, is [`super::sequence`]; this module turns GPUI's key events into its inputs and draws it. Ported
//! from the old app's armed listener, key classifier and context rule (`assets/template-shortcuts.js`) and its
//! indicator (`LaunchSequenceIndicator` in `launch_sequence.rs`) at reference commit `24bc0580`. The old listener's
//! relays, press snapshots and generation fences are not ported: GPUI hands keys over in order on one thread, and the
//! sequence's own copy of the bindings is what the pill shows and Enter reads.
//!
//! Here's the TLDR:
//!
//! - **The prefix** ([`begin`], the main view's handler of `BeginSequence`) arms a sequence with a copy of the ⚡ mark
//!   and number keys as the store holds them, unless a dialog keeps the keyboard or the window is inert. Text fields
//!   keep the chord (`actions.rs`, `TEXT_FIELD_KEYS`, and GPUI Kit's own Cut on a Mac), except the launcher's with
//!   nothing selected, which dispatch the prefix's action themselves (`launcher::view::launcher_input`), while a
//!   focused terminal hands it on, since it is an app shortcut there.
//! - **A busy page** uses the same capture and pill to explain the refusal. Only Enter or Escape ends it by key,
//!   and neither runs anything. The user may already be typing a name into what looks like a normal sequence.
//! - **The capture.** While armed, the actions module's key capture slot hands every key-down here first, ahead of the
//!   terminal, the bindings and the number-key rows. For accepted sequences, [`classify`] sorts the keys.
//!   Sequence keys feed the model. Escape and a second prefix cancel. Enter resolves the sequence. Only an unrelated
//!   shortcut cancels and passes through ([`Captured::Cancel`]). Unexpected keys and repeats stay in the bar.
//!   The key that ends the sequence arms the focus coordinator's held-key guard unless it passes through
//!   ([`crate::focus::note_closing`]), so the rest of its hold reaches neither what has focus nor what Enter opened.
//!   Modifiers alone never arrive (GPUI reports them as modifier changes), so they cancel nothing. There is no timeout.
//! - **Other cancels**: a press anywhere in the window ([`watch_presses`]), the window going inactive, and a reset of
//!   the connection (the slot's reset callback). A dialog that opens while armed (something the user started finishing,
//!   say) cancels at the next key, which then goes to that dialog.
//! - **The pill** is the layer manager's display-only pill, drawn by [`crate::components::SequencePill`] from the model's
//!   view, with the template names read from the store on every draw.
//! - **Enter** routes the model's [`Outcome`]: nothing for an empty sequence, the Templates dialog with its binding hint
//!   for an unbound key, New with the refusal for any other refusal, and the resolved names to the quick-launch
//!   dispatcher ([`super::dispatch`]), which launches them or opens New.
//!
//! - **Inside the launcher**, when it is the dialog holding the keyboard (`launcher::entry::open_launcher`), the prefix
//!   arms the launcher's form of the sequence: the pill says "apply" and sits at the bottom of the main area, and Enter
//!   applies the queue to the launcher's draft or shows the refusal there, opening nothing.
//!
//! A composition can send committed text without a key-down, so it bypasses the capture slot. The terminal's input
//! handler drops these commits while the sequence is armed. A launcher field takes them (R-52JBW). On
//! Linux the letter that finishes a dead key's accent arrives as an ordinary key, which goes to the sequence, so
//! [`on_key`] has the field discard the accent it marked. If the next key doesn't finish the accent, or a click
//! interrupts it, the system types its own copy of the accent into the field.
//!
//! NOTE: A keypad digit with native identity stays out of both the word and the number shortcuts. Without that
//! identity a simulated digit looks like the main row's digit (`actions::PhysicalKeyId::typed_in`).

use farhelm_input_mapping::{NativeIdentity, Platform, physical_keypad_digit};
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, DispatchPhase, Entity, FocusHandle, Global,
    IntoElement, KeyDownEvent, KeybindingKeystroke, Keystroke, MouseDownEvent, NativeKeyIdentity,
    Render, Styled as _, Subscription, Window, canvas, px,
};

use super::dispatch::{self, Origin, Reference};
use super::sequence::{Chip, Entry, Input, Outcome, Refusal, Sequence, printable};
use super::shortcuts::{Bindings, Unread};
use super::{available_names, names_in};
use crate::actions::{
    self, Captured, PhysicalKey, QUICK_LAUNCH_LINUX, QUICK_LAUNCH_MAC, SEQUENCE_PREFIX_LINUX,
    SEQUENCE_PREFIX_MAC, TemplateNumberKey,
};
use crate::components::{SequenceChip, SequencePill};
use crate::desktop::title_band;
use crate::focus;
use crate::host_text::HostText;
use crate::layers::{self, Anchor, Pill, PillId, PillPlacement};
use crate::session_pane::details;
use crate::{launcher, local_state, session};

/// The pill's words outside the launcher and inside it, the old indicator's.
const LAUNCH_LABEL: &str = "Launch sequence: ";
const LAUNCH_HINT: &str = "Type names or number keys · Tab complete · Enter launch · Esc cancel";
const APPLY_LABEL: &str = "Apply sequence: ";
const APPLY_HINT: &str = "Type names or number keys · Tab complete · Enter apply · Esc cancel";

/// How far the old Mac window moved the centered pill down while a session was open: half the difference between its
/// 48-pixel title band and the web's 30-pixel bars, so the pill stayed centered on the terminal (`app.css`, `top:
/// calc(50% + 9px)` under `.macos-window`).
const MAC_LOWERED: f32 = 9.;

// ---- Sorting keys ----------------------------------------------------------------------------------------------------

/// What one key-down means to an armed sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Key {
    /// A key the model takes: a character, a bare number key, a number or ⚡ chord, Space or Backspace.
    Input(Input),
    /// Tab: complete the word against the store's names.
    Tab,
    /// Plain Enter: end the sequence and resolve it.
    Enter,
    /// Escape, with any modifiers: cancel, and take the key.
    Escape,
    /// The prefix pressed again: cancel, and take the key. The old app cancelled the sequence on it and its terminal
    /// dropped the chord, so nothing else happened; here the key would otherwise reach the prefix's binding and arm a
    /// new, empty sequence.
    Prefix,
    /// Keep capture even though the bar has no edit for this key. The next Enter still belongs here.
    Ignore,
    /// A deliberate shortcut such as Ctrl+C cancels and goes to its normal target.
    Shortcut,
}

/// Recognize the sequence's own chords before letting unrelated shortcuts through. Unknown keys stay in the bar
/// even when they produce no text, as happens for a dead key on Linux. A Mac accent key can type its own accent.
/// Taking the platform explicitly lets the suite exercise both sets of chords.
pub(super) fn classify(platform: Platform, event: &KeyDownEvent) -> Key {
    let keystroke = &event.keystroke;
    let held = &keystroke.modifiers;
    // The native event's Shift, where there is one: GPUI drops Shift from a symbol's logical keystroke.
    let shift = event
        .native_key
        .as_ref()
        .map_or(held.shift, |native| native.shift);
    let textual = !held.platform && !held.control && !held.alt && !held.function;
    let bare = textual && !shift;
    let (prefix, mark) = match platform {
        Platform::Mac => (SEQUENCE_PREFIX_MAC, QUICK_LAUNCH_MAC),
        Platform::Linux => (SEQUENCE_PREFIX_LINUX, QUICK_LAUNCH_LINUX),
    };
    let key = keystroke.key.as_str();
    if key == "escape" {
        return Key::Escape;
    }
    // A layout can give a physical shortcut a nonprinting key name, even a dead key.
    if let Some(row) = actions::physical_on(platform, event) {
        return match number_key(row) {
            Some(digit) => Key::Input(Input::NumberChord(digit)),
            None => Key::Shortcut,
        };
    }
    if bare && let Some(digit) = actions::physical_key_at(event).and_then(number_key) {
        return match typed(keystroke) {
            Some(text) => Key::Input(Input::Digit { key: digit, text }),
            None => Key::Ignore,
        };
    }
    if is_chord(keystroke, mark) {
        return Key::Input(Input::MarkChord);
    }
    if bare && key == "enter" {
        return Key::Enter;
    }
    if is_chord(keystroke, prefix) {
        return Key::Prefix;
    }
    if keypad_digit(event) {
        return Key::Ignore;
    }
    // Option on a Mac types characters, including dead accents. An unsupported edit must stay in the bar.
    let meta = held.alt && platform == Platform::Linux;
    match key {
        "space" if textual => Key::Input(Input::Space),
        "tab" if bare => Key::Tab,
        "backspace" if bare => Key::Input(Input::Backspace),
        _ => match typed(keystroke) {
            Some(c) if textual => Key::Input(Input::Character(c)),
            // A shortcut can produce no text (Ctrl+C) or use an editing key (Delete Session on Linux).
            // Check the app's own bindings before rejecting modified editing keys.
            _ if actions::owner_on(platform, event) == actions::KeyOwner::App => Key::Shortcut,
            _ if (held.control || held.platform || meta)
                && (key.chars().count() == 1 || key == "space") =>
            {
                Key::Shortcut
            }
            _ => Key::Ignore,
        },
    }
}

/// The digit of a number key's row of the physical-key table, as the bindings map spells it; `None` for another row.
fn number_key(row: &PhysicalKey) -> Option<String> {
    row.action
        .as_any()
        .downcast_ref::<TemplateNumberKey>()
        .map(|key| key.digit.to_string())
}

/// The one printable character `keystroke` types, if it types one.
fn typed(keystroke: &Keystroke) -> Option<char> {
    keystroke.key_char.as_deref().and_then(printable)
}

/// Whether `keystroke` is `chord`, matched as GPUI matches a binding for it.
fn is_chord(keystroke: &Keystroke, chord: &'static str) -> bool {
    Keystroke::parse(chord)
        .is_ok_and(|chord| keystroke.should_match(&KeybindingKeystroke::from_keystroke(chord)))
}

/// Whether `event` was typed on one of the keypad's digits, by its native identity (the module docs' NOTE).
fn keypad_digit(event: &KeyDownEvent) -> bool {
    event.native_key.as_ref().is_some_and(|native| {
        let identity = match &native.identity {
            NativeKeyIdentity::Xkb(name) => NativeIdentity::Xkb(name.as_ref()),
            NativeKeyIdentity::Mac(code) => NativeIdentity::Mac(*code),
        };
        physical_keypad_digit(identity).is_some()
    })
}

// ---- Arming and ending -----------------------------------------------------------------------------------------------

/// The sequence armed now: its pill's view (which holds the model), the pill, the window it shows in, the layer that
/// held the keyboard when it began (`None` on the page), and the window-activation observer that cancels it.
struct Armed {
    view: Entity<PillView>,
    /// Why the bindings the sequence copied could not be known when the prefix was accepted, if they could not
    /// ([`Bindings::read`]). The copy is then empty or stale, so Enter refuses a sequence holding a number key or ⚡
    /// rather than resolve them through it, which would call a bound key unbound. Judged at the prefix, not at Enter,
    /// because the copy is what Enter resolves (R-BK6BT: "Bindings refresh when the prefix starts").
    unread_bindings: Option<Unread>,
    pill: PillId,
    window: AnyWindowHandle,
    layer: Option<FocusHandle>,
    _activation: Subscription,
}

/// The app's one armed sequence, if any. App-wide, like the key capture slot it holds.
#[derive(Default)]
struct ArmedSlot(Option<Armed>);

impl Global for ArmedSlot {}

/// Whether a sequence is armed.
pub(super) fn is_armed(cx: &App) -> bool {
    cx.try_global::<ArmedSlot>()
        .is_some_and(|slot| slot.0.is_some())
}

/// Begin a sequence for the prefix, its pill centered over `anchor` (the main pane's): the main view's handler of
/// `BeginSequence`. Does nothing while a dialog other than the launcher keeps the keyboard (R-NJ651: "The prefix arms
/// nothing while a dialog other than the launcher holds the keyboard"; under the launcher it arms the launcher's form),
/// while the window is inert, before the main pane was drawn, or while a sequence is armed already. On the page a busy
/// launcher or host change keeps the keys in a refused sequence. When only a waiting New form stands in the way,
/// it comes back instead ([`crate::launcher::entry::quick_launch_or_waiting_new`]). In the open launcher the sequence
/// only edits its draft, so a busy launcher does not prevent it.
///
/// The ⚡ mark and the number keys are copied from the store here, once: R-BK6BT's "Bindings refresh when the prefix
/// starts" and "Enter captures the bound names currently shown in the pill" hold because the pill and Enter both read
/// this one copy. Template names are not copied; they are read from the store whenever they are needed. Bindings that
/// could not be read still arm the sequence, as the old prefix did, since a sequence of words needs none; the copy is
/// whatever the store holds, for the pill to draw, and Enter refuses whatever reads it ([`Armed::unread_bindings`]).
pub(super) fn begin(anchor: Option<Anchor>, window: &mut Window, cx: &mut App) {
    let open = launcher::entry::open_launcher(window, cx);
    let in_launcher = open.is_some();
    // While Save as template's panel is open the prefix changes nothing in the launcher (R-B589R: "the sequence prefix
    // arms nothing"; the old launcher swallowed the prefix then).
    let saving = open.is_some_and(|launcher| launcher.read(cx).save_panel_open());
    if (layers::focus_layer_open(window, cx) && !in_launcher)
        || saving
        || is_armed(cx)
        || session::current_store(cx).is_none()
    {
        return;
    }
    // Decide once. A launch completing between the prefix and Enter must never make the name actionable.
    let refusal = if in_launcher {
        None
    } else if let Some(reason) = crate::session_list::menu::launcher_wait(cx) {
        Some(reason)
    } else if launcher::entry::quick_launch_or_waiting_new(window, cx) {
        None
    } else {
        return;
    };
    let Some(anchor) = anchor else {
        return;
    };
    let unread_bindings = Bindings::read(cx).err();
    let bindings = Bindings::current(cx);
    let view = cx.new(|_| PillView {
        sequence: Sequence::new(bindings),
        refusal,
        in_launcher,
    });
    let placement = if in_launcher {
        PillPlacement::Bottom
    } else {
        PillPlacement::Centered
    };
    let pill = Pill {
        view: view.clone().into(),
        anchor,
        placement,
    };
    let Some(pill) = layers::show_pill(pill, window, cx) else {
        return;
    };
    // A reset already took the pill down with every overlay (`layers::close_all`); only the state is left to drop.
    let on_reset = |cx: &mut App| cx.default_global::<ArmedSlot>().0 = None;
    if !actions::arm_key_capture(on_key, on_reset, cx) {
        layers::hide_pill(pill, window, cx);
        return;
    }
    let activation = view.update(cx, |_, cx| {
        cx.observe_window_activation(window, |_, window, cx| {
            if !window.is_window_active() {
                end(window, cx);
            }
        })
    });
    let armed = Armed {
        view,
        unread_bindings,
        pill,
        window: window.window_handle(),
        layer: layers::top_container(window, cx),
        _activation: activation,
    };
    cx.default_global::<ArmedSlot>().0 = Some(armed);
}

/// The key capture's handler while a sequence is armed (the module docs' "The capture").
///
/// A key that ends the sequence here was the sequence's, so its repeats must not go on to whatever has focus once the
/// capture is gone (R-22S0V). The sequence never took focus, so the coordinator sees no move of focus to judge them by,
/// and this arms its after-close guard instead, for held repeats only. A second Escape within half a second therefore
/// counts, unlike after a dialog.
fn on_key(event: &KeyDownEvent, window: &mut Window, cx: &mut App) -> Captured {
    let Some((view, layer)) = cx
        .try_global::<ArmedSlot>()
        .and_then(|slot| slot.0.as_ref())
        .map(|armed| (armed.view.clone(), armed.layer.clone()))
    else {
        // The slot is armed only while a sequence is: nothing to feed, so the key is not this module's.
        return Captured::Cancel;
    };
    if layers::top_container(window, cx) != layer {
        // A dialog opened since the prefix (over the page, or over the launcher the sequence began in): it keeps the
        // keyboard, and this key is its.
        end(window, cx);
        return Captured::Cancel;
    }
    if actions::THIS_PLATFORM == Platform::Linux {
        // The system marks the accent in the focused field before it reports the dead key itself. Left there, it would
        // turn into ordinary text when the field loses focus, though its letter went to the sequence. A Mac's input
        // method takes the next letter only while it sees the mark, and finishes the text in the field itself.
        window.dispatch_action(Box::new(actions::DiscardComposition), cx);
    }
    let key = classify(actions::THIS_PLATFORM, event);
    if view.read(cx).refusal.is_some() {
        // Even a stray key must stay here. Passing it on would also send the rest of the name to the program.
        if !event.is_held && matches!(key, Key::Enter | Key::Escape) {
            end(window, cx);
            focus::note_closing(true, window, cx);
        }
        return Captured::Consumed;
    }
    if event.is_held {
        return Captured::Consumed;
    }
    match key {
        Key::Input(input) => view.update(cx, |pill, cx| {
            pill.sequence.input(input);
            cx.notify();
        }),
        Key::Tab => {
            let names = available_names(cx);
            view.update(cx, |pill, cx| {
                pill.sequence.tab(names.as_deref());
                cx.notify();
            });
        }
        Key::Enter => {
            if let Some(armed) = end(window, cx) {
                // Armed first, so the guard stands whatever Enter opens or launches.
                focus::note_closing(true, window, cx);
                enter(&armed, window, cx);
            }
        }
        Key::Escape | Key::Prefix => {
            end(window, cx);
            focus::note_closing(true, window, cx);
        }
        Key::Ignore if !actions::voice_shortcut_matches(event, window, cx) => {}
        Key::Shortcut | Key::Ignore => {
            end(window, cx);
            return Captured::Cancel;
        }
    }
    Captured::Consumed
}

/// End the armed sequence, if one is: drop it, disarm the key capture and take its pill down. Returns what was armed,
/// for Enter. From inside the capture's handler, the handler's answer still decides what happens to the key at hand.
fn end(window: &mut Window, cx: &mut App) -> Option<Armed> {
    let armed = cx.default_global::<ArmedSlot>().0.take()?;
    actions::disarm_key_capture(cx);
    if window.window_handle() == armed.window {
        layers::hide_pill(armed.pill, window, cx);
    } else {
        let pill = armed.pill;
        let _ = armed
            .window
            .update(cx, |_, window, cx| layers::hide_pill(pill, window, cx));
    }
    Some(armed)
}

/// The sequence's one window-wide listener, drawn once by the main view (a listener a frame registers through
/// `on_mouse_event` sees every press in the window, whatever is under the pointer, a dialog's veil and the pill
/// included): a press of any mouse button cancels an armed sequence (R-APRGK: "a click ... cancels"), in the capture
/// phase, before the press does whatever else it does. Nothing happens while no sequence is armed.
pub(super) fn watch_presses() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |_, _, window, _| {
            window.on_mouse_event(|_: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && is_armed(cx) {
                    end(window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

// ---- Enter -----------------------------------------------------------------------------------------------------------

/// Resolve the sequence `armed` held, already ended, against the store's templates, and act on the outcome (R-S4VRW).
/// With nothing queued nothing opens. A refusal goes to the dispatcher's one refusal path ([`dispatch::refused`]): on
/// the page an unbound number key or ⚡ opens Templates with its binding hint and any other refusal opens New with its
/// sentence; in the launcher the sequence began in, every refusal, an unbound key's included, is shown there, leaving
/// the draft alone. The resolved names go to the dispatcher with the sequence origin, which launches them directly,
/// opens New with the banner "This sequence doesn't make a complete setup; complete it below", or, in the launcher,
/// applies them to its draft as one refusal unit. While the helm reports its templates unavailable, anything queued is
/// refused as a failed read ([`dispatch::refused_unavailable`]), and so is a sequence holding a number key or ⚡ whose
/// bindings could not be read when it began ([`Armed::unread_bindings`]), in the same words with that reason. All of it
/// happens inside the Enter press's own handling, so what opens opens for this Enter.
fn enter(armed: &Armed, window: &mut Window, cx: &mut App) {
    let sequence = armed.view.read(cx).sequence.clone();
    let reads_bindings = sequence.entries().iter().any(Entry::reads_bindings);
    let outcome = sequence.enter(&current_names(cx));
    // A sequence resolved against templates the helm could not read is refused as a failed read, not by its words.
    if outcome != Outcome::Nothing && dispatch::refused_unavailable(window, cx) {
        return;
    }
    // Its keys and ⚡ were copied from bindings that were not known, so what they name is not known either. A sequence
    // of words alone reads no binding and goes on.
    if reads_bindings && let Some(unread) = &armed.unread_bindings {
        dispatch::refused(&Refusal::from(unread.clone()), window, cx);
        return;
    }
    match outcome {
        Outcome::Nothing => {}
        Outcome::Refused(refusal) => dispatch::refused(&refusal, window, cx),
        Outcome::Apply(names) => {
            let references: Vec<Reference> = names.into_iter().map(Reference::Name).collect();
            dispatch::dispatch(Origin::Sequence, &references, window, cx);
        }
    }
}

// ---- The pill's view -------------------------------------------------------------------------------------------------

/// What the pill draws: the armed sequence's model, and whether it began inside the launcher, which changes its words
/// and its place. It holds the model so that a key's change redraws it like any view (a notify), and it reads the
/// template names from the store each time it draws, so a template added or renamed while the sequence is armed shows
/// in its candidates at once.
pub(super) struct PillView {
    pub(super) sequence: Sequence,
    pub(super) in_launcher: bool,
    /// The reason the prefix was refused. Keep showing it even after the launch slot becomes free.
    pub(super) refusal: Option<&'static str>,
}

impl Render for PillView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pill = if let Some(reason) = self.refusal {
            SequencePill::new(
                "Launch sequence unavailable. ",
                format!("{reason}. Press Enter or Esc to dismiss."),
            )
        } else {
            self.sequence_pill(cx)
        };
        self.place(pill, cx)
    }
}

impl PillView {
    /// Only an accepted sequence offers completions or a launch.
    fn sequence_pill(&self, cx: &App) -> SequencePill {
        let names = available_names(cx);
        let shown = self.sequence.view(names.as_deref());
        let (label, hint) = if self.in_launcher {
            (APPLY_LABEL, APPLY_HINT)
        } else {
            (LAUNCH_LABEL, LAUNCH_HINT)
        };
        let mut pill = SequencePill::new(label, hint);
        for chip in shown.chips {
            pill = pill.chip(match chip {
                Chip::Name(name) => SequenceChip::Name(HostText::from_host(name)),
                Chip::Unbound(words) => SequenceChip::Words(words.into()),
            });
        }
        if !shown.word.is_empty() {
            pill = pill.word(HostText::from_host(shown.word));
        }
        pill.candidates(shown.candidates.into_iter().map(HostText::from_host))
    }

    /// The refusal belongs in the same place the user looks for the sequence.
    fn place(&self, pill: SequencePill, cx: &App) -> SequencePill {
        // One reading for both places, so the Mac lowering and the details bar's room cannot disagree.
        let session_open = local_state::selected(cx).is_some();
        if self.in_launcher {
            let reserved = if session_open {
                px(details::MIN_HEIGHT)
            } else {
                px(0.)
            };
            pill.at_bottom(reserved)
        } else if title_band::ON && session_open {
            pill.lowered(px(MAC_LOWERED))
        } else {
            pill
        }
    }
}

/// The template names Enter resolves against: whatever the store holds now, even while the helm says it could not
/// read them again, since the names never gate Enter (R-RJXBB) and the store keeps the last ones it had.
fn current_names(cx: &App) -> Vec<String> {
    session::current_store(cx)
        .map(|store| names_in(store.read(cx).collections()))
        .unwrap_or_default()
}

/// The armed sequence's model, for tests that check what a key did to it.
#[cfg(test)]
pub(super) fn armed_sequence(cx: &App) -> Option<Sequence> {
    cx.try_global::<ArmedSlot>()
        .and_then(|slot| slot.0.as_ref())
        .map(|armed| armed.view.read(cx).sequence.clone())
}
