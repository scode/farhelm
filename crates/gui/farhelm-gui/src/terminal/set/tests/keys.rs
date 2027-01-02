//! Input through the opening tab, with the host's reply, the first screen and the clipboard all under test control.
//! Check the actual input messages. A key, a committed character and a paste can look alike on screen and have
//! different effects in the program.

use gpui::accesskit::Live;
use gpui::{
    ClipboardItem, ExternalPaths, FileDropEvent, Image, ImageFormat, KeyDownEvent, Keystroke,
};

use super::*;
use crate::actions;

/// Start with a live agent. It could act on a leaked Enter even before the host learns of the new tab.
fn opening(cx: &mut TestAppContext) -> (Window<'_>, u64) {
    let mut window = open(cx, snapshot(&[]));
    window.go_live(0, "agent");
    assert_eq!(window.stream_of(None), 0);
    let request = window.start_opening();
    assert_opening_focused(&mut window);
    (window, request)
}

/// Complete the open even after a discard. The shell must take input before the absence of a command there
/// tells us anything about whether the placeholder kept it.
fn ready(window: &mut Window<'_>, request: u64) -> usize {
    window.reply_open(request, "t1");
    window.push_tabs(&["t1"]);
    let shell = window.stream_of(Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    window.go_live(shell, "shell");
    let set = window.set();
    assert!(window.cx.update(|_, cx| {
        let tab = set.read(cx).tabs.iter().find(|tab| tab.id == "t1").unwrap();
        tab.terminal.as_ref().unwrap().read(cx).is_live()
    }));
    assert!(!window.typed_into(0), "the agent received early typing");
    shell
}

/// Collect keys, text and pastes together. An undelivered attempt is itself a failure here.
fn inputs(window: &Window<'_>, stream: usize) -> Vec<GridInput> {
    window
        .received(stream)
        .into_iter()
        .filter_map(|request| {
            let FakeTerminalRequest::Input { input, delivered } = request else {
                return None;
            };
            assert!(delivered, "premature input: {input:?}");
            Some(input)
        })
        .collect()
}

/// Send a platform commit without a key-down, through the input handler GPUI registered in the last frame.
fn commit(window: &mut Window<'_>, text: &str) {
    assert!(window.cx.update(|w, cx| w.driver_insert_text(text, cx)));
    settle(window.cx);
}

/// A clipboard read that stays outstanding until the test answers, as when the selection belongs to another app.
fn begin_paste(window: &mut Window<'_>, item: ClipboardItem, upload: bool) -> Mark {
    assert_opening_focused(window);
    window.cx.simulate_foreign_clipboard(item);
    if upload {
        window.cx.dispatch_action(actions::PasteViaFileUpload);
    } else {
        window.cx.dispatch_action(actions::Paste);
    }
    settle(window.cx);
    let set = window.set();
    window.cx.update(|_, cx| {
        let opening = set.read(cx).opening.as_ref().unwrap();
        assert!(opening.input.pending_paste(), "the tab reserved the paste");
        opening.mark
    })
}

/// The test platform can answer with an empty item but can't return a read error. Inject the failure where the
/// real read completes, after the real Paste action reserved its place. Answer the outstanding read too so it
/// can't keep a task alive at teardown.
fn finish_read(window: &mut Window<'_>, mark: Mark, failed: bool) {
    if failed {
        let set = window.set();
        window
            .cx
            .update(|_, cx| set.update(cx, |set, cx| set.finish_paste(mark, Err(()), false, cx)));
        settle(window.cx);
    }
    assert_eq!(window.cx.answer_clipboard_reads(), 1);
    settle(window.cx);
}

/// Enter can arrive ahead of a slow clipboard. It must stay after the paste, with the paste still a paste,
/// even when the command also includes text committed without a key-down.
#[gpui::test]
fn a_slow_paste_keeps_its_place_in_early_typing(cx: &mut TestAppContext) {
    let (mut window, request) = opening(cx);
    keys(window.cx, "a");
    let mark = begin_paste(
        &mut window,
        ClipboardItem::new_string("blue canoe".into()),
        false,
    );
    commit(&mut window, "日本");
    keys(window.cx, "enter");
    finish_read(&mut window, mark, false);
    let shell = ready(&mut window, request);
    assert!(matches!(
        inputs(&window, shell).as_slice(),
        [
            GridInput::Key { key: first, .. },
            GridInput::Paste { data, last: true },
            GridInput::Text { data: text },
            GridInput::Key { key: last, .. }
        ] if first == "a" && data == "blue canoe" && text == "日本" && last == "Enter"
    ));
}

/// A shell that takes input while the clipboard is still being read must get neither Enter nor a late paste.
/// Choosing another tab changes where the user learns about the discard, even if the clipboard answers later.
#[gpui::test]
fn an_unfinished_paste_holds_back_the_whole_command(cx: &mut TestAppContext) {
    for behind in [false, true] {
        let mut app = cx.new_app();
        let (mut window, request) = opening(&mut app);
        keys(window.cx, "a");
        let mark = begin_paste(&mut window, ClipboardItem::new_string("blue".into()), false);
        keys(window.cx, "enter");
        if behind {
            click(window.cx, AGENT_TAB_ID);
            assert!(!drawn(window.cx, "terminal-opening"));
        }
        let shell = ready(&mut window, request);
        finish_read(&mut window, mark, false);
        assert!(!window.typed_into(shell));
        assert!(!window.typed_into(0));
        if behind {
            let notices = notice_texts(&mut window);
            assert_eq!(notices.len(), 1);
            assert!(notices[0].contains("discarded"));
            assert!(!notices[0].contains("blue"));
        } else {
            window.assert_discarded();
        }
        app.quit();
    }
}

/// An empty clipboard, or a failed read alone, leaves no input to discard. In particular the reserved place
/// mustn't trigger a notice if the user leaves the session after the read finished behind another tab.
#[gpui::test]
fn an_empty_paste_leaves_nothing_waiting(cx: &mut TestAppContext) {
    for (upload, failed) in [(false, false), (true, false), (false, true)] {
        for behind in [false, true] {
            let mut app = cx.new_app();
            let (mut window, request) = opening(&mut app);
            let mark = begin_paste(
                &mut window,
                ClipboardItem {
                    entries: Vec::new(),
                },
                upload,
            );
            if behind {
                click(window.cx, AGENT_TAB_ID);
                assert!(!drawn(window.cx, "terminal-opening"));
            }
            finish_read(&mut window, mark, failed);
            if behind {
                click(window.cx, "session-row-b");
                // Leave the row before teardown so its hover card has no pending timer.
                window.point_at(Point::default());
                assert_eq!(window.phase(0), FakePhase::Closed);
                assert!(notice_texts(&mut window).is_empty());
            } else {
                assert_opening_focused(&mut window);
                keys(window.cx, "x");
                let shell = ready(&mut window, request);
                assert_eq!(window.delivered_keys(shell), ["x"]);
            }
            app.quit();
        }
    }
}

/// After losing any part of the command the placeholder stays and announces why. Even a fresh Enter after
/// the shell is live must not run a prefix, a suffix or the agent's draft.
#[gpui::test]
fn input_that_cannot_wait_discards_both_sides_of_it(cx: &mut TestAppContext) {
    enum Case {
        Text(String),
        Image,
        Upload,
        Drop,
        FailedRead,
        HeldArrow,
        Unavailable,
    }
    for case in [
        Case::Text("a\nb".into()),
        Case::Text("a\rb".into()),
        Case::Text("界".repeat(500)),
        Case::Image,
        Case::Upload,
        Case::Drop,
        Case::FailedRead,
        Case::HeldArrow,
        Case::Unavailable,
    ] {
        let mut app = cx.new_app();
        let (mut window, request) = opening(&mut app);
        keys(window.cx, "a");
        match case {
            Case::Text(text) => {
                window
                    .cx
                    .write_to_clipboard(ClipboardItem::new_string(text));
                window.cx.dispatch_action(actions::Paste);
            }
            Case::Image => {
                let image = Image::from_bytes(ImageFormat::Png, vec![1, 2, 3]);
                window
                    .cx
                    .write_to_clipboard(ClipboardItem::new_image(&image));
                window.cx.dispatch_action(actions::Paste);
            }
            Case::Upload => {
                window
                    .cx
                    .write_to_clipboard(ClipboardItem::new_string("text".into()));
                window.cx.dispatch_action(actions::PasteViaFileUpload);
            }
            Case::Drop => {
                let position = test_support::center(window.cx, "terminal-opening");
                // GPUI uses the hover from before the file entered to decide where to drop it.
                window.point_at(position);
                window.cx.simulate_event(FileDropEvent::Entered {
                    position,
                    paths: ExternalPaths(vec![PathBuf::from("example.txt")].into()),
                });
                window.cx.simulate_event(FileDropEvent::Submit { position });
            }
            Case::FailedRead => {
                let mark = begin_paste(
                    &mut window,
                    ClipboardItem::new_string("ignored".into()),
                    false,
                );
                finish_read(&mut window, mark, true);
            }
            Case::HeldArrow => {
                test_support::press(window.cx, "left", false);
                assert_eq!(
                    test_support::label(window.cx, "terminal-opening").as_deref(),
                    Some(OPENING_TEXT)
                );
                for _ in 0..150 {
                    test_support::press(window.cx, "left", true);
                }
                test_support::release(window.cx, "left");
            }
            Case::Unavailable => {
                window.helm.push(change(
                    listing_meta(&["a", "b"], 2, false),
                    &[session("a").stale()],
                    &[],
                ));
                settle(window.cx);
                assert!(drawn(window.cx, "session-unavailable"));
                window.push_tabs(&[]);
            }
        }
        settle(window.cx);
        window.assert_discarded();
        assert_eq!(
            test_support::announced(window.cx, "terminal-opening"),
            Some((DISCARDED_TEXT.to_owned(), Live::Polite))
        );
        keys(window.cx, "b enter");
        let shell = ready(&mut window, request);
        window.assert_discarded();
        keys(window.cx, "enter");
        assert!(!window.typed_into(shell));
        assert!(!window.typed_into(0));
        app.quit();
    }
}

/// Short printable keystrokes leave room for a command longer than the worst-case encoding of the same number
/// of function keys. Charging all keys as escape sequences would reject the command after about 125 letters.
#[gpui::test]
fn two_hundred_letters_fit_while_opening(cx: &mut TestAppContext) {
    let (mut window, request) = opening(cx);
    let letters = ["a", "z"].repeat(100);
    keys(window.cx, &letters.join(" "));
    let shell = ready(&mut window, request);
    assert_eq!(window.delivered_keys(shell), letters);
}

/// Holding Enter on the + button is one press, even across both changes of focus. A fresh Enter still has to
/// reach the program so the test can't pass by leaving focus on the button.
#[gpui::test]
fn holding_enter_on_new_terminal_types_nothing(cx: &mut TestAppContext) {
    let mut window = open(cx, snapshot(&[]));
    window.go_live(0, "agent");
    let set = window.set();
    let add = window.cx.update(|_, cx| set.read(cx).add_focus.clone());
    window.focus(&add);
    assert!(test_support::focused(window.cx, &add));
    test_support::press(window.cx, "enter", false);
    let request = window.pending_open();
    test_support::press(window.cx, "enter", true);
    let shell = ready(&mut window, request);
    assert!(test_support::terminal_focused(window.cx));
    test_support::press(window.cx, "enter", true);
    test_support::release(window.cx, "enter");
    assert!(!window.typed_into(shell));
    assert!(tab_requests(&mut window.helm).is_empty());
    keys(window.cx, "enter");
    assert_eq!(window.delivered_keys(shell), ["Enter"]);
}

/// The role on the node that owns focus is what a dictation app checks before pasting. The adjacent status
/// stays readable in both states, and a discard is announced even to a reader already following the window.
#[gpui::test]
fn dictation_finds_an_input_only_while_the_opening_tab_takes_text(cx: &mut TestAppContext) {
    /// A live terminal can still be in the tree. Check the node the platform reports as focused.
    fn focused_aria(cx: &mut VisualTestContext) -> serde_json::Value {
        let json = cx.update(|w, _| w.debug_a11y_tree_json()).unwrap();
        let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
        let focused = tree["gpui_focus"].as_str().expect("accessible focus");
        tree["nodes"][focused]["aria"].clone()
    }

    let (mut window, _) = opening(cx);
    window.cx.simulate_accessibility_activation();
    settle(window.cx);
    window.assert_opening(OPENING_TEXT);
    let focused = focused_aria(window.cx);
    assert_eq!(focused["role"], "MultilineTextInput");
    assert_eq!(focused["label"], "Terminal");
    assert!(focused["value"].is_null());
    assert_eq!(test_support::announced(window.cx, "terminal-opening"), None);
    window
        .cx
        .write_to_clipboard(ClipboardItem::new_string("a\nb".into()));
    keys(
        window.cx,
        if cfg!(target_os = "macos") {
            "cmd-v"
        } else {
            "ctrl-shift-v"
        },
    );
    window.assert_discarded();
    assert_ne!(focused_aria(window.cx)["role"], "MultilineTextInput");
    assert_eq!(
        test_support::announced(window.cx, "terminal-opening"),
        Some((DISCARDED_TEXT.to_owned(), Live::Polite))
    );
}

/// The platform can start a composition in one frame and finish it after a different input handler takes over.
/// None of the intervening shortcuts may act on the session, select a different tab or take the approval card.
#[gpui::test]
fn marked_text_follows_the_opening_tab_into_its_terminal(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{stop, waiting};

    let mut state = snapshot(&[]);
    state.push(waiting(&[stop("first", "box")]));
    let mut window = open(cx, state);
    window.go_live(0, "agent");
    let request = window.start_opening();
    window.reply_open(request, "t1");
    window.push_tabs(&["t1"]);
    let shell = window.stream_of(Some("t1"));
    assert_eq!(window.phase(shell), FakePhase::Attaching);
    assert!(drawn(window.cx, "approval-first-from-copy"));
    window.assert_opening(OPENING_TEXT);
    let set = window.set();
    // GPUI can simulate a commit but not the mark that precedes one.
    window.cx.update(|_, cx| {
        set.update(cx, |set, _| {
            set.opening
                .as_mut()
                .unwrap()
                .input
                .composition
                .mark_text("日本");
        })
    });
    let composing = |window: &mut Window<'_>| {
        window
            .cx
            .update(|w, cx| SessionPane::surface_is_composing(&window.pane, w, cx))
    };
    assert!(composing(&mut window));
    for chord in [
        tab_chords().1,
        actions::DELETE_SESSION_CHORD,
        actions::RENAME_SESSION_CHORD,
        actions::FOCUS_APPROVAL_CHORD,
    ] {
        keys(window.cx, chord);
        assert_opening_focused(&mut window);
        assert!(composing(&mut window), "{chord}");
        assert!(!test_support::any_open(window.cx));
    }
    assert!(tab_requests(&mut window.helm).is_empty());
    window.go_live(shell, "shell");
    assert_eq!(window.chosen().as_deref(), Some("t1"));
    assert!(composing(&mut window), "lost the mark at handoff");
    assert!(!window.typed_into(shell));
    assert!(!window.typed_into(0));
    commit(&mut window, "日本語");
    assert!(!composing(&mut window));
    keys(window.cx, "enter");
    assert!(matches!(
        inputs(&window, shell).as_slice(),
        [GridInput::Text { data }, GridInput::Key { key, .. }] if data == "日本語" && key == "Enter"
    ));
}

