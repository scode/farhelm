//! Exercise a user wrapper around both commands the helm composes. A successful first turn alone would miss
//! losing the wrapper on Restart, and a working Codex session alone wouldn't tell us whether its home probe
//! went through the wrapper too.

use super::*;
use anyhow::Context as _;

/// Leave Bash above the agent by giving it work after the agent exits. In particular, a final `"$@"` alone
/// can turn into an exec and never exercise a resident intermediary.
const RESIDENT: &str = r#""$@"; rc=$?; exit "$rc""#;
const EXEC: &str = r#"exec "$@""#;

/// Codex asks for its home over stdio before each launch. Record the probe in the fresh workspace without
/// touching stdout or logging any session credentials. Record the launch too so the order matters.
const CODEX_RESIDENT_SCRIPT: &str = r#"if [[ $# == 4 && $1 == codex && $2 == app-server && $3 == --listen && $4 == stdio:// ]]; then
    if [[ -v FARHELM_SESSION_TOKEN || -v FARHELM_SUPERVISOR_SOCK ]]; then
        echo 'The home probe received a session token or supervisor socket' >&2
        exit 1
    fi
    echo probe >> .wrapper-log || { echo 'Could not record the home probe' >&2; exit 1; }
else
    echo launch >> .wrapper-log || { echo 'Could not record the launch' >&2; exit 1; }
fi
"$@"; rc=$?; exit "$rc""#;

/// The expected process and the evidence to check on each launch go together.
enum Wrapper {
    Exec,
    Resident,
    ResidentWithProbe,
}

impl Wrapper {
    fn script(&self) -> &'static str {
        match self {
            Self::Exec => EXEC,
            Self::Resident => RESIDENT,
            Self::ResidentWithProbe => CODEX_RESIDENT_SCRIPT,
        }
    }

    /// Inspect the host's pinned child at the composer. For a resident wrapper that's Bash itself, so the
    /// script must still be in its argv. For an exec wrapper only the environment entry should survive.
    fn check(
        &self,
        term: &Terminal<'_>,
        work: &Path,
        sentinel: &str,
        resumed: bool,
    ) -> anyhow::Result<()> {
        check_child_words(term, "environ", &[sentinel])?;
        match self {
            Self::Exec => check_child_lacks_words(term, &[self.script()])?,
            Self::Resident | Self::ResidentWithProbe => {
                check_child_words(term, "cmdline", &["-c", self.script(), "_"])?;
            }
        }
        if let Self::ResidentWithProbe = self {
            let log = std::fs::read_to_string(work.join(".wrapper-log"))
                .context("reading Codex wrapper invocations")?;
            let expected = "probe\nlaunch\n".repeat(if resumed { 2 } else { 1 });
            anyhow::ensure!(
                log == expected,
                "expected one wrapped Codex home probe before each launch, got {log:?}"
            );
        }
        Ok(())
    }
}

/// Use exec for OMP to avoid the resident wrapper gap in R-JJ44G. Grok, Goose and Pi exercise exec too,
/// leaving the other four cases to check attribution below a resident shell.
#[warn(clippy::wildcard_enum_match_arm)]
fn wrapper(kind: LaunchHarness) -> Wrapper {
    use LaunchHarness::*;
    match kind {
        Claude | Muse | Antigravity => Wrapper::Resident,
        Codex => Wrapper::ResidentWithProbe,
        GrokBuild | Omp | Pi | Goose => Wrapper::Exec,
        Bash | Zsh | OpenCode | Custom | Grok | Cursor | AntigravityAcp | ClaudeDirect
        | CodexDirect => {
            panic!("no tracked terminal for {kind:?}")
        }
    }
}

/// Prefix words carry their own Bash quoting. The dummy $0 keeps the agent's program in "$@".
fn wrapped_selection(kind: LaunchHarness, profile: &Harness, sentinel: &str) -> LaunchSelection {
    LaunchSelection {
        wrapper_prefix: Some(
            ["env", sentinel, "bash", "-c", wrapper(kind).script(), "_"]
                .map(|word| shell_words::quote(word).into_owned())
                .into(),
        ),
        ..ordinary_selection(kind, profile)
    }
}

/// Use a fresh value per session so an inherited environment can't supply the marker if the wrapper is lost.
async fn execute(kind: LaunchHarness) -> DriftResult {
    let profile = profile(kind).expect("a wrapper case requires a terminal profile");
    let sentinel = format!("FH_DRIFT_WRAPPED={}", uuid::Uuid::new_v4());
    let selection = wrapped_selection(kind, &profile, &sentinel);
    with_drift_supervisor(&profile, selection, None, async |env, launch| {
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            check_tracked_restart(
                &env,
                &profile,
                id,
                TrustPolicy::AutoAnswer,
                async |term, resumed| {
                    wrapper(kind).check(term, env.work, &sentinel, resumed)?;
                    Ok(())
                },
            )
            .await
        })
        .await
    })
    .await
}

