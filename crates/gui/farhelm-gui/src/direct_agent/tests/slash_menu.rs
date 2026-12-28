//! A menu keeps its rows until it closes. Check both ways a visible row can become unsafe to run
//! before the next frame. The agent can withdraw the command, or the menu can lose its place on screen.

use super::*;
use crate::direct_agent::slash::{self, Builtin, Entry};
use crate::direct_agent::view::{
    PICK_WITHDRAWN_TEXT, SLASH_KEYS_TEXT, question_dock::QUESTION_FIRST_TEXT,
};

/// Leave settings off the strip so the editor's key hint is observable too.
fn commands(names: &[&str]) -> SessionMeta {
    SessionMeta {
        commands: names.iter().map(|name| command(name, None)).collect(),
        ..SessionMeta::default()
    }
}

impl Harness<'_> {
    /// Show the menu over an idle conversation so a mistaken /clear would actually run.
    fn open_menu(&mut self, meta: SessionMeta, draft: &str) {
        self.attach(advertising(snapshot(Vec::new(), None, Vec::new()), meta));
        self.choose();
        assert!(self.editor_focused());
        self.type_in(draft);
        self.present();
        assert!(test_support::drawn(self.cx, slash::MENU_ID));
    }

    /// A key can arrive after a redraw but before presentation. The usual keys() helper
    /// would present the new frame, losing the race these tests need.
    fn enter_before_next_frame(&mut self) {
        assert!(self.editor_focused());
        self.cx.simulate_keystrokes("enter");
        settle(self.cx);
    }
}

/// Settings can change independently of what the user is aiming at. Keep the choices, order,
/// current marker and highlight until the user edits. Filter that same list on the edit.
#[gpui::test]
fn the_open_menu_keeps_its_choices_and_current_mark(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(
        models_with("Pro", &[("Pro", "Pro"), ("Plus", "Plus"), ("Lite", "Lite")]),
        "/model ",
    );
    let before = ["Pro · current", "Plus", "Lite"];
    assert_eq!(h.menu_rows(), before);
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/model ")),
        Some(choice_row("Pro"))
    );
    let changed = models_with(
        "Plus",
        &[("Plus", "Plus"), ("Pro", "Pro"), ("Power", "Power")],
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(changed.clone()));
    h.present();
    assert_eq!(h.read(|v, _| v.transcript().meta().clone()), changed);
    assert_eq!(h.menu_rows(), before);
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/model ")),
        Some(choice_row("Pro"))
    );
    h.type_in("p");
    h.present();
    assert_eq!(h.menu_rows(), ["Pro · current", "Plus"]);
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/model p")),
        Some(choice_row("Pro"))
    );
    keys(h.cx, "ctrl-c");
    assert!(!h.menu_open());
    h.type_in("/model ");
    h.present();
    assert_eq!(h.menu_rows(), ["Plus · current", "Pro", "Power"]);
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/model ")),
        Some(choice_row("Plus"))
    );
}

/// A pick can be waiting, in flight or unverified. Only the host's current value gets the current
/// mark, and neither mark can move under the pointer. Measure the pills with the real font since
/// a clipped mark can silently hide the very distinction the menu is supposed to make.
#[test]
fn the_menu_distinguishes_the_pick_from_the_current_choice() {
    use farhelm_proto::direct_agent::{SelectionPhase, UnverifiedSelection};
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        let initial = models_with("A", &[("A", "A"), ("B", "B")]);
        h.attach(advertising(snapshot(vec![], None, vec![]), initial.clone()));
        h.choose();
        for (phase, mark, explain) in [
            (Some(SelectionPhase::NextStart), "next turn", true),
            (Some(SelectionPhase::Checking), "checking", false),
            (None, "pending", true),
            (None, "unconfirmed", false),
        ] {
            let mut meta = initial.clone();
            let current = if mark == "unconfirmed" {
                for option in &mut meta.config_options {
                    option.current = "Unknown".into();
                }
                meta.unverified = Some(UnverifiedSelection {
                    model: "B".into(),
                    effort: None,
                });
                "A"
            } else {
                meta.config_options[0].pending = Some("B".into());
                meta.selection_phase = phase;
                "A · current"
            };
            h.send(DirectAgentOutput::SessionMetaUpdated(meta));
            assert!(h.editor_focused());
            h.type_in("/model ");
            h.present();
            let rows = [current.to_owned(), format!("B · {mark}")];
            assert_eq!(h.menu_rows(), rows);
            let note = test_support::label(h.cx, "direct-agent-pick-note");
            assert_eq!(note.as_deref(), explain.then_some(slash::PICK_NOTE));
            let pill = h.only_line(&format!("{}-selection", choice_row("B")));
            assert_eq!(pill.text.as_ref(), mark);
            assert!(pill_width(&mut h, mark) <= slash::SELECTION_WIDTH);
            assert!(pill.visible_bounds.size.width + px(0.5) >= pill.bounds.size.width);
            h.send(DirectAgentOutput::SessionMetaUpdated(initial.clone()));
            h.present();
            assert_eq!(h.menu_rows(), rows);
            keys(h.cx, "ctrl-c");
            assert!(!h.menu_open());
        }
    });
}

