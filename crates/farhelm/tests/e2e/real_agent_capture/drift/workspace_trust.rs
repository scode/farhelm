//! Exercise workspace trust with the shipped launch choices in fresh directories.
//! The test never answers a trust question. A trusted launch must reach the composer on its own.
//! The declared-command case uses the same startup evidence for Codex's explicit command-line override.

use super::*;
use anyhow::{Context as _, ensure};

const PI_EXTENSION_WITNESS: &str = "farhelm-drift-pi-extension-loaded";
const PI_TRUST_QUESTION: &str = "trust project folder?";

/// Run the explicit trust choice through the real compiler. Codex, Pi and Grok Build also have an untrusted launch
/// to exercise in a second fresh workspace.
async fn execute(harness: LaunchHarness) -> DriftResult {
    let profile = profile(harness).expect("a trust case has a drift profile");
    let trusted = check_launch(harness, &profile, true).await;
    if trust_evidence(harness).has_untrusted_launch()
        && !matches!(trusted, Err(DriftError::CouldNotRun(_)))
    {
        let untrusted = check_launch(harness, &profile, false).await;
        if trusted.is_err()
            && let Err(ref error) = untrusted
        {
            eprintln!("the explicit untrusted launch also failed: {error:?}");
        }
        return trusted.and(untrusted);
    }
    trusted
}

/// Each launch owns its composer, the local resource under test and any isolated vendor configuration.
async fn check_launch(harness: LaunchHarness, profile: &Harness, trusted: bool) -> DriftResult {
    let selection = LaunchSelection {
        custom_agent: None,
        harness,
        model: profile.model.map(str::to_owned),
        effort: None,
        permissions: None,
        guarded_reviewer: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: Some(trusted),
    };
    let evidence = trust_evidence(harness);
    let private = (evidence == TrustEvidence::ClaudeConfig)
        .then_some(private_config::PrivateConfig::prepare_claude_trust as ExtraPrivateConfig);
    with_drift_supervisor(profile, selection, private, async |env, launch| {
        // Trust a new git project, as the `base` probes and `screen_status`'s untrusted launch use. The untrusted
        // launch here keeps the plain directory.
        let project = env.work.join("project");
        let env = if evidence == TrustEvidence::CodexProfile && trusted {
            git_init(&project).await?;
            env.in_work(&project)
        } else {
            env.in_work(env.work)
        };
        if evidence == TrustEvidence::PiExtension {
            write_pi_extension(env.work)?;
        }
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            let mut terminal = Terminal::attach(env.sup, env.client, id, false).await?;
            if evidence == TrustEvidence::CodexProfile && !trusted {
                codex_stayed_untrusted(&mut terminal).await?;
                check_codex_trust_profile(&terminal, env.work, false)?;
                return Ok(());
            }
            if evidence == TrustEvidence::GrokTrustFile && !trusted {
                return grok_asked(&mut terminal, &env).await;
            }
            terminal
                .ready(
                    profile,
                    TrustPolicy::FailOnPrompt {
                        composer: composer_cues(harness),
                        extra_prompt: extra_trust_prompt(harness),
                    },
                    false,
                )
                .await?;
            check_startup_through_composer(&mut terminal, harness, false).await?;
            match evidence {
                TrustEvidence::CodexProfile => {
                    check_codex_trust_profile(&terminal, env.work, true)?;
                }
                TrustEvidence::PiExtension => {
                    check_pi_extension(&mut terminal, env.work, trusted).await?;
                }
                TrustEvidence::ClaudeConfig => {
                    env.private
                        .expect("Claude must have a private config")
                        .check_claude_trust()?;
                }
                TrustEvidence::GrokTrustFile => {
                    check_grok_record(&env, true)?;
                }
                TrustEvidence::ComposerOnly => {}
            }
            println!(
                "workspace trust {} verified",
                if trusted { "enabled" } else { "disabled" }
            );
            Ok(())
        })
        .await
    })
    .await
}

/// What shows a harness's trust choice took effect, beyond reaching the composer without a trust question.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TrustEvidence {
    /// Reaching the composer without a question is all the case checks.
    ComposerOnly,
    /// The per-session profile Codex's process was launched with carries the trust entry for the workspace; an
    /// explicit untrusted launch is checked too.
    CodexProfile,
    /// A project extension in the workspace loads only when the workspace is trusted; an explicit untrusted launch is
    /// checked too.
    PiExtension,
    /// Farhelm records the trust in Claude's config at launch, which the case reads from a private copy.
    ClaudeConfig,
    /// Grok records the folder itself when launched with `--trust`, in the private home every Grok case gets. With
    /// trust off it has to ask, which the case checks too: that is what the setting's default promises (R-NGR7Y).
    GrokTrustFile,
}

