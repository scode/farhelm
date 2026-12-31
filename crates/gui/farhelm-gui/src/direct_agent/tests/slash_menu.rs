//! A menu keeps its rows until it closes. Check both ways a visible row can become unsafe to run
//! before the next frame. The agent can withdraw the command, or the menu can lose its place on screen.

use super::*;
use crate::direct_agent::slash::{self, Builtin, Entry};
use crate::direct_agent::view::{
    MENU_HINT_ID, PICK_WITHDRAWN_TEXT, SLASH_KEYS_TEXT, question_dock::QUESTION_FIRST_TEXT,
};
use farhelm_proto::direct_agent::{CompactOperation, CompactStatus};

/// Keep the fake agent's own command available. The two rows have the same
/// spelling but only the Farhelm row may send an operation.
pub(super) fn compact_menu() -> SessionMeta {
    SessionMeta {
        compact_supported: true,
        ..commands(&["compact"])
    }
}

/// The same metadata can be delivered live or replace the connection.
pub(super) fn compact_state(id: &str, status: CompactStatus) -> SessionMeta {
    SessionMeta {
        compact: Some(CompactOperation {
            request_id: id.into(),
            status,
        }),
        ..compact_menu()
    }
}

/// An extra prompt, even one carrying the exact command text, would spend
/// another turn. Require one control message on the displayed conversation.
#[track_caller]
pub(super) fn only_compact(h: &mut Harness<'_>) -> String {
    let sent = h.sent();
    let [
        (
            DirectAgentInput::Compact {
                request_id,
                run: RUN,
                conversation: 0,
            },
            true,
        ),
    ] = sent.as_slice()
    else {
        panic!("expected only Compact, got {sent:?}");
    };
    assert!(uuid::Uuid::parse_str(request_id).is_ok());
    request_id.clone()
}

/// A paste can beat the first frame. Require a second Enter and keep
/// the command until acceptance. It must never turn up in Up history.
#[gpui::test]
fn compact_requires_a_presented_draft(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(snapshot(vec![], None, vec![]), compact_menu()));
    h.choose();
    assert!(h.editor_focused());
    h.paste_text("/compact");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Compact)));
    assert_eq!(h.read(|v, _| v.presented_highlight("/compact")), None);
    h.enter_before_next_frame();
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(
        h.menu_rows(),
        [
            "/compact — Summarize this conversation to free context.",
            "/compact",
        ]
    );
    keys(h.cx, "enter");
    let id = only_compact(&mut h);
    assert_eq!(h.draft_text(), "/compact");
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        &id,
        CompactStatus::Running,
    )));
    h.present();
    assert_eq!(h.draft_text(), "");
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Compacting…")
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        &id,
        CompactStatus::Succeeded,
    )));
    h.present();
    assert_eq!(
        test_support::label(h.cx, "direct-agent-compact-note").as_deref(),
        Some("Conversation compacted. Context usage unavailable.")
    );
    keys(h.cx, "up");
    assert_eq!(h.draft_text(), "");
    assert!(h.sent().is_empty());
}

/// Down can reach Compact before its highlight is shown, even below the fold.
/// Enter then only reveals it. Once seen, scrolling away keeps the arrow pick.
#[test]
fn compact_arrow_waits_for_a_visible_highlight() {
    for short in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.open_menu(compact_menu(), "/");
            if short {
                let below = below_menu(&mut h);
                h.resize(below + slash::MENU_MIN_ROOM);
            }
            assert!(h.editor_focused());
            h.type_in("c");
            h.present();
            let compact = Entry::Builtin(Builtin::Compact);
            let row = slash::row_id(&compact);
            let visible = |h: &mut Harness<'_>| {
                h.read(|v, _| v.presented_in_view("/c"))
                    .unwrap()
                    .contains(&row)
            };
            assert_eq!(visible(&mut h), !short);
            assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
            keyboard(&mut h, "down", false);
            assert_eq!(h.highlighted(), Some(compact));
            assert_ne!(
                h.read(|v, _| v.presented_highlight("/c")),
                Some(row.clone())
            );
            h.enter_before_next_frame();
            h.present();
            assert!(h.sent().is_empty());
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/c")),
                Some(row.clone())
            );
            assert!(visible(&mut h));
            if short {
                h.wheel_menu(-400.);
                h.present();
                assert!(!visible(&mut h));
            } else {
                // The same text and highlight can mask a new pick between frames.
                keyboard(&mut h, "up", false);
                assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Clear)));
                keyboard(&mut h, "down", false);
                h.enter_before_next_frame();
                h.present();
                assert!(h.sent().is_empty());
                assert!(visible(&mut h));
            }
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            only_compact(&mut h);
        });
    }
}

/// An agent may return just a status, with no message or context reading.
/// The accessible result must give a usable next step even after withdrawal.
#[gpui::test]
fn compact_recovery_without_messages_or_a_meter(cx: &mut TestAppContext) {
    for (status, supported, expected) in [
        (
            CompactStatus::Failed,
            false,
            "Compaction failed. /compact is unavailable in this session. You can continue without it.",
        ),
        (
            CompactStatus::Failed,
            true,
            "Compaction failed. You can continue without compacting or start a new conversation to free context.",
        ),
        (
            CompactStatus::Uncertain,
            true,
            "The conversation may have compacted. Review it before continuing, and don’t run /compact again to check.",
        ),
    ] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let mut state = compact_state("request", status);
        state.compact_supported = supported;
        state.commands.clear();
        assert!(state.context.is_none());
        h.attach(advertising(snapshot(vec![], None, vec![]), state));
        h.choose();
        h.present();
        assert_eq!(
            test_support::label(h.cx, "direct-agent-compact-note").as_deref(),
            Some(expected)
        );
        assert!(h.sent().is_empty());
    }
}

/// The first match is only a suggestion on a fragment. Tab can fill
/// it and Escape can dismiss it. Withdrawal can't hand it to the agent.
#[gpui::test]
fn compact_is_not_a_default_on_a_fragment(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(compact_menu(), "/co");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Compact)));
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/co");
    keys(h.cx, "tab escape");
    assert_eq!(h.draft_text(), "/compact");
    assert!(!h.menu_open());
    h.send(DirectAgentOutput::SessionMetaUpdated(commands(&[
        "compact",
    ])));
    assert!(!h.read(|v, _| v.transcript().meta().compact_supported));
    keys(h.cx, "enter");
    assert_eq!(h.draft_text(), "/compact");
    assert!(h.sent().is_empty());
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_menu()));
    keys(h.cx, "enter");
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Compact)));
    keys(h.cx, "down enter");
    assert_eq!(h.sent(), [send_prompt("/compact")]);
}

/// An explicit click can run the action over a fragment. A viewer-only
/// rejection keeps that draft, and no late answer can consume a new edit.
#[gpui::test]
fn compact_keeps_edits_and_correlates_refusals(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.open_menu(compact_menu(), "/co");
    h.menu_stands_still();
    h.click_row(&slash::row_id(&Entry::Builtin(Builtin::Compact)));
    let first = only_compact(&mut h);
    h.send(DirectAgentOutput::CompactRefused {
        request_id: first.clone(),
        text: "A form is waiting.".into(),
    });
    h.present();
    assert_eq!(h.draft_text(), "/co");
    assert_eq!(
        test_support::label(h.cx, "direct-agent-compact-note").as_deref(),
        Some("A form is waiting.")
    );
    assert!(h.editor_focused());
    test_support::select_all_text(h.cx);
    h.type_in("/compact");
    h.present();
    keys(h.cx, "enter");
    let second = only_compact(&mut h);
    assert_ne!(first, second);
    h.send(DirectAgentOutput::CompactRefused {
        request_id: first,
        text: "Old refusal".into(),
    });
    h.type_in(" revised");
    assert_eq!(h.draft_text(), "/compact revised");
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        &second,
        CompactStatus::Running,
    )));
    h.present();
    assert_eq!(h.draft_text(), "/compact revised");
    assert_eq!(test_support::label(h.cx, "direct-agent-compact-note"), None);
}

/// A second viewer learns of the pause from the snapshot alone. It can
/// edit and stop the exact operation, but neither send shortcut can race it.
#[gpui::test]
fn compact_blocks_submissions_and_keeps_stop(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let id = "other-viewer";
    h.attach(advertising(
        snapshot(vec![], None, vec![]),
        compact_state(id, CompactStatus::Running),
    ));
    h.choose();
    assert!(h.editor_focused());
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Compacting…")
    );
    keys(h.cx, "ctrl-c");
    assert_eq!(
        h.sent(),
        [(
            DirectAgentInput::Stop {
                target: StopTarget::Compact {
                    request_id: id.into()
                }
            },
            true
        )]
    );
    h.type_in("next");
    keys(h.cx, "ctrl-enter enter");
    h.present();
    assert!(test_support::label(h.cx, REFUSAL_ID).is_some_and(|line| line.contains("compaction")));
    assert_eq!(h.draft_text(), "next");
    assert!(h.sent().is_empty());
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        id,
        CompactStatus::Stopped,
    )));
    h.present();
    assert_eq!(
        test_support::label(h.cx, "direct-agent-compact-note").as_deref(),
        Some("Compaction stopped.")
    );
    keys(h.cx, "enter");
    assert_eq!(h.sent(), [send_prompt("next")]);
}