/// A choice for the next turn can replace the entire effort list.
/// The running effort must still be readable without making it selectable.
#[gpui::test]
fn the_menu_remembers_the_reported_pair_outside_the_choices(cx: &mut TestAppContext) {
    let mut h = harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
    let mut meta = models_with("a", &[("a", "Alpha"), ("b", "Bravo")]);
    meta.mid_turn_behavior = MidTurnBehavior::Steer;
    meta.config_options[0].pending = Some("b".into());
    meta.config_options[1] = option("effort", ConfigCategory::Effort, "high", &[("low", "Low")]);
    meta.config_options[1].pending = Some("low".into());
    meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
    h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
    h.choose();
    h.send(turn_one_started());
    assert!(h.editor_focused());
    h.type_in("/effort ");
    h.present();
    assert_eq!(h.menu_rows(), ["Low (low) · next turn"]);
    let note = test_support::label(h.cx, "direct-agent-pick-note").unwrap();
    assert!(
        note.contains("Current model: Alpha. Current effort: high."),
        "{note}"
    );
    meta.config_options[1].current = "low".into();
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    h.present();
    assert_eq!(
        test_support::label(h.cx, "direct-agent-pick-note").unwrap(),
        note
    );
}

/// The arrows wrap at the last choice. That step must reveal the
/// explanation too, without moving the option out of Enter's reach.
#[test]
fn the_last_choice_reveals_the_footer_by_keyboard() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        let ids: Vec<_> = (0..30).map(|i| format!("m{i}")).collect();
        let choices: Vec<_> = ids.iter().map(|id| (id.as_str(), id.as_str())).collect();
        let mut meta = models_with("m0", &choices);
        meta.config_options[0].pending = Some("m1".into());
        meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
        h.open_menu(meta, "/model ");
        let last = choice_row("m29");
        assert!(
            !h.read(|v, _| v.presented_in_view("/model "))
                .unwrap()
                .contains(&last)
        );
        keys(h.cx, "up");
        h.present();
        assert!(
            h.read(|v, _| v.presented_in_view("/model "))
                .unwrap()
                .contains(&last)
        );
        let menu = h.element_bounds(slash::MENU_ID);
        let note = h.element_bounds("direct-agent-pick-note");
        assert!(note.top() >= menu.top() && note.bottom() <= menu.bottom() + px(0.5));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [set_config("model", "m29")]);
    });
}

/// Even a single choice can leave too little room for the explanation
/// and the running effort. Plain page keys must reach both ends without
/// changing the pick, taking editor focus or adding another menu row.
#[test]
fn a_short_menu_pages_the_note_from_the_editor() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h =
            harness_with_sessions(cx, direct_sessions_for(LaunchHarness::CodexDirect), vec![]);
        let mut meta = models_with("a", &[("a", "Alpha"), ("b", "Bravo")]);
        meta.config_options[0].pending = Some("b".into());
        meta.config_options[1] =
            option("effort", ConfigCategory::Effort, "high", &[("low", "Low")]);
        meta.config_options[1].pending = Some("low".into());
        meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
        meta.mid_turn_behavior = MidTurnBehavior::Steer;
        h.attach(advertising(snapshot(vec![], None, vec![]), meta));
        h.choose();
        h.send(turn_one_started());
        h.type_in("/effort ");
        h.present();
        let below = PANE.1 - f32::from(test_support::bounds(h.cx, slash::ANCHOR_ID).top());
        h.resize(below + 90.);
        h.present();
        let compact = below + 90. - f32::from(test_support::bounds(h.cx, slash::ANCHOR_ID).top());
        h.resize(compact + 50.);
        h.present();
        let menu = h.element_bounds(slash::MENU_ID);
        let note = "direct-agent-pick-note";
        assert!(h.element_bounds(note).bottom() > menu.bottom());
        assert!(
            test_support::label(h.cx, note)
                .unwrap()
                .contains("Current effort: high.")
        );
        assert!(h.editor_focused());
        keys(h.cx, "down");
        h.present();
        let pick = h.read(|v, _| v.presented_highlight("/effort ")).unwrap();
        for _ in 0..8 {
            keys(h.cx, "pagedown");
            if h.element_bounds(note).bottom() <= menu.bottom() {
                break;
            }
        }
        assert!(h.element_bounds(note).bottom() <= menu.bottom() + px(0.5));
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/effort ")),
            Some(pick.clone())
        );
        assert!(h.editor_focused());
        keys(h.cx, "pageup pageup pageup pageup");
        // keys presents before the gesture. The scroll offset changes
        // during it, but Enter checks the last presented frame too.
        h.present();
        let row = h.element_bounds(&pick);
        assert!(
            row.top() >= menu.top() && row.bottom() <= menu.bottom() + px(0.5),
            "{menu:?} {row:?}"
        );
        assert!(
            h.read(|v, _| v.presented_in_view("/effort "))
                .unwrap()
                .contains(&pick)
        );
        assert_eq!(h.menu_rows(), ["Low (low) · next turn"]);
    });
}

