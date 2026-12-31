//! Antigravity's protocol as seen by the supervisor. A viewer sees the transcript Farhelm carries across Restart
//! even if the agent has forgotten the conversation. Check both the session ID on the wire and a fresh reply.

use super::*;
use crate::direct_viewer::DirectViewer;
use farhelm_proto::LaunchPermission;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput as Event, DirectAgentPhase as Phase, StopReason,
};
use farhelm_supervisor::DirectWireDirection;
use serde_json::Value;
use std::sync::Mutex;

drift_cases! {
    execute;
    drift_antigravity_acp => AntigravityAcp,
}

/// The default terminal checks deliberately skip these. Adding another direct harness must give it a live check.
#[farhelm_testtrace::test]
fn every_direct_agent_has_a_base_case() {
    for &harness in LaunchHarness::BUILT_INS {
        assert_eq!(
            HARNESSES.contains(&harness)
                || claude_direct::covers(harness)
                || codex_direct::covers(harness),
            !drifts_in_a_terminal(harness),
            "{harness:?}"
        );
    }
}

/// Only retain the fields needed to check the exchange. Protocol traffic includes instructions, model output and
/// arbitrary tool arguments. None of that belongs in a failure dump.
#[derive(Default)]
pub(super) struct Wire {
    calls: Vec<Call>,
    cancel: Option<String>,
    overflow: bool,
}

struct Call {
    method: String,
    id: u64,
    session: Option<String>,
    reply: Option<Reply>,
}

struct Reply {
    prompts_sent: usize,
    after_cancel: bool,
    ok: bool,
    version: Option<u64>,
    session: Option<String>,
    /// Whether the reply offers permission modes the way Farhelm reads them ([`offers_modes`]).
    modes: bool,
    stop: Option<String>,
}

impl Wire {
    /// The two peers have independent ID spaces. An incoming agent request with a matching ID cannot settle ours.
    fn record(&mut self, direction: DirectWireDirection, line: &[u8]) {
        let Ok(msg) = serde_json::from_slice::<Value>(line) else {
            return;
        };
        // session/cancel is a notification. It has no request ID to match against a reply.
        if direction == DirectWireDirection::ToAgent && msg["method"] == "session/cancel" {
            self.cancel = Some(
                msg["params"]["sessionId"]
                    .as_str()
                    .unwrap_or_default()
                    .into(),
            );
            return;
        }
        let Some(id) = msg["id"].as_u64() else { return };
        match direction {
            DirectWireDirection::ToAgent => {
                let Some(method) = msg["method"].as_str() else {
                    return;
                };
                if self.calls.len() >= 32 {
                    self.overflow = true;
                    return;
                }
                self.calls.push(Call {
                    method: method.into(),
                    id,
                    session: msg["params"]["sessionId"].as_str().map(str::to_owned),
                    reply: None,
                });
            }
            DirectWireDirection::FromAgent => {
                if msg.get("method").is_some() {
                    return;
                }
                let prompts_sent = self.prompts().count();
                let Some(call) = self
                    .calls
                    .iter_mut()
                    .find(|c| c.id == id && c.reply.is_none())
                else {
                    return;
                };
                let result = &msg["result"];
                // Record the shape of the exchange without exposing vendor error text or conversation IDs.
                println!(
                    "ACP {} id={id} version={:?} error={:?} stop={:?}",
                    call.method,
                    result["protocolVersion"].as_u64(),
                    msg["error"]["code"].as_i64(),
                    result["stopReason"]
                        .as_str()
                        .map(|s| s.chars().take(40).collect::<String>())
                );
                call.reply = Some(Reply {
                    prompts_sent,
                    after_cancel: self.cancel.is_some(),
                    ok: result.is_object() && msg.get("error").is_none(),
                    version: result["protocolVersion"].as_u64(),
                    session: result["sessionId"].as_str().map(str::to_owned),
                    modes: offers_modes(result),
                    stop: result["stopReason"].as_str().map(str::to_owned),
                });
            }
        }
    }

