//! The app's actions and the keys bound to them, declared in one place, and which keys a focused terminal keeps.
//!
//! R-BKMZE and R-VWZ6A: buttons, menu items and keys dispatch the same action, and every action is
//! declared here, so a key and the control it stands for can never drift apart. This file holds the actions the focus
//! coordinator and the layer manager need, the session shortcuts' actions, the terminal's key table
//! ([`TERMINAL_KEYS`]), the shortcuts matched by the physical key ([`PHYSICAL_KEYS`]), the list of actions a held key
//! runs only once (`ONCE_PER_PRESS`), the one slot through which a feature can take every key for a while
//! ([`arm_key_capture`]), and the Mac app menu's window and app commands with their chords (`MAC_MENU_CHORDS`; the
//! desktop module builds the menu and handles them). The features add their own actions as they are built.
//!
//! Every binding lives in [`CONTEXT`], the key context the root view sets on everything Farhelm draws. GPUI Kit's
//! `Root` binds Tab and Shift+Tab in its own context, which sits above Farhelm's root, and moves focus itself when it
//! handles them; a binding in a deeper context wins, so these bindings keep Tab with the focus coordinator. A Kit text
//! input binds its own keys in its own, deeper context ([`TEXT_INPUT_CONTEXT`]) and passes on the ones it does not use
//! (Tab and Escape included). A key Farhelm binds in [`CONTEXT`] therefore reaches a focused text field's ancestors and
//! runs there, unless that deeper context says otherwise: R-QZBPF has the Linux Delete chord, Ctrl+Shift+Backspace,
//! leave text editors other than the terminal alone, so [`install`] binds it to GPUI's `NoAction` in Kit's input
//! context. The one other group bound in Kit's input context is text editing itself: `TextInput::control_key_bindings`
//! gives every field the Emacs Control keys R-RSZ8T lists, bound after Kit's defaults so they win (on Linux, Ctrl+A
//! moves to the line's start instead of selecting all). A menu sets [`MENU_CONTEXT`], where Up and Down walk its items.
//!
//! Extension points (`docs/gpui/foundation-ownership.md`), besides an action and its binding in [`CONTEXT`]: a row in
//! [`TERMINAL_KEYS`] (with its action, once the terminal command it names has one), a row in [`PHYSICAL_KEYS`] for a
//! shortcut matched by key position (R-XQ00Q), an action in `ONCE_PER_PRESS`, a chord in `TEXT_FIELD_KEYS` for an app
//! shortcut a text field keeps (R-QZBPF, R-NJ651), and arming the key capture slot ([`arm_key_capture`]) for a mode
//! that takes every key without taking focus (R-54985).
//!
//! ## A focused terminal
//!
//! A session terminal sets [`TERMINAL_CONTEXT`] inside [`CONTEXT`]. GPUI matches key bindings before any key listener
//! sees the key, so a binding anywhere in a terminal's context stack (Farhelm's Tab and Escape, Kit's Tab and Copy)
//! would take the key from the terminal's program. Voice dictation intercepts its trigger, cancellation keys and
//! their repeats before bindings run (R-Y35VV). Of the keys left for the keymap,
//! [`TERMINAL_KEYS`] names every chord whose owner is not simply the program:
//! Farhelm's own shortcuts that still work from a terminal, and the terminal's own commands. It also names the keys
//! that some binding outside the terminal would otherwise catch, which [`install`] binds to GPUI's `NoAction` in the
//! terminal's context so that they reach the terminal. Every key not in the table goes to the program. The keymap tests
//! walk the whole keymap to keep it that way: no binding other than an app shortcut or the terminal's own resolves in a
//! focused terminal.
//!
//! No context that contains a terminal may hold a multi-key chord prefix (R-834EB): GPUI holds the first key of a
//! chord back until the next key shows whether the chord goes on, giving up after a second only when that key alone is
//! bound too or types text into an element that accepts text input, and otherwise waiting with no time limit (typing
//! into a terminal without a text input handler included). The program would see typing stall. The keymap tests fail
//! on one.
//!
//! The terminal itself asks [`terminal_key_owner`] about each key that reaches it, rather than deciding again which
//! keys are Farhelm's: an app shortcut whose feature has no binding yet still reaches the terminal's listener, and must
//! not be sent to the program either.
//!
//! ## Taking every key for a while: the key capture slot
//!
//! The quick-launch sequence (R-HMNHB) takes every key while it is armed, without taking focus. Escape cancels it
//! rather than closing a layer. An accepted sequence passes unrelated shortcuts to their normal targets and keeps
//! unexpected keys (R-APRGK). A refused one keeps both. Focus cannot move to a
//! capturing element, so the keystroke interceptor, which sees each key-down before bindings, the physical-key rows and
//! the focused element, is the place for it. It holds one app-wide slot ([`arm_key_capture`]): while the slot is armed,
//! every key-down in every window goes to its handler first, held repeats included (the event's `is_held` says which),
//! and the handler answers [`Captured::Consumed`], which stops the key there, or [`Captured::Cancel`], which disarms
//! the slot and lets the key go on through the rest of the interceptor and GPUI's dispatch as if nothing had been
//! armed. Modifiers pressed on their own never reach the handler: GPUI reports them as modifier changes, which carry no
//! key-down.
//!
//! The holder disarms the slot itself ([`disarm_key_capture`]) when the mode ends for its own reasons. A reset of the
//! connection to the helm disarms it too, and that is the one disarm the holder hears about, through the callback it
//! armed with, because nothing else tells it the mode is over.
//!
//! NOTE: The slot sees key-downs only, and some text reaches the focused element's input handler without one: on macOS,
//! a key the input method takes while it composes (marked text, a CJK input source, a dead key's accent) arrives as
//! committed text, never as a key-down, and on Wayland a text-input commit of several characters and a dead key
//! followed by a key it does not compose with are inserted directly. The terminal drops those commits in its input
//! handler while [`key_capture_armed`] says so, since they never reach the capture slot. A focused text field (the
//! launcher's, which arms the sequence itself) still accepts them; R-HMNHB's promise covers the session, not
//! those fields.
//!
//! ## Shortcuts that act once per press
//!
//! GPUI runs a key binding's action on every auto-repeat of a held key: binding matching reads only the keystroke, and
//! a repeat's keystroke is the same as the press's. Some shortcuts "ignore repeat" (session Delete and Rename among
//! them, R-SSWX3), so `ONCE_PER_PRESS` lists their actions, and a keystroke interceptor that [`install`] sets up stops
//! a held repeat before GPUI matches it whenever the binding GPUI would try first for that key is one of them. The
//! repeat then neither runs the action again nor reaches anything behind the binding: not the focused element's key
//! listeners, not a focused terminal and so not its program, and not the platform's text input. (GPUI still offers an
//! intercepted key to the first key listener on the focus path, in the capture phase; nothing Farhelm draws listens
//! there.)
//!
//! The guard asks what the key would run, not which chord it is, because a chord means different things in different
//! places: R-QZBPF has the Linux Delete chord, Ctrl+Shift+Backspace, leave text editors other than the terminal alone,
//! so where a text field's own binding wins, holding that chord keeps repeating as the field wants. This guard leaves
//! every other key its repeats, which a terminal's program needs for held arrows and letters; "A held key counts only
//! where it was pressed" below says which of those are dropped.
//!
//! The list is for actions that ignore repeat wherever their binding wins. A key that ignores repeat for one owner and
//! only in some states is checked in that owner's hook instead (R-17VXP): an agent's prompt editor runs its Escape and
//! Ctrl+C once per press only while they would take back, clear or interrupt, and listing Kit's Escape or Copy here
//! would drop their repeats in every text field. Such a hook asks [`crate::focus::key_held`] when its action carries
//! no key event.
//!
//! The guard relies on the platform marking repeats, which macOS and Wayland both do. (GPUI's X11 backend does not, but
//! Farhelm builds GPUI without X11.)
//!
//! GPUI's key-down event has no composing flag. An input method can hand a shortcut back to GPUI during composition,
//! and the key can reach the app's action before it reaches the focused terminal. The session Delete and Rename
//! handlers ask the shown terminal directly whether its input has marked text. The physical-key interceptor also
//! stops its keys before the focused element sees them, so the Keyboard shortcuts and terminal tab actions check
//! composition in their handlers.
//!
//! ## A held key counts only where it was pressed
//!
//! When focus moves while a key is down, the rest of its repeats were not aimed at whatever has focus now, so the
//! interceptor drops them (R-TJPYT): without that, Enter held a little too long on a session's row would open the session
//! and then submit whatever draft its agent holds. The focus coordinator knows where the key went down
//! ([`crate::focus::key_held_from_elsewhere`]). The keys that walk (Tab, the arrows and the paging keys, `WALKING_KEYS`)
//! are excepted, since moving on is what they were pressed for, except in a terminal and in a text field of a directly
//! integrated agent's surface, where they do something else (complete a command, bring back an earlier message). The
//! check comes after the physical-key rows and dictation's keys, so a held tab chord goes on from tab to tab.
//!
//! ## Shortcuts matched by the physical key
//!
//! Some shortcuts match by where the key sits rather than what it prints: the template number keys (R-1SFYJ: "the
//! physical digit key regardless of the printed character; the numeric keypad is excluded"), Keyboard shortcuts
//! (R-NV6YA: "physical Slash, no extra modifiers"), terminal text size (R-B0PDJ: the US positions of = and −) and
//! terminal tabs (R-T9ZRX: the US positions of `[` and `]`). A key binding cannot express that, because GPUI matches
//! bindings by the logical key: on Linux it reports Ctrl+Shift+1 as Ctrl+`!` on a US layout and as something else on
//! others. So [`PHYSICAL_KEYS`] lists them by key. For presses left by the after-close guards, key capture and
//! dictation cancellation, the interceptor dispatches the row's action before any binding or listener and stops the
//! key, so neither a focused terminal's program nor a text field receives it, whether or not a feature handles the
//! action yet. A held repeat of a row whose action is in `ONCE_PER_PRESS` is stopped without dispatching; any other row
//! acts on every repeat.
//!
//! A row names its key by the key event's native identity (an XKB position name on Linux, a virtual keycode on macOS),
//! which the vendored GPUI's native-key layer adds (`vendor/README.md`). [`physical_key_at`] finds a row by key alone,
//! and is public so the quick-launch sequence can recognize its bare number keys the same way.

use crate::voice::{ModifierEdge, ModifierTracker, controller};
use farhelm_input_mapping::Platform;
use gpui::{
    Action, App, Global, KeyBinding, KeyContext, KeyDownEvent, KeybindingKeystroke, Keystroke,
    KeystrokeEvent, NativeKeyIdentity, NoAction, Subscription, Window, actions,
};

/// The key context the root view sets, and the one every Farhelm binding is declared in.
pub const CONTEXT: &str = "Farhelm";

/// Marks the same subtree as the pane's passive key listener, including
/// the header and bottom bar. It has no bindings of its own.
pub(crate) const SESSION_PANE_CONTEXT: &str = "SessionPane";

/// The Sessions sidebar with its host rail, app header and divider. The focus shortcut can return
/// to the displayed session from any of their controls.
pub(crate) const SESSIONS_CONTEXT: &str = "Sessions";

/// The platform this build runs on, in the terms the terminal's input mapping uses.
pub const THIS_PLATFORM: Platform = if cfg!(target_os = "macos") {
    Platform::Mac
} else {
    Platform::Linux
};

/// The key context a session terminal sets on the element that holds its focus. It sits inside [`CONTEXT`], so every
/// Farhelm binding applies in a terminal too, except the keys [`TERMINAL_KEYS`] gives the terminal or its program.
pub const TERMINAL_CONTEXT: &str = "Terminal";

/// The key context a directly integrated agent's surface sets on its root, around its prompt editor. It holds one
/// binding, Paste via file upload's chord ([`direct_agent_bindings`]), so the key works there as in a terminal
/// (R-MV5XQ); every other key the surface acts on is its own key listener's (R-AMSNJ: an ask's single-key answers
/// must never be bindings).
pub const DIRECT_AGENT_CONTEXT: &str = "DirectAgent";

