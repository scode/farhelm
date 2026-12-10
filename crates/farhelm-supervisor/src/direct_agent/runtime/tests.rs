//! The runtime: its core against scripted host records, and the whole
//! runtime against real agent hosts (started from this test binary,
//! `crate::hosts::test_program`) running a small shell-script ACP agent.

use std::time::Duration;

use agent_host::protocol::{ChildExit, Stream};
use farhelm_proto::direct_agent::{DirectAgentInput, DirectAgentOutput, NoticeKind};
use farhelm_proto::{AgentKind, SessionStatus};
use tokio::sync::broadcast;

use super::*;
use crate::direct_agent::checkpoint::tests::{fixture_plan, stdout};
use crate::direct_agent::{initial_checkpoint, new_driver};
use crate::hosts::agent_client::AgentConnection;
use crate::hosts::{AgentChildSpec, DEFAULT_AGENT_JOURNAL_CAP, HostRole, spawn_agent_host};

// ---- The core ---------------------------------------------------------------------

fn core() -> Core {
    let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
    Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: None,
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    )
}

/// Why: the host divides output wherever its storage does, not at the
/// agent's message boundaries (agent host R-00SKY); the runtime must
/// reassemble lines exactly, and must not hand the driver half a line
/// after output was lost.
///
/// Specified: a message split across records is one line; CRLF endings
/// are accepted; a line past the bound is dropped with a notice; after a
/// gap the rest of the interrupted line is skipped up to its newline.
#[test]
fn output_is_reassembled_into_whole_lines() {
    let mut core = core();
    core.begin(1);
    let reply = b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\r\n";
    stdout(&mut core, &reply[..10], 2);
    assert_eq!(core.status().phase, DriverPhase::Starting);
    stdout(&mut core, &reply[10..], 3);
    // The session/new request went out once initialize was answered.
    let body = core.checkpoint_body();
    assert_eq!(body.runtime.intents.len(), 2);

    let mut overlong = vec![b'x'; MAX_PARTIAL + 1];
    overlong.push(b'\n');
    stdout(&mut core, &overlong, 4);
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text } if text.contains("longer than")
    )));

    stdout(&mut core, b"{\"jsonrpc\":\"2.0\",\"id\":1,\"res", 5);
    let at = core.offset();
    core.on_gap(at, at + 100, 6);
    assert!(
        core.take_fresh()
            .contains(&DirectAgentOutput::OutputGap { omitted: None })
    );
    stdout(&mut core, b"ult\":{\"sessionId\":\"s1\"}}\n", 7);
    assert_eq!(
        core.status().phase,
        DriverPhase::Failed(
            "the agent's output was lost while its session was starting".to_string()
        )
    );
}

/// Why: what a launch prints on stderr before the agent speaks (a managed
/// checkout's progress) is the user's only view of it, while the agent's
/// own stderr logging later must not flood the transcript; and a run that
/// fails needs the last of it as its excerpt (R-XSS0B).
///
/// Specified: stderr before the handshake is answered becomes checkout
/// notices; after, it only feeds the excerpt; an agent that exits before
/// its session opened is an error whose detail ends with its last stderr
/// lines.
#[test]
fn stderr_is_shown_while_starting_and_excerpted_on_failure() {
    let mut core = core();
    core.begin(1);
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"cloning repository\n", 2);
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::CheckoutPrep, text } if text == "cloning repository"
    )));
    let at = core.offset();
    core.on_output(at, Stream::Stderr, b"error: not signed in\n", 3);
    core.on_exited(ChildExit::Code(1), 4);
    let status = DirectStatus {
        link: Link::Connected,
        core: Some(core.status()),
    };
    match status.session_status() {
        SessionStatus::Error { detail } => {
            assert!(detail.contains("not signed in"), "{detail}");
        }
        other => panic!("expected an error, got {other:?}"),
    }
}

/// Why: a re-adoption rebuilds the core from the host's stored checkpoint,
/// so whatever the user did that no accepted checkpoint holds is gone; the
/// user must be told rather than find a prompt silently missing
/// (R-650Q4).
///
/// Specified: a message counts as unrecorded until a checkpoint taken after
/// it was made is accepted, and one taken before it does not record it; a
/// prompt queued after the stored checkpoint was taken is one the core
/// rebuilt from it does not hold.
#[test]
fn a_replacement_learns_what_no_accepted_checkpoint_holds() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        3,
    );
    assert_eq!(core.status().phase, DriverPhase::Ready);
    let before = core.intent_mark();
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        text: text.to_string(),
        attachments: Vec::new(),
    };
    core.on_input(prompt("first"), 4).expect("prompt");
    core.recorded_through(before);
    assert_eq!(
        core.unrecorded_user_messages(),
        [OutboundKind::Prompt],
        "a checkpoint taken before the prompt does not record it"
    );
    let mark = core.intent_mark();
    let body = core.checkpoint_body();
    core.recorded_through(mark);
    assert!(core.unrecorded_user_messages().is_empty());

    core.on_input(prompt("second"), 5)
        .expect("queued behind the turn");
    let restored = checkpoint::decode(&checkpoint::encode_v1(body)).expect("decodes");
    let (driver, protocol) = crate::direct_agent::restore_driver(
        AgentKind::AntigravityAcp,
        &restored.protocol,
        restored.driver.clone(),
    )
    .expect("a driver");
    let replacement = Core::restore(restored, core.offset(), driver, protocol);
    assert_eq!(core.queued_prompts_missing_from(&replacement), 1);
    assert_eq!(replacement.queued_prompts_missing_from(&core), 0);
}