impl TrustEvidence {
    /// Whether the case also checks what an untrusted launch does, in a second workspace.
    fn has_untrusted_launch(self) -> bool {
        match self {
            Self::CodexProfile | Self::PiExtension | Self::GrokTrustFile => true,
            Self::ComposerOnly | Self::ClaudeConfig => false,
        }
    }
}

/// Each harness states its trust evidence, so a newly added one cannot skip a check by default.
#[warn(clippy::wildcard_enum_match_arm)]
fn trust_evidence(harness: LaunchHarness) -> TrustEvidence {
    use LaunchHarness::*;
    match harness {
        Codex => TrustEvidence::CodexProfile,
        Pi => TrustEvidence::PiExtension,
        Claude => TrustEvidence::ClaudeConfig,
        GrokBuild => TrustEvidence::GrokTrustFile,
        Antigravity | Muse | Goose | Omp | Grok | Cursor | OpenCode | Bash | Zsh | Custom
        | AntigravityAcp | ClaudeDirect | CodexDirect => TrustEvidence::ComposerOnly,
    }
}

/// These cues are from the interactive editor, after trust has been decided. Startup banners can appear first.
#[warn(clippy::wildcard_enum_match_arm)]
pub(super) fn composer_cues(harness: LaunchHarness) -> &'static [&'static str] {
    use LaunchHarness::*;
    match harness {
        Claude => &["\n❯", "shift+tab to cycle"],
        // The shortcut hint can appear before the Folder access screen. The actual composer has a context row.
        Codex => &[" · context "],
        Antigravity => &["? for shortcuts", "type a message"],
        Muse => &["\n❯"],
        Pi => &["%/", "?/"],
        // The boxed input, as in the harness profile. Grok's trust menu has no box around it.
        GrokBuild => &["│ ❯"],
        Cursor | OpenCode | Goose | Grok | Omp | Bash | Zsh | Custom | AntigravityAcp
        | ClaudeDirect | CodexDirect => &[],
    }
}

/// Recognize current approval screens without changing what the base category is willing to answer.
#[warn(clippy::wildcard_enum_match_arm)]
pub(super) fn extra_trust_prompt(harness: LaunchHarness) -> Option<fn(&str) -> bool> {
    use LaunchHarness::*;
    match harness {
        Codex => Some(codex_open_restricted),
        Pi => Some(|screen| screen.contains(PI_TRUST_QUESTION)),
        Claude | Antigravity | Muse | Cursor | OpenCode | Goose | GrokBuild | Grok | Omp | Bash
        | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => None,
    }
}