/// The key context GPUI Kit's text input sets on the element that holds its focus (`Input` in gpui-base, private
/// there). Named here so Farhelm can bind keys that a text field must keep; the keymap tests check that a focused
/// [`crate::components::TextInput`] really has it, so a Kit upgrade that renames it fails a test rather than silently
/// handing those keys back to the app.
pub const TEXT_INPUT_CONTEXT: &str = "Input";

/// The key context a menu sets on its panel ([`crate::layers::panel`]). Up and Down are bound in it to the
/// every-control focus moves, so they walk every item whatever the Keyboard navigation setting (R-W4PPP: "Pop-up
/// suggestion lists and menus scroll with their own arrow keys"), and wrap at both ends, because the move stays inside
/// the topmost layer and GPUI's tab order is a cycle. The old menus did the same (`sidebar.spec.ts` at reference commit
/// `24bc0580`: "the actions menu walks every item and wraps at both ends").
pub const MENU_CONTEXT: &str = "Menu";

/// The Delete shortcut's chord on this platform: Cmd+W on a Mac, Ctrl+Shift+Backspace on Linux (R-X3S14). The same
/// chords as its row in [`TERMINAL_KEYS`].
pub(crate) const DELETE_SESSION_CHORD: &str = if cfg!(target_os = "macos") {
    "cmd-w"
} else {
    "ctrl-shift-backspace"
};

/// The Delete shortcut's display name for the header tooltip and the open session's menu.
pub(crate) const DELETE_SESSION_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘W"
} else {
    "Ctrl+Shift+Backspace"
};

/// New terminal tab's chords (R-C1C20): Cmd+T on a Mac, Ctrl+Shift+T on Linux, the chord terminal
/// emulators open a tab with. Spelled once here, for its binding, its row in [`TERMINAL_KEYS`] and the tests.
const NEW_TERMINAL_TAB_MAC: &str = "cmd-t";
const NEW_TERMINAL_TAB_LINUX: &str = "ctrl-shift-t";

/// New terminal tab's chord on this platform.
pub(crate) const NEW_TERMINAL_TAB_CHORD: &str = if cfg!(target_os = "macos") {
    NEW_TERMINAL_TAB_MAC
} else {
    NEW_TERMINAL_TAB_LINUX
};

/// New terminal tab's display name, for New terminal's tooltip; the shortcut table tests check it against the
/// Keyboard shortcuts dialog's row.
pub(crate) const NEW_TERMINAL_TAB_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘T"
} else {
    "Ctrl+Shift+T"
};

/// Close terminal tab's chord in the Linux app (R-453WA). A Mac has no chord of its own for it: there
/// the Delete shortcut, Cmd+W, closes the shown shell tab instead of deleting the session ([`DeleteSession`]), as a
/// terminal emulator's Cmd+W closes a tab. On Linux the Delete chord is Ctrl+Shift+Backspace, which deletes as before,
/// so closing a tab takes a chord of its own. Spelled once here, for its binding and its row in [`TERMINAL_KEYS`].
pub(crate) const CLOSE_TERMINAL_TAB_LINUX: &str = "ctrl-shift-w";

/// Close terminal tab's binding (Ctrl+Shift+W to [`CloseTerminalTab`] in [`CONTEXT`]), which [`install`] binds on Linux
/// only. A function, as [`new_session_binding`] is, so the tests can check it whatever platform they run on.
pub(crate) fn close_terminal_tab_binding() -> KeyBinding {
    KeyBinding::new(CLOSE_TERMINAL_TAB_LINUX, CloseTerminalTab, Some(CONTEXT))
}

const SESSION_LIST_FOCUS_MAC: &str = "cmd-b";
const SESSION_LIST_FOCUS_LINUX: &str = "ctrl-shift-b";

/// Plain Ctrl+B still belongs to the program on both platforms.
pub(crate) const SESSION_LIST_FOCUS_CHORD: &str = if cfg!(target_os = "macos") {
    SESSION_LIST_FOCUS_MAC
} else {
    SESSION_LIST_FOCUS_LINUX
};

/// R-54J4H uses Shift on both platforms, leaving Cmd+A for Select All.
const FOCUS_APPROVAL_MAC: &str = "cmd-shift-a";
const FOCUS_APPROVAL_LINUX: &str = "ctrl-shift-a";

/// The approval shortcut belongs to the app even when no request waits (R-Y35VV).
pub(crate) const FOCUS_APPROVAL_CHORD: &str = if cfg!(target_os = "macos") {
    FOCUS_APPROVAL_MAC
} else {
    FOCUS_APPROVAL_LINUX
};

/// The chip beside the waiting count uses the same spelling as Keyboard shortcuts.
pub(crate) const FOCUS_APPROVAL_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘+Shift+A"
} else {
    "Ctrl+Shift+A"
};

/// The Rename shortcut's chords (R-JV4T2): Cmd+L on a Mac, Ctrl+Shift+L on Linux. Spelled
/// once here, for its binding, its row in [`TERMINAL_KEYS`] and the tests.
const RENAME_SESSION_MAC: &str = "cmd-l";
const RENAME_SESSION_LINUX: &str = "ctrl-shift-l";

/// The Rename shortcut's chord on this platform.
pub(crate) const RENAME_SESSION_CHORD: &str = if cfg!(target_os = "macos") {
    RENAME_SESSION_MAC
} else {
    RENAME_SESSION_LINUX
};

/// The Rename shortcut's display name for the open session's menu.
pub(crate) const RENAME_SESSION_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘L"
} else {
    "Ctrl+Shift+L"
};

/// Prompt size refusals point to the same clipboard upload chord as Keyboard shortcuts.
pub(crate) const PASTE_VIA_FILE_UPLOAD_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘+Shift+V"
} else {
    "Ctrl+Alt+V"
};

/// The Help menu's display name for the physical Slash shortcut. The shortcut table tests check it against the
/// dialog's label and the physical key's binding.
pub(crate) const KEYBOARD_SHORTCUTS_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘/"
} else {
    "Ctrl+Shift+/"
};

/// The quick switcher's chords (R-WTM2M): Cmd+K on a Mac, Ctrl+Shift+K on Linux. Spelled once
/// here, for its binding, its row in [`TERMINAL_KEYS`] and the tests.
const QUICK_SWITCHER_MAC: &str = "cmd-k";
const QUICK_SWITCHER_LINUX: &str = "ctrl-shift-k";

/// The quick switcher's chord on this platform.
pub(crate) const QUICK_SWITCHER_CHORD: &str = if cfg!(target_os = "macos") {
    QUICK_SWITCHER_MAC
} else {
    QUICK_SWITCHER_LINUX
};

/// The quick switcher's key cap uses the same platform chord as its binding.
pub(crate) const QUICK_SWITCHER_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘K"
} else {
    "Ctrl+Shift+K"
};

/// The template list's chords (R-2F5EB: Cmd+J on macOS, Ctrl+Shift+J on Linux). Spelled once
/// here, for its binding, its row in [`TERMINAL_KEYS`] and the tests.
const TEMPLATE_LIST_MAC: &str = "cmd-j";
const TEMPLATE_LIST_LINUX: &str = "ctrl-shift-j";

/// The template list's chord on this platform.
pub(crate) const TEMPLATE_LIST_CHORD: &str = if cfg!(target_os = "macos") {
    TEMPLATE_LIST_MAC
} else {
    TEMPLATE_LIST_LINUX
};

/// The template list's key cap uses the same platform chord as its binding.
pub(crate) const TEMPLATE_LIST_SHORTCUT_NAME: &str = if cfg!(target_os = "macos") {
    "⌘J"
} else {
    "Ctrl+Shift+J"
};

/// New's chord in the Mac app (R-VM3S6); the Linux app has none. Spelled once here, for its
/// binding and its row in [`TERMINAL_KEYS`]; the tests spell it out on their own.
pub(crate) const NEW_SESSION_MAC: &str = "cmd-n";

/// The key cap for New's platform binding. The Linux app has no New chord.
pub(crate) const NEW_SESSION_SHORTCUT_NAME: Option<&str> = if cfg!(target_os = "macos") {
    Some("⌘N")
} else {
    None
};

/// New's binding (Cmd+N to [`NewSession`] in [`CONTEXT`]), which [`install`] binds on macOS only. A function so the tests,
/// which do not run on macOS, can check and bind it.
pub(crate) fn new_session_binding() -> KeyBinding {
    KeyBinding::new(NEW_SESSION_MAC, NewSession, Some(CONTEXT))
}

const OPEN_SETTINGS_MAC: &str = "cmd-,";

/// As with New, the tests install the Mac binding on Linux too.
pub(crate) fn open_settings_binding() -> KeyBinding {
    KeyBinding::new(OPEN_SETTINGS_MAC, OpenSettings, Some(CONTEXT))
}

/// The quick-launch sequence prefix's chords (R-NJ651): Cmd+X on a Mac, Ctrl+Shift+X on
/// Linux. Spelled once here, for its binding, its row in [`TERMINAL_KEYS`], the sequence's own key rules and the tests.
pub(crate) const SEQUENCE_PREFIX_MAC: &str = "cmd-x";
pub(crate) const SEQUENCE_PREFIX_LINUX: &str = "ctrl-shift-x";

/// The sequence prefix's chord on this platform.
pub(crate) const SEQUENCE_PREFIX_CHORD: &str = if cfg!(target_os = "macos") {
    SEQUENCE_PREFIX_MAC
} else {
    SEQUENCE_PREFIX_LINUX
};

/// The ⚡ chord (R-QAPWR: Cmd+P on a Mac, Ctrl+Shift+P on Linux), spelled once for its binding to
/// [`QuickLaunch`], its row in [`TERMINAL_KEYS`] and an armed sequence, which queues the marked template on it.
pub(crate) const QUICK_LAUNCH_MAC: &str = "cmd-p";
pub(crate) const QUICK_LAUNCH_LINUX: &str = "ctrl-shift-p";

/// The ⚡ chord on this platform.
pub(crate) const QUICK_LAUNCH_CHORD: &str = if cfg!(target_os = "macos") {
    QUICK_LAUNCH_MAC
} else {
    QUICK_LAUNCH_LINUX
};

/// The chords a focused text field keeps for itself although Farhelm binds them elsewhere. [`install`] binds each to
/// `NoAction` in [`TEXT_INPUT_CONTEXT`], which hides every binding further out for the same chord, so the key goes on
/// to the field's own handling (here, nothing: Kit binds none of them). Bound on every platform: on macOS the Delete
/// chord is Cmd+W and Ctrl+Shift+Backspace is not Farhelm's, so the row changes nothing there.
const TEXT_FIELD_KEYS: &[&str] = &[
    // R-QZBPF: "The Linux Delete chord leaves text editors other than the terminal alone."
    "ctrl-shift-backspace",
    // R-NJ651: "Text fields outside the session launcher keep their normal Cut or
    // text-direction key". On Linux the prefix is Ctrl+Shift+X, which Kit binds to nothing, so without this a focused
    // field would hand it on to the prefix's binding. On a Mac the prefix is Cmd+X, which Kit's own Cut binding in its
    // input context already outranks; this row changes nothing there.
    SEQUENCE_PREFIX_LINUX,
];