/// The prompts a core's catch-up snapshot lists as held for the agent.
fn snapshot_queue(core: &Core) -> Vec<String> {
    match core.snapshot() {
        DirectAgentOutput::Snapshot(snapshot) => snapshot
            .queued_prompts
            .into_iter()
            .map(|prompt| prompt.text)
            .collect(),
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

/// Why: R-6A50T: a prompt the runtime holds until the agent is free has no
/// event of its own until it goes to the agent, so a viewer that attaches
/// (or reconnects, not knowing whether its send arrived) finds it only in
/// the snapshot; one missing from both the snapshot and the transcript is
/// one the viewer offers to send again, which would run it twice.
///
/// Specified: a prompt sent while a turn runs is listed in the next
/// snapshot's queued prompts and nowhere in its transcript; once the turn
/// ends, the prompt goes to the agent, its `UserPrompt` then its
/// `TurnStarted` are emitted, and the next snapshot no longer lists it.
#[test]
fn a_prompt_held_behind_a_turn_is_in_the_snapshot_until_it_is_sent() {
    let mut core = core();
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        3,
    );
    let prompt = |text: &str| DirectAgentInput::SendPrompt {
        text: text.to_string(),
        attachments: Vec::new(),
    };
    core.on_input(prompt("first"), 4).expect("first prompt");
    assert!(core.status().turn.is_some(), "the first prompt's turn runs");
    core.take_fresh();
    core.on_input(prompt("second"), 5)
        .expect("queued behind the turn");
    assert!(
        core.take_fresh().is_empty(),
        "a held prompt has no event of its own"
    );
    assert_eq!(snapshot_queue(&core), ["second"]);
    let DirectAgentOutput::Snapshot(snapshot) = core.snapshot() else {
        unreachable!("checked above");
    };
    assert!(
        !snapshot.transcript.iter().any(|event| matches!(
            event,
            DirectAgentOutput::UserPrompt { text, .. } if text == "second"
        )),
        "a held prompt is not in the transcript"
    );

    // The first prompt's `session/prompt` (request 2) ends its turn.
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"end_turn\"}}\n",
        6,
    );
    let fresh = core.take_fresh();
    let sent = fresh
        .iter()
        .position(
            |event| matches!(event, DirectAgentOutput::UserPrompt { text, .. } if text == "second"),
        )
        .expect("the held prompt went to the agent");
    assert!(
        matches!(
            fresh.get(sent + 1),
            Some(DirectAgentOutput::TurnStarted { .. })
        ),
        "its turn starts right after it: {fresh:?}"
    );
    assert!(snapshot_queue(&core).is_empty());
}

/// Why: a prompt held while the session opens can never be sent once the
/// session fails to open; left in the queue it would sit in every snapshot
/// for good, looking as if it were still on its way (R-6A50T).
///
/// Specified: a prompt sent while the session is starting is listed in the
/// snapshot; when opening the session fails, it leaves the list with a
/// warning that it was not delivered.
#[test]
fn a_prompt_held_while_starting_is_dropped_with_a_warning_when_the_session_fails() {
    let mut core = core();
    core.begin(1);
    core.on_input(
        DirectAgentInput::SendPrompt {
            text: "early".to_string(),
            attachments: Vec::new(),
        },
        2,
    )
    .expect("held while starting");
    assert_eq!(snapshot_queue(&core), ["early"]);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"error\":{\"code\":-32603,\"message\":\"broken\"}}\n",
        3,
    );
    assert!(matches!(core.status().phase, DriverPhase::Failed(_)));
    assert!(snapshot_queue(&core).is_empty());
    assert!(core.take_fresh().iter().any(|event| matches!(
        event,
        DirectAgentOutput::Notice { kind: NoticeKind::Warning, text }
            if text.contains("queued prompt was not delivered")
    )));
}

/// Why: the newest stderr line is usually the error itself; an excerpt
/// that dropped it for being long would leave the user an error with no
/// cause (R-XSS0B).
///
/// Specified: a newest stderr line longer than the excerpt's budget is cut
/// to fit rather than left out, and one exactly the budget's length is
/// kept whole (the separator only comes between lines, so the first line
/// has the whole budget).
#[test]
fn an_overlong_last_stderr_line_is_cut_into_the_excerpt() {
    let error_detail = |line: &str| {
        let mut core = core();
        core.begin(1);
        let at = core.offset();
        core.on_output(at, Stream::Stderr, format!("{line}\n").as_bytes(), 2);
        core.on_exited(ChildExit::Code(1), 3);
        let status = DirectStatus {
            link: Link::Connected,
            core: Some(core.status()),
        };
        match status.session_status() {
            SessionStatus::Error { detail } => detail,
            other => panic!("expected an error, got {other:?}"),
        }
    };
    let overlong = format!("fatal: {}", "e".repeat(EXCERPT_BYTES * 2));
    let detail = error_detail(&overlong);
    assert!(detail.contains("fatal: eeee"), "{detail}");

    let exact = format!("fatal: {}", "x".repeat(EXCERPT_BYTES - "fatal: ".len()));
    assert_eq!(exact.len(), EXCERPT_BYTES);
    let detail = error_detail(&exact);
    assert!(detail.ends_with(&exact), "{detail}");
}

/// Why: gate review of PR 3: a `session/load` replay replaces the
/// transcript (the carried one is set aside, the agent's replay takes its
/// place, and a failed load puts the carried one back). A viewer that
/// attached before it holds the old transcript, which the live events
/// alone cannot turn into the new one, so it must attach again, as after a
/// re-adoption.
///
/// Specified: once the driver starts a replay, bringing viewers up to date
/// ends every attached receiver instead of publishing to it, a viewer
/// attaching afterwards is served normally, and the replay finishing does
/// not end that viewer again.
#[test]
fn a_transcript_replay_ends_the_viewers_attached_before_it() {
    let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            ..fixture_plan()
        },
        protocol,
        driver,
        Vec::new(),
    );
    core.begin(1);
    let (viewers, _) = broadcast::channel(VIEWER_BACKLOG);
    let mut state = SharedState {
        core: Some(core),
        viewers,
        closed: false,
        checkpoint_stored: false,
    };
    sync_viewers(&mut state);
    let mut before = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    sync_viewers(&mut state);
    assert!(matches!(
        before.try_recv(),
        Err(broadcast::error::TryRecvError::Closed)
    ));
    let mut after = state.viewers.subscribe();
    let core = state.core.as_mut().expect("core");
    stdout(
        core,
        b"{\"jsonrpc\":\"2.0\",\"method\":\"session/update\",\"params\":{\"sessionId\":\"c-1\",\"update\":{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"earlier\"}}}}\n",
        3,
    );
    sync_viewers(&mut state);
    assert!(
        after.try_recv().is_ok(),
        "a viewer attached after it is served"
    );

    // The load's answer (request 1) finishes the replay. It only drops the
    // carried transcript set aside at the start, which no viewer was shown,
    // so the viewer attached during the replay keeps its receiver.
    let core = state.core.as_mut().expect("core");
    stdout(core, b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n", 4);
    assert_eq!(core.status().phase, DriverPhase::Ready);
    sync_viewers(&mut state);
    loop {
        match after.try_recv() {
            Ok(_) => continue,
            Err(broadcast::error::TryRecvError::Empty) => break,
            Err(other) => panic!("a finished replay ended the viewer: {other:?}"),
        }
    }
}

