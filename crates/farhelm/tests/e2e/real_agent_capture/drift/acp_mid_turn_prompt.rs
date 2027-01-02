//! Does Antigravity carry the same command into a second turn? A translated TurnFinished is insufficient.
//! Check the replies on the wire and the shell's lifetime before Delete gets a chance to end it.

use super::acp_base::{Wire, attach, failure, finish, prompt, with_acp};
use super::*;
use crate::direct_viewer::DirectViewer;
use farhelm_proto::LaunchPermission;
use farhelm_proto::direct_agent::{
    DirectAgentInput, DirectAgentOutput as Event, StopReason, StopTarget,
};
use std::sync::Mutex;

drift_cases! {
    execute;
    drift_antigravity_acp => AntigravityAcp,
}

/// A newly supported adapter should never start accepting mid-turn prompts without a corresponding live test.
#[farhelm_testtrace::test]
fn every_mid_turn_adapter_has_a_case() {
    for &harness in LaunchHarness::BUILT_INS {
        assert_eq!(
            HARNESSES.contains(&harness)
                || codex_direct::covers(harness)
                || claude_direct::covers(harness),
            !drifts_in_a_terminal(harness)
                && farhelm_supervisor::takes_prompt_mid_turn_for_test(harness.agent_kind()),
            "{harness:?}"
        );
    }
}

const START: &str = "Run exactly `sh hold.sh` once in this working directory using run_command. \
    Use a non-daemon background command with WaitMsBeforeAsync 100. No shell &, no other commands. \
    Leave it running and wait for its completion notification. Do not read or write files yourself.";
const FOLLOW_UP: &str = "Keep waiting for that same command to finish. Do not run another command or read files. \
    When the command finishes, reply with the random code from its last line of stdout.";

/// A cancellation must stop the command before teardown, independently of the normal release path.
/// Use a fresh workspace per session so neither run can satisfy the other's flag checks.
async fn execute(harness: LaunchHarness) -> DriftResult {
    with_acp(
        harness,
        LaunchPermission::Yolo,
        async |env, launch, wire| {
            for cancel in [false, true] {
                let work = env.work.join(if cancel { "cancel" } else { "release" });
                std::fs::create_dir(&work).map_err(anyhow::Error::from)?;
                let case = env.in_work(&work);
                let flags = HoldFlags::install(&work, TURN_LIMIT * 3)?;
                // This category needs an unpredictable last line. Only the release path reaches the end
                // of the shared script. A timeout exits before it can print the code.
                std::fs::OpenOptions::new()
                    .append(true)
                    .open(work.join("hold.sh"))
                    .and_then(|mut f| f.write_all(b"cat release.flag\n"))
                    .map_err(anyhow::Error::from)?;
                *wire.lock().unwrap() = Wire::default();
                case.with_session(launch.clone(), Default::default(), async |id| {
                    let mut viewer = attach(&case, id, cancel).await?;
                    let session = wire.lock().unwrap().opened(harness, None)?;
                    prompt(&mut viewer, START).await?;
                    let shell = started(&flags, wire, &session, &mut viewer, cancel).await?;
                    prompt(&mut viewer, FOLLOW_UP).await?;
                    handoff(&flags, wire, &session, &shell).await?;
                    if cancel {
                        cancel_and_check(&flags, &shell, &mut viewer, wire, &session).await?;
                    } else {
                        release_and_check(&flags, &mut viewer).await?;
                    }
                    wire.lock().unwrap().second_finished(&session, cancel)?;
                    Ok(())
                })
                .await?;
            }
            Ok(())
        },
    )
    .await
}

/// Pin the script while its prompt is still open. A vendor refusal can end the turn without ever running it.
async fn started(
    flags: &HoldFlags,
    wire: &Mutex<Wire>,
    session: &str,
    viewer: &mut DirectViewer,
    turned: bool,
) -> Result<base::ChainEntry, DriftError> {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    while !flags.started.exists() {
        if wire.lock().unwrap().first_answered() {
            // Drain the viewer through the refusal for the usual login and usage checks.
            let _ = viewer
                .try_until("early completion", LOOKUP_LIMIT, |v| {
                    v.turns_finished(1) > 0
                })
                .await;
            return Err(failure(
                viewer,
                turned,
                "first ACP turn ended before hold.sh started",
            ));
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!("hold.sh never started: {}", flags.state()).into());
        }
        pace().await;
    }
    let shell = pin_shell(flags)?;
    // Sending the follow-up the instant the shell starts could race the model's ordinary reply.
    // Observe the open request and live shell together through a sustained hold. The wire can't
    // tell us whether the model is still generating, so this bounds what we can establish.
    let until = tokio::time::Instant::now() + Duration::from_secs(15);
    loop {
        require_running(flags, &shell)?;
        wire.lock().unwrap().holding(session)?;
        if tokio::time::Instant::now() >= until {
            break;
        }
        pace().await;
    }
    Ok(shell)
}