actions!(
    farhelm,
    [
        /// Move focus to the next control, staying inside the topmost dialog when one is open.
        FocusNext,
        /// Move focus to the previous control, staying inside the topmost dialog when one is open.
        FocusPrevious,
        /// Move focus to the next control of any kind, buttons included, whatever the Keyboard navigation setting:
        /// macOS's Option-Tab (the migration's orchestrator decided on 2026-11-13 that Tab follows the platform, as
        /// the focus coordinator describes).
        FocusNextControl,
        /// Move focus to the previous control of any kind: Option-Shift-Tab.
        FocusPreviousControl,
        /// Close the topmost layer (a dialog, a menu or a tooltip), returning focus to where it was before it opened.
        Dismiss,
        /// Put focus in the search field in Settings.
        SearchSettings,
        /// Delete the open session through its header Delete action, with that action's confirmation and busy rules
        /// (R-X3S14: Cmd+W on a Mac, Ctrl+Shift+Backspace on Linux). On a Mac, while a shell tab is shown (and no card
        /// covers the terminals), it closes that tab instead, as [`CloseTerminalTab`] does on Linux. The Mac's
        /// Open-Source Notices window takes Cmd+W for its own Close (R-NHE74). Runs once per press (`ONCE_PER_PRESS`).
        DeleteSession,
        /// Open a new shell tab in the open session, as its New terminal button does (R-C1C20: Cmd+T on
        /// a Mac, Ctrl+Shift+T on Linux, also from a focused terminal). Runs once per press (`ONCE_PER_PRESS`): a
        /// held chord would otherwise open a tab on every repeat.
        NewTerminalTab,
        /// Close the open session's shown shell tab, as its × does, asking unless session confirmations are skipped
        /// (R-453WA: Ctrl+Shift+W on Linux; on a Mac, Cmd+W through [`DeleteSession`]). Does nothing
        /// while the session's main terminal is shown. Runs once per press (`ONCE_PER_PRESS`).
        CloseTerminalTab,
        /// Open Rename for the open session (R-JV4T2: Cmd+L on a Mac, Ctrl+Shift+L on Linux). Runs once per press
        /// (`ONCE_PER_PRESS`).
        RenameSession,
        /// Reach Copy ID even over an open dialog. Enter there answers nothing (R-54J4H).
        FocusApprovalCard,
        /// Move between the displayed session pane and Sessions without choosing a session.
        ToggleSessionListFocus,
        /// The gear, and on Mac also the application menu and Command+comma. Only the main window handles it.
        OpenSettings,
        /// Remove an input method's unfinished text from the focused text field. No key is bound to it: an armed
        /// quick-launch sequence dispatches it on Linux for each key it is handed, since that key may be one the
        /// field's composition was waiting for (`templates::armed`).
        DiscardComposition,
        /// Selecting Settings help starts a new selection without moving focus.
        /// No key binding. The focused editor must let Copy reach the new selection.
        UnselectFieldText,
        /// Open the quick switcher, to find and open any session by typing part of its title, host or folder
        /// (R-WTM2M: Cmd+K on a Mac, Ctrl+Shift+K on Linux, also from a focused terminal). Runs once per press
        /// (`ONCE_PER_PRESS`).
        QuickSwitcher,
        /// Open the template list, the quick switcher listing templates only, to start one by typing part of its name
        /// (R-2F5EB: Cmd+J on a Mac, Ctrl+Shift+J on Linux, also from a focused terminal).
        /// Runs once per press (`ONCE_PER_PRESS`).
        TemplateList,
        /// Open New, the session launcher with New's prefill (R-VM3S6: Cmd+N in the Mac
        /// app only, also from a focused terminal; the Linux app has no New shortcut). Runs once per press
        /// (`ONCE_PER_PRESS`).
        NewSession,
        /// Begin a quick-launch sequence, which takes every key until Enter, Escape or a cancel (R-NJ651:
        /// Cmd+X on a Mac, Ctrl+Shift+X on Linux, also from a focused terminal; a text field
        /// keeps the chord, `TEXT_FIELD_KEYS`, except the launcher's with nothing selected, which dispatch this
        /// themselves, `TextInput::on_unselected_prefix`). Runs once per press (`ONCE_PER_PRESS`; a launcher field,
        /// where another binding wins the chord, drops the repeats itself).
        BeginSequence,
        /// Quick launch the template marked ⚡, or apply it to an open launcher's draft (R-QAPWR: Cmd+P on
        /// a Mac, Ctrl+Shift+P on Linux, the operating system's chord, also from a focused terminal). Runs once per press
        /// (`ONCE_PER_PRESS`).
        QuickLaunch,
        /// Paste the clipboard's text into the focused terminal, as a paste its program can tell from typing. The
        /// terminal handles it; its keys are its rows of [`TERMINAL_KEYS`]. The Mac Edit menu's Paste dispatches it
        /// too, which reaches a focused terminal the same way, and a focused text field handles it as its own paste
        /// (`components::EditCommand`); no key of a text field is bound to it.
        Paste,
        /// Paste the clipboard into the focused terminal as an upload: its text becomes a file on the session's host,
        /// whose path is typed instead of the text itself, so a giant block of text never lands in an agent's input as
        /// typing (R-MV5XQ: Shift+Cmd+V on a Mac, Ctrl+Alt+V on Linux, since Ctrl+Shift+V is Linux's
        /// ordinary Paste). Files and an image upload exactly as Paste uploads them. The terminal handles it; its keys
        /// are its rows of [`TERMINAL_KEYS`], and the Mac Edit menu's Paste via File Upload dispatches it too. No text
        /// field handles it, so that item is disabled over one. Runs once per press (`ONCE_PER_PRESS`): each repeat of
        /// a held chord would otherwise start another upload.
        PasteViaFileUpload,
        /// Scroll the focused terminal back through its history by a page less a line (R-W4PPP:
        /// Shift+PageUp; the old app's step). The terminal handles it; its key is its row of
        /// [`TERMINAL_KEYS`], so the program never gets the key. Acts on every repeat of a held key, as the old app
        /// did.
        ScrollTerminalPageUp,
        /// Scroll the focused terminal toward its live screen by a page less a line (Shift+PageDown; otherwise as
        /// [`ScrollTerminalPageUp`]).
        ScrollTerminalPageDown,
        /// Select everything the focused terminal can show, its history included (Cmd+A on a Mac, the old app's
        /// terminal key). The terminal handles it; selecting does not copy. The Mac Edit menu's Select All dispatches
        /// it too, and a focused text field handles it as its own select all (`components::EditCommand`).
        SelectAllInTerminal,
        /// Copy the focused terminal's selection to the clipboard (R-8NRAE). The Mac Edit menu's Copy
        /// dispatches it too. A focused text field handles it as its own copy (`components::EditCommand`), and Settings
        /// and Host settings copy selected help text.
        CopyTerminalSelection,
        /// Open the Keyboard shortcuts dialog (R-NV6YA: Cmd+/ on a Mac, Ctrl+Shift+/ on
        /// Linux, by the physical Slash key; a row in [`PHYSICAL_KEYS`]). Runs once per press (`ONCE_PER_PRESS`). The
        /// main view checks the focused terminal's marked text when it receives the action.
        ShowKeyboardShortcuts,
        /// Step every open terminal's text size up (R-1G35Z, R-B0PDJ: Cmd+Shift or Ctrl+Shift with the
        /// key at the US position of =; a row in [`PHYSICAL_KEYS`]). Acts on every repeat of a held chord, as the old
        /// app did.
        IncreaseTerminalTextSize,
        /// Step every open terminal's text size down (the key at the US position of −; otherwise as
        /// [`IncreaseTerminalTextSize`]).
        DecreaseTerminalTextSize,
        /// Choose the previous live terminal tab in the open session, wrapping from its main tab to the last shell.
        PreviousTerminalTab,
        /// Choose the next live terminal tab in the open session, wrapping from the last shell to its main tab.
        NextTerminalTab,
        /// Quit the app the ordinary way, so every quit path runs the host's quit handler once
        /// (`bootstrap::Host::on_quit`; R-W8J6F: Cmd+Q closes the app). The Mac app menu's Quit
        /// item and Cmd+Q; handled app-wide by the desktop module.
        Quit,
        /// Hide the app (the Mac app menu's Hide, Cmd+H); handled app-wide by the desktop module.
        HideApp,
        /// Hide every other app (the Mac app menu's Hide Others, Option-Cmd+H).
        HideOtherApps,
        /// Show every app again (the Mac app menu's Show All).
        ShowAllApps,
        /// Minimize the active window (the Mac app menu's Minimize, Cmd+M).
        MinimizeWindow,
        /// Zoom the active window, or restore it from zoom (the Mac app menu's Zoom, which has no key).
        ZoomWindow,
        /// Enter or leave native fullscreen (the Mac app menu's Toggle Full Screen, Ctrl+Cmd+F).
        ToggleFullScreen,
        /// Open the Open-Source Notices window, or bring the open one forward (the Mac app menu's Open-Source Notices,
        /// which has no key; on Linux the `?` menu's item). Handled app-wide by the desktop module.
        OpenSourceNotices,
    ]
);

