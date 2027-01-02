//! Commands declare the agent they run and supply their own resume text. Farhelm must fill the placeholders
//! on both launches, and the agent must pick up the same conversation through the selector in that text.

use super::*;
use anyhow::{Context as _, ensure};
use farhelm_proto::{CommandLaunch, LaunchPermission, SessionLaunch};

/// Run in a fresh directory whose name would break an unquoted substitution. Start and Restart have separate
/// marker files so the start command cannot supply evidence for the resume command. OMP has to lead with
/// its own program and proves integration by reporting through the extension on both launches.
async fn execute(kind: LaunchHarness) -> DriftResult {
    let profile = profile(kind).expect("a declared command needs a terminal profile");
    with_drift_fixture(
        profile.binary,
        kind,
        None,
        SupervisorSeams::default(),
        async |env| {
            let work = env.work.join("agent's workspace");
            std::fs::create_dir(&work).context("creating the command workspace")?;
            let env = env.in_work(&work);
            let launch = declared_launch(
                kind,
                &profile,
                env.state,
                env.mirror("GROK_HOME"),
                env.mirror("HOME"),
            )?;
            let trust = trust_policy(kind);
            env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
                check_tracked_restart(&env, &profile, id, trust, async |term, resumed| {
                    check_expansion(kind, env.work, resumed)?;
                    if let TrustPolicy::FailOnPrompt { .. } = trust {
                        workspace_trust::check_startup_through_composer(term, kind, resumed)
                            .await?;
                        // A workspace can be trusted by an ancestor setting. Also verify the override reached Codex.
                        let path = std::fs::canonicalize(env.work)
                            .context("resolving the Codex workspace")?;
                        let key =
                            serde_json::to_string(&path).context("encoding the Codex workspace")?;
                        let setting = format!("projects={{{key}={{trust_level=\"trusted\"}}}}");
                        check_child_words(term, "cmdline", &["-c", &setting])?;
                        check_child_words(term, "cmdline", &["--no-daemon"])?;
                    }
                    Ok(())
                })
                .await
            })
            .await
        },
    )
    .await
}

/// Only Codex gets a trust marker. Answering its question would hide a broken expansion.
#[warn(clippy::wildcard_enum_match_arm)]
fn trust_policy(kind: LaunchHarness) -> TrustPolicy<'static> {
    use LaunchHarness::*;
    match kind {
        Codex => TrustPolicy::FailOnPrompt {
            composer: workspace_trust::composer_cues(kind),
            extra_prompt: workspace_trust::extra_trust_prompt(kind),
        },
        Claude | Antigravity | GrokBuild | Muse | Goose | Omp | Pi => TrustPolicy::AutoAnswer,
        AntigravityAcp | ClaudeDirect | CodexDirect | Cursor | Grok | OpenCode | Custom | Bash
        | Zsh => {
            unreachable!("no tracked terminal")
        }
    }
}

/// Build the two Bash commands as a user would, including the vendor's own selector. The launcher's compiler
/// never sees them. Pin both persistent-hook agents to the supervisor's mirrors after login shell startup.
#[warn(clippy::wildcard_enum_match_arm)]
fn declared_launch(
    kind: LaunchHarness,
    profile: &Harness,
    state: &Path,
    grok_home: Option<&Path>,
    home: Option<&Path>,
) -> anyhow::Result<SessionLaunch> {
    use LaunchHarness::*;
    let mut parts = update_override_prefix(profile.update_override, state)?.unwrap_or_default();
    let mut redirect = |name: &str, path: Option<&Path>| -> anyhow::Result<()> {
        let path = path.with_context(|| format!("no private {name}"))?;
        let path = path
            .to_str()
            .with_context(|| format!("non-UTF-8 {name} path {}", path.display()))?;
        if parts.is_empty() {
            parts.push("env".into());
        }
        parts.push(shell_words::quote(&format!("{name}={path}")).into_owned());
        Ok(())
    };
    // Keep the effort flags literal like a saved command. Only the model follows the suite's provider choices.
    let (program, selector) = match kind {
        Claude => ("claude --effort low", "--resume"),
        Codex => ("codex -c {codex:trusted-cwd}", "resume"),
        Muse => ("muse --trust-workspace", "resume"),
        Antigravity => {
            redirect("HOME", home)?;
            ("agy --effort low", "--conversation")
        }
        GrokBuild => {
            redirect("GROK_HOME", grok_home)?;
            ("grok", "--resume")
        }
        Goose => ("env GOOSE_MODE=auto goose session", "--resume --session-id"),
        Pi => ("pi --thinking low", "--session"),
        Omp => ("omp --thinking low", "--resume"),
        AntigravityAcp | ClaudeDirect | CodexDirect | Cursor | Grok | OpenCode | Custom | Bash
        | Zsh => {
            anyhow::bail!("no tracked terminal for {kind:?}")
        }
    };
    parts.push(program.into());
    if let Some(model) = profile.model {
        let flag = match kind {
            Codex => "-m",
            Claude | Antigravity | Muse => "--model",
            Pi | Omp | Goose => "--provider openrouter --model",
            GrokBuild | AntigravityAcp | ClaudeDirect | CodexDirect | Cursor | Grok | OpenCode
            | Custom | Bash | Zsh => {
                unreachable!("no drift model")
            }
        };
        parts.extend([flag.into(), shell_words::quote(model).into_owned()]);
    }
    parts.extend(kind.guarded_flags().iter().map(|word| word.to_string()));
    let base = parts.join(" ");
    let command = |resumed: bool, invocation: &str| {
        if let Marker::None = marker(kind, resumed) {
            // A leading marker statement would put set in the program slot we need for omp (R-YPM4B).
            return format!("{invocation} {{farhelm_args}}");
        }
        // Count the integration arguments without writing their contents to the workspace. Quoted "$@"
        // passes exactly those arguments through to the agent, including the zero-argument case.
        let phase = if resumed { "resume" } else { "start" };
        format!(
            r##"set -- {{farhelm_args}} && printf '%s\n' "$#" {{cwd}} > .{phase} && exec {invocation} "$@""##
        )
    };
    let launch = SessionLaunch::Command(CommandLaunch {
        command: command(false, &base),
        resume: Some(command(
            true,
            &format!("{base} {selector} {{conversation}}"),
        )),
        yolo: kind.omitted_permission() == Some(LaunchPermission::Yolo),
        custom_agent: None,
        agent: Some(kind),
    });
    launch.validate_new().map_err(anyhow::Error::msg)?;
    Ok(launch)
}