/// Until the host accepts the command, even a deliberate pick may still be refused. Check both
/// activation paths. Only the new metadata changes the strip and adds the explanation to the menu.
#[gpui::test]
fn a_pick_reaches_the_strip_only_after_host_acceptance(cx: &mut TestAppContext) {
    for pointer in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness_with_sessions(
            &mut app,
            direct_sessions_for(LaunchHarness::CodexDirect),
            vec![],
        );
        let mut meta = models_with("A", &[("A", "A"), ("B", "B")]);
        h.open_menu(meta.clone(), "/model ");
        assert_eq!(h.menu_rows(), ["A · current", "B"]);
        assert!(!h.has_element("direct-agent-pick-note"));
        if pointer {
            h.click_row(&choice_row("B"));
        } else {
            keys(h.cx, "down enter");
        }
        assert_eq!(h.sent(), [set_config("model", "B")]);
        assert_eq!(h.settings_shown()[0], strip::pair("Model", "A"));
        meta.config_options[0].pending = Some("B".into());
        meta.config_options[1].pending = Some("high".into());
        meta.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        assert_eq!(h.settings_shown()[0], strip::pair("Model", "B"));
        assert!(h.editor_focused());
        h.type_in("/effort ");
        h.present();
        assert_eq!(
            h.menu_rows(),
            ["Low (low) · current", "High (high) · next turn"]
        );
        assert_eq!(
            test_support::label(h.cx, "direct-agent-pick-note").as_deref(),
            Some(slash::PICK_NOTE)
        );
        // The footer is below the last option but the arrows must step straight past it.
        keys(h.cx, "down down enter");
        assert_eq!(h.sent(), [set_config("effort", "low")]);
        app.quit();
    }
}

/// Antigravity advertises both kinds of choices. Without a staged pick, neither menu should say
/// anything about losing the setting on Restart.
#[gpui::test]
fn antigravity_has_no_next_turn_explanation(cx: &mut TestAppContext) {
    for draft in ["/model ", "/effort "] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(settings(), draft);
        assert_eq!(h.menu_rows().len(), 2);
        assert!(!h.has_element("direct-agent-pick-note"));
        app.quit();
    }
}

/// The list can arrive after typing starts. Even a newly arrived exact match mustn't move
/// the highlight. Once filled, the section stays put until the next opening.
#[gpui::test]
fn late_commands_fill_the_section_once(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(SessionMeta::default(), "/mo");
    let model = "/model — Choose the agent's model";
    assert_eq!(h.menu_rows(), [model]);
    let selected = Some(Entry::Builtin(Builtin::Model));
    assert_eq!(h.highlighted(), selected);
    h.send(DirectAgentOutput::SessionMetaUpdated(commands(&[
        "move", "mo", "more",
    ])));
    h.present();
    assert_eq!(h.menu_rows(), [model, "/move", "/mo", "/more"]);
    assert_eq!(h.highlighted(), selected);
    h.send(DirectAgentOutput::SessionMetaUpdated(commands(&[
        "more", "move", "mop",
    ])));
    h.present();
    assert_eq!(h.menu_rows(), [model, "/move", "/mo", "/more"]);
    assert_eq!(h.highlighted(), selected);
    keys(h.cx, "ctrl-c");
    assert!(!h.menu_open());
    h.type_in("/mo");
    assert_eq!(h.menu_rows(), [model, "/more", "/move", "/mop"]);
}

/// Finishing a name must change Enter's target even when the list and its first row stay the same.
#[gpui::test]
fn the_whole_command_wins_over_a_longer_name(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(commands(&["review-pr", "review"]), "/rev");
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/rev")),
        Some(slash::agent_row_id("review-pr"))
    );
    h.type_in("iew");
    h.present();
    assert_eq!(h.menu_rows(), ["/review-pr", "/review"]);
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/review")),
        Some(slash::agent_row_id("review"))
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/review")]);
}

/// A fast typist hasn't seen a menu for this draft yet. One Enter should run Farhelm's command
/// exactly once, even when the agent offers another command by the same name.
#[gpui::test]
fn clear_runs_before_its_first_menu_frame(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        commands(&["clear"]),
    ));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("/clear");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
    assert_eq!(h.read(|v, _| v.presented_highlight("/clear")), None);
    h.enter_before_next_frame();
    h.present();
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    assert_eq!(h.draft_text(), "");
}