    /// Read after the viewer reaches Ready. The driver can fall back to load after a refused resume.
    pub(super) fn opened(
        &self,
        harness: LaunchHarness,
        previous: Option<&str>,
    ) -> anyhow::Result<String> {
        anyhow::ensure!(!self.overflow, "too many ACP calls during startup");
        let reply = |method: &str| {
            self.calls
                .iter()
                .find(|c| c.method == method)
                .and_then(|c| c.reply.as_ref())
                .filter(|r| r.ok)
        };
        anyhow::ensure!(
            reply("initialize").and_then(|r| r.version) == Some(1),
            "expected ACP protocol version 1"
        );
        if let Some(id) = previous {
            anyhow::ensure!(
                !self.calls.iter().any(|c| c.method == "session/new"),
                "Restart opened a new conversation"
            );
            let resumed = self.calls.iter().any(|c| {
                matches!(c.method.as_str(), "session/resume" | "session/load")
                    && c.session.as_deref() == Some(id)
                    && c.reply.as_ref().is_some_and(|r| {
                        r.ok && r.session.as_deref().is_none_or(|returned| returned == id)
                    })
            });
            anyhow::ensure!(
                resumed,
                "Restart did not resume or load the original conversation"
            );
            return Ok(id.into());
        }
        let new =
            reply("session/new").ok_or_else(|| anyhow::anyhow!("missing session/new result"))?;
        anyhow::ensure!(
            new.modes,
            "session/new lacks a configOptions entry `mode` with options"
        );
        new.session
            .clone()
            .filter(|id| {
                farhelm_supervisor::agent_kind::accepts_reported_conversation(
                    harness.agent_kind(),
                    id,
                )
            })
            .ok_or_else(|| anyhow::anyhow!("invalid session/new ID"))
    }

    /// Require the actual reply as well as the translated viewer event.
    fn completed(&self, session: &str) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.overflow
                && self.prompts().any(|c| c.session.as_deref() == Some(session)
                    && c.reply
                        .as_ref()
                        .is_some_and(|r| r.ok && r.stop.as_deref() == Some("end_turn"))),
            "no successful ACP prompt for the expected conversation"
        );
        Ok(())
    }

    // Wire checks for acp_mid_turn_prompt. Keep request matching private to this module.

    /// Stop waiting for a command that the agent finished its turn without starting.
    pub(super) fn first_answered(&self) -> bool {
        self.prompts().next().is_some_and(|p| p.reply.is_some())
    }

    /// While the command holds the first turn open, its reply must still be outstanding.
    pub(super) fn holding(&self, session: &str) -> anyhow::Result<()> {
        let mut prompts = self.prompts();
        anyhow::ensure!(
            prompts
                .next()
                .is_some_and(|p| p.session.as_deref() == Some(session) && p.reply.is_none())
                && prompts.next().is_none()
                && self.cancel.is_none()
                && !self.overflow,
            "expected one open prompt while the command was running"
        );
        Ok(())
    }

    /// The driver finishes the first turn locally. Only the peer's reply, received after we sent prompt two,
    /// establishes that the agent advanced as well. Reject a second turn that has already ended.
    pub(super) fn carried(&self, session: &str) -> anyhow::Result<bool> {
        let mut prompts = self.prompts();
        let first = prompts
            .next()
            .ok_or_else(|| anyhow::anyhow!("no first prompt"))?;
        let second = prompts.next();
        anyhow::ensure!(
            !self.overflow && self.cancel.is_none() && prompts.next().is_none(),
            "unexpected cancel or extra ACP requests during handoff"
        );
        if let Some(next) = second {
            anyhow::ensure!(
                next.id != first.id
                    && next.session.as_deref() == Some(session)
                    && next.reply.is_none(),
                "second prompt closed early or targeted a different session"
            );
        }
        let Some(reply) = first.reply.as_ref() else {
            return Ok(false);
        };
        anyhow::ensure!(
            second.is_some()
                && reply.prompts_sent == 2
                && reply.ok
                && reply.stop.as_deref() == Some("end_turn"),
            "expected end_turn for prompt one after sending prompt two"
        );
        Ok(true)
    }

    /// A cancel is a notification. Check both the session it named and the outstanding prompt it interrupted.
    pub(super) fn second_finished(&self, session: &str, cancelled: bool) -> anyhow::Result<()> {
        let expected = if cancelled { "cancelled" } else { "end_turn" };
        let reply = self.prompts().nth(1).and_then(|p| p.reply.as_ref());
        anyhow::ensure!(
            !self.overflow
                && self.cancel.as_deref() == cancelled.then_some(session)
                && reply.is_some_and(|r| r.ok
                    && r.prompts_sent == 2
                    && r.after_cancel == cancelled
                    && r.stop.as_deref() == Some(expected)),
            "expected prompt two to finish with {expected} on the wire"
        );
        Ok(())
    }

    fn prompts(&self) -> impl Iterator<Item = &Call> {
        self.calls.iter().filter(|c| c.method == "session/prompt")
    }
}

