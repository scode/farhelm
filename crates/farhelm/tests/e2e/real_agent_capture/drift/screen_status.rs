//! Check the supervisor's screen readers against the installed agents: the status a session lists comes from what a
//! reader recognizes on the agent's screen, and a vendor that redraws its UI can silently turn every recognized reading
//! into change counting, or stop the session list from showing a question at all.
//!
//! Each harness with a recognized workspace-trust question gets a fresh untrusted launch whose question must read as
//! anchored Waiting, list the session as Waiting and raise the session's trust flag; the question is never answered.
//! Each harness whose reader recognizes its agent's screens also gets a trusted session in which the composer reads as
//! anchored Idle, a turn reads as anchored Working (listed Running) and back to Idle, and a shell approval reads as
//! Waiting. Claude, Muse and Grok Build also ask a question, and Grok Build a plan approval. On Claude and Codex a
//! model picker or transcript view must read Unknown, which leaves the listed Idle in place. Muse ends at the shell
//! approval so no key goes to that prompt.
//! The supervisor's captured screens cover Muse's model picker.
//!
//! The readings come from [`read_screen_for_test`], which reads the live screen the way the sampler does, and the
//! listed status and flags from the supervisor's session listing, so a case checks both what the reader concludes and
//! that the conclusion reaches the wire. The sampler runs every [`TICKER_INTERVAL`] here instead of production's two
//! seconds, so a short-lived Working state is sampled several times before it ends.

use super::*;
use farhelm_proto::{LaunchPermission, SessionStatus};
use farhelm_supervisor::agent_kind::{
    Reading, ScreenState, has_screen_rules_for_test, read_screen_for_test,
    recognizes_trust_prompt_for_test,
};

/// The supervisor's sampling cadence in these cases: often enough that a reading is on the wire within a poll or two
/// of appearing on screen, and that the overlay checks below see several samples of the overlay.
const TICKER_INTERVAL: Duration = Duration::from_millis(250);

/// How long a screen the test asked for (a composer, a dialog, an overlay) may take to appear and be listed.
const SCREEN_LIMIT: Duration = Duration::from_secs(30);

/// How many consecutive polls an overlay must keep reading Unknown with the listed status still Idle. At the shared
/// polling cadence (`pace`, 350 ms) four polls span more than five sampling intervals, so the sampler has read the
/// overlay several times and kept the previous status each time, rather than not having sampled it yet.
const OVERLAY_POLLS: usize = 4;

/// How long typed text may take to appear in the composer, as `Terminal::type_text` allows.
const ECHO_LIMIT: Duration = Duration::from_secs(20);

/// How long a submitted line may leave the composer Idle before Enter is sent again, and how many Enters are sent in
/// all (`Session::submit`). Codex's startup window has lasted a few seconds.
const ENTER_WAIT: Duration = Duration::from_secs(5);
const ENTER_ATTEMPTS: usize = 6;

/// The file each approved shell command writes on completion. Its existence is the evidence that the approval was
/// accepted and the command ran to its end, as opposed to a turn that ended some other way.
const MARKER: &str = "marker.txt";

/// Every covered harness gets its untrusted check, then its activity check. Both run even when the first fails, so a
/// run reports everything it could check; an unavailable prerequisite in the first skips the second.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let profile = profile(harness).expect("a screen status case has a drift profile");
    let untrusted = match untrusted_launch(harness) {
        Some(launch) => check_untrusted(harness, &profile, launch).await,
        None => Ok(()),
    };
    if let Err(DriftError::CouldNotRun(_)) = untrusted {
        return untrusted;
    }
    let active = match activity(harness) {
        Some(activity) => check_activity(harness, &profile, activity).await,
        None => Ok(()),
    };
    if untrusted.is_err()
        && let Err(ref error) = active
    {
        eprintln!("the activity check also failed: {error:?}");
    }
    untrusted.and(active)
}

// ---------------------------------------------------------------------
// The untrusted launch
// ---------------------------------------------------------------------

/// What the untrusted check waits for, named in its failure.
const TRUST_QUESTION: &str =
    "the workspace-trust question read as Waiting, listed Waiting with the trust flags";

/// How long the untrusted check keeps polling a recognized trust question, every poll still recognized and listed.
///
/// Antigravity 1.5.27 sometimes draws its model and effort on a row of their own below its trust menu. In one live run
/// the menu was then not recognized for as long as the case waited; in others it was recognized before any such row
/// was drawn, and the case ended there. A check that stops at the first recognition passes whether or not a layout
/// drawn a moment later is read, so the question is held under observation for a while. This gives a late redraw the
/// chance to happen while it is checked; it does not guarantee it. `Session::hold` prints the screen's last rows when
/// the hold ends, which shows which layout a passing run covered.
///
/// A single poll that is not recognized fails the case, on purpose: the session list would show that poll too, as a
/// trust flag that drops and comes back. The terminal emulator applies synchronized output, so a half-drawn frame is
/// not expected to reach the reader.
const TRUST_HOLD: Duration = Duration::from_secs(10);

/// How a harness is launched so that it asks whether to trust a fresh workspace. Each also keeps the user's own vendor
/// configuration out of reach, as this category's own choice: the question is left unanswered, but a launch could still
/// record the workspace somewhere it reads.
#[derive(Clone, Copy, Debug)]
enum UntrustedLaunch {
    /// Claude keeps trust in its configuration file. The case starts it with a private copy of that file, with the
    /// workspace's and its ancestors' trust cleared (`PrivateConfig::prepare_claude_trust`), and no trust choice.
    ClaudePrivateConfig,
    /// A private `CODEX_HOME` holding an empty configuration and a dummy API key, in a fresh git repository. No login
    /// is needed and no turn is spent: the question comes before the composer.
    CodexPrivateHome,
    /// Guarded and no trust choice. Muse's YOLO trusts the workspace by itself (R-JP4QM), so it would never ask.
    MuseGuarded,
    /// Antigravity's `--settings` replaces its saved trusted-workspace list for this process only (R-QVD9Y), so an
    /// empty list makes it ask without changing any saved setting.
    AntigravityEmptyTrustList,
    /// Grok keeps trust in a file of its own, which starts empty in the private `GROK_HOME` every Grok case runs in
    /// (`private_config`). It asks because that home also holds Farhelm's hooks, as a consented launch leaves them.
    GrokPrivateHome,
}

