//! Require explicit confirmation before a YOLO launch unless the host permits those
//! launches without asking.
//!
//! Every host asks before YOLO launches until the user turns off that confirmation
//! (`HostRow::yolo_without_asking`, the host settings dialog). Starting an agent that bypasses
//! its safety checks on the wrong machine by accident is the failure this exists to
//! stop, so the check lives here, on every create path the helm has (a new session, a fresh
//! checkout, replace, and an agent's create, clone and replace) and on restart-with, rather than in
//! any one client: no client can skip it. A plain restart or resume relaunches a choice the
//! user already made and is not checked.
//!
//! A refused launch is never dispatched. The desktop app answers the refusal
//! with its YOLO question and retries the same request with the override
//! set. An agent has no override: its launches go through [`check_agent_wrapper`]
//! instead, which refuses outright what [`check`] would ask about, and more
//! (R-HB607, R-8C1PK).

use crate::AppState;
use crate::store::HostId;

/// A YOLO launch refused because its host asks before YOLO launches and the request did
/// not carry the override.
///
/// A distinct type so the HTTP layer can recognize it (and only it) and mark
/// the response with the confirmation header the desktop app acts on; the
/// message is what the command line and agents show.
#[derive(Debug, thiserror::Error)]
#[error(
    "{host_name} asks before YOLO launches. Nothing was started. Confirm the YOLO launch \
     in the GUI, or turn on \"Start YOLO sessions \
     without asking\" in the host's settings"
)]
pub(crate) struct YoloNeedsConfirmation {
    pub(crate) host_name: String,
}

/// Whether admission must treat a launch as YOLO, as the launch itself says
/// ([`farhelm_proto::SessionLaunch::yolo`]): an agent launch by its
/// stored permission, a command launch by the user's assertion. Farhelm
/// never reads a command line to second-guess either (R-Z3TQ4). A legacy
/// launch carries no verdict and is never created anew, so it reads as not
/// YOLO here; nothing that can reach this check holds one.
pub(crate) fn create_is_yolo(launch: &farhelm_proto::SessionLaunch) -> bool {
    launch.yolo() == Some(true)
}

/// Refuse a YOLO launch on `host` unless the host allows YOLO without asking or the request
/// carries the override. Reads the host's setting from the store at the moment of the
/// decision, so a change in the settings dialog applies to the very next launch. A YOLO
/// launch to a host with no registry row is refused with the helm's unknown-host error
/// rather than allowed.
pub(crate) async fn check(
    state: &AppState,
    host: HostId,
    is_yolo: bool,
    confirm_yolo: bool,
) -> anyhow::Result<()> {
    if !is_yolo || confirm_yolo {
        return Ok(());
    }
    let row = state
        .store
        .list_hosts()
        .await?
        .into_iter()
        .find(|row| row.id == host);
    match row {
        Some(row) if row.yolo_without_asking => Ok(()),
        Some(row) => Err(anyhow::Error::new(YoloNeedsConfirmation {
            host_name: row.display_name(),
        })),
        // A host the registry no longer has is refused here, with the same
        // not-found error routing gives an unknown host
        // (`sessions::no_such_host`). Routing does not
        // cover it: create and restart-with take the host's connection
        // before this check, and host removal deletes the row before it
        // stops the connection, so a launch in that window would otherwise be
        // dispatched over the still-open connection unasked. (The wider race
        // of any create landing on a host being removed is accepted; this
        // only keeps the YOLO check from failing open.)
        None => Err(crate::sessions::no_such_host(host)),
    }
}

/// An exact, non-YOLO agent launch may still need one user's Allow when the
/// agent supplied its wrapper. This verdict is about this request, never a
/// durable property of the launch or a host setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AgentVerdict {
    Vouched,
    ApprovalRequired,
}

/// Test the ordinary recomposition rule without an agent-supplied wrapper.
#[cfg(test)]
pub(crate) async fn check_agent(
    state: &AppState,
    host: HostId,
    launch: &farhelm_proto::SessionLaunch,
) -> anyhow::Result<AgentVerdict> {
    check_agent_wrapper(state, host, launch, false, false).await
}

