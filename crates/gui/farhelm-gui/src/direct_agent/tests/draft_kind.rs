//! The same editor text can be a command from either list or a message. Check what Enter sends across the
//! ways of leaving and returning to that draft (R-51AQN, R-F8PMQ). Use the editor and the fake stream throughout.

use super::*;
use crate::direct_agent::slash::{Builtin, DraftKind, Entry};
use crate::direct_agent::view::SPELLING_ID;
use crate::session_list::tests::texts_within;

/// Two identical command names and two overlapping model IDs let the draft and an arrow pick disagree.
fn offered() -> SessionMeta {
    let mut meta = models_with("Pro", &[("Pro", "Pro"), ("Pro2", "Pro2")]);
    meta.commands = vec![command("clear", None), command("review", None)];
    meta
}

/// Leave the session idle so a mistaken Farhelm /clear would actually run.
fn idle() -> DirectAgentOutput {
    advertising(snapshot(Vec::new(), None, Vec::new()), offered())
}

/// A press away from the menu can move focus too. Return it to the editor without editing the draft.
fn outside(h: &mut Harness<'_>) {
    click(h.cx, AFTER_ID);
    h.present();
    assert!(!h.menu_open());
    h.choose();
    assert!(h.editor_focused());
}

#[derive(Clone, Copy, Debug)]
enum Start {
    Typed,
    FarhelmArrow,
    FarhelmTab,
    AgentArrow,
    AgentTab,
    ChoiceArrow,
    ChoiceTab,
    Message,
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Enter,
    EditName,
    PasteName,
    EditAfter,
    Escape,
    Outside,
    Hidden,
    Reconnect,
    ClearAndRecall,
    WalkAndReturn,
    SwitchSession,
}

impl Harness<'_> {
    /// Check the record as well as the sent input. A typed and a picked Farhelm command can do the same thing
    /// on Enter, but only one should be named in the strip.
    fn kind(&mut self) -> DraftKind {
        self.read(|view, _| view.draft_kind())
    }

    /// Use a handback for Message so even that case starts outside a history walk. Otherwise switching sessions
    /// would restore the draft behind the walk, correctly dropping the entry the test was looking at.
    fn prepare(&mut self, start: Start) {
        use Start::*;
        self.attach(idle());
        self.choose();
        assert!(self.editor_focused());
        self.clear_into_history("older");
        let (text, action) = match start {
            Typed => ("/clear", ""),
            FarhelmArrow => ("/clear", "down up"),
            FarhelmTab => ("/cl", "tab"),
            AgentArrow => ("/clear", "down"),
            AgentTab => ("/cl", "down tab"),
            ChoiceArrow => ("/model Pro", "down"),
            ChoiceTab => ("/model Pro", "down tab"),
            Message => ("/clear", "down enter"),
        };
        self.type_in(text);
        assert_eq!(self.menu_rows().len(), 2, "{start:?}");
        for key in action.split_whitespace() {
            keys(self.cx, key);
        }
        if matches!(start, Message) {
            assert_eq!(self.sent(), [send_prompt("/clear")]);
            self.refuse("/clear");
        }
        self.present();
        assert_eq!(self.menu_open(), !matches!(start, Message), "{start:?}");
        let draft = match start {
            ChoiceArrow => "/model Pro",
            ChoiceTab => "/model Pro2",
            _ => "/clear",
        };
        assert_eq!(self.draft_text(), draft, "{start:?}");
        let kind = self.kind();
        let correct = match (&kind, start) {
            (DraftKind::Typed, Typed) | (DraftKind::Message, Message) => true,
            (DraftKind::Picked { row, written }, _) => {
                let tab = matches!(start, FarhelmTab | AgentTab | ChoiceTab);
                *written == tab
                    && match (row, start) {
                        (Entry::Builtin(Builtin::Clear), FarhelmArrow | FarhelmTab) => true,
                        (Entry::Agent { name, .. }, AgentArrow | AgentTab) => name.raw() == "clear",
                        (Entry::Choice { id, .. }, ChoiceArrow | ChoiceTab) => id.raw() == "Pro2",
                        _ => false,
                    }
            }
            _ => false,
        };
        assert!(correct, "{start:?} left {kind:?}");
        assert!(self.sent().is_empty());
    }

    /// Up normally belongs to the open menu, so leave it with an outside press before walking history.
    /// Even a snapshot that arrives before the editor disappears closes the previous attachment's menu.
    fn leave_and_return(&mut self, step: Step) {
        use Step::*;
        match step {
            Outside => outside(self),
            Hidden => {
                self.show_tab(false);
                assert!(!self.has_element(COMPOSER_ID));
                self.show_tab(true);
            }
            Reconnect => {
                reattach_undrawn(self, idle());
                self.present();
                self.choose();
            }
            ClearAndRecall => {
                keys(self.cx, "ctrl-c");
                assert_eq!(self.draft_text(), "");
                keys(self.cx, "up");
            }
            WalkAndReturn => {
                outside(self);
                keys(self.cx, "up");
                assert_eq!(self.draft_text(), "older");
                keys(self.cx, "down");
            }
            SwitchSession => {
                let old = self.view.downgrade();
                self.show_other_session("s2");
                assert!(self.cx.update(|_, _| old.upgrade().is_none()));
                assert_eq!(self.draft_text(), "");
                self.remount_advertising(offered());
            }
            Escape => keys(self.cx, "escape"),
            _ => unreachable!("only steps that leave the menu"),
        }
        self.present();
        assert!(!self.menu_open(), "{step:?}");
    }
}