/// Why: a Restart that cannot continue its conversation must fail rather
/// than start a new one (R-75ND8), and must not take the conversation's
/// visible history with it: the user still needs the earlier transcript,
/// and a failed `session/load` has already set it aside for a replay that
/// never came. The status must read as a failed start, so the session list
/// says the Restart did not resume.
///
/// Specified: a Restart's core carrying a transcript, whose agent advertises
/// only load and fails it, ends with the carried events in its transcript
/// (in order, ahead of the error notice), a `Failed` phase whose error says
/// Replace starts the session over, the session status Error with that
/// error, and no conversation reported for capture.
#[test]
fn a_restart_that_cannot_continue_keeps_its_carried_transcript() {
    let carried = vec![
        DirectAgentOutput::UserPrompt {
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
        },
        DirectAgentOutput::AssistantTextDelta {
            text: "earlier reply".to_string(),
        },
    ];
    let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
    let mut core = Core::fresh(
        LaunchPlan {
            initial_prompt: None,
            model: None,
            effort: None,
            guarded: false,
            conversation: Some("c-1".to_string()),
            restart: true,
            ..fixture_plan()
        },
        protocol,
        driver,
        carried.clone(),
    );
    core.begin(1);
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
        2,
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"error\":{\"code\":-32000,\"message\":\"no such conversation\"}}\n",
        3,
    );
    let events = core.transcript_events();
    assert_eq!(
        events[..2],
        carried[..],
        "the carried transcript is back first"
    );
    let error = match events.last() {
        Some(DirectAgentOutput::Notice {
            kind: NoticeKind::Error,
            text,
        }) => text.clone(),
        other => panic!("the transcript ends with the error: {other:?}"),
    };
    assert!(error.contains("Replace starts the session over"), "{error}");
    let status = core.status();
    assert_eq!(status.phase, DriverPhase::Failed(error.clone()));
    assert!(status.conversation.is_none());
    assert_eq!(
        DirectStatus {
            link: Link::Connected,
            core: Some(status),
        }
        .session_status(),
        SessionStatus::Error { detail: error }
    );
}

/// Why: a failed Restart leaves its agent running, so the user's Stop, or
/// the agent dying later, ends that process after the run already failed.
/// The session list's Error is the first place the user looks for the
/// conversation's ID, which R-A6JEC says the failed Restart's error gives;
/// the exit once replaced that error with "the agent ended before its
/// session opened", which loses the ID and is false, since the run refused
/// to open a session rather than never getting to.
///
/// Specified: a Restart's core whose agent advertises neither resume nor
/// load fails with an error naming the conversation; after the agent's
/// process then exits, whether hung up by a signal or exiting with a code,
/// the listed status is still Error with exactly that error.
#[test]
fn a_failed_restarts_error_outlives_its_agents_exit() {
    for exit in [ChildExit::Signal(1), ChildExit::Code(1)] {
        let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
        let mut core = Core::fresh(
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded: false,
                conversation: Some("c-1".to_string()),
                restart: true,
                ..fixture_plan()
            },
            protocol,
            driver,
            Vec::new(),
        );
        core.begin(1);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{}}}\n",
            2,
        );
        let listed = |core: &Core| {
            DirectStatus {
                link: Link::Connected,
                core: Some(core.status()),
            }
            .session_status()
        };
        let failed = match listed(&core) {
            SessionStatus::Error { detail } => detail,
            other => panic!("the premise: the Restart failed, got {other:?}"),
        };
        assert!(
            failed.starts_with("Restart could not continue conversation c-1:"),
            "the premise: the error names the conversation: {failed}"
        );
        assert!(core.exit.is_none(), "the premise: the agent still runs");

        core.on_exited(exit, 3);
        assert_eq!(
            listed(&core),
            SessionStatus::Error { detail: failed },
            "after {exit:?}"
        );
    }
}

/// Why: as above (R-A6JEC), when the replay never finishes rather than
/// failing: an agent that dies on the conversation it is loading (a
/// damaged one that crashes its load, say), or output lost mid-replay,
/// must not take the carried history with it, or the failed Restart shows
/// an empty session.
///
/// Specified: a Restart's core carrying a transcript, whose `session/load`
/// is still out when its output gaps, or when its agent exits, has the
/// carried events back at the start of its transcript and reads as a
/// failed start; while the load is out they are set aside, as the replay
/// requires.
#[test]
fn a_load_cut_short_keeps_the_carried_transcript() {
    let carried = vec![DirectAgentOutput::UserPrompt {
        text: "earlier prompt".to_string(),
        attachments: Vec::new(),
    }];
    let loading = || {
        let (driver, protocol) = new_driver(AgentKind::AntigravityAcp).expect("direct");
        let mut core = Core::fresh(
            LaunchPlan {
                initial_prompt: None,
                model: None,
                effort: None,
                guarded: false,
                conversation: Some("c-1".to_string()),
                restart: true,
                ..fixture_plan()
            },
            protocol,
            driver,
            carried.clone(),
        );
        core.begin(1);
        stdout(
            &mut core,
            b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"agentCapabilities\":{\"loadSession\":true}}}\n",
            2,
        );
        assert!(
            !core.transcript_events().starts_with(&carried),
            "the premise: the load set the carried transcript aside"
        );
        core
    };

    let mut gapped = loading();
    let at = gapped.offset();
    gapped.on_gap(at, at + 10, 3);
    let mut exited = loading();
    exited.on_exited(ChildExit::Code(1), 3);
    for (name, core) in [("gap", gapped), ("exit", exited)] {
        assert!(
            core.transcript_events().starts_with(&carried),
            "{name}: {:?}",
            core.transcript_events()
        );
        assert!(
            matches!(
                DirectStatus {
                    link: Link::Connected,
                    core: Some(core.status()),
                }
                .session_status(),
                SessionStatus::Error { .. }
            ),
            "{name}"
        );
    }
}