/// Withdrawal can race the very first press. Neither the fragment nor its file should go
/// out as a prompt. When the command returns, the same key sends the whole command and file.
#[gpui::test]
fn a_withdrawn_default_keeps_the_fragment_and_files(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = commands(&["review"]);
    h.attach(advertising(
        snapshot(Vec::new(), None, Vec::new()),
        meta.clone(),
    ));
    h.choose();
    h.attach_file(real_file(), "/srv/keep");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
    assert!(h.editor_focused());
    h.type_in("/rev");
    h.present();
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/rev")),
        Some(slash::agent_row_id("review"))
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
    assert!(h.read(|v, _| v.transcript().meta().commands.is_empty()));
    h.enter_before_next_frame();
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/rev");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
    assert_eq!(
        test_support::label(h.cx, CLEAR_REFUSAL_ID).as_deref(),
        Some(PICK_WITHDRAWN_TEXT)
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    h.present();
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt_with("/review", &["/srv/keep"])]);
}

/// A space closes the menu without changing the completed name. Backspace opens
/// a new one over the same pick, this time with only Farhelm's namesake visible.
fn reopen_over_withdrawn_clear(h: &mut Harness<'_>, remaining: SessionMeta) {
    h.open_menu(commands(&["clear"]), "/cl");
    assert_eq!(
        test_support::label(h.cx, HINT_ID).as_deref(),
        Some(SLASH_KEYS_TEXT)
    );
    keys(h.cx, "down");
    keys(h.cx, "tab");
    assert_eq!(h.draft_text(), "/clear");
    assert_eq!(h.read(|v, _| v.slash_pick()), Some(agent_clear_row()));
    h.type_in(" ");
    assert!(!h.menu_open());
    h.send(DirectAgentOutput::SessionMetaUpdated(remaining));
    keys(h.cx, "backspace");
    h.present();
    assert_eq!(h.menu_rows(), ["/clear — Start a new conversation"]);
    assert_eq!(h.read(|v, _| v.slash_pick()), Some(agent_clear_row()));
    assert_eq!(h.highlighted(), None);
}

/// With no highlight, the hint should offer Escape and leave out Enter and Tab.
/// Otherwise the user could expect those keys to act on the visible namesake.
#[gpui::test]
fn the_key_hint_offers_only_escape_without_a_highlight(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    reopen_over_withdrawn_clear(&mut h, SessionMeta::default());
    assert_eq!(
        test_support::label(h.cx, HINT_ID).as_deref(),
        Some("Esc closes")
    );
}

/// The editor can stay focused through a reattach. For both an agent command and a setting,
/// Enter must wait until the old menu is gone from the screen, even over identical metadata.
#[gpui::test]
fn enter_waits_for_the_snapshot_to_close_the_menu_on_screen(cx: &mut TestAppContext) {
    let mut meta = models_with("Pro", &[("Pro", "Pro")]);
    meta.commands = vec![command("review", None)];
    for (draft, row, expected) in [
        (
            "/review",
            slash::agent_row_id("review"),
            send_prompt("/review"),
        ),
        ("/model Pro", choice_row("Pro"), set_config("model", "Pro")),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(meta.clone(), draft);
        assert_eq!(h.read(|v, _| v.presented_highlight(draft)), Some(row));
        reattach_undrawn(
            &mut h,
            advertising(snapshot(Vec::new(), None, Vec::new()), meta.clone()),
        );
        test_support::redraw(h.cx);
        assert!(!h.menu_open());
        h.enter_before_next_frame();
        assert!(h.sent().is_empty(), "{draft}");
        assert_eq!(h.draft_text(), draft);
        h.present();
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [expected], "{draft}");
        app.quit();
    }
}

/// Leave the editor on screen but too little room for a row. A resize draws the new layout
/// without presenting it, so a test can press Enter on either side of that boundary.
fn hide_for_lack_of_room(h: &mut Harness<'_>) {
    let anchor = test_support::bounds(h.cx, slash::ANCHOR_ID);
    h.resize(PANE.1 - f32::from(anchor.top()) + 20.);
    assert!(h.menu_open());
    assert!(!test_support::drawn(h.cx, slash::MENU_ID));
}

/// Shrinking the pane can turn a command into a literal send. Enter may send the fragment
/// only after the user has seen the editor without its menu.
#[test]
fn enter_waits_for_the_menu_to_disappear_on_screen() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(SessionMeta::default(), "/cl");
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/cl")),
            Some(slash::row_id(&Entry::Builtin(Builtin::Clear)))
        );
        hide_for_lack_of_room(&mut h);
        h.enter_before_next_frame();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/cl");
        h.present();
        assert!(!test_support::drawn(h.cx, slash::MENU_ID));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/cl")]);
    });
}