/// Exercise each kind with each gesture. Only editing and Escape can end a pick. A paste over the first word
/// counts even if the bytes don't change. Escape leaves a Tab completion intact. The competing /clear rows
/// make losing the agent's pick observable as a request to start a new conversation.
#[gpui::test]
fn enter_follows_the_draft_across_edits_and_returns(cx: &mut TestAppContext) {
    use Start::*;
    use Step::*;
    for start in [
        Typed,
        FarhelmArrow,
        FarhelmTab,
        AgentArrow,
        AgentTab,
        ChoiceArrow,
        ChoiceTab,
        Message,
    ] {
        for step in [
            Enter,
            EditName,
            PasteName,
            EditAfter,
            Escape,
            Outside,
            Hidden,
            Reconnect,
            ClearAndRecall,
            WalkAndReturn,
            SwitchSession,
        ] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            h.prepare(start);
            let mut kind = h.kind();
            let text = h.draft_text();
            let clear = (DirectAgentInput::NewConversation, true);
            let mut expected = match start {
                Typed | FarhelmArrow | FarhelmTab => clear.clone(),
                AgentArrow | AgentTab | Message => send_prompt("/clear"),
                ChoiceArrow | ChoiceTab => set_config("model", "Pro2"),
            };
            let mut draft = text.as_str();
            match step {
                EditName | PasteName => {
                    // Both names have six characters. Select just the first word, leaving the choice ID alone.
                    keys(
                        h.cx,
                        match start {
                            ChoiceArrow => "left left left left",
                            ChoiceTab => "left left left left left",
                            _ => "end",
                        },
                    );
                    keys(
                        h.cx,
                        "shift-left shift-left shift-left shift-left shift-left shift-left",
                    );
                    kind = DraftKind::Typed;
                    if matches!(step, PasteName) {
                        h.paste_text(&text[..6]);
                        expected = match start {
                            ChoiceArrow => set_config("model", "Pro"),
                            ChoiceTab => set_config("model", "Pro2"),
                            _ => clear,
                        };
                    } else {
                        h.type_in("/other");
                        draft = match start {
                            ChoiceArrow => "/other Pro",
                            ChoiceTab => "/other Pro2",
                            _ => "/other",
                        };
                        expected = send_prompt(draft);
                    }
                }
                EditAfter => {
                    // A returned message can have its caret at the start. Edit after the name in every case.
                    keys(h.cx, "end");
                    match start {
                        ChoiceArrow => {
                            h.type_in("2");
                            draft = "/model Pro2";
                        }
                        ChoiceTab => {
                            keys(h.cx, "backspace");
                            draft = "/model Pro";
                            expected = set_config("model", "Pro");
                        }
                        _ => {
                            h.type_in(" the build cache");
                            draft = "/clear the build cache";
                            expected = send_prompt(draft);
                        }
                    }
                    if !matches!(start, AgentTab | Message) {
                        kind = DraftKind::Typed;
                    }
                }
                Enter => {}
                _ => {
                    h.leave_and_return(step);
                    if matches!(step, Escape)
                        && matches!(start, FarhelmArrow | AgentArrow | ChoiceArrow)
                    {
                        kind = DraftKind::Typed;
                        expected = if matches!(start, ChoiceArrow) {
                            set_config("model", "Pro")
                        } else {
                            clear
                        };
                    }
                }
            }
            h.present();
            assert!(h.editor_focused(), "{start:?} {step:?}");
            assert_eq!(h.draft_text(), draft, "{start:?} {step:?}");
            assert_eq!(h.kind(), kind, "{start:?} {step:?}");
            assert!(h.sent().is_empty(), "{start:?} {step:?}");
            keys(h.cx, "enter");
            assert_eq!(h.sent(), [expected], "{start:?} {step:?}");
            app.quit();
        }
    }
}

/// A pick over a fragment has no name in the editor to hold on to. Even finishing it as /clear hands the
/// draft back to the user, so Enter on that spelling now runs Farhelm's command.
#[gpui::test]
fn editing_a_fragment_ends_the_arrow_pick(cx: &mut TestAppContext) {
    for (suffix, expected) in [
        (" foo", send_prompt("/cl foo")),
        ("ear", (DirectAgentInput::NewConversation, true)),
        (" ", send_prompt("/cl ")),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/cl");
        keys(h.cx, "down");
        assert!(
            matches!(h.highlighted(), Some(Entry::Agent { name, .. }) if name.raw() == "clear")
        );
        h.type_in(suffix);
        assert_eq!(h.draft_text(), format!("/cl{suffix}"));
        assert_eq!(h.kind(), DraftKind::Typed);
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [expected], "{suffix:?}");
        app.quit();
    }
}