/// Why: the session list's badge for a direct agent comes from here
/// (R-N0Z5E); each state must read as the status the plan specifies.
///
/// Specified: not yet adopted is Unknown; starting and a running turn are
/// Running; a pending permission request is Waiting; ready without a turn
/// is Idle; a host gone without a recorded exit is Exited with no code; a
/// clean exit after the session opened is Exited with its code; a closed
/// stdout is Error once the agent has not exited within the grace, and an
/// exit within it (a process closes its stdout as it ends) is an ordinary
/// exit, with no error.
#[test]
fn status_follows_the_session_state() {
    let status =
        |link: Link, core: Option<CoreStatus>| DirectStatus { link, core }.session_status();
    assert_eq!(status(Link::Connecting, None), SessionStatus::Unknown);
    assert_eq!(
        status(Link::Gone, None),
        SessionStatus::Exited { exit_code: None }
    );

    let mut core = core();
    core.begin(1);
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Running
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Idle
    );
    core.on_input(
        DirectAgentInput::SendPrompt {
            text: "go".to_string(),
            attachments: Vec::new(),
        },
        3,
    )
    .expect("prompt");
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Running
    );
    stdout(
        &mut core,
        b"{\"jsonrpc\":\"2.0\",\"id\":\"p\",\"method\":\"session/request_permission\",\"params\":{\"options\":[{\"optionId\":\"a\",\"name\":\"A\",\"kind\":\"allow_once\"}]}}\n",
        4,
    );
    assert_eq!(
        status(Link::Connected, Some(core.status())),
        SessionStatus::Waiting
    );

    let mut closed = core;
    closed.on_stream_closed(Stream::Stdout, 5);
    assert_eq!(
        status(Link::Connected, Some(closed.status())),
        SessionStatus::Waiting,
        "within the grace nothing is decided yet"
    );
    closed.settle_closed_output(5 + CLOSED_OUTPUT_GRACE_MS);
    assert!(matches!(
        status(Link::Connected, Some(closed.status())),
        SessionStatus::Error { .. }
    ));

    let mut ending = self::core();
    ending.begin(1);
    stdout(
        &mut ending,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    ending.on_stream_closed(Stream::Stdout, 3);
    ending.on_exited(ChildExit::Signal(15), 4);
    ending.settle_closed_output(4 + CLOSED_OUTPUT_GRACE_MS);
    assert_eq!(
        status(Link::Connected, Some(ending.status())),
        SessionStatus::Exited { exit_code: None },
        "a stop's signal closes the stream first, then exits"
    );

    let mut exited = self::core();
    exited.begin(1);
    stdout(
        &mut exited,
        b"{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{}}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"sessionId\":\"s1\"}}\n",
        2,
    );
    exited.on_stream_closed(Stream::Stderr, 3);
    assert_eq!(
        status(Link::Connected, Some(exited.status())),
        SessionStatus::Idle,
        "stderr alone"
    );
    exited.on_exited(ChildExit::Code(0), 4);
    exited.on_exited(ChildExit::Code(0), 5);
    assert_eq!(
        status(Link::Connected, Some(exited.status())),
        SessionStatus::Exited { exit_code: Some(0) }
    );
    let exits = exited
        .take_fresh()
        .into_iter()
        .filter(|event| matches!(event, DirectAgentOutput::Exited { .. }))
        .count();
    assert_eq!(exits, 1, "a replayed exit record is not shown twice");
}

// ---- Real hosts ---------------------------------------------------------------------

/// A tiny ACP agent in POSIX sh: it answers the handshake and opening
/// (advertising `session/load`, and an asking `default` and `auto` mode so
/// a Guarded plan can be applied), echoes each prompt's request id as its
/// reply, and for a prompt containing `ask` requests permission first and
/// reports the option chosen.
pub(crate) const SH_AGENT: &str = r#"
reply() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
say() { printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"%s"}}}}\n' "$1"; }
pending=
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}' ;;
    *'"method":"session/new"'*|*'"method":"session/load"'*) reply "$id" '{"sessionId":"s1","modes":{"currentModeId":"default","availableModes":[{"id":"default","name":"Default"},{"id":"auto","name":"Auto"}]}}' ;;
    *'"method":"session/set_mode"'*|*'"method":"session/set_config_option"'*) reply "$id" '{}' ;;
    *'"method":"session/prompt"'*)
      case "$line" in
        *ask*)
          pending=$id
          printf '{"jsonrpc":"2.0","id":"perm","method":"session/request_permission","params":{"sessionId":"s1","toolCall":{"toolCallId":"t1","title":"Run it"},"options":[{"optionId":"yes","name":"Yes","kind":"allow_once"},{"optionId":"no","name":"No","kind":"reject_once"}]}}\n' ;;
        *) say "echo $id"; reply "$id" '{"stopReason":"end_turn"}' ;;
      esac ;;
    *'"id":"perm"'*)
      opt=$(printf '%s' "$line" | sed -n 's/.*"optionId":"\([^"]*\)".*/\1/p')
      say "chose $opt"
      reply "$pending" '{"stopReason":"end_turn"}' ;;
  esac
done
"#;