/// Refuse a launch the host's YOLO rule cannot vouch for, or require a direct
/// Allow when only its agent-supplied wrapper lacks approval.
///
/// A copied launch comes from the source supervisor, which could pair safe
/// choices with a different command. Recomposition must match both stored
/// command lines exactly before wrapper provenance matters. YOLO, legacy and
/// command launches stay refused on a host that asks first, even with an
/// approval; that decision is made before the card, then repeated after the
/// wait and at dispatch because the host setting can change in between.
/// Whether this is a replacement changes the remedy only. Advising an
/// ordinary create there could put two agents in the same checkout.
pub(crate) async fn check_agent_wrapper(
    state: &AppState,
    host: HostId,
    launch: &farhelm_proto::SessionLaunch,
    agent_wrapper_supplied: bool,
    replacing: bool,
) -> anyhow::Result<AgentVerdict> {
    let vouched = match launch {
        farhelm_proto::SessionLaunch::Agent { selection, .. } => {
            launch.yolo() == Some(false)
                && crate::launches::recompose(selection.clone()).as_ref() == Ok(launch)
        }
        farhelm_proto::SessionLaunch::Command(_) | farhelm_proto::SessionLaunch::Legacy { .. } => {
            false
        }
    };
    let wrapper_needs_approval = vouched
        && agent_wrapper_supplied
        && launch
            .agent_selection()
            .is_some_and(|selection| selection.wrapper_prefix.is_some());
    if vouched && !wrapper_needs_approval {
        return Ok(AgentVerdict::Vouched);
    }
    let row = state
        .store
        .list_hosts()
        .await?
        .into_iter()
        .find(|row| row.id == host);
    match row {
        Some(row) if row.yolo_without_asking => Ok(AgentVerdict::Vouched),
        Some(_) if wrapper_needs_approval => Ok(AgentVerdict::ApprovalRequired),
        Some(row) => Err(anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::Unauthorized,
            agent_refusal(launch, &row.display_name(), replacing),
        ))),
        None => Err(crate::sessions::no_such_host(host)),
    }
}

/// Explain a refusal already decided by [`check_agent_wrapper`]. For a non-YOLO
/// selection we know recomposition failed, but an older composition and a
/// forged command look alike. Never quote the source supervisor's commands.
///
/// Put the variable-length host name last so the CLI's error cap can't cut
/// off the remedy.
fn agent_refusal(launch: &farhelm_proto::SessionLaunch, host: &str, replacing: bool) -> String {
    use farhelm_proto::SessionLaunch;

    if replacing {
        let reason = match launch {
            SessionLaunch::Agent { .. } if launch.yolo() == Some(false) => {
                return format!(
                    "Nothing was started. The old session is unchanged. This host asks before YOLO \
                     launches. Farhelm cannot verify the saved command. Repeat farhelm agent replace \
                     with the same --agent, --permissions and other choices as launch flags. Ask the \
                     user if you don't know those choices. Host: {host}."
                );
            }
            SessionLaunch::Agent { selection, .. } => permission_advice(selection, true),
            SessionLaunch::Command(_) => {
                "Agents cannot start command launches here, even with --no-yolo.".into()
            }
            // mode_from_source normally catches this before the guard.
            SessionLaunch::Legacy { .. } => {
                return format!(
                    "Nothing was started. The old session is unchanged. This session has no saved launch choices. \
                     Ask the user which launch flags to give farhelm agent replace. Host: {host}."
                );
            }
        };
        return format!(
            "Nothing was started. The old session is unchanged. This host asks before YOLO launches. \
             {reason} Ask the user to choose whether to turn on the host-wide setting \
             \"Start YOLO sessions without asking\" or accept a non-YOLO launch. For that launch use \
             farhelm agent replace with --agent and --permissions. Never choose weaker permissions \
             yourself. Host: {host}."
        );
    }

    let advice = match launch {
        SessionLaunch::Command(_) => {
            "Agents cannot start command launches here, even with --no-yolo. \
             If a built-in agent fits, use farhelm agent create with --agent and a non-YOLO mode \
             instead of a command."
                .to_owned()
        }
        SessionLaunch::Legacy { .. } => {
            // Clone and inherited spawn also refuse legacy sources independently of this guard.
            return format!(
                "Nothing was started. This session has no saved launch choices, so Farhelm \
                 cannot verify its command. Use Clone in \
                 the app or start fresh with farhelm agent create. This host asks before YOLO \
                 launches. Both farhelm agent clone and farhelm spawn --inherit-agent fail \
                 even if the user turns on \"Start YOLO sessions without asking\" for {host}."
            );
        }
        SessionLaunch::Agent { .. } if launch.yolo() == Some(false) => {
            "Farhelm cannot verify the start or resume command against the saved choices. \
             Start fresh with farhelm agent create using the same supported choices, or use \
             Clone in the app. Both farhelm agent clone and farhelm spawn --inherit-agent \
             copy the saved command."
                .to_owned()
        }
        SessionLaunch::Agent { selection, .. } => permission_advice(selection, false),
    };
    format!(
        "Nothing was started. {advice} This host asks before YOLO launches. To allow agents to \
         start this launch unchanged, the user must turn on the host-wide setting \
         \"Start YOLO sessions without asking\" for {host}."
    )
}