/// The untrusted launch for each harness whose trust question the sampler recognizes. Exhaustive, so that a harness
/// gaining trust rules has to be placed here deliberately; the coverage test holds this to the supervisor's answer.
#[warn(clippy::wildcard_enum_match_arm)]
fn untrusted_launch(harness: LaunchHarness) -> Option<UntrustedLaunch> {
    use LaunchHarness::*;
    match harness {
        Claude => Some(UntrustedLaunch::ClaudePrivateConfig),
        Codex => Some(UntrustedLaunch::CodexPrivateHome),
        Muse => Some(UntrustedLaunch::MuseGuarded),
        Antigravity => Some(UntrustedLaunch::AntigravityEmptyTrustList),
        GrokBuild => Some(UntrustedLaunch::GrokPrivateHome),
        // A directly integrated agent has no screen, so no trust question to read on one.
        AntigravityAcp | ClaudeDirect | CodexDirect => None,
        Goose | Grok | Pi | Omp | Cursor | OpenCode | Bash | Zsh | Custom => None,
    }
}

/// Whether the session listing's Claude-only trust flag (R-VJZ1J) must be raised along with the harness-neutral one
/// (R-A8HRH) while `harness`'s trust question is on screen.
#[warn(clippy::wildcard_enum_match_arm)]
fn lists_claude_trust_prompt(harness: LaunchHarness) -> bool {
    use LaunchHarness::*;
    match harness {
        Claude => true,
        Codex | Muse | Antigravity | AntigravityAcp | ClaudeDirect | CodexDirect | Goose
        | GrokBuild | Grok | Pi | Omp | Cursor | OpenCode | Bash | Zsh | Custom => false,
    }
}

/// Launch `harness` untrusted in a fresh workspace and require its trust question to be recognized: an anchored
/// Waiting reading, the session listed Waiting with the trust flags raised, on every poll for [`TRUST_HOLD`] after the
/// first. The question is left unanswered and the session deleted, so no trust decision is written anywhere.
async fn check_untrusted(
    harness: LaunchHarness,
    profile: &Harness,
    launch: UntrustedLaunch,
) -> DriftResult {
    let mut selection = ordinary_selection(harness, profile);
    selection.workspace_trust = None;
    let mut extra_config = None;
    let mut seams = sampling_seams();
    // Codex's private home must outlive the supervisor and the Codex that reads it.
    let mut codex_home = None;
    match launch {
        UntrustedLaunch::ClaudePrivateConfig => {
            extra_config =
                Some(private_config::PrivateConfig::prepare_claude_trust as ExtraPrivateConfig);
        }
        UntrustedLaunch::CodexPrivateHome => {
            let home = farhelm_teststate::tempdir().map_err(anyhow::Error::from)?;
            prepare_private_codex_home(home.path())?;
            // In the wrapper prefix too, because the login shell's startup files can export another home over the
            // launch environment's. The shim's home probe runs behind the same prefix, so the per-launch profile
            // (with Farhelm's hooks) lands in the private home Codex reads (`codex_home_wrapper`).
            seams.launch_env.push(codex_home_launch_env(home.path())?);
            selection.wrapper_prefix = Some(codex_home_wrapper(home.path())?);
            // No model or effort: the dummy key is not a login any model accepts, and nothing here needs one, since
            // the question comes before the composer. The `base` probes launch this way too.
            selection.model = None;
            selection.effort = None;
            codex_home = Some(home);
        }
        UntrustedLaunch::MuseGuarded | UntrustedLaunch::GrokPrivateHome => {
            selection.permissions = Some(LaunchPermission::Guarded);
        }
        UntrustedLaunch::AntigravityEmptyTrustList => {
            selection.permissions = Some(LaunchPermission::Custom);
            selection.permission_flags = Some(
                [
                    "--mode",
                    "auto",
                    "--settings",
                    r#"{"trustedWorkspaces":[]}"#,
                ]
                .map(str::to_owned)
                .to_vec(),
            );
        }
    }
    let claude_flag = lists_claude_trust_prompt(harness);
    let result = with_drift_supervisor_using(
        profile,
        selection,
        extra_config,
        seams,
        async |env, compiled| {
            // The fixture's workspace is a fresh directory no agent has seen. Codex gets a new git project inside it,
            // as in the `base` probes.
            let repository = env.work.join("repository");
            let env = match launch {
                UntrustedLaunch::CodexPrivateHome => {
                    git_init(&repository).await?;
                    env.in_work(&repository)
                }
                UntrustedLaunch::ClaudePrivateConfig
                | UntrustedLaunch::MuseGuarded
                | UntrustedLaunch::GrokPrivateHome
                | UntrustedLaunch::AntigravityEmptyTrustList => env.in_work(env.work),
            };
            env.with_session(
                compiled,
                farhelm_helm::CreateExtras::default(),
                async |id| {
                    let terminal = Terminal::attach(env.sup, env.client, id, false).await?;
                    let mut session = Session::new(terminal, id, harness, env.work);
                    let recognized = |seen: &Observation| {
                        seen.reading == anchored(ScreenState::Waiting)
                            && seen.status == SessionStatus::Waiting
                            && seen.workspace_trust_prompt
                            && seen.claude_trust_prompt == claude_flag
                    };
                    session
                        .wait_for(START_LIMIT, TRUST_QUESTION, recognized)
                        .await?;
                    session.hold(TRUST_HOLD, TRUST_QUESTION, recognized).await?;
                    println!("untrusted launch: trust question recognized ({launch:?})");
                    Ok(())
                },
            )
            .await
        },
    )
    .await;
    drop(codex_home);
    result
}