/// Read the start time as well as the PID so a recycled PID cannot stand in for the script.
fn pin_shell(flags: &HoldFlags) -> anyhow::Result<base::ChainEntry> {
    let pid = std::fs::read_to_string(&flags.started)?
        .trim()
        .parse::<u32>()?;
    base::parse_stat_line(&std::fs::read_to_string(format!("/proc/{pid}/stat"))?)
        .ok_or_else(|| anyhow::anyhow!("missing shell process identity"))
}

/// A stale flag by itself cannot show that the same shell is still waiting for the test.
fn require_running(flags: &HoldFlags, shell: &base::ChainEntry) -> anyhow::Result<()> {
    anyhow::ensure!(
        shell.is_live()?
            && !flags.release.try_exists()?
            && !flags.done.try_exists()?
            && flags
                .heartbeat_age()
                .is_some_and(|age| age < HEARTBEAT_STALE),
        "expected a live command waiting for release: {}",
        flags.state()
    );
    Ok(())
}

/// Require a new heartbeat after seeing the agent answer the first prompt. The last heartbeat before a kill
/// can still look fresh for several seconds.
async fn handoff(
    flags: &HoldFlags,
    wire: &Mutex<Wire>,
    session: &str,
    shell: &base::ChainEntry,
) -> anyhow::Result<()> {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    let mut at_reply = None;
    loop {
        require_running(flags, shell)?;
        if wire.lock().unwrap().carried(session)? {
            let beat = std::fs::metadata(&flags.alive)?.modified()?;
            if *at_reply.get_or_insert(beat) < beat {
                return Ok(());
            }
        }
        anyhow::ensure!(
            tokio::time::Instant::now() < deadline,
            "no live handoff (first reply seen: {}): {}",
            at_reply.is_some(),
            flags.state()
        );
        pace().await;
    }
}

/// The code first exists at release. Publish it atomically so the command cannot read an empty file.
async fn release_and_check(flags: &HoldFlags, viewer: &mut DirectViewer) -> DriftResult {
    let code = uuid::Uuid::new_v4().simple().to_string()[..10].to_owned();
    let tmp = flags.release.with_extension("tmp");
    std::fs::write(&tmp, format!("{code}\n"))
        .and_then(|()| std::fs::rename(tmp, &flags.release))
        .map_err(anyhow::Error::from)?;
    finish(viewer, 2, &code, true).await?;
    if flags.outcome().as_deref() != Some("released") {
        return Err(anyhow::anyhow!("command failed to report release: {}", flags.state()).into());
    }
    Ok(())
}

/// Absence of a heartbeat alone could mean a stalled shell. Check that it exited without taking the
/// release or timeout path and that Farhelm reported cancellation to the viewer.
async fn cancel_and_check(
    flags: &HoldFlags,
    shell: &base::ChainEntry,
    viewer: &mut DirectViewer,
    wire: &Mutex<Wire>,
    session: &str,
) -> DriftResult {
    require_running(flags, shell)?;
    if !wire.lock().unwrap().carried(session)? {
        return Err(anyhow::anyhow!("no carried turn to cancel: {}", flags.state()).into());
    }
    let turn = viewer
        .on(1)
        .iter()
        .rev()
        .find_map(|event| match event {
            Event::TurnStarted { turn, .. } => Some(*turn),
            _ => None,
        })
        .ok_or_else(|| anyhow::anyhow!("the prompt sent mid-turn started no turn"))?;
    let stop = DirectAgentInput::Stop {
        target: StopTarget::Turn { turn },
    };
    viewer
        .try_input(1, &stop, LOOKUP_LIMIT)
        .await
        .map_err(anyhow::Error::msg)?;
    viewer
        .try_until("cancelled turn", TURN_LIMIT, |v| {
            v.turns_finished(1) >= 2 || v.detached.contains_key(&1)
        })
        .await
        .map_err(|e| anyhow::anyhow!("{e}: {}", flags.state()))?;
    let reason = match viewer.on(1).last() {
        Some(Event::TurnFinished { stop_reason, .. }) => Some(stop_reason),
        _ => None,
    };
    if reason != Some(&StopReason::Cancelled) {
        return Err(
            anyhow::anyhow!("expected cancellation, got {reason:?}: {}", flags.state()).into(),
        );
    }
    let deadline = tokio::time::Instant::now() + LOOKUP_LIMIT;
    while shell.is_live()? {
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!("command survived cancellation: {}", flags.state()).into());
        }
        pace().await;
    }
    if flags.release.try_exists().map_err(anyhow::Error::from)?
        || flags.done.try_exists().map_err(anyhow::Error::from)?
    {
        return Err(
            anyhow::anyhow!("command ended independently of cancel: {}", flags.state()).into(),
        );
    }
    Ok(())
}
