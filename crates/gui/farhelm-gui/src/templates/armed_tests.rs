//! Tests of the armed quick-launch sequence: how a key is sorted (pure, on both platforms, ported from the old
//! classifier's oracle `js-tests/template-shortcuts.test.js` at reference commit `24bc0580`), and everything else in the
//! real main view over the helm client's fake: arming, what the capture takes and lets through, each cancel, the pill's
//! content and place, Enter and the reset.
//!
//! The window tests press keys the way the platform delivers them (`test_support::keys`, or a raw key-down for a held
//! repeat). The open session's terminal is a fake stream the test brings live, so "never reaches the program" is read
//! off the input requests that stream received. The pill is found by its `sequence-pill` selector and read from the
//! frame's painted text, and its accessible name from the frame's nodes. Every step ends in one of the shared harness's
//! step helpers, so the focus and layer invariants are checked after each.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use farhelm_input_mapping::Platform;
use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, CollectionMeta, CollectionState, KeyedEntry,
    Preferences,
};
use gpui::{
    AppContext as _, InteractiveElement as _, IntoElement, KeyDownEvent, Keystroke, Modifiers,
    NativeKey, NativeKeyIdentity, ParentElement as _, Styled as _, TestAppContext,
    VisualTestContext, div, px,
};

use super::armed::{Key, PillView, armed_sequence, classify, is_armed};
use super::sequence::{Entry, Input, Sequence};
use super::shortcuts::Bindings;
use crate::actions::{self, BeginSequence, SEQUENCE_PREFIX_CHORD};
use crate::components::{ENTRANCE, HoverHelp, TextInput, TextInputState};
use crate::launcher::view_tests::fixture_hosts;
use crate::layers::{self, Anchor, Pill, PillPlacement};
use crate::session_list::host_rail::tests::node;
use crate::session_list::tests::{listing, painted, preferences_state, session};
use crate::session_pane::details::{BAR_ID, MIN_HEIGHT};
use crate::test_support::{self, advance, bounds, frame, keys, meta, settle};
use crate::{launcher, local_state, ticker};

// ---- Sorting keys ----------------------------------------------------------------------------------------------------

/// `chord` as the simulated platform delivers it: no native identity, and the character it types where it types one.
fn typed(chord: &'static str) -> KeyDownEvent {
    KeyDownEvent {
        native_key: None,
        keystroke: Keystroke::parse(chord).unwrap().with_simulated_ime(),
        is_held: false,
        prefer_character_input: false,
    }
}

/// A key-down with a native identity, typing `key_char` (or nothing) with no modifiers, as a real keyboard sends it.
fn native(identity: NativeKeyIdentity, key: &str, key_char: Option<&str>) -> KeyDownEvent {
    KeyDownEvent {
        native_key: Some(NativeKey {
            identity,
            shift: false,
        }),
        keystroke: Keystroke {
            modifiers: Modifiers::none(),
            key: key.into(),
            key_char: key_char.map(str::to_owned),
        },
        is_held: false,
        prefer_character_input: false,
    }
}

/// The app chords on `platform`: its number-key modifiers with 3, its ⚡ chord and its prefix.
fn chords(platform: Platform) -> [&'static str; 3] {
    match platform {
        Platform::Mac => ["cmd-3", "cmd-p", "cmd-x"],
        Platform::Linux => ["ctrl-shift-3", "ctrl-shift-p", "ctrl-shift-x"],
    }
}

/// The accepted sequence keys still follow the old classifier's oracle. A key sorted wrong either
/// leaks into the terminal's program or silently drops typing. Specified, on both platforms: the number chord queues its
/// digit and the ⚡ chord the mark, by the platform's modifiers; the prefix is the prefix; a bare digit is a number key
/// carrying the character its layout prints (`é` on the key at 1's position); letters, Shift capitals and an astral
/// character are characters, and so is the accent of a Mac accent key; Space with or without Shift, plain Tab and plain
/// Backspace are the model's; plain Enter resolves; Escape with any modifiers cancels.
#[test]
fn sequence_keys_are_sorted_as_the_old_classifier_did() {
    for platform in [Platform::Mac, Platform::Linux] {
        let [number, mark, prefix] = chords(platform);
        let sorted = |event: &KeyDownEvent| classify(platform, event);
        assert_eq!(
            sorted(&typed(number)),
            Key::Input(Input::NumberChord("3".into()))
        );
        assert_eq!(sorted(&typed(mark)), Key::Input(Input::MarkChord));
        assert_eq!(sorted(&typed(prefix)), Key::Prefix);
        let digit = Input::Digit {
            key: "3".into(),
            text: '3',
        };
        assert_eq!(sorted(&typed("3")), Key::Input(digit));
        let french_one = match platform {
            Platform::Mac => NativeKeyIdentity::Mac(0x12),
            Platform::Linux => NativeKeyIdentity::Xkb("AE01".into()),
        };
        let layout_digit = Input::Digit {
            key: "1".into(),
            text: 'é',
        };
        assert_eq!(
            sorted(&native(french_one, "é", Some("é"))),
            Key::Input(layout_digit),
            "{platform:?}: the key at 1's position is number key 1, typing what it prints"
        );
        for (chord, c) in [("a", 'a'), ("shift-a", 'A'), ("p", 'p')] {
            assert_eq!(
                sorted(&typed(chord)),
                Key::Input(Input::Character(c)),
                "{chord}"
            );
        }
        let crab = native(NativeKeyIdentity::Xkb("AD07".into()), "u", Some("🦀"));
        assert_eq!(sorted(&crab), Key::Input(Input::Character('🦀')));
        // An accent key on a Mac is left to text input in a terminal, but a name such as `bob's` still needs its accent.
        let mut accent = native(NativeKeyIdentity::Mac(0x27), "'", Some("'"));
        accent.prefer_character_input = true;
        assert_eq!(sorted(&accent), Key::Input(Input::Character('\'')));
        for space in ["space", "shift-space"] {
            assert_eq!(sorted(&typed(space)), Key::Input(Input::Space), "{space}");
        }
        assert_eq!(sorted(&typed("tab")), Key::Tab);
        assert_eq!(sorted(&typed("backspace")), Key::Input(Input::Backspace));
        assert_eq!(sorted(&typed("enter")), Key::Enter);
        for escape in ["escape", "shift-escape", "ctrl-escape"] {
            assert_eq!(sorted(&typed(escape)), Key::Escape, "{escape}");
        }
    }
}