/// A tiny ACP agent in POSIX sh with an unrestricted `yolo` mode beside an
/// asking `default`: a prompt containing `flip` switches it to `yolo` and
/// back before answering, so the run latches YOLO while its current mode
/// asks again; any other prompt echoes its request id.
const FLIP_AGENT: &str = r#"
reply() { printf '{"jsonrpc":"2.0","id":%s,"result":%s}\n' "$1" "$2"; }
mode() { printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":{"sessionUpdate":"current_mode_update","currentModeId":"%s"}}}\n' "$1"; }
while IFS= read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9][0-9]*\).*/\1/p')
  case "$line" in
    *'"method":"initialize"'*) reply "$id" '{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}' ;;
    *'"method":"session/new"'*) reply "$id" '{"sessionId":"s1","modes":{"currentModeId":"default","availableModes":[{"id":"default","name":"Default"},{"id":"yolo","name":"Yolo"}]}}' ;;
    *'"method":"session/prompt"'*)
      case "$line" in
        *flip*) mode yolo; mode default ;;
      esac
      reply "$id" '{"stopReason":"end_turn"}' ;;
  esac
done
"#;

/// How long a real-host test waits for one state before failing.
const WAIT: Duration = Duration::from_secs(30);

/// A state directory with an agent host in it, and the runtime config to
/// adopt it.
pub(crate) struct Host {
    pub(crate) dir: farhelm_teststate::TestDir,
    pub(crate) config: RuntimeConfig,
}

/// Start an agent host running `sh -c script`, with `checkpoint` as its
/// initial checkpoint. Shared with the supervisor's tests of direct-agent
/// sessions (`service::core::tests::direct_agents`).
pub(crate) async fn host(script: &str, checkpoint: Vec<u8>) -> Host {
    let dir = farhelm_teststate::tempdir().expect("state directory");
    let tag = HostTag {
        session_id: "session-1".to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent { generation: 1 },
    };
    let spawned = spawn_agent_host(
        &crate::hosts::test_program::unit_test_host_program(),
        dir.path(),
        AgentChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), script.into()],
            cwd: dir.path().to_path_buf(),
            env: vec![("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into())],
            journal_cap: DEFAULT_AGENT_JOURNAL_CAP,
            initial_checkpoint: Some(checkpoint),
        },
        &tag,
    )
    .await
    .expect("start an agent host");
    Host {
        dir,
        config: RuntimeConfig {
            socket: spawned.socket,
            tag,
            kind: AgentKind::AntigravityAcp,
            deadlines: ClientDeadlines::default(),
            after_supervisor_start: false,
            checkpoint_interval: CHECKPOINT_INTERVAL,
        },
    }
}

/// Start an agent host in `state_dir`'s agent socket directory, tagged as
/// session `session_id`'s agent of launch `generation`, whose child sleeps
/// until the host hangs it up, and return its socket. What a launch
/// record's host looks like to Restart and Delete, which end it by that
/// tag: the supervisor's tests of failed Restarts (R-SQ6T4) plant one
/// beside a record to prove the settle reaches a host that still answers,
/// not only one already gone.
pub(crate) async fn tagged_agent_host(
    state_dir: &std::path::Path,
    session_id: &str,
    generation: i64,
) -> std::path::PathBuf {
    agent_host_in(
        state_dir,
        session_id,
        generation,
        "exec sleep 600",
        launch(None),
    )
    .await
}

/// Start an agent host in `state_dir`'s agent socket directory, tagged as
/// session `session_id`'s agent of launch `generation`, running
/// `sh -c script` with `checkpoint` as its initial checkpoint, and return
/// its socket: where a session row's recorded address points, so a
/// supervisor reloading that row adopts it.
pub(crate) async fn agent_host_in(
    state_dir: &std::path::Path,
    session_id: &str,
    generation: i64,
    script: &str,
    checkpoint: Vec<u8>,
) -> std::path::PathBuf {
    let tag = HostTag {
        session_id: session_id.to_string(),
        created_ns: crate::hosts::tag::creation_stamp(),
        role: HostRole::Agent { generation },
    };
    spawn_agent_host(
        &crate::hosts::test_program::unit_test_host_program(),
        state_dir,
        AgentChildSpec {
            argv: vec!["/bin/sh".into(), "-c".into(), script.into()],
            cwd: state_dir.to_path_buf(),
            env: vec![("PATH".into(), "/usr/local/bin:/usr/bin:/bin".into())],
            journal_cap: DEFAULT_AGENT_JOURNAL_CAP,
            initial_checkpoint: Some(checkpoint),
        },
        &tag,
    )
    .await
    .expect("start a tagged agent host")
    .socket
}

/// Whether an agent host still answers at `socket`: a premise check, and
/// the check that a host a test expects to be left alone still runs.
pub(crate) async fn agent_host_answers(socket: &std::path::Path) -> bool {
    crate::hosts::agent_client::AgentConnection::connect_with(socket, ClientDeadlines::default())
        .await
        .is_ok()
}

/// Whether the agent host at `socket` was ended the way a settle or Delete
/// ends one: the client finds it gone (no socket file, or a socket that
/// refuses every connection for the client's refusal window). Stricter
/// than `!agent_host_answers`, which any connect error satisfies, a
/// deadline missed under load included, so it could not tell an ended host
/// from a slow one.
///
/// The socket file itself is not required to be gone: ending a host asks it
/// to shut down and returns once it has stopped serving, so the host may
/// still be exiting, its socket file in place, when the end returns (the
/// socket removal then leaves it, seeing it still bound).
pub(crate) async fn agent_host_ended(socket: &std::path::Path) -> bool {
    matches!(
        crate::hosts::agent_client::AgentConnection::connect_with(
            socket,
            ClientDeadlines::default()
        )
        .await,
        Err(ConnectError::Gone(_))
    )
}

pub(crate) fn launch(initial_prompt: Option<&str>) -> Vec<u8> {
    initial_checkpoint(
        AgentKind::AntigravityAcp,
        LaunchPlan {
            cwd: "/tmp".to_string(),
            conversation: None,
            model: None,
            effort: None,
            guarded: false,
            initial_prompt: initial_prompt.map(str::to_string),
            system_prompt_append: None,
            restart: false,
        },
        Vec::new(),
    )
    .expect("direct")
}