/// Removing the space Tab left for an argument lets the next character extend the command name. Sending
/// the old command with an argument would disagree with what the user sees.
#[gpui::test]
fn extending_a_completed_name_sends_the_new_word(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(idle());
    h.choose();
    assert!(h.editor_focused());
    h.type_in("/rev");
    keys(h.cx, "tab");
    assert_eq!(h.draft_text(), "/review ");
    keys(h.cx, "backspace");
    assert_eq!(h.draft_text(), "/review");
    assert!(matches!(h.kind(), DraftKind::Picked { written: true, .. }));
    h.type_in("x");
    assert_eq!(h.kind(), DraftKind::Typed);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/reviewx")]);
}

/// The value belongs to the pick too. A change from Pro to Pro2 must be enough to choose the other model
/// even though the command name is intact and both IDs still start with the original value.
#[gpui::test]
fn extending_a_completed_choice_sets_the_new_model(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(idle());
    h.choose();
    assert!(h.editor_focused());
    h.type_in("/model ");
    keys(h.cx, "tab");
    assert_eq!(h.draft_text(), "/model Pro");
    assert!(matches!(h.kind(), DraftKind::Picked { written: true, .. }));
    h.type_in("2");
    assert_eq!(h.kind(), DraftKind::Typed);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [set_config("model", "Pro2")]);
}

/// A press away doesn't mean the user chose to send a fragment or run the default. Enter shows the matching
/// rows again without changing the draft. Only the next Enter runs the row it shows.
#[gpui::test]
fn enter_reopens_a_partial_command_after_an_outside_press(cx: &mut TestAppContext) {
    for (draft, expected) in [
        ("/cl", (DirectAgentInput::NewConversation, true)),
        ("/model ", set_config("model", "Pro")),
        ("/model p", set_config("model", "Pro")),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        h.type_in(draft);
        assert_eq!(h.menu_rows().len(), 2);
        let first = h.highlighted().unwrap();
        outside(&mut h);
        keys(h.cx, "enter");
        h.present();
        assert_eq!(h.sent(), [], "{draft:?}");
        assert_eq!(h.draft_text(), draft);
        assert_eq!(h.menu_rows().len(), 2);
        assert_eq!(h.highlighted(), Some(first));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [expected], "{draft:?}");
        app.quit();
    }
}

/// The agent can attach before it sends its list. Its /clear must not claim a pick the user made while
/// only Farhelm's row was available.
#[gpui::test]
fn a_late_list_keeps_the_existing_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("/cl");
    assert_eq!(h.menu_rows().len(), 1);
    keys(h.cx, "tab");
    assert!(matches!(
        h.kind(),
        DraftKind::Picked {
            row: Entry::Builtin(Builtin::Clear),
            ..
        }
    ));
    h.send(DirectAgentOutput::SessionMetaUpdated(offered()));
    h.present();
    assert_eq!(h.menu_rows().len(), 2);
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// A reconnect can temporarily empty the agent's list. Enter cannot guess whether that is temporary or a
/// withdrawal. It has to explain the refusal and keep the pick so the same key works once the list returns.
#[gpui::test]
fn a_pick_waits_for_the_agent_to_list_it_again(cx: &mut TestAppContext) {
    for start in [Start::AgentArrow, Start::ChoiceTab] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.prepare(start);
        let text = h.draft_text();
        let kind = h.kind();
        // Check the draft alone. The menu cannot supply a highlight or a fallback when it is closed.
        outside(&mut h);
        reattach_undrawn(&mut h, snapshot(Vec::new(), None, Vec::new()));
        h.present();
        h.choose();
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        assert!(h.sent().is_empty());
        assert_eq!(h.kind(), kind);
        assert_eq!(h.draft_text(), text);
        assert_eq!(
            test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
            Some(crate::direct_agent::view::PICK_WITHDRAWN_TEXT)
        );
        h.send(DirectAgentOutput::SessionMetaUpdated(offered()));
        h.present();
        keys(h.cx, "enter");
        let expected = match start {
            Start::AgentArrow => send_prompt("/clear"),
            Start::ChoiceTab => set_config("model", "Pro2"),
            _ => unreachable!(),
        };
        assert_eq!(h.sent(), [expected]);
        app.quit();
    }
}

/// A preamble can supply the first word even when the draft isn't empty. Removing the space and newline
/// before it would itself edit that word, so check what the draft is before Enter as well as what goes out.
#[gpui::test]
fn a_voice_preamble_after_spaces_is_a_message(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(idle());
    h.choose();
    assert!(h.editor_focused());
    h.type_in("  ");
    assert_eq!(h.draft_text(), "  ");
    h.voice_upload("/clear").answer(Ok("/srv/one.wav".into()));
    h.present();
    assert_eq!(h.draft_text(), "  \n/clear");
    assert_eq!(h.kind(), DraftKind::Message);
    assert!(h.sent().is_empty());
    keys(h.cx, "enter");
    assert_eq!(
        h.sent(),
        [recorded_prompt("  \n/clear", "/srv/one.wav", Some(3..9))]
    );
}