/// A stray key must never hand the next Enter to the program. Both platforms keep unsupported input in the
/// bar, including modified editing keys, while still letting deliberate unrelated shortcuts through.
#[test]
fn only_unrelated_shortcuts_pass_through() {
    assert_eq!(classify(Platform::Linux, &typed("alt-a")), Key::Shortcut);
    let mut option = typed("alt-l");
    option.keystroke.key_char = Some("@".into());
    assert_eq!(classify(Platform::Mac, &option), Key::Ignore);

    let mut enlarge = native(NativeKeyIdentity::Xkb("AE12".into()), "dead_grave", None);
    enlarge.keystroke.modifiers.control = true;
    enlarge.native_key.as_mut().unwrap().shift = true;
    assert_eq!(classify(Platform::Linux, &enlarge), Key::Shortcut);

    for platform in [Platform::Mac, Platform::Linux] {
        let sorted = |event: &KeyDownEvent| classify(platform, event);
        let extra = match platform {
            Platform::Mac => ["cmd-shift-3", "cmd-shift-p", "cmd-alt-3", "cmd-w"],
            Platform::Linux => [
                "ctrl-shift-alt-3",
                "ctrl-shift-alt-p",
                "ctrl-3",
                "ctrl-shift-backspace",
            ],
        };
        for chord in [
            "shift-tab",
            "shift-backspace",
            "shift-enter",
            "ctrl-enter",
            "down",
            "left",
            "f5",
            "ctrl-left",
            "alt-backspace",
        ] {
            assert_eq!(sorted(&typed(chord)), Key::Ignore, "{platform:?}: {chord}");
        }
        for chord in ["ctrl-a"].into_iter().chain(extra) {
            assert_eq!(
                sorted(&typed(chord)),
                Key::Shortcut,
                "{platform:?}: {chord}"
            );
        }
        let dead = native(
            NativeKeyIdentity::Xkb("AD11".into()),
            "dead_circumflex",
            None,
        );
        assert_eq!(sorted(&dead), Key::Ignore, "a dead key types nothing yet");
        let control = native(NativeKeyIdentity::Xkb("AD07".into()), "u", Some("\u{1}"));
        assert_eq!(sorted(&control), Key::Ignore, "a control character");
        let keypad = match platform {
            Platform::Mac => NativeKeyIdentity::Mac(0x55),
            Platform::Linux => NativeKeyIdentity::Xkb("KP3".into()),
        };
        assert_eq!(
            sorted(&native(keypad, "3", Some("3"))),
            Key::Ignore,
            "{platform:?}: a keypad digit"
        );
    }
}

// ---- The window ------------------------------------------------------------------------------------------------------

/// The templates the tests start with, in the helm's order: a ⚡ template, a number key's, and names a word can match.
const TEMPLATES: [&str; 9] = [
    "my-codex",
    "other-web",
    "web",
    "web-a\u{200b}",
    "web-b",
    "web-c",
    "web-d",
    "web-e",
    "webbuilder",
];

/// The templates collection holding `names`, in that order, available or not.
fn templates(names: &[&str], availability: Availability) -> CollectionState {
    CollectionState {
        collection: Collection::Templates,
        meta: CollectionMeta {
            availability,
            ..meta(names)
        },
        entries: names
            .iter()
            .map(|name| KeyedEntry {
                key: (*name).into(),
                value: serde_json::to_value(LaunchTemplate {
                    name: (*name).into(),
                    fields: TemplateFields::default(),
                })
                .unwrap(),
            })
            .collect(),
    }
}

/// The preferences collection: session a visited, `webbuilder` holding ⚡, and number key 1 bound to `one`.
fn bindings(one: &str) -> CollectionState {
    preferences_state(Preferences {
        visit_history: vec!["a".into()],
        quick_launch_template: Some("webbuilder".into()),
        template_shortcuts: BTreeMap::from([("1".to_owned(), one.to_owned())]),
        // `welcome_seen` has been inert since the startup Welcome card was removed; fixtures keep it to avoid churn.
        welcome_seen: Some(true),
        ..Preferences::default()
    })
}

/// `state` as a change the helm pushes.
fn change(state: CollectionState) -> CollectionChanges {
    CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: Vec::new(),
    }
}

/// The real main view over the fake helm ([`test_support::MainWindow`]), with this module's steps.
type Main<'a> = test_support::MainWindow<'a>;