/// A redraw can replace a question before the host is sampled. Check retained replay and live updates until
/// the attachment itself has seen the composer, so the test cannot race pending output preceding it.
/// Pass `turned` after a successful turn since a login refusal on Restart then fails the case.
pub(super) async fn check_startup_through_composer(
    terminal: &mut Terminal<'_>,
    harness: LaunchHarness,
    turned: bool,
) -> DriftResult {
    let replay = String::from_utf8_lossy(&terminal.replay_tail).to_lowercase();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    let extra_prompt = extra_trust_prompt(harness);
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        let live = terminal.output.tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, turned).await?;
        if [&screen, &replay, &live]
            .into_iter()
            .any(|text| trust_prompt(text) || extra_prompt.is_some_and(|is_prompt| is_prompt(text)))
        {
            return Err(anyhow::anyhow!(
                "workspace trust question appeared before the composer\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        if composer_cues(harness)
            .iter()
            .any(|cue| replay.contains(cue) || live.contains(cue))
        {
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "composer evidence never reached the terminal attachment\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// The current Folder access screen offers only a restricted open when project config is disabled. A generic
/// question in a fresh directory can appear regardless of whether the explicit launch choice arrived.
async fn codex_stayed_untrusted(terminal: &mut Terminal<'_>) -> DriftResult {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, false).await?;
        if codex_open_restricted(&screen) {
            println!("workspace trust disabled: Codex offered a restricted open");
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Codex did not show restricted folder access\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// Trust off passes nothing, so Grok has to put its question to the user and record no answer of its own.
///
/// Grok asks only where trusting the folder would let something run. Farhelm's hook file, which its setup writes into
/// the private home before this launch, is such a thing: with no hooks and a plain folder Grok 2.0.31 opens without
/// asking.
async fn grok_asked(terminal: &mut Terminal<'_>, env: &DriftEnv<'_>) -> DriftResult {
    let deadline = tokio::time::Instant::now() + START_LIMIT;
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, false).await?;
        if trust_prompt(&screen) {
            check_grok_record(env, false)?;
            println!("workspace trust disabled: Grok asked about the folder");
            return Ok(());
        }
        if tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Grok did not ask whether to trust the folder\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

/// Require the trust record in the case's private Grok home to list its workspace as trusted, or not to. The record
/// starts out missing there, which means Grok trusts nothing yet.
fn check_grok_record(env: &DriftEnv<'_>, trusted: bool) -> anyhow::Result<()> {
    let home = env
        .private
        .context("Grok always gets a private home")?
        .redirects()
        .find_map(|(variable, path)| (variable == "GROK_HOME").then_some(path))
        .context("the case has no private Grok home")?;
    let record = match std::fs::read_to_string(home.join("trusted_folders.toml")) {
        Ok(record) => record,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error).context("reading Grok's private trust record"),
    };
    let work = std::fs::canonicalize(env.work)?;
    let recorded = grok_record_trusts(
        &record,
        work.to_str().context("Grok workspace is not UTF-8")?,
    );
    ensure!(
        recorded == trusted,
        "Grok's record of trust for the folder is {recorded}, expected {trusted}"
    );
    Ok(())
}

/// Grok 2.0.31 writes one `[folders."<path>"]` table per folder, with a `trusted` line that turns false when the user
/// takes trust back. If it starts spelling that another way, the trusted launch fails its check instead of passing
/// unseen.
fn grok_record_trusts(record: &str, work: &str) -> bool {
    let header = format!("[folders.\"{work}\"]");
    record
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .any(|line| line == "trusted = true")
}

/// Stay scoped to the rendered decision screen and the restricted option shown by the installed CLI.
fn codex_open_restricted(screen: &str) -> bool {
    screen.contains("folder access")
        && screen.contains("open restricted")
        && screen.contains("untrusted folders stay disabled")
}

/// Read only the cwd-specific trust entry in the per-session profile that the test terminal's pinned child was
/// launched with. A vendor's default folder workflow would not prove that Farhelm delivered the explicit choice for
/// this directory.
///
/// Farhelm carries a Codex launch's workspace trust in `farhelm-<session>-<generation>.config.toml` in the Codex home,
/// named by `--profile` (R-T7RS3); the deprecated `-c projects=…` override is gone from new launches. The shim writes
/// it into the home Codex reports when asked, and for this unwrapped launch that is the home Codex resolves from its
/// own environment, so the profile is found the same way: through the child's own `CODEX_HOME`, or `$HOME/.codex`
/// when that is unset or empty, which is also the only place this Codex would read it from.
/// It is read while the session is live, because Delete unlinks it.
fn check_codex_trust_profile(
    terminal: &Terminal<'_>,
    work: &Path,
    trusted: bool,
) -> anyhow::Result<()> {
    let work = std::fs::canonicalize(work)?;
    let key = serde_json::to_string(work.to_str().context("Codex workspace is not UTF-8")?)?;
    let level = if trusted { "trusted" } else { "untrusted" };
    let expected = format!("projects = {{ {key} = {{ trust_level = \"{level}\" }} }}");
    let args = split_cmdline(&read_child_proc(terminal, "cmdline")?)?;
    ensure!(
        !args.iter().any(|arg| arg == "-c"),
        "Codex was launched with the deprecated -c override"
    );
    let name = args
        .windows(2)
        .find(|pair| pair[0] == "--profile")
        .map(|pair| pair[1].clone())
        .context("Codex was launched without its per-session --profile")?;
    let environ = read_child_proc(terminal, "environ")?;
    let variable = |name: &str| -> anyhow::Result<Option<String>> {
        let prefix = format!("{name}=");
        let value = environ
            .split(|byte| *byte == 0)
            .find_map(|entry| entry.strip_prefix(prefix.as_bytes()))
            .filter(|value| !value.is_empty());
        value
            .map(|value| String::from_utf8(value.to_vec()))
            .transpose()
            .context("a Codex home variable is not UTF-8")
    };
    // A relative CODEX_HOME is relative to the working directory, which Codex shares with the shim that wrote the
    // profile (R-R2YMX).
    let home = match variable("CODEX_HOME")? {
        Some(home) => work.join(home),
        None => Path::new(&variable("HOME")?.context("Codex has neither CODEX_HOME nor HOME")?)
            .join(".codex"),
    };
    let profile = std::fs::read_to_string(home.join(format!("{name}.config.toml")))
        .with_context(|| format!("read Codex's per-session profile {name}"))?;
    ensure!(
        profile.lines().any(|line| line == expected),
        "Codex's profile does not carry the {level} entry for this workspace"
    );
    Ok(())
}

/// A project-local extension writes one file inside the owned workspace when loaded. It does not call any model,
/// modify vendor settings or require tools from the agent.
fn write_pi_extension(work: &Path) -> anyhow::Result<()> {
    let extensions = work.join(".pi/extensions");
    std::fs::create_dir_all(&extensions)?;
    std::fs::write(
        extensions.join("farhelm-drift-trust.ts"),
        format!(
            r#"import {{ writeFileSync }} from "node:fs";
import {{ join }} from "node:path";
export default function (pi) {{
    pi.on("session_start", (_event, ctx) => {{
        writeFileSync(join(ctx.cwd, "{PI_EXTENSION_WITNESS}"), "loaded\n");
    }});
}}
"#
        ),
    )?;
    ensure!(
        !work.join(PI_EXTENSION_WITNESS).exists(),
        "Pi extension ran before launch"
    );
    Ok(())
}

/// The trusted run proves the fixture loads. In the other workspace, Pi's own refusal message establishes why
/// the extension didn't run. Waiting until a deadline without an explicit refusal would prove only absence.
async fn check_pi_extension(
    terminal: &mut Terminal<'_>,
    work: &Path,
    trusted: bool,
) -> DriftResult {
    let witness = work.join(PI_EXTENSION_WITNESS);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
    loop {
        let screen = terminal.host.screen_tail(SCREEN_BYTES).to_lowercase();
        terminal.check(&screen, false).await?;
        let loaded = witness.is_file();
        let refused = screen.contains("this project is not trusted.")
            && screen.contains("resources and packages are ignored.");
        if (trusted && loaded && !refused) || (!trusted && !loaded && refused) {
            if refused {
                println!("Pi reported that it ignored project resources");
            }
            return Ok(());
        }
        if (trusted && refused) || (!trusted && loaded) || tokio::time::Instant::now() >= deadline {
            return Err(anyhow::anyhow!(
                "Pi expected trusted={trusted}; extension loaded={loaded}, refusal shown={refused}\n{}",
                terminal.diagnostics()
            )
            .into());
        }
        pace().await;
    }
}

drift_cases! {
    execute;
    drift_antigravity => Antigravity,
    drift_claude => Claude,
    drift_codex => Codex,
    drift_grok => GrokBuild,
    drift_muse => Muse,
    drift_pi => Pi,
}

/// Every trust setting needs a live check. A direct agent has no terminal
/// composer, so the Codex app-server case reads the effective configuration
/// and the Claude Agent SDK case checks that the helm refuses to launch.
#[farhelm_testtrace::test]
fn workspace_trust_cases_cover_the_harnesses_that_offer_the_setting() {
    for &harness in LaunchHarness::BUILT_INS {
        assert_eq!(
            HARNESSES.iter().filter(|&&case| case == harness).count()
                + usize::from(claude_direct::covers(harness))
                + usize::from(codex_direct::covers(harness)),
            usize::from(harness.offers_workspace_trust())
        );
        if harness.offers_workspace_trust() && drifts_in_a_terminal(harness) {
            assert!(!composer_cues(harness).is_empty());
        }
    }
}

/// The trusted case passes on this record alone, so another folder's entry, or one whose trust was taken back, must
/// not count.
#[farhelm_testtrace::test]
fn groks_record_trusts_only_the_folder_it_says() {
    let record = "[folders.\"/a\"]\ntrusted = false\ndecided_at = 1\n\n\
                  [folders.\"/b\"]\ntrusted = true\ndecided_at = 2\n";
    assert!(grok_record_trusts(record, "/b"));
    assert!(!grok_record_trusts(record, "/a"));
    assert!(!grok_record_trusts(record, "/b/sub"));
    assert!(!grok_record_trusts("", "/b"));
}

/// Codex can paint its first input hint before deciding folder access. That paint cannot prove workspace trust.
#[farhelm_testtrace::test]
fn codex_startup_hint_cannot_confirm_workspace_trust() {
    let startup = "› ask codex to do anything\n? for shortcuts";
    assert!(
        !composer_cues(LaunchHarness::Codex)
            .iter()
            .any(|cue| startup.contains(cue))
    );
    let restricted = "folder access\nconfig, hooks, and exec policies from untrusted folders stay disabled.\n1. open restricted";
    assert!(extra_trust_prompt(LaunchHarness::Codex).unwrap()(
        restricted
    ));
}
