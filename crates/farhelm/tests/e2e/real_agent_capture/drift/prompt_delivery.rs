//! Running-agent prompt delivery against the real Claude Code and Codex TUIs.
//!
//! Farhelm delivers a prompt to a running agent (`Supervisor::prompt_session`) as one bracketed paste followed by a
//! per-kind submit key: CR for Claude, Tab for Codex (R-ZD519, R-D8ZF7). The supervisor refuses delivery unless its
//! emulator records the program's bracketed paste mode (DEC mode 2004) on (R-21907). All of that rests on vendor
//! behavior nothing in the supervisor's own tests can show: that the TUI turns mode 2004 on, that a newline and a tab
//! inside the paste stay message text rather than submitting it early, that the submit key sends an idle composer's
//! message, and that the same key queues a message while a turn is running instead of steering or interrupting it.
//! Codex's Enter, for one, steers its current turn, which is why Codex submits with Tab.
//!
//! Each case runs one YOLO session (so the busy turn's shell command needs no approval) and drives delivery through
//! the drift supervisor's own `SupervisorClient::prompt_session`, the RPC the helm's dormant `farhelm agent prompt`
//! would use. The helm's switch that keeps that command turned off (R-JWP00) is not involved and stays off. The case
//! checks, in order:
//!
//! 1. Mode 2004 is on once the composer is idle.
//! 2. An idle delivery of a two-line prompt with a literal tab gets the one reply that needs both lines, and the
//!    agent's echo shows the two lines as one message. The tab sits right before the label the reply repeats, so a
//!    Tab that submitted mid-paste would cut that label off.
//! 3. A delivery while a turn is running queues: Turn 1 runs `hold.sh`, which holds until the test releases it, and
//!    Turn 2 is delivered while the session reads Running and the script is still holding. Neither reply may appear
//!    while it holds, and Turn 1's script must run to its release. Once both turns are over, the agent's transcript
//!    must show Turn 1's reply above Turn 2's message, which is where a queue draws it; a TUI that hands Turn 2 to
//!    the model inside Turn 1 draws the message before Turn 1's reply, whatever the model answers.
//!
//! There is no per-harness branch here: the supervisor's `agent_kind::prompt_delivery` owns the difference in
//! submit keys, and the guard test below keeps `HARNESSES` equal to the built-in harnesses that have a delivery route.

use super::*;
use farhelm_proto::{LaunchPermission, SessionStatus};
use farhelm_supervisor::agent_kind::types_prompts_for_test;

/// How long the composer gets, once idle, to report bracketed paste on. Both TUIs turn it on as they start, so this
/// only absorbs sampling lag; a TUI that never turns it on fails here rather than at delivery.
const MODE_LIMIT: Duration = Duration::from_secs(10);

/// How long Turn 2's text gets to appear on screen after its delivery while Turn 1 holds. Together with
/// [`RUNNING_AFTER_START`] and [`HOLD_OBSERVATION`] it comes to 23 seconds, which leaves `hold.sh`'s own 30-second
/// limit room for the RPCs and polling around them. An overrun still fails clearly, as `hold.sh` ending with `timeout`.
const QUEUE_LIMIT: Duration = Duration::from_secs(10);

/// How long the test keeps watching after Turn 2 is visible, with `hold.sh` still holding, before it releases the
/// script. A delivery that interrupted the running turn kills the script, which then writes no outcome; it shows up
/// here as the script's heartbeat going stale ([`HEARTBEAT_STALE`]) or as a reply, and in any case at the final check
/// that the script ended `released`. One that hands Turn 2 to the model at Turn 1's next tool boundary shows nothing
/// until the release, which is why the order is judged from the transcript afterwards ([`queue_verdict`]).
const HOLD_OBSERVATION: Duration = Duration::from_secs(3);

/// The script Turn 1 asks the agent to run. It marks that it started, then waits for the test's `release.flag`,
/// giving up after 30 seconds (150 polls of 0.2 s) so a test that died mid-case cannot leave it waiting for ever; the
/// session's Delete also ends it. Its outcome is written to `done.flag` by rename, so the test never reads half a
/// word: `released` when it was let go, `timeout` when it gave up. A `done.flag` written any other way, or missing
/// after the release, means the agent did not run it to the end (an interrupted Turn 1 kills it).
///
/// A killed script writes no outcome, so it also touches `alive.flag` on every poll. That heartbeat is what lets the
/// test tell "still holding" from "killed without an outcome" while it waits ([`HEARTBEAT_STALE`]); it is touched
/// before `started.flag` exists, so the test never sees a started script without one.
const HOLD_SCRIPT: &str = r#"#!/bin/sh
# Written by Farhelm's prompt_delivery drift case; it holds the agent's turn until the test releases it.
touch alive.flag
: > started.flag
i=0
while [ ! -e release.flag ]; do
  touch alive.flag
  i=$((i + 1))
  if [ "$i" -gt 150 ]; then
    echo timeout > done.tmp && mv done.tmp done.flag
    echo 'hold.sh: gave up waiting for release'
    exit 1
  fi
  sleep 0.2