/// The main view connected with session a open (or no sessions at all), [`TEMPLATES`] and [`bindings`], its pane's
/// terminal live and focused when there is one.
fn open_main(cx: &mut TestAppContext, with_session: bool) -> Main<'_> {
    let sessions = if with_session {
        listing(&["a"], &[session("a")])
    } else {
        listing(&[], &[])
    };
    let snapshot = vec![
        sessions,
        bindings("my-codex"),
        templates(&TEMPLATES, Availability::Available),
    ];
    let mut main = test_support::open_main(cx, snapshot);
    if with_session {
        main.terminal_live();
    }
    main
}

impl Main<'_> {
    /// Press the prefix, which must arm a sequence.
    fn arm(&mut self) {
        keys(self.cx, SEQUENCE_PREFIX_CHORD);
        assert!(self.armed(), "the premise: the prefix armed a sequence");
    }

    fn armed(&mut self) -> bool {
        self.cx.update(|_, cx| is_armed(cx))
    }

    /// The armed sequence's queue and unfinished word.
    fn state(&mut self) -> (Vec<Entry>, String) {
        let sequence = self.cx.update(|_, cx| armed_sequence(cx));
        let sequence = sequence.expect("the premise: a sequence is armed");
        (sequence.entries().to_vec(), sequence.word().to_owned())
    }

    /// Every line of text the frame painted, joined with single spaces.
    fn text(&mut self) -> String {
        painted(&frame(self.cx)).join(" ")
    }

    fn pill_drawn(&mut self) -> bool {
        self.cx.debug_bounds("sequence-pill").is_some()
    }

    /// Send a key-down for `chord` as the platform reports an auto-repeat of a key held down.
    fn held(&mut self, chord: &'static str) {
        let mut event = typed(chord);
        event.is_held = true;
        self.cx.simulate_event(event);
        settle(self.cx);
    }
}

/// Assert the sequence is over: nothing armed, no capture left in the slot, and no pill drawn.
fn assert_ended(main: &mut Main<'_>, why: &str) {
    assert!(!main.armed(), "{why}: no sequence is armed");
    assert!(
        !main.cx.update(|_, cx| actions::key_capture_armed(cx)),
        "{why}: the capture is disarmed"
    );
    assert!(!main.pill_drawn(), "{why}: the pill is gone");
}

/// R-NJ651 and R-HMNHB: the prefix works from a focused terminal, which "counts as the terminal, not as a text field",
/// and while armed "typed characters never reach the terminal's program". A sequence key that leaked would type into
/// the agent. Specified: from the open session's terminal the prefix shows the pill and sends nothing; letters, a bare
/// digit, Space and Backspace then build the sequence (a digit with no word queues its key, Space queues the word) and
/// none reaches the program.
#[gpui::test]
fn the_prefix_from_a_terminal_arms_a_sequence_that_takes_every_key(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    assert!(main.text().contains("Launch sequence:"), "the pill shows");
    keys(main.cx, "1 w e b x backspace space shift-c");
    assert_eq!(
        main.state(),
        (
            vec![Entry::Number("1".into()), Entry::Word("web".into())],
            "C".into()
        )
    );
    assert_eq!(main.program_input(), 0, "nothing reached the program");
    assert!(
        test_support::terminal_focused(main.cx),
        "the terminal kept focus"
    );
}

/// Composed text can reach the focused input handler without any key-down for the capture to intercept.
/// While the pill is open that text reaches neither the program nor the sequence. Escape restores typing.
#[gpui::test]
fn a_composed_commit_during_quick_launch_stays_out_of_the_terminal(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    assert!(main.pill_drawn());
    assert!(
        main.cx
            .update(|window, cx| window.driver_insert_text("日本語", cx))
    );
    settle(main.cx);
    assert_eq!(main.program_input(), 0);
    assert_eq!(main.state(), (Vec::new(), String::new()));
    assert!(main.pill_drawn());

    keys(main.cx, "escape");
    assert_ended(&mut main, "after Escape");
    assert_eq!(main.program_input(), 0);
    assert!(
        main.cx
            .update(|window, cx| window.driver_insert_text("日本語", cx))
    );
    settle(main.cx);
    assert_eq!(main.program_input(), 1);
}

/// With no session open the pill sits over the main area, and the prefix must work from there too (R-CST41: "centered
/// over the main area when no session is open"). Specified: over an empty fleet the prefix arms a sequence whose pill
/// is centered on the main pane, within a pixel.
#[gpui::test]
fn the_prefix_with_no_session_open_centers_the_pill_on_the_main_area(cx: &mut TestAppContext) {
    let mut main = open_main(cx, false);
    main.arm();
    let (pill, pane) = (
        bounds(main.cx, "sequence-capsule"),
        bounds(main.cx, "main-pane"),
    );
    let (at, want) = (pill.center(), pane.center());
    assert!(
        (at.x - want.x).abs() <= px(1.) && (at.y - want.y).abs() <= px(1.),
        "the pill at {at:?} is centered on the main pane at {want:?}"
    );
}

