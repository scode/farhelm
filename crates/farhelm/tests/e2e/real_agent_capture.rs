//! Parent of the opt-in real-agent drift suite ([`drift`], run through
//! `scripts/run-harness-drift.py`; `docs/harness-drift-tests.md`), and the
//! few helpers its categories share.
//!
//! Fixture tests exercise the supervisor without credentials; the drift
//! cases run the real, installed agent CLIs to show that what Farhelm relies
//! on still holds for the release users get, such as launch flags, conversation
//! reports and Restart, model and effort choices, permission and trust
//! choices, and children (subagents and shelled-out copies of the agent)
//! that must not take over the session's conversation. They are ignored
//! tests that need vendor authentication and network access, and are never
//! part of ordinary CI.
//!
//! The cases run the agent the way a shipped supervisor does, in a terminal
//! host of its own. The agent is driven through an ordinary grid attachment
//! and read from the supervisor's own emulator of its host
//! (`agent_host_for_test`), never through a second connection to the host,
//! which would take it over from the supervisor.

use crate::harness::*;
use crate::hook_identity::ServeTask;

mod drift;

/// How much of the agent's screen text a drift case reads at once, from the
/// supervisor's emulator (`screen_tail`) or from a [`StreamText`]'s tail:
/// far more than even a 200-column terminal's screen text, so a screen read
/// always returns the whole screen.
const SCREEN_BYTES: usize = 64 * 1024;

/// The text a grid attachment's stream carried (`harness::grid_text`: every
/// row it sent, each time it changed, and every history line), newest
/// [`STREAM_TEXT_CAP`] bytes of it.
///
/// For an oracle that must not depend on what the screen still shows when
/// it is read: text that was on the screen, or entered the scrollback, is
/// here even after the program redrew over it. It says nothing about order
/// or count (a row is here once per version of it).
#[derive(Clone, Default)]
struct StreamText(Arc<std::sync::Mutex<Vec<u8>>>);

/// How much of a stream's text [`StreamText`] keeps: far more than one
/// screen and its recent history, bounded because a TUI repainting for
/// minutes sends megabytes of rows.
const STREAM_TEXT_CAP: usize = 1024 * 1024;

impl StreamText {
    /// Drain `stream` for the rest of the attachment, keeping its text; the
    /// returned task ends with the stream.
    fn record(&self, mut stream: TermStream) -> tokio::task::JoinHandle<()> {
        let kept = Arc::clone(&self.0);
        tokio::spawn(async move {
            while let Some(event) = stream.recv().await {
                if let TermEvent::Data(bytes) = event {
                    let mut kept = kept.lock().expect("the stream text");
                    kept.extend_from_slice(&grid_text(&bytes));
                    let excess = kept.len().saturating_sub(STREAM_TEXT_CAP);
                    kept.drain(..excess);
                }
            }
        })
    }

    /// Everything kept, as text.
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("the stream text")).into_owned()
    }

    /// The newest `max` bytes kept, as text, for a failure message.
    fn tail(&self, max: usize) -> String {
        let kept = self.0.lock().expect("the stream text");
        String::from_utf8_lossy(&kept[kept.len().saturating_sub(max)..]).into_owned()
    }
}

