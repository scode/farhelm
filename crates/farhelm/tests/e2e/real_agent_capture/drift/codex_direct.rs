//! A live app server must accept the trust override, apply a follow-up to
//! the running turn and reopen the same conversation after Restart.

use super::acp_base::{attach, failure, finish, prompt};
use super::*;
use crate::direct_viewer::DirectViewer;
use farhelm_proto::LaunchPermission;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput as Event, PromptIntent, WaitsOn,
};
use farhelm_supervisor::DirectWireDirection;
use serde_json::Value;
use std::sync::Mutex;

drift_cases! {
    execute;
    drift_codex_direct => CodexDirect,
}

/// Count this single case in each inventory it exercises. Direct agents have
/// no terminal screen and Codex steers an existing turn instead of replacing it.
pub(super) fn covers(harness: LaunchHarness) -> bool {
    HARNESSES.contains(&harness)
}

/// Keep only the facts the viewer cannot establish. The configuration can
/// contain secrets and the thread can include the entire conversation.
#[derive(Default)]
struct Wire {
    cwd: Option<String>,
    trusted: bool,
    root: Option<String>,
    resumed: bool,
    starts: usize,
    steers: usize,
    turn_ended: bool,
}

impl Wire {
    /// Read trust before thread/start can save its own choice for this
    /// workspace. A later read would pass even if Farhelm lost the override.
    fn record(&mut self, direction: DirectWireDirection, line: &[u8]) {
        let Ok(msg) = serde_json::from_slice::<Value>(line) else {
            return;
        };
        let params = &msg["params"];
        match direction {
            DirectWireDirection::ToAgent => match msg["method"].as_str() {
                Some("config/read") if self.starts == 0 => {
                    self.cwd = params["cwd"].as_str().map(str::to_owned);
                }
                Some("thread/start") => self.starts += 1,
                Some("turn/steer") => self.steers += 1,
                Some("thread/resume") => {
                    self.resumed = self
                        .root
                        .as_deref()
                        .is_some_and(|id| params["threadId"] == id);
                }
                _ => {}
            },
            DirectWireDirection::FromAgent => {
                let result = &msg["result"];
                if msg["method"] == "turn/completed"
                    && self
                        .root
                        .as_deref()
                        .is_some_and(|id| params["threadId"] == id)
                {
                    self.turn_ended = true;
                }
                if self.starts == 0
                    && let Some(cwd) = &self.cwd
                {
                    self.trusted |=
                        result["config"]["projects"][cwd.as_str()]["trust_level"] == "trusted";
                }
                if self.starts == 1 && self.root.is_none() {
                    self.root = result["thread"]["id"].as_str().map(str::to_owned);
                }
            }
        }
    }
}

/// Only the steer names the label. Codex must accept it while the first
/// turn is still waiting on the shell and add it to the conversation before
/// that turn ends. Its answer must survive Restart.
async fn execute(harness: LaunchHarness) -> DriftResult {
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
        permissions: Some(LaunchPermission::Guarded),
        workspace_trust: Some(true),
        custom_agent: None,
        model: None,
        effort: None,
        guarded_reviewer: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
    };
    with_drift_supervisor_core("codex", None, selection, None, seams, async |env, launch| {
        let flags = HoldFlags::install(env.work, TURN_LIMIT * 2)?;
        env.with_session(launch, Default::default(), async |id| {
            let label = uuid::Uuid::new_v4().simple().to_string()[..8].to_uppercase();
            let mut viewer = attach(&env, id, false).await?;
            if !wire.lock().unwrap().trusted {
                return Err(anyhow::anyhow!("Codex did not report trust for the test workspace").into());
            }
            prompt(
                &mut viewer,
                "Run exactly `sh hold.sh` once in this folder. Wait for it to finish. No other commands.",
            ).await?;
            let steer_id = steer(&mut viewer, &flags, &label, &wire).await?;
            finish(&mut viewer, 1, &label, false).await?;
            // The turn's end is the last event here. Farhelm shows the
            // message only on the item that Codex adds for it, which no
            // fixture can show that the vendor still sends.
            let rows = viewer
                .on(1)
                .iter()
                .filter(|e| {
                    matches!(e, Event::UserPrompt { prompt_id: Some(id), .. } if *id == steer_id)
                })
                .count();
            if rows != 1 {
                return Err(anyhow::anyhow!("Codex added the steer {rows} times before the turn ended").into());
            }
            if flags.outcome().as_deref() != Some("released") || wire.lock().unwrap().steers != 1 {
                return Err(anyhow::anyhow!("expected one steer and command release: {}", flags.state()).into());
            }
            drop(viewer);
            env.client.restart_with_inactive_goal_for_drift(id).await?;
            let mut resumed = attach(&env, id, true).await?;
            {
                let observed = wire.lock().unwrap();
                if observed.starts != 1 || !observed.resumed {
                    return Err(anyhow::anyhow!("Restart did not resume the original thread").into());
                }
            }
            prompt(&mut resumed, RECALL_PROMPT).await?;
            finish(&mut resumed, 1, &format!("RECALL-{label}"), true).await
        }).await
    }).await
}

