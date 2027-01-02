//! Workspace-trust policies for launches the helm sends to a supervisor.
//!
//! Keeping construction here makes choosing a policy a prerequisite for create
//! and Restart with dispatch. Approval and destination liveness remain the
//! routes' responsibility: this type neither grants permission nor holds a
//! lease on a host or directory.

use crate::sessions::invalid_request;
use crate::{AppState, SupervisorClient, launches};
use farhelm_proto::{LaunchSelection, SessionLaunch};

/// A launch whose workspace-trust policy has been chosen for this operation.
///
/// New compositions use the destination policy; plain Replace deliberately keeps
/// the stored choice. Neither policy proves YOLO approval or current liveness.
/// The private payload prevents routes from treating an arbitrary raw launch as
/// resolved, or replacing the launch after its trust choice was approved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TrustResolvedLaunch(SessionLaunch);

/// Keep workspace trust scoped to the destination that will run the launch.
/// A recipe approval can choose `Disposable` before the host exists.
#[derive(Clone, Copy)]
pub(crate) enum TrustDestination {
    HostSettings,
    Disposable,
}

impl TrustDestination {
    /// Ownership comes from the helm's registered host or confined agent scope.
    pub(crate) fn for_host(session_owned: bool) -> Self {
        if session_owned {
            Self::Disposable
        } else {
            Self::HostSettings
        }
    }
}

impl TrustResolvedLaunch {
    /// Inspect the fixed launch for guards, card contents and bookkeeping.
    /// The borrow cannot change the trust choice carried to dispatch.
    pub(crate) fn as_launch(&self) -> &SessionLaunch {
        &self.0
    }

    /// Consume the policy evidence at the unchanged supervisor-client boundary.
    /// Callers must finish the existing prompt and approval guards before sending.
    pub(crate) fn into_launch(self) -> SessionLaunch {
        self.0
    }

    /// Freeze the directory for an agent approval or interactive Claude launch.
    /// A checked path binds trust to the shown destination across the wait for
    /// Allow. The lookup uses the same host connection as the approval and
    /// does not consult checkout ownership to grant trust.
    pub(crate) async fn pin_trusted_approval_cwd(
        &self,
        client: &SupervisorClient,
        cwd: &mut String,
    ) -> anyhow::Result<()> {
        if self.pins_approval_cwd() {
            *cwd = crate::sessions::within_host_read_bound(client.canonical_launch_directory(cwd))
                .await?;
        }
        Ok(())
    }

    /// Whether [`Self::pin_trusted_approval_cwd`] checks the folder at all: only when this launch carries trust for an
    /// agent whose trust follows the folder. That includes a lasting trust option in the user's own Custom permission
    /// flags, which does the same thing to the folder with Farhelm's switch off. When this checks a directory, launch
    /// dispatch holds the connection that resolved it. An approval still binds the launch to its target connection when
    /// no path check is needed.
    pub(crate) fn pins_approval_cwd(&self) -> bool {
        self.0.agent_selection().is_some_and(|selection| {
            (selection.workspace_trust == Some(true) || selection.brings_lasting_trust())
                && launches::workspace_trust_pins_approval_cwd(selection.harness)
        })
    }
}

/// Choose the no-trust policy only when this launch has no workspace-trust knob.
///
/// Commands keep all literal words, even if they declare a trust-capable harness
/// or spell its trust switches. Unsupported agent harnesses likewise need no
/// Settings or destination read. `Err` returns the original trust-capable agent
/// launch for its existing resolution branch; it is not a request refusal.
#[allow(
    clippy::result_large_err,
    reason = "Err carries the unchanged input to another policy, not a failure"
)]
pub(crate) fn try_without_workspace_trust(
    launch: SessionLaunch,
) -> Result<TrustResolvedLaunch, SessionLaunch> {
    if launch
        .agent_selection()
        .is_some_and(|selection| selection.harness.offers_workspace_trust())
    {
        Err(launch)
    } else {
        Ok(TrustResolvedLaunch(launch))
    }
}

/// Apply the destination's policy to a new composition. Disposable sessions
/// default to trust where supported. Commands keep their literal words.
pub(crate) async fn normalize_launch_workspace_trust(
    state: &AppState,
    launch: SessionLaunch,
    destination: TrustDestination,
) -> anyhow::Result<TrustResolvedLaunch> {
    let launch = match try_without_workspace_trust(launch) {
        Ok(resolved) => return Ok(resolved),
        Err(launch) => launch,
    };
    let config = state.store.resolve_checkout_config(None).await?;
    configured_launch_workspace_trust(launch, &config, destination)
}