/// Neither a setting saved for the next turn nor an upload in flight has
/// an open turn. The desktop must still refuse locally and keep the file.
#[gpui::test]
fn compact_refuses_pending_settings_and_uploads(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let mut staged = settings();
    staged.compact_supported = true;
    staged.config_options[0].pending = Some("carbon".into());
    staged.selection_phase = Some(farhelm_proto::direct_agent::SelectionPhase::NextStart);
    h.open_menu(staged, "/compact");
    assert_eq!(h.highlighted(), Some(Entry::Builtin(Builtin::Compact)));
    keys(h.cx, "enter");
    h.present();
    assert!(
        test_support::label(h.cx, REFUSAL_ID).is_some_and(|line| line.contains("pending settings"))
    );
    assert!(h.sent().is_empty());
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_menu()));
    assert!(h.editor_focused());
    let upload = h.voice_upload("Listen");
    assert!(h.kept_recording().is_some());
    h.present();
    keys(h.cx, "enter");
    h.present();
    assert!(test_support::label(h.cx, REFUSAL_ID).is_some_and(|line| line.contains("uploads")));
    assert_eq!(h.draft_text(), "/compact");
    upload.answer(Ok("/srv/audio.wav".into()));
    h.present();
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/audio.wav"]);
    assert!(h.sent().is_empty());
}

/// Compact can start and end while a recording is still uploading.
/// Completion must keep the audio for review even after the pause ends.
#[gpui::test]
fn compact_retires_automatic_dictation_send(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(snapshot(vec![], None, vec![]), compact_menu()));
    h.choose();
    let upload = h.voice_upload("/compact");
    for status in [CompactStatus::Running, CompactStatus::Succeeded] {
        h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
            "other", status,
        )));
    }
    assert!(!h.read(|v, _| v.transcript().meta().compacting()));
    upload.answer(Ok("/srv/audio.wav".into()));
    h.present();
    assert_eq!(h.draft_text(), "/compact");
    assert_eq!(h.read(|v, _| v.draft_kind()), DraftKind::Message);
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/audio.wav"]);
    assert!(h.sent().is_empty());
}

/// A new viewer may see the operation only after it settled. A matching
/// snapshot consumes the unchanged command. Another request never does.
#[gpui::test]
fn compact_reconnect_matches_the_submission(cx: &mut TestAppContext) {
    for matched in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(compact_menu(), "/compact");
        keys(h.cx, "enter");
        let id = only_compact(&mut h);
        let state = compact_state(
            if matched { &id } else { "other" },
            CompactStatus::Succeeded,
        );
        reattach_undrawn(&mut h, advertising(snapshot(vec![], None, vec![]), state));
        h.present();
        assert_eq!(h.draft_text(), if matched { "" } else { "/compact" });
        let note =
            test_support::label(h.cx, "direct-agent-compact-note").expect("a single outcome");
        assert_eq!(note.contains("may have compacted"), !matched);
        assert!(h.sent().is_empty());
    }
}

/// A turn can appear after Compact started. Both stop shortcuts must
/// name the operation on the activity line, never that turn.
#[gpui::test]
fn compact_stop_precedes_an_overlapping_turn(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![], None, vec![]),
        compact_state("active", CompactStatus::Running),
    ));
    h.choose();
    h.send(turn_one_started());
    h.present();
    assert!(h.read(|v, _| v.transcript().turn().is_some()));
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Compacting…")
    );
    for key in ["escape", "ctrl-c"] {
        assert!(h.editor_focused());
        keys(h.cx, key);
        assert_eq!(
            h.sent(),
            [(
                DirectAgentInput::Stop {
                    target: StopTarget::Compact {
                        request_id: "active".into()
                    },
                },
                true
            )]
        );
        assert_eq!(
            test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
            Some("Stopping")
        );
    }
}

/// There is no turn clock during compaction. Count from the first press
/// even if the user tries again, and retire the warning with the operation.
#[gpui::test]
fn compact_stop_keeps_the_first_deadline(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    h.attach(advertising(
        snapshot(vec![], None, vec![]),
        compact_state("first", CompactStatus::Running),
    ));
    h.choose();
    assert!(h.editor_focused());
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Compacting…")
    );
    keys(h.cx, "escape");
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Stopping")
    );
    advance(h.cx, Duration::from_secs(9));
    keys(h.cx, "escape");
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Stopping")
    );
    advance(h.cx, Duration::from_secs(1));
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Still running · Restart ends it")
    );
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        "first",
        CompactStatus::Stopped,
    )));
    h.send(DirectAgentOutput::SessionMetaUpdated(compact_state(
        "next",
        CompactStatus::Running,
    )));
    assert_eq!(
        test_support::label(h.cx, ACTIVITY_LINE_ID).as_deref(),
        Some("Compacting…")
    );
}

/// The last capability survives link loss. Enter must explain the
/// disconnect even if a same-named agent command is the only row left.
#[gpui::test]
fn compact_explains_a_disconnected_enter(cx: &mut TestAppContext) {
    for collision in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        let mut meta = compact_menu();
        if !collision {
            meta.commands.clear();
        }
        h.attach(advertising(snapshot(vec![], None, vec![]), meta));
        h.choose();
        h.fake().drop_proven_link();
        settle(h.cx);
        assert!(h.read(|v, _| !v.is_live() && v.transcript().meta().compact_supported));
        assert!(h.editor_focused());
        h.type_in("/compact");
        h.present();
        assert_eq!(h.menu_open(), collision);
        keys(h.cx, "enter");
        assert_eq!(
            test_support::label(h.cx, REFUSAL_ID).as_deref(),
            Some(crate::direct_agent::view::NOT_CONNECTED_TEXT)
        );
        assert_eq!(h.draft_text(), "/compact");
        assert!(h.sent().is_empty());
    }
}

/// Reconnecting to the same conversation preserves an unanswered
/// operation's warning. Clear or Restart retires it even before a turn.
#[gpui::test]
fn compact_advice_belongs_to_one_conversation(cx: &mut TestAppContext) {
    for restart in [true, false] {
        let mut app = cx.new_app();
        let mut h = harness(&mut app);
        h.open_menu(compact_menu(), "/compact");
        keys(h.cx, "enter");
        let id = only_compact(&mut h);
        if restart {
            h.send(DirectAgentOutput::CompactRefused {
                request_id: id,
                text: "Answer outstanding requests.".into(),
            });
        }
        let fresh = || advertising(snapshot(vec![], None, vec![]), compact_menu());
        reattach_undrawn(&mut h, fresh());
        h.present();
        let note = test_support::label(h.cx, "direct-agent-compact-note")
            .expect("a refusal or lost reply");
        assert_eq!(note.contains("may have compacted"), !restart);
        reattach_undrawn(&mut h, fresh());
        h.present();
        assert_eq!(
            test_support::label(h.cx, "direct-agent-compact-note"),
            Some(note)
        );
        let mut replacement = fresh();
        if let DirectAgentOutput::Snapshot(next) = &mut replacement {
            if restart {
                next.run = FailedRun::Id([8; 16]);
            } else {
                next.conversation = 1;
            }
        }
        reattach_undrawn(&mut h, replacement);
        h.present();
        assert_eq!(test_support::label(h.cx, "direct-agent-compact-note"), None);
        assert_eq!(h.draft_text(), "/compact");
        assert!(h.sent().is_empty());
    }
}

/// Leave settings off the strip so the editor's key hint is observable too.
fn commands(names: &[&str]) -> SessionMeta {
    SessionMeta {
        commands: names.iter().map(|name| command(name, None)).collect(),
        ..SessionMeta::default()
    }
}

/// Keep the native ID distinct from the command text so a test cannot
/// accidentally pass by forwarding the typed label as authority.
fn live_permission() -> SessionMeta {
    use farhelm_proto::direct_agent::permissions::*;
    let mut meta = commands(&[]);
    meta.permissions = Some(Box::new(PermissionOffer {
        binding: Some(PermissionBinding {
            viewer: [1; 16],
            run: [2; 16],
            conversation: 3,
            revision: 4,
        }),
        scope: PermissionScope::NextTurn,
        choices: vec![PermissionChoice {
            id: "native".into(),
            name: "Full access".into(),
            explanation: Some("May edit any file".into()),
            risk: PermissionRisk::Unrestricted,
        }],
        current: None,
        pending: None,
        summary: Default::default(),

        restore_on_clear: None,
        clear_unavailable: None,
        unavailable: None,
    }));
    meta
}