/// R-NJ651: "Text fields outside the session launcher keep their normal Cut or text-direction key". On Linux the prefix
/// is a chord GPUI Kit's field binds to nothing, so without the text field's own row it would arm a sequence while the
/// user is typing in a filter. Specified: with a Kit field focused, the prefix runs no `BeginSequence` and leaves the
/// field's text alone; on a button beside it, the prefix runs it.
#[gpui::test]
fn a_text_field_keeps_the_prefix(cx: &mut TestAppContext) {
    let begun = Rc::new(Cell::new(0));
    let field: Rc<RefCell<Option<TextInputState>>> = Rc::new(RefCell::new(None));
    let button = cx.update(|cx| cx.focus_handle().tab_stop(true));
    let (counted, kept, focus) = (begun.clone(), field.clone(), button.clone());
    let cx = test_support::open(cx, move |window, cx| {
        let state = kept
            .borrow_mut()
            .get_or_insert_with(|| TextInputState::new(window, cx))
            .clone();
        let counted = counted.clone();
        div()
            .flex()
            .gap(px(8.))
            .on_action(move |_: &BeginSequence, _, _| counted.set(counted.get() + 1))
            .child(
                div()
                    .debug_selector(|| "field-box".into())
                    .w(px(120.))
                    .child(TextInput::new(
                        "field",
                        &state,
                        "Filter",
                        HoverHelp::tooltip("A test field"),
                    )),
            )
            .child(test_support::button("control", &focus))
            .into_any_element()
    });
    let state = field.borrow().clone().expect("the field was drawn");
    test_support::click(cx, "field-box");
    keys(cx, "a b");
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert_eq!(begun.get(), 0, "the prefix in the field began nothing");
    assert_eq!(cx.update(|_, cx| state.text(cx)).as_ref(), "ab");

    keys(cx, "tab");
    assert!(
        test_support::focused(cx, &button),
        "the premise: the button has focus"
    );
    keys(cx, SEQUENCE_PREFIX_CHORD);
    assert_eq!(begun.get(), 1, "outside a text field the prefix begins");
}

/// R-APRGK: "Escape cancels and is consumed". Escape reaching the terminal would send ESC to the agent, which in some
/// harnesses interrupts its turn. Specified: Escape ends the sequence (no capture, no pill) and the program is sent
/// nothing; the next key goes to the program as usual.
#[gpui::test]
fn escape_cancels_and_never_reaches_the_program(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    keys(main.cx, "w escape");
    assert_ended(&mut main, "after Escape");
    assert_eq!(main.program_input(), 0, "neither key reached the program");
    keys(main.cx, "q");
    assert_eq!(main.program_input(), 1, "typing reaches the program again");
}

/// Deliver the next display frame, as the platform's frame source would, let the redraw it causes settle, and return
/// how many frame requests were waiting for it: what a running fade asks for to draw again (the same reading the
/// entrance's own tests use; the test platform has no frame source of its own).
fn next_frame(cx: &mut VisualTestContext) -> usize {
    let waiting = cx.update(|window, cx| window.simulate_next_frame(cx));
    settle(cx);
    waiting
}

/// R-CST41: the pill fades in over 200 ms, has no entrance motion under reduced motion, and never loops. The entrance
/// is keyed so each armed sequence fades once: a fade that restarted on every typed key would flicker, and one that
/// never ran again would leave the second sequence without its cue. Showing the pill asks for one ordinary redraw
/// either way, so a running fade is told apart by asking again on the frame after it.
/// Specified: just after arming, a second frame is still asked for (the fade runs); once the fade is over, a typed key
/// asks for no frame beyond its own redraw (no restart); a new sequence after a cancel fades again; with motion
/// reduced, nothing is asked for after the first frame.
#[gpui::test]
fn the_pill_fades_in_once_per_sequence(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    next_frame(main.cx);
    assert!(
        next_frame(main.cx) > 0,
        "arming starts the fade, which keeps asking"
    );
    advance(main.cx, ENTRANCE * 2);
    next_frame(main.cx);
    assert_eq!(next_frame(main.cx), 0, "the premise: the fade is over");
    keys(main.cx, "w");
    assert_eq!(
        main.state().1,
        "w",
        "the premise: the key joined the armed sequence"
    );
    next_frame(main.cx);
    assert_eq!(
        next_frame(main.cx),
        0,
        "a typed key does not start the fade again"
    );
    keys(main.cx, "escape");
    assert_ended(&mut main, "after Escape");
    main.arm();
    next_frame(main.cx);
    assert!(next_frame(main.cx) > 0, "a new sequence fades in again");
    keys(main.cx, "escape");

    main.cx.update(|_, cx| ticker::set_reduced_motion(true, cx));
    main.arm();
    next_frame(main.cx);
    assert_eq!(
        next_frame(main.cx),
        0,
        "with motion reduced the pill appears at once"
    );
}

/// A stray key followed by more typing and Enter could answer a permission question in the focused terminal.
/// Exercise the native keypad path too. A simulated "3" alone would exercise the main row instead.
#[gpui::test]
fn unexpected_keys_keep_typing_and_the_terminator_out_of_the_program(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    for finish in ["escape", "enter"] {
        main.arm();
        keys(main.cx, "w");
        let keypad = match actions::THIS_PLATFORM {
            Platform::Mac => NativeKeyIdentity::Mac(0x55),
            Platform::Linux => NativeKeyIdentity::Xkb("KP3".into()),
        };
        main.cx.simulate_event(native(keypad, "3", Some("3")));
        settle(main.cx);
        keys(
            main.cx,
            "down left home end delete shift-tab shift-enter shift-backspace",
        );
        main.held("down");
        keys(main.cx, "e b");
        assert_eq!(main.state(), (vec![], "web".into()));
        assert!(main.pill_drawn());
        // Finish with an empty word so Enter has no template to launch.
        keys(main.cx, "backspace backspace backspace");
        keys(main.cx, finish);
        assert_ended(&mut main, finish);
        assert_eq!(main.program_input(), 0, "nothing leaked through {finish}");
    }
}