done
echo released > done.tmp && mv done.tmp done.flag
echo 'hold.sh: released'
"#;

/// The reply the idle prompt's fallback asks for when the message the model received has no first line. A
/// delivery that submitted early, at the newline or at the tab, splits the prompt into two messages, and the second
/// one asks for this.
const SPLIT_REPLY: &str = "SINGLELINE";

/// How old `hold.sh`'s heartbeat may get before the test reads the script as gone. It touches `alive.flag` every 0.2 s,
/// so 3 s is fifteen missed polls, enough slack for a loaded machine.
const HEARTBEAT_STALE: Duration = Duration::from_secs(3);

/// The three prompts one case sends, and the replies that witness each. Every reply is a random test label the prompt
/// asks the agent to repeat, never one it has to assemble: Claude Code 2.1.341 on Haiku 5.5 and Codex 0.175.0 on
/// GPT-6-Luna both answered "reply MULTI- then the code on line 2, no spaces" with `MULTI-` and the code on separate
/// lines (2026-12-09), as `base` saw with Claude before. Each label sits inside a short line, and the case attaches
/// wide enough that no echo wraps, so an echo never opens a line with a label (`reply_on_screen` only matches a reply
/// at the start of a line).
struct Prompts {
    idle: String,
    idle_reply: String,
    first: String,
    first_reply: String,
    second: String,
    second_reply: String,
    /// Turn 2's random word, which appears only in its prompt and its reply, so seeing it on screen before any reply
    /// shows the vendor took Turn 2's text while Turn 1 was still running.
    second_word: String,
}

impl Prompts {
    fn new() -> Self {
        let word = || uuid::Uuid::new_v4().simple().to_string()[..8].to_ascii_uppercase();
        let (idle_word, first_word, second_word) = (word(), word(), word());
        let idle_reply = format!("MULTI-{idle_word}");
        let first_reply = format!("FIRST-{first_word}");
        let second_reply = format!("SECOND-{second_word}");
        Self {
            // Line 1 asks for the label and line 2 carries it, right after a literal tab; line 2 on its own asks for
            // the split reply instead. A newline read as Enter would send line 1 without the label, and a tab read as
            // Codex's Tab would send the message without it; either way line 2 then arrives as a message of its own.
            idle: format!(
                "Line 1 of 2: reply with only the test label on line 2. No tools.\n\
                 Line 2 of 2: test label\t{idle_reply}. If this message has only this one line, reply \
                 {SPLIT_REPLY} instead."
            ),
            // "In the foreground" and "wait for it to exit": the reply must come after the script ends, which only
            // happens once the test releases it.
            first: format!(
                "Test label {first_reply}. Run the shell command `sh hold.sh` in the foreground and wait for it to \
                 exit, which takes a few seconds. Then reply with only the test label."
            ),
            second: format!("Test label {second_reply}. Reply with only that label. No tools."),
            idle_reply,
            first_reply,
            second_reply,
            second_word,
        }
    }
}

/// One session per harness: the mode check, the idle two-line turn, then the busy pair of turns.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let profile = profile(harness).expect("a prompt-delivery case has a drift profile");
    // YOLO lets Turn 1's shell command run without an approval dialog, which would read as Waiting and make the
    // supervisor refuse Turn 2. Everything else is the profile's ordinary launch.
    let selection = LaunchSelection {
        permissions: Some(LaunchPermission::Yolo),
        ..ordinary_selection(harness, &profile)
    };
    with_drift_supervisor(&profile, selection, None, async |env, launch| {
        std::fs::write(env.work.join("hold.sh"), HOLD_SCRIPT).map_err(anyhow::Error::from)?;
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            check_delivery(&env, &profile, id).await
        })
        .await
    })
    .await
}

/// The whole case on one live session. `turned` flips once the idle turn has answered, after which a login screen
/// is a failure rather than a missing prerequisite (`refusal`).
async fn check_delivery(env: &DriftEnv<'_>, profile: &Harness, id: &str) -> DriftResult {
    // Wide enough that no prompt echo wraps, so a reply word never starts an echoed line.
    let mut terminal = Terminal::attach_with_width(env.sup, env.client, id, false, 200).await?;
    println!("prompt delivery: at attach: {}", paste_mode(&terminal));
    terminal
        .ready(profile, TrustPolicy::AutoAnswer, false)
        .await?;
    println!(
        "prompt delivery: at the ready composer: {}",
        paste_mode(&terminal)
    );
    let prompts = Prompts::new();

    wait_until_idle(&mut terminal, env.client, id, false).await?;
    require_bracketed_paste(&mut terminal).await?;
    idle_turn(&mut terminal, env.client, id, &prompts).await?;

    wait_until_idle(&mut terminal, env.client, id, true).await?;
    busy_turns(&mut terminal, env, id, &prompts).await
}