/// Even if the same row was on screen before the resize, Enter on a fragment can only
/// bring the menu back. A second Enter after the row is shown can start the conversation.
#[test]
fn enter_never_runs_a_default_that_only_just_fits() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(SessionMeta::default(), "/cl");
        let row = slash::row_id(&Entry::Builtin(Builtin::Clear));
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/cl")),
            Some(row.clone())
        );
        hide_for_lack_of_room(&mut h);
        h.present();
        h.resize(PANE.1);
        assert!(test_support::drawn(h.cx, slash::MENU_ID));
        h.enter_before_next_frame();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/cl");
        h.present();
        assert_eq!(h.read(|v, _| v.presented_highlight("/cl")), Some(row));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
    });
}

/// The unavailable-host card closes the menu without dismissing it. A whole name still
/// takes one Enter, while a fragment takes the user back to the menu.
#[gpui::test]
fn after_a_cover_only_a_fragment_reopens_the_menu(cx: &mut TestAppContext) {
    for draft in ["/cl", "/review"] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(commands(&["review"]), draft);
        h.lose_and_regain_the_link();
        h.choose();
        h.present();
        assert!(h.editor_focused());
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        h.present();
        if draft == "/cl" {
            assert!(h.sent().is_empty());
            assert_eq!(h.draft_text(), draft);
            assert_eq!(h.menu_rows(), ["/clear — Start a new conversation"]);
        } else {
            assert_eq!(h.sent(), [send_prompt(draft)]);
            assert!(!h.menu_open());
        }
        app.quit();
    }
}

/// A hidden menu doesn't give a fragment priority over the question the agent is waiting on.
/// Explain why the draft stayed without reopening the menu or answering the question.
#[gpui::test]
fn a_waiting_form_blocks_reopening_after_a_cover(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(snapshot(Vec::new(), turn_one(), Vec::new()));
    h.choose();
    assert!(h.editor_focused());
    h.type_in("/cl");
    h.present();
    assert!(test_support::drawn(h.cx, slash::MENU_ID));
    h.lose_and_regain_the_link();
    h.choose();
    h.send(DirectAgentOutput::QuestionRequested(questions::drink("q1")));
    h.present();
    assert!(h.control(questions::ANSWER_ID).is_some());
    assert!(h.editor_focused());
    assert!(!h.menu_open());
    keys(h.cx, "enter");
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/cl");
    assert!(!h.menu_open());
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(QUESTION_FIRST_TEXT)
    );
}

/// Unlike an open menu that loses its room, a menu closed by a cover would need to open
/// again. With no room when the editor returns, leave Enter to the draft.
#[test]
fn a_fragment_after_a_cover_goes_as_text_without_room() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(SessionMeta::default(), "/cl");
        hide_for_lack_of_room(&mut h);
        h.present();
        h.lose_and_regain_the_link();
        h.choose();
        h.present();
        assert!(h.editor_focused());
        assert!(!h.menu_open());
        assert_eq!(h.draft_text(), "/cl");
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt("/cl")]);
        assert!(!h.menu_open());
    });
}

/// Refusing a bare command must preserve the exact draft and its files.
/// Receiving the missing list or losing the question isn't permission to
/// open a menu. The refusal goes away on its own, but opening the menu
/// takes another Enter.
#[gpui::test]
fn a_request_for_choices_can_be_retried(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::QuestionOutcome;
    let offered = models_with("Pro", &[("Pro", "Pro"), ("Lite", "Lite")]);
    for (meta, waiting, reason) in [
        (
            SessionMeta::default(),
            false,
            "This agent doesn't have a model setting.",
        ),
        (
            models_with("Pro", &[]),
            false,
            "This agent doesn't list any model choices.",
        ),
        (offered.clone(), true, QUESTION_FIRST_TEXT),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.attach(advertising(
            snapshot(Vec::new(), turn_one(), Vec::new()),
            meta,
        ));
        h.choose();
        h.attach_file(real_file(), "/srv/keep");
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        assert!(h.editor_focused());
        h.type_in("/model");
        h.present();
        assert!(test_support::drawn(h.cx, slash::MENU_ID));
        keys(h.cx, "escape");
        let form = questions::drink("q1");
        if waiting {
            h.send(DirectAgentOutput::QuestionRequested(form.clone()));
            h.present();
            assert!(h.control(questions::ANSWER_ID).is_some());
        }
        assert!(h.editor_focused());
        assert!(!h.menu_open());
        keys(h.cx, "enter");
        h.present();
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            Some(reason)
        );
        assert_eq!(h.draft_text(), "/model");
        assert!(h.editor_focused());
        assert!(!h.menu_open());
        assert!(h.sent().is_empty());
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        if waiting {
            h.send(questions::settled(&form, QuestionOutcome::Withdrawn));
        } else {
            h.send(DirectAgentOutput::SessionMetaUpdated(offered.clone()));
        }
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        h.present();
        assert!(h.sent().is_empty());
        assert_eq!(h.menu_rows(), ["Pro · current", "Lite"]);
        assert!(h.editor_focused());
        keys(h.cx, "down enter");
        assert_eq!(h.sent(), [set_config("model", "Lite")]);
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        app.quit();
    }
}