/// With only a replay, there is no local record of where a command might have ended. Escape only the slash
/// word in the editor. A joiner in an emoji argument must show in the copy and survive recall and resend.
#[gpui::test]
fn replay_escapes_only_the_slash_word(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let original = "/na\u{200b}me \u{1f469}\u{200d}\u{1f4bb}";
    let shown = "/na<U+200B>me \u{1f469}\u{200d}\u{1f4bb}";
    h.attach(advertising(
        snapshot(vec![user_prompt(original)], None, Vec::new()),
        offered(),
    ));
    h.choose();
    assert!(h.editor_focused());
    keys(h.cx, "up");
    assert_eq!(h.draft_text(), shown);
    assert_eq!(h.kind(), DraftKind::Message);
    assert!(
        test_support::label(h.cx, SPELLING_ID)
            .unwrap()
            .contains("<U+200D>")
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(shown)]);
}

/// The full name can include lines outside the viewport. Check actual painted text separately
/// so a label alone or a line scrolled out of the region can't pass for a visible disclosure.
fn spelling_shows(h: &mut Harness<'_>, words: &str) -> bool {
    texts_within(&test_support::frame(h.cx), SPELLING_ID)
        .iter()
        .any(|line| line.text.contains(words) && !line.visible_bounds.is_empty())
}

/// A long prompt can outlive its editor. The closed surface must let a keyboard user
/// read to the end, see hidden characters spelled out and copy the original text.
/// Count the copy so a pending file copy can't overwrite the recovered draft.
#[test]
fn an_ended_draft_scrolls_and_copies_the_original_text() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        let draft = format!("{}x\u{202e}y", "another line\n".repeat(32));
        h.paste_text(&draft);
        assert_eq!(h.draft_text(), draft);
        assert!(!h.has_element("copy-ended-draft"));
        h.send(DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        });
        assert!(!h.has_element(COMPOSER_ID));
        let label = test_support::label(h.cx, "ended-draft").unwrap();
        assert!(label.ends_with("x<U+202E>y"), "{label}");
        let last_visible = |cx: &mut VisualTestContext| {
            texts_within(&test_support::frame(cx), "ended-draft")
                .iter()
                .any(|line| line.text.contains("x<U+202E>y") && !line.visible_bounds.is_empty())
        };
        assert!(!last_visible(h.cx));
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some(TRANSCRIPT_STOP_ID)
        );
        keys(h.cx, "tab");
        assert_eq!(
            test_support::focused_id(h.cx).as_deref(),
            Some("ended-draft")
        );
        keys(h.cx, "end");
        assert!(last_visible(h.cx));

        h.cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
        let writes = h.cx.update(|_, cx| crate::components::clipboard_writes(cx));
        click(h.cx, "copy-ended-draft");
        assert_eq!(h.clipboard_text(), Some(draft));
        assert_eq!(
            h.cx.update(|_, cx| crate::components::clipboard_writes(cx)),
            writes + 1
        );
        assert!(h.sent().is_empty());
    });
}