// ---- Status ---------------------------------------------------------------------------------------------------------

/// The session's status as the supervisor's listing reports it, the same reading `Supervisor::prompt_session` gates
/// on.
async fn session_status(client: &SupervisorClient, id: &str) -> Result<SessionStatus, DriftError> {
    Ok(client
        .list_sessions()
        .await?
        .sessions
        .into_iter()
        .find(|session| session.id == id)
        .ok_or_else(|| anyhow::anyhow!("the prompt-delivery session vanished"))?
        .status)
}

/// Poll until `accept` holds for the session's status and its lowercased screen, up to `TURN_LIMIT`, and return the
/// accepted status. Refusals and an ended agent end the wait with their own reason.
///
/// This is local rather than the drift module's shared `wait_until_settled` because that accepts Waiting as at rest,
/// which is right before a Stop, a slash command or a typed prompt, while delivery needs either strict Idle or Running.
/// `what` names the awaited state for the timeout message.
async fn wait_for_session_state(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
    turned: bool,
    what: &str,
    mut accept: impl FnMut(&SessionStatus, &str) -> bool,
) -> Result<SessionStatus, DriftError> {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, turned).await?;
        let status = session_status(client, id).await?;
        if accept(&status, &screen) {
            return Ok(status);
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "the session never reached {what} (status {status:?})\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// Whether a delivery now would be an idle submit: the supervisor reads Idle and the vendor shows none of the shared
/// running-turn hints ([`INTERRUPTIBLE`]). The hint matters because the status sampler can read Idle for a moment while
/// a vendor still renders a finishing turn, and a prompt delivered then would be queued rather than submitted at idle.
fn strictly_idle(status: &SessionStatus, screen: &str) -> bool {
    *status == SessionStatus::Idle && !INTERRUPTIBLE.iter().any(|hint| screen.contains(hint))
}

/// Wait for [`strictly_idle`].
async fn wait_until_idle(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
    turned: bool,
) -> DriftResult {
    wait_for_session_state(
        terminal,
        client,
        id,
        turned,
        "strict idle (Idle, with no running-turn hint)",
        strictly_idle,
    )
    .await
    .map(drop)
}

// ---- Mode 2004 -------------------------------------------------------------------------------------------------------

/// The idle composer must have bracketed paste on in the supervisor's emulator, read only once the emulator has caught
/// up with its host (R-21907). This is the precondition `Supervisor::prompt_session` gates delivery on; checking it
/// here first makes a TUI that stopped enabling the mode fail as exactly that, not as a refused delivery.
async fn require_bracketed_paste(terminal: &mut Terminal<'_>) -> DriftResult {
    let started = tokio::time::Instant::now();
    loop {
        terminal
            .check(
                &terminal.host.screen_tail(SCREEN_BYTES).to_lowercase(),
                false,
            )
            .await?;
        let caught_up = terminal.host.status().caught_up;
        if caught_up && terminal.host.modes().bracketed_paste {
            println!(
                "prompt delivery: bracketed paste on at the idle composer (confirmed {:?} after idle)",
                started.elapsed()
            );
            return Ok(());
        }
        if started.elapsed() >= MODE_LIMIT {
            return Err(anyhow::anyhow!(
                "the idle composer never turned bracketed paste mode (DEC 2004) on (emulator caught up: \
                 {caught_up})\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// The emulator's paste mode for a diagnostic line, with whether the emulator had caught up with its host: before
/// that, the mode is a past screen's (R-21907), and a bare `false` would mislead whoever reads a failed run.
fn paste_mode(terminal: &Terminal<'_>) -> String {
    format!(
        "bracketed paste {} (emulator caught up: {})",
        terminal.host.modes().bracketed_paste,
        terminal.host.status().caught_up
    )
}

// ---- Idle delivery ---------------------------------------------------------------------------------------------------

/// Deliver the two-line prompt at strict idle and require the reply that needs both lines, plus an echo that shows
/// them as one message. The split reply, on screen or in the stream, ends the wait at once as a failure.
///
/// The echo check does not depend on the model reading its instructions right: Codex 0.175.0 on GPT-6-Luna answered
/// the split reply to a prompt it had echoed whole, when line 2's condition read "if line 1 is not in this same
/// message" (2026-12-09).
async fn idle_turn(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
    prompts: &Prompts,
) -> DriftResult {
    let screen = terminal.host.screen_tail(SCREEN_BYTES);
    if reply_on_screen(&screen, &prompts.idle_reply) || reply_on_screen(&screen, SPLIT_REPLY) {
        return Err(anyhow::anyhow!("an idle-turn reply was visible before the prompt").into());
    }
    client.prompt_session(id, &prompts.idle).await?;
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    let screen = loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES);
        terminal.check(&screen.to_lowercase(), false).await?;
        let tail = terminal.output.tail(SCREEN_BYTES);
        if reply_on_screen(&screen, SPLIT_REPLY) || reply_on_screen(&tail, SPLIT_REPLY) {
            return Err(anyhow::anyhow!(
                "the agent answered {SPLIT_REPLY}, which only line 2 on its own asks for\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        if reply_on_screen(&screen, &prompts.idle_reply) {
            break screen;
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "the idle two-line prompt got no matching reply ({})\n{}",
                prompts.idle_reply,
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    };
    if !echoed_whole(&screen, &prompts.idle_reply) {
        return Err(anyhow::anyhow!(
            "the reply arrived, but the screen does not show the prompt's two lines together with the label after \
             the tab\n{}",
            terminal.diagnostics()
        )
        .into());
    }
    println!(
        "prompt delivery: idle two-line prompt answered {}; screen after the reply:\n{screen}",
        prompts.idle_reply
    );
    Ok(())
}

/// Whether the screen shows the idle prompt echoed as one message: its line 1, directly followed by its line 2 with
/// the label on that same line. A split at the newline puts a reply between the two lines, and a split at the tab puts
/// the label on a line of its own, so neither shape passes. Both vendors echo a multiline message as consecutive
/// screen lines, and the case's wide attachment keeps each line from wrapping.
fn echoed_whole(screen: &str, label: &str) -> bool {
    let lines: Vec<&str> = screen.lines().collect();
    lines.windows(2).any(|pair| {
        pair[0].contains("Line 1 of 2:")
            && pair[1].contains("Line 2 of 2: test label")
            && pair[1].contains(label)
    })
}

// ---- Busy delivery ---------------------------------------------------------------------------------------------------

/// The flag files `hold.sh` and the test exchange in the session's workspace.
struct HoldFlags {
    alive: PathBuf,
    started: PathBuf,
    release: PathBuf,
    done: PathBuf,
}

impl HoldFlags {
    fn in_work(work: &Path) -> Self {
        Self {
            alive: work.join("alive.flag"),
            started: work.join("started.flag"),
            release: work.join("release.flag"),
            done: work.join("done.flag"),
        }
    }

    /// The script's outcome word, or `None` while it is still holding (or never ran).
    fn outcome(&self) -> Option<String> {
        std::fs::read_to_string(&self.done)
            .ok()
            .map(|text| text.trim().to_owned())
    }

    /// How long ago the script last touched its heartbeat, or `None` when it never did.
    fn heartbeat_age(&self) -> Option<Duration> {
        let touched = std::fs::metadata(&self.alive).ok()?.modified().ok()?;
        Some(touched.elapsed().unwrap_or_default())
    }

    /// Every flag's state, for a failure message: whether the script started and is still beating, whether the test
    /// released it, and how it ended.
    fn state(&self) -> String {
        format!(
            "heartbeat age {:?}, started.flag {}, release.flag {}, done.flag {:?}",
            self.heartbeat_age(),
            if self.started.exists() {
                "present"
            } else {
                "absent"
            },
            if self.release.exists() {
                "present"
            } else {
                "absent"
            },
            self.outcome()
        )
    }
}

/// Deliver Turn 1 at idle, wait until its `hold.sh` runs, deliver Turn 2 while the session reads Running and the
/// script holds, then release the script and judge from the agent's own transcript whether Turn 2 queued behind Turn 1
/// ([`queue_verdict`]). Returns with the session back at strict idle.
async fn busy_turns(
    terminal: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    id: &str,
    prompts: &Prompts,
) -> DriftResult {
    let client = env.client;
    let flags = HoldFlags::in_work(env.work);
    for path in [&flags.started, &flags.release, &flags.done] {
        if path.exists() {
            return Err(anyhow::anyhow!("{} existed before Turn 1", path.display()).into());
        }
    }
    let replies = [prompts.first_reply.as_str(), prompts.second_reply.as_str()];
    client.prompt_session(id, &prompts.first).await?;

    // Turn 2 must go in while Turn 1 is demonstrably mid-turn: the script has started and not finished, and the
    // supervisor reads Running, which is the status a busy delivery is gated on.
    wait_until_running_and_holding(terminal, client, id, &flags).await?;
    require_holding(terminal, &flags, &replies, "before Turn 2's delivery").await?;
    println!(
        "prompt delivery: while Turn 1 runs: {}",
        paste_mode(terminal)
    );
    client.prompt_session(id, &prompts.second).await?;
    require_holding(terminal, &flags, &replies, "right after Turn 2's delivery").await?;

    // Seeing Turn 2's word on screen shows the paste reached the TUI while Turn 1 still held. Claude Code 2.1.341
    // drew it as a "Queued" message; Codex 0.175.0 was once sampled with it still in the composer above its "tab to
    // queue message" hint, before its Tab took effect (2026-12-09). Whether it then queued is for the transcript after
    // the release to show.
    let deadline = tokio::time::Instant::now() + QUEUE_LIMIT;
    while !terminal
        .host
        .screen_tail(SCREEN_BYTES)
        .contains(&prompts.second_word)
    {
        require_holding(terminal, &flags, &replies, "while Turn 2 was not yet shown").await?;
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Turn 2's text never appeared on screen while Turn 1 held ({})\n{}",
                flags.state(),
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
    println!(
        "prompt delivery: Turn 2 shown while Turn 1 holds; screen:\n{}",
        terminal.host.screen_tail(SCREEN_BYTES)
    );
    let observed = tokio::time::Instant::now();
    while observed.elapsed() < HOLD_OBSERVATION {
        require_holding(
            terminal,
            &flags,
            &replies,
            "while Turn 2 waited behind Turn 1",
        )
        .await?;
        pace().await;
    }
    let status = session_status(client, id).await?;
    println!("prompt delivery: status after the hold observation: {status:?}");

    std::fs::write(&flags.release, b"release\n").map_err(anyhow::Error::from)?;
    wait_for_second_reply(terminal, prompts, &flags).await?;
    // Judge only at strict idle, after Turn 2's reply: both turns are over, so neither vendor shows Turn 2 in its
    // queue area or composer any more, and the one line holding Turn 2's message is its transcript echo. Codex can
    // read Idle for a moment between Turn 1 and the queued Turn 2, with the queue preview still drawn; waiting for
    // Turn 2's reply first keeps that moment out.
    wait_until_idle(terminal, client, id, true).await?;
    let screen = terminal.host.screen_tail(SCREEN_BYTES);
    let failure = |what: String| -> DriftResult {
        Err(anyhow::anyhow!("{what} ({})\n{}", flags.state(), terminal.diagnostics()).into())
    };
    // The outcome comes first: an interrupted Turn 1 can draw the same transcript as a join (Turn 2's message with no
    // Turn 1 reply before it), and only the outcome tells them apart.
    if flags.outcome().as_deref() != Some("released") {
        return failure("Turn 1's hold.sh did not run to its release".to_owned());
    }
    let (first, second) = (&prompts.first_reply, &prompts.second_reply);
    match queue_verdict(&screen, first, second) {
        QueueVerdict::Clean => {}
        QueueVerdict::OffScreen(which) => {
            return failure(format!(
                "{which} is not on the final screen, so the order of the two turns cannot be read"
            ));
        }
        QueueVerdict::Ambiguous => {
            return failure(format!(
                "more than one line of the final screen holds Turn 2's message ({second}), so its transcript echo \
                 cannot be told apart"
            ));
        }
        QueueVerdict::Turn1Unanswered => {
            return failure(format!(
                "no Turn 1 reply ({first}) is drawn between Turn 1's message and Turn 2's, though hold.sh ran to \
                 its release: Turn 2 joined Turn 1's turn, or Turn 1 ended without repeating its label"
            ));
        }
        QueueVerdict::Joined => {
            return failure(format!(
                "Turn 2's message joined Turn 1's turn: the agent drew it above Turn 1's reply ({first})"
            ));
        }
        QueueVerdict::OutOfOrder => {
            return failure(
                "the agent drew Turn 2's message above Turn 1's own message".to_owned(),
            );
        }
        QueueVerdict::Turn2Unanswered => {
            return failure(format!(
                "Turn 2's reply ({second}) is not drawn below Turn 2's message on the final screen"
            ));
        }
    }
    println!("prompt delivery: Turn 1 answered, then Turn 2 as its own message; screen:\n{screen}");
    Ok(())
}

/// How long the session gets, once `hold.sh` has started, to read Running. Turn 2 has to go in, show, and sit through
/// [`HOLD_OBSERVATION`] before the script gives up at 30 seconds, so a Running reading later than this could not lead
/// to a valid busy delivery anyway.
const RUNNING_AFTER_START: Duration = Duration::from_secs(10);

/// Wait until the session reads Running while `hold.sh` holds. Before the script starts the wait is the model's to
/// spend (`TURN_LIMIT`); once it has started, only [`RUNNING_AFTER_START`]. A script that already ended fails at once.
/// Every failure names the flag files' state, so a reader can tell "never ran" from "ran in the background" from
/// "timed out".
async fn wait_until_running_and_holding(
    terminal: &mut Terminal<'_>,
    client: &SupervisorClient,
    id: &str,
    flags: &HoldFlags,
) -> DriftResult {
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    let mut started_at = None;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, true).await?;
        let status = session_status(client, id).await?;
        let failure = |what: &str| -> DriftResult {
            Err(anyhow::anyhow!(
                "{what} (status {status:?}; {})\n{}",
                flags.state(),
                terminal.diagnostics()
            )
            .into())
        };
        if flags.outcome().is_some() {
            return failure("hold.sh ended before Turn 2 could be delivered");
        }
        if flags.started.exists() {
            if status == SessionStatus::Running {
                return Ok(());
            }
            let started = *started_at.get_or_insert_with(tokio::time::Instant::now);
            if started.elapsed() >= RUNNING_AFTER_START {
                return failure("hold.sh is holding, but the session never read Running");
            }
        } else if tokio::time::Instant::now() >= deadline {
            return failure("Turn 1 never started hold.sh");
        }
        pace().await;
    }
}

/// The premise of the busy check at one moment: the agent is alive, `hold.sh` is still holding (no outcome yet), and
/// neither busy-turn reply has appeared on screen or in the stream. A reply now would mean Turn 1 finished without its
/// script, or Turn 2 was answered ahead of it.
async fn require_holding(
    terminal: &mut Terminal<'_>,
    flags: &HoldFlags,
    replies: &[&str],
    when: &str,
) -> DriftResult {
    let screen = terminal.host.screen_tail(SCREEN_BYTES);
    terminal.check(&screen.to_lowercase(), true).await?;
    if let Some(outcome) = flags.outcome() {
        return Err(anyhow::anyhow!(
            "hold.sh had already ended ({outcome}) {when}\n{}",
            terminal.diagnostics()
        )
        .into());
    }
    if flags
        .heartbeat_age()
        .is_none_or(|age| age >= HEARTBEAT_STALE)
    {
        return Err(anyhow::anyhow!(
            "hold.sh stopped without an outcome, so something killed it, {when} ({})\n{}",
            flags.state(),
            terminal.diagnostics()
        )
        .into());
    }
    let tail = terminal.output.tail(SCREEN_BYTES);
    if let Some(reply) = replies
        .iter()
        .find(|reply| reply_on_screen(&screen, reply) || reply_on_screen(&tail, reply))
    {
        return Err(anyhow::anyhow!(
            "{reply} appeared while hold.sh was still holding ({when})\n{}",
            terminal.diagnostics()
        )
        .into());
    }
    Ok(())
}

/// After the release, wait until Turn 2's reply shows on screen or in the stream: the point at which both turns have
/// been answered however the vendor ran them. The timeout says whether Turn 1 had answered and how `hold.sh` ended.
async fn wait_for_second_reply(
    terminal: &mut Terminal<'_>,
    prompts: &Prompts,
    flags: &HoldFlags,
) -> DriftResult {
    let (first, second) = (&prompts.first_reply, &prompts.second_reply);
    let deadline = tokio::time::Instant::now() + TURN_LIMIT;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES);
        terminal.check(&screen.to_lowercase(), true).await?;
        let tail = terminal.output.tail(SCREEN_BYTES);
        if reply_on_screen(&screen, second) || reply_on_screen(&tail, second) {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            let answered = reply_on_screen(&screen, first) || reply_on_screen(&tail, first);
            return Err(anyhow::anyhow!(
                "Turn 2 got no reply ({second}) after hold.sh was released; Turn 1's reply ({first}) {} ({})\n{}",
                if answered { "had appeared" } else { "had not appeared either" },
                flags.state(),
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// What the agent's transcript shows of the two busy turns, judged by [`queue_verdict`].
#[derive(Debug, PartialEq, Eq)]
enum QueueVerdict {
    /// Turn 1's reply is drawn above Turn 2's message, and Turn 2's reply below that message.
    Clean,
    /// Turn 1's or Turn 2's message is not on the screen, so the order cannot be read.
    OffScreen(&'static str),
    /// More than one line holds Turn 2's message text.
    Ambiguous,
    /// Turn 2's message follows Turn 1's with no Turn 1 reply anywhere after Turn 1's message. That is a join, an
    /// interrupted Turn 1, or a Turn 1 reply that did not start with its label; the caller rules out the interrupt
    /// by checking `hold.sh`'s outcome first.
    Turn1Unanswered,
    /// Turn 1's reply is drawn below Turn 2's message.
    Joined,
    /// Turn 2's message is drawn above Turn 1's own message.
    OutOfOrder,
    /// No Turn 2 reply below its message.
    Turn2Unanswered,
}

/// Judge, on a final screen taken at strict idle, whether Turn 2 ran as its own turn after Turn 1.
///
/// This rests on where the vendor draws Turn 2's message, not on what the model answers. A TUI that queues draws the
/// message into the transcript only when the queued turn starts, below Turn 1's reply. One that hands it to the model
/// inside the running turn draws it there, after Turn 1's tool work and before any Turn 1 reply. Claude Code 2.1.341
/// did that at the tool-result boundary, after which Haiku answered only Turn 2 (2026-12-09); a model that answered
/// both labels in that one reply would still fail here, because the message sits above Turn 1's reply.
///
/// A message is found by its echo text (`Test label <reply>`), which the prompts ask no reply to contain; a reply that
/// repeats it anyway lands on Ambiguous or Turn1Unanswered, a failure either way. Turn 1's message anchors the search:
/// the transcript is drawn in order with the newest entry last, above the composer, so once that line is on screen
/// nothing after it has scrolled away, and a Turn 1 reply missing below it was never drawn.
fn queue_verdict(screen: &str, first_reply: &str, second_reply: &str) -> QueueVerdict {
    let lines: Vec<&str> = screen.lines().collect();
    let echo = |reply: &str| {
        let text = format!("Test label {reply}");
        lines
            .iter()
            .enumerate()
            .filter(|(_, line)| line.contains(&text))
            .map(|(at, _)| at)
            .collect::<Vec<_>>()
    };
    let reply_after = |from: usize, reply: &str| {
        lines
            .iter()
            .enumerate()
            .skip(from + 1)
            .find(|(_, line)| reply_on_screen(line, reply))
            .map(|(at, _)| at)
    };
    let Some(&first_message) = echo(first_reply).first() else {
        return QueueVerdict::OffScreen("Turn 1's message");
    };
    let second_message = match echo(second_reply)[..] {
        [] => return QueueVerdict::OffScreen("Turn 2's message"),
        [at] => at,
        _ => return QueueVerdict::Ambiguous,
    };
    if second_message < first_message {
        return QueueVerdict::OutOfOrder;
    }
    match reply_after(first_message, first_reply) {
        None => return QueueVerdict::Turn1Unanswered,
        Some(first_answer) if first_answer > second_message => return QueueVerdict::Joined,
        Some(_) => {}
    }
    if reply_after(second_message, second_reply).is_none() {
        return QueueVerdict::Turn2Unanswered;
    }
    QueueVerdict::Clean
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
}

/// Why: the case list is written by hand, and a harness that gains a delivery route in the supervisor would otherwise
/// ship with no live evidence that its TUI handles the paste and submit key. What: `HARNESSES` names exactly the
/// built-in launch harnesses whose agent kind the supervisor types prompts into, each once (a directly integrated
/// agent takes prompts over its protocol, which this category does not check).
#[farhelm_testtrace::test]
fn prompt_delivery_covers_every_supported_harness() {
    let expected: Vec<_> = LaunchHarness::BUILT_INS
        .iter()
        .copied()
        .filter(|harness| types_prompts_for_test(harness.agent_kind()))
        .collect();
    assert_eq!(
        HARNESSES.len(),
        expected.len(),
        "{HARNESSES:?} vs {expected:?}"
    );
    for harness in expected {
        assert_eq!(
            HARNESSES.iter().filter(|&&case| case == harness).count(),
            1,
            "{harness:?}"
        );
    }
}

/// Why: a live case can only pass for the right reason if its prompts are valid running-agent prompts and no echo of
/// them supplies a reply. What: every prompt passes the supervisor's own prompt check; the idle prompt has two lines,
/// with its label only on line 2 and a literal tab directly before it; no prompt contains any reply at a line start;
/// and Turn 2's word appears in no other prompt.
#[farhelm_testtrace::test]
fn prompts_are_deliverable_and_never_witness_their_own_replies() {
    let prompts = Prompts::new();
    for prompt in [&prompts.idle, &prompts.first, &prompts.second] {
        farhelm_proto::launcher::check_agent_prompt(prompt).expect("a deliverable prompt");
        for reply in [
            prompts.idle_reply.as_str(),
            &prompts.first_reply,
            &prompts.second_reply,
            SPLIT_REPLY,
        ] {
            assert!(!reply_on_screen(prompt, reply), "{prompt:?} echoes {reply}");
        }
    }
    assert_eq!(prompts.idle.lines().count(), 2);
    let label = prompts.idle_reply.as_str();
    assert!(prompts.idle.contains(&format!("\t{label}")));
    assert!(!prompts.idle.lines().next().expect("line 1").contains(label));
    assert!(prompts.second.contains(&prompts.second_word));
    assert!(!prompts.first.contains(&prompts.second_word));
    assert!(!prompts.idle.contains(&prompts.second_word));
}

/// Why: the busy check must fail a delivery that joins the running turn whatever the model then answers, and pass a
/// real queue. What, on screens drawn by the real TUIs on 2026-12-09 (blank lines and footers trimmed): Codex 0.175.0's
/// clean queue (Turn 1's reply, then Turn 2's message and reply) is Clean; Claude Code 2.1.341's merge (Turn 2's
/// message right after Turn 1's tool work, only Turn 2 answered) is Turn1Unanswered; the same merge with both labels
/// answered after Turn 2's message is Joined; Turn 2's message drawn above Turn 1's is OutOfOrder; a screen still
/// showing Turn 2 queued as well as echoed is Ambiguous; and a screen that lost Turn 1's message is OffScreen.
#[farhelm_testtrace::test]
fn queue_verdict_reads_where_the_vendor_drew_turn_2() {
    let (first, second) = ("FIRST-BA6A416C", "SECOND-7BDFE458");
    let codex = "\
  >_ OpenAI Codex (v0.175.0)
› Line 1 of 2: reply with only the test label on line 2. No tools.
  Line 2 of 2: test label       MULTI-C0E9EB00. If this message has only this one line, reply SINGLELINE instead.
• MULTI-C0E9EB00
  Worked for 3s • 21:46
› Test label FIRST-BA6A416C. Run the shell command sh hold.sh in the foreground and wait for it to exit, which takes a few seconds. Then reply with only the test label.
▸ Worked for 12s • 21:46
• FIRST-BA6A416C
› Test label SECOND-7BDFE458. Reply with only that label. No tools.
• SECOND-7BDFE458
› Ask Codex to do anything
  GPT-6-Luna low · Context 4% used";
    assert_eq!(queue_verdict(codex, first, second), QueueVerdict::Clean);

    let (first, second) = ("FIRST-1B594A29", "SECOND-BC7BEA2D");
    let claude = "\
 ▐▛███▛█   Claude Code v2.1.341
❯ Line 1 of 2: reply with only the test label on line 2. No tools.
  Line 2 of 2: test label    MULTI-A019F77B. If this message has only this one line, reply SINGLELINE instead.
● MULTI-A019F77B
✻ Churned for 2s · done 9:45 PM
❯ Test label FIRST-1B594A29. Run the shell command sh hold.sh in the foreground and wait for it to exit, which takes a few seconds. Then reply with only the test label.
  Ran 1 shell command
❯ Test label SECOND-BC7BEA2D. Reply with only that label. No tools.
● SECOND-BC7BEA2D
❯
  ⏵⏵ bypass permissions on (shift+tab to cycle)";
    assert_eq!(
        queue_verdict(claude, first, second),
        QueueVerdict::Turn1Unanswered
    );

    let answered_both = claude.replace("● SECOND-BC7BEA2D", "● FIRST-1B594A29\n● SECOND-BC7BEA2D");
    assert_eq!(
        queue_verdict(&answered_both, first, second),
        QueueVerdict::Joined
    );

    let still_queued = format!(
        "{claude}\n❯ Test label SECOND-BC7BEA2D. Reply with only that label. No tools.\n  ⎿  Queued"
    );
    assert_eq!(
        queue_verdict(&still_queued, first, second),
        QueueVerdict::Ambiguous
    );

    // Turn 2 run and answered before Turn 1's message was even drawn.
    let reversed = "\
❯ Test label SECOND-BC7BEA2D. Reply with only that label. No tools.
● SECOND-BC7BEA2D
❯ Test label FIRST-1B594A29. Run the shell command sh hold.sh in the foreground and wait for it to exit.
  Ran 1 shell command
● FIRST-1B594A29
❯ ";
    assert_eq!(
        queue_verdict(reversed, first, second),
        QueueVerdict::OutOfOrder
    );

    let scrolled = claude
        .lines()
        .filter(|line| !line.contains("Test label FIRST-"))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        queue_verdict(&scrolled, first, second),
        QueueVerdict::OffScreen("Turn 1's message")
    );
}

/// Why: a strict idle delivery is what proves the submit key submits rather than queues. What: only Idle with no
/// running-turn hint on screen counts; Waiting, Running, or Idle beside the hint do not.
#[farhelm_testtrace::test]
fn strict_idle_needs_idle_status_and_no_running_hint() {
    let busy = "✻ thinking… (3s · esc to interrupt)";
    assert!(strictly_idle(&SessionStatus::Idle, "❯ "));
    assert!(!strictly_idle(&SessionStatus::Idle, busy));
    assert!(!strictly_idle(&SessionStatus::Waiting, "❯ "));
    assert!(!strictly_idle(&SessionStatus::Running, "❯ "));
}

/// Why: the idle check must not rest on the model alone; the echo is the vendor's own record of what one message held.
/// What: line 1 directly followed by line 2 carrying the label passes, whatever the tab rendered as; a reply between
/// the lines, or the label on a line of its own, does not.
#[farhelm_testtrace::test]
fn the_idle_echo_must_hold_both_lines_and_the_label_together() {
    let label = "MULTI-AAAA1111";
    assert!(echoed_whole(
        "❯ Line 1 of 2: reply with only the test label on line 2. No tools.\n  Line 2 of 2: test label    MULTI-AAAA1111. If ...",
        label
    ));
    assert!(!echoed_whole(
        "❯ Line 1 of 2: reply ...\n● What label?\n❯ Line 2 of 2: test label    MULTI-AAAA1111.",
        label
    ));
    assert!(!echoed_whole(
        "› Line 1 of 2: reply ...\n  Line 2 of 2: test label\n› MULTI-AAAA1111. If ...",
        label
    ));
}