/// Whether a `session/new` result carries the one place Farhelm takes Antigravity's permission modes from: a
/// `configOptions` entry with ID `mode` and at least one choice, listed directly or inside a group (R-3CZP5). The
/// deprecated `modes` field is ignored, as Farhelm ignores it, so it neither helps nor is missed.
fn offers_modes(result: &Value) -> bool {
    fn any_choice(options: &Value) -> bool {
        options.as_array().is_some_and(|options| {
            options.iter().any(|option| match option.get("options") {
                Some(group) => any_choice(group),
                None => option["value"]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()),
            })
        })
    }
    result["configOptions"].as_array().is_some_and(|entries| {
        entries
            .iter()
            .find(|entry| entry["id"] == "mode")
            .is_some_and(|entry| any_choice(&entry["options"]))
    })
}

/// Each case uses one test supervisor. Its tap sees one conversation at a time.
pub(super) async fn with_acp(
    harness: LaunchHarness,
    permissions: LaunchPermission,
    run: impl AsyncFnOnce(DriftEnv<'_>, farhelm_proto::SessionLaunch, &Mutex<Wire>) -> DriftResult,
) -> DriftResult {
    let wire = Arc::new(Mutex::new(Wire::default()));
    let capture = wire.clone();
    let seams = SupervisorSeams {
        direct_wire_tap: Some(Arc::new(move |direction, line| {
            capture.lock().unwrap().record(direction, line)
        })),
        ..Default::default()
    };
    let selection = LaunchSelection {
        harness,
        permissions: Some(permissions),
        custom_agent: None,
        model: None,
        effort: None,
        guarded_reviewer: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: None,
    };
    with_drift_supervisor_core(AGY, None, selection, None, seams, async |env, launch| {
        run(env, launch, &wire).await
    })
    .await
}

/// Use the same prerequisite policy as the terminal cases, including the cutoff after a successful turn.
pub(super) fn failure(viewer: &DirectViewer, turned: bool, reason: &str) -> DriftError {
    let text = viewer.text(1).to_lowercase();
    println!(
        "direct agent phase={:?}, finished={}, detached={:?}",
        phase(viewer),
        viewer.turns_finished(1),
        viewer.detached
    );
    // The viewer can contain arbitrary tool output. Keep even a refusal's diagnostic out of the verdict.
    match refusal(&text, "", turned) {
        Some(DriftError::CouldNotRun(_)) => DriftError::CouldNotRun(format!(
            "{reason} (vendor prerequisite: {})",
            auth_block(&text)
                .or_else(|| usage_block(&text))
                .unwrap_or("unavailable")
        )),
        _ => anyhow::anyhow!("{reason}").into(),
    }
}

/// The snapshot can already be ready or failed when we attach.
fn phase(viewer: &DirectViewer) -> Option<Phase> {
    viewer.on(1).iter().rev().find_map(|e| match e {
        Event::Snapshot(s) => Some(s.phase),
        Event::PhaseChanged { phase } => Some(*phase),
        _ => None,
    })
}

/// A load can invalidate an early viewer before replay. Reconnect to the replacement stream within the
/// same startup deadline. Each connection has its own event history so earlier replies cannot satisfy recall.
///
/// Every step waits for what is left of that one deadline, rather than an outer timeout cutting them all off: only the
/// step that ran out can name itself, and only a wait that ends inside this function still has the viewer to look for
/// a login or usage refusal in. A later pass has less than the whole limit, so each error also gives the total.
pub(super) async fn attach(
    env: &DriftEnv<'_>,
    id: &str,
    turned: bool,
) -> Result<DirectViewer, DriftError> {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    let left = || deadline.saturating_duration_since(tokio::time::Instant::now());
    let in_all = |error: String| format!("{error} (all startup steps share {START_LIMIT:?})");
    loop {
        if left().is_zero() {
            return Err(anyhow::anyhow!(
                "the attachment kept being replaced for {START_LIMIT:?} without becoming ready"
            )
            .into());
        }
        let mut viewer = DirectViewer::try_connect(env.sup, LOOKUP_LIMIT.min(left()))
            .await
            .map_err(|error| anyhow::Error::msg(in_all(error)))?;
        if let Err(error) = viewer.try_attach_once_served(id, 1, left()).await {
            if viewer.detached.contains_key(&1) {
                pace().await;
                continue;
            }
            return Err(failure(&viewer, turned, &in_all(error)));
        }
        viewer
            .try_until("direct agent startup", left(), |v| {
                phase(v) != Some(Phase::Starting) || v.detached.contains_key(&1)
            })
            .await
            .map_err(|e| failure(&viewer, turned, &in_all(e)))?;
        if viewer.detached.contains_key(&1) {
            pace().await;
            continue;
        }
        if phase(&viewer) != Some(Phase::Ready) {
            return Err(failure(&viewer, turned, "direct agent setup failed"));
        }
        return Ok(viewer);
    }
}

/// Send through the attached viewer so the supervisor owns checkpointing and delivery.
/// Mint the ID here so repeated probe text still denotes separate sends (R-QEZRK).
pub(super) async fn prompt(viewer: &mut DirectViewer, text: &str) -> DriftResult {
    viewer
        .try_input(
            1,
            &DirectAgentInput::SendPrompt {
                intent: Default::default(),
                steer_turn: None,
                synthetic: false,
                text: text.into(),
                attachments: vec![],
                recordings: Vec::new(),
                prompt_id: uuid::Uuid::new_v4().to_string(),
            },
            LOOKUP_LIMIT,
        )
        .await
        .map_err(anyhow::Error::msg)?;
    Ok(())
}

/// The echo and the carried transcript can both contain the expected words. Only count new assistant text.
pub(super) async fn finish(
    viewer: &mut DirectViewer,
    count: usize,
    expected: &str,
    turned: bool,
) -> DriftResult {
    viewer
        .try_until("direct agent turn completion", TURN_LIMIT, |v| {
            v.turns_finished(1) >= count
                || v.detached.contains_key(&1)
                || matches!(
                    v.on(1).last(),
                    Some(Event::Exited { .. } | Event::PermissionRequested(_))
                )
        })
        .await
        .map_err(|e| failure(viewer, turned, &e))?;
    let mut answer = String::new();
    let mut started = false;
    for event in viewer.on(1) {
        match event {
            Event::TurnStarted { .. } => {
                answer.clear();
                started = true;
            }
            Event::AssistantTextDelta { text, .. } if started => answer.push_str(text),
            _ => {}
        }
    }
    if !matches!(
        viewer.on(1).last(),
        Some(Event::TurnFinished {
            stop_reason: StopReason::EndTurn,
            ..
        })
    ) || !answer.contains(expected)
    {
        return Err(failure(
            viewer,
            turned,
            "the turn did not finish with the expected reply",
        ));
    }
    Ok(())
}

/// Restart has to preserve what the first turn taught the agent, even on a vendor that implements only load.
async fn execute(harness: LaunchHarness) -> DriftResult {
    with_acp(
        harness,
        LaunchPermission::Guarded,
        async |env, launch, wire| {
            env.with_session(launch, Default::default(), async |id| {
                let label = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
                let mut viewer = attach(&env, id, false).await?;
                let original = wire.lock().unwrap().opened(harness, None)?;
                prompt(
                    &mut viewer,
                    &format!("Remember my test label {label}. Reply only {label}. No tools."),
                )
                .await?;
                finish(&mut viewer, 1, &label, false).await?;
                wire.lock().unwrap().completed(&original)?;
                drop(viewer);
                // The new agent starts numbering requests from zero again.
                *wire.lock().unwrap() = Wire::default();
                env.client.restart_session(id, true).await?;
                let mut resumed = attach(&env, id, true).await?;
                wire.lock().unwrap().opened(harness, Some(&original))?;
                prompt(&mut resumed, RECALL_PROMPT).await?;
                finish(&mut resumed, 1, &format!("RECALL-{label}"), true).await?;
                wire.lock().unwrap().completed(&original)?;
                Ok(())
            })
            .await
        },
    )
    .await
}

/// Both sides can issue request 1. A permission request or another prompt's answer must leave ours open.
#[farhelm_testtrace::test]
fn only_a_matching_reply_can_finish_a_prompt() {
    use DirectWireDirection::{FromAgent, ToAgent};
    let mut wire = Wire::default();
    wire.record(
        ToAgent,
        br#"{"id":1,"method":"session/prompt","params":{"sessionId":"s"}}"#,
    );
    wire.record(
        FromAgent,
        br#"{"id":1,"method":"session/request_permission"}"#,
    );
    wire.record(FromAgent, br#"{"id":2,"result":{"stopReason":"end_turn"}}"#);
    assert!(wire.completed("s").is_err());
    wire.record(FromAgent, br#"{"id":1,"result":{"stopReason":"end_turn"}}"#);
    assert!(wire.completed("different").is_err());
    wire.completed("s").unwrap();
}

/// The live check must ask for exactly the menu Farhelm reads. Asking for more fails an agent that dropped the
/// deprecated field, and asking for less passes one whose modes Farhelm cannot offer. Specified: a new conversation is
/// accepted with a `mode` option holding a choice, directly or in a group, and refused with only the deprecated
/// `modes`, only other options, no choice, a choice without a value, or only an empty group.
#[farhelm_testtrace::test]
fn a_new_conversation_must_offer_the_mode_option_farhelm_reads() {
    use DirectWireDirection::{FromAgent, ToAgent};
    let opened = |menus: Value| {
        let mut result = serde_json::json!({"sessionId": "d3c1f0a2-5b7e-4c43-9d57-0a6f3b1c2e44"});
        result
            .as_object_mut()
            .unwrap()
            .extend(menus.as_object().unwrap().clone());
        let mut wire = Wire::default();
        wire.record(ToAgent, br#"{"id":0,"method":"initialize"}"#);
        wire.record(FromAgent, br#"{"id":0,"result":{"protocolVersion":1}}"#);
        wire.record(ToAgent, br#"{"id":1,"method":"session/new"}"#);
        let reply = serde_json::json!({"id": 1, "result": result});
        wire.record(FromAgent, reply.to_string().as_bytes());
        wire.opened(LaunchHarness::AntigravityAcp, None)
    };
    let choice = serde_json::json!({"value": "auto", "name": "Auto"});
    // Another option with a usable choice comes first, so neither its position nor its choices may stand in.
    let mode = |options: Value| {
        serde_json::json!({"configOptions": [
            {"id": "model", "options": [choice]},
            {"id": "mode", "options": options},
        ]})
    };
    opened(mode(serde_json::json!([choice]))).unwrap();
    opened(mode(
        serde_json::json!([{"group": "g", "options": [choice]}]),
    ))
    .unwrap();
    for refused in [
        serde_json::json!({"modes": {"availableModes": [{"id": "auto", "name": "Auto"}]}}),
        serde_json::json!({"configOptions": [{"id": "model", "options": [choice]}]}),
        mode(serde_json::json!([])),
        mode(serde_json::json!([{"value": "", "name": "Auto"}])),
        mode(serde_json::json!([{"group": "g", "options": []}])),
    ] {
        let error = opened(refused.clone()).expect_err("no usable mode option");
        assert!(error.to_string().contains("`mode`"), "{refused}: {error}");
    }
}

/// Looking only at the final set of replies would also accept sequential prompts, or a cancel that arrived
/// too late. Exercise both orderings without depending on vendor timing.
#[farhelm_testtrace::test]
fn wire_requires_overlap_and_cancel_before_reply() {
    use DirectWireDirection::{FromAgent, ToAgent};
    let first = br#"{"id":1,"method":"session/prompt","params":{"sessionId":"s"}}"#;
    let second = br#"{"id":2,"method":"session/prompt","params":{"sessionId":"s"}}"#;
    let ended = br#"{"id":1,"result":{"stopReason":"end_turn"}}"#;
    let cancel = br#"{"method":"session/cancel","params":{"sessionId":"s"}}"#;
    let stopped = br#"{"id":2,"result":{"stopReason":"cancelled"}}"#;

    let mut sequential = Wire::default();
    sequential.record(ToAgent, first);
    sequential.record(FromAgent, ended);
    sequential.record(ToAgent, second);
    assert!(sequential.carried("s").is_err());

    for early in [false, true] {
        let mut wire = Wire::default();
        wire.record(ToAgent, first);
        wire.holding("s").unwrap();
        wire.record(ToAgent, second);
        assert!(!wire.carried("s").unwrap());
        wire.record(FromAgent, ended);
        assert!(wire.carried("s").unwrap());
        if early {
            wire.record(ToAgent, cancel);
        }
        wire.record(FromAgent, stopped);
        if !early {
            wire.record(ToAgent, cancel);
        }
        assert_eq!(wire.second_finished("s", true).is_ok(), early);
    }
}