/// A recognized Custom trust option takes priority over both sources of
/// automatic trust. The resolved selection then carries no Farhelm opt-in.
fn trust_enabled_for_selection(
    selection: &LaunchSelection,
    config: &crate::checkout_config::ResolvedCheckoutConfig,
    destination: TrustDestination,
) -> bool {
    selection.harness.offers_workspace_trust()
        && (matches!(destination, TrustDestination::Disposable)
            || launches::workspace_trust_enabled(selection.harness, config))
        && !launches::workspace_trust_blocked_by_selection(selection)
}

/// Resolve the setting into the selection while preserving non-trust argv.
/// Fresh creates use the same Settings snapshot as their checkout and
/// post-clone command. Agent-requested launches carry the choice shown on the
/// card through dispatch. Commands retain their literal words.
pub(crate) fn configured_launch_workspace_trust(
    launch: SessionLaunch,
    config: &crate::checkout_config::ResolvedCheckoutConfig,
    destination: TrustDestination,
) -> anyhow::Result<TrustResolvedLaunch> {
    // Reject ineligible launches before a disposable destination can
    // grant trust independently of the user's settings.
    if matches!(destination, TrustDestination::Disposable) {
        crate::sessions::refuse_claude_environment(&launch)?;
    }
    let trust = launch.agent_selection().and_then(|selection| {
        trust_enabled_for_selection(selection, config, destination).then_some(true)
    });
    let resolved = launches::with_workspace_trust(launch, trust)
        .map(TrustResolvedLaunch)
        .map_err(invalid_request)?;
    // New launches never get this far with such an option. A copy of a saved
    // one can, and must not trust a folder other than the one shown.
    if resolved.pins_approval_cwd()
        && let Some(selection) = resolved.0.agent_selection()
    {
        launches::refuse_own_folder(
            selection.harness,
            selection.permission_flags.as_deref().unwrap_or_default(),
        )
        .map_err(invalid_request)?;
    }
    Ok(resolved)
}