/// Start an accent without committing a character. The next Enter distinguishes
/// a pending dead key from an ordinary key with no text.
fn dead_acute(window: &mut Window<'_>) {
    assert_opening_focused(window);
    window.cx.simulate_event(KeyDownEvent {
        native_key: None,
        keystroke: Keystroke {
            modifiers: Modifiers::none(),
            key: "dead_acute".into(),
            key_char: None,
        },
        is_held: false,
        prefer_character_input: false,
    });
    settle(window.cx);
}

/// Leaving focus mid-accent mustn't swallow Enter or Shift+Enter back in the
/// opening tab. The committed prefix still belongs to that shell.
#[gpui::test]
fn losing_focus_on_the_opening_tab_abandons_a_dead_key(cx: &mut TestAppContext) {
    for (chord, expected) in [("enter", 0), ("shift-enter", 1)] {
        let mut app = cx.new_app();
        let (mut window, request) = opening(&mut app);
        keys(window.cx, "a");
        dead_acute(&mut window);
        let set = window.set();
        let (other, original) = window.cx.update(|_, cx| {
            let set = set.read(cx);
            (
                set.agent_focus.clone(),
                set.opening.as_ref().expect("opening tab").focus.clone(),
            )
        });
        window.focus(&other);
        assert!(test_support::focused(window.cx, &other));
        window.focus(&original);
        assert_opening_focused(&mut window);
        keys(window.cx, chord);
        let shell = ready(&mut window, request);
        let sent = inputs(&window, shell);
        assert!(
            matches!(sent.as_slice(), [
                GridInput::Key { key: prefix, .. },
                GridInput::Key { key, mods, .. },
            ] if prefix == "a" && key == "Enter" && *mods == expected),
            "{chord}: {sent:?}"
        );
        app.quit();
    }
}

