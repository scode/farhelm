//! `farhelm-fixtures`: the stand-in programs Farhelm's tests run, kept out
//! of the product binary.
//!
//! The e2e tests and the GUI's end-to-end scripts need an "agent" that behaves
//! deterministically (prompts, colors, terminal modes, conversation records,
//! floods), and a sweep that reaps the state directories dead test runs
//! leave under `/tmp`; the e2e terminal host cleanup tests also start real
//! terminal hosts through a command line (`spawn-terminal-host`). The first two used
//! to be hidden `farhelm internal` subcommands, which shipped several
//! thousand lines of test fixtures in every release and made the product
//! binary depend on `farhelm-teststate`. This package is never shipped (`dist = false`).
//!
//! The e2e tests find this binary next to the `farhelm` binary they test,
//! in the same target directory; `.config/nextest.toml` builds it before any
//! e2e test runs.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod fake_acp;
mod fake_agent;
mod spawn_host;

#[derive(Parser)]
#[command(
    name = "farhelm-fixtures",
    about = "Test fixture programs for Farhelm's test suites"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// A scripted TUI standing in for real agents in tests: prompts,
    /// echoes, colors, terminal modes, and raw-byte output — deterministic
    /// and free of vendor auth (PLAN_M1.md's test harness).
    FakeAgent {
        /// Behavior script.
        #[arg(long, value_enum, default_value_t = fake_agent::Script::Basic)]
        script: fake_agent::Script,
        /// Root the record-writing scripts hang their `.claude`/`.codex`
        /// trees off, mirroring the supervisor's own injectable agent home
        /// (PLAN_M3.md item 8). A flag rather than `$HOME` because the
        /// tests that use it must not mutate the test process's
        /// environment, and because concurrent harnesses each need their
        /// own tree. Ignored by every other script.
        #[arg(long)]
        record_home: Option<PathBuf>,
        /// The transcript [`fake_agent::Script::Replay`] prints before it
        /// settles (see `docs/readme-hero/SPEC.md`). Ignored by every other
        /// script.
        #[arg(long)]
        transcript: Option<PathBuf>,
        /// The shape [`fake_agent::Script::Replay`] holds after the
        /// transcript; each one is chosen for the status the supervisor
        /// classifies it as. Ignored by every other script.
        #[arg(long, value_enum)]
        then: Option<fake_agent::ReplayThen>,
        /// The status `--then exit` exits with.
        #[arg(long, default_value_t = 0)]
        exit_code: i32,
        /// Fire the real Claude `SessionStart` hook for this conversation id
        /// before the script starts, so the session has a captured
        /// conversation and Restart (which only ever resumes) is available,
        /// without a test having to type into the terminal. The old browser
        /// specs used it; a resume command that passes the resumed id here
        /// keeps a restarted session resumable. Works with every script.
        #[arg(long)]
        report_conversation: Option<String>,
        /// Whose dialog shape [`fake_agent::Script::Replay`]'s menus
        /// imitate; staging passes the harness the session stands in for.
        /// Ignored by every other script.
        #[arg(long, value_enum, default_value_t)]
        dialect: fake_agent::ReplayDialect,
        /// Whatever the supervisor appends for the real vendor after the
        /// fixture's own flags — the per-launch hook flags, or anything a
        /// test's resume template places there. Every script tolerates the
        /// tail; only the record-writing scripts (`claude-record`,
        /// `codex-record`, `muse-hook-report`) print the process argv in
        /// their `FAKE-AGENT ARGV:` marker, which is where a test asserts on injection
        /// without the fixture understanding the injected flags.
        ///
        /// The `agent-relay` script is the one that reads the injected tail
        /// rather than merely tolerating it — but it reads
        /// `std::env::args()` directly rather than this field, on purpose:
        /// what it is standing in for is a VENDOR parsing the argv the
        /// supervisor built, so it should see exactly that rather than a
        /// re-parse of it. What this field still does for it is the same
        /// thing it does for every other script — keep clap from rejecting
        /// the whole command line before `run` is ever reached.
        ///
        /// The conversation-capture and restart integration fixtures
        /// (`conversation_identity_capture.rs`, `restart_with_resume.rs`)
        /// ARE this binary, symlinked as `claude` or `codex` and invoked as
        /// `farhelm-fixtures fake-agent`. Muse's `muse-hook-report` uses the
        /// same tail to read its actual `-c hooks=<JSON>` callbacks. A
        /// supervisor that appends real-vendor flags to that argv the way
        /// it does for the genuine CLI —
        /// `--settings <json>` for Claude-kind sessions, or
        /// `--dangerously-bypass-hook-trust -c ... -c ...` for Codex-kind
        /// ones — would otherwise hand clap flags it has no arm for, and
        /// clap rejects the whole argv with a usage error, killing the
        /// fixture before a single line of script output is produced.
        /// `trailing_var_arg` plus `allow_hyphen_values` make capture begin
        /// at the first token clap does not recognize (`--script` and
        /// `--record-home` still bind normally ahead of it), the same
        /// tolerance a real vendor CLI has for flags appended after its own.
        /// Order is preserved so the marker can be asserted on verbatim.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        extra: Vec<String>,
    },
    /// A scripted Agent Client Protocol agent standing in for a directly
    /// integrated agent (`agy acp`): JSON-RPC on stdin and stdout, each
    /// turn scripted by its prompt's lines (see `fake_acp`'s module docs).
    FakeAcp {
        #[command(flatten)]
        options: fake_acp::Options,
        /// Whatever the launch appends (a YOLO flag, say): tolerated and
        /// ignored, as the real agent's own flags would be.
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        extra: Vec<String>,
    },
    /// Start one real terminal host in a state directory's socket
    /// directory, the way the supervisor starts one, and print
    /// `<pid> <socket>` once it is ready. For harnesses that must show
    /// which hosts their cleanup ends and which it leaves alone (the
    /// desktop smoke, the e2e suite's `terminal_host_cleanup`). The host outlives this command;
    /// the caller ends it.
    SpawnTerminalHost {
        /// The `farhelm` binary the host runs as
        /// (`farhelm internal terminal-host`). Named rather than found
        /// beside this binary so the caller decides which build's host it
        /// gets.
        #[arg(long)]
        farhelm: PathBuf,
        /// The state directory whose `hosts` directory gets the socket.
        #[arg(long)]
        state_dir: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    // The lifecycle tests need a live process with conmon's argv, including
    // its binary name. Invoking the fixture through a symlink preserves that
    // name and lets the test run without a container engine.
    #[cfg(target_os = "linux")]
    if let Some(program) = std::env::args_os().next()
        && std::path::Path::new(&program).file_name() == Some(std::ffi::OsStr::new("conmon"))
    {
        return hold_conmon();
    }
    match Cli::parse().command {
        Cmd::FakeAgent {
            script,
            record_home,
            transcript,
            then,
            exit_code,
            dialect,
            report_conversation,
            // The fake agent does not need to understand the injected
            // tail — it only has to survive parsing it. The record
            // scripts read the same strings straight from
            // `std::env::args()` for their `FAKE-AGENT ARGV:` marker,
            // so nothing is passed through here.
            extra: _,
        } => {
            if let Some(conversation) = report_conversation {
                fake_agent::report_conversation_at_start(&conversation)?;
            }
            fake_agent::run(
                script,
                record_home,
                fake_agent::ReplayOptions {
                    transcript,
                    then,
                    exit_code,
                    dialect,
                },
            )
        }
        Cmd::FakeAcp { options, extra: _ } => fake_acp::run(options),
        Cmd::SpawnTerminalHost { farhelm, state_dir } => spawn_host::run(&farhelm, &state_dir),
    }
}