/// R-APRGK: "Meta, Control and Shift on their own do not cancel", and R-22S0V: "Repeated held keys add nothing". The
/// user holds Shift for a capital or Ctrl+Shift for a number chord, so a lone modifier must not end the sequence; and a
/// held digit that queued its template on every repeat would launch it many times. Specified: modifier changes alone
/// keep the sequence armed and unchanged; a digit held for two repeats queues once; a held prefix (the arming press's
/// own repeats) changes nothing; a fresh prefix ends the sequence without reaching the program.
#[gpui::test]
fn modifiers_alone_and_held_repeats_change_nothing(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    for modifiers in [
        Modifiers::shift(),
        Modifiers::control(),
        Modifiers::command(),
    ] {
        main.cx.simulate_modifiers_change(modifiers);
        settle(main.cx);
    }
    main.cx.simulate_modifiers_change(Modifiers::none());
    settle(main.cx);
    assert!(main.armed(), "lone modifiers did not cancel");
    main.held(SEQUENCE_PREFIX_CHORD);
    keys(main.cx, "1");
    main.held("1");
    main.held("1");
    assert_eq!(
        main.state(),
        (vec![Entry::Number("1".into())], String::new())
    );
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    assert_ended(&mut main, "after a second prefix");
    assert_eq!(main.program_input(), 0, "nothing reached the program");
}

/// Why this matters: Enter, Escape and a second prefix are taken by the sequence, but the key stays down a moment longer
/// than the sequence lives. Its repeats used to go to the focused terminal, where Enter submits what the agent's prompt
/// holds and Escape interrupts its turn (R-22S0V). On a Mac a repeat carries the modifiers held at that moment, so the
/// prefix let go Cmd first repeats as a plain letter, which would type.
///
/// Specified, from the open session's terminal: Enter on an empty sequence, Escape and a second prefix each end the
/// sequence, and their repeats send the program nothing, also once the prefix's modifiers are up. A fresh press of
/// Enter or Escape right after reaches the program, and a fresh prefix arms a new sequence.
#[gpui::test]
fn a_key_held_after_it_ends_a_sequence_goes_nowhere(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    for key in ["enter", "escape"] {
        main.arm();
        keys(main.cx, key);
        assert_ended(&mut main, key);
        main.held(key);
        main.held(key);
        assert_eq!(main.program_input(), 0, "held {key} reached the program");
        keys(main.cx, key);
        assert_eq!(main.program_input(), 1, "a fresh {key} counts at once");
    }

    main.arm();
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    assert_ended(&mut main, "a second prefix");
    main.held(SEQUENCE_PREFIX_CHORD);
    assert!(!main.armed(), "the held prefix armed nothing");
    main.held("x");
    main.held("x");
    assert_eq!(main.program_input(), 0, "the held letter typed nothing");
    main.arm();
}

/// Why this matters: a sequence can end over New session, and nothing about that moves focus. A held Escape then closed
/// New and lost what the user had typed, and a held prefix typed its letter into New's focused field once its modifiers
/// were up (R-22S0V). Enter can open New itself, on a refusal, and what it does there must wait for a new press too.
///
/// Specified: Enter on a sequence naming an unknown template opens New, and the Enter's repeats send the helm nothing
/// and leave New open. With New open and focus in its search field, a second prefix ends a sequence begun there, and its
/// repeats, with the modifiers down and then up, arm nothing and type nothing, while a fresh press of the letter types.
/// Escape ends another sequence, and the Escape's repeats leave New open. A fresh Escape closes it.
#[gpui::test]
fn a_key_held_after_it_ends_a_sequence_leaves_new_session_alone(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    keys(main.cx, "z z z enter");
    assert_ended(&mut main, "an unknown name");
    assert!(
        test_support::any_open(main.cx),
        "the premise: the refusal opened New"
    );
    main.helm.commands();
    main.held("enter");
    main.held("enter");
    assert!(main.helm.commands().is_empty(), "held Enter sent nothing");
    assert!(test_support::any_open(main.cx), "New is still open");

    let before = main.text();
    main.arm();
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    assert_ended(&mut main, "a second prefix");
    main.held(SEQUENCE_PREFIX_CHORD);
    for _ in 0..2 {
        assert!(
            !crate::focus_tests::held(main.cx, "x"),
            "the held letter goes no further, so it types nothing"
        );
    }
    assert!(!main.armed(), "the held prefix armed nothing");
    keys(main.cx, "x");
    assert_ne!(main.text(), before, "the premise: New takes typing");
    // With a query typed, Escape closes only the results below it (R-9TKH5), and the last one here is to close New.
    keys(main.cx, "backspace");
    assert_eq!(main.text(), before, "the premise: the field is empty again");

    main.arm();
    keys(main.cx, "escape");
    assert_ended(&mut main, "Escape");
    main.held("escape");
    main.held("escape");
    assert!(
        test_support::any_open(main.cx),
        "held Escape left New session open"
    );
    keys(main.cx, "escape");
    assert!(!test_support::any_open(main.cx), "a fresh Escape closes it");
    assert_eq!(main.program_input(), 0, "nothing reached the program");
}