/// Builds one chord's binding to its action ([`MAC_MENU_CHORDS`]): a function, because GPUI builds a binding from a
/// concrete action type.
type BindChord = fn(&'static str) -> KeyBinding;

/// The Mac app menu's chords, in AppKit's standard spelling (the old app's menu items carried the same ones): bound in
/// [`CONTEXT`] by [`install`] on macOS only, before the desktop module installs the menu that shows them. Each is an
/// app shortcut row in [`TERMINAL_KEYS`], so a focused terminal's program never receives it. Linux has no menu bar and
/// binds none of them; its window's close button quits (R-W8J6F).
pub(crate) const MAC_MENU_CHORDS: &[(&str, BindChord)] = &[
    ("cmd-q", |chord| KeyBinding::new(chord, Quit, Some(CONTEXT))),
    ("cmd-h", |chord| {
        KeyBinding::new(chord, HideApp, Some(CONTEXT))
    }),
    ("alt-cmd-h", |chord| {
        KeyBinding::new(chord, HideOtherApps, Some(CONTEXT))
    }),
    ("cmd-m", |chord| {
        KeyBinding::new(chord, MinimizeWindow, Some(CONTEXT))
    }),
    ("ctrl-cmd-f", |chord| {
        KeyBinding::new(chord, ToggleFullScreen, Some(CONTEXT))
    }),
];

/// Paste's chords. The Mac's is the system's; the old app's terminal got it from WebKit. Linux has two because the
/// desktop terminals there do (Ctrl+Shift+V, since plain Ctrl+V is the program's, and Shift+Insert); the old app had
/// no Linux window, so this is the GPUI migration's choice, recorded in the terminal area's goal on 2026-11-14.
const PASTE_MAC: &str = "cmd-v";
const PASTE_LINUX: &str = "ctrl-shift-v";
const PASTE_LINUX_INSERT: &str = "shift-insert";

/// Paste via file upload's chords (R-MV5XQ): Paste's with Shift added on a Mac, and on Linux Ctrl+Alt+V,
/// because Paste already holds Ctrl+Shift+V there. The Linux chord carries Alt, which [`ChordModifiers`] leaves out on
/// purpose (a physical-key row never holds Option or Fn); a key binding has no such limit, and the Keyboard shortcuts
/// dialog spells the Alt itself (`shortcuts::Chord`).
const PASTE_VIA_FILE_UPLOAD_MAC: &str = "cmd-shift-v";
const PASTE_VIA_FILE_UPLOAD_LINUX: &str = "ctrl-alt-v";

/// Start the template that holds number key `digit` (R-Q0EMW, R-1SFYJ: Cmd+digit on a Mac,
/// Ctrl+Shift+digit on Linux, by the physical digit key; ten rows in [`PHYSICAL_KEYS`]). One action carries the digit,
/// rather than one action per key, so a feature handles every number key in one place. Runs once per press
/// (`ONCE_PER_PRESS`). Never built from JSON: no keymap file names it, and the physical rows are its only source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = farhelm, no_json)]
pub struct TemplateNumberKey {
    /// The key's digit, 0 to 9 (R-Q0EMW lists them 1–9 then 0).
    pub digit: u8,
}

/// Bind the keys. The bootstrap calls this after GPUI Kit's own init, so Farhelm's bindings are added after Kit's.
pub fn install(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, Some(CONTEXT)),
        KeyBinding::new("shift-tab", FocusPrevious, Some(CONTEXT)),
        // Option-Tab on macOS. Bound on every platform: where Tab already reaches every control it does the same as
        // Tab, and on Linux the window manager usually keeps Alt-Tab for itself.
        KeyBinding::new("alt-tab", FocusNextControl, Some(CONTEXT)),
        KeyBinding::new("alt-shift-tab", FocusPreviousControl, Some(CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(CONTEXT)),
        KeyBinding::new(
            match THIS_PLATFORM {
                Platform::Mac => "cmd-f",
                Platform::Linux => "ctrl-f",
            },
            SearchSettings,
            Some(crate::settings::SEARCH_CONTEXT),
        ),
        KeyBinding::new("down", FocusNextControl, Some(MENU_CONTEXT)),
        KeyBinding::new("up", FocusPreviousControl, Some(MENU_CONTEXT)),
        // R-X3S14. The main view handles it for the open session; it works from a focused
        // terminal because its `TERMINAL_KEYS` row is an app shortcut, and a text field keeps the Linux chord
        // (`TEXT_FIELD_KEYS`).
        KeyBinding::new(DELETE_SESSION_CHORD, DeleteSession, Some(CONTEXT)),
        // R-C1C20. The main view hands it to the open session's terminals, as New terminal's press;
        // it works from a focused terminal because its `TERMINAL_KEYS` row is an app shortcut.
        KeyBinding::new(NEW_TERMINAL_TAB_CHORD, NewTerminalTab, Some(CONTEXT)),
        // R-JV4T2. The main view hands it to the session list's Rename editor for the open
        // session; it works from a focused terminal because its `TERMINAL_KEYS` row is an app shortcut.
        KeyBinding::new(RENAME_SESSION_CHORD, RenameSession, Some(CONTEXT)),
        KeyBinding::new(FOCUS_APPROVAL_CHORD, FocusApprovalCard, Some(CONTEXT)),
        KeyBinding::new(
            SESSION_LIST_FOCUS_CHORD,
            ToggleSessionListFocus,
            Some(CONTEXT),
        ),
        // R-WTM2M. The main view hands it to the session list's quick switcher; it works from
        // a focused terminal because its `TERMINAL_KEYS` row is an app shortcut.
        KeyBinding::new(QUICK_SWITCHER_CHORD, QuickSwitcher, Some(CONTEXT)),
        // R-2F5EB. The main view hands it to the session list's quick switcher, which opens
        // listing templates only; it works from a focused terminal because its `TERMINAL_KEYS` row is an app shortcut.
        KeyBinding::new(TEMPLATE_LIST_CHORD, TemplateList, Some(CONTEXT)),
        // R-NJ651. The main view hands it to the templates module, which arms the sequence;
        // it works from a focused terminal because its `TERMINAL_KEYS` row is an app shortcut, and a text field keeps
        // it (`TEXT_FIELD_KEYS`, and on a Mac GPUI Kit's own Cut), except a launcher field with nothing selected, which
        // dispatches the action itself (`TextInput::on_unselected_prefix`).
        KeyBinding::new(SEQUENCE_PREFIX_CHORD, BeginSequence, Some(CONTEXT)),
        // R-QAPWR. The main view hands it to the templates module's quick-launch dispatcher; it works
        // from a focused terminal because its `TERMINAL_KEYS` row is an app shortcut.
        KeyBinding::new(QUICK_LAUNCH_CHORD, QuickLaunch, Some(CONTEXT)),
    ]);
    if cfg!(target_os = "macos") {
        // New (R-VM3S6) and Settings have keys only on Mac. Both work from a focused terminal.
        cx.bind_keys([new_session_binding(), open_settings_binding()]);
        // Before the desktop module installs the Mac menu, which shows each item's chord only if it is bound by then.
        cx.bind_keys(MAC_MENU_CHORDS.iter().map(|(chord, bind)| bind(chord)));
    } else {
        // R-453WA: Ctrl+Shift+W closes the shown shell tab in the Linux app; a Mac closes it with Cmd+W,
        // the Delete chord. The main view hands it to the open session's terminals; it works from a focused terminal
        // because its `TERMINAL_KEYS` row is an app shortcut.
        cx.bind_keys([close_terminal_tab_binding()]);
    }
    cx.bind_keys(
        TEXT_FIELD_KEYS
            .iter()
            .map(|chord| KeyBinding::new(chord, NoAction, Some(TEXT_INPUT_CONTEXT))),
    );
    cx.bind_keys(crate::components::TextInput::control_key_bindings());
    // `NoAction` in the deeper context suppresses every binding for the same keys further out, Farhelm's and Kit's
    // alike, so the key goes on to the terminal's own listener. App shortcuts are left alone: their features bind them
    // in `CONTEXT`, and those bindings must keep working from a terminal.
    //
    // Binding order matters in the terminal's own context too. GPUI ranks bindings of equal depth by when they were
    // added, latest first, and a `NoAction` suppresses everything ranked after it. So the terminal's own actions (the
    // rows' `bind`) work only because they are bound after these rows; bound before them, their keys would silently do
    // nothing. The same ranking lets a binding with no context that is added after this one beat a row here; the keymap
    // walk test catches that case.
    cx.bind_keys(
        TERMINAL_KEYS
            .iter()
            .filter(|key| key.owner != KeyOwner::App)
            .filter_map(|key| key.chord(THIS_PLATFORM))
            .map(|chord| KeyBinding::new(chord, NoAction, Some(TERMINAL_CONTEXT))),
    );
    cx.bind_keys(TERMINAL_KEYS.iter().filter_map(|key| {
        let chord = key.chord(THIS_PLATFORM)?;
        key.bind.map(|bind| bind(chord))
    }));
    cx.bind_keys(direct_agent_bindings(THIS_PLATFORM));
    install_interceptor(cx);
}

/// Subscribe [`intercept`] for the app's lifetime: the GUI crates' one keystroke interceptor (GPUI Kit adds its own, to
/// pause a text field's cursor blink and to scroll what keyboard focus moved to into view, and none of them stops a
/// key), and the one item in the GUI crates allowed to watch keys app-wide (`crates/gui/clippy.toml` bans the call
/// everywhere else). The rules it applies to every key (key capture, the physical-key rows, dropped repeats) live in
/// one place that way; a control that needs to know more about its own keys, such as whether Enter was held, reads its
/// key events and reports that through its own events instead, or, for an action that carries no key event, asks the
/// focus coordinator whether the key behind it is held ([`crate::focus::key_held`]), which this interceptor records
/// before any binding runs.
#[allow(
    clippy::disallowed_methods,
    reason = "the actions module is the one owner of app-wide keystroke interception (R-9ZHBH)"
)]
fn install_interceptor(cx: &mut App) {
    let interceptor = cx.intercept_keystrokes(intercept);
    cx.set_global(KeyInterceptor {
        _interceptor: interceptor,
    });
}

/// The keystroke interceptor, which sees every key before GPUI matches a binding for it: it hands the key to an armed
/// key capture first. Dictation can take a cancellation key even from [`PHYSICAL_KEYS`]. Those rows still win over
/// configurable triggers. Finally stop held repeats of keys that would run a `ONCE_PER_PRESS` action, and those of a
/// key first pressed while something else held focus ([`stray_repeat`]).
///
/// The capture goes first so that it sees the number-key chords and Escape before their rows and bindings take them; a
/// key it cancels on is judged by the rest as it would be with nothing armed (a held repeat stays a repeat).
///
/// Before all of that, the focus coordinator records the key for "the user moved on" (`focus::note_press`), so that a
/// layer the capture or a row's action closes is taken as closed by this press. A key the closing guard takes still
/// goes to an armed capture first, then stops before any row or binding acts on it. R-0Y33Y still counts a fresh key
/// stopped after a menu disappeared.
///
/// If focus has escaped an open layer that keeps Tab in, swallow the key and restore focus
/// (`focus::undo_stray_focus`). GPUI can deliver a key before the check after a frame runs (R-2J825).
///
/// It does not check GPUI's character-input preference, under which bindings do not run at all. Two things ask for it:
/// GPUI's replay of a held-back chord key, which never reaches an interceptor, and on macOS the press of an accent key
/// (a dead key). Dropping a listed shortcut's repeat is what R-QG05J wants for such a press too.
fn intercept(event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    use crate::focus::PressGuard;
    let Some(down) = &event.key_down else {
        // GPUI synthesizes a logical modifier tap before delivering the
        // release to on_modifiers_changed. Leave that event alone.
        return;
    };
    // The whole direct-agent surface owns session keys, including a form's answer buttons (R-REG31).
    let into_session = event.context_stack.iter().any(|context| {
        context.contains(TERMINAL_CONTEXT) || context.contains(DIRECT_AGENT_CONTEXT)
    }) && !crate::layers::focus_layer_open(window, cx);
    let (guard, at) = crate::focus::note_press(down, into_session, window, cx);
    // After the press is recorded where focus was, so that its repeats count as held from elsewhere (R-TJPYT).
    let strayed = crate::focus::undo_stray_focus(window, cx);
    let swallowed = guard != PressGuard::Pass || strayed;
    let consumed = captured(down, window, cx);
    let cancelled = voice_cancellation(down, at, consumed, window, cx);
    if (consumed || swallowed) && !cancelled {
        // A cancellation reports through the dictation branch below. The same press must never leave a second,
        // trailing signal behind the first one (R-11XY6).
        if guard == PressGuard::AutoClosed {
            intercepted_interaction(&event.context_stack, window, cx);
        }
        cx.stop_propagation();
        return;
    }
    if !cancelled && let Some(row) = physical_on(THIS_PLATFORM, down) {
        if !(down.is_held && once_per_press(row.action.name())) {
            window.dispatch_action(row.action.boxed_clone(), cx);
        }
        cx.stop_propagation();
    } else if cancelled || voice_key_down(down, window, cx) {
        // Holding a shortcut from before the session began waiting
        // gives no new evidence that the user saw it start waiting.
        if !down.is_held {
            intercepted_interaction(&event.context_stack, window, cx);
        }
        cx.stop_propagation();
    } else if down.is_held
        && (first_binding_name(&down.keystroke, &event.context_stack, cx)
            .is_some_and(once_per_press)
            || stray_repeat(&down.keystroke, &event.context_stack, window, cx))
    {
        cx.stop_propagation();
    } else if !down.is_held
        && (down.keystroke.modifiers.platform
            || down.keystroke.modifiers.control
            || down.keystroke.modifiers.shift && down.keystroke.key == "insert")
        && let Some(name) = first_binding_name(&down.keystroke, &event.context_stack, cx)
        && (name == ToggleSessionListFocus.name()
            || name == OpenSettings.name()
            // The opening tab shares the grid's key context but has no Copy handler. GPUI still delivers
            // that press to the pane, so counting it here too would queue a second signal (R-11XY6).
            || (name == CopyTerminalSelection.name()
                && window.is_action_available(&CopyTerminalSelection, cx))
            // A live terminal reports the paste through its input. On the opening tab the
            // paste may wait, or be discarded entirely, so count the key now (R-0Y33Y).
            || ((name == Paste.name() || name == PasteViaFileUpload.name())
                && controller::focused_opening(window, cx).is_some()))
    {
        // The binding consumes the press before the pane's key listener sees it. Count it here, where we still
        // know which pane had focus and can distinguish a key from the gear or the Mac menu. Copy counts even
        // with nothing selected (R-0Y33Y).
        intercepted_interaction(&event.context_stack, window, cx);
        // Only the shortcut yields to composition. An accessibility click on the gear can
        // leave marked text in the terminal until Settings takes focus.
        if name == OpenSettings.name()
            && crate::main_view::MainView::composing_in_window(window, cx)
        {
            cx.stop_propagation();
        }
    }
}

/// The keys that move focus or a highlight one step, by GPUI's key names. Their repeats go on after they have moved
/// focus, since that is what holding them asks for ([`stray_repeat`]).
const WALKING_KEYS: &[&str] = &[
    "tab", "up", "down", "left", "right", "pageup", "pagedown", "home", "end",
];