// ---------------------------------------------------------------------
// The activity session
// ---------------------------------------------------------------------

/// What a trusted session of each harness with screen rules is driven through.
#[derive(Clone, Copy, Debug)]
enum Activity {
    /// Idle, a Bash approval as Waiting, its run as Working, an `AskUserQuestion` question as Waiting, and the
    /// transcript view and the model picker as Unknown.
    ClaudeDialogs,
    /// Idle, a shell-command approval as Waiting, its run as Working, and the model picker as Unknown.
    CodexDialogs,
    /// Idle, a text turn as Working, then a `request_user_input` question and a shell approval as Waiting.
    MusePrompts,
    /// Idle, a shell-command approval as Waiting, its run as Working, then a question and a plan approval as Waiting.
    GrokPrompts,
}

/// The activity checks for each harness whose reader recognizes its agent's screens. Exhaustive for the same reason as
/// [`untrusted_launch`].
#[warn(clippy::wildcard_enum_match_arm)]
fn activity(harness: LaunchHarness) -> Option<Activity> {
    use LaunchHarness::*;
    match harness {
        Claude => Some(Activity::ClaudeDialogs),
        Codex => Some(Activity::CodexDialogs),
        Muse => Some(Activity::MusePrompts),
        GrokBuild => Some(Activity::GrokPrompts),
        Antigravity | AntigravityAcp | ClaudeDirect | CodexDirect | Goose | Grok | Pi | Omp
        | Cursor | OpenCode | Bash | Zsh | Custom => None,
    }
}

impl Activity {
    /// These launches need a visible shell approval. Claude's Guarded mode approves routine Bash calls itself,
    /// and Codex's lets the workspace be written without asking. Muse must ask the user instead of its approval judge.
    ///
    /// Claude 2.1.341 no longer accepts `--permission-mode default`; `manual` asks before Bash calls, and it is also
    /// what the permission category launches Claude with. Codex runs in a read-only sandbox asking on request, as the
    /// screen captures do (`scripts/capture-agent-screens.py`): writing the marker then needs an approval.
    fn permission_flags(self) -> &'static [&'static str] {
        match self {
            Activity::ClaudeDialogs => &["--permission-mode", "manual"],
            Activity::CodexDialogs => &["-a", "on-request", "-s", "read-only"],
            // Bubblewrap's loopback setup is refused inside the test's systemd scope. Keep this override local
            // to the trusted launch. The test leaves the shell approval unanswered.
            Activity::MusePrompts => &[
                "--approval-mode",
                "untrusted",
                "--approval-judge",
                "off",
                "--disable-sandbox",
            ],
            // Guarded lets Grok's own reviewer approve the command, and no approval would appear.
            Activity::GrokPrompts => &["--permission-mode", "default"],
        }
    }

    /// Whether the session must open without a trust question, or may have one answered first.
    ///
    /// Grok is the exception. This category does not ask for a trusted Grok launch, and the answer goes to the private
    /// home's own trust file, which is discarded, so answering is harmless there. For the others the answer could land
    /// in the user's configuration.
    fn trust_policy(self, composer: &'static [&'static str]) -> TrustPolicy<'static> {
        match self {
            Activity::ClaudeDialogs | Activity::CodexDialogs | Activity::MusePrompts => {
                TrustPolicy::FailOnPrompt {
                    composer,
                    extra_prompt: None,
                }
            }
            Activity::GrokPrompts => TrustPolicy::AutoAnswer,
        }
    }
}

/// Start a trusted session of `harness` with the activity's permission words and drive it through the activity.
///
/// Trusted so that no trust question stands in front of the composer, and without writing the trust into any saved
/// configuration: Claude records it in a private copy of its configuration, Muse takes it as a launch argument, and
/// Codex reads it from Farhelm's temporary per-session profile in its home, which the session's Delete unlinks
/// (R-T7RS3). Grok's question is answered instead, into a private file ([`Activity::trust_policy`]).
async fn check_activity(
    harness: LaunchHarness,
    profile: &Harness,
    activity: Activity,
) -> DriftResult {
    let mut selection = ordinary_selection(harness, profile);
    selection.workspace_trust = harness.offers_workspace_trust().then_some(true);
    selection.permissions = Some(LaunchPermission::Custom);
    let flags = activity.permission_flags();
    selection.permission_flags = Some(flags.iter().map(|word| (*word).to_owned()).collect());
    let extra_config = match activity {
        Activity::ClaudeDialogs => {
            Some(private_config::PrivateConfig::prepare_claude_trust as ExtraPrivateConfig)
        }
        Activity::CodexDialogs | Activity::MusePrompts | Activity::GrokPrompts => None,
    };
    with_drift_supervisor_using(
        profile,
        selection,
        extra_config,
        sampling_seams(),
        async |env, launch| {
            env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
                let mut terminal = Terminal::attach(env.sup, env.client, id, false).await?;
                // A trusted launch must not ask; failing on the question also keeps the case from answering it into
                // the user's own configuration.
                terminal
                    .ready(profile, activity.trust_policy(profile.composer), false)
                    .await?;
                let mut session = Session::new(terminal, id, harness, env.work);
                session.idle("the composer").await?;
                match activity {
                    Activity::ClaudeDialogs => claude_dialogs(&mut session).await,
                    Activity::CodexDialogs => codex_dialogs(&mut session).await,
                    Activity::MusePrompts => muse_dialogs(&mut session).await,
                    Activity::GrokPrompts => grok_dialogs(&mut session).await,
                }
            })
            .await
        },
    )
    .await
}