/// The pending accent belongs to the shell as much as marked text does. A composed letter must finish the
/// sequence. With Enter as the first key instead, only the second Enter should reach the shell. That case
/// distinguishes preserving the pending accent from forgetting it at the handoff.
#[gpui::test]
fn a_dead_key_survives_until_the_shell_finishes_the_sequence(cx: &mut TestAppContext) {
    for compose in [false, true] {
        let mut app = cx.new_app();
        let (mut window, request) = opening(&mut app);
        dead_acute(&mut window);
        let shell = ready(&mut window, request);
        assert_eq!(window.chosen().as_deref(), Some("t1"));
        assert!(test_support::terminal_focused(window.cx));
        if compose {
            keys(window.cx, "é");
            assert_eq!(
                inputs(&window, shell),
                [GridInput::Text { data: "é".into() }]
            );
        } else {
            test_support::press(window.cx, "enter", false);
            test_support::release(window.cx, "enter");
            assert!(!window.typed_into(shell));
        }
        keys(window.cx, "enter");
        assert_eq!(window.delivered_keys(shell), ["Enter"]);
        app.quit();
    }
}

/// A quick-launch sequence intercepts keys before the focused view sees them. A platform commit bypasses
/// key-down altogether, and must stay out of the held command just like those keys.
#[gpui::test]
fn a_commit_during_key_capture_stays_out_of_early_typing(cx: &mut TestAppContext) {
    let (mut window, request) = opening(cx);
    window.cx.update(|_, cx| {
        assert!(actions::arm_key_capture(
            |_, _, _| actions::Captured::Consumed,
            |_| (),
            cx
        ));
    });
    commit(&mut window, "日本");
    assert!(window.cx.update(|_, cx| actions::disarm_key_capture(cx)));
    commit(&mut window, "語");
    let shell = ready(&mut window, request);
    assert_eq!(
        inputs(&window, shell),
        [GridInput::Text { data: "語".into() }]
    );
}