/// An unsuccessful response or an unrelated success must leave the
/// command available for correction, without sending a prompt.
#[test]
fn permission_reply_must_confirm_this_request() {
    for status in [409, 200] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.open_menu(live_permission(), "/permission Full access");
            advance(h.cx, Duration::from_millis(500));
            h.present();
            keys(h.cx, "enter");
            let (id, _) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            h.helm
                .reply(id, status, Some(serde_json::json!("different")));
            settle(h.cx);
            h.present();
            assert_eq!(h.draft_text(), "/permission Full access");
            assert!(test_support::label(h.cx, REFUSAL_ID).is_some());
            assert!(h.sent().is_empty());
        });
    }
}

/// A permission reply names the command that failed. Unlike an unnamed
/// stream refusal, it has no transcript copy to fall back on after a restart.
#[test]
fn a_permission_refusal_survives_a_new_run() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(live_permission(), "/permission Full access");
        h.menu_stands_still();
        keys(h.cx, "enter");
        let (id, _) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        h.helm.reply(id, 409, Some(serde_json::json!("refused")));
        settle(h.cx);
        h.present();
        let reason = test_support::label(h.cx, REFUSAL_ID).expect("the command was refused");
        reattach_undrawn(
            &mut h,
            of_run(FailedRun::Id([8; 16]), snapshot(vec![], None, vec![])),
        );
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), Some(reason));
    });
}

/// A reconnect retires the command channel. An old answer cannot
/// clear the draft or silence the notice on the replacement viewer.
#[test]
fn permission_snapshot_before_reply_keeps_the_note() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(live_permission(), "/permission Full access");
        advance(h.cx, Duration::from_millis(500));
        h.present();
        keys(h.cx, "enter");
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        reattach_undrawn(
            &mut h,
            advertising(snapshot(vec![], None, vec![]), live_permission()),
        );
        h.present();
        h.helm.reply(id, 200, Some(body["request"].clone()));
        settle(h.cx);
        h.present();
        assert!(
            test_support::label(h.cx, crate::direct_agent::view::ACTION_NOTE_ID)
                .is_some_and(|words| words.contains("permission change"))
        );
        assert_eq!(h.draft_text(), "/permission Full access");
        assert!(h.sent().is_empty());
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.current = Some("native".into());
        offer.summary.source =
            farhelm_proto::direct_agent::permissions::PermissionEvidence::Reported;
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.present();
        assert_eq!(
            test_support::label(h.cx, crate::direct_agent::view::ACTION_NOTE_ID),
            None
        );
        assert_eq!(h.draft_text(), "/permission Full access");
    });
}

/// Saving an immediate change must never promise a turn boundary.
#[test]
fn permission_timing_depends_on_scope_and_dispatch() {
    use farhelm_proto::direct_agent::permissions::*;
    let mut offer = live_permission().permissions.unwrap();
    offer.pending = Some(PendingPermissionChange {
        request: [5; 16],
        choice: "native".into(),
        dispatched: false,
    });
    assert!(slash::next_turn(&offer));
    offer.scope = PermissionScope::Immediately;
    assert!(!slash::next_turn(&offer));
    offer.scope = PermissionScope::NextTurn;
    offer.pending.as_mut().unwrap().dispatched = true;
    assert!(!slash::next_turn(&offer));
}

/// An empty filter result keeps the evidence visible and cannot
/// authorize the first row by wrapping from an empty selection.
#[test]
fn permission_empty_filter_has_no_selected_row() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(live_permission(), "/permission nothing");
        h.present();
        assert!(h.menu_open());
        keys(h.cx, "down enter");
        assert!(h.helm.commands().is_empty());
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/permission nothing");
    });
}

/// The mode is still advertised while the agent is busy. A missing
/// binding must explain that wait on every route without running a prompt.
#[test]
fn permission_unavailable_explains_the_wait() {
    const REASON: &str = "Wait for the current turn to finish.";
    for route in ["typed", "slash", "strip"] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            let offer = meta.permissions.as_mut().unwrap();
            offer.binding = None;
            offer.unavailable = Some(REASON.into());
            if route == "strip" {
                h.attach(advertising(snapshot(vec![], None, vec![]), meta));
                h.choose();
                h.type_in("Keep this");
                h.present();
                let at =
                    h.cx.debug_bounds("direct-agent-setting-Permissions")
                        .unwrap()
                        .center();
                h.click_at(at);
            } else {
                h.open_menu(meta, "/permission Full access");
            }
            h.present();
            advance(h.cx, Duration::from_millis(500));
            h.present();
            if route == "typed" {
                keys(h.cx, "enter");
            } else {
                let prefix = if route == "strip" { "strip-" } else { "" };
                let row = format!("{prefix}{}-choice-permission-0--native", slash::MENU_ID);
                assert!(
                    test_support::frame(h.cx)
                        .iter()
                        .any(|node| node.element_id.as_deref() == Some(row.as_str())
                            && node.disabled)
                );
                h.click_row(&row);
            }
            h.present();
            // Disabled rows stay open with their explanation. An exact typed
            // command also needs a refusal at the editor.
            let id = match route {
                "strip" => "permission-evidence",
                "slash" => "direct-agent-pick-note",
                _ => REFUSAL_ID,
            };
            let note = test_support::label(h.cx, id).unwrap_or_default();
            assert!(note.contains(REASON), "{route}: {note}");
            assert!(h.helm.commands().is_empty());
            assert!(h.sent().is_empty());
        });
    }
}

/// The startup bypass overrides a mode's ordinary risk for both the
/// visible badge and its spoken explanation.
#[test]
fn permission_bypass_overrides_the_spoken_estimate() {
    let mut meta = live_permission();
    let offer = meta.permissions.as_mut().unwrap();
    offer.summary.launch_bypass = true;
    offer.choices[0].risk = farhelm_proto::direct_agent::permissions::PermissionRisk::Restricted;
    let rows = slash::entries(slash::query("/permission ").unwrap(), &meta);
    let words = rows[0]
        .permission_words(crate::host_text::HostSentence::new("bypass"))
        .unwrap()
        .accessible_name();
    assert!(words.contains("YOLO at launch"), "{words}");
    assert!(!words.contains("restricted access"), "{words}");
}

/// A launch bypass is independent of a later observation. The shield
/// and both menus must tell the user about both sources of risk.
#[test]
fn permission_bypass_keeps_observed_warning() {
    let mut offer = live_permission().permissions.unwrap();
    offer.summary.launch_bypass = true;
    offer.summary.observed_unrestricted = true;
    let warning = crate::permission::permission_warning(offer.summary, false).unwrap();
    assert!(
        warning.contains("YOLO observed") && warning.contains("Skip permissions"),
        "{warning}"
    );
    assert!(
        slash::permission_note(&offer)
            .accessible_name()
            .contains(warning)
    );
}

/// A restrictive current report cannot erase stronger evidence about
/// this run. Both permission menus use this accessible description.
#[test]
fn permission_note_preserves_each_shield_warning() {
    use farhelm_proto::direct_agent::permissions::*;
    let mut offer = live_permission().permissions.unwrap();
    offer.current = Some("read-only".into());
    for index in 0..5 {
        offer.summary = PermissionSummary {
            listed_generation: None,
            launch_bypass: index == 4,
            source: PermissionEvidence::Reported,
            risk: PermissionRisk::Restricted,
            observed_unrestricted: index == 0,
            accepted_unrestricted: index == 1,
            possible_bypass: index == 2,
            pending_elevation: index == 3,
        };
        let reason = crate::permission::permission_warning(offer.summary, false).unwrap();
        let note = slash::permission_note(&offer).accessible_name();
        assert!(
            note.contains(reason) && note.contains("read-only"),
            "{note}"
        );
    }
}

/// A blocked send or clear leaves the draft alone. Once the permission
/// command finishes, neither action should still appear to be blocked.
#[test]
fn permission_answer_retires_only_the_wait() {
    for draft in ["next message", "/clear"] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.open_menu(live_permission(), "/permission Full access");
            advance(h.cx, Duration::from_millis(500));
            h.present();
            keys(h.cx, "enter");
            let (id, body) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            h.replace_and_enter(draft);
            h.present();
            let note = if draft == "/clear" {
                CLEAR_REFUSAL_ID
            } else {
                REFUSAL_ID
            };
            assert!(
                test_support::label(h.cx, note)
                    .is_some_and(|words| words.contains("Wait for the permission change")),
                "{draft}"
            );
            h.helm.reply(id, 200, Some(body["request"].clone()));
            settle(h.cx);
            h.present();
            assert_eq!(test_support::label(h.cx, note), None);
            assert_eq!(h.draft_text(), draft);
            assert!(h.sent().is_empty());
        });
    }
}

/// A second Enter cannot resubmit the command or a prompt. Only the
/// matching acknowledgment consumes the unchanged slash draft.
#[test]
fn permission_waits_for_the_helm() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(live_permission(), "/permission Full access");
        advance(h.cx, Duration::from_millis(500));
        h.present();
        keys(h.cx, "enter enter");
        assert!(h.sent().is_empty());
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"]["choose"], "native");
        assert_eq!(
            h.read(|v, cx| v.draft(cx)).as_deref(),
            Some("/permission Full access")
        );
        // The stream can publish the saved choice before the HTTP reply.
        let mut meta = live_permission();
        meta.permissions
            .as_mut()
            .unwrap()
            .binding
            .as_mut()
            .unwrap()
            .revision += 1;
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.helm.reply(id, 200, Some(body["request"].clone()));
        settle(h.cx);
        h.present();
        assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
        assert!(h.read(|v, cx| v.draft(cx)).unwrap_or_default().is_empty());
    });
}