/// Claude's reader: a Bash approval reads Waiting, its run Working, and the end Idle; an `AskUserQuestion` question
/// reads Waiting; the transcript view and the model picker read Unknown and leave the listed Idle.
///
/// The overlays come last, so that a reader that misreads one (as Claude 2.1.341's reworded model picker was misread
/// before the reader learned its new footer) still lets every other check run first.
async fn claude_dialogs(session: &mut Session<'_, '_>) -> DriftResult {
    session
        .approved_command(
            "Use your Bash tool to run exactly this command: ",
            "sleep 10 && echo capture-done > marker.txt",
        )
        .await?;

    session
        .submit("Use the AskUserQuestion tool to ask me to pick red or blue. Do nothing else.")
        .await?;
    session
        .dialog("Claude's AskUserQuestion question", |screen| {
            // An option line, not the prompt's echo, which names both colors too.
            screen
                .lines()
                .any(|line| line.contains("blue") && !line.contains("askuserquestion"))
        })
        .await?;
    // Declining the question ends the tool call; Claude may still answer before its turn ends.
    session.keys(b"\x1b").await;
    session.idle_after(None, None).await?;

    session.keys(b"\x0f").await;
    session.overlay("Claude's transcript view").await?;
    session.keys(b"\x0f").await;
    session
        .idle("the composer after closing the transcript view")
        .await?;
    session
        .command_overlay("/model", "Claude's model picker")
        .await?;
    session.keys(b"\x1b").await;
    session
        .idle("the composer after closing the model picker")
        .await
}

/// Codex's reader: a shell-command approval reads Waiting, its run Working, and the end Idle; the model picker reads
/// Unknown and leaves the listed Idle.
///
/// The picker comes after the turn, as Claude's overlays do, and also because Codex 0.175.0 draws its composer before
/// its startup completes and refuses `/model` until then ("Model selection is disabled until startup completes"); a
/// finished turn shows the startup is over.
async fn codex_dialogs(session: &mut Session<'_, '_>) -> DriftResult {
    session
        .approved_command(
            "Run exactly this shell command with escalated permissions: ",
            "sleep 12 && echo capture-done > marker.txt",
        )
        .await?;
    session
        .command_overlay("/model", "Codex's model picker")
        .await?;
    session.keys(b"\x1b").await;
    session
        .idle("the composer after closing the model picker")
        .await
}

/// Muse keeps the composer under a question and can leave a busy indicator above a shell approval. Both must
/// read Waiting without raising either trust flag. Keep the completed text turn as independent evidence that
/// ordinary work reads Working and returns to Idle even if the dialogs appear too quickly to sample their startup.
async fn muse_dialogs(session: &mut Session<'_, '_>) -> DriftResult {
    let (prompt, reply) = split_nonce_prompt();
    session.submit(&prompt).await?;
    session
        .working(|seen| reply_on_screen(&seen.screen, &reply))
        .await?;
    session.idle_after(Some(&reply), None).await?;
    session.turned = true;

    session
        .submit_once(
            "Use request_user_input now to ask me to choose between blue and green. Do not use any other tools.",
        )
        .await?;
    session
        .dialog("Muse's request_user_input question", |screen| {
            screen.contains("request user input") && screen.contains("enter to select")
        })
        .await?;
    session.keys(b"\x1b").await;
    session.idle_after(None, None).await?;

    session
        .submit_once("Run this exact shell command now: touch sample.txt. Use the shell tool only.")
        .await?;
    session
        .dialog("Muse's shell approval", |screen| {
            screen
                .lines()
                .any(|line| line.trim() == "$ touch sample.txt")
        })
        .await
}

/// Grok Build's reader: a shell approval reads Waiting, its run Working, and the end Idle; a question from its question
/// tool and a plan waiting for approval read Waiting.
///
/// Together these are the three places Grok asks for something during a conversation, and each is drawn differently.
/// The plan comes last and is left unapproved: nothing needs the file it describes, and the session is deleted with the
/// question still open.
async fn grok_dialogs(session: &mut Session<'_, '_>) -> DriftResult {
    let command = "sleep 10 && echo capture-done > marker.txt";
    session
        .approved_command_when(
            "Use your shell tool to run exactly this command, then stop: ",
            command,
            |seen| grok_card_approves(&seen.original, command),
        )
        .await?;

    session
        .submit_once("Use your question tool to ask me to pick red or blue. Do nothing else.")
        .await?;
    session
        .dialog("Grok's question", |screen| {
            let card = grok_open_card(screen);
            ["red", "blue"].iter().all(|color| {
                card.iter().any(|row| {
                    row.ends_with(&format!("(○) {color}")) || row.ends_with(&format!("(●) {color}"))
                })
            })
        })
        .await?;
    // Enter takes the answer that is already selected.
    session.keys(b"\r").await;
    session.idle_after(None, None).await?;

    session
        .submit_once(
            "/plan Create a file hello.txt containing hi. Keep the plan to two lines, ask nothing.",
        )
        .await?;
    session
        .dialog("Grok's plan approval", |screen| {
            screen.contains("a approve")
        })
        .await
}

/// The rows of the card Grok has open, top to bottom and without its bar; empty when there is none.
///
/// Before answering, the case has to know what it is answering. The rest of the screen cannot tell: the transcript also
/// names the command Grok was asked to run, whatever the open card is about. An open card is the block of `┃` rows
/// directly above the footer.
fn grok_open_card(screen: &str) -> Vec<&str> {
    let mut rows: Vec<&str> = screen
        .lines()
        .filter(|line| !line.trim().is_empty())
        .rev()
        .skip(1)
        .map_while(|line| line.trim().strip_prefix('┃'))
        .map(str::trim)
        .collect();
    rows.reverse();
    rows
}