/// An old agent command could contain both a space and a direction override. Even without
/// today's command list, recall must show the override until the user takes it out of the draft.
#[gpui::test]
fn a_hidden_argument_stays_visible_through_edits(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let original = "/review x\u{202e}y";
    h.attach(snapshot(vec![user_prompt(original)], None, Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    keys(h.cx, "up");
    assert_eq!(h.draft_text(), original);
    assert_eq!(h.kind(), DraftKind::Message);
    assert!(spelling_shows(&mut h, "/review x<U+202E>y"));
    // Remove the slash alone. The command record is gone, but the hidden character remains.
    keys(
        h.cx,
        "end left left left left left left left left left left backspace",
    );
    assert_eq!(h.draft_text(), &original[1..]);
    assert_eq!(h.kind(), DraftKind::Typed);
    assert!(spelling_shows(&mut h, "review x<U+202E>y"));
    keys(h.cx, "end left backspace");
    assert_eq!(h.draft_text(), "review xy");
    assert!(!h.has_element(SPELLING_ID));
}

/// A refusal restores the prompt without an editor keystroke. Restore the escaped spelling
/// with it, leaving even the second word of a possible old command intact for resend.
#[gpui::test]
fn a_returned_draft_discloses_hidden_arguments(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let original = "/review x\u{202e}y";
    h.attach(snapshot(Vec::new(), None, Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.submit(original);
    assert_eq!(h.sent(), [send_prompt(original)]);
    assert_eq!(h.draft_text(), "");
    assert!(!h.has_element(SPELLING_ID));
    h.refuse(original);
    assert_eq!(h.draft_text(), original);
    assert_eq!(h.kind(), DraftKind::Message);
    assert!(spelling_shows(&mut h, "/review x<U+202E>y"));
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt(original)]);
}

/// A prefix beyond the command name limit mustn't conceal a later override. At maximum
/// zoom in the smallest pane the cue, editor and permission controls must still fit. Each
/// line gets its own isolate and stays reachable by keyboard and in the accessible name.
#[test]
fn the_whole_draft_is_readable_beside_a_request() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, vec![three_way_ask("r1", None)]));
        h.choose();
        h.minimum_pane();
        h.cx.update(|_, cx| text_size::step(30, cx));
        h.present();
        assert!(h.editor_focused());
        let last = "x\u{202e}y";
        h.type_in(last);
        assert_eq!(h.draft_text(), last);
        assert!(spelling_shows(&mut h, "x<U+202E>y"));
        keys(h.cx, "left left left");
        let prefix = "some text\n".repeat(32);
        h.paste_text(&prefix);
        let draft = format!("{prefix}{last}");
        assert_eq!(h.draft_text(), draft);
        let frame = test_support::frame(h.cx);
        let pane = node_bounds(&frame, VIEW_ID);
        for id in [ASK_DETAILS_ID, ASK_OPTIONS_ID, COMPOSER_ID, SPELLING_ID] {
            let area = node_bounds(&frame, id);
            assert!(
                !area.is_empty() && area.intersect(&pane) == area,
                "{id} at {area:?}"
            );
        }
        let label = test_support::label(h.cx, SPELLING_ID).unwrap();
        assert!(
            label.contains("Hidden characters") && label.ends_with(&format!("{prefix}x<U+202E>y")),
            "{label}"
        );
        assert!(spelling_shows(&mut h, "Hidden characters"));
        assert!(spelling_shows(&mut h, "some text"));
        assert!(
            texts_within(&frame, SPELLING_ID)
                .iter()
                .any(|line| crate::host_text::tests::paints_isolated(&line.text, "some text"))
        );
        assert!(!spelling_shows(&mut h, "x<U+202E>y"));
        assert!(h.editor_focused());
        // Even when ordinary buttons are skipped, Tab visits the three permission answers
        // before the escaped draft. The final step must leave the bar without answering.
        let reach = Rc::new(Cell::new(focus::TabReach::TextFieldsAndPopups));
        test_support::follow(h.cx, &reach);
        keys(h.cx, "tab tab tab tab");
        assert_eq!(test_support::focused_id(h.cx).as_deref(), Some(SPELLING_ID));
        keys(h.cx, "end");
        assert!(spelling_shows(&mut h, "x<U+202E>y"));
        assert!(
            texts_within(&test_support::frame(h.cx), SPELLING_ID)
                .iter()
                .any(|line| crate::host_text::tests::paints_isolated(&line.text, "x<U+202E>y"))
        );
        assert!(spelling_shows(&mut h, "Hidden characters"));
        assert_eq!(h.draft_text(), draft);
        assert!(h.sent().is_empty());
    });
}

/// The same text that would set a model when typed can be a message from the transcript. Changing only
/// the argument must neither open the choices nor let Enter change settings.
#[gpui::test]
fn editing_the_argument_of_a_recalled_model_sends_a_message(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![user_prompt("/model Pro")], None, Vec::new()),
        offered(),
    ));
    h.choose();
    assert!(h.editor_focused());
    keys(h.cx, "up end");
    assert_eq!(h.draft_text(), "/model Pro");
    h.type_in("2");
    assert_eq!(h.draft_text(), "/model Pro2");
    assert_eq!(h.kind(), DraftKind::Message);
    assert!(!h.menu_open());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/model Pro2")]);
}

/// A refusal arrives after the draft is gone. Both drafts must run Farhelm's command again, but only
/// the user who picked it should get a pick back.
#[gpui::test]
fn a_refused_clear_returns_with_its_kind(cx: &mut TestAppContext) {
    for start in [Start::Typed, Start::FarhelmTab] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.prepare(start);
        let kind = h.kind();
        outside(&mut h);
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
        assert_eq!(h.draft_text(), "");
        h.send(DirectAgentOutput::ClearRefused {
            text: clear_refused(ClearObstacle::Working.reason()),
        });
        h.present();
        assert_eq!(h.draft_text(), "/clear");
        assert_eq!(h.kind(), kind);
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
        app.quit();
    }
}