/// The guard sees the resolved mode. An explicit choice, a template, a
/// default and an inherited launch can all have the same value. Explain
/// how to change it without attributing it to any one of those sources.
fn permission_advice(selection: &farhelm_proto::LaunchSelection, replacing: bool) -> String {
    use farhelm_proto::LaunchPermission;

    let harness = selection.harness;
    let name = if harness.uses_custom_catalog() {
        "This custom agent"
    } else {
        harness.display_name()
    };
    let refusal = harness.unoffered_reason().or_else(|| {
        if harness.offers_non_yolo_mode() {
            None
        } else if harness.offers_only_yolo() {
            Some(format!("{name} only supports YOLO in Farhelm"))
        } else {
            Some(format!("{name} has no non-YOLO mode for new launches"))
        }
    });
    if let Some(reason) = refusal {
        if replacing {
            return format!("{reason}. A non-YOLO launch would require a different agent.");
        }
        return format!(
            "{reason}. If a different agent fits, use \
             farhelm agent create with an agent that offers a non-YOLO mode."
        );
    }
    let reason = match selection.permissions {
        None => "This launch has no saved permission mode, so Farhelm treats it as YOLO.",
        Some(mode) if !harness.offers_permission(mode) => {
            "The saved permission mode is unsupported, so Farhelm treats this launch as YOLO."
        }
        Some(LaunchPermission::Custom) => "Custom permission flags count as YOLO.",
        Some(_) if replacing => "This launch uses YOLO.",
        Some(_) if harness.omitted_permission() == Some(LaunchPermission::Yolo) => {
            "This launch uses YOLO, the default for this agent. Replace --permissions yolo if set."
        }
        Some(_) => "This launch uses YOLO. Replace --permissions yolo if set.",
    };
    let options = LaunchPermission::ALL
        .into_iter()
        .filter(|&mode| {
            harness.offers_permission(mode)
                && !matches!(mode, LaunchPermission::Yolo | LaunchPermission::Custom)
        })
        .map(|mode| format!("--permissions {}", mode.wire_word()))
        .collect::<Vec<_>>();
    let options = match options.as_slice() {
        [prefix @ .., last] if prefix.len() > 1 => {
            format!("{}, or {last}", prefix.join(", "))
        }
        _ => options.join(" or "),
    };
    if replacing {
        return format!("{reason} For {name}, consider {options}.");
    }
    format!(
        "{reason} For {name}, use {options}. If copying with farhelm agent clone or \
         farhelm spawn --inherit-agent, start fresh with farhelm agent create and \
         specify the new permission mode."
    )
}

