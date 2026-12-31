//! Check that an installed CLI still accepts Farhelm's reasoning-effort choices and shows the requested value.
//! One selected non-low launch per harness also has to return a live reply.

use super::*;
use farhelm_proto::launcher::LaunchCatalogModel;

/// The startup check needs time for trust and the composer without spending most of a case's recorder budget.
const EFFORT_START_LIMIT: Duration = Duration::from_secs(50);

/// The active effort label may appear after an initial warning or composer redraw.
const EFFORT_DISPLAY_LIMIT: Duration = Duration::from_secs(12);

/// Select boundary efforts only when a current model accepts them. For a harness with no unusual boundary,
/// exercise its High setting so the category still covers a choice other than the base run's Low.
fn boundary_choices(
    catalog: &[LaunchCatalogModel],
    harness: LaunchHarness,
) -> Vec<(&str, LaunchEffort)> {
    use LaunchEffort::*;
    let pair = |effort| {
        catalog
            .iter()
            .filter(|model| {
                model.harness == harness && model.latest && model.efforts.contains(&effort)
            })
            .min_by_key(|model| {
                // Prefer inexpensive current families for the real turn, while letting the catalog own model IDs.
                !matches!(model.family.as_str(), "glm-flash" | "hydrogen" | "luna")
            })
            .map(|model| (model.id.as_str(), effort))
    };
    let mut choices: Vec<_> = [Off, Minimal, Xhigh, Max]
        .into_iter()
        .filter_map(pair)
        .collect();
    if choices.is_empty() {
        choices.extend(pair(High));
    }
    choices
}

/// Run each boundary in a new session. An unavailable login or provider prevents verifying the selection on
/// this host. A working CLI that shows another value still fails the case.
async fn execute(harness: LaunchHarness) -> DriftResult {
    use LaunchHarness::*;
    let profile = profile(harness).expect("an effort case must have a drift profile");
    let needs_openrouter = match harness {
        Goose | Pi | Omp => true,
        Claude | Codex | Antigravity | Muse | Cursor | OpenCode | GrokBuild | Grok | Bash | Zsh
        | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => false,
    };
    if needs_openrouter && std::env::var_os("OPENROUTER_API_KEY").is_none_or(|key| key.is_empty()) {
        return Err(DriftError::CouldNotRun(
            "OPENROUTER_API_KEY is missing".into(),
        ));
    }

    let catalog = farhelm_helm::launcher_catalog();
    let choices = boundary_choices(&catalog, harness);
    let turn_effort = choices
        .iter()
        .map(|&(_, effort)| effort)
        .find(|&effort| effort != LaunchEffort::Off)
        .ok_or_else(|| anyhow::anyhow!("no enabled boundary effort for {harness:?}"))?;
    let mut failures = Vec::new();
    let mut turned = false;
    for (model, effort) in choices {
        let label = format!("{model} {}", effort.as_cli_arg());
        let mut result =
            check_launch(&profile, harness, model, effort, effort == turn_effort).await;
        if turned {
            result = after_successful_turn(result);
        }
        turned |= result.is_ok() && effort == turn_effort;
        match result {
            Ok(()) => match effort_evidence(harness) {
                EffortEvidence::Displayed => println!("reasoning effort confirmed: {label}"),
                EffortEvidence::LaunchOnly { .. } => println!(
                    "reasoning effort launch accepted: {label}; {harness:?} exposes no effort value"
                ),
            },
            Err(DriftError::CouldNotRun(reason)) => {
                if failures.is_empty() {
                    return Err(DriftError::CouldNotRun(format!("{label}: {reason}")));
                }
                failures.push(format!("{label}: unavailable: {reason}"));
                break;
            }
            Err(DriftError::Failed(error)) => {
                eprintln!("reasoning effort {label}: {error:#}");
                failures.push(format!("{label}: {error}"));
            }
        }
    }
    if failures.is_empty() {
        return Ok(());
    }
    Err(anyhow::anyhow!("{}", failures.join("\n")).into())
}