/// Escape used to leave Enter filling the same text forever. Even when the
/// user dismissed the choices themselves, a fresh Enter should show them
/// without selecting one. Only the subsequent selection reaches the agent.
#[gpui::test]
fn enter_requests_choices_even_after_escape(cx: &mut TestAppContext) {
    for (setting, next) in [("model", "Pro2"), ("effort", "high")] {
        for spaces in ["", "   "] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            h.attach(idle());
            h.choose();
            assert!(h.editor_focused());
            let draft = format!("/{setting}{spaces}");
            h.type_in(&draft);
            h.present();
            assert!(h.menu_open());
            h.leave_and_return(Step::Escape);
            assert_eq!(h.kind(), DraftKind::Typed);
            assert_eq!(h.draft_text(), draft);
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            h.present();
            assert!(h.sent().is_empty());
            assert!(h.editor_focused());
            assert_eq!(h.draft_text(), format!("/{setting} "));
            assert!(test_support::drawn(h.cx, super::super::slash::MENU_ID));
            assert_eq!(h.menu_rows().len(), 2);
            assert!(matches!(h.highlighted(), Some(Entry::Choice { .. })));
            keys(h.cx, "down enter");
            assert_eq!(h.sent(), [set_config(setting, next)]);
            app.quit();
        }
    }
}

/// The spelling alone cannot authorize a built-in. A completed agent
/// command and a recalled prompt both send the literal name, even when
/// the agent and Farhelm offer the same command.
#[gpui::test]
fn a_bare_model_from_the_agent_stays_a_message(cx: &mut TestAppContext) {
    for recall in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let mut meta = offered();
        meta.commands.push(command("model", None));
        h.attach(advertising(
            snapshot(vec![user_prompt("/model")], None, Vec::new()),
            meta,
        ));
        h.choose();
        assert!(h.editor_focused());
        if recall {
            keys(h.cx, "up");
            assert_eq!(h.kind(), DraftKind::Message);
        } else {
            h.type_in("/model");
            assert_eq!(h.menu_rows().len(), 2);
            keys(h.cx, "down tab");
            h.leave_and_return(Step::Escape);
            assert!(matches!(
                h.kind(),
                DraftKind::Picked {
                    row: Entry::Agent { .. },
                    written: true
                }
            ));
        }
        assert_eq!(h.draft_text(), "/model");
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/model")]);
        app.quit();
    }
}

/// Partial names stay ordinary text after Escape. A partial value still
/// needs an exact match, even if only one choice would fit the filter.
#[gpui::test]
fn escape_still_dismisses_incomplete_settings(cx: &mut TestAppContext) {
    for draft in ["/mod", "/effort hi"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        h.type_in(draft);
        assert_eq!(h.menu_rows().len(), 1);
        h.leave_and_return(Step::Escape);
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        h.present();
        assert!(!h.menu_open());
        if draft == "/mod" {
            assert_eq!(h.sent(), [send_prompt(draft)]);
        } else {
            assert!(h.sent().is_empty());
            assert_eq!(h.draft_text(), draft);
            assert!(
                test_support::label(h.cx, REFUSAL_ID)
                    .unwrap()
                    .contains("Unknown effort")
            );
        }
        app.quit();
    }
}

/// Running a picked setting means showing its choices. Filling in the command alone would leave Enter
/// filling in the same text indefinitely. Even Escape leaves a pick that Tab wrote in the editor.
#[gpui::test]
fn enter_on_a_picked_setting_opens_its_choices(cx: &mut TestAppContext) {
    for (fragment, command, setting, next) in [
        ("/m", Builtin::Model, "model", "Pro2"),
        ("/e", Builtin::Effort, "effort", "high"),
    ] {
        for (pick, leave) in [
            ("down", Step::Outside),
            ("down", Step::SwitchSession),
            ("tab", Step::Outside),
            ("tab", Step::Escape),
        ] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            h.attach(idle());
            h.choose();
            assert!(h.editor_focused());
            h.type_in(fragment);
            assert_eq!(h.menu_rows().len(), 1);
            assert_eq!(h.highlighted(), Some(Entry::Builtin(command)));
            keys(h.cx, pick);
            h.leave_and_return(leave);
            assert_eq!(
                h.kind(),
                DraftKind::Picked {
                    row: Entry::Builtin(command),
                    written: pick == "tab"
                }
            );
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            h.present();
            assert!(h.sent().is_empty());
            assert_eq!(h.draft_text(), format!("/{setting} "));
            assert_eq!(h.menu_rows().len(), 2, "{setting} {pick} {leave:?}");
            keys(h.cx, "down enter");
            assert_eq!(h.sent(), [set_config(setting, next)]);
            app.quit();
        }
    }
}

/// A restored fragment opens no menu by itself. Enter should still bring it back, since otherwise a
/// session switch or history walk would turn the same key into a send of the unfinished command.
#[gpui::test]
fn enter_reopens_the_menu_over_a_restored_fragment(cx: &mut TestAppContext) {
    for step in [
        Step::ClearAndRecall,
        Step::WalkAndReturn,
        Step::SwitchSession,
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        h.clear_into_history("older");
        h.type_in("/cl");
        assert_eq!(h.menu_rows().len(), 2);
        h.leave_and_return(step);
        assert_eq!(h.draft_text(), "/cl");
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        h.present();
        assert!(h.sent().is_empty(), "{step:?}");
        assert_eq!(h.draft_text(), "/cl");
        assert_eq!(h.menu_rows().len(), 2, "{step:?}");
        assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
        app.quit();
    }
}