/// Bring up a supervisor that is genuinely LISTENING on its unix socket,
/// and one client for it.
///
/// The drift cases cannot use the in-process duplex pipe most of the e2e
/// suite rides on: the hook is a separate process whose only way back to the
/// supervisor is `FARHELM_SUPERVISOR_SOCK`.
///
/// The accept loop comes back as a [`ServeTask`] rather than a bare
/// `JoinHandle`, because dropping a `JoinHandle` DETACHES its task instead
/// of stopping it: a test that failed an assertion would leave the loop
/// running against a state directory that is about to be deleted, holding
/// an `Arc<Supervisor>` alive for the rest of the binary's run. The guard
/// aborts on drop and its [`ServeTask::stop`] reports a `serve()` that
/// ended any other way.
///
/// Callers pass default seams unless they must redirect a directory, and
/// that is the point: hooks are on by default, and the agent runs in a
/// terminal host started from the built `farhelm`, so this exercises the
/// configuration a user gets. The drift cases redirect only the vendor
/// configuration directories of agents with global hook files
/// (`drift/private_config.rs`).
///
/// The one supervisor in the suite built without `harness::new_supervisor`'s
/// private `CODEX_HOME`: these cases run the user's installed, logged-in
/// Codex, which needs its real home. A hooked Codex launch here writes its
/// per-launch profile into that home (R-T7RS3); the drift cases, its only
/// callers, Delete every session they create whatever the check did, which
/// unlinks it. A supervisor crash mid-case can still leave one behind. A case that wants a private home puts
/// `CODEX_HOME` in `seams.launch_env` (`drift::codex_home_launch_env`) and, unless its shell skips the user's
/// startup files, in the launch's wrapper prefix too (`drift::codex_home_wrapper`).
async fn serving_supervisor(
    state: &std::path::Path,
    seams: SupervisorSeams,
) -> (Arc<Supervisor>, Arc<SupervisorClient>, ServeTask) {
    let sup = Supervisor::new_with_seams(
        state,
        farhelm_bin().into(),
        SupervisorTimeouts::default(),
        seams,
    )
    .await
    .expect("supervisor");
    let accepting = ServeTask::spawn(&sup, state).await;
    let client = connect_client(&sup).await;
    (sup, client, accepting)
}

/// Extract the exact runtime id the hook reported. Stored locators carry other evidence for the later resume check
/// (Claude's, the transcript Restart checks for), and that evidence can come or go between reports of one conversation,
/// so comparisons between captures and against the hook log go through this id rather than the stored text.
///
/// Codex, Grok, Claude, Pi and OMP locators are parsed; text with no known prefix (a bare id) comes back whole. Pi
/// and OMP go through the supervisor's own locator parser (`agent_kind::parse_locator`). Every drift category shares
/// this one helper, so all of them compare the same ID for a given locator.
///
/// Panics when a known prefix carries a locator it cannot read. Callers pass locators the supervisor stored, which its
/// own locator parser accepted first, so a panic means the stored shape changed rather than that a vendor misbehaved;
/// a caller holding unvalidated text must not pass it here.
fn reported_runtime_identity(conversation: &str) -> String {
    use farhelm_supervisor::agent_kind::{LocatorVendor, parse_locator};
    for (prefix, vendor) in [("omp:", LocatorVendor::Omp), ("pi:", LocatorVendor::Pi)] {
        if conversation.starts_with(prefix) {
            return parse_locator(vendor, conversation)
                .expect("the stored locator parses")
                .session_id;
        }
    }
    let Some((locator, field)) = conversation
        .strip_prefix("codex:")
        .map(|locator| (locator, "runtime_session_id"))
        .or_else(|| {
            conversation
                .strip_prefix("grok:")
                .map(|locator| (locator, "session_id"))
        })
        .or_else(|| {
            conversation
                .strip_prefix("claude:")
                .map(|locator| (locator, "session_id"))
        })
    else {
        return conversation.to_string();
    };
    serde_json::from_str::<serde_json::Value>(locator)
        .expect("the stored locator is valid JSON")
        .get(field)
        .and_then(serde_json::Value::as_str)
        .expect("the locator carries the hook's runtime session id")
        .to_string()
}

/// Locator reports carry the ID before their file evidence, which can be sanitized or cut short in the log.
/// Compare the JSON string field without relying on the rest of the logged locator being parseable.
fn hook_log_names_identity(reported: &str, identity: &str) -> bool {
    reported == identity
        || (["grok:", "pi:", "omp:"]
            .into_iter()
            .any(|prefix| reported.starts_with(prefix))
            && reported.contains(&format!("\"session_id\":{}", serde_json::json!(identity))))
}

/// First `name` on `PATH` that is an executable regular file.
fn which_binary(name: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| {
            std::fs::metadata(candidate).is_ok_and(|m| {
                use std::os::unix::fs::PermissionsExt;
                m.is_file() && m.permissions().mode() & 0o111 != 0
            })
        })
}