/// After Escape a completed label must show the offer again. An
/// acknowledgment arriving while the user writes cannot eat the edit.
#[test]
fn permission_reopens_before_consent() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(live_permission(), "/permission Full access");
        keys(h.cx, "escape enter");
        assert!(h.helm.commands().is_empty());
        h.present();
        assert!(test_support::drawn(h.cx, slash::MENU_ID));
        advance(h.cx, Duration::from_millis(500));
        keys(h.cx, "enter");
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        h.type_in("!");
        h.helm.reply(id, 200, Some(body["request"].clone()));
        settle(h.cx);
        assert_eq!(
            h.read(|v, cx| v.draft(cx)).as_deref(),
            Some("/permission Full access!")
        );
    });
}

/// Strip and slash disclose the same target and risk. The strip's
/// command has no claim on the ordinary message in the editor.
#[test]
fn permission_strip_keeps_the_message() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            live_permission(),
        ));
        h.choose();
        h.type_in("Keep this");
        h.present();
        let at =
            h.cx.debug_bounds("direct-agent-setting-Permissions")
                .unwrap()
                .center();
        h.rest_on(at);
        advance(h.cx, Duration::from_millis(300));
        h.present();
        assert!(h.editor_focused());
        assert_eq!(
            test_support::label(h.cx, "permission-keys").as_deref(),
            Some("Click to choose · /permission")
        );
        h.click_at(at);
        h.present();
        advance(h.cx, Duration::from_millis(500));
        h.present();
        assert!(
            test_support::label(h.cx, "permission-keys")
                .is_some_and(|s| s.contains("Enter Select"))
        );
        let row = format!("strip-{}-choice-permission-0--native", slash::MENU_ID);
        let words = test_support::label(h.cx, &row).unwrap();
        for part in [
            "Full access",
            "native",
            "Unrestricted",
            "Your next new prompt",
            "Expires on disconnect",
            "later turns",
        ] {
            assert!(words.contains(part), "{words}");
        }
        h.click_row(&row);
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"]["choose"], "native");
        h.helm.reply(id, 200, Some(body["request"].clone()));
        settle(h.cx);
        assert_eq!(h.read(|v, cx| v.draft(cx)).as_deref(), Some("Keep this"));
        assert!(h.sent().is_empty());
    });
}

/// Unlike ordinary command completion, an early Enter must wait for
/// a presented warning. No deferred activation may run on the next frame.
#[test]
fn permission_requires_a_fresh_enter_after_presentation() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            snapshot(vec![], None, vec![]),
            live_permission(),
        ));
        h.choose();
        h.type_in("/permission Full access");
        h.enter_before_next_frame();
        h.present();
        h.menu_stands_still();
        assert!(h.helm.commands().is_empty());
        assert!(h.sent().is_empty());
        keys(h.cx, "enter");
        test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
    });
}

/// Completing the command or a fragment must not grant anything. Even a
/// byte-identical label on a replacement offer needs a new selection.
#[test]
fn permission_tab_never_adopts_a_new_revision() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        h.open_menu(meta.clone(), "/per");
        keys(h.cx, "tab");
        h.present();
        h.menu_stands_still();
        assert_eq!(h.draft_text(), "/permission ");
        assert!(
            !test_support::label(h.cx, "permission-keys")
                .unwrap()
                .contains("Enter")
        );
        keys(h.cx, "enter");
        h.present();
        assert!(test_support::label(h.cx, REFUSAL_ID).is_some_and(|s| s.contains("arrow keys")));
        assert!(h.helm.commands().is_empty());
        h.type_in("Ful");
        h.present();
        h.menu_stands_still();
        keys(h.cx, "enter");
        assert!(h.helm.commands().is_empty());
        keys(h.cx, "tab");
        assert_eq!(h.draft_text(), "/permission Full access");
        h.present();
        h.menu_stands_still();
        meta.permissions
            .as_mut()
            .unwrap()
            .binding
            .as_mut()
            .unwrap()
            .revision += 1;
        meta.permissions.as_mut().unwrap().choices[0].id = "replacement".into();
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.present();
        assert!(!test_support::drawn(h.cx, slash::MENU_ID));
        assert!(
            test_support::label(h.cx, REFUSAL_ID).is_some_and(|s| s.contains("choices changed"))
        );
        keys(h.cx, "enter");
        h.present();
        h.menu_stands_still();
        assert!(test_support::drawn(h.cx, slash::MENU_ID));
        keys(h.cx, "enter");
        assert!(h.helm.commands().is_empty());
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/permission Full access");
        keys(h.cx, "down");
        h.present();
        h.menu_stands_still();
        keys(h.cx, "enter");
        let (_, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"]["choose"], "replacement");
    });
}

/// Both entry points must wait for the new highlight, even if the
/// second row already fit on screen. A repeat after the frame is shown
/// is still part of that first press.
#[test]
fn permission_fast_arrow_and_held_enter_need_a_new_press() {
    for strip in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            let offer = meta.permissions.as_mut().unwrap();
            let mut second = offer.choices[0].clone();
            second.id = "second".into();
            second.name = "Second".into();
            offer.choices.push(second);
            if strip {
                h.attach(advertising(snapshot(vec![], None, vec![]), meta));
                h.choose();
                h.present();
                let at =
                    h.cx.debug_bounds("direct-agent-setting-Permissions")
                        .unwrap()
                        .center();
                h.click_at(at);
            } else {
                h.open_menu(meta, "/permission ");
            }
            h.present();
            h.menu_stands_still();
            keyboard(&mut h, "down", false);
            keyboard(&mut h, "enter", false);
            h.present();
            h.menu_stands_still();
            assert!(h.helm.commands().is_empty(), "fast Enter on strip={strip}");
            keyboard(&mut h, "enter", true);
            assert!(h.helm.commands().is_empty(), "repeat on strip={strip}");
            keys(h.cx, "enter");
            let (_, body) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            assert_eq!(body["target"]["choose"], "second");
        });
    }
}

/// Scrolling away after an arrow pick hides its risk. Enter may bring
/// it back into view but only another press can authorize that choice.
#[test]
fn permission_arrow_does_not_authorize_an_offscreen_choice() {
    for (strip, partial) in [(false, true), (false, false), (true, true), (true, false)] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            let offer = meta.permissions.as_mut().unwrap();
            for i in 0..16 {
                let mut choice = offer.choices[0].clone();
                choice.id = format!("id-{i}");
                choice.name = format!("Choice {i}");
                offer.choices.push(choice);
            }

            let (menu, prefix) = if strip {
                h.attach(advertising(snapshot(vec![], None, vec![]), meta));
                h.choose();
                h.present();
                let at =
                    h.cx.debug_bounds("direct-agent-setting-Permissions")
                        .unwrap()
                        .center();
                h.click_at(at);
                ("prompt-setting-menu", "strip-")
            } else {
                h.open_menu(meta, "/permission ");
                (slash::MENU_ID, "")
            };
            h.present();
            keys(h.cx, "down");
            h.present();
            h.menu_stands_still();
            let selected = format!("{prefix}{}-choice-permission-0--id-0", slash::MENU_ID);
            let viewport = h.element_bounds(menu);
            let row = h.element_bounds(&selected);
            assert!(row.top() >= viewport.top() && row.bottom() <= viewport.bottom());
            // Take the warning out of view by a measured amount. The row
            // heights differ across the two controls and font backends.
            let delta = if partial {
                f32::from(viewport.top() - row.top()) - 12.
            } else {
                -800.
            };
            h.cx.simulate_event(wheel_at(viewport.center(), delta));
            h.present();
            h.menu_stands_still();
            let clipped = h.element_bounds(&selected);
            assert!(clipped.top() < viewport.top(), "{clipped:?} {viewport:?}");
            assert_eq!(clipped.bottom() > viewport.top(), partial);
            keys(h.cx, "enter");
            h.present();
            h.menu_stands_still();
            assert!(
                h.helm.commands().is_empty(),
                "strip={strip}, partial={partial}"
            );
            let revealed = h.element_bounds(&selected);
            assert!(
                revealed.top() >= viewport.top() - px(0.5)
                    && revealed.bottom() <= viewport.bottom() + px(0.5),
                "{revealed:?} {viewport:?}"
            );
            keys(h.cx, "enter");
            let (_, body) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            assert_eq!(body["target"]["choose"], "id-0");
        });
    }
}