/// What the shell can record about the argument count before launching the agent.
enum Marker {
    None,
    Empty,
    NonEmpty,
}

/// Expect zero arguments for Antigravity, whose hooks are in a file, and on Goose resume (R-Y307A). Grok's hooks are
/// in a file too, but it gets `--no-leader`, without which Farhelm ignores its reports and Restart never appears. The
/// command here never names that option: the shell takes it from `{farhelm_args}` and forwards it to Grok as `"$@"`, so
/// the case fails if Farhelm stops supplying it. A literal marker passed through would count as one. For the other agents the hook report proves the arguments actually work, including OMP's extension where
/// there is no marker file.
#[warn(clippy::wildcard_enum_match_arm)]
fn marker(kind: LaunchHarness, resumed: bool) -> Marker {
    use LaunchHarness::*;
    match kind {
        Antigravity => Marker::Empty,
        Goose if resumed => Marker::Empty,
        Claude | Codex | GrokBuild | Muse | Pi | Goose => Marker::NonEmpty,
        Omp => Marker::None,
        AntigravityAcp | ClaudeDirect | CodexDirect | Cursor | Grok | OpenCode | Custom | Bash
        | Zsh => {
            unreachable!("no tracked terminal")
        }
    }
}

/// The shell writes before exec. By the time the composer appears, a missing or partial marker is a failure.
/// Compare the entire path including whitespace. printf repeats its format if Bash split the path into words.
fn check_expansion(kind: LaunchHarness, work: &Path, resumed: bool) -> anyhow::Result<()> {
    let empty = match marker(kind, resumed) {
        Marker::None => return Ok(()),
        Marker::Empty => true,
        Marker::NonEmpty => false,
    };
    let phase = if resumed { "resume" } else { "start" };
    let marker = std::fs::read_to_string(work.join(format!(".{phase}")))
        .with_context(|| format!("reading the {phase} command marker"))?;
    let (count, cwd) = marker.split_once('\n').context("missing argument count")?;
    let count = count
        .parse::<usize>()
        .with_context(|| format!("invalid count in the {phase} marker"))?;
    ensure!(
        (count == 0) == empty,
        "{phase} received {count} integration arguments (expected empty: {empty})"
    );
    ensure!(
        cwd.strip_suffix('\n') == Some(work.to_str().context("workspace is not UTF-8")?),
        "{phase} got the wrong workspace: {cwd:?}"
    );
    Ok(())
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

/// Every offered terminal agent with Restart must have both commands. The agent list comes from production
/// capabilities so dropping a drift profile cannot silently drop the live case too.
#[farhelm_testtrace::test]
fn commands_cover_exactly_the_tracked_terminal_agents() {
    for &kind in LaunchHarness::ALL {
        let tracked = LaunchHarness::BUILT_INS.contains(&kind)
            && drifts_in_a_terminal(kind)
            && kind.agent_kind().restart_readiness().is_some();
        assert_eq!(HARNESSES.contains(&kind), tracked, "{kind:?}");
    }
}

/// Exercise the actual overlays and both literal command projections without opening the user's configuration.
/// Shell punctuation in a mirror path must survive as one assignment even when Restart runs the command.
#[farhelm_testtrace::test]
#[warn(clippy::wildcard_enum_match_arm)]
fn commands_validate_and_keep_their_launch_constraints() {
    use LaunchHarness::*;
    let state = farhelm_teststate::tempdir().unwrap();
    let mirror = state.path().join("vendor's home");
    for &kind in HARNESSES {
        let profile = profile(kind).unwrap();
        let launch =
            declared_launch(kind, &profile, state.path(), Some(&mirror), Some(&mirror)).unwrap();
        assert_eq!(launch.agent_type(), Some(kind));
        assert!(profile.hook_witness.is_some());
        for (resumed, argv) in [
            (false, launch.start_argv().unwrap()),
            (true, launch.resume_argv().unwrap().unwrap()),
        ] {
            assert_eq!(argv.iter().any(|word| word == "{conversation}"), resumed);
            assert!(argv.iter().any(|word| word == "{farhelm_args}"));
            if !matches!(marker(kind, resumed), Marker::None) {
                assert!(argv.iter().any(|word| word == "{cwd}"));
                let marker = if resumed { ".resume" } else { ".start" };
                assert!(argv.iter().any(|word| word == marker));
            }
            match kind {
                Omp => {
                    let index = farhelm_proto::yolo::effective_program_index(&argv).unwrap();
                    assert_eq!(argv[index], "omp");
                    assert!(argv[1].starts_with("PI_CONFIG_FILES="));
                }
                GrokBuild => {
                    let assignment = format!("GROK_HOME={}", mirror.display());
                    assert!(argv.windows(3).any(|w| w == ["env", &assignment, "grok"]));
                    // Supplying it here would hide whether Farhelm does.
                    assert!(!argv.iter().any(|word| word == "--no-leader"));
                }
                Antigravity => {
                    assert!(argv.contains(&format!("HOME={}", mirror.display())));
                    assert!(
                        !argv
                            .iter()
                            .any(|word| word.contains("{antigravity:trusted-cwd}"))
                    );
                }
                Codex => {
                    assert!(!argv.iter().any(|word| word.contains("CODEX_HOME")));
                    assert!(argv.windows(2).any(|w| w == ["-c", "{codex:trusted-cwd}"]));
                }
                Goose => assert!(
                    argv.windows(4)
                        .any(|w| w == ["env", "GOOSE_MODE=auto", "goose", "session"])
                ),
                Claude | Muse | Pi => {}
                AntigravityAcp | ClaudeDirect | CodexDirect | Cursor | Grok | OpenCode | Custom
                | Bash | Zsh => {
                    unreachable!("no tracked terminal")
                }
            }
        }
    }
}

/// Admission must reject a direct agent or an unusable placeholder before any live launch. A quoted marker
/// still looks like a complete argument after splitting, but Bash would interpret the replacement inside quotes.
#[farhelm_testtrace::test]
fn declared_commands_refuse_unsupported_agents_and_bad_placeholders() {
    let state = farhelm_teststate::tempdir().unwrap();
    let kind = LaunchHarness::Codex;
    let SessionLaunch::Command(valid) =
        declared_launch(kind, &profile(kind).unwrap(), state.path(), None, None).unwrap()
    else {
        panic!("expected a declared command");
    };
    let resume = valid.resume.as_deref().unwrap();
    for (reason, invalid) in [
        (
            "Antigravity (Farhelm) cannot be declared",
            CommandLaunch {
                command: "agy acp {farhelm_args}".into(),
                resume: None,
                agent: Some(LaunchHarness::AntigravityAcp),
                ..valid.clone()
            },
        ),
        (
            "unquoted as its own word",
            CommandLaunch {
                command: valid.command.replace("{cwd}", "'{cwd}'"),
                ..valid.clone()
            },
        ),
        (
            "must contain {farhelm_args}",
            CommandLaunch {
                command: valid.command.replace("{farhelm_args}", ""),
                ..valid.clone()
            },
        ),
        (
            "resume command must contain {conversation}",
            CommandLaunch {
                resume: Some(resume.replace("{conversation}", "")),
                ..valid.clone()
            },
        ),
        (
            "resume command must contain {farhelm_args}",
            CommandLaunch {
                resume: Some(resume.replace("{farhelm_args}", "")),
                ..valid.clone()
            },
        ),
    ] {
        let error = SessionLaunch::Command(invalid).validate_new().unwrap_err();
        assert!(error.contains(reason), "expected {reason:?}, got {error:?}");
    }
}