/// A resize can hide a choice while the user still sees it. Wait for
/// presentation before refusing, and don't let a later resize alone
/// reveal a default the next Enter could accidentally run.
#[test]
fn a_request_for_choices_waits_for_room() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let draft = "/model   ";
        h.open_menu(
            models_with("Pro", &[("Pro", "Pro"), ("Lite", "Lite")]),
            draft,
        );
        assert_eq!(
            h.read(|v, _| v.presented_highlight(draft)),
            Some(choice_row("Pro"))
        );
        hide_for_lack_of_room(&mut h);
        h.enter_before_next_frame();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), draft);
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        h.present();
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        h.present();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), draft);
        assert!(h.editor_focused());
        assert!(
            test_support::label(h.cx, REFUSAL_ID)
                .unwrap()
                .contains("taller")
        );
        h.resize(PANE.1);
        h.present();
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        assert!(h.sent().is_empty());
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/model ")),
            Some(choice_row("Pro"))
        );
        assert!(h.editor_focused());
        keys(h.cx, "down enter");
        assert_eq!(h.sent(), [set_config("model", "Lite")]);
    });
}

/// The room note tells the user to make the window taller and press Enter
/// again. Once the agent exits there is no editor to do that in, so the note
/// must go with it rather than give useless advice beside the ended session.
#[test]
fn the_room_note_leaves_with_the_editor() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(models_with("Pro", &[("Pro", "Pro")]), "/model");
        hide_for_lack_of_room(&mut h);
        h.present();
        keys(h.cx, "enter");
        h.present();
        assert!(
            test_support::label(h.cx, REFUSAL_ID)
                .expect("the premise: the note is up")
                .contains("taller")
        );
        h.send(DirectAgentOutput::Exited {
            code: Some(0),
            signal: None,
        });
        h.present();
        assert!(!h.has_element(COMPOSER_ID), "the editor is gone");
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        assert!(h.sent().is_empty());
    });
}

/// When another refusal takes precedence over room, the hidden list
/// must still go. Otherwise growing the pane can turn a retry into a
/// submission, even if the growth was drawn just before the first Enter.
#[test]
fn a_refused_request_retires_hidden_choices() {
    use farhelm_proto::direct_agent::QuestionOutcome;
    for waiting in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let meta = models_with("Pro", &[("Pro", "Pro"), ("Lite", "Lite")]);
            h.attach(advertising(
                snapshot(Vec::new(), turn_one(), Vec::new()),
                meta.clone(),
            ));
            h.choose();
            assert!(h.editor_focused());
            h.type_in("/model ");
            h.present();
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/model ")),
                Some(choice_row("Pro"))
            );
            hide_for_lack_of_room(&mut h);
            let form = questions::drink("q1");
            if waiting {
                h.send(DirectAgentOutput::QuestionRequested(form.clone()));
            } else {
                h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
            }
            h.present();
            assert!(h.menu_open());
            assert!(!test_support::drawn(h.cx, slash::MENU_ID));
            if !waiting {
                h.resize(PANE.1);
                assert!(test_support::drawn(h.cx, slash::MENU_ID));
            }
            h.enter_before_next_frame();
            h.present();
            assert_eq!(h.draft_text(), "/model ");
            assert_eq!(
                test_support::label(h.cx, REFUSAL_ID).as_deref(),
                Some(if waiting {
                    QUESTION_FIRST_TEXT
                } else {
                    "This agent doesn't have a model setting."
                })
            );
            if waiting {
                h.send(questions::settled(&form, QuestionOutcome::Withdrawn));
                h.resize(PANE.1);
            } else {
                h.send(DirectAgentOutput::SessionMetaUpdated(meta));
            }
            h.present();
            assert!(!h.menu_open());
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            h.present();
            assert!(h.sent().is_empty());
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/model ")),
                Some(choice_row("Pro"))
            );
            keys(h.cx, "down enter");
            assert_eq!(h.sent(), [set_config("model", "Lite")]);
        });
    }
}

/// A history walk owns the arrows even in a tall pane. Don't recommend
/// resizing to open choices that can't open until the user leaves history.
#[test]
fn filling_a_setting_in_history_needs_no_room() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.walk_onto_a_cleared_model_command("my long draft");
        let anchor = test_support::bounds(h.cx, slash::ANCHOR_ID);
        h.resize(PANE.1 - f32::from(anchor.top()) + 20.);
        h.present();
        assert!(test_support::bounds(h.cx, slash::ANCHOR_ID).top() < px(slash::MENU_MIN_ROOM));
        assert!(h.editor_focused());
        keys(h.cx, "enter");
        assert_eq!(h.draft_text(), "/model ");
        assert!(!h.menu_open());
        assert!(!h.has_element(REFUSAL_ID));
        keys(h.cx, "down");
        assert_eq!(h.draft_text(), "my long draft");
        assert!(!h.has_element(REFUSAL_ID));
        assert!(h.sent().is_empty());
    });
}