/// Whether a held repeat of `keystroke`, about to go to the focused element whose context stack is `context_stack`, was
/// aimed at something else: the key was pressed before focus came here (R-TJPYT).
///
/// A walking key ([`WALKING_KEYS`], whatever its modifiers) is no stray while it walks through controls, lists and
/// menus. It is one in a terminal and in a directly integrated agent's prompt editor or form field, where the same key
/// means something else to the agent. [`DIRECT_AGENT_CONTEXT`] alone does not say so: it covers the whole surface, and
/// with it the answer buttons and scroll stops Tab walks through.
fn stray_repeat(
    keystroke: &Keystroke,
    context_stack: &[KeyContext],
    window: &Window,
    cx: &App,
) -> bool {
    if !crate::focus::key_held_from_elsewhere(window, cx) {
        return false;
    }
    let within = |name: &str| context_stack.iter().any(|context| context.contains(name));
    let agent_takes_it =
        within(TERMINAL_CONTEXT) || within(DIRECT_AGENT_CONTEXT) && within(TEXT_INPUT_CONTEXT);
    agent_takes_it || !WALKING_KEYS.contains(&keystroke.key.as_str())
}

/// Use the same boundary for the Sessions shortcut and for attention. An approval card can
/// cover the pane without belonging to it.
pub(crate) fn in_session_pane(path: &[KeyContext]) -> bool {
    path.iter()
        .any(|context| context.contains(SESSION_PANE_CONTEXT))
}

/// The pane's capture listener misses keys taken by the guard, dictation or bindings, and never sees a lone modifier.
/// Reuse dictation's route to the pane for these presses. The key context at the press decides whether it counts
/// there (R-0Y33Y), even when the recording started elsewhere.
fn intercepted_interaction(path: &[KeyContext], window: &mut Window, cx: &mut App) {
    if in_session_pane(path) {
        controller::interacted(window, cx);
    }
}

// ---- Voice dictation ------------------------------------------------------------------------------------------------

/// The press accepted in the session window. Match its release even if the
/// preference changed in the meantime or a menu has since taken focus.
#[derive(Default)]
struct VoiceKeys {
    modifiers: ModifierTracker,
    lone: Option<LonePress>,
    /// A new hold can start before the previous cancelling key comes up.
    /// Keep each such key until its own release, even across a rebind.
    held: Vec<VoiceKey>,
}

impl Global for VoiceKeys {}

/// Did the window's voice handler see a modifier that's still down?
/// The pane tests can't tell from the microphone while the window is inactive.
#[cfg(test)]
pub(crate) fn voice_modifier_held(cx: &App) -> bool {
    cx.try_global::<VoiceKeys>()
        .is_some_and(|keys| keys.modifiers.held())
}

/// GPUI's test window always reports empty modifiers on activation.
/// Let the in-process harness supply the flags a Mac would have reported.
pub(crate) struct MacActivationModifiers(pub(crate) gpui::Modifiers);
impl Global for MacActivationModifiers {}

/// GPUI refreshes the logical modifiers from macOS before notifying
/// activation observers. A later event can add the physical side of a
/// key already down, or we may have missed its release while away.
pub(crate) fn voice_activated(window: &Window, cx: &mut App) {
    if !window.is_window_active() || !controller::owns(window, cx) {
        return;
    }
    let flags = match cx.try_global::<MacActivationModifiers>() {
        Some(flags) => flags.0,
        None if THIS_PLATFORM == Platform::Mac => window.modifiers(),
        None => return,
    };
    let keys = cx.default_global::<VoiceKeys>();
    keys.modifiers = ModifierTracker::at_activation(flags);
    keys.lone = None;
}

impl VoiceKeys {
    /// Starting another gesture supersedes any previous trigger whose
    /// release we missed. Its repeats still belong to the earlier press.
    fn retire_trigger(&mut self) {
        for key in &mut self.held {
            key.ends_hold = false;
        }
    }
}

/// Letting go of Control before J ends Ctrl+J, but J can keep repeating
/// without Control. Keep swallowing those repeats until the key itself
/// comes up or the next fresh press of it proves we missed that release.
struct VoiceKey {
    down: KeyDownEvent,
    /// Only the current trigger can end a recording. Cancelling keys
    /// and triggers whose modifier already came up only suppress repeats.
    ends_hold: bool,
}

/// Starting has to happen on press to catch the first syllable. Sending
/// an existing recording can wait for proof this was a lone modifier.
enum LonePress {
    Started,
    StopOnRelease,
}

impl LonePress {
    /// The controller can lose the microphone before the next key
    /// arrives, or refuse the press outright. It then has nothing left to
    /// release, but the message about it must still go if another key joins.
    fn applies(&self, cx: &App) -> bool {
        controller::status(cx).is_some_and(|status| match self {
            Self::Started => status.cancel_hint() || status.lone_modifier_error(),
            Self::StopOnRelease => status.toggle,
        })
    }
}

/// The same spelling for Settings capture, live matching and the helm's
/// collision check on both platforms. Always unparse as Mac so the
/// platform modifier stays `cmd` even when editing the shortcut on Linux.
pub(crate) fn voice_chord(down: &KeyDownEvent) -> String {
    let os = gpui::OperatingSystem::Mac;
    if down.keystroke.modifiers.shift || down.native_key.as_ref().is_none_or(|key| !key.shift) {
        return down.keystroke.unparse(os);
    }
    // GPUI folds Shift into the printed symbol. For the ASCII symbols
    // representable in a binding, use the US base key and explicit Shift.
    let mut stroke = down.keystroke.clone();
    stroke.modifiers.shift = true;
    if stroke.key.len() == 1
        && let Some(index) = "~!@#$%^&*()_+{}|:\"<>?".find(stroke.key.as_str())
    {
        stroke.key = "`1234567890-=[]\\;',./"[index..=index].to_owned();
    }
    stroke.unparse(os)
}

/// A terminal mouse press (e.g. Option-drag) or a key consumed by an
/// IME disqualifies a lone modifier just like an ordinary key-down.
pub(crate) fn cancel_modifier_combo(window: &Window, cx: &mut App) {
    if controller::owns(window, cx) && cx.default_global::<VoiceKeys>().modifiers.key_down() {
        discard_lone_press(cx);
    }
}

/// Return true only if the chord actually cancelled a recording. A
/// remembered start can outlive a refusal, a failed open or a timeout.
/// Whoever joins another key to that press was typing, not dictating, so
/// take down the message it left and let the key do its usual job. During
/// hands-free recording, forget a possible stop and leave typing alone.
fn discard_lone_press(cx: &mut App) -> bool {
    let press = cx.default_global::<VoiceKeys>().lone.take();
    if !matches!(
        press.filter(|press| press.applies(cx)),
        Some(LonePress::Started)
    ) {
        return false;
    }
    // Without a recording, this only takes down the message.
    let recording = controller::active(cx);
    controller::cancel(cx);
    recording
}

/// Return true for a cancellation or a suppressed repeat that needs no
/// further dispatch. A key taken by capture still disqualifies a hold,
/// but capture owns its repeats. A focus-taking layer gets its Escape
/// through normal dispatch. The closing guard can swallow an Escape
/// that cancels a new hold. That cancellation needs its own protection
/// even though the key was never going to reach a binding.
fn voice_cancellation(
    down: &KeyDownEvent,
    at: std::time::Instant,
    consumed: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if !controller::owns(window, cx) {
        return false;
    }
    let keys = cx.default_global::<VoiceKeys>();
    let matches = |held: &VoiceKey| same_key(&held.down, down.native_key.as_ref(), &down.keystroke);
    // Only repeats of keys we already took are harmless to a new hold.
    // A fresh press of the same key proves we missed the previous key-up.
    if down.is_held && keys.held.iter().any(matches) {
        return true;
    }
    keys.held.retain(|held| !matches(held));
    if !keys.modifiers.key_down() || !discard_lone_press(cx) {
        return false;
    }
    if consumed {
        return true;
    }
    let escape = down.keystroke.key == "escape";
    if escape && crate::layers::focus_layer_open(window, cx) {
        return false;
    }
    cx.default_global::<VoiceKeys>().held.push(VoiceKey {
        down: down.clone(),
        ends_hold: false,
    });
    if escape {
        // Bypassing both sidebar handlers must not let a later mouse-up
        // commit a drag or keep a sweep's marks.
        crate::session_list::cancel_drag(window, cx);
        crate::focus::note_voice_escape(down, at, cx);
    }
    true
}

/// A configurable dictation trigger can look like an unsupported editing or function key. Let a sequence
/// recognize that shortcut without starting a recording until normal dispatch gets the press.
pub(crate) fn voice_shortcut_matches(down: &KeyDownEvent, window: &Window, cx: &App) -> bool {
    // Only function keys can be bound without a modifier. Avoid reading preferences on ordinary typing.
    !down.is_held
        && (down.keystroke.modifiers.modified() || down.keystroke.key.starts_with('f'))
        && window.is_window_active()
        && controller::owns(window, cx)
        && !crate::layers::focus_layer_open(window, cx)
        && voice_chord(down) == controller::shortcut(cx)
}

/// A toggle leaves typing live. Only its trigger and a plain Escape
/// outside focus-taking layers come here ahead of the editor or terminal.
fn voice_key_down(down: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
    if down.keystroke.key == "escape"
        && controller::owns(window, cx)
        && !crate::layers::focus_layer_open(window, cx)
        && !down.keystroke.modifiers.modified()
        && controller::active(cx)
    {
        if !down.is_held {
            // Plain Escape outside a modifier hold gets the same
            // guard as a layer dismissal: the exact chord for a
            // fresh press.
            crate::session_list::cancel_drag(window, cx);
            controller::cancel(cx);
            crate::focus::note_closing(false, window, cx);
        }
        return true;
    }
    if !voice_shortcut_matches(down, window, cx) {
        return false;
    }
    if controller::press(window, cx) {
        let keys = cx.default_global::<VoiceKeys>();
        keys.retire_trigger();
        keys.held.push(VoiceKey {
            down: down.clone(),
            ends_hold: true,
        });
        return true;
    }
    false
}

/// Whether a later event (a release or a held repeat) is of the physical key `down` pressed. Releasing Shift, or Cmd on
/// a layout that switches with it, can change the printed key while the physical key stays down. Synthetic events have
/// only the logical key.
pub(crate) fn same_key(
    down: &KeyDownEvent,
    native: Option<&gpui::NativeKey>,
    stroke: &Keystroke,
) -> bool {
    match (&down.native_key, native) {
        (Some(a), Some(b)) => a.identity == b.identity,
        (None, None) => down.keystroke.key == stroke.key,
        _ => false,
    }
}

/// End a chord on its key's release, irrespective of release-time modifiers.
pub(crate) fn voice_key_up(up: &gpui::KeyUpEvent, window: &mut Window, cx: &mut App) {
    if !controller::owns(window, cx) {
        return;
    }
    let held = &mut cx.default_global::<VoiceKeys>().held;
    if let Some(index) = held
        .iter()
        .position(|key| same_key(&key.down, up.native_key.as_ref(), &up.keystroke))
        && held.swap_remove(index).ends_hold
    {
        controller::release(window, cx);
    }
}