/// Use Farhelm's compiled launch and read the active effort from that session alone.
async fn check_launch(
    profile: &Harness,
    harness: LaunchHarness,
    model: &str,
    effort: LaunchEffort,
    play_turn: bool,
) -> DriftResult {
    let selection = LaunchSelection {
        custom_agent: None,
        harness,
        model: Some(model.to_owned()),
        effort: Some(effort.into()),
        permissions: None,
        guarded_reviewer: None,
        permission_flags: None,
        wrapper_prefix: None,
        container: None,
        workspace_trust: profile.trust_at_launch.then_some(true),
    };
    with_drift_supervisor(profile, selection, None, async |env, launch| {
        let evidence = effort_evidence(harness);
        if let EffortEvidence::LaunchOnly { variable, .. } = evidence {
            let argv = launch.start_argv().map_err(anyhow::Error::msg)?;
            let assignment = format!("{variable}={}", effort.as_cli_arg());
            if !argv.starts_with(&["env".to_owned(), assignment]) {
                return Err(anyhow::anyhow!(
                    "{harness:?} launch omitted the requested effort environment assignment"
                )
                .into());
            }
        }
        env.with_session(launch, farhelm_helm::CreateExtras::default(), async |id| {
            let mut terminal =
                Terminal::attach_with_width(env.sup, env.client, id, false, effort_cols(harness))
                    .await?;
            tokio::time::timeout(
                EFFORT_START_LIMIT,
                terminal.ready(profile, TrustPolicy::AutoAnswer, false),
            )
            .await
            .map_err(|_| anyhow::anyhow!("composer did not open\n{}", terminal.diagnostics()))??;

            let deadline = tokio::time::Instant::now() + EFFORT_DISPLAY_LIMIT;
            let (observed, launch_ready) = loop {
                let screen = terminal.host.screen_tail(SCREEN_BYTES).to_ascii_lowercase();
                terminal.check(&screen, false).await?;
                let shown = displayed_effort(harness, model, &screen);
                let launch_ready = match evidence {
                    EffortEvidence::Displayed => false,
                    EffortEvidence::LaunchOnly { ready, .. } => ready(&screen),
                };
                if launch_ready || shown == Some(effort) || tokio::time::Instant::now() >= deadline
                {
                    break (shown, launch_ready);
                }
                pace().await;
            };
            if matches!(evidence, EffortEvidence::LaunchOnly { .. }) && !launch_ready {
                return Err(anyhow::anyhow!(
                    "{harness:?} did not open its composer\n{}",
                    terminal.diagnostics()
                )
                .into());
            }
            let observed = if play_turn {
                let witness = profile
                    .hook_witness
                    .expect("every effort case reports conversations");
                live_reply(&mut terminal, &env, id, witness).await?;
                println!(
                    "live turn completed with launch request for {}",
                    effort.as_cli_arg()
                );
                let screen = terminal.host.screen_tail(SCREEN_BYTES).to_ascii_lowercase();
                if let Some(notice) = model_fallback_notice(harness, model)
                    && screen.contains(notice)
                {
                    println!("{harness:?} reported a vendor model fallback during the turn");
                }
                // A visible change during the turn takes precedence over the earlier startup reading.
                displayed_effort(harness, model, &screen).or(observed)
            } else {
                observed
            };
            if !launch_ready && observed != Some(effort) {
                return Err(anyhow::anyhow!(
                    "active effort was {:?}, expected {}\n{}",
                    observed.map(LaunchEffort::as_cli_arg),
                    effort.as_cli_arg(),
                    terminal.diagnostics()
                )
                .into());
            }
            Ok(())
        })
        .await
    })
    .await
}

/// What a case can see of the effort a harness applied.
#[derive(Clone, Copy)]
enum EffortEvidence {
    /// The active effort is shown in the CLI's own status, which the case reads.
    Displayed,
    /// Nothing on screen shows the effort. The case checks that the launch passes it through `variable` and that
    /// the CLI reaches its input prompt, which `ready` recognizes; the provider's effective effort stays unverified.
    LaunchOnly {
        variable: &'static str,
        ready: fn(&str) -> bool,
    },
}

/// Each harness states how its effort can be confirmed, so a new one cannot inherit a check by default.
#[warn(clippy::wildcard_enum_match_arm)]
fn effort_evidence(harness: LaunchHarness) -> EffortEvidence {
    use LaunchHarness::*;
    match harness {
        // Goose prints its banner before starting the line editor. Wait for the editor's own prompt.
        Goose => EffortEvidence::LaunchOnly {
            variable: "GOOSE_THINKING_EFFORT",
            ready: |screen| screen.lines().any(|line| line.trim() == ">"),
        },
        Claude | Codex | Antigravity | Muse | Pi | Omp | Cursor | OpenCode | GrokBuild | Grok
        | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => {
            EffortEvidence::Displayed
        }
    }
}