/// A function key has no edit in the bar, but the user can bind one to dictation. Only the configured
/// key should cancel entry and reach the dictation handler.
#[gpui::test]
fn the_configured_dictation_key_passes_through(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.helm.push(change(preferences_state(Preferences {
        visit_history: vec!["a".into()],
        voice_shortcut: Some("f8".into()),
        ..Default::default()
    })));
    settle(main.cx);
    main.arm();
    keys(main.cx, "f7");
    assert!(main.armed());
    keys(main.cx, "f8");
    assert_ended(&mut main, "dictation");
    assert_eq!(main.program_input(), 0);
}

/// The ending-key guard protects keys the sequence consumed. It must leave an unrelated shortcut and its
/// repeats alone so a user can still send the chord straight to the terminal.
#[gpui::test]
fn a_cancelling_key_that_passes_on_keeps_its_repeats(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    keys(main.cx, "ctrl-c");
    assert_ended(&mut main, "Ctrl+C");
    main.held("ctrl-c");
    main.held("ctrl-c");
    assert_eq!(main.program_input(), 3, "the press and both repeats");
}

/// R-APRGK: "a click, switching windows or opening a dialog cancels". A sequence left armed after the user clicked
/// elsewhere or left the window would take the next keys they type somewhere else. Specified: a press in the window
/// ends the sequence; so does the window going inactive.
#[gpui::test]
fn a_press_or_the_window_going_inactive_cancels(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    // On the terminal, under the pill: the pill takes no press, so the press is the terminal's, and it cancels.
    test_support::click(main.cx, "main-pane");
    assert_ended(&mut main, "after a press");

    main.arm();
    assert!(
        main.cx.update(|window, _| window.is_window_active()),
        "premise: the window is active before it goes inactive"
    );
    main.cx.deactivate_window();
    settle(main.cx);
    assert_ended(&mut main, "after the window went inactive");
}

/// R-NJ651 and R-APRGK: other visible dialogs keep the keyboard, and opening one cancels (the launcher is the one
/// dialog the prefix works in, tested in `dispatch_tests`). Specified: with a dialog open the prefix arms nothing; a
/// dialog that opens while a sequence is armed ends it at the next key, and the sequence does not take that key.
#[gpui::test]
fn a_dialog_keeps_the_keyboard_from_the_prefix_and_an_armed_sequence(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    let start = test_support::handle(main.cx);
    test_support::open_dialog(main.cx, vec![("ok", start.clone())], &start);
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    assert!(!main.armed(), "the prefix armed nothing over the dialog");
    // Closed with Escape, as a user would: the focus coordinator drops a fresh press of the key that closed a dialog
    // for a moment (a repeated key must not act again), and it ties a close it cannot attribute to the last key
    // pressed, which here would be the prefix itself.
    keys(main.cx, "escape");
    settle(main.cx);
    assert!(
        !test_support::any_open(main.cx),
        "the premise: the dialog closed"
    );

    main.arm();
    let start = test_support::handle(main.cx);
    test_support::open_dialog(main.cx, vec![("ok", start.clone())], &start);
    keys(main.cx, "w");
    assert_ended(&mut main, "after a key with a dialog open");
}

/// A refused New form waiting for the user holds a sequence back, since its Enter could start nothing. The prefix used
/// to do nothing then, even after the only notice that says why was dismissed (R-G2CDR). Specified: from the Hosts
/// panel, with the notice dismissed, the prefix brings the form back with its draft and error and arms nothing; held
/// down, it arms no sequence in that form either; let go and pressed again, it does.
#[gpui::test]
fn the_prefix_brings_back_a_waiting_new_form(cx: &mut TestAppContext) {
    let snapshot = vec![
        listing(&["a"], &[session("a")]),
        fixture_hosts(&[0]),
        bindings("my-codex"),
        templates(&TEMPLATES, Availability::Available),
    ];
    let mut main = test_support::open_main(cx, snapshot);
    launcher::entry_tests::a_new_form_waits(&mut main.helm, main.cx);
    test_support::click(main.cx, "notice-dismiss-LaunchNotStarted");
    test_support::click(main.cx, "hosts-panel-toggle");
    let panel = |cx: &mut VisualTestContext| node(&frame(cx), "hosts-panel").is_some();
    assert!(panel(main.cx), "the premise: the Hosts panel shows");
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    launcher::entry_tests::assert_new_form_is_back(main.cx);
    assert!(!panel(main.cx), "the panel went");
    assert!(!main.armed(), "no sequence");
    main.held(SEQUENCE_PREFIX_CHORD);
    assert!(!main.armed(), "nor one from holding the prefix");
    keys(main.cx, SEQUENCE_PREFIX_CHORD);
    assert!(main.armed(), "a fresh prefix arms one in the launcher");
}

/// The pill's accessible name, checked to be a status's. Panics if no pill is drawn or it has no name.
fn pill_name(cx: &mut VisualTestContext) -> String {
    let nodes = frame(cx);
    let pill = node(&nodes, "sequence-pill").expect("the pill is drawn");
    assert_eq!(pill.role, Some(gpui::Role::Status));
    test_support::spoken(pill)
        .expect("the pill has a name")
        .to_owned()
}