/// Track every edge, including those outside the surface, so holding
/// one modifier and pressing another cannot start a new gesture.
pub(crate) fn voice_modifiers(
    event: &gpui::ModifiersChangedEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if !controller::owns(window, cx) {
        return;
    }
    let keys = cx.default_global::<VoiceKeys>();
    let edge = keys.modifiers.changed(event);
    // Releasing any required modifier ends the chord too, so releasing
    // Command while still holding the other key also ends a hold.
    if let Some(held) = keys.held.iter_mut().find(|key| key.ends_hold)
        && (!held.down.keystroke.modifiers.is_subset_of(&event.modifiers)
            || held.down.native_key.as_ref().is_some_and(|k| k.shift) && !event.modifiers.shift)
    {
        held.ends_hold = false;
        controller::release(window, cx);
        return;
    }
    match edge {
        ModifierEdge::Pressed(side)
            if window.is_window_active()
                && !key_capture_armed(cx)
                && !crate::layers::focus_layer_open(window, cx)
                && side == controller::shortcut(cx) =>
        {
            let path = window.context_stack();
            let press = if controller::active(cx) {
                Some(LonePress::StopOnRelease)
            } else {
                controller::press_modifier(window, cx).then_some(LonePress::Started)
            };
            if press.is_some() {
                intercepted_interaction(&path, window, cx);
            }
            // A press during Send counts as interaction, but its
            // release must never send a later recording.
            let pending = press.filter(|press| press.applies(cx));
            let keys = cx.default_global::<VoiceKeys>();
            keys.retire_trigger();
            keys.lone = pending;
        }
        ModifierEdge::Released(_) => {
            let press = cx.default_global::<VoiceKeys>().lone.take();
            match press.filter(|press| press.applies(cx)) {
                Some(LonePress::Started) => controller::release(window, cx),
                Some(LonePress::StopOnRelease) => {
                    controller::press(window, cx);
                }
                None => {}
            }
        }
        ModifierEdge::Cancelled => {
            let path = window.context_stack();
            if discard_lone_press(cx) {
                intercepted_interaction(&path, window, cx);
            }
        }
        _ => {}
    }
}

/// A background window can no longer pair presses with releases. A
/// hands-free recording has no such dependency and can continue.
pub(crate) fn voice_blur(window: &Window, cx: &mut App) {
    if controller::owns(window, cx) {
        *cx.default_global::<VoiceKeys>() = VoiceKeys::default();
        controller::blur(cx);
    }
}

// ---- The key capture slot --------------------------------------------------------------------------------------------

/// What a key capture's handler does with a key-down it was handed ([`arm_key_capture`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Captured {
    /// The handler took the key, and it goes no further: no physical-key row, binding, focused element, terminal
    /// program or text input sees it. The slot stays armed.
    Consumed,
    /// The capture is over and the key is not its: the slot disarms, and the key goes on as though nothing had been
    /// armed, to its row, its binding or the focused element. For example, an unrelated shortcut cancels a template
    /// sequence and still reaches its normal target (R-APRGK).
    Cancel,
}

/// A capture's key handler: handed each key-down, with the window it was typed in.
type CaptureKey = Box<dyn FnMut(&KeyDownEvent, &mut Window, &mut App) -> Captured>;

/// What a capture runs when a reset of the connection disarms it.
type CaptureReset = Box<dyn FnOnce(&mut App)>;

/// The one app-wide key capture slot. A global rather than a field of the interceptor because arming happens from
/// anywhere in the app (an action handler), and the interceptor closure cannot be reached from there.
#[derive(Default)]
enum KeyCapture {
    #[default]
    Idle,
    Armed {
        on_key: CaptureKey,
        on_reset: CaptureReset,
    },
    /// The handler is running. It is out of the slot while it runs, so it can be handed the app it lives in, and so
    /// may disarm the slot or open and close layers itself (arming is refused until it returns). `on_reset` is `None`
    /// once something disarmed the slot meanwhile, in which case the handler is dropped instead of put back when it
    /// returns.
    Running { on_reset: Option<CaptureReset> },
}

impl Global for KeyCapture {}

/// Arm the app's one key capture slot: until it is disarmed, every key-down in every window goes to `on_key` before
/// anything else sees it, a focused terminal's program and the dismiss binding on Escape included (the module docs'
/// "Taking every key for a while"). The arming key's own held repeats arrive there too, since the handler decides
/// what a repeat does. `on_reset` runs once if a reset of the connection to the helm disarms the slot; it does not run
/// on [`disarm_key_capture`] or on a [`Captured::Cancel`], which the holder already knows about.
///
/// Returns false, dropping both closures, when the slot is already armed or its handler is running: a second mode
/// that took the keys from the first would leave the first showing as armed with nothing feeding it, so the holder
/// that armed it disarms it before anyone else can arm. A handler that disarms the slot and wants a new capture arms
/// it after it returns.
#[must_use = "arming is refused while the slot is armed"]
pub fn arm_key_capture(
    on_key: impl FnMut(&KeyDownEvent, &mut Window, &mut App) -> Captured + 'static,
    on_reset: impl FnOnce(&mut App) + 'static,
    cx: &mut App,
) -> bool {
    let slot = cx.default_global::<KeyCapture>();
    if !matches!(slot, KeyCapture::Idle) {
        return false;
    }
    *slot = KeyCapture::Armed {
        on_key: Box::new(on_key),
        on_reset: Box::new(on_reset),
    };
    true
}

/// Disarm the key capture slot, from its holder or its own handler; keys go their normal way from the next one on.
/// Returns whether the slot was armed. Runs no callback. Called from inside the handler, it leaves the key being
/// handled to the handler's answer: a handler that ends the mode on a key it keeps (Enter, say) disarms and answers
/// [`Captured::Consumed`].
pub fn disarm_key_capture(cx: &mut App) -> bool {
    let slot = cx.default_global::<KeyCapture>();
    match slot {
        KeyCapture::Idle => false,
        KeyCapture::Armed { .. } => {
            *slot = KeyCapture::Idle;
            true
        }
        KeyCapture::Running { on_reset } => on_reset.take().is_some(),
    }
}

/// Whether the key capture slot is armed (a running handler that has not disarmed it counts). For a text receiver
/// deciding whether to drop input-method text (the module docs' NOTE), not for drawing: the slot notifies no view when
/// it changes, so a holder keeps its own mode state.
pub fn key_capture_armed(cx: &App) -> bool {
    matches!(
        cx.try_global::<KeyCapture>(),
        Some(KeyCapture::Armed { .. } | KeyCapture::Running { on_reset: Some(_) })
    )
}

/// Disarm the key capture slot for a reset of the connection to the helm, and tell its holder through its `on_reset`.
/// The UI-session owner calls this as the window goes inert, beside the layer manager's `close_all`. R-KD04V:
/// apart from the selected session, the window and settings, "Everything else starts over on a reset: open dialogs
/// and menus, unsaved edits and half-typed launcher drafts are lost", and a half-typed sequence is
/// one of those; a capture that outlived the reset would also go on eating keys after its holder's mode had ended.
pub(crate) fn reset_key_capture(cx: &mut App) {
    // The window stays active across a reset. Forget the gesture but
    // keep waiting for any held modifiers to come up.
    let keys = cx.default_global::<VoiceKeys>();
    keys.modifiers.key_down();
    keys.lone = None;
    keys.held.clear();
    let slot = cx.default_global::<KeyCapture>();
    let on_reset = match std::mem::take(slot) {
        KeyCapture::Idle => None,
        KeyCapture::Armed { on_reset, .. } => Some(on_reset),
        KeyCapture::Running { on_reset } => {
            // The handler is still out of the slot; it returns to find the capture over.
            *slot = KeyCapture::Running { on_reset: None };
            on_reset
        }
    };
    // Run after the slot is clear, so the callback may arm a new capture, unless a handler is running: the `Running`
    // branch above is defensive, since a reset arrives from the channel's feed, never from inside a key handler.
    if let Some(on_reset) = on_reset {
        on_reset(cx);
    }
}

/// Hand `down` to the armed capture, if there is one, and say whether it consumed the key. A [`Captured::Cancel`]
/// leaves the key propagating, whatever the handler's own dispatching did to GPUI's propagation flag, so the rest of
/// the interceptor and GPUI see it as they would with nothing armed.
fn captured(down: &KeyDownEvent, window: &mut Window, cx: &mut App) -> bool {
    // Read first: reaching the slot mutably queues a global-observer effect, which every key would pay for.
    if !matches!(
        cx.try_global::<KeyCapture>(),
        Some(KeyCapture::Armed { .. })
    ) {
        return false;
    }
    let slot = cx.default_global::<KeyCapture>();
    let mut on_key = match std::mem::take(slot) {
        KeyCapture::Armed { on_key, on_reset } => {
            *slot = KeyCapture::Running {
                on_reset: Some(on_reset),
            };
            on_key
        }
        other => {
            *slot = other;
            return false;
        }
    };
    let answer = on_key(down, window, cx);
    let slot = cx.default_global::<KeyCapture>();
    // Arming is refused while the handler runs, so the slot is still `Running` here, and left `Idle` by this take. It
    // is put back only if neither the answer nor a disarm from inside the handler ended the capture.
    let still_armed = match std::mem::take(slot) {
        KeyCapture::Running { on_reset } => on_reset,
        _ => None,
    };
    if let (Some(on_reset), Captured::Consumed) = (still_armed, answer) {
        *slot = KeyCapture::Armed { on_key, on_reset };
    }
    match answer {
        Captured::Consumed => true,
        Captured::Cancel => {
            cx.propagate();
            false
        }
    }
}

// ---- Shortcuts that act once per press -------------------------------------------------------------------------------

/// The actions a held key runs once, on the press, and not again on each auto-repeat: the ones behind the shortcuts
/// that "ignore repeat" (R-17VXP). A shortcut opts in by having its action listed here; its binding stays where every
/// binding is, in [`install`], or its row in [`PHYSICAL_KEYS`], whose dispatcher drops a held repeat of a listed action
/// itself. The module docs say what the guard covers and what it cannot.
///
/// A listed action's handler must take every key that reaches it, even when it does nothing (Delete with no session
/// open). The guard judges a repeat by the first binding GPUI tries for the key; a handler that declined would send
/// the press on to the next binding or to the key listeners, and its repeats would not follow it there.
///
/// Entries are compared by action name, not value, so the one [`TemplateNumberKey`] entry covers every digit.
const ONCE_PER_PRESS: &[&dyn Action] = &[
    // One entry per line, so that a new shortcut only adds a line (the shape `docs/gpui/foundation-ownership.md` asks
    // of the lists areas append to); this comment is also what keeps rustfmt from joining the entries.
    &DeleteSession,
    &RenameSession,
    &FocusApprovalCard,
    &ToggleSessionListFocus,
    &OpenSettings,
    // A held Cmd+T or Ctrl+Shift+T opens one tab, and a held close chord closes one, rather than one per repeat.
    &NewTerminalTab,
    &CloseTerminalTab,
    &TemplateNumberKey { digit: 0 },
    &ShowKeyboardShortcuts,
    // No rule names this one: the "ignore repeat" of R-SSWX3 covers the two session shortcuts.
    // The migration's orchestrator decided on 2026-11-14 that a held opening shortcut acts once per press, so it is
    // listed the same way and a held chord opens the switcher once; a repeat would only reach the ground's handler,
    // which refuses while the switcher is open, and listed, it never runs the opener again.
    &QuickSwitcher,
    // The template list is the switcher listing templates, opened the same way, so a held chord opens it once.
    &TemplateList,
    // Opening New, like opening the switcher above: a held Cmd+N opens it once.
    &NewSession,
    // R-22S0V: "Repeated held keys add nothing". While a sequence is armed its own capture
    // takes the prefix's repeats; listed, a repeat that arrives after a cancel (a click while the chord is still held)
    // cannot arm a new sequence either.
    &BeginSequence,
    // R-QAPWR: "A held chord starts only once".
    &QuickLaunch,
    // R-MV5XQ: a held chord uploads once. Paste itself is not listed: a held Cmd+V pastes again on each
    // repeat, as any terminal does, but each repeat of this chord would start another upload and type another path.
    &PasteViaFileUpload,
    // The Mac app menu's chords (`MAC_MENU_CHORDS`): a GPUI binding runs on every repeat of a held key, so without
    // these a held Ctrl+Cmd+F would flip full screen on and off, and a held Cmd+M, Cmd+H or Cmd+Q act again on each
    // repeat, which none of them can usefully do.
    &ToggleFullScreen,
    &MinimizeWindow,
    &HideApp,
    &HideOtherApps,
    &Quit,
];

/// Whether a held key runs the named action only once, wherever its binding wins (R-17VXP).
fn once_per_press(name: &str) -> bool {
    ONCE_PER_PRESS.iter().any(|listed| listed.name() == name)
}