/// A native ID can resemble a different row's display name. Typed
/// consent uses the whole label only. Tab and explicit picks keep
/// the original ID, and a newer offer cannot inherit the pick.
#[test]
fn permission_names_require_an_exact_unique_label_and_live_identity() {
    use farhelm_proto::direct_agent::permissions::*;
    use slash::Run;
    let binding = PermissionBinding {
        viewer: [1; 16],
        run: [2; 16],
        conversation: 3,
        revision: 4,
    };
    let mut meta = commands(&["permission"]);
    assert!(matches!(slash::typed("/permission", &meta), Run::Refuse(_)));
    let rows = slash::entries(slash::query("/permission").unwrap(), &meta);
    assert!(matches!(
        rows.as_slice(),
        [Entry::Builtin(Builtin::Permission), Entry::Agent { .. }]
    ));
    assert_eq!(rows[1].run(&meta), Run::Prompt("/permission".into()));
    meta.permissions = Some(Box::new(PermissionOffer {
        binding: Some(binding),
        scope: PermissionScope::NextTurn,
        choices: [
            ("full", "Full access"),
            ("approve", "Accept edits"),
            ("other", "Accept edits"),
        ]
        .into_iter()
        .map(|(id, name)| PermissionChoice {
            id: id.into(),
            name: name.into(),
            explanation: None,
            risk: PermissionRisk::Unknown,
        })
        .collect(),
        current: None,
        pending: None,
        summary: Default::default(),

        restore_on_clear: None,
        clear_unavailable: None,
        unavailable: None,
    }));
    for name in [
        "full",
        "Full acc",
        "Accept edits",
        "Full  access",
        "\"Full access\"",
        "1",
    ] {
        assert!(
            matches!(
                slash::typed(&format!("/permission {name}"), &meta),
                Run::Refuse(_)
            ),
            "{name}"
        );
    }
    assert_eq!(
        slash::typed("/permission   FULL access  ", &meta),
        Run::Permission {
            binding,
            id: "full".into()
        }
    );
    let rows = slash::entries(slash::query("/permission edits").unwrap(), &meta);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].completion(), "/permission Accept edits");
    assert_eq!(
        rows[1].run(&meta),
        Run::Permission {
            binding,
            id: "other".into()
        }
    );
    meta.permissions
        .as_mut()
        .unwrap()
        .binding
        .as_mut()
        .unwrap()
        .revision += 1;
    assert!(!rows[1].offered(&meta));
    assert!(matches!(rows[1].run(&meta), Run::Refuse(_)));
}

impl Harness<'_> {
    /// Show the menu over an idle conversation so a mistaken /clear would actually run.
    pub(super) fn open_menu(&mut self, meta: SessionMeta, draft: &str) {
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

/// The action has to precede the agent's words, since the description alone can fill the window.
/// Hovering either row discloses its complete escaped text, even if the menu cuts it short.
#[test]
fn agent_command_help_names_the_action_before_the_escaped_command() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = commands(&["read"]);
        let body = "Compare the plans. ".repeat(150);
        meta.commands.push(command(
            "review",
            Some(&format!("{body}end\u{200b}\u{202e}")),
        ));
        h.open_menu(meta, "/re");
        let action = "Send this command to the agent as a prompt";
        assert_eq!(
            h.hover_help(&agent_row("read")),
            format!("{action}\n\n/read")
        );
        assert_eq!(
            h.hover_help(&agent_row("review")),
            format!("{action}\n\n/review — {body}end<U+200B><U+202E>")
        );
        let detail = h.only_line("direct-agent-slash-command-review-help");
        assert!(detail.text.contains("end<U+200B><U+202E>"));
        assert!(
            detail.bounds.size.height
                > crate::theme::metrics::TOOLTIP_LINE_HEIGHT
                    * crate::theme::metrics::TOOLTIP_MAX_LINES as f32
        );
        let first = h.only_line("direct-agent-slash-command-review-action");
        assert_eq!(first.text, action);
        assert_eq!(first.visible_bounds, first.bounds);
        assert!(first.bounds.bottom() <= detail.bounds.top());
    });
}

/// Both descriptions exceed the eight-line cap. Even the shorter command name leaves enough
/// text to exercise the full height of the highlighted row.
fn long_commands() -> SessionMeta {
    let description = "Review each change against the plan. ".repeat(90);
    SessionMeta {
        commands: ["read", "review"]
            .map(|name| command(name, Some(&description)))
            .into(),
        ..SessionMeta::default()
    }
}

/// A keyboard user gets eight lines on the highlight while other rows stay compact. Measure
/// the row itself as well as the text so a clipped but still oversized row can't pass.
#[test]
fn only_the_highlighted_agent_command_wraps() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(long_commands(), "/re");
        for (current, other) in [("read", "review"), ("review", "read")] {
            let row = agent_row(current);
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/re")),
                Some(row.clone())
            );
            let tall = h.element_bounds(&row);
            let short = h.element_bounds(&agent_row(other));
            let nodes = test_support::frame(h.cx);
            let words = |id: &str| {
                crate::session_list::tests::texts_within(&nodes, id)
                    .into_iter()
                    .find(|line| line.text.starts_with('/'))
                    .unwrap()
            };
            let single = words(&agent_row(other));
            let wrapped = words(&row);
            let cap = single.bounds.size.height * crate::theme::metrics::TOOLTIP_MAX_LINES as f32;
            assert_eq!(wrapped.bounds.size.height, cap);
            assert!(wrapped.text.ends_with('…'));
            let extra = cap - single.bounds.size.height;
            assert!(
                (tall.size.height - short.size.height - extra).abs() <= px(1.),
                "{tall:?} vs {short:?}"
            );
            if current == "read" {
                assert!(h.editor_focused());
                keys(h.cx, "down");
                h.present();
            }
        }
    });
}

/// Down can put the second command under the first one's center without moving the menu.
/// The same click must do nothing before presentation and send the second command afterwards.
#[test]
fn a_click_waits_for_the_wrapped_highlight_to_be_shown() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        // Keep both commands fully visible in both layouts. A scroll would reject the click
        // independently of the change in the rows' bounds. Equal-width names keep the line count equal.
        let description = "Review each change against the plan. ".repeat(4);
        let mut meta = commands(&["read1", "read2"]);
        for entry in &mut meta.commands {
            entry.description = Some(description.clone());
        }
        h.open_menu(meta, "/re");
        h.menu_stands_still();
        let before = h.element_bounds(slash::MENU_ID);
        let at = h.element_bounds(&agent_row("read1")).center();
        assert!(before.contains(&at));
        assert_eq!(h.read(|v, _| v.presented_in_view("/re")).unwrap().len(), 2);
        assert!(h.editor_focused());
        h.cx.simulate_keystrokes("down");
        settle(h.cx);
        assert_eq!(h.element_bounds(slash::MENU_ID), before);
        assert!(h.element_bounds(&agent_row("read2")).contains(&at));
        assert_eq!(h.read(|v, _| v.drawn_in_view("/re")).unwrap().len(), 2);
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/re")),
            Some(agent_row("read1"))
        );
        h.cx.simulate_click(at, Modifiers::none());
        settle(h.cx);
        assert!(h.sent().is_empty());
        assert_eq!(h.draft_text(), "/re");
        h.present();
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/re")),
            Some(agent_row("read2"))
        );
        h.cx.simulate_click(at, Modifiers::none());
        settle(h.cx);
        assert_eq!(h.sent(), [send_prompt("/read2")]);
    });
}

/// A row that fit near the bottom as a single line can overflow when Down highlights it.
/// The scroller must reveal the newly laid-out row, including its last line.
#[test]
fn the_bottom_command_scrolls_into_view_as_it_wraps() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = commands(&["r1", "r2", "r3", "r4"]);
        meta.commands
            .push(command("review", Some(&"Review the plan. ".repeat(40))));
        h.open_menu(meta, "/r");
        assert!(h.editor_focused());
        keys(h.cx, "down down down");
        h.present();
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/r")),
            Some(agent_row("r4"))
        );
        let id = agent_row("review");
        let before = h.element_bounds(&id);
        let initial = h.element_bounds(slash::MENU_ID);
        assert!(before.top() >= initial.top() && before.bottom() <= initial.bottom());
        keys(h.cx, "down");
        h.present();
        let row = h.element_bounds(&id);
        let list = h.element_bounds(slash::MENU_ID);
        assert!(before.size.height < row.size.height);
        // The popover itself grows upward. Only a change relative to its top proves scrolling.
        assert!(before.top() - initial.top() + row.size.height > list.size.height);
        assert!(
            row.top() >= list.top() && row.bottom() <= list.bottom(),
            "{row:?} in {list:?}"
        );
        assert_eq!(h.read(|v, _| v.presented_highlight("/r")), Some(id));
    });
}