/// A running clock alone doesn't prove Codex has work in flight. Wait for
/// the script's heartbeat and keep it held until the viewer sees acceptance.
/// Returns the steer's prompt ID.
async fn steer(
    viewer: &mut DirectViewer,
    flags: &HoldFlags,
    label: &str,
    wire: &Mutex<Wire>,
) -> Result<String, DriftError> {
    viewer
        .try_until("first turn", TURN_LIMIT, |v| {
            v.on(1)
                .iter()
                .any(|e| matches!(e, Event::TurnStarted { .. } | Event::Exited { .. }))
        })
        .await
        .map_err(|e| failure(viewer, false, &e))?;
    let Some(turn) = viewer.on(1).iter().find_map(|event| match event {
        Event::TurnStarted { turn, .. } => Some(*turn),
        _ => None,
    }) else {
        return Err(failure(viewer, false, "Codex did not start a turn"));
    };
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    while flags
        .heartbeat_age()
        .is_none_or(|age| age >= HEARTBEAT_STALE)
    {
        if wire.lock().unwrap().turn_ended || tokio::time::Instant::now() >= deadline {
            // The script cannot publish a heartbeat after a login refusal.
            // Read the reason from the viewer before classifying the run.
            let _ = viewer
                .try_until("early refusal", LOOKUP_LIMIT, |v| {
                    v.turns_finished(1) != 0 || v.detached.contains_key(&1)
                })
                .await;
            return Err(failure(
                viewer,
                false,
                &format!("no command heartbeat: {}", flags.state()),
            ));
        }
        pace().await;
    }
    let prompt_id = uuid::Uuid::new_v4().to_string();
    viewer
        .try_input(
            1,
            &DirectAgentInput::SendPrompt {
                synthetic: false,
                text: format!(
                    "Remember my test label {label}. When the command finishes, reply only {label}."
                ),
                attachments: vec![],
                recordings: vec![],
                prompt_id: prompt_id.clone(),
                intent: PromptIntent::Default,
                steer_turn: Some(turn),
            },
            LOOKUP_LIMIT,
        )
        .await
        .map_err(anyhow::Error::msg)?;
    viewer
        .try_until("steer acceptance", LOOKUP_LIMIT, |v| {
            v.on(1).iter().any(|event| match event {
                Event::QueueUpdated { prompts, .. } => prompts.iter().any(|p| {
                    p.prompt_id == prompt_id
                        && p.wait.is_some_and(|wait| wait.on == WaitsOn::CurrentStep)
                }),
                // Codex reads it at once if it gave the command back to
                // the model early.
                Event::UserPrompt {
                    prompt_id: Some(id),
                    ..
                } => *id == prompt_id,
                _ => false,
            }) || v.turns_finished(1) != 0
        })
        .await
        .map_err(|e| failure(viewer, false, &format!("{e}: {}", flags.state())))?;
    if viewer.turns_finished(1) != 0
        || wire.lock().unwrap().turn_ended
        || flags.outcome().is_some()
        || flags
            .heartbeat_age()
            .is_none_or(|age| age >= HEARTBEAT_STALE)
    {
        return Err(failure(
            viewer,
            false,
            &format!("turn ended before steer: {}", flags.state()),
        ));
    }
    std::fs::write(&flags.release, "release").map_err(anyhow::Error::from)?;
    Ok(prompt_id)
}

/// An automatic trust write during startup and a restart into a different
/// thread must both fail the live case, even if the viewer looks normal.
#[farhelm_testtrace::test]
fn trust_must_precede_start_and_resume_must_name_the_root() {
    use DirectWireDirection::{FromAgent, ToAgent};
    for before in [false, true] {
        let mut wire = Wire::default();
        wire.record(
            ToAgent,
            br#"{"method":"config/read","params":{"cwd":"/work"}}"#,
        );
        let config = br#"{"result":{"config":{"projects":{"/work":{"trust_level":"trusted"}}}}}"#;
        if before {
            wire.record(FromAgent, config);
        }
        wire.record(ToAgent, br#"{"method":"thread/start"}"#);
        wire.record(FromAgent, br#"{"result":{"thread":{"id":"root"}}}"#);
        wire.record(FromAgent, config);
        assert_eq!(wire.trusted, before);
        wire.record(
            ToAgent,
            br#"{"method":"thread/resume","params":{"threadId":"other"}}"#,
        );
        assert!(!wire.resumed);
        wire.record(
            ToAgent,
            br#"{"method":"thread/resume","params":{"threadId":"root"}}"#,
        );
        assert!(wire.resumed);
    }
}