/// Keeps the keystroke interceptor ([`intercept`]) subscribed for the app's lifetime.
struct KeyInterceptor {
    _interceptor: Subscription,
}

impl Global for KeyInterceptor {}

/// The name of the action GPUI tries first for this key, whether or not it ignores repeats. A deeper context's binding
/// for the same chord wins, as it does in GPUI's dispatch, and a `NoAction` row hides the bindings it suppresses.
///
/// Matches the key alone, as GPUI does when no chord is pending. The shortcuts we check are single keys bound in
/// [`CONTEXT`] or [`TERMINAL_CONTEXT`], neither of which holds a chord prefix (R-834EB forbids one in any context
/// that contains a terminal), so there the press settles any pending chord before its repeats arrive. A deeper context
/// that started a chord with one of them would have its repeats judged as if the chord were not there.
fn first_binding_name(
    keystroke: &Keystroke,
    context_stack: &[KeyContext],
    cx: &App,
) -> Option<&'static str> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let (bindings, _) = keymap.bindings_for_input(std::slice::from_ref(keystroke), context_stack);
    Some(bindings.first()?.action().name())
}

// ---- The terminal's key table ----------------------------------------------------------------------------------------

/// Who a key pressed in a focused terminal belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyOwner {
    /// One of Farhelm's own shortcuts, which works from a focused terminal and never reaches its program (its rule
    /// says it works from a focused terminal or never reaches the program). Its feature binds it in [`CONTEXT`]; until
    /// that feature exists the key reaches the terminal, which must still not send it.
    App,
    /// The terminal's own command, such as scrolling a page: it never reaches the program, and nothing outside the
    /// terminal takes it. Once the command has an action, its row's [`TerminalKey::bind`] binds the key to it in
    /// [`TERMINAL_CONTEXT`]; until then the key reaches the terminal's listener, which drops it.
    /// (`farhelm-input-mapping` still classifies paging and select all as well, and a test compares the two. Its paging
    /// rule also covers Shift+PageUp and Shift+PageDown with more modifiers held, which the terminal pages on, as the
    /// old app did.)
    Terminal,
    /// The program in the terminal. Every key not in [`TERMINAL_KEYS`] is the program's; the table lists the ones that
    /// some binding outside the terminal would otherwise take.
    Program,
}

/// One row of [`TERMINAL_KEYS`]: a chord in GPUI's keystroke syntax on each platform (`None` where the platform has no
/// such chord), who owns it, what it is, and, for a terminal command that has an action, how its chord binds to it.
#[derive(Clone, Copy, Debug)]
pub struct TerminalKey {
    pub mac: Option<&'static str>,
    pub linux: Option<&'static str>,
    pub owner: KeyOwner,
    pub what: &'static str,
    /// For a [`KeyOwner::Terminal`] row whose command has an action: binds a chord of the row to that action in
    /// [`TERMINAL_CONTEXT`], so the binding takes the key before the terminal's listener would drop it (a function
    /// rather than the action itself, because GPUI builds a binding from a concrete action type; a test reads the
    /// action back off a built binding). [`install`] binds it after the table's `NoAction` rows, because GPUI ranks
    /// bindings of equal depth latest first and a `NoAction` hides every binding ranked after it. `None` on every
    /// other row; the keymap tests fail on one outside a terminal row.
    pub bind: Option<fn(&'static str) -> KeyBinding>,
}

impl TerminalKey {
    /// The chord on `platform`, if it has one there.
    pub fn chord(&self, platform: Platform) -> Option<&'static str> {
        match platform {
            Platform::Mac => self.mac,
            Platform::Linux => self.linux,
        }
    }
}

/// Every chord a focused terminal does not simply send to its program, and every chord it sends there that some binding
/// outside the terminal would otherwise take.
///
/// The app shortcuts are the ones whose rules say they work from a focused terminal or never reach its program, with
/// the old app's modifiers at the reference commit: Command on a Mac, Ctrl+Shift on Linux. The terminal's own keys are
/// the old grid terminal's (Shift+PageUp/PageDown, and Cmd+A on a Mac), plus Copy (R-8NRAE), Paste (the paste rows
/// below), and Paste via file upload (R-MV5XQ).
///
/// NOTE: Not in this table, because a key binding cannot express them: the number keys (Cmd or Ctrl+Shift with 0-9),
/// the Keyboard shortcuts dialog (with `/`) and terminal text size (with `=` and `-`), which their rules match by the
/// physical key (R-XQ00Q). They are rows of [`PHYSICAL_KEYS`], whose interceptor takes them before any binding or the
/// terminal sees them, so they never reach the program either.
pub const TERMINAL_KEYS: &[TerminalKey] = &[
    // Farhelm's shortcuts that work from a focused terminal.
    app(
        QUICK_SWITCHER_MAC,
        QUICK_SWITCHER_LINUX,
        "open the quick switcher",
    ),
    app(
        TEMPLATE_LIST_MAC,
        TEMPLATE_LIST_LINUX,
        "open the template list",
    ),
    app(
        QUICK_LAUNCH_MAC,
        QUICK_LAUNCH_LINUX,
        "quick launch the marked template",
    ),
    app(
        SEQUENCE_PREFIX_MAC,
        SEQUENCE_PREFIX_LINUX,
        "begin a quick-launch sequence",
    ),
    TerminalKey {
        mac: Some(NEW_SESSION_MAC),
        // R-8CDKF: the Linux app has no New shortcut.
        linux: None,
        owner: KeyOwner::App,
        what: "open New",
        bind: None,
    },
    app(
        "cmd-w",
        "ctrl-shift-backspace",
        "delete the open session (on a Mac, close its shown shell tab instead)",
    ),
    app(
        NEW_TERMINAL_TAB_MAC,
        NEW_TERMINAL_TAB_LINUX,
        "open a new terminal tab in the open session",
    ),
    TerminalKey {
        // A Mac closes the shown shell tab with Cmd+W, Delete's row.
        mac: None,
        linux: Some(CLOSE_TERMINAL_TAB_LINUX),
        owner: KeyOwner::App,
        what: "close the open session's shown shell tab",
        bind: None,
    },
    app(
        RENAME_SESSION_MAC,
        RENAME_SESSION_LINUX,
        "rename the open session",
    ),
    app(
        FOCUS_APPROVAL_MAC,
        FOCUS_APPROVAL_LINUX,
        "focus a waiting approval",
    ),
    app(
        SESSION_LIST_FOCUS_MAC,
        SESSION_LIST_FOCUS_LINUX,
        "move focus between the session and Sessions",
    ),
    mac_app(OPEN_SETTINGS_MAC, "open Settings"),
    // The Mac app menu's chords (`MAC_MENU_CHORDS`); Linux has no menu bar.
    mac_app("cmd-q", "quit the app"),
    mac_app("cmd-h", "hide the app"),
    mac_app("alt-cmd-h", "hide every other app"),
    mac_app("cmd-m", "minimize the window"),
    mac_app("ctrl-cmd-f", "enter or leave full screen"),
    // The terminal's own commands.
    TerminalKey {
        mac: Some("shift-pageup"),
        linux: Some("shift-pageup"),
        owner: KeyOwner::Terminal,
        what: "scroll the terminal up a page",
        bind: Some(bind_page_up),
    },
    TerminalKey {
        mac: Some("shift-pagedown"),
        linux: Some("shift-pagedown"),
        owner: KeyOwner::Terminal,
        what: "scroll the terminal down a page",
        bind: Some(bind_page_down),
    },
    // The Mac Edit menu dispatches the next three rows' actions and shows their Mac chords beside Copy, Paste and Select
    // All, since each is its action's only Mac binding (`components::EditCommand`; the desktop tests pin that).
    TerminalKey {
        mac: Some("cmd-a"),
        linux: None,
        owner: KeyOwner::Terminal,
        what: "select all of the terminal's text",
        bind: Some(bind_select_all),
    },
    TerminalKey {
        mac: Some("cmd-c"),
        linux: Some("ctrl-shift-c"),
        owner: KeyOwner::Terminal,
        what: "copy the terminal's selection (outranking GPUI Kit's root binding of Copy)",
        bind: Some(bind_copy),
    },
    TerminalKey {
        mac: Some(PASTE_MAC),
        linux: Some(PASTE_LINUX),
        owner: KeyOwner::Terminal,
        what: "paste into the terminal",
        bind: Some(bind_paste),
    },
    TerminalKey {
        mac: None,
        linux: Some(PASTE_LINUX_INSERT),
        owner: KeyOwner::Terminal,
        what: "paste into the terminal (Shift+Insert, which the program no longer gets)",
        bind: Some(bind_paste),
    },
    // The Mac Edit menu's Paste via File Upload shows this row's Mac chord, its action's only Mac binding.
    TerminalKey {
        mac: Some(PASTE_VIA_FILE_UPLOAD_MAC),
        linux: Some(PASTE_VIA_FILE_UPLOAD_LINUX),
        owner: KeyOwner::Terminal,
        what: "paste into the terminal as an uploaded file, typing its host path",
        bind: Some(bind_paste_via_file_upload),
    },
    // Keys the program gets that something outside the terminal binds.
    both(
        "tab",
        KeyOwner::Program,
        "Tab (the focus coordinator's, and GPUI Kit's root's)",
    ),
    both(
        "shift-tab",
        KeyOwner::Program,
        "Shift+Tab (the focus coordinator's, and GPUI Kit's root's)",
    ),
    both(
        "alt-tab",
        KeyOwner::Program,
        "Option-Tab (the focus coordinator's)",
    ),
    both(
        "alt-shift-tab",
        KeyOwner::Program,
        "Option-Shift-Tab (the focus coordinator's)",
    ),
    both(
        "escape",
        KeyOwner::Program,
        "Escape (Dismiss's, which would close a tooltip instead; SPEC_impl.md: Escape from a focused terminal goes to \
         its program)",
    ),
    both(
        "shift-f10",
        KeyOwner::Program,
        "Shift+F10 (GPUI Kit binds it everywhere to a context menu action that nothing in Farhelm handles)",
    ),
    TerminalKey {
        mac: None,
        linux: Some("ctrl-c"),
        owner: KeyOwner::Program,
        what: "Ctrl+C, the program's interrupt (GPUI Kit's root binds it to its Copy off macOS)",
        bind: None,
    },
    TerminalKey {
        mac: Some("cmd-alt-i"),
        linux: Some("ctrl-shift-i"),
        owner: KeyOwner::Program,
        what: "GPUI Kit's inspector toggle, bound in debug builds only",
        bind: None,
    },
];

/// Paste's binding, for its rows of [`TERMINAL_KEYS`].
fn bind_paste(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, Paste, Some(TERMINAL_CONTEXT))
}

/// The bindings of [`DIRECT_AGENT_CONTEXT`] on `platform`: Paste via file upload, on the terminal's chord for it, so
/// the one key does the same in both surfaces. The Mac Edit menu item dispatches the same action, which the surface
/// handles while it holds focus.
pub(crate) fn direct_agent_bindings(platform: Platform) -> [KeyBinding; 1] {
    let chord = match platform {
        Platform::Mac => PASTE_VIA_FILE_UPLOAD_MAC,
        Platform::Linux => PASTE_VIA_FILE_UPLOAD_LINUX,
    };
    [KeyBinding::new(
        chord,
        PasteViaFileUpload,
        Some(DIRECT_AGENT_CONTEXT),
    )]
}

/// Paste via file upload's binding, for its row of [`TERMINAL_KEYS`].
fn bind_paste_via_file_upload(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, PasteViaFileUpload, Some(TERMINAL_CONTEXT))
}

/// Shift+PageUp's binding, for its row of [`TERMINAL_KEYS`].
fn bind_page_up(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, ScrollTerminalPageUp, Some(TERMINAL_CONTEXT))
}

/// Shift+PageDown's binding, for its row of [`TERMINAL_KEYS`].
fn bind_page_down(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, ScrollTerminalPageDown, Some(TERMINAL_CONTEXT))
}