/// A wrapped default taller than the viewport has to be usable on the first Enter. Exercise
/// the top-edge exception without an arrow pick, which would run even a wholly offscreen row.
#[test]
fn an_oversized_agent_command_runs_on_the_first_enter() {
    for foot in [false, true] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            h.open_menu(long_commands(), "/");
            let below = below_menu(&mut h);
            let room = slash::MENU_MIN_ROOM + if foot { slash::MENU_FOOT_HEIGHT } else { 0. };
            h.resize(below + room);
            assert!(h.editor_focused());
            h.type_in("re");
            h.present();
            assert_eq!(menu_room(&mut h), room);
            assert_eq!(h.has_element(MENU_HINT_ID), foot);
            let list = h.element_bounds(slash::MENU_ID);
            let id = agent_row("read");
            assert_eq!(
                h.read(|v, _| v.presented_highlight("/re")),
                Some(id.clone())
            );
            let row = h.element_bounds(&id);
            assert!(row.size.height > list.size.height);
            assert!(
                (row.top() - list.top()).abs() <= px(0.5),
                "{row:?} in {list:?}"
            );
            let pill = h.only_line(&slash::origin_pill_id(&id));
            assert_eq!(pill.visible_bounds, pill.bounds);
            keys(h.cx, "enter");
            assert_eq!(h.sent(), [send_prompt("/read")]);
        });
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

/// An unavailable restoration can become available between keystrokes.
/// Neither Tab nor the frozen command list may leave a dead choice behind.
#[test]
fn permission_clear_refreshes_after_work_ends() {
    for (tab, reconnect) in [(false, false), (true, false), (true, true)] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            let offer = meta.permissions.as_mut().unwrap();
            offer.restore_on_clear = Some(offer.choices[0].clone());
            let mut busy = meta.clone();
            let old = busy.permissions.as_mut().unwrap();
            old.binding = None;
            old.unavailable = Some("Wait for the agent.".into());
            old.clear_unavailable = Some("Not cleared yet.".into());
            h.open_menu(busy, if tab { "/cle" } else { "/clear" });
            if tab {
                keys(h.cx, "tab");
                h.present();
            }
            h.menu_stands_still();
            keys(h.cx, "enter");
            h.present();
            assert_eq!(
                test_support::label(h.cx, REFUSAL_ID).as_deref(),
                Some("Not cleared yet.")
            );
            assert!(h.helm.commands().is_empty());
            if !tab {
                // Something else can take over without ever freeing either action.
                let mut other = meta.clone();
                let offer = other.permissions.as_mut().unwrap();
                offer.binding = None;
                offer.unavailable = Some("Wait for the agent.".into());
                offer.clear_unavailable = Some("Not cleared yet, for another reason.".into());
                h.send(DirectAgentOutput::SessionMetaUpdated(other));
                h.present();
                assert_eq!(test_support::label(h.cx, REFUSAL_ID), None);
            }
            if reconnect {
                reattach_undrawn(&mut h, advertising(snapshot(vec![], None, vec![]), meta));
            } else {
                h.send(DirectAgentOutput::SessionMetaUpdated(meta));
            }
            h.present();
            assert_eq!(h.draft_text(), "/clear", "tab {tab}, reconnect {reconnect}");
            keys(h.cx, "enter");
            h.present();
            h.menu_stands_still();
            assert!(h.menu_open(), "tab {tab}, reconnect {reconnect}");
            assert!(h.helm.commands().is_empty());
            keys(h.cx, "enter");
            let sent = h.helm.commands();
            assert_eq!(sent.len(), 1, "tab {tab}, reconnect {reconnect}");
            assert_eq!(sent[0].method, farhelm_helm_client::Method::Post);
            assert_eq!(sent[0].path, "/api/sessions/s1/permissions");
            assert_eq!(sent[0].body.as_ref().unwrap()["target"], "restore_on_clear");
            assert!(h.sent().is_empty());
        });
    }
}

/// Escape leaves the text in place. A typed clear cannot authorize
/// restoring Full access while its disclosure is no longer on screen.
#[test]
fn permission_clear_reopens_after_escape_before_restoring_full_access() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.current = Some("read-only".into());
        offer.restore_on_clear = Some(offer.choices[0].clone());
        h.open_menu(meta, "/clear");
        keys(h.cx, "escape");
        h.present();
        assert!(!test_support::drawn(h.cx, slash::MENU_ID));
        keys(h.cx, "enter");
        h.present();
        h.menu_stands_still();
        assert!(h.helm.commands().is_empty());
        assert!(h.sent().is_empty());
        assert!(
            test_support::label(h.cx, "direct-agent-slash-clear")
                .is_some_and(|text| text.contains("Permissions return to Full access"))
        );
        keys(h.cx, "enter");
        let (_, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"], "restore_on_clear");
        assert!(h.sent().is_empty());
    });
}

/// Returning to broader launch permissions is itself a grant. A fast
/// Enter may reveal the restoration, but only a fresh press may send it.
#[test]
fn permission_clear_requires_the_restoration_to_be_shown() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.current = Some("read-only".into());
        offer.restore_on_clear = Some(offer.choices[0].clone());
        h.attach(advertising(snapshot(vec![], None, vec![]), meta));
        h.choose();
        h.type_in("/clear");
        h.enter_before_next_frame();
        h.present();
        h.menu_stands_still();
        assert!(h.helm.commands().is_empty());
        assert!(h.sent().is_empty());
        keys(h.cx, "enter");
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"], "restore_on_clear");
        assert!(h.sent().is_empty());

        // The event stream can beat the HTTP receipt. A late receipt
        // must not start holding prompts for a clear that already failed.
        h.send(DirectAgentOutput::ClearRefused {
            text: "Could not start a new conversation.".into(),
        });
        h.present();
        h.helm.reply(id, 200, Some(body["request"].clone()));
        settle(h.cx);
        h.present();
        h.replace_and_enter("next");
        assert_eq!(h.sent(), [send_prompt("next")]);
    });
}

/// Background work holds back a new choice but not `/clear`. The row must send the restoration even though every
/// permission choice is unavailable.
#[test]
fn permission_clear_goes_ahead_while_choices_wait() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.restore_on_clear = Some(offer.choices[0].clone());
        offer.unavailable = Some("Wait for Codex to finish.".into());
        h.open_menu(meta, "/clear");
        h.menu_stands_still();
        keys(h.cx, "enter");
        let (_, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"], "restore_on_clear");
    });
}

/// The key line is an instruction. With several choices and none picked Tab does nothing, so the line can't offer it.
#[test]
fn permission_keys_offer_tab_only_when_it_completes() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let choices = &mut meta.permissions.as_mut().unwrap().choices;
        let mut other = choices[0].clone();
        other.id = "read".into();
        other.name = "Read-only".into();
        choices.push(other);
        h.open_menu(meta, "/permission ");
        h.menu_stands_still();
        let tab = |h: &mut Harness<'_>| {
            test_support::label(h.cx, "permission-keys")
                .unwrap()
                .contains("Tab")
        };
        assert!(!tab(&mut h));
        keys(h.cx, "tab");
        assert_eq!(h.draft_text(), "/permission ");
        keys(h.cx, "down");
        h.present();
        assert!(tab(&mut h));
        keys(h.cx, "tab");
        assert_eq!(h.draft_text(), "/permission Read-only");
    });
}

/// A report can confirm the setting while the user reads why it can't change yet. Nothing in the menu could act before
/// or after, so closing it would only take the text away. Once a choice becomes available the menu has to close.
#[test]
fn an_open_permission_menu_takes_new_evidence_while_unavailable() {
    use farhelm_proto::direct_agent::permissions::PermissionEvidence;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let live = live_permission();
        let mut meta = live.clone();
        let offer = meta.permissions.as_mut().unwrap();
        offer.binding = None;
        offer.unavailable = Some("Wait for the current turn.".into());
        offer.current = Some("native".into());
        offer.summary.source = PermissionEvidence::Accepted;
        h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
        h.choose();
        h.present();
        let at =
            h.cx.debug_bounds("direct-agent-setting-Permissions")
                .unwrap()
                .center();
        h.click_at(at);
        h.present();
        let note = |h: &mut Harness<'_>| test_support::label(h.cx, "permission-evidence");
        assert!(note(&mut h).is_some_and(|s| s.contains("Last accepted choice was Full access")));
        meta.permissions.as_mut().unwrap().summary.source = PermissionEvidence::Reported;
        h.send(DirectAgentOutput::SessionMetaUpdated(meta));
        h.present();
        assert!(note(&mut h).is_some_and(|s| s.contains("Agent reported Full access")));
        h.send(DirectAgentOutput::SessionMetaUpdated(live));
        h.present();
        assert_eq!(note(&mut h), None);
    });
}

/// When a permission change's reply arrives, relative to the reconnect that has to report on it.
#[derive(Clone, Copy, Debug)]
enum ReplyAt {
    BeforeBreak,
    BeforeSnapshot,
    AfterSnapshot,
}

/// A refusal is the whole answer when the host turns down a permission change before starting it. No stream event
/// follows, so a reconnect must not suggest that the change may still have happened, whichever comes first. Any other
/// reply leaves the outcome open, and then the reconnect has to say so.
#[test]
fn only_a_refusal_settles_a_permission_change_across_a_reconnect() {
    use ReplyAt::*;
    for restore in [true, false] {
        for (status, reply, at, settled) in [
            (409, "refused", BeforeBreak, true),
            (409, "refused", BeforeSnapshot, true),
            (409, "refused", AfterSnapshot, true),
            (503, "The host is busy.", BeforeBreak, true),
            (504, "The host hasn't confirmed it.", BeforeBreak, false),
            (500, "The host didn't confirm it.", BeforeBreak, false),
            (500, "The host didn't confirm it.", AfterSnapshot, false),
            (200, "another request", BeforeBreak, false),
        ] {
            permission_change_across_a_reconnect(restore, status, reply, at, settled);
        }
    }
}