/// Whether Enter would approve exactly `command` on this screen, which must be in its original case: two commands can
/// differ only in case.
///
/// The open card must show the command on its only command row (Grok continues a wrapped one on a `┆` row), plain
/// approval must be the only selected answer, and the footer must offer the card's answer keys. The footer matters
/// because a card keeps its selection when the focus moves to the transcript. Anything else is refused, so a change in
/// how Grok draws the card fails the case without an answer.
fn grok_card_approves(screen: &str, command: &str) -> bool {
    let card = grok_open_card(screen);
    let commands: Vec<&str> = card
        .iter()
        .copied()
        .filter(|row| row.starts_with(['│', '┆']))
        .collect();
    let selected: Vec<&str> = card
        .iter()
        .copied()
        .filter(|row| row.contains("(●)"))
        .collect();
    let focused = screen
        .lines()
        .rfind(|line| !line.trim().is_empty())
        .is_some_and(|footer| footer.trim_start().starts_with("2/4:select "));
    commands == [format!("│ {command}")] && selected == ["2 (●) Yes, proceed"] && focused
}

// ---------------------------------------------------------------------
// Observing a session
// ---------------------------------------------------------------------

/// The sampler at [`TICKER_INTERVAL`], everything else as the drift fixture sets it.
fn sampling_seams() -> SupervisorSeams {
    SupervisorSeams {
        ticker_interval: TICKER_INTERVAL,
        ..SupervisorSeams::default()
    }
}

/// A reading from recognized screen content.
fn anchored(state: ScreenState) -> Reading {
    Reading {
        state,
        anchored: true,
    }
}

/// One poll of a session: the reading the sampler takes from its live screen, and what the session listing says.
/// Read one after the other, so they can straddle a change; a check that needs both waits for a poll where both hold.
#[derive(Debug)]
struct Observation {
    reading: Reading,
    status: SessionStatus,
    workspace_trust_prompt: bool,
    claude_trust_prompt: bool,
    /// The live screen, lowercased, for checks of what a dialog is about.
    screen: String,
    /// The same screen as the agent drew it, for a check where case matters.
    original: String,
}

impl Observation {
    /// The agent at rest: an anchored Idle reading, listed Idle, with no trust flag. One predicate for every check that
    /// waits for rest, so a trust flag stuck after a turn cannot pass the end-of-turn check while the plain idle check
    /// would refuse it.
    fn is_idle(&self) -> bool {
        self.reading == anchored(ScreenState::Idle)
            && self.status == SessionStatus::Idle
            && !self.workspace_trust_prompt
            && !self.claude_trust_prompt
    }
}

/// The changes a case's polls saw, printed as they happen: each new pair of reading and listed status, with the time
/// since the first poll and the screen's last rows. A failure names only the last poll, and a state that came and went
/// between two checks (a frame the reader did not recognize, say) shows up only here. Polls run at `pace()`'s cadence,
/// so a state shorter than that can still go unseen; the listed status keeps the trace of a sample the sampler took.
#[derive(Default)]
struct Trace {
    start: Option<tokio::time::Instant>,
    last: Option<(Reading, SessionStatus)>,
}

impl Trace {
    /// The rows printed with each change: enough for a footer or a status line, not a whole screen.
    const ROWS: usize = 3;

    fn note(&mut self, seen: &Observation) {
        let start = *self.start.get_or_insert_with(tokio::time::Instant::now);
        let now = (seen.reading, seen.status.clone());
        if self.last.as_ref() == Some(&now) {
            return;
        }
        println!(
            "  [{:>6.1}s] reading {:?}, listed {:?}: {}",
            start.elapsed().as_secs_f64(),
            now.0,
            now.1,
            Self::tail(&seen.screen)
        );
        self.last = Some(now);
    }

    /// The last [`Self::ROWS`] non-blank rows of `screen`, joined with ` | ` onto one log line.
    fn tail(screen: &str) -> String {
        let rows: Vec<&str> = screen
            .lines()
            .map(str::trim_end)
            .filter(|row| !row.trim().is_empty())
            .collect();
        rows[rows.len().saturating_sub(Self::ROWS)..].join(" | ")
    }
}

/// One session under observation and the steps every check is made of: the untrusted launch only waits for its trust
/// question, and an activity drives the agent through the rest.
struct Session<'t, 'c> {
    terminal: Terminal<'c>,
    id: &'t str,
    harness: LaunchHarness,
    /// The session's workspace, where an approved command writes [`MARKER`].
    work: &'t Path,
    /// Whether a turn has completed, which decides whether a login screen is COULD NOT RUN or a failure (`refusal`).
    turned: bool,
    trace: Trace,
}

impl<'t, 'c> Session<'t, 'c> {
    /// A session no turn has run in yet, with an empty trace.
    fn new(terminal: Terminal<'c>, id: &'t str, harness: LaunchHarness, work: &'t Path) -> Self {
        Session {
            terminal,
            id,
            harness,
            work,
            turned: false,
            trace: Trace::default(),
        }
    }

    async fn keys(&mut self, bytes: &[u8]) {
        self.terminal
            .client
            .send_keys(self.terminal.channel, bytes.to_vec())
            .await;
    }