/// Preserve plain Replace's exact stored launch, including historical trust.
///
/// The source must be the owning supervisor's live row, as required by
/// `mode_from_source`. Replace is a same-host, same-folder copy; consulting
/// today's Settings or recompiling historical words would change that contract.
/// Inherited spawn and agent clone compose for a destination and must normalize
/// instead. Legacy rows retain the existing Replace-with remedy and refusal.
pub(crate) fn retain_stored_launch_workspace_trust(
    source: &farhelm_proto::SessionInfo,
) -> anyhow::Result<TrustResolvedLaunch> {
    crate::sessions::mode_from_source(
        source,
        "use Replace with to start it over with a launch of your choosing",
    )
    .map(TrustResolvedLaunch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use farhelm_proto::{CommandLaunch, LaunchHarness, LaunchSelection};

    /// A disposable destination grants only supported trust with all Settings
    /// switches off. Claude (Farhelm) must fail before receiving a grant.
    /// Ordinary hosts use the setting instead.
    #[test]
    fn disposable_launches_grant_each_supported_harness_trust() {
        let config = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            grok_trust: false,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        let supported = [
            LaunchHarness::Claude,
            LaunchHarness::Codex,
            LaunchHarness::CodexDirect,
            LaunchHarness::Muse,
            LaunchHarness::Pi,
            LaunchHarness::Antigravity,
            LaunchHarness::GrokBuild,
        ];
        for harness in LaunchHarness::BUILT_INS.iter().copied() {
            let bare = launches::compile(LaunchSelection {
                custom_agent: None,
                harness,
                model: None,
                effort: None,
                permissions: None,
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .unwrap();
            let installed = configured_launch_workspace_trust(
                bare.clone(),
                &config,
                TrustDestination::for_host(false),
            )
            .unwrap()
            .into_launch();
            assert_eq!(installed, bare, "{harness:?}");
            let result =
                configured_launch_workspace_trust(bare, &config, TrustDestination::for_host(true));
            if harness.requires_claude_consent() {
                let error = result.unwrap_err();
                assert!(
                    error
                        .to_string()
                        .contains("Choose a local or SSH host for Claude (Farhelm)"),
                    "{error}"
                );
                continue;
            }
            let disposable = result.unwrap().into_launch();
            assert_eq!(
                disposable.agent_selection().unwrap().workspace_trust,
                supported.contains(&harness).then_some(true),
                "{harness:?}",
            );
        }
    }

    /// A recognized Custom trust choice survives the same composition used by
    /// approval and dispatch, including on a host that would normally opt in.
    #[test]
    fn codex_custom_trust_option_suppresses_automatic_trust() {
        use farhelm_proto::LaunchPermission;

        let config = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: true,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            grok_trust: false,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        let words = ["-c", "projects./work.trust_level='untrusted'"];
        let mut selection = LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(words.map(str::to_owned).to_vec()),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let custom = launches::compile(selection.clone()).unwrap();
        assert!(
            custom
                .start_argv()
                .unwrap()
                .windows(words.len())
                .any(|argv| argv == words.as_slice())
        );
        selection.permission_flags = Some(vec!["-c".into(), "model='chosen'".into()]);
        let ordinary = launches::compile(selection).unwrap();
        for destination in [TrustDestination::Disposable, TrustDestination::HostSettings] {
            let normalize = |launch| {
                configured_launch_workspace_trust(launch, &config, destination)
                    .unwrap()
                    .into_launch()
            };
            assert_eq!(
                normalize(ordinary.clone())
                    .agent_selection()
                    .unwrap()
                    .workspace_trust,
                Some(true)
            );
            assert_eq!(normalize(custom.clone()), custom);
        }
    }

    /// Command text is literal even when its declared harness supports trust.
    /// The synchronous constructor needs no Settings or destination inputs and
    /// must preserve trust-looking words in both start and resume commands.
    #[test]
    fn no_trust_policy_preserves_literal_command_words() {
        let launch = SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "codex --trust-workspace --no-approve {farhelm_args}".into(),
            yolo: false,
            agent: Some(LaunchHarness::Codex),
            resume: Some("codex --no-approve {conversation} {farhelm_args}".into()),
        });
        if let SessionLaunch::Command(command) = &launch {
            command
                .validate()
                .expect("fixture is a valid literal command");
        }
        let resolved = try_without_workspace_trust(launch.clone()).unwrap();
        assert_eq!(resolved.into_launch(), launch);
    }

    /// A no-trust decision cannot be used to bypass a supported agent's
    /// destination policy. Unsupported agents preserve the complete compiled
    /// launch; supported ones return it unchanged for the existing trust branch.
    #[test]
    fn no_trust_policy_distinguishes_agent_capability_without_rewriting() {
        for harness in LaunchHarness::BUILT_INS.iter().copied() {
            let launch = launches::compile(LaunchSelection {
                custom_agent: None,
                harness,
                model: None,
                effort: None,
                permissions: None,
                guarded_reviewer: None,
                permission_flags: None,
                wrapper_prefix: None,
                container: None,
                workspace_trust: harness.offers_workspace_trust().then_some(false),
            })
            .unwrap();
            match try_without_workspace_trust(launch.clone()) {
                Ok(resolved) => {
                    assert!(!harness.offers_workspace_trust(), "{harness:?}");
                    assert_eq!(resolved.into_launch(), launch);
                }
                Err(original) => {
                    assert!(harness.offers_workspace_trust(), "{harness:?}");
                    assert_eq!(original, launch);
                }
            }
        }
    }

    /// The approval and launch must use the same selection. User settings
    /// win without claiming automatic trust. The option before a bare `--`
    /// is still effective when later words merely spell `--settings`.
    #[test]
    fn antigravity_trust_preserves_custom_settings_and_positional_words() {
        use farhelm_proto::LaunchPermission;
        use farhelm_proto::session_launch::ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER as MARKER;

        let config = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: true,
            grok_trust: false,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        for (words, expected) in [
            (vec!["--settings", "{}"], None),
            (vec!["--settings={}"], None),
            (vec!["--", "--settings={}"], Some(true)),
            (vec!["--mode", "auto"], Some(true)),
        ] {
            let mut selection = LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::Antigravity,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Custom),
                guarded_reviewer: None,
                permission_flags: Some(words.iter().map(ToString::to_string).collect()),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            };
            let bare = launches::compile(selection.clone()).unwrap();
            let resolved = configured_launch_workspace_trust(
                bare.clone(),
                &config,
                TrustDestination::Disposable,
            )
            .unwrap()
            .into_launch();
            assert_eq!(
                configured_launch_workspace_trust(
                    bare.clone(),
                    &config,
                    TrustDestination::HostSettings
                )
                .unwrap()
                .into_launch(),
                resolved,
                "custom settings also take precedence over a host switch",
            );
            assert_eq!(
                resolved.agent_selection().unwrap().workspace_trust,
                expected
            );
            selection.workspace_trust = expected;
            assert_eq!(resolved, launches::compile(selection).unwrap());
            let start = resolved.start_argv().unwrap();
            if expected.is_some() {
                let marker = start.iter().position(|word| word == MARKER).unwrap();
                assert_eq!(start[marker - 1], "--settings");
                assert!(
                    start
                        .iter()
                        .position(|word| word == "--")
                        .is_none_or(|index| marker < index)
                );
            } else {
                assert_eq!(
                    resolved, bare,
                    "the caller's settings survive byte for byte"
                );
            }
            assert_eq!(
                launches::with_workspace_trust(resolved, None).unwrap(),
                bare,
                "clearing the opt-in preserves the complete original start and resume"
            );
        }
    }

    /// Someone who already passes Grok's own trust flag in Custom flags still
    /// gets Farhelm's: Grok accepts the repeat, and treating the flag as an
    /// opposing choice would leave trust off the approval card while the launch
    /// trusts the folder. Their word stays where it was, and turning the switch
    /// off removes only Farhelm's.
    #[test]
    fn grok_trust_sits_beside_the_users_own_trust_flag() {
        use farhelm_proto::LaunchPermission;

        let config = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            grok_trust: true,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        let bare = launches::compile(LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::GrokBuild,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(vec!["--trust".into(), "--always-approve".into()]),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        })
        .unwrap();
        let trusted = configured_launch_workspace_trust(
            bare.clone(),
            &config,
            TrustDestination::HostSettings,
        )
        .unwrap()
        .into_launch();
        assert_eq!(
            trusted.agent_selection().unwrap().workspace_trust,
            Some(true)
        );
        for argv in [
            trusted.start_argv().unwrap(),
            trusted.resume_argv().unwrap().unwrap(),
        ] {
            assert_eq!(
                argv[..5],
                [
                    "grok",
                    "--no-leader",
                    "--trust",
                    "--always-approve",
                    "--trust"
                ],
                "{argv:?}"
            );
        }
        assert_eq!(launches::with_workspace_trust(trusted, None).unwrap(), bare);
    }

    /// Grok trusts the folder for good because of the user's own `--trust` as
    /// much as because of Farhelm's. So with the switch off, the folder an agent
    /// asks for is still fixed before the card shows it. The flag must be one
    /// Grok reads: after a bare `--` it is prompt text, and as a value it is a
    /// different word. Muse's own trust flag lasts for one run, so it is only a
    /// flag on the card.
    #[test]
    fn the_users_own_lasting_trust_flag_pins_the_folder_with_the_switch_off() {
        use farhelm_proto::LaunchPermission;

        let config = crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            grok_trust: false,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        for (harness, words, pinned) in [
            (
                LaunchHarness::GrokBuild,
                vec!["--always-approve", "--trust"],
                true,
            ),
            (LaunchHarness::GrokBuild, vec!["--trust-folder"], true),
            (LaunchHarness::GrokBuild, vec!["--always-approve"], false),
            (LaunchHarness::GrokBuild, vec!["--", "--trust"], false),
            (LaunchHarness::GrokBuild, vec!["--trusted"], false),
            (LaunchHarness::Muse, vec!["--trust-workspace"], false),
        ] {
            let launch = launches::compile(LaunchSelection {
                custom_agent: None,
                harness,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Custom),
                guarded_reviewer: None,
                permission_flags: Some(words.iter().map(ToString::to_string).collect()),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .unwrap();
            let resolved = configured_launch_workspace_trust(
                launch.clone(),
                &config,
                TrustDestination::HostSettings,
            )
            .unwrap();
            assert_eq!(resolved.as_launch(), &launch, "the command stays as it is");
            assert_eq!(
                resolved.pins_approval_cwd(),
                pinned,
                "{harness:?} {words:?}"
            );
        }
    }

    /// Custom flags could hold Grok's `--cwd` before Farhelm refused it, and
    /// an agent can still copy such a session. Grok then trusts the folder in
    /// the flag for good, while the approval card names another. Where nothing
    /// gets trusted, a copy keeps working as the session it came from does.
    ///
    /// Spec (R-QTED7): a copied launch with `--cwd` among its options is
    /// refused when it brings trust, from Settings, its own flag or a
    /// disposable destination. Otherwise it passes through unchanged.
    #[test]
    fn a_copied_launch_cannot_trust_a_folder_named_in_its_own_flags() {
        use farhelm_proto::LaunchPermission;

        let config = |grok_trust| crate::checkout_config::ResolvedCheckoutConfig {
            keep_spare: false,
            claude_trust: false,
            codex_trust: false,
            muse_trust: false,
            pi_trust: false,
            antigravity_trust: false,
            grok_trust,
            root: None,
            post_clone: None,
            config_revision: 0,
        };
        // A new launch can't be composed with the option, so put it into a composed one, as a saved session has it.
        let saved = |words: &[&str]| {
            let mut launch = launches::compile(LaunchSelection {
                custom_agent: None,
                harness: LaunchHarness::GrokBuild,
                model: None,
                effort: None,
                permissions: Some(LaunchPermission::Custom),
                guarded_reviewer: None,
                permission_flags: Some(words.iter().map(ToString::to_string).collect()),
                wrapper_prefix: None,
                container: None,
                workspace_trust: None,
            })
            .unwrap();
            let SessionLaunch::Agent {
                selection,
                start,
                resume,
                ..
            } = &mut launch
            else {
                panic!("agent")
            };
            for word in selection
                .permission_flags
                .iter_mut()
                .chain([start])
                .chain(resume)
                .flatten()
            {
                *word = word.replace("--old-cwd", "--cwd");
            }
            launch
        };
        use TrustDestination::{Disposable, HostSettings};
        for (words, switch, destination, refused) in [
            (
                &["--old-cwd", "/b", "--trust"][..],
                false,
                HostSettings,
                true,
            ),
            (&["--old-cwd=/b"][..], true, HostSettings, true),
            (&["--old-cwd=/b"][..], false, Disposable, true),
            (&["--old-cwd=/b"][..], false, HostSettings, false),
            (
                &["--trust", "--", "--old-cwd"][..],
                false,
                HostSettings,
                false,
            ),
        ] {
            let launch = saved(words);
            let result =
                configured_launch_workspace_trust(launch.clone(), &config(switch), destination);
            if refused {
                let error = result.expect_err("the folder in the flag would be trusted");
                assert!(
                    error.to_string().contains("Remove the --cwd option"),
                    "{words:?}: {error}"
                );
            } else {
                assert_eq!(result.unwrap().into_launch(), launch, "{words:?}");
            }
        }
    }

    /// Existing Custom launches stored the selector after the delimiter. Moving the trust option must preserve
    /// the historical resume command byte for byte outside that option, so a clone or inherited spawn can still
    /// apply its destination's trust policy without recompiling the saved launch.
    #[test]
    fn antigravity_trust_accepts_the_historical_custom_resume_boundary() {
        use farhelm_proto::LaunchPermission;
        use farhelm_proto::session_launch::{
            ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER, CONVERSATION_PLACEHOLDER, FARHELM_ARGS_PLACEHOLDER,
        };
        let flags = ["--mode", "auto", "--", "literal operand"];
        let selection = LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Antigravity,
            model: None,
            effort: None,
            permissions: Some(LaunchPermission::Custom),
            guarded_reviewer: None,
            permission_flags: Some(flags.map(String::from).into()),
            wrapper_prefix: None,
            container: None,
            workspace_trust: None,
        };
        let base = ["agy", "--mode", "auto", "--", "literal operand"].map(String::from);
        let old = SessionLaunch::Agent {
            selection,
            custom_reporting: None,
            start: [base.as_slice(), &[FARHELM_ARGS_PLACEHOLDER.into()]].concat(),
            resume: Some(
                [
                    base.as_slice(),
                    &[
                        "--conversation".into(),
                        CONVERSATION_PLACEHOLDER.into(),
                        FARHELM_ARGS_PLACEHOLDER.into(),
                    ],
                ]
                .concat(),
            ),
        };
        let trusted = launches::with_workspace_trust(old.clone(), Some(true)).unwrap();
        let SessionLaunch::Agent {
            resume: Some(resume),
            ..
        } = &trusted
        else {
            panic!("expected the saved resume command");
        };
        assert_eq!(
            resume,
            &[
                "agy",
                "--mode",
                "auto",
                "--settings",
                ANTIGRAVITY_TRUSTED_CWD_PLACEHOLDER,
                "--",
                "literal operand",
                "--conversation",
                CONVERSATION_PLACEHOLDER,
                FARHELM_ARGS_PLACEHOLDER,
            ]
        );
        assert_eq!(launches::with_workspace_trust(trusted, None).unwrap(), old);
    }
}