/// The user can start typing before the agent reports any settings. When the kept
/// list has no choices, either way of asking for them must open the new list at once.
#[gpui::test]
fn a_space_or_enter_opens_choices_that_arrived_after_the_menu(cx: &mut TestAppContext) {
    for enter in [false, true] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(SessionMeta::default(), "/model");
        assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Model)));
        let meta = models_with("Pro", &[("Lite", "Lite"), ("Pro", "Pro")]);
        h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
        h.present();
        assert_eq!(h.read(|v, _| v.transcript().meta().clone()), meta);
        assert_eq!(h.menu_rows(), ["/model — Choose the agent's model"]);
        assert!(h.editor_focused());
        if enter {
            keys(h.cx, "enter");
        } else {
            h.type_in(" ");
        }
        h.present();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/model ");
        assert_eq!(h.menu_rows(), ["Lite", "Pro · current"], "enter={enter}");
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/model ")),
            Some(choice_row("Pro"))
        );
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [set_config("model", "Pro")]);
        app.quit();
    }
}

/// An advertised command can't displace a visible row. Once an edit leaves none of
/// the old rows, it should find that command without another keystroke.
#[gpui::test]
fn a_new_filter_can_find_a_command_added_since_opening(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(commands(&["review"]), "/");
    let before = h.menu_rows();
    assert_eq!(before.last().map(String::as_str), Some("/review"));
    h.send(DirectAgentOutput::SessionMetaUpdated(commands(&[
        "review", "deploy",
    ])));
    h.present();
    assert_eq!(h.menu_rows(), before);
    assert!(h.editor_focused());
    h.type_in("d");
    h.present();
    assert_eq!(h.menu_rows(), ["/deploy"]);
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/deploy")]);
}

/// The last menu on screen can belong to the draft before the edit. Losing its
/// room in the same frame still mustn't turn Enter into a send of the fragment and file.
#[test]
fn enter_waits_when_an_edit_and_room_loss_coincide() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(snapshot(Vec::new(), None, Vec::new()));
        h.choose();
        h.attach_file(real_file(), "/srv/keep");
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        assert!(h.editor_focused());
        h.type_in("/c");
        h.present();
        h.type_in("l");
        assert_eq!(h.draft_text(), "/cl");
        hide_for_lack_of_room(&mut h);
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/c")),
            Some(slash::row_id(&Entry::Builtin(Builtin::Clear)))
        );
        h.enter_before_next_frame();
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/cl");
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        h.present();
        assert!(!test_support::drawn(h.cx, slash::MENU_ID));
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with("/cl", &["/srv/keep"])]);
    });
}

/// A click can land on /clear where another row used to be. Showing a frame
/// without the menu between two placements mustn't defeat the 400 ms guard.
#[test]
fn a_menu_that_returns_at_another_height_waits_for_clicks() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(SessionMeta::default(), "/");
        h.menu_stands_still();
        let before = h.row_center("direct-agent-slash-clear");
        hide_for_lack_of_room(&mut h);
        h.present();
        h.resize(PANE.1 - 80.);
        let after = h.row_center("direct-agent-slash-clear");
        assert!(after.y < before.y, "{before:?} to {after:?}");
        h.assert_moved_menu_waits("/");
    });
}

/// An input method can change the displayed filter several times before committing
/// it. Keep the rows visible but inert, even if the pending text matches a row.
#[gpui::test]
fn the_last_committed_rows_stay_while_the_filter_is_composed(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(SessionMeta::default(), "/");
    let before = h.menu_rows();
    assert_eq!(before.len(), 3);
    assert!(h.editor_focused());
    let editor = h.read(|view, _| view.composer_state()).unwrap();
    h.cx.update(|window, cx| editor.compose_for_test(Some("cl"), window, cx));
    h.present();
    assert!(h.cx.update(|window, cx| editor.is_composing(window, cx)));
    assert_eq!(h.draft_text(), "/cl");
    assert_eq!(h.menu_rows(), before);
    assert_eq!(
        test_support::label(h.cx, HINT_ID).as_deref(),
        Some("Esc closes")
    );
    h.menu_stands_still();
    let at = h.row_center("direct-agent-slash-clear");
    h.assert_clear_refused(at, "/cl");
    assert!(h.cx.update(|window, cx| editor.is_composing(window, cx)));
    h.cx.update(|window, cx| editor.compose_for_test(None, window, cx));
    h.present();
    assert!(!h.cx.update(|window, cx| editor.is_composing(window, cx)));
    assert_eq!(h.menu_rows(), ["/clear — Start a new conversation"]);
    assert_eq!(
        test_support::label(h.cx, HINT_ID).as_deref(),
        Some(SLASH_KEYS_TEXT)
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [(DirectAgentInput::NewConversation, true)]);
}