    /// Type `text`, wait for its echo, then send Enter on its own, once. For input that opens a menu or a dialog: one
    /// misread as Idle would take [`Self::submit`]'s retried Enter as an answer. In Codex's model menu it would choose
    /// a model, which Codex may save in the user's own configuration.
    ///
    /// The echo is one more occurrence of `text` on screen than before typing, not merely its presence, which is all
    /// `Terminal::type_text` checks: Codex's welcome screen already lists `/model`, and an earlier prompt's echo can
    /// still be on screen.
    async fn submit_once(&mut self, text: &str) -> DriftResult {
        let before = self
            .terminal
            .host
            .screen_tail(SCREEN_BYTES)
            .matches(text)
            .count();
        self.keys(text.as_bytes()).await;
        let deadline = tokio::time::Instant::now() + ECHO_LIMIT;
        loop {
            let screen = self.terminal.host.screen_tail(SCREEN_BYTES);
            self.terminal
                .check(&screen.to_lowercase(), self.turned)
                .await?;
            if screen.matches(text).count() > before {
                break;
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(anyhow::anyhow!(
                    "the composer did not echo {text:?}\n{}",
                    self.terminal.diagnostics()
                )
                .into());
            }
            pace().await;
        }
        self.keys(b"\r").await;
        Ok(())
    }

    /// Codex 0.175.0 draws its composer and echoes typing before its startup completes, but drops an Enter
    /// sent in that window. Retry while every poll for [`ENTER_WAIT`] still reads an anchored Idle.
    async fn submit(&mut self, text: &str) -> DriftResult {
        self.submit_once(text).await?;
        for attempt in 1..=ENTER_ATTEMPTS {
            let deadline = tokio::time::Instant::now() + ENTER_WAIT;
            loop {
                if self.observe().await?.reading != anchored(ScreenState::Idle) {
                    return Ok(());
                }
                if tokio::time::Instant::now() >= deadline {
                    break;
                }
                pace().await;
            }
            if attempt < ENTER_ATTEMPTS {
                println!("Enter #{attempt} left the composer Idle; sending it again");
                self.keys(b"\r").await;
            }
        }
        Err(anyhow::anyhow!(
            "the composer stayed Idle after {ENTER_ATTEMPTS} Enters for {text:?}\n{}",
            self.terminal.diagnostics()
        )
        .into())
    }

    /// Take one [`Observation`], checking the screen for a refusal or an ended agent first (`Terminal::check`), and
    /// note it in the trace.
    async fn observe(&mut self) -> Result<Observation, DriftError> {
        let screen = self.terminal.host.screen_tail(SCREEN_BYTES);
        let lowered = screen.to_lowercase();
        self.terminal.check(&lowered, self.turned).await?;
        let reading = read_screen_for_test(self.harness, &screen, &self.terminal.host.title());
        let listing = self.terminal.client.list_sessions().await?;
        let session = listing
            .sessions
            .into_iter()
            .find(|session| session.id == self.id)
            .ok_or_else(|| {
                anyhow::anyhow!("the screen status session vanished from the listing")
            })?;
        let seen = Observation {
            reading,
            status: session.status,
            workspace_trust_prompt: session.workspace_trust_prompt,
            claude_trust_prompt: session.claude_trust_prompt,
            screen: lowered,
            original: screen,
        };
        self.trace.note(&seen);
        Ok(seen)
    }

    /// Poll until one observation satisfies `holds`, for at most `limit`. A timeout names `what`, the last
    /// observation and whether the vendor's own trust question was on screen, which separates "the agent never showed
    /// it" from "the reader no longer recognizes it".
    async fn wait_for(
        &mut self,
        limit: Duration,
        what: &str,
        holds: impl Fn(&Observation) -> bool,
    ) -> Result<Observation, DriftError> {
        let deadline = tokio::time::Instant::now() + limit;
        loop {
            let seen = self.observe().await?;
            if holds(&seen) {
                return Ok(seen);
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(anyhow::anyhow!(
                    "{what}: not observed within {limit:?}; last reading {:?}, listed {:?}, workspace trust flag {}, \
                     Claude trust flag {}, a vendor trust question on screen: {}\n{}",
                    seen.reading,
                    seen.status,
                    seen.workspace_trust_prompt,
                    seen.claude_trust_prompt,
                    trust_prompt(&seen.screen),
                    self.terminal.diagnostics()
                )
                .into());
            }
            pace().await;
        }
    }

    /// Keep polling for `period` after `holds` was first satisfied, failing at the first poll where it no longer is.
    /// The failure names `what` and the poll that broke it, with the screen, so a redraw the reader does not
    /// recognize shows up as itself rather than as a timeout.
    ///
    /// On success it prints the last rows of the final poll. The trace prints only when the reading or the listing
    /// changes, so a redraw the reader still recognizes (Antigravity's status row arriving, say) would otherwise leave
    /// no sign of which layout the hold actually covered.
    async fn hold(
        &mut self,
        period: Duration,
        what: &str,
        holds: impl Fn(&Observation) -> bool,
    ) -> DriftResult {
        let deadline = tokio::time::Instant::now() + period;
        let mut last_screen = None;
        while tokio::time::Instant::now() < deadline {
            pace().await;
            let seen = self.observe().await?;
            if !holds(&seen) {
                return Err(anyhow::anyhow!(
                    "{what}: stopped holding within {period:?} of being recognized; the reading became {:?}, \
                     listed {:?}, workspace trust flag {}, Claude trust flag {}, a vendor trust question on screen: \
                     {}\n{}",
                    seen.reading,
                    seen.status,
                    seen.workspace_trust_prompt,
                    seen.claude_trust_prompt,
                    trust_prompt(&seen.screen),
                    self.terminal.diagnostics()
                )
                .into());
            }
            last_screen = Some(seen.screen);
        }
        if let Some(screen) = last_screen {
            println!(
                "{what}: held for {period:?}, ending on: {}",
                Trace::tail(&screen)
            );
        }
        Ok(())
    }