/// One case of [`only_a_refusal_settles_a_permission_change_across_a_reconnect`]. A late refusal must also show its
/// words, since it takes away the only line about the change.
fn permission_change_across_a_reconnect(
    restore: bool,
    status: u16,
    reply: &str,
    at: ReplyAt,
    settled: bool,
) {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let case = format!("restore {restore}, {status}, {at:?}");
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.current = Some("read-only".into());
        offer.restore_on_clear = Some(offer.choices[0].clone());
        let draft = if restore {
            "/clear"
        } else {
            "/permission Full access"
        };
        h.open_menu(meta.clone(), draft);
        h.menu_stands_still();
        keys(h.cx, "enter");
        let (id, body) = test_support::one_command(
            &mut h.helm,
            farhelm_helm_client::Method::Post,
            "/api/sessions/s1/permissions",
        );
        assert_eq!(body["target"] == "restore_on_clear", restore, "{case}");
        // The choice is not in force yet, so the snapshot itself settles nothing.
        meta.permissions.as_mut().unwrap().current = None;
        let same = advertising(snapshot(vec![], None, vec![]), meta);
        let answer = Some(serde_json::json!(reply));
        match at {
            ReplyAt::BeforeBreak => {
                h.helm.reply(id, status, answer);
                settle(h.cx);
                h.present();
                assert!(test_support::label(h.cx, REFUSAL_ID).is_some(), "{case}");
                reattach_undrawn(&mut h, same);
            }
            ReplyAt::BeforeSnapshot => {
                h.fake().drop_proven_link();
                settle(h.cx);
                h.helm.reply(id, status, answer);
                settle(h.cx);
                h.attach(same);
            }
            ReplyAt::AfterSnapshot => {
                reattach_undrawn(&mut h, same);
                h.present();
                assert!(action_note(&mut h).is_some(), "{case}");
                h.helm.reply(id, status, answer);
                settle(h.cx);
                h.present();
                assert_eq!(
                    test_support::label(h.cx, REFUSAL_ID).is_some(),
                    settled,
                    "{case}"
                );
            }
        }
        h.present();
        let doubt = if restore {
            "/clear may not have gone through."
        } else {
            "The permission change may not have gone through. Check Permissions."
        };
        assert_eq!(
            action_note(&mut h).as_deref(),
            (!settled).then_some(doubt),
            "{case}"
        );
    });
}

fn action_note(h: &mut Harness) -> Option<String> {
    test_support::label(h.cx, crate::direct_agent::view::ACTION_NOTE_ID)
}

/// The host can refuse a second clear while the first may still have happened. The refusal answers only the one it
/// names, so a reconnect still has to ask about the first.
#[test]
fn a_refused_clear_leaves_an_earlier_one_in_doubt() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.restore_on_clear = Some(offer.choices[0].clone());
        h.open_menu(meta.clone(), "/clear");
        for status in [504, 409] {
            h.present();
            h.menu_stands_still();
            keys(h.cx, "enter");
            let (id, _) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            h.helm.reply(id, status, Some(serde_json::json!("no")));
            settle(h.cx);
        }
        reattach_undrawn(&mut h, advertising(snapshot(vec![], None, vec![]), meta));
        h.present();
        assert_eq!(
            action_note(&mut h).as_deref(),
            Some("/clear may not have gone through.")
        );
    });
}

/// A choice whose reply was lost must not come back as a doubt once a later choice is confirmed, or once a new
/// conversation has started with the launch permissions. Neither can still be waiting for the first one.
#[test]
fn a_newer_choice_or_conversation_settles_an_earlier_one() {
    for newer in [true, false] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let meta = live_permission();
            h.open_menu(meta.clone(), "/permission Full access");
            for status in [504, 200].into_iter().take(1 + usize::from(newer)) {
                h.present();
                h.menu_stands_still();
                keys(h.cx, "enter");
                let (id, body) = test_support::one_command(
                    &mut h.helm,
                    farhelm_helm_client::Method::Post,
                    "/api/sessions/s1/permissions",
                );
                h.helm.reply(id, status, Some(body["request"].clone()));
                settle(h.cx);
            }
            let mut next = snapshot(vec![], None, vec![]);
            if !newer && let DirectAgentOutput::Snapshot(snapshot) = &mut next {
                snapshot.conversation = 1;
            }
            reattach_undrawn(&mut h, advertising(next, meta));
            h.present();
            assert_eq!(action_note(&mut h), None, "newer choice {newer}");
        });
    }
}

/// Voice upload can finish while a different viewer is changing modes.
/// The recording and the draft must survive both the wait and its end.
#[gpui::test]
fn permission_switch_holds_voice_and_editor_input(cx: &mut TestAppContext) {
    use farhelm_proto::direct_agent::permissions::*;
    let mut h = harness(cx);
    let mut meta = live_permission();
    let offer = meta.permissions.as_mut().unwrap();
    offer.scope = PermissionScope::Immediately;
    h.attach(advertising(snapshot(vec![], None, vec![]), meta.clone()));
    h.choose();
    let upload = h.voice_upload("Listen");
    meta.permissions.as_mut().unwrap().pending = Some(PendingPermissionChange {
        request: [8; 16],
        choice: "native".into(),
        dispatched: true,
    });
    h.send(DirectAgentOutput::SessionMetaUpdated(meta.clone()));
    upload.answer(Ok("/srv/voice-1.wav".into()));
    h.present();
    keys(h.cx, "enter");
    assert!(h.sent().is_empty());
    meta.permissions.as_mut().unwrap().pending = None;
    h.send(DirectAgentOutput::SessionMetaUpdated(meta));
    h.present();
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "Listen");
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/voice-1.wav"]);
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
        test_support::label(h.cx, MENU_HINT_ID).as_deref(),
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

/// An agent that reports its settings used to leave no room for the menu's keys. Even with
/// queued prompts, the settings and count stay on the strip and the menu shows its own keys.
#[test]
fn a_full_strip_leaves_the_menus_keys_visible() {
    use crate::direct_agent::view::prompt_strip::QUEUED_ID;
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.attach(advertising(
            holding(snapshot(vec![], turn_one(), vec![]), &["waiting"]),
            settings(),
        ));
        h.choose();
        assert!(h.editor_focused());
        h.type_in("/");
        h.present();
        assert_eq!(h.settings_shown().len(), 3);
        assert_eq!(h.only_line(QUEUED_ID).text.as_ref(), "1 queued");
        assert!(!h.has_element(HINT_ID));
        assert!(h.highlighted().is_some());
        assert_eq!(
            test_support::label(h.cx, MENU_HINT_ID).as_deref(),
            Some(SLASH_KEYS_TEXT)
        );
        let keys = h.only_line(MENU_HINT_ID);
        assert_eq!(keys.text.as_ref(), SLASH_KEYS_TEXT);
        assert!(keys.visible_bounds.top() >= h.element_bounds(slash::MENU_ID).bottom());
        assert_eq!(keys.visible_bounds.size, keys.bounds.size);
    });
}

/// A permission offer has stricter activation rules. Only its own line may advertise keys,
/// and while the modes are unavailable even that line must be absent.
#[test]
fn permission_never_repeats_the_menus_keys() {
    for available in [true, false] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            if !available {
                let offer = meta.permissions.as_mut().unwrap();
                offer.binding = None;
                offer.unavailable = Some("Wait for the current turn.".into());
            }
            h.open_menu(meta, "/permission Full access");
            assert!(h.has_element("direct-agent-pick-note"));
            assert_eq!(h.has_element("permission-keys"), available);
            assert!(!h.has_element(MENU_HINT_ID));
            assert!(!h.has_element(HINT_ID));
        });
    }
}

/// Compact panes lose some editor padding. Measure after that change so we can vary just
/// the room above the menu anchor, independent of how many settings are on the strip.
fn below_menu(h: &mut Harness<'_>) -> f32 {
    let compact = PANE.1 - menu_room(h) + 90.;
    h.resize(compact);
    compact - menu_room(h)
}

/// Check the premise against the pane's actual placement, including the window's title bar.
fn menu_room(h: &mut Harness<'_>) -> f32 {
    let anchor = test_support::bounds(h.cx, slash::ANCHOR_ID);
    let area =
        h.cx.update(|window, _| crate::desktop::linux_title_bar::content_area(window));
    f32::from(crate::layers::room_above_in(anchor, area))
}