/// R-CST41 and R-RJXBB: the pill shows "queued entries as chips and the word in progress", and "a list below the pill
/// shows at most five matching template names, exact matches before prefixes"; names are host text; Tab completes
/// against the current templates and does nothing while they are unavailable. Specified: number key 1, ⚡ and an unbound
/// 9 show as `my-codex`, `webbuilder` and "Unbound key 9"; the word `web` lists `web` then the first four prefix
/// matches (one escaped, `web-e` and `other-web` absent) under the pill without moving it; Tab queues `web`; with the
/// templates unavailable, Tab leaves `webb` as typed. The pill's accessible name says all of it (R-R6TZG), the matches
/// before the keys, only the label and the keys before anything is queued, and no candidates once the word is queued.
#[gpui::test]
fn the_pill_shows_chips_the_word_and_its_candidates(cx: &mut TestAppContext) {
    const HINT: &str = "Type names or number keys · Tab complete · Enter launch · Esc cancel";
    let mut main = open_main(cx, true);
    main.arm();
    assert_eq!(pill_name(main.cx), format!("Launch sequence: {HINT}"));
    let [_, mark, _] = chords(actions::THIS_PLATFORM);
    keys(main.cx, &format!("1 {mark} 9"));
    let before = bounds(main.cx, "sequence-capsule");
    keys(main.cx, "w e b");
    let text = main.text();
    for expected in [
        "my-codex",
        "webbuilder",
        "Unbound key 9",
        "web-a<U+200B>",
        "web-d",
        HINT,
    ] {
        assert!(text.contains(expected), "{expected:?} in {text:?}");
    }
    assert!(
        !text.contains("web-e") && !text.contains("other-web"),
        "{text:?}"
    );
    assert_eq!(
        pill_name(main.cx),
        format!(
            "Launch sequence: my-codex, webbuilder, Unbound key 9, web. \
             Matches: web, web-a<U+200B>, web-b, web-c, web-d. {HINT}"
        )
    );
    let (pill, names) = (
        bounds(main.cx, "sequence-capsule"),
        bounds(main.cx, "sequence-candidates"),
    );
    assert_eq!(
        pill.center().y,
        before.center().y,
        "the names did not move the pill"
    );
    assert!(
        names.top() >= pill.bottom(),
        "the names hang below the pill"
    );

    keys(main.cx, "tab");
    assert_eq!(main.state().0.last(), Some(&Entry::Completed("web".into())));
    assert!(!main.text().contains("web-a<U+200B>"), "no word, no names");
    assert_eq!(
        pill_name(main.cx),
        format!("Launch sequence: my-codex, webbuilder, Unbound key 9, web. {HINT}")
    );

    main.helm.push(change(templates(
        &TEMPLATES,
        Availability::Unavailable {
            error: "busy".into(),
        },
    )));
    settle(main.cx);
    keys(main.cx, "w e b b tab");
    assert_eq!(main.state().1, "webb", "Tab did nothing while unavailable");
}

/// R-BK6BT: "Bindings refresh when the prefix starts", and "Enter captures the bound names currently shown in the
/// pill". A binding moved by an agent while the user types must not change what the chip says or what Enter launches.
/// Specified: number key 1 rebound after the prefix still shows the name it had when the prefix was pressed.
#[gpui::test]
fn bindings_are_copied_when_the_prefix_starts(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    main.helm.push(change(bindings("web-b")));
    settle(main.cx);
    keys(main.cx, "1");
    let text = main.text();
    assert!(
        text.contains("my-codex") && !text.contains("web-b"),
        "{text:?}"
    );
}

/// R-BK6BT: "Enter with nothing queued cancels and opens nothing", and Enter ends the sequence whatever it then does.
/// Specified: Enter on an empty sequence ends it, opens no layer, sends the helm nothing and never reaches the program;
/// Enter on a resolved one ends it too and never reaches the program (what it then launches or opens is the
/// dispatcher's, tested in `dispatch_tests`).
#[gpui::test]
fn enter_ends_the_sequence(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.helm.commands();
    main.arm();
    keys(main.cx, "enter");
    assert_ended(&mut main, "an empty sequence");
    assert!(!test_support::any_open(main.cx), "nothing opened");
    assert!(main.helm.commands().is_empty(), "the helm was sent nothing");
    main.arm();
    keys(main.cx, "1 w e b enter");
    assert_ended(&mut main, "a resolved sequence");
    assert_eq!(main.program_input(), 0, "Enter never reached the program");
}

/// R-KQ634: "An unbound key in a sequence opens Templates with a hint at Enter outside the launcher". Specified: Enter
/// on a sequence holding the unbound key 9 ends it and opens the Templates dialog with the number-key hint.
#[gpui::test]
fn enter_with_an_unbound_key_opens_templates_with_its_hint(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    keys(main.cx, "9");
    assert!(
        !test_support::any_open(main.cx),
        "the key alone opens nothing"
    );
    keys(main.cx, "enter");
    assert_ended(&mut main, "after Enter");
    assert!(test_support::any_open(main.cx), "Templates opened");
    let text = main.text();
    assert!(text.contains("Use the key button next to ⚡"), "{text:?}");
    assert!(text.contains(&super::number_key_name("9")), "{text:?}");
}