drift_cases! {
    execute;
    drift_claude => Claude,
    drift_codex => Codex,
    drift_antigravity => Antigravity,
    drift_goose => Goose,
    drift_grok => GrokBuild,
    drift_muse => Muse,
    drift_pi => Pi,
    drift_omp => Omp,
}

/// Every terminal agent with capture must exercise the prefix. An untracked agent couldn't establish that
/// Restart preserved the conversation.
#[farhelm_testtrace::test]
fn wrappers_cover_exactly_the_tracked_terminal_agents() {
    for &kind in LaunchHarness::ALL {
        assert_eq!(
            HARNESSES.contains(&kind),
            profile(kind).is_some_and(|p| p.hook_witness.is_some()),
            "{kind:?}"
        );
    }
}

/// A wrapper must leave the entire compiled command intact (including Goose's own env prefix). Splitting
/// the raw prefix checks that Bash sees a single script with literal "$@" and a distinct $0 on both launches.
#[farhelm_testtrace::test]
fn the_shell_wraps_the_whole_start_and_resume_command() {
    let state = farhelm_teststate::tempdir().unwrap();
    let sentinel = "FH_DRIFT_WRAPPED=one word";
    for &kind in HARNESSES {
        let profile = profile(kind).unwrap();
        let bare = farhelm_helm::compile_agent_launch(ordinary_selection(kind, &profile)).unwrap();
        let wrapped = compile_drift_launch(
            wrapped_selection(kind, &profile, sentinel),
            profile.update_override,
            state.path(),
            None,
        )
        .unwrap();
        let prefix = wrapped
            .agent_selection()
            .unwrap()
            .wrapper_prefix
            .as_deref()
            .unwrap();
        let words = shell_words::split(&prefix.join(" ")).unwrap();
        let program = farhelm_proto::yolo::effective_program_index(&words).unwrap();
        assert_eq!(words[0], "env");
        assert_eq!(words[program - 1], sentinel);
        assert_eq!(
            words[program..],
            ["bash", "-c", wrapper(kind).script(), "_"]
        );
        for (actual, expected) in [
            (wrapped.start_argv().unwrap(), bare.start_argv().unwrap()),
            (
                wrapped.resume_argv().unwrap().unwrap(),
                bare.resume_argv().unwrap().unwrap(),
            ),
        ] {
            assert_eq!(
                actual.strip_prefix(prefix),
                Some(expected.as_slice()),
                "{kind:?}"
            );
        }
    }
}

/// A space or apostrophe in the private mirror path must not redirect Grok away from its test hooks.
#[farhelm_testtrace::test]
fn the_grok_mirror_reaches_the_wrapper_as_one_assignment() {
    let state = farhelm_teststate::tempdir().unwrap();
    let home = state.path().join("Grok's private home");
    let kind = LaunchHarness::GrokBuild;
    let profile = profile(kind).unwrap();
    let launch = compile_drift_launch(
        wrapped_selection(kind, &profile, "FH_DRIFT_WRAPPED=yes"),
        profile.update_override,
        state.path(),
        Some(&home),
    )
    .unwrap();
    let prefix = launch
        .agent_selection()
        .unwrap()
        .wrapper_prefix
        .as_deref()
        .unwrap();
    let words = shell_words::split(&prefix.join(" ")).unwrap();
    assert_eq!(words[0], "env");
    assert_eq!(words[1], format!("GROK_HOME={}", home.display()));
    assert_eq!(words[2], "FH_DRIFT_WRAPPED=yes");
}

/// Check both sides of the prefix boundary (R-FJ9PW). The two assignments must share one env before
/// Bash, and the remaining command must still start with omp.
#[farhelm_testtrace::test]
fn omp_keeps_both_assignments_before_one_exec_wrapper() {
    let state = farhelm_teststate::tempdir().unwrap();
    let kind = LaunchHarness::Omp;
    let profile = profile(kind).unwrap();
    let launch = compile_drift_launch(
        wrapped_selection(kind, &profile, "FH_DRIFT_WRAPPED=yes"),
        profile.update_override,
        state.path(),
        None,
    )
    .unwrap();
    let start = launch.start_argv().unwrap();
    let prefix = launch
        .agent_selection()
        .unwrap()
        .wrapper_prefix
        .as_deref()
        .unwrap();
    let words = shell_words::split(&prefix.join(" ")).unwrap();
    assert_eq!(words[0], "env");
    assert!(words[1].starts_with("PI_CONFIG_FILES="));
    assert_eq!(words[2], "FH_DRIFT_WRAPPED=yes");
    assert_eq!(
        farhelm_proto::yolo::effective_program_index(&start),
        Some(3)
    );
    assert_eq!(words[3..], ["bash", "-c", r#"exec "$@""#, "_"]);
    let agent = start.strip_prefix(prefix).unwrap();
    let program = farhelm_proto::yolo::effective_program_index(agent).unwrap();
    assert_eq!(agent[program], "omp");
}