/// The terminal width an effort case attaches at. Muse can open a warning beside its footer, so it gets enough
/// room to keep the full model and effort label visible.
#[warn(clippy::wildcard_enum_match_arm)]
fn effort_cols(harness: LaunchHarness) -> u16 {
    use LaunchHarness::*;
    match harness {
        Muse => 180,
        Claude | Codex | Antigravity | Goose | Pi | Omp | Cursor | OpenCode | GrokBuild | Grok
        | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => COLS,
    }
}

/// Screen text by which a CLI says it moved the turn to another model, worth noting next to the effort it kept.
/// A notice naming only Opus can't establish a fallback if the launch already requested Opus.
#[warn(clippy::wildcard_enum_match_arm)]
fn model_fallback_notice(harness: LaunchHarness, model: &str) -> Option<&'static str> {
    use LaunchHarness::*;
    match harness {
        Claude => (!model.starts_with("claude-opus-")).then_some("switched to opus"),
        Codex | Antigravity | Muse | Goose | Pi | Omp | Cursor | OpenCode | GrokBuild | Grok
        | Bash | Zsh | Custom | AntigravityAcp | ClaudeDirect | CodexDirect => None,
    }
}

/// A nonce in the reply distinguishes the model's answer from startup text and the echoed user prompt.
async fn live_reply(
    terminal: &mut Terminal<'_>,
    env: &DriftEnv<'_>,
    id: &str,
    hook_witness: HookWitness,
) -> DriftResult {
    let label = uuid::Uuid::new_v4().simple().to_string()[..8].to_ascii_uppercase();
    let reply = format!("EFFORT-{label}");
    // Keep the prompt below the terminal width so the echo cannot wrap its embedded label onto its own line.
    // The reply witness only accepts the label at the start of a line.
    let prompt = format!("Reply with {reply} on its own line. No tools.");
    let expected = TurnExpectation {
        reply: &reply,
        acked_before: 0,
        original_argv: None,
        hook_witness,
    };
    if expected.saw_reply(&terminal.host.screen_tail(SCREEN_BYTES)) {
        return Err(anyhow::anyhow!("reply witness was already present before the prompt").into());
    }
    terminal.type_text(&prompt, false).await?;
    terminal
        .client
        .send_keys(terminal.channel, b"\r".to_vec())
        .await;
    let hook_log = env.state.join("hook-log").join(format!("{id}.log"));
    wait_for_turn(terminal, env.sup, id, &hook_log, &expected).await?;
    Ok(())
}

/// Inspect the active status field. A requested value appearing elsewhere on screen, such as in a warning,
/// effort selector or routed model's readout, cannot establish that the CLI chose it.
fn displayed_effort(harness: LaunchHarness, model: &str, screen: &str) -> Option<LaunchEffort> {
    use LaunchHarness::*;
    // A current footer comes below a startup readout which may still be visible in the same screen.
    screen.lines().rev().map(str::trim).find_map(|line| {
        let raw = match harness {
            Claude => {
                if let Some((status, gauge)) = line.split_once(" [")
                    && gauge.starts_with(['░', '█'])
                {
                    status.split_once(" effort:")?.1
                } else {
                    let (heading, _) = line.split_once(" effort · ")?;
                    if !heading.starts_with(['▝', '▜', '█']) {
                        return None;
                    }
                    heading.rsplit_once(" with ")?.1
                }
            }
            Codex => {
                if let Some((status, _)) = line.split_once(" · context ") {
                    status.split(" · ").next()?.split_whitespace().last()?
                } else {
                    line.trim_start_matches(['│', '║', ' '])
                        .strip_prefix("model:")?
                        .split_once("/model to change")?
                        .0
                        .split_whitespace()
                        .last()?
                }
            }
            Antigravity => line.strip_prefix("? for shortcuts")?.split_once(" · ")?.1,
            Muse => line
                .strip_prefix(model)?
                .strip_prefix(" · ")?
                .split(" · ")
                .next()?
                .split("  ")
                .next()?,
            Pi => {
                let (usage, selection) = line.split_once("  ")?;
                if !usage.contains("%/") && !usage.contains("?/") {
                    return None;
                }
                selection
                    .split(" → ")
                    .next()?
                    .split_once(" • ")?
                    .1
                    .trim_start_matches("thinking ")
            }
            Omp => line
                .strip_prefix('')?
                .split('')
                .nth(1)?
                .split(" · ")
                .nth(1)?
                // OMP's ANSI renderer can place a theme glyph before the level word.
                .split_whitespace()
                .last()?,
            Goose | Cursor | OpenCode | GrokBuild | Grok | Bash | Zsh | Custom | AntigravityAcp
            | ClaudeDirect | CodexDirect => {
                return None;
            }
        };
        LaunchEffort::ALL
            .into_iter()
            .find(|level| level.as_cli_arg() == raw.trim())
    })
}