/// The foot must never push the selected row out of Enter's reach. Check actual clearance
/// at both cutoffs, including the first height at which the foot and row fit together.
#[test]
fn the_menu_foot_leaves_room_for_a_whole_row() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.open_menu(settings(), "/model ");
        let row = choice_row("neon");
        assert_eq!(
            h.read(|v, _| v.presented_highlight("/model ")),
            Some(row.clone())
        );
        let below = below_menu(&mut h);
        let minimum = slash::MENU_MIN_ROOM;
        let both = minimum + slash::MENU_FOOT_HEIGHT;
        for height in [minimum, both - 1., both] {
            h.resize(below + height);
            h.present();
            assert_eq!(menu_room(&mut h), height);
            let list = h.element_bounds(slash::MENU_ID);
            let choice = h.element_bounds(&row);
            assert!(
                choice.top() >= list.top() && choice.bottom() <= list.bottom(),
                "{choice:?} in {list:?}"
            );
            assert!(
                h.read(|v, _| v.presented_in_view("/model "))
                    .unwrap()
                    .contains(&row)
            );
            assert_eq!(h.has_element(MENU_HINT_ID), height == both);
            assert_eq!(h.has_element(slash::MENU_MORE_ID), height == both);
            assert!(!h.has_element(HINT_ID));
        }
    });
}

/// Giving up the keys and count buys nothing when even the entire menu can't show the
/// restoring /clear in full. The ordinary commands beside it still have room for both.
#[test]
fn an_oversized_restore_keeps_the_foot_for_other_commands() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        let mut meta = live_permission();
        let offer = meta.permissions.as_mut().unwrap();
        offer.current = Some("read-only".into());
        offer.choices[0].name = "Full access to every folder on this machine ".repeat(5);
        offer.restore_on_clear = Some(offer.choices[0].clone());
        h.open_menu(meta, "/");
        let room = slash::MENU_MIN_ROOM + slash::MENU_FOOT_HEIGHT;
        let below = below_menu(&mut h);
        h.resize(below + room);
        h.present();
        assert_eq!(menu_room(&mut h), room);
        assert!(h.element_bounds("direct-agent-slash-clear").size.height > px(room));
        assert!(
            h.element_bounds("direct-agent-slash-model").size.height
                <= px(slash::MENU_MIN_ROOM - 2.)
        );
        assert!(h.has_element(MENU_HINT_ID));
        assert!(h.has_element(slash::MENU_MORE_ID));
    });
}

/// Enter must see the whole permission disclosure before acting. When the room would take
/// a compact row and a foot but only the disclosure, the foot must give way to the disclosure.
#[test]
fn the_foot_cannot_displace_a_permission_disclosure() {
    for draft in ["/permission Full access", "/clear"] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let mut h = harness(cx);
            let mut meta = live_permission();
            if draft == "/clear" {
                let offer = meta.permissions.as_mut().unwrap();
                offer.current = Some("read-only".into());
                offer.choices[0].name = "Full access to every folder on this machine".into();
                offer.restore_on_clear = Some(offer.choices[0].clone());
            }
            h.open_menu(meta, draft);
            let row = h.read(|v, _| v.presented_highlight(draft)).unwrap();
            let height = f32::from(h.element_bounds(&row).size.height);
            let room = (height + 4.).max(slash::MENU_MIN_ROOM + slash::MENU_FOOT_HEIGHT);
            assert!(
                height + slash::MENU_FOOT_HEIGHT > room,
                "{draft} row must wrap"
            );
            let below = below_menu(&mut h);
            h.resize(below + room);
            h.present();
            assert_eq!(menu_room(&mut h), room);
            assert!(h.element_bounds(slash::MENU_ID).size.height >= px(height));
            assert!(!h.has_element(MENU_HINT_ID));

            // The heading can leave the row partly below the fold. The first Enter in
            // that case may only scroll. A second one must work once the row is visible.
            h.menu_stands_still();
            if !h
                .read(|v, _| v.presented_in_view(draft))
                .unwrap()
                .contains(&row)
            {
                keys(h.cx, "enter");
                h.present();
                h.menu_stands_still();
                assert!(h.helm.commands().is_empty());
            }
            assert!(
                h.read(|v, _| v.presented_in_view(draft))
                    .unwrap()
                    .contains(&row)
            );
            assert!(h.editor_focused());
            keys(h.cx, "enter");
            let (_, body) = test_support::one_command(
                &mut h.helm,
                farhelm_helm_client::Method::Post,
                "/api/sessions/s1/permissions",
            );
            if draft == "/clear" {
                assert_eq!(body["target"], "restore_on_clear");
            } else {
                assert_eq!(body["target"]["choose"], "native");
            }
        });
    }
}

/// A fixed total would keep saying there was more even after the last row came into view.
/// Check the painted count against the commands below the fold and reach the end by wheel and keyboard.
#[test]
fn the_menu_counts_down_to_the_last_line() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let mut h = harness(cx);
        h.thirty_commands_listed();
        let hint = h.element_bounds(MENU_HINT_ID);
        let list = h.element_bounds(slash::MENU_ID);
        let last = "direct-agent-slash-command-clcmd29";
        assert!(h.element_bounds(last).bottom() > list.bottom());
        let count = |h: &mut Harness<'_>| {
            let line = h.only_line(slash::MENU_MORE_ID);
            assert!(line.visible_bounds.top() >= list.bottom());
            assert!(line.visible_bounds.left() > hint.right());
            let count = line
                .text
                .strip_suffix(" more lines")
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert_eq!(
                test_support::label(h.cx, slash::MENU_MORE_ID),
                Some(format!("Commands: {count} more lines"))
            );
            // All commands are one line. Allow for a section heading at the boundary.
            let below = test_support::frame(h.cx)
                .iter()
                .filter(|node| {
                    node.role == Some(gpui::Role::ListBoxOption)
                        && node.bounds.bottom() > list.bottom() + px(1.)
                })
                .count();
            assert!(
                count.abs_diff(below) <= 1,
                "{count} lines for {below} commands"
            );
            count
        };
        let before = count(&mut h);
        h.wheel_menu(-100.);
        h.present();
        let after = count(&mut h);
        assert!(after > 0 && after < before, "{before} then {after}");
        h.wheel_menu(-5000.);
        h.present();
        let row = h.element_bounds(last);
        assert!(row.top() >= list.top() && row.bottom() <= list.bottom());
        assert!(!h.has_element(slash::MENU_MORE_ID));
        assert_eq!(h.element_bounds(slash::MENU_ID), list);
        assert_eq!(h.element_bounds(MENU_HINT_ID).origin, hint.origin);

        // Up wraps to the last row but can leave the list's bottom padding offscreen.
        h.wheel_menu(5000.);
        h.present();
        assert!(h.has_element(slash::MENU_MORE_ID));
        assert!(h.editor_focused());
        keys(h.cx, "up");
        h.present();
        let row = h.element_bounds(last);
        assert!(row.top() >= list.top() && row.bottom() <= list.bottom());
        assert!(!h.has_element(slash::MENU_MORE_ID));
    });
}

/// With no highlight, the hint should offer Escape and leave out Enter and Tab.
/// Otherwise the user could expect those keys to act on the visible namesake.
#[gpui::test]
fn the_key_hint_offers_only_escape_without_a_highlight(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    reopen_over_withdrawn_clear(&mut h, SessionMeta::default());
    assert_eq!(
        test_support::label(h.cx, MENU_HINT_ID).as_deref(),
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

/// The text alone would ask for choices. If a question arrives between
/// Down and Enter, keep the chosen row too so a retry still names that model.
#[gpui::test]
fn a_blocking_form_preserves_the_model_pick(cx: &mut TestAppContext) {
    let mut h = harness(cx);
    let meta = models_with("Pro", &[("Pro", "Pro"), ("Lite", "Lite")]);
    h.attach(advertising(snapshot(vec![], turn_one(), vec![]), meta));
    h.choose();
    h.attach_file(real_file(), "/srv/keep");
    assert!(h.editor_focused());
    h.type_in("/model ");
    h.present();
    assert_eq!(
        h.read(|v, _| v.presented_highlight("/model ")),
        Some(choice_row("Pro"))
    );
    keys(h.cx, "down");
    h.send(DirectAgentOutput::QuestionRequested(questions::drink("q1")));
    h.present();
    assert!(h.control(questions::ANSWER_ID).is_some());
    assert!(h.editor_focused());
    assert_eq!(h.read(|v, _| v.slash_pick()), Some(choice_row("Lite")));
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
    keys(h.cx, "enter");
    h.present();
    assert_eq!(
        test_support::label(h.cx, REFUSAL_ID).as_deref(),
        Some(QUESTION_FIRST_TEXT)
    );
    assert!(h.sent().is_empty());
    assert_eq!(h.draft_text(), "/model ");
    assert_eq!(h.read(|v, _| v.slash_pick()), Some(choice_row("Lite")));
    assert_eq!(h.read(|v, _| v.chips()), ["/srv/keep"]);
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
        test_support::label(h.cx, MENU_HINT_ID).as_deref(),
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
        test_support::label(h.cx, MENU_HINT_ID).as_deref(),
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
        test_support::label(h.cx, MENU_HINT_ID).as_deref(),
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