/// Up should show identical fragments once, even if only one was dismissed with Escape. Enter should
/// respect the newer decision in either order.
#[gpui::test]
fn adjacent_fragments_keep_the_latest_dismissal(cx: &mut TestAppContext) {
    for dismissed_last in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(idle());
        h.choose();
        assert!(h.editor_focused());
        h.clear_into_history("older");
        for dismiss in [!dismissed_last, dismissed_last] {
            h.type_in("/cl");
            assert!(h.menu_open());
            if dismiss {
                keys(h.cx, "escape");
                assert!(!h.menu_open());
            }
            keys(h.cx, "ctrl-c");
            assert_eq!(h.draft_text(), "");
        }
        keys(h.cx, "up");
        assert_eq!(h.draft_text(), "/cl");
        keys(h.cx, "up");
        assert_eq!(h.draft_text(), "older");
        keys(h.cx, "down");
        assert_eq!(h.draft_text(), "/cl");
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        h.present();
        if dismissed_last {
            assert_eq!(h.sent(), [send_prompt("/cl")]);
        } else {
            assert!(h.sent().is_empty());
            assert_eq!(h.menu_rows().len(), 2);
        }
        app.quit();
    }
}

/// Up keeps the newer description when the same pick repeats. A Tab completion stays distinct even for the same
/// text and command, because the user can still add arguments to it without losing the pick.
#[gpui::test]
fn up_collapses_reworded_picks_but_distinguishes_completions(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(idle());
    h.choose();
    assert!(h.editor_focused());
    h.clear_into_history("older");
    for (description, complete) in [("First", false), ("Second", false), ("Second", true)] {
        let mut meta = offered();
        meta.commands = vec![command("clear", Some(description))];
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.type_in("/clear");
        assert!(h.menu_rows().iter().any(|row| row.contains(description)));
        keys(h.cx, "down");
        if complete {
            keys(h.cx, "tab");
        }
        assert_eq!(h.draft_text(), "/clear");
        assert!(
            matches!(h.kind(), DraftKind::Picked { row: Entry::Agent { .. }, written } if written == complete)
        );
        keys(h.cx, "ctrl-c");
        assert_eq!(h.draft_text(), "");
    }
    for completed in [true, false] {
        keys(h.cx, "up");
        assert_eq!(h.draft_text(), "/clear");
        let DraftKind::Picked {
            row:
                Entry::Agent {
                    description: Some(description),
                    ..
                },
            written,
        } = h.kind()
        else {
            panic!("expected a picked agent command with a description");
        };
        assert_eq!(written, completed);
        assert_eq!(description.raw(), "Second");
    }
    keys(h.cx, "up");
    assert_eq!(h.draft_text(), "older");
}

/// The first clipboard read tells the view to let Kit paste text. While Kit waits
/// for its own read, even a selection covering the whole command is still just a
/// selection. It mustn't change what Enter does or retire the set-aside draft.
fn begin_paste_over_clear(h: &mut Harness<'_>, text: &str) {
    assert!(h.editor_focused());
    assert_eq!(h.draft_text(), "/clear");
    let editor = h.read(|v, _| v.composer_state()).unwrap();
    test_support::select_all_text(h.cx);
    assert_eq!(h.read(|_, cx| editor.selected_range(cx)), 0..6);
    let kind = h.kind();
    let history = h.history();
    let note = test_support::label(h.cx, NOTE_ID);
    h.cx.simulate_foreign_clipboard(ClipboardItem::new_string(text.into()));
    h.paste_arriving(1);
    assert_eq!(h.read(|_, cx| editor.selected_range(cx)), 0..6);
    assert_eq!(h.kind(), kind);
    assert_eq!(h.history(), history);
    assert_eq!(test_support::label(h.cx, NOTE_ID), note);
}

/// Only the uninterrupted read should replace the selection. Enter submits the
/// old draft before the paste can land. The other two gestures invalidate the target.
#[derive(Clone, Copy, Debug)]
enum WhileKitWaits {
    MoveCaret,
    TypeArgument,
    Enter,
    Nothing,
}