/// Cmd+A's binding, for its row of [`TERMINAL_KEYS`].
fn bind_select_all(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, SelectAllInTerminal, Some(TERMINAL_CONTEXT))
}

/// Keep Copy in the terminal context so text fields retain their own bindings (R-8NRAE).
fn bind_copy(chord: &'static str) -> KeyBinding {
    KeyBinding::new(chord, CopyTerminalSelection, Some(TERMINAL_CONTEXT))
}

/// An app shortcut: Command on a Mac, Ctrl+Shift on Linux.
const fn app(mac: &'static str, linux: &'static str, what: &'static str) -> TerminalKey {
    TerminalKey {
        mac: Some(mac),
        linux: Some(linux),
        owner: KeyOwner::App,
        what,
        bind: None,
    }
}

/// An app shortcut that exists only in the Mac app (the app menu's chords).
const fn mac_app(mac: &'static str, what: &'static str) -> TerminalKey {
    TerminalKey {
        mac: Some(mac),
        linux: None,
        owner: KeyOwner::App,
        what,
        bind: None,
    }
}

/// A chord that is the same on both platforms.
const fn both(chord: &'static str, owner: KeyOwner, what: &'static str) -> TerminalKey {
    TerminalKey {
        mac: Some(chord),
        linux: Some(chord),
        owner,
        what,
        bind: None,
    }
}

/// Who the key pressed in `event`, in a focused terminal on this platform, belongs to. The terminal calls this for every
/// key that reaches its listener: it drops a [`KeyOwner::App`] or [`KeyOwner::Terminal`] key, press and held repeats
/// alike, and hands a [`KeyOwner::Program`] key to its input mapping. Once an app shortcut is bound, the binding takes
/// the key and this is never asked; a held repeat then runs the binding again, unless its action is in
/// `ONCE_PER_PRESS`, whose guard stops the repeat before the binding or the terminal sees it.
///
/// A key a binding handled never reaches the terminal, so this answers only for the keys that do. It matches the way
/// GPUI matches a binding ([`Keystroke::should_match`]), so a key counts as a chord here exactly when a binding for
/// that chord would take it. The shortcuts matched by the physical key never get here: [`PHYSICAL_KEYS`]' interceptor
/// stops them first.
pub fn terminal_key_owner(event: &KeyDownEvent) -> KeyOwner {
    owner_on(THIS_PLATFORM, event)
}

/// [`terminal_key_owner`] on `platform`, so the Mac's answers can be tested where the suite runs, on Linux. Crate-only:
/// the app asks about the platform it runs on, through [`terminal_key_owner`]; only the tests ask about another.
pub(crate) fn owner_on(platform: Platform, event: &KeyDownEvent) -> KeyOwner {
    let keystroke = &event.keystroke;
    TERMINAL_KEYS
        .iter()
        .find(|key| {
            key.chord(platform)
                .and_then(|chord| Keystroke::parse(chord).ok())
                .is_some_and(|chord| {
                    keystroke.should_match(&KeybindingKeystroke::from_keystroke(chord))
                })
        })
        .map_or(KeyOwner::Program, |key| key.owner)
}

// ---- Shortcuts matched by the physical key ---------------------------------------------------------------------------

/// A key named by its place on the keyboard rather than by what it prints: its native identity on each platform, and
/// the character a US layout prints there unshifted, for events that carry no identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhysicalKeyId {
    /// The XKB position name, on Linux: `AE01` is the main row's first digit key whatever the layout prints on it, and
    /// the keypad's keys have names of their own (`KP1`).
    pub xkb: &'static str,
    /// The macOS virtual keycode (the `kVK_ANSI_*` codes), which also names a position rather than a character.
    pub mac: u16,
    /// What a US layout prints on the key unshifted.
    pub us: &'static str,
}

impl PhysicalKeyId {
    /// Whether `event` was typed at this key: by the event's native identity when it has one, and by its logical key
    /// as a US layout prints it unshifted when it has none.
    ///
    /// The native identity is what R-1SFYJ asks for ("regardless of the printed character"), and it is never
    /// second-guessed: an identity that names another key is another key, even when the layout printed this one's
    /// character. The logical fallback applies only to events without any identity, and for the chords in
    /// [`PHYSICAL_KEYS`] it does not undercut that rule: on real hardware the events without an identity are
    /// input-method commits of ASCII text and replayed keystrokes (`vendor/README.md`, "The patch layers"), never a Cmd
    /// or Ctrl+Shift chord. It exists so the keys the test bridge injects, and simulated test keys, can press these
    /// shortcuts.
    ///
    /// NOTE: For a bare key (the quick-launch sequence's number keys, which take no modifiers) that reasoning does not
    /// hold: a digit an input method commits, the keypad's included, has no identity and reads as the main row's
    /// digit here. A caller that matches bare keys decides whether that matters to it.
    pub fn typed_in(&self, event: &KeyDownEvent) -> bool {
        match &event.native_key {
            Some(native) => match &native.identity {
                NativeKeyIdentity::Xkb(name) => name.as_ref() == self.xkb,
                NativeKeyIdentity::Mac(code) => *code == self.mac,
            },
            None => event.keystroke.key == self.us,
        }
    }
}

/// The key at `xkb` (Linux), `mac` (macOS), printing `us` on a US layout.
const fn key(xkb: &'static str, mac: u16, us: &'static str) -> PhysicalKeyId {
    PhysicalKeyId { xkb, mac, us }
}

/// The modifiers a physical-key shortcut is typed with, exactly: Option (Alt) and Fn are never part of one, and any
/// modifier beyond these keeps the chord from matching (R-NV6YA, R-T9ZRX: "no extra modifiers").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChordModifiers {
    /// Command on a Mac (GPUI's `platform` modifier, Super on Linux).
    pub command: bool,
    /// Ctrl.
    pub control: bool,
    /// Shift, as the key event's original Shift (a symbol's logical keystroke drops it).
    pub shift: bool,
}

/// Command alone.
const COMMAND: ChordModifiers = ChordModifiers {
    command: true,
    control: false,
    shift: false,
};
/// Command and Shift.
const COMMAND_SHIFT: ChordModifiers = ChordModifiers {
    command: true,
    control: false,
    shift: true,
};
/// Ctrl and Shift, the Linux app's form of every app shortcut.
const CONTROL_SHIFT: ChordModifiers = ChordModifiers {
    command: false,
    control: true,
    shift: true,
};

/// One row of [`PHYSICAL_KEYS`]: the key, its exact modifiers on each platform, and the action it runs.
#[derive(Clone, Copy)]
pub struct PhysicalKey {
    pub key: PhysicalKeyId,
    pub mac: ChordModifiers,
    pub linux: ChordModifiers,
    pub action: &'static dyn Action,
}

impl PhysicalKey {
    /// The modifiers this row is typed with on `platform`.
    pub fn modifiers(&self, platform: Platform) -> ChordModifiers {
        match platform {
            Platform::Mac => self.mac,
            Platform::Linux => self.linux,
        }
    }
}

/// Every shortcut matched by key position (R-XQ00Q) rather than by the key's printed character, with the modifiers the
/// old app used at the reference commit: Command on a Mac and Ctrl+Shift on Linux, and Command+Shift on a Mac for
/// terminal text size. Tab switching, which the old app did not have, uses Command+Shift on a Mac and Ctrl+Shift on
/// Linux, as its plan decided. A row's action runs from anywhere in the window, a focused terminal and a
/// text field included, and the key goes no further (the module docs' "Shortcuts matched by the physical key"). The
/// handler still decides whether the shortcut can act in the current UI.
///
/// A row is the whole of a new shortcut: its key's identities are data in the row. One row per line, so that a new
/// shortcut only adds a line.
#[rustfmt::skip]
pub const PHYSICAL_KEYS: &[PhysicalKey] = &[
    // R-Q0EMW: 1–9 then 0, the main row's digits. The Mac's digit keycodes are not in
    // numeric order.
    number_key(key("AE01", 0x12, "1"), &TemplateNumberKey { digit: 1 }),
    number_key(key("AE02", 0x13, "2"), &TemplateNumberKey { digit: 2 }),
    number_key(key("AE03", 0x14, "3"), &TemplateNumberKey { digit: 3 }),
    number_key(key("AE04", 0x15, "4"), &TemplateNumberKey { digit: 4 }),
    number_key(key("AE05", 0x17, "5"), &TemplateNumberKey { digit: 5 }),
    number_key(key("AE06", 0x16, "6"), &TemplateNumberKey { digit: 6 }),
    number_key(key("AE07", 0x1A, "7"), &TemplateNumberKey { digit: 7 }),
    number_key(key("AE08", 0x1C, "8"), &TemplateNumberKey { digit: 8 }),
    number_key(key("AE09", 0x19, "9"), &TemplateNumberKey { digit: 9 }),
    number_key(key("AE10", 0x1D, "0"), &TemplateNumberKey { digit: 0 }),
    // R-NV6YA: Keyboard shortcuts, at the US slash's key.
    PhysicalKey { key: key("AB10", 0x2C, "/"), mac: COMMAND, linux: CONTROL_SHIFT, action: &ShowKeyboardShortcuts },
    // R-B0PDJ: text size, at the US positions of = and −.
    PhysicalKey { key: key("AE12", 0x18, "="), mac: COMMAND_SHIFT, linux: CONTROL_SHIFT, action: &IncreaseTerminalTextSize },
    PhysicalKey { key: key("AE11", 0x1B, "-"), mac: COMMAND_SHIFT, linux: CONTROL_SHIFT, action: &DecreaseTerminalTextSize },
    // R-T9ZRX: use the bracket positions even when Shift changes the printed characters.
    PhysicalKey { key: key("AD11", 0x21, "["), mac: COMMAND_SHIFT, linux: CONTROL_SHIFT, action: &PreviousTerminalTab },
    PhysicalKey { key: key("AD12", 0x1E, "]"), mac: COMMAND_SHIFT, linux: CONTROL_SHIFT, action: &NextTerminalTab },
];

/// A template number key's row: Command+digit on a Mac, Ctrl+Shift+digit on Linux.
const fn number_key(key: PhysicalKeyId, action: &'static dyn Action) -> PhysicalKey {
    PhysicalKey {
        key,
        mac: COMMAND,
        linux: CONTROL_SHIFT,
        action,
    }
}

/// The first row of [`PHYSICAL_KEYS`] whose key `event` was typed at, whatever modifiers were held: for code that matches
/// these keys bare, such as the quick-launch sequence's number keys (the row's action says which digit:
/// `row.action.as_any().downcast_ref::<TemplateNumberKey>()`). [`PhysicalKeyId::typed_in`] says how the key is read,
/// and its NOTE what a bare match should know.
pub fn physical_key_at(event: &KeyDownEvent) -> Option<&'static PhysicalKey> {
    PHYSICAL_KEYS.iter().find(|row| row.key.typed_in(event))
}

/// The row of [`PHYSICAL_KEYS`] that `event` presses on `platform`, if any: its key and exactly its modifiers. Shift is
/// read from the native event when it has one, because the logical keystroke drops Shift from a symbol (on Linux,
/// Ctrl+Shift+1 arrives as Ctrl+`!`). Crate-only, with the platform passed in like [`owner_on`], so the Mac's rows can
/// be tested on Linux; the app asks about its own platform.
pub(crate) fn physical_on(
    platform: Platform,
    event: &KeyDownEvent,
) -> Option<&'static PhysicalKey> {
    let modifiers = &event.keystroke.modifiers;
    if modifiers.alt || modifiers.function {
        return None;
    }
    let held = ChordModifiers {
        command: modifiers.platform,
        control: modifiers.control,
        shift: event
            .native_key
            .as_ref()
            .map_or(modifiers.shift, |native| native.shift),
    };
    PHYSICAL_KEYS
        .iter()
        .find(|row| row.key.typed_in(event) && row.modifiers(platform) == held)
}