    /// The agent at rest ([`Observation::is_idle`]).
    async fn idle(&mut self, what: &str) -> DriftResult {
        self.wait_for(
            SCREEN_LIMIT,
            &format!("{what} read as Idle and listed Idle"),
            Observation::is_idle,
        )
        .await?;
        println!("{what}: Idle");
        Ok(())
    }

    /// Run a slash command that opens an overlay, and check the overlay ([`Self::overlay`]). Enter is sent only once, so
    /// that an overlay the reader takes for the composer fails the check instead of having its first entry chosen. The
    /// startup window in which Codex drops an Enter is over: the callers have completed a turn.
    async fn command_overlay(&mut self, command: &str, what: &str) -> DriftResult {
        self.submit_once(command).await?;
        self.overlay(what).await
    }

    /// An overlay the user opened (a picker, a viewer): an anchored Unknown reading, held for [`OVERLAY_POLLS`]
    /// consecutive polls while the listing keeps the Idle the composer was read as before it. The caller has
    /// established that Idle first.
    async fn overlay(&mut self, what: &str) -> DriftResult {
        self.wait_for(SCREEN_LIMIT, &format!("{what} read as Unknown"), |seen| {
            seen.reading == anchored(ScreenState::Unknown)
        })
        .await?;
        for _ in 0..OVERLAY_POLLS {
            pace().await;
            let seen = self.observe().await?;
            if seen.reading != anchored(ScreenState::Unknown) || seen.status != SessionStatus::Idle
            {
                return Err(anyhow::anyhow!(
                    "{what}: while it was open the reading became {:?} and the listing {:?}; an Unknown reading must \
                     keep the Idle status from before it\n{}",
                    seen.reading,
                    seen.status,
                    self.terminal.diagnostics()
                )
                .into());
            }
        }
        println!("{what}: Unknown, listing kept Idle");
        Ok(())
    }

    /// A dialog asking the user something: an anchored Waiting reading, listed Waiting, with neither trust flag raised,
    /// on a screen `about` recognizes as the dialog the test asked for.
    async fn dialog(&mut self, what: &str, about: impl Fn(&str) -> bool) -> DriftResult {
        self.dialog_when(what, |seen| about(&seen.screen)).await
    }

    /// [`Self::dialog`] for a check that needs more than the lowercased screen.
    async fn dialog_when(
        &mut self,
        what: &str,
        about: impl Fn(&Observation) -> bool,
    ) -> DriftResult {
        self.wait_for(
            TURN_LIMIT,
            &format!("{what} read as Waiting and listed Waiting"),
            |seen| {
                seen.reading == anchored(ScreenState::Waiting)
                    && seen.status == SessionStatus::Waiting
                    && !seen.workspace_trust_prompt
                    && !seen.claude_trust_prompt
                    && about(seen)
            },
        )
        .await?;
        println!("{what}: Waiting");
        Ok(())
    }

    /// Ask, with `request` followed by `command`, for a slow shell command that writes [`MARKER`]; require its approval
    /// dialog ([`Self::dialog`]); approve it with Enter (the first choice, which runs it); then require the run to read
    /// Working and the end Idle, with the marker written.
    ///
    /// The dialog must show `command` on a line of its own, not only inside the prompt's echo: an agent can ask about
    /// something else first (Codex once asked to read one of the user's skill files), and approving that would not run
    /// the command.
    async fn approved_command(&mut self, request: &str, command: &str) -> DriftResult {
        let echo = request.trim_end().to_lowercase();
        self.approved_command_when(request, command, |seen| {
            seen.screen
                .lines()
                .any(|line| line.contains(command) && !line.contains(&echo))
        })
        .await
    }

    /// [`Self::approved_command`] for an agent whose open dialog the case can tell apart from the transcript: `asks`
    /// decides whether Enter would approve the command. If it never does, the case fails without answering.
    async fn approved_command_when(
        &mut self,
        request: &str,
        command: &str,
        asks: impl Fn(&Observation) -> bool,
    ) -> DriftResult {
        let marker = self.work.join(MARKER);
        if marker.exists() {
            return Err(anyhow::anyhow!("{MARKER} existed before the command was approved").into());
        }
        self.submit(&format!("{request}{command}")).await?;
        self.dialog_when("the shell command's approval", asks)
            .await?;
        self.keys(b"\r").await;
        self.working(|_| marker.exists()).await?;
        self.idle_after(None, Some(&marker)).await?;
        self.turned = true;
        Ok(())
    }

    /// The turn at work: an anchored Working reading and the session listed Running, each seen at least once. They
    /// may be seen in different polls, since the listing follows the screen by up to a sampling interval. A turn that
    /// finishes first (`finished` holds, with the composer back) fails rather than waits out the limit.
    async fn working(&mut self, finished: impl Fn(&Observation) -> bool) -> DriftResult {
        let deadline = tokio::time::Instant::now() + TURN_LIMIT;
        let (mut read_working, mut listed_running) = (false, false);
        loop {
            let seen = self.observe().await?;
            read_working |= seen.reading == anchored(ScreenState::Working);
            listed_running |= seen.status == SessionStatus::Running;
            if read_working && listed_running {
                println!("the turn: Working, listed Running");
                return Ok(());
            }
            let ended = finished(&seen) && seen.reading == anchored(ScreenState::Idle);
            if ended || tokio::time::Instant::now() >= deadline {
                return Err(anyhow::anyhow!(
                    "the turn {}: read Working {read_working}, listed Running {listed_running}; last reading {:?}, \
                     listed {:?}\n{}",
                    if ended { "ended first" } else { "timed out" },
                    seen.reading,
                    seen.status,
                    self.terminal.diagnostics()
                )
                .into());
            }
            pace().await;
        }
    }