/// On Wayland a cursor move, edit or Enter after the first clipboard read can
/// still cancel the paste. Only a replacement that lands, even with identical
/// bytes, may turn a recalled message or Tab's completed command into Farhelm's
/// /clear. In particular, the old selection says nothing about where the next
/// edit lands if the user moves on to typing an argument.
#[gpui::test]
fn only_an_applied_paste_can_turn_an_agent_clear_into_farhelms(cx: &mut TestAppContext) {
    use WhileKitWaits::*;
    for recalled in [true, false] {
        for action in [MoveCaret, TypeArgument, Enter, Nothing] {
            let mut app = cx.new_app();
            let mut h = harness(&mut app);
            if recalled {
                h.attach(advertising(
                    snapshot(vec![user_prompt("/clear")], None, Vec::new()),
                    offered(),
                ));
                h.choose();
                assert!(h.editor_focused());
                keys(h.cx, "up");
                assert_eq!(h.kind(), DraftKind::Message);
            } else {
                h.prepare(Start::AgentTab);
            }
            let kind = h.kind();
            let editor = h.read(|v, _| v.composer_state()).unwrap();
            begin_paste_over_clear(
                &mut h,
                if matches!(action, Nothing) {
                    "/clear"
                } else {
                    "hello"
                },
            );
            match action {
                Enter => {
                    keys(h.cx, "enter");
                    assert_eq!(h.sent(), [send_prompt("/clear")]);
                }
                MoveCaret | TypeArgument => {
                    keys(h.cx, "right");
                    assert_eq!(h.read(|_, cx| editor.selected_range(cx)), 6..6);
                    if matches!(action, TypeArgument) {
                        h.type_in(" cache");
                        assert_eq!(h.kind(), kind);
                    }
                }
                Nothing => {}
            }
            h.clipboard_arrives(HANDED_BACK_READS);
            h.present();
            assert!(h.sent().is_empty());
            if matches!(action, Enter) {
                assert_eq!(h.draft_text(), "");
                app.quit();
                continue;
            }
            let draft = if matches!(action, TypeArgument) {
                "/clear cache"
            } else {
                "/clear"
            };
            assert_eq!(h.draft_text(), draft);
            let expected = if matches!(action, Nothing) {
                // The text alone can't distinguish a dropped paste from a replacement.
                assert_eq!(h.read(|_, cx| editor.selected_range(cx)), 6..6);
                assert_eq!(h.kind(), DraftKind::Typed);
                (DirectAgentInput::NewConversation, true)
            } else {
                assert_eq!(h.kind(), kind);
                send_prompt(draft)
            };
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            assert_eq!(h.sent(), [expected], "recalled={recalled}, {action:?}");
            app.quit();
        }
    }
}

/// Moving the caret while Kit waits must leave Down able to restore the prompt
/// a reconnect gave back. A replacement that lands ends the walk and retires
/// the note even if the editor never reports a change in the text.
#[gpui::test]
fn only_an_applied_paste_ends_the_walk_and_retires_the_note(cx: &mut TestAppContext) {
    let replay = || {
        advertising(
            snapshot(vec![user_prompt("/clear")], None, Vec::new()),
            offered(),
        )
    };
    for move_caret in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(replay());
        h.choose();
        assert!(h.editor_focused());
        h.put_back_by_a_reconnect_to("mine", replay());
        h.walk_up_to("/clear");
        assert_eq!(h.kind(), DraftKind::Message);
        assert_eq!(
            test_support::label(h.cx, NOTE_ID).as_deref(),
            Some(UNSENT_TEXT)
        );
        let history = h.history();
        begin_paste_over_clear(&mut h, if move_caret { "hello" } else { "/clear" });
        if move_caret {
            keys(h.cx, "left");
        }
        h.clipboard_arrives(HANDED_BACK_READS);
        h.present();
        assert_eq!(h.draft_text(), "/clear");
        assert!(h.editor_focused());
        if move_caret {
            assert_eq!(h.history(), history);
            assert_eq!(
                test_support::label(h.cx, NOTE_ID).as_deref(),
                Some(UNSENT_TEXT)
            );
            assert_eq!(h.kind(), DraftKind::Message);
            keys(h.cx, "end down");
            assert_eq!(h.draft_text(), "mine");
            assert_eq!(
                test_support::label(h.cx, NOTE_ID).as_deref(),
                Some(UNSENT_TEXT)
            );
        } else {
            assert!(!h.has_element(NOTE_ID));
            assert_eq!(h.kind(), DraftKind::Typed);
            assert_eq!(h.history().last().map(String::as_str), Some("mine"));
            keys(h.cx, "end down");
            assert_eq!(h.draft_text(), "/clear");
        }
        assert!(h.sent().is_empty());
        app.quit();
    }
}

/// The editor can report Undo as replacing the whole draft even though the only
/// addition was a voice preamble after the command. Undo must leave /clear for
/// the agent and keep the recording, now with no instruction range.
#[gpui::test]
fn undoing_a_voice_preamble_keeps_the_first_word_and_recording(cx: &mut TestAppContext) {
    for start in [Start::Message, Start::AgentTab] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.prepare(start);
        let kind = h.kind();
        let path = "/srv/one.wav";
        h.voice_upload("read").answer(Ok(path.into()));
        h.present();
        assert_eq!(h.draft_text(), "/clear\nread");
        assert_eq!(h.kind(), kind);
        assert_eq!(h.read(|v, _| v.chips()), [path]);
        assert!(h.editor_focused());
        h.undo();
        h.present();
        assert_eq!(h.draft_text(), "/clear");
        assert_eq!(h.kind(), kind, "{start:?}");
        assert!(h.sent().is_empty());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        assert_eq!(
            h.sent(),
            [recorded_prompt("/clear", path, None)],
            "{start:?}"
        );
        app.quit();
    }
}