/// Publish the monitor's PID from inside its scope and stay alive until the
/// operation under test reaps it. A deadline backs up the test's cleanup guard
/// if the test dies before it can read the PID.
#[cfg(target_os = "linux")]
fn hold_conmon() -> anyhow::Result<()> {
    let ready = std::env::args_os()
        .skip_while(|arg| arg != "--fixture-ready")
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("conmon fixture requires --fixture-ready PATH"))?;
    std::fs::write(ready, std::process::id().to_string())?;
    // sleep-ok: finite fixture lifetime, with its PID already published to the test.
    std::thread::sleep(std::time::Duration::from_secs(120));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The host-spawning verb parses with both of its paths: the exact
    /// invocation the desktop smoke performs, pinned so that a rename fails
    /// here instead of leaving that script's decoy host unstarted.
    #[farhelm_testtrace::test]
    fn spawn_terminal_host_parses() {
        let cli = Cli::try_parse_from([
            "farhelm-fixtures",
            "spawn-terminal-host",
            "--farhelm",
            "/x/farhelm",
            "--state-dir",
            "/x/state",
        ])
        .unwrap();
        match cli.command {
            Cmd::SpawnTerminalHost { farhelm, state_dir } => {
                assert_eq!(farhelm, PathBuf::from("/x/farhelm"));
                assert_eq!(state_dir, PathBuf::from("/x/state"));
            }
            _ => panic!("expected spawn-terminal-host"),
        }
    }

    /// A supervisor that injects real-vendor hook flags past `--script`/
    /// `--record-home` must not turn the claude/codex-kind test fixtures
    /// into a clap usage error. This exercises a Claude-shaped tail
    /// (`--settings <json>`) immediately followed by a Codex-shaped one
    /// (`--dangerously-bypass-hook-trust -c a=b`) plus one more unknown
    /// flag pair (`--resume <id>`, purely a synthetic example of a tail
    /// the fixture has never heard of), and checks `extra` captures every
    /// one of those tokens untouched and in argv order — the exact
    /// property the `FAKE-AGENT ARGV:` marker relies on to let a test
    /// assert injection happened without the fixture parsing the injected
    /// flags itself.
    #[farhelm_testtrace::test]
    fn fake_agent_parses_with_injected_vendor_tail() {
        let cli = Cli::try_parse_from([
            "farhelm-fixtures",
            "fake-agent",
            "--script",
            "basic",
            "--settings",
            r#"{"x":1}"#,
            "--dangerously-bypass-hook-trust",
            "-c",
            "a=b",
            "--resume",
            "conv-1",
        ])
        .unwrap();
        let Cmd::FakeAgent { script, extra, .. } = cli.command else {
            panic!("expected Cmd::FakeAgent");
        };
        assert!(matches!(script, fake_agent::Script::Basic));
        assert_eq!(
            extra,
            vec![
                "--settings",
                r#"{"x":1}"#,
                "--dangerously-bypass-hook-trust",
                "-c",
                "a=b",
                "--resume",
                "conv-1",
            ]
        );
    }

    /// Companion to the tail-injection test above: `trailing_var_arg`
    /// only starts collecting once clap can no longer match a known flag,
    /// so this pins that `--script` and `--record-home` still bind to
    /// their own fields — rather than being swallowed into `extra` — when
    /// an injected tail follows them on the same command line.
    #[farhelm_testtrace::test]
    fn fake_agent_named_flags_still_parse_before_the_tail() {
        let cli = Cli::try_parse_from([
            "farhelm-fixtures",
            "fake-agent",
            "--script",
            "claude-record",
            "--record-home",
            "/tmp/fake-agent-home",
            "--settings",
            "{}",
        ])
        .unwrap();
        let Cmd::FakeAgent {
            script,
            record_home,
            extra,
            ..
        } = cli.command
        else {
            panic!("expected Cmd::FakeAgent");
        };
        assert!(matches!(script, fake_agent::Script::ClaudeRecord));
        assert_eq!(
            record_home,
            Some(std::path::PathBuf::from("/tmp/fake-agent-home"))
        );
        assert_eq!(extra, vec!["--settings", "{}"]);
    }

    /// Muse's real resume selector precedes its injected hooks table. Both
    /// must reach the fixture unchanged so it can consume the selector and
    /// execute Muse's actual callback rather than a Claude-shaped stand-in.
    #[farhelm_testtrace::test]
    fn muse_hook_fixture_preserves_resume_and_injected_hooks() {
        let hooks = r#"hooks={"SessionStart":[{"hooks":[{"type":"command","command":"farhelm internal hook --vendor muse","timeout":60}]}]}"#;
        let cli = Cli::try_parse_from([
            "muse",
            "fake-agent",
            "--script",
            "muse-hook-report",
            "--record-home",
            "/tmp/fixture-home",
            "resume",
            "019a0000-0000-7000-8000-000000000001",
            "-c",
            hooks,
        ])
        .expect("Muse fixture parses");
        let Cmd::FakeAgent { script, extra, .. } = cli.command else {
            panic!("fake agent command");
        };
        assert_eq!(script, fake_agent::Script::MuseHookReport);
        assert_eq!(
            extra,
            [
                "resume",
                "019a0000-0000-7000-8000-000000000001",
                "-c",
                hooks
            ]
        );
    }

    /// `--report-conversation` binds as a named flag ahead of an injected
    /// vendor tail, so the hook flags a Claude-kind launch appends after it
    /// are still captured as `extra` and the id is not swallowed.
    ///
    /// Why: the old browser specs' resumable sessions put the flag on the
    /// command line and their resume command, and a launch whose report
    /// silently never fired would leave Restart unavailable with no clue
    /// why.
    #[farhelm_testtrace::test]
    fn fake_agent_report_conversation_parses_before_the_tail() {
        let cli = Cli::try_parse_from([
            "farhelm-fixtures",
            "fake-agent",
            "--script",
            "basic",
            "--report-conversation",
            "conv-1",
            "--settings",
            "{}",
        ])
        .unwrap();
        let Cmd::FakeAgent {
            report_conversation,
            extra,
            ..
        } = cli.command
        else {
            panic!("expected Cmd::FakeAgent");
        };
        assert_eq!(report_conversation.as_deref(), Some("conv-1"));
        assert_eq!(extra, vec!["--settings", "{}"]);
    }
}