/// Repeat the host check after a wait and at dispatch. Only the exact forced
/// wrapper card grants the approval required by this verdict; a host command
/// shortcut or an unrelated card cannot supply it.
pub(crate) async fn check_agent_approved(
    state: &AppState,
    host: HostId,
    launch: &farhelm_proto::SessionLaunch,
    agent_wrapper_supplied: bool,
    wrapper_approved: bool,
    replacing: bool,
) -> anyhow::Result<()> {
    match check_agent_wrapper(state, host, launch, agent_wrapper_supplied, replacing).await? {
        AgentVerdict::Vouched => Ok(()),
        AgentVerdict::ApprovalRequired if wrapper_approved => Ok(()),
        AgentVerdict::ApprovalRequired => Err(anyhow::Error::new(crate::SupervisorError::helm(
            farhelm_proto::ErrorKind::Unauthorized,
            "the agent's wrapper needs an Allow answer for this launch; nothing was started"
                .to_string(),
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ordinary launch guard permits either shell on an asking host.
    /// Keep a YOLO case beside it to prove the host's guard is active.
    #[farhelm_testtrace::test]
    async fn shell_launches_do_not_require_yolo_confirmation() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};

        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        harness
            .store
            .set_yolo_without_asking(host, false)
            .await
            .unwrap();
        let make = |harness, permissions| {
            crate::launches::compile(LaunchSelection {
                custom_agent: None,
                harness,
                permissions,
                guarded_reviewer: None,
                permission_flags: None,
                model: None,
                effort: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .unwrap()
        };
        let yolo = make(LaunchHarness::Codex, Some(LaunchPermission::Yolo));
        assert!(
            check(&harness.state, host, create_is_yolo(&yolo), false)
                .await
                .unwrap_err()
                .is::<YoloNeedsConfirmation>()
        );
        for shell in [LaunchHarness::Bash, LaunchHarness::Zsh] {
            let launch = make(shell, None);
            check(&harness.state, host, create_is_yolo(&launch), false)
                .await
                .expect("no confirmation for a plain shell");
        }
    }

    /// A copy of an agent launch without a recorded mode still needs YOLO
    /// confirmation. Reusing its saved argv cannot establish Guarded, but a
    /// fresh launch can, so the refusal should name that option.
    #[farhelm_testtrace::test]
    async fn old_no_flag_launches_and_their_copies_require_confirmation() {
        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let old = crate::launches::test_agent_launch(farhelm_proto::LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        });
        assert_eq!(
            old.yolo(),
            Some(true),
            "premise: no guarded flags were recorded"
        );
        for copied in [
            old.clone(),
            serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap(),
        ] {
            assert!(create_is_yolo(&copied));
            assert!(
                check(&harness.state, host, create_is_yolo(&copied), false)
                    .await
                    .unwrap_err()
                    .is::<YoloNeedsConfirmation>()
            );
            let advice = refusal(&harness.state, host, &copied).await;
            assert!(advice.contains("no saved permission mode"), "{advice}");
            assert!(advice.contains("--permissions guarded"), "{advice}");
        }
    }

    /// Custom words can name a guarded vendor mode without proving one. The
    /// user's YOLO consent is therefore required, and an agent cannot borrow
    /// the exact-rebuild guarded exemption merely because the words look safe.
    /// Offer Guarded without echoing the flags.
    #[farhelm_testtrace::test]
    async fn custom_flags_require_the_yolo_gate_and_cannot_be_agent_preapproved() {
        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let launch = crate::launches::compile(farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: Some(farhelm_proto::LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(vec!["--permission-mode".into(), "auto".into()]),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .unwrap();
        assert_eq!(launch.yolo(), Some(true));
        assert!(
            !harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == host)
                .unwrap()
                .yolo_without_asking
        );
        assert!(
            check(&harness.state, host, create_is_yolo(&launch), false)
                .await
                .unwrap_err()
                .is::<YoloNeedsConfirmation>()
        );
        assert!(
            check(&harness.state, host, create_is_yolo(&launch), true)
                .await
                .is_ok()
        );
        let advice = refusal(&harness.state, host, &launch).await;
        assert!(advice.contains("Custom permission flags count as YOLO"));
        assert!(advice.contains("--permissions guarded"), "{advice}");
        assert!(!advice.contains("--permission-mode"), "{advice}");
    }

    /// Check the gate itself so an unrelated failure can't supply the
    /// expected words. Only advice before the host-wide setting counts.
    async fn refusal(
        state: &AppState,
        host: HostId,
        launch: &farhelm_proto::SessionLaunch,
    ) -> String {
        let error = check_agent(state, host, launch).await.unwrap_err();
        let error = error.downcast_ref::<crate::SupervisorError>().unwrap();
        assert_eq!(error.kind(), farhelm_proto::ErrorKind::Unauthorized);
        let message = error.message();
        let (advice, _) = message
            .split_once("Start YOLO sessions without asking")
            .unwrap_or_else(|| panic!("missing host setting: {message}"));
        advice.to_owned()
    }

    /// Goose defaults to YOLO but offers alternatives. An explicit choice
    /// and the default resolve identically and should both point to modes
    /// that actually pass the guard. A copied launch needs a fresh request,
    /// even when the source records a mode this agent doesn't offer.
    #[farhelm_testtrace::test]
    async fn yolo_advice_names_the_agents_usable_modes() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection};

        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let goose = LaunchSelection {
            harness: LaunchHarness::Goose,
            permissions: None,
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            model: None,
            effort: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let launch = crate::launches::compile(goose.clone()).unwrap();
        assert_eq!(launch.yolo(), Some(true));
        assert_eq!(
            launch,
            crate::launches::compile(LaunchSelection {
                permissions: Some(LaunchPermission::Yolo),
                ..goose.clone()
            })
            .unwrap()
        );
        let advice = refusal(&harness.state, host, &launch).await;
        assert!(advice.contains("YOLO, the default"), "{advice}");
        assert!(advice.contains("--inherit-agent") && advice.contains("farhelm agent create"));
        assert!(!advice.contains("guarded"), "{advice}");
        for mode in [
            LaunchPermission::Approve,
            LaunchPermission::SmartApprove,
            LaunchPermission::Chat,
        ] {
            assert!(advice.contains(&format!("--permissions {}", mode.wire_word())));
            let alternative = crate::launches::compile(LaunchSelection {
                permissions: Some(mode),
                ..goose.clone()
            })
            .unwrap();
            assert_eq!(
                check_agent(&harness.state, host, &alternative)
                    .await
                    .unwrap(),
                AgentVerdict::Vouched
            );
        }

        let unsupported = crate::launches::test_agent_launch(LaunchSelection {
            permissions: Some(LaunchPermission::Guarded),
            ..goose
        });
        assert_eq!(unsupported.yolo(), Some(true));
        let advice = refusal(&harness.state, host, &unsupported).await;
        assert!(advice.contains("saved permission mode is unsupported"));
        assert!(advice.contains("--permissions approve"), "{advice}");
    }

    /// An agent with only YOLO cannot be made Guarded by adding a flag.
    /// Nor can a host permission restore missing launch choices for a
    /// legacy copy. Both need a different launch to avoid this guard.
    #[farhelm_testtrace::test]
    async fn yolo_only_and_legacy_launches_need_different_remedies() {
        use farhelm_proto::{AgentKind, LaunchHarness, LaunchSelection, SessionLaunch};

        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        let pi = crate::launches::compile(LaunchSelection {
            harness: LaunchHarness::Pi,
            permissions: None,
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            model: None,
            effort: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .unwrap();
        assert_eq!(pi.yolo(), Some(true));
        let advice = refusal(&harness.state, host, &pi).await;
        assert!(advice.contains("Pi only supports YOLO"), "{advice}");
        assert!(advice.contains("different agent") && !advice.contains("--permissions"));

        let legacy = SessionLaunch::Legacy {
            invocation: "private-command".into(),
            agent_kind: AgentKind::Generic,
            resume_template: None,
        };
        let advice = refusal(&harness.state, host, &legacy).await;
        assert!(advice.contains("no saved launch choices") && advice.contains("Clone in the app"));
        assert!(
            advice.contains("fail even if the user turns on"),
            "{advice}"
        );
        assert!(!advice.contains("private-command"));
    }

    /// Spec: a YOLO launch checked against a host id the registry has no row for is refused
    /// with the helm's unknown-host error ("no such host", the same text routing gives),
    /// not allowed; a launch that is not YOLO, or carries the override, is not this check's
    /// to refuse.
    ///
    /// Why: create and restart-with hold the host's connection before this check, and host
    /// removal deletes the row before stopping that connection, so a missing row does not
    /// mean routing will refuse. When this check let a missing row through, a YOLO launch
    /// in that window started an approval-free agent without the required confirmation.
    #[farhelm_testtrace::test]
    async fn a_yolo_check_against_a_host_with_no_registry_row_is_refused() {
        let harness = crate::rest_harness::idle_helm().await;
        let missing: HostId = 999_999;
        assert!(
            harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .iter()
                .all(|row| row.id != missing),
            "premise: no registry row has this id"
        );
        let refused = check(&harness.state, missing, true, false)
            .await
            .expect_err("a YOLO launch to a missing host must be refused");
        let refusal = refused
            .downcast_ref::<crate::SupervisorError>()
            .unwrap_or_else(|| panic!("refused with the helm's own error, got: {refused:#}"));
        assert_eq!(refusal.kind(), crate::ErrorKind::NotFound);
        assert_eq!(
            refusal.message(),
            format!("no such host: {missing}"),
            "the same text as any launch to an unknown host"
        );
        assert!(check(&harness.state, missing, false, false).await.is_ok());
        assert!(check(&harness.state, missing, true, true).await.is_ok());
    }

    /// Spec: on a host that asks before YOLO launches, the agent rule allows
    /// a non-YOLO agent launch only when its command lines are exactly what
    /// Farhelm composes for its choices, and refuses one with the same choices
    /// but different command lines.
    ///
    /// Why: a clone copies its source's stored launch as the source host's
    /// supervisor reports it. A compromised source could pair non-YOLO
    /// choices with a YOLO command line, and classifying by the choices alone
    /// would let that run on a host whose user said to ask first.
    #[farhelm_testtrace::test]
    async fn the_agent_rule_vouches_only_for_launches_farhelm_composed() {
        let harness = crate::rest_harness::idle_helm().await;
        let local = crate::rest_harness::local_id(&harness.store).await;
        let selection = farhelm_proto::LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let composed = crate::launches::compile(selection).expect("compiles");
        assert_eq!(composed.yolo(), Some(false), "premise: a non-YOLO launch");
        check_agent(&harness.state, local, &composed)
            .await
            .expect("Farhelm's own composition is vouched for");
        // Only the command line differs from the composed launch. The choices this test started from would not do here:
        // they leave the permission unset, and a Claude launch without one counts as YOLO whatever its command line
        // says.
        let mut forged = composed.clone();
        let farhelm_proto::SessionLaunch::Agent { start, .. } = &mut forged else {
            panic!("an agent launch");
        };
        *start = vec![
            "claude".to_string(),
            "--dangerously-skip-permissions".to_string(),
            farhelm_proto::session_launch::FARHELM_ARGS_PLACEHOLDER.to_string(),
        ];
        assert_eq!(
            forged.yolo(),
            Some(false),
            "premise: only the command line gives the forged launch away"
        );
        let advice = refusal(&harness.state, local, &forged).await;
        assert!(advice.contains("cannot verify the start or resume command"));
        assert!(!advice.contains("--dangerously-skip-permissions"));
    }

    /// Why: sessions stored before wrappers had size limits must stay
    /// copyable. Applying today's limits would wrongly reject a command
    /// Farhelm can still verify (R-NQHRB, R-P3M2C).
    /// Specifies: on a host that asks before YOLO, the guard vouches for a
    /// Guarded launch whose wrapper is over the word limit, while composing
    /// that same choice anew is refused.
    #[farhelm_testtrace::test]
    async fn a_copy_with_a_wrapper_over_the_limits_is_still_vouched_for() {
        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        harness
            .store
            .set_yolo_without_asking(host, false)
            .await
            .unwrap();
        let selection = farhelm_proto::LaunchSelection {
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            wrapper_prefix: Some(vec!["w".into(); 257]),
            container: None,
            workspace_trust: None,
        };
        assert!(
            crate::launches::compile(selection.clone()).is_err(),
            "a new launch is held to the limits"
        );
        let stored = crate::launches::recompose(selection).expect("the shape is valid");
        assert_eq!(stored.yolo(), Some(false), "premise: a non-YOLO launch");
        assert_eq!(
            check_agent(&harness.state, host, &stored).await.unwrap(),
            AgentVerdict::Vouched
        );
    }

    /// Older Guarded Codex sessions have the same explicit choice as new
    /// ones. On a host that asks before YOLO, an agent's copy must match
    /// both current commands (R-6HYAQ). The plain Restart exemption
    /// (R-T8V44) makes a mismatch in the resume command alone significant.
    /// Either mismatch calls for fresh composition, not a permission change.
    ///
    /// The older commands here are the Guarded flags helms used before
    /// `--approve-for-me` (protocol 106): `-a on-request -s workspace-write
    /// -c approvals_reviewer="auto_review"`, in either command or both.
    #[farhelm_testtrace::test]
    async fn a_guarded_codex_copy_needs_current_start_and_resume_commands() {
        use farhelm_proto::{LaunchHarness, LaunchPermission, LaunchSelection, SessionLaunch};

        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        harness
            .store
            .set_yolo_without_asking(host, false)
            .await
            .unwrap();
        let current = crate::launches::compile(LaunchSelection {
            harness: LaunchHarness::Codex,
            permissions: Some(LaunchPermission::Guarded),
            custom_agent: None,
            guarded_reviewer: None,
            permission_flags: None,
            model: None,
            effort: None,
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .unwrap();
        assert_eq!(
            check_agent(&harness.state, host, &current).await.unwrap(),
            AgentVerdict::Vouched
        );

        for (old_start, old_resume) in [(true, false), (false, true), (true, true)] {
            let mut copy = current.clone();
            let SessionLaunch::Agent {
                start,
                resume: Some(resume),
                ..
            } = &mut copy
            else {
                panic!("Codex has both commands");
            };
            for (argv, old) in [(start, old_start), (resume, old_resume)] {
                if old {
                    assert_eq!(&argv[1..2], ["--approve-for-me"]);
                    argv.splice(
                        1..2,
                        [
                            "-a",
                            "on-request",
                            "-s",
                            "workspace-write",
                            "-c",
                            r#"approvals_reviewer="auto_review""#,
                        ]
                        .map(str::to_string),
                    );
                }
            }
            assert_eq!(copy.yolo(), Some(false));
            let advice = refusal(&harness.state, host, &copy).await;
            assert!(advice.contains("cannot verify the start or resume command"));
            assert!(advice.contains("farhelm agent create") && advice.contains("Clone in the app"));
            assert!(!advice.contains("--permissions"), "{advice}");
        }
    }

    /// An update must not take agent-driven Clone and Replace away from a
    /// Guarded Grok Build session nobody changed. On a host that asks before
    /// YOLO, the copy is allowed only while the saved commands still equal
    /// what Farhelm composes, so both are spelled out here as earlier releases
    /// stored them.
    #[farhelm_testtrace::test]
    async fn a_guarded_grok_build_session_from_an_earlier_release_can_be_copied() {
        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        harness
            .store
            .set_yolo_without_asking(host, false)
            .await
            .unwrap();
        let stored: farhelm_proto::SessionLaunch = serde_json::from_value(serde_json::json!({
            "kind": "agent",
            "selection": {
                "harness": "grok-build", "model": null, "effort": null, "permissions": "guarded"
            },
            "start": ["grok", "--no-leader", "--permission-mode", "auto", "{farhelm_args}"],
            "resume": ["grok", "--no-leader", "--permission-mode", "auto",
                       "--resume", "{conversation}", "{farhelm_args}"]
        }))
        .expect("a stored launch decodes");
        assert_eq!(
            check_agent(&harness.state, host, &stored).await.unwrap(),
            AgentVerdict::Vouched
        );
    }

    /// A matching command proves what Farhelm composed, but only request
    /// provenance says whether the agent chose its wrapper. The approval
    /// exception covers that one choice without admitting a YOLO launch.
    #[farhelm_testtrace::test]
    async fn agent_wrapper_needs_an_explicit_answer_on_a_guarded_host() {
        let harness = crate::rest_harness::idle_helm().await;
        let host = crate::rest_harness::local_id(&harness.store).await;
        assert!(
            !harness
                .store
                .list_hosts()
                .await
                .unwrap()
                .into_iter()
                .find(|row| row.id == host)
                .unwrap()
                .yolo_without_asking,
            "premise: this host asks before YOLO"
        );
        let selection = farhelm_proto::LaunchSelection {
            custom_agent: None,
            harness: farhelm_proto::LaunchHarness::Claude,
            model: None,
            effort: None,
            permissions: None,
            guarded_reviewer: None,
            permission_flags: None,
            wrapper_prefix: Some(vec!["with-endpoint".into(), "--".into()]),
            container: None,
            workspace_trust: None,
        };
        let launch = crate::launches::compile(selection.clone()).expect("composed wrapper");
        assert_eq!(launch.yolo(), Some(false), "premise: guarded agent");
        assert_eq!(
            check_agent_wrapper(&harness.state, host, &launch, false, false)
                .await
                .unwrap(),
            AgentVerdict::Vouched,
            "a named template supplied the wrapper"
        );
        assert_eq!(
            check_agent_wrapper(&harness.state, host, &launch, true, false)
                .await
                .unwrap(),
            AgentVerdict::ApprovalRequired,
            "the request flags supplied the same wrapper"
        );
        assert!(
            check_agent_approved(&harness.state, host, &launch, true, false, false)
                .await
                .is_err()
        );
        check_agent_approved(&harness.state, host, &launch, true, true, false)
            .await
            .expect("the forced card was answered Allow");

        let yolo = crate::launches::compile(farhelm_proto::LaunchSelection {
            permissions: Some(farhelm_proto::LaunchPermission::Yolo),
            ..selection
        })
        .expect("composed YOLO wrapper");
        assert_eq!(yolo.yolo(), Some(true), "premise: YOLO choice");
        assert!(
            check_agent_approved(&harness.state, host, &yolo, true, true, false)
                .await
                .is_err(),
            "a wrapper approval cannot override the host YOLO guard"
        );
    }
}