/// Enter still answers the sequence's captured bindings (R-H3AH3). If the key has since been assigned,
/// Templates should explain how to bind keys without saying the key is still free.
#[gpui::test]
fn a_key_assigned_after_the_prefix_opens_templates_with_instructions_only(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    keys(main.cx, "9");
    assert!(pill_name(main.cx).contains("Unbound key 9"));
    main.helm.push(change(preferences_state(Preferences {
        visit_history: vec!["a".into()],
        template_shortcuts: BTreeMap::from([("9".into(), "web".into())]),
        ..Preferences::default()
    })));
    settle(main.cx);
    assert_eq!(
        main.cx.update(|_, cx| Bindings::current(cx).key_of("web")),
        Some("9")
    );
    assert!(pill_name(main.cx).contains("Unbound key 9"));
    keys(main.cx, "enter");
    assert_ended(&mut main, "after Enter");
    assert_eq!(
        test_support::label(main.cx, "templates-hint"),
        Some(format!(
            "Use the key button next to ⚡ to assign a number shortcut. Press {} to launch it directly.",
            super::number_key_name("number")
        ))
    );
}

/// R-KD04V: an armed sequence starts over after a reset. A capture that outlived it would go on eating keys behind the
/// inert window. Specified: a reset (the window displaced) ends the sequence and leaves nothing in the slot.
#[gpui::test]
fn a_reset_disarms_the_sequence(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.arm();
    main.helm.displace();
    settle(main.cx);
    assert_ended(&mut main, "after the reset");
}

/// Inside the launcher the pill says "apply" and sits at the bottom of the main area so it does not cover the launcher
/// (R-CST41). Its view is shown directly here, so its place can be measured against a known area; arming it from the
/// launcher is tested in `dispatch_tests`, and its place over a real session pane below. Specified: with no session
/// selected, the launcher form's pill paints "Apply sequence:" and "Enter apply" and is named with them, with its
/// bottom edge 14 pixels above the anchor's.
#[gpui::test]
fn the_launcher_form_says_apply_and_sits_at_the_bottom(cx: &mut TestAppContext) {
    let out: Rc<RefCell<Option<Anchor>>> = Rc::new(RefCell::new(None));
    let kept = out.clone();
    let cx = test_support::open(cx, move |window, cx| {
        let anchor = Anchor::for_element("area-anchor", window, cx);
        kept.replace(Some(anchor.clone()));
        div()
            .debug_selector(|| "area".into())
            .relative()
            .w(px(700.))
            .h(px(300.))
            .child(anchor.track())
            .into_any_element()
    });
    let anchor = out.borrow().clone().expect("the area was drawn");
    cx.update(|window, cx| {
        let view = cx.new(|_| PillView {
            sequence: Sequence::new(Bindings::default()),
            in_launcher: true,
            refusal: None,
        });
        let pill = Pill {
            view: view.into(),
            anchor,
            placement: PillPlacement::Bottom,
        };
        layers::show_pill(pill, window, cx)
    })
    .expect("the pill shows");
    settle(cx);
    assert!(
        cx.update(|_, cx| local_state::selected(cx).is_none()),
        "the premise: no session is selected, so the pill reserves nothing for a details bar"
    );
    let text = painted(&frame(cx)).join(" ");
    assert!(
        text.contains("Apply sequence:") && text.contains("Enter apply"),
        "{text:?}"
    );
    let name = pill_name(cx);
    assert!(
        name.starts_with("Apply sequence: ") && name.contains("Enter apply"),
        "{name:?}"
    );
    let (capsule, area) = (bounds(cx, "sequence-capsule"), bounds(cx, "area"));
    assert!(
        (area.bottom() - px(14.) - capsule.bottom()).abs() <= px(1.),
        "the pill keeps 14 pixels above the area's bottom edge: {capsule:?} in {area:?}"
    );
}

/// Without room for the session's details bar, the launcher's pill sat on the bar and covered its top 16 pixels.
/// Specified: with session `a` open, its bar at the pane's bottom edge and its minimum height, and a word armed in New
/// that draws the candidate box, the lowest of the pill's parts ends 14 pixels above the bar's top, within a pixel.
#[gpui::test]
fn the_launcher_pill_stays_above_an_open_sessions_details_bar(cx: &mut TestAppContext) {
    let mut main = open_main(cx, true);
    main.helm.push(change(fixture_hosts(&[0])));
    settle(main.cx);
    assert!(
        main.cx.update(launcher::entry::open_new),
        "the premise: New opened"
    );
    settle(main.cx);
    main.arm();
    keys(main.cx, "w");
    assert!(
        main.text().contains("Apply sequence:"),
        "the premise: the launcher's form of the pill"
    );
    let capsule = bounds(main.cx, "sequence-capsule");
    let names = main
        .cx
        .debug_bounds("sequence-candidates")
        .expect("the premise: the word draws the candidate box");
    let drawn_bottom = names.bottom().max(capsule.bottom());
    let (bar, pane) = (bounds(main.cx, BAR_ID), bounds(main.cx, "main-pane"));
    assert!(
        (pane.bottom() - bar.bottom()).abs() <= px(1.)
            && (bar.size.height - px(MIN_HEIGHT)).abs() <= px(1.),
        "the premise: the bar is {MIN_HEIGHT} pixels tall at the pane's bottom edge: {bar:?} in {pane:?}"
    );
    assert!(
        (bar.top() - px(14.) - drawn_bottom).abs() <= px(1.),
        "the pill keeps 14 pixels above the bar: it ends at {drawn_bottom:?}, the bar is at {bar:?}"
    );
}