/// The agent section was already populated when this menu opened. Relisting /clear
/// cannot add it to that section. Enter must explain a missing command, then wait
/// even after it returns until the user dismisses the menu with no highlight.
#[gpui::test]
fn a_relisted_pick_waits_while_the_menu_has_no_highlight(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    reopen_over_withdrawn_clear(&mut h, commands(&["review"]));
    assert!(h.editor_focused());
    keys(h.cx, "enter");
    h.assert_pick_withdrawn();
    assert!(h.sent().is_empty());
    let restored = commands(&["review", "clear"]);
    h.send(DirectAgentOutput::SessionMetaUpdated(restored.clone()));
    h.present();
    assert_eq!(h.read(|v, _| v.transcript().meta().clone()), restored);
    assert_eq!(h.menu_rows(), ["/clear — Start a new conversation"]);
    assert_eq!(h.highlighted(), None);
    assert_eq!(
        test_support::label(h.cx, HINT_ID).as_deref(),
        Some("Esc closes")
    );
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/clear");
    assert_eq!(h.read(|v, _| v.slash_pick()), Some(agent_clear_row()));
    assert!(h.menu_open());
    keys(h.cx, "escape");
    assert!(!h.menu_open());
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("/clear")]);
}

/// A snapshot can close a visible menu while the user keeps typing. The old menu
/// stays on screen even if the edit opens a new one and another snapshot
/// closes that one too. Once the old menu is gone, one Enter sends the edited draft.
#[gpui::test]
fn an_edit_cannot_skip_the_wait_for_the_old_menu_to_leave(cx: &mut TestAppContext) {
    for (suffix, another_snapshot) in [(" this", false), ("-pr", false), ("-pr", true)] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let attached = || {
            advertising(
                snapshot(Vec::new(), None, Vec::new()),
                commands(&["review", "review-pr"]),
            )
        };
        h.attach(attached());
        h.choose();
        h.attach_file(real_file(), "/srv/keep");
        assert!(h.editor_focused());
        h.type_in("/review");
        h.present();
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/review")),
            Some(agent_row("review"))
        );
        reattach_undrawn(&mut h, attached());
        assert!(!h.menu_open());
        assert!(h.editor_focused());
        h.type_in(suffix);
        assert_eq!(h.menu_open(), suffix == "-pr");
        if another_snapshot {
            reattach_undrawn(&mut h, attached());
            assert!(!h.menu_open());
        }
        let draft = format!("/review{suffix}");
        assert_eq!(h.draft_text(), draft);
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        h.enter_before_next_frame();
        assert!(
            h.sent().is_empty(),
            "{suffix}, second snapshot={another_snapshot}"
        );
        assert_eq!(h.draft_text(), draft);
        assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
        h.present();
        keys(h.cx, "enter");
        assert_eq!(h.sent(), [send_prompt_with(&draft, &["/srv/keep"])]);
        app.quit();
    }
}

/// A refused click picks the row again, even when an arrow just selected it. After
/// a scroll and a relisting, Enter and Tab must both reveal it before acting on it.
#[test]
fn a_refused_click_loses_the_arrows_offscreen_exception() {
    for key in ["enter", "tab"] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.thirty_commands_listed();
            let meta = h.read(|v, _| v.transcript().meta().clone());
            let row = agent_row("clcmd00");
            keys(h.cx, "down");
            h.menu_stands_still();
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/c")),
                Some(row.clone())
            );
            h.send(DirectAgentOutput::SessionMetaUpdated(SessionMeta::default()));
            assert!(h.read(|v, _| v.transcript().meta().commands.is_empty()));
            assert!(
                h.read(|v, _| v.presented_in_view("/c"))
                    .unwrap()
                    .contains(&row)
            );
            h.click_row(&row);
            h.assert_pick_withdrawn();
            assert_eq!(h.read(|v, _| v.slash_pick()), Some(row.clone()));
            h.present();
            h.wheel_menu(-400.);
            h.present();
            h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
            h.present();
            assert_eq!(h.read(|v, _| v.transcript().meta().clone()), meta);
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/c")),
                Some(row.clone())
            );
            assert!(
                !h.read(|v, _| v.presented_in_view("/c"))
                    .unwrap()
                    .contains(&row)
            );
            assert!(h.editor_focused());
            keys(h.cx, key);
            h.assert_default_held();
            h.present();
            assert!(
                h.read(|v, _| v.presented_in_view("/c"))
                    .unwrap()
                    .contains(&row)
            );
            keys(h.cx, key);
            if key == "tab" {
                assert!(h.sent().is_empty());
                assert_eq!(h.draft_text(), "/clcmd00 ");
            } else {
                assert_eq!(h.sent(), [send_prompt("/clcmd00")]);
            }
        });
    }
}