drift_cases! {
    execute;
    drift_antigravity => Antigravity,
    drift_claude => Claude,
    drift_codex => Codex,
    drift_goose => Goose,
    drift_muse => Muse,
    drift_omp => Omp,
    drift_pi => Pi,
}

/// Keep registration and boundary selection tied to the latest catalog, including model-specific effort limits.
#[farhelm_testtrace::test]
fn effort_cases_cover_every_builtin_with_catalog_efforts() {
    let catalog = farhelm_helm::launcher_catalog();
    for &harness in LaunchHarness::BUILT_INS {
        if !drifts_in_a_terminal(harness) {
            assert!(!HARNESSES.contains(&harness), "{harness:?}");
            continue;
        }
        assert_eq!(
            HARNESSES.iter().filter(|&&case| case == harness).count(),
            usize::from(harness.offers_effort())
        );
        let expected: Vec<_> = [
            LaunchEffort::Off,
            LaunchEffort::Minimal,
            LaunchEffort::Xhigh,
            LaunchEffort::Max,
        ]
        .into_iter()
        .filter(|effort| {
            catalog.iter().any(|model| {
                model.harness == harness && model.latest && model.efforts.contains(effort)
            })
        })
        .collect();
        let choices = boundary_choices(&catalog, harness);
        if harness.offers_effort() && expected.is_empty() {
            assert_eq!(
                choices.iter().map(|choice| choice.1).collect::<Vec<_>>(),
                [LaunchEffort::High]
            );
        } else {
            assert_eq!(
                choices.iter().map(|choice| choice.1).collect::<Vec<_>>(),
                expected
            );
        }
        for (id, effort) in choices {
            assert!(catalog.iter().any(|model| model.id == id
                && model.harness == harness
                && model.latest
                && model.efforts.contains(&effort)));
        }
    }
}

/// Reordering the catalog can change which Claude model gets the live turn. A switch to Opus
/// is evidence of a fallback from Fable, but ambiguous on an Opus launch.
#[farhelm_testtrace::test]
fn claude_fallback_depends_on_the_requested_model() {
    assert_eq!(
        model_fallback_notice(LaunchHarness::Claude, "claude-fable-5-2"),
        Some("switched to opus")
    );
    assert_eq!(
        model_fallback_notice(LaunchHarness::Claude, "claude-opus-5-6"),
        None
    );
}

/// Keep similarly named levels and routed levels from being mistaken for the active selection.
#[farhelm_testtrace::test]
fn effort_witness_comes_from_the_active_status_field() {
    use LaunchHarness::{Antigravity, Claude, Codex, Muse, Omp, Pi};
    assert_eq!(
        displayed_effort(
            Antigravity,
            "gemini-4-hydrogen",
            "? for shortcuts     gemini 4 hydrogen · xhigh"
        ),
        Some(LaunchEffort::Xhigh)
    );
    assert_eq!(
        displayed_effort(Antigravity, "gemini-4-hydrogen", "Choose xhigh to continue"),
        None
    );
    assert_eq!(
        displayed_effort(
            Pi,
            "z-ai/glm-5.3-flash",
            "0%/262k  (openrouter) z-ai/glm-5.3-flash • thinking off → routed • high"
        ),
        Some(LaunchEffort::Off)
    );
    assert_eq!(
        displayed_effort(
            Claude,
            "claude-fable-5",
            "▝▜██████▀  fable 5 with max effort · api usage billing"
        ),
        Some(LaunchEffort::Max)
    );
    assert_eq!(
        displayed_effort(
            Claude,
            "claude-fable-5",
            "warning: unsupported effort: xhigh"
        ),
        None
    );
    assert_eq!(
        displayed_effort(
            Codex,
            "gpt-6-luna",
            "│ model: gpt-6-luna high /model to change │\ngpt-6-luna low · context 0% used"
        ),
        Some(LaunchEffort::Low)
    );
    assert_eq!(
        displayed_effort(
            Muse,
            "muse-ember-1.1",
            "muse-ember-1.1 · xhigh · workspace · auto-review"
        ),
        Some(LaunchEffort::Xhigh)
    );
    assert_eq!(
        displayed_effort(
            Omp,
            "z-ai/glm-5.3-flash",
            " 󰵗  󰪡 glm-5.3-flash (openrouter) · ◉ xhigh  workspace "
        ),
        Some(LaunchEffort::Xhigh)
    );
}