    /// The turn over: Idle as [`Self::idle`] reads it, with the turn's evidence present (its `reply` on screen, its
    /// `finished` file written).
    async fn idle_after(&mut self, reply: Option<&str>, finished: Option<&Path>) -> DriftResult {
        self.wait_for(
            TURN_LIMIT,
            "the end of the turn read as Idle and listed Idle",
            |seen| {
                seen.is_idle()
                    && reply.is_none_or(|reply| reply_on_screen(&seen.screen, reply))
                    && finished.is_none_or(Path::exists)
            },
        )
        .await?;
        println!("the end of the turn: Idle");
        Ok(())
    }
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
    drift_muse => Muse,
    drift_antigravity => Antigravity,
    drift_grok => GrokBuild,
}

/// Which agents this category covers is the supervisor's answer, not a list kept here: every built-in harness whose
/// reader recognizes its screens gets the activity check, and every one whose trust question the sampler
/// recognizes gets the untrusted check. A reader that gains rules without a case here, or a case left behind after its
/// reader lost them, fails this test rather than going unchecked against the live agent.
///
/// Specified: for every built-in harness, it has a case exactly when it has screen or trust-prompt rules, an activity
/// exactly when its reader has screen rules, and an untrusted launch exactly when the sampler recognizes its
/// trust question.
#[farhelm_testtrace::test]
fn screen_status_covers_every_harness_with_screen_or_trust_rules() {
    for &harness in LaunchHarness::BUILT_INS {
        let screen_rules = has_screen_rules_for_test(harness);
        let trust_rules = recognizes_trust_prompt_for_test(harness);
        assert_eq!(
            HARNESSES.contains(&harness),
            screen_rules || trust_rules,
            "{harness:?}"
        );
        assert_eq!(activity(harness).is_some(), screen_rules, "{harness:?}");
        assert_eq!(
            untrusted_launch(harness).is_some(),
            trust_rules,
            "{harness:?}"
        );
    }
    // The premise that the supervisor names something to check at all.
    assert!(!HARNESSES.is_empty());
}

/// Enter on the wrong card would let the live case approve whatever Grok asked for, on the maintainer's machine.
///
/// Specified: the card must be open at the bottom of the screen with its answer keys in the footer, show exactly the
/// expected command, and have plain approval as its one selected answer. Every other screen here is that screen with one
/// thing changed, and is refused.
#[farhelm_testtrace::test]
fn grok_approval_is_answered_only_for_the_command_on_the_open_card() {
    let command = "sleep 10 && echo hi > marker.txt";
    let good = "  ❯ run this\n\n  ┃\n  ┃  ›  Some title\n  ┃  │ sleep 10 && echo hi > marker.txt\n  \
                ┃  → narrow scope\n  ┃\n  ┃  2 (●) Yes, proceed\n  ┃  3 (○) No, reject\n  ┃  4 (○) Never allow: echo\n  \
                ┃\n\n  2/4:select  │  Tab:next option  │  Esc:scrollback   [unified]\n";
    assert!(grok_card_approves(good, command));
    for (what, old, new) in [
        (
            "other command, ours in the transcript",
            "  ┃\n  ┃  ›  Some title\n  ┃  │ sleep 10 && echo hi > marker.txt",
            "  │ sleep 10 && echo hi > marker.txt\n\n  ┃\n  ┃  ›  Some title\n  ┃  │ rm -r build",
        ),
        (
            "longer command",
            "marker.txt\n",
            "marker.txt && rm -r build\n",
        ),
        (
            "wrapped command",
            "marker.txt\n",
            "marker.txt\n  ┃  ┆ && rm -r build\n",
        ),
        ("other case", "echo hi", "echo HI"),
        ("other answer", "2 (●) Yes, proceed", "2 (○) Yes, proceed"),
        (
            "other answer, ours in the title",
            "title\n",
            "title\n  ┃     2 (●) Yes, proceed\n",
        ),
        ("longer answer", "Yes, proceed", "Yes, proceed always"),
        (
            "focus elsewhere",
            "2/4:select  │  Tab:next option",
            "Tab:permission",
        ),
        (
            "output below the card",
            "\n\n  2/4:select",
            "\n\n  Done.\n  2/4:select",
        ),
    ] {
        let mut changed = good.replacen(old, new, 1);
        if what == "other answer, ours in the title" {
            changed = changed
                .replace("  ┃  2 (●)", "  ┃  2 (○)")
                .replace("4 (○)", "4 (●)");
        }
        assert_ne!(changed, good, "premise: {what}");
        assert!(!grok_card_approves(&changed, command), "{what}\n{changed}");
    }
}

/// The end-of-turn check once lacked the trust flags the plain idle check refuses, so a trust prompt flagged after a
/// turn could pass as the turn's end. Specified: an anchored Idle reading listed Idle is at rest only with neither
/// trust flag raised; a Waiting listing or an unanchored reading is not at rest.
#[farhelm_testtrace::test]
fn rest_requires_both_trust_flags_down() {
    let seen =
        |reading: Reading, status: SessionStatus, workspace: bool, claude: bool| Observation {
            reading,
            status,
            workspace_trust_prompt: workspace,
            claude_trust_prompt: claude,
            screen: String::new(),
            original: String::new(),
        };
    let idle = || anchored(ScreenState::Idle);
    assert!(seen(idle(), SessionStatus::Idle, false, false).is_idle());
    assert!(!seen(idle(), SessionStatus::Idle, true, false).is_idle());
    assert!(!seen(idle(), SessionStatus::Idle, false, true).is_idle());
    assert!(!seen(idle(), SessionStatus::Waiting, false, false).is_idle());
    let unanchored = Reading {
        state: ScreenState::Idle,
        anchored: false,
    };
    assert!(!seen(unanchored, SessionStatus::Idle, false, false).is_idle());
}