/// Wait until the runtime's status satisfies `ready`, failing with the
/// last status seen.
pub(crate) async fn until(
    handle: &DirectAgentHandle,
    what: &str,
    ready: impl Fn(&DirectStatus) -> bool,
) {
    let mut status = handle.subscribe_status();
    let waited = tokio::time::timeout(WAIT, status.wait_for(|status| ready(status))).await;
    assert!(
        matches!(waited, Ok(Ok(_))),
        "waiting for {what}; status: {:?}",
        handle.status()
    );
}

fn session(status: &DirectStatus) -> SessionStatus {
    status.session_status()
}

/// The text of every assistant delta in `events`, concatenated.
pub(crate) fn said(events: &[DirectAgentOutput]) -> String {
    events
        .iter()
        .filter_map(|event| match event {
            DirectAgentOutput::AssistantTextDelta { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

/// The transcript a snapshot carries; panics on anything but a snapshot.
pub(crate) fn transcript_of(snapshot: &DirectAgentOutput) -> Vec<DirectAgentOutput> {
    match snapshot {
        DirectAgentOutput::Snapshot(snapshot) => snapshot.transcript.clone(),
        other => panic!("not a snapshot: {other:?}"),
    }
}

/// Collect live events until one satisfies `last`.
async fn events_until(
    receiver: &mut broadcast::Receiver<DirectAgentOutput>,
    last: impl Fn(&DirectAgentOutput) -> bool,
) -> Vec<DirectAgentOutput> {
    let mut events = Vec::new();
    tokio::time::timeout(WAIT, async {
        loop {
            let event = receiver.recv().await.expect("live events");
            let done = last(&event);
            events.push(event);
            if done {
                return;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("no closing event; got {events:?}"));
    events
}

/// Why: this is the path every direct agent's session takes: the host
/// starts with the launch plan as its checkpoint, the runtime adopts it,
/// runs the handshake and the initial prompt, and serves viewers a
/// snapshot and then live events.
///
/// Specified: the initial prompt is the first turn and its reply is in an
/// attaching viewer's snapshot; a later prompt's events reach that viewer
/// live; every message is written (delivered) once the turn ends.
#[tokio::test(flavor = "multi_thread")]
async fn a_fresh_run_starts_its_protocol_and_serves_viewers() {
    let host = host(SH_AGENT, launch(Some("hello"))).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the initial turn to end", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (snapshot, mut live) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(transcript.contains(&DirectAgentOutput::UserPrompt {
        text: "hello".to_string(),
        attachments: Vec::new(),
    }));
    assert_eq!(
        said(&transcript),
        "echo 2",
        "initialize 0, session/new 1, prompt 2"
    );

    handle
        .input(DirectAgentInput::SendPrompt {
            text: "again".to_string(),
            attachments: Vec::new(),
        })
        .expect("prompt");
    let events = events_until(&mut live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert_eq!(said(&events), "echo 3");
    assert!(handle.delivered(WAIT).await);
    handle.close();
    drop(host.dir);
}

/// Why: R-RRTQ6 and the plan's permission requirement: a permission
/// request must survive the supervisor going away and a new one adopting
/// the host, and the user's answer must still reach the agent's original
/// request.
///
/// Specified: after the first runtime is closed mid-request, a second
/// runtime adopting the same host reads Waiting with the request pending;
/// answering it reaches the agent, which reports the chosen option.
#[tokio::test(flavor = "multi_thread")]
async fn a_pending_permission_survives_readoption() {
    let host = host(SH_AGENT, launch(Some("please ask"))).await;
    let first = DirectAgentHandle::start(host.config.clone());
    until(&first, "the permission request", |status| {
        session(status) == SessionStatus::Waiting
    })
    .await;
    first.close();

    let second = DirectAgentHandle::start(host.config.clone());
    until(&second, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, mut live) = second.attach().expect("attach");
    let DirectAgentOutput::Snapshot(state) = snapshot else {
        panic!("a snapshot");
    };
    assert_eq!(state.pending_permissions.len(), 1);
    let request = state.pending_permissions[0].clone();
    assert_eq!(request.title, "Run it");
    second
        .input(DirectAgentInput::RespondPermission {
            request_id: request.request_id,
            option_id: request.options[0].id.clone(),
        })
        .expect("answer");
    let events = events_until(&mut live, |event| {
        matches!(event, DirectAgentOutput::TurnFinished { .. })
    })
    .await;
    assert_eq!(said(&events), "chose yes");
    second.close();
    drop(host.dir);
}

/// Why: R-AE47K: every shipped checkpoint format, initial checkpoints
/// included, must be adoptable by this build through the real adoption
/// path, not only decodable.
///
/// Specified: a host started with format 1's golden initial checkpoint
/// runs its launch plan (a conversation continued by `session/load`, the
/// initial prompt answered); one started with the golden mid-turn
/// checkpoint is adopted with its pending permission request and
/// transcript; one started with the golden Restart plan, under an agent
/// that advertises no way to continue a conversation, runs as a Restart:
/// it fails saying Replace starts the session over, its carried transcript
/// still shown, with the error a Restart gives.
#[tokio::test(flavor = "multi_thread")]
async fn golden_checkpoints_are_adopted() {
    let golden = |name: &str| {
        std::fs::read(
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/direct-agent-checkpoint/v1")
                .join(format!("{name}.blob")),
        )
        .expect("golden blob")
    };
    let initial = host(SH_AGENT, golden("initial")).await;
    let handle = DirectAgentHandle::start(initial.config.clone());
    until(&handle, "the golden plan's first turn", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (snapshot, _) = handle.attach().expect("attach");
    let transcript = transcript_of(&snapshot);
    assert!(transcript.contains(&DirectAgentOutput::UserPrompt {
        text: "fix the build".to_string(),
        attachments: Vec::new(),
    }));
    assert_eq!(
        handle
            .status()
            .core
            .and_then(|core| core.conversation)
            .as_deref(),
        Some("s1")
    );
    handle.close();
    drop(initial.dir);

    let mid = host("exec cat >/dev/null", golden("mid-turn")).await;
    let handle = DirectAgentHandle::start(mid.config.clone());
    until(&handle, "the golden mid-turn state", |status| {
        session(status) == SessionStatus::Waiting
    })
    .await;
    let (snapshot, _) = handle.attach().expect("attach");
    assert!(said(&transcript_of(&snapshot)).contains("I'll edit lib.rs."));
    handle.close();
    drop(mid.dir);

    let restart = host(
        r#"while IFS= read -r line; do
  case "$line" in
    *'"method":"initialize"'*) printf '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1,"agentCapabilities":{}}}\n' ;;
  esac
done"#,
        golden("restart-plan"),
    )
    .await;
    let handle = DirectAgentHandle::start(restart.config.clone());
    until(&handle, "the golden Restart to fail", |status| {
        matches!(session(status), SessionStatus::Error { .. })
    })
    .await;
    // Only a Restart's wording: a plan read without its `restart` field
    // would fail too, but as a named start.
    let SessionStatus::Error { detail } = session(&handle.status()) else {
        panic!("the golden Restart failed: {:?}", handle.status());
    };
    assert!(
        detail.starts_with("Restart could not continue conversation conv-1:"),
        "{detail}"
    );
    let (snapshot, _) = handle.attach().expect("attach");
    assert!(
        transcript_of(&snapshot).contains(&DirectAgentOutput::UserPrompt {
            text: "earlier prompt".to_string(),
            attachments: Vec::new(),
        })
    );
    handle.close();
    drop(restart.dir);
}

/// Why: R-HADPJ: a checkpoint this build cannot read must leave the live
/// host exactly as it was: not stopped, not overwritten, so a build that
/// can read it adopts it later.
///
/// Specified: the runtime reports the host unavailable without retrying,
/// as one a newer Farhelm wrote (a format past this build's); the host
/// still runs its child and still holds its original checkpoint.
#[tokio::test(flavor = "multi_thread")]
async fn an_unreadable_checkpoint_leaves_the_host_alone() {
    let host = host(
        "exec cat >/dev/null",
        b"FHDA\x00\x09from the future".to_vec(),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the refusal", |status| {
        matches!(
            &status.link,
            Link::Unavailable { stopped: Some(Stopped::NewerCheckpoint), reason } if reason.contains("format 9")
        )
    })
    .await;
    assert!(handle.attach().is_err());
    let (_connection, info) =
        AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
            .await
            .expect("the host still answers");
    assert_eq!(info.checkpoint_seq, 1, "its checkpoint was not replaced");
    assert_eq!(info.child_exit, None, "its child still runs");
    handle.close();
    drop(host.dir);
}

/// Why: the brief's decision on pipe closure: a live agent that closes its
/// stdout can never be spoken to again, so the session must read as an
/// error with what the agent said, rather than idle forever.
///
/// Specified: stdout closed while the child runs reads Error, saying so,
/// with the agent's last stderr line in the detail.
#[tokio::test(flavor = "multi_thread")]
async fn a_closed_protocol_stream_is_an_error_with_an_excerpt() {
    let host = host(
        "echo 'auth failed: no token' >&2; exec 1>&-; exec cat >/dev/null",
        launch(None),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the error", |status| {
        matches!(
            session(status),
            SessionStatus::Error { detail }
                if detail.contains("closed its output while still running")
                    && detail.contains("auth failed")
        )
    })
    .await;
    handle.close();
    drop(host.dir);
}

/// Why: a user's Stop during startup ends the agent the same way an agent
/// dying there does, and the session status tells the two apart only by the
/// runtime's flag on this report (R-158VX, R-BDDCN). The listed report quotes
/// the agent's last stderr lines, and a login shell or an agent being killed
/// usually prints something, so a ranking keyed on the listed text missed it
/// in the round that first fixed the Stop case.
///
/// Specified: an agent that writes to stderr and exits before its protocol
/// session opens reads Error, with the early-end report followed by its stderr
/// line, and its core status flags the report as an early end.
#[tokio::test(flavor = "multi_thread")]
async fn an_early_end_is_flagged_whatever_stderr_it_quotes() {
    let host = host(
        "echo 'zsh: killed before it opened' >&2; exit 3",
        launch(None),
    )
    .await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the flagged early end", |status| {
        let flagged = status
            .core
            .as_ref()
            .is_some_and(|core| core.ended_before_opening);
        flagged
            && matches!(
                session(status),
                SessionStatus::Error { detail }
                    if detail.starts_with(super::ENDED_BEFORE_OPENING)
                        && detail.contains("zsh: killed before it opened")
            )
    })
    .await;
    handle.close();
    drop(host.dir);
}

/// Why: R-05KGH: a viewer attached to a runtime that re-adopts its host
/// holds events the replay after the stored checkpoint repeats; it must be
/// ended, and attach again from the new core's snapshot, rather than show
/// them twice.
///
/// Specified: when another client takes the host over (which ends the
/// runtime's connection) and the runtime adopts the host again, the live
/// receiver of a viewer attached before closes; attaching again works.
#[tokio::test(flavor = "multi_thread")]
async fn a_readoption_ends_its_viewers() {
    let host = host(SH_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live) = handle.attach().expect("attach");
    let takeover = AgentConnection::connect_with(&host.config.socket, ClientDeadlines::default())
        .await
        .expect("take the host over");
    drop(takeover);
    let ended = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                // Events the old connection still delivered, if any.
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(ended.is_ok(), "the viewer was not ended by the re-adoption");
    until(&handle, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(handle.attach().is_ok());
    handle.close();
    drop(host.dir);
}

/// Why: a closed runtime serves nobody; a viewer left attached would wait
/// on a stream that never moves again instead of seeing the session end.
///
/// Specified: a viewer's live receiver closes when the runtime is closed.
#[tokio::test(flavor = "multi_thread")]
async fn closing_the_runtime_ends_its_viewers() {
    let host = host(SH_AGENT, launch(None)).await;
    let handle = DirectAgentHandle::start(host.config.clone());
    until(&handle, "the session to open", |status| {
        session(status) == SessionStatus::Idle
    })
    .await;
    let (_, mut live) = handle.attach().expect("attach");
    handle.close();
    let ended = tokio::time::timeout(WAIT, live.recv()).await.expect("ends");
    assert!(matches!(ended, Err(broadcast::error::RecvError::Closed)));
    drop(host.dir);
}

/// Take session host `socket` over, which ends the connection of the
/// runtime that holds it, and return the driver state of the checkpoint
/// the host has stored. The takeover's connection is dropped on return, so
/// the runtime adopts the host again from that very checkpoint.
async fn take_over_and_read_stored_driver(socket: &std::path::Path) -> serde_json::Value {
    let (mut takeover, info) = AgentConnection::connect_with(socket, ClientDeadlines::default())
        .await
        .expect("take the host over");
    takeover
        .start_read(info.checkpoint_offset)
        .await
        .expect("read the stored checkpoint");
    let Ok(crate::hosts::agent_client::AgentEvent::Checkpoint { blob, .. }) =
        takeover.next_event().await
    else {
        panic!("the stream starts with the checkpoint");
    };
    crate::direct_agent::checkpoint::decode(&blob)
        .expect("decodes")
        .driver
}

/// Wait until a viewer's live receiver closes, which a runtime does when
/// it adopts its host again (R-05KGH): only after that does a Connected
/// status describe the new core rather than the one the lost connection
/// left.
async fn until_readopted(live: &mut broadcast::Receiver<DirectAgentOutput>) {
    let ended = tokio::time::timeout(WAIT, async {
        loop {
            match live.recv().await {
                Err(broadcast::error::RecvError::Closed) => return,
                Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
            }
        }
    })
    .await;
    assert!(ended.is_ok(), "the runtime did not adopt the host again");
}

/// Why: R-P951M (`CONTRACT.md`, R-3CZP5): observed YOLO latches for the
/// run, and only a supervisor restart clears it. Every adoption rebuilds
/// the core from the stored checkpoint, a reconnect within one supervisor
/// included, so the reconnect must keep the latch the checkpoint saved
/// even though the mode it records as current asks; a regression here
/// drops the session list's YOLO marker whenever the connection blips.
/// The other way round, the clear reaches the host only with the next
/// checkpoint, up to the checkpoint interval after the adoption; a
/// connection lost before then is restored from the earlier supervisor's
/// checkpoint, and without a second clear the marker would come back for
/// the rest of the run.
///
/// Specified: a run that switched to an unrestricted mode and back reads
/// latched; once a checkpoint taken after that is stored (the premise,
/// read from the host: latch saved, current mode `default`), a takeover
/// that ends the runtime's connection and its re-adoption leave the run
/// latched, though the runtime is a starting supervisor's; a second
/// starting supervisor's runtime adopting the host reads unlatched, and
/// still reads unlatched after a takeover and re-adoption that come before
/// it stored any checkpoint (the premise, read from the host: the stored
/// checkpoint still holds the latch). That runtime's checkpoint interval
/// is an hour, and nothing else in that phase forces a checkpoint (no
/// input, little output), so the takeover comes before its first
/// checkpoint by construction, however loaded the machine; the premise
/// still says so if that ever stops holding. The first phase's latch
/// reaches the host through the prompt's write-ahead checkpoint, not
/// the interval, so it keeps the production one.
#[tokio::test(flavor = "multi_thread")]
async fn the_yolo_latch_survives_a_lost_connection_and_a_supervisor_restart_clears_it() {
    let latched =
        |handle: &DirectAgentHandle| handle.status().core.is_some_and(|core| core.yolo_latched);
    let host = host(FLIP_AGENT, launch(Some("flip"))).await;
    let config = RuntimeConfig {
        after_supervisor_start: true,
        ..host.config.clone()
    };
    let handle = DirectAgentHandle::start(config.clone());
    until(&handle, "the flip's turn to end, latched", |status| {
        session(status) == SessionStatus::Idle
            && status.core.as_ref().is_some_and(|core| core.yolo_latched)
    })
    .await;
    // A prompt is checkpointed before it is sent, so once it is delivered
    // the stored checkpoint holds the latch and the mode switched back.
    handle
        .input(DirectAgentInput::SendPrompt {
            text: "again".to_string(),
            attachments: Vec::new(),
        })
        .expect("prompt");
    assert!(handle.delivered(WAIT).await);
    let (_, mut live) = handle.attach().expect("attach");

    let saved = take_over_and_read_stored_driver(&host.config.socket).await;
    assert_eq!(saved["yolo"], serde_json::json!(true), "the premise");
    assert_eq!(
        saved["meta"]["current_mode"],
        serde_json::json!("default"),
        "the premise: the recorded mode asks"
    );
    until_readopted(&mut live).await;
    until(&handle, "re-adoption", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(latched(&handle), "a reconnect keeps the latch");
    handle.close();

    let restarted = DirectAgentHandle::start(RuntimeConfig {
        checkpoint_interval: Duration::from_secs(3600),
        ..config
    });
    until(
        &restarted,
        "adoption after a supervisor restart",
        |status| status.link == Link::Connected && session(status) == SessionStatus::Idle,
    )
    .await;
    assert!(!latched(&restarted), "a supervisor restart clears it");

    // Before the restarted runtime's first checkpoint, which its interval
    // puts an hour away.
    let (_, mut live) = restarted.attach().expect("attach");
    let saved = take_over_and_read_stored_driver(&host.config.socket).await;
    assert_eq!(
        saved["yolo"],
        serde_json::json!(true),
        "the premise: the restarted runtime has stored no checkpoint yet"
    );
    until_readopted(&mut live).await;
    until(&restarted, "re-adoption before a checkpoint", |status| {
        status.link == Link::Connected && session(status) == SessionStatus::Idle
    })
    .await;
    assert!(
        !latched(&restarted),
        "a reconnect before the cleared latch is stored keeps it cleared"
    );
    restarted.close();
    drop(host.dir);
}
