//! Turning an agent's launch choices into a launch (R-HVVWM,
//! R-64YSH): the templates `farhelm agent create`, `farhelm agent replace` and `farhelm spawn` name,
//! then their flags, applied to an empty launcher exactly as the GUI applies
//! templates, and the result validated like a GUI launch.
//!
//! The helm does this rather than the CLI or the supervisor because it owns
//! both inputs that are not on the command line: the templates
//! (`templates.rs`) and the release catalog an agent launch is composed
//! from (`launches.rs`). The batch helper calls `farhelm_proto::launcher::apply_template`
//! for each template (R-WKNSN).
//!
//! What is deliberately absent: the remembered GUI defaults. An empty
//! launcher here is empty, so a field no template or flag set is a refusal
//! naming the flag, never a value borrowed from the user's last launch
//! (R-64YSH: "the same templates can launch differently from the CLI than
//! from a GUI that preselected a remembered permission").
//!
//! Which host the session lands on is decided by the caller
//! (`agent_requests::create_for_agent`), because it is the one that knows
//! whether this is a spawn and how a `--host` name resolves; this module
//! reports only the host identity a template named. Replace reads each
//! template's own destination before the fold can overwrite it, and checks
//! it against the source.

use farhelm_proto::custom_agents::CustomAgent;
use farhelm_proto::launcher::{
    LaunchTemplate, LauncherKind, LauncherState, TemplateContext, TemplateDestination,
    TemplateFields, TemplateNameKind, TemplateRefusal, TemplateRefusalReason as Reason,
    apply_template, apply_templates, command_agent_refusal, effective_command_yolo,
};
use farhelm_proto::{
    CommandLaunch, ErrorKind, LaunchHarness, LaunchPermission, LaunchRequest, LaunchSelection,
    SessionLaunch,
};

use crate::hosts::{HostStateView, HostView};

/// The launch, destination and template facts resolved for one agent create.
/// Resolved afresh on every attempt; a keyed retry is matched on its host by
/// the request, not by this (`agent_requests::AgentRequestDigest`). Resolution
/// starts with a raw launch before host selection; callers carry the
/// trust-resolved specialization through approval so dispatch cannot substitute
/// another launch after the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Resolution<L = SessionLaunch> {
    /// Transient first message, kept outside the compiled reusable launch.
    pub(crate) prompt: Option<String>,
    /// For an existing folder this retains the request's spelling until
    /// create_for_agent checks it. A checkout has no path yet.
    pub(crate) cwd: String,
    /// A fresh checkout destination. Its exact cwd is previewed only after
    /// keyed recovery, so an accepted retry does not propose another clone.
    pub(crate) github_repo: Option<String>,
    pub(crate) launch: L,
    /// Request flags override named templates. A wrapper set by those flags
    /// is the agent's own choice and needs a direct answer on guarded hosts.
    pub(crate) agent_wrapper_supplied: bool,
    pub(crate) title: Option<String>,
    /// Only a template Base may number an occupied checkout title. The
    /// request's own title is always Fixed, even from an older CLI.
    pub(crate) title_kind: Option<TemplateNameKind>,
    /// The install identity a template set as the host, if one did. The
    /// caller uses it only when no `--host` was given.
    pub(crate) template_host: Option<String>,
}

use crate::sessions::invalid_request as invalid;

/// The install identities a template's `host` may name: every registered
/// host with a recorded identity that is not currently reporting another
/// one. A host in identity mismatch is excluded for the reason the GUI
/// excludes it (`create_form::template_host`): its recorded identity is
/// the install it used to be, not the one now answering.
pub(crate) fn template_host_identities(views: &[HostView]) -> Vec<String> {
    views
        .iter()
        .filter(|view| !view.is_session_owned)
        .filter(|view| !matches!(view.state, HostStateView::IdentityMismatch { .. }))
        .filter_map(|view| view.identity.clone())
        .collect()
}

/// The host row a template's install identity names, by the rule
/// [`template_host_identities`] states.
pub(crate) fn template_host_row<'v>(views: &'v [HostView], identity: &str) -> Option<&'v HostView> {
    views.iter().find(|view| {
        !view.is_session_owned
            && view.identity.as_deref() == Some(identity)
            && !matches!(view.state, HostStateView::IdentityMismatch { .. })
    })
}

/// The flag a launcher field is set by, for refusals of the flags
/// themselves: the field words are `apply_template`'s.
///
/// "host" is what `apply_template` calls every placement, a recipe target
/// included. Here it can only be the recipe: `--host` never travels in the
/// flags' own fields, and an unusable `--container-host` is refused before
/// the flags are applied.
fn flag_for(field: &str) -> &'static str {
    match field {
        "model" => "--model",
        "agent type" | "custom agent" => "--agent",
        "initial prompt" => "--prompt/--prompt-file",
        "effort" => "--effort",
        "permissions" => "--permissions",
        "wrapper prefix" => "--wrapper",
        "workspace trust" => "--trust",
        "command" => "--command",
        "YOLO answer" => "--yolo/--no-yolo",
        "resume command" => "--resume-command",
        "folder" => "--cwd",
        "host" => "--recipe",
        _ => "a flag",
    }
}

/// The shared check decides which declarations to refuse. Launches and template
/// writes explain the same limitation, but have different options for fixing it.
pub(crate) fn command_agent_problem(agent: LaunchHarness) -> Option<String> {
    command_agent_refusal(agent)?;
    Some(undeclarable_agent(agent))
}

/// The caller has already established that this declaration is invalid.
/// Only it knows which command options the user can change to fix it.
fn undeclarable_agent(agent: LaunchHarness) -> String {
    let name = agent.display_name();
    if agent.is_shell() {
        format!("{name} is a shell")
    } else {
        format!("{name} runs only as an agent launch")
    }
}

/// A command template and --command can both select the command launch.
/// Removing just one leaves the other in effect. Even after removing both,
/// the command-only options would fail on the resulting agent launch.
fn command_options(template: bool, edits: &TemplateFields) -> String {
    let mut options = Vec::new();
    if template {
        options.push("the command template (--template)");
    }
    if edits.command.is_some() {
        options.push("--command");
    }
    if let Some(yolo) = edits.yolo {
        options.push(if yolo { "--yolo" } else { "--no-yolo" });
    }
    if let Some(resume) = &edits.resume_command {
        options.push(if resume.is_some() {
            "--resume-command"
        } else {
            "--no-resume-command"
        });
    }
    match options.as_slice() {
        [] => "the command options".into(),
        [only] => (*only).into(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The flags apply as one anonymous template. A flag can conflict with a
/// launch or agent chosen earlier, so use the state before the rejected
/// edit when the flags themselves leave that choice open.
fn flag_refusal(
    refusal: TemplateRefusal,
    state: &LauncherState,
    edits: &TemplateFields,
) -> anyhow::Error {
    let flag = flag_for(refusal.field);
    // Applying a model can infer an agent inside the rejected edit.
    // We only know the explicit or earlier choice here, so recommend a
    // permission mode only when that choice supports it.
    let agent = edits.agent.or(state.harness);
    let command_template = state.kind == Some(LauncherKind::Command);
    let message = match refusal.reason {
        reason @ Reason::CommandAgent(agent) => format!(
            "{}. {reason} To start it directly with --agent, leave out {}",
            undeclarable_agent(agent),
            command_options(command_template, edits)
        ),
        Reason::CommandFieldOnAgent => match refusal.field {
            "YOLO answer" if edits.yolo == Some(true) => {
                if agent.is_some_and(|a| a.offers_permission(LaunchPermission::Yolo)) {
                    "--yolo is for --command launches. For agent launches (--agent), use --permissions yolo"
                } else {
                    "--yolo is for --command launches only"
                }
            }
            "YOLO answer" => {
                if agent.is_none_or(|a| a.is_shell() || a.offers_only_yolo()) {
                    "--no-yolo is for --command launches only"
                } else {
                    "--no-yolo is for --command launches. For agent launches (--agent), choose a mode with --permissions"
                }
            }
            "resume command" if edits.resume_command == Some(None) =>
                "--no-resume-command is for --command launches only. Omit it for agent launches (--agent)",
            "resume command" =>
                "--resume-command is for --command launches only. Omit it for agent launches (--agent)",
            _ => return invalid(format!("{flag} is for --command launches only")),
        }.to_string(),
        Reason::AgentFieldOnCommand if command_template => format!(
            "{flag} is for --agent launches. A template selected a command launch. To use {flag}, leave out {}",
            command_options(true, edits)
        ),
        Reason::AgentFieldOnCommand =>
            format!("{flag} is for --agent launches, not --command launches"),
        // A retired agent's shared remedy does not name a flag (R-BA5NJ).
        Reason::Text(sentence) if refusal.field == "agent type" => {
            match edits.agent.and_then(LaunchHarness::replacement_flag_value) {
                Some(word) => format!("{flag}: {sentence} The option for it is --agent {word}."),
                None => format!("{flag}: {sentence}"),
            }
        }
        reason => format!("{flag}: {reason}"),
    };
    invalid(message)
}

/// Keep the name and field of the first template that failed. Flags apply
/// later, so changing them cannot repair a mismatch in the stack.
fn template_refusal(refusal: TemplateRefusal, named: &[&LaunchTemplate]) -> anyhow::Error {
    // Even without an explicit kind, a template that needs both launch
    // kinds will fail in either order.
    let conflicts_with_itself = || {
        named.iter().any(|t| {
            t.name == refusal.template
                && (t.fields.kind.is_some()
                    || (t.fields.sets_command_fields() && t.fields.sets_agent_only_fields()))
        })
    };
    let remedy = match refusal.reason {
        Reason::AgentFieldOnCommand | Reason::CommandFieldOnAgent if conflicts_with_itself() => {
            "Omit this --template flag or edit the template's launch settings."
        }
        Reason::AgentFieldOnCommand => "Omit this --template flag or the earlier command template.",
        Reason::CommandFieldOnAgent => {
            "Omit this --template flag or put a command template before it. Farhelm applies --command after all templates."
        }
        Reason::CommandAgent(agent) => {
            return invalid(format!(
                "{refusal} {}. Omit this --template flag.",
                undeclarable_agent(agent)
            ));
        }
        Reason::MissingRecipe(_) | Reason::MissingPlace(_) | Reason::UnknownHost => {
            "Omit this --template flag or choose another template."
        }
        _ => return invalid(refusal.to_string()),
    };
    invalid(format!("{refusal} {remedy}"))
}

/// Resolve `templates` (by exact name, in order) and then `edits` into a
/// launch, a folder and a title. An explicit YOLO flag covers the whole
/// launch, including a command the flags leave untouched (R-RWJSJ).
///
/// `stored` is the helm's template catalog, `known_hosts` the identities a
/// template's host may name, and `spawn` whether the create is a spawn,
/// which keeps its own host and refuses any template that selects
/// an installed host or a new environment.
///
/// `host_given` says the request named a host with `--host`. See
/// [`resolve_placed`] for the override and R-1Z1R5 for spawn's fixed host.
pub(crate) fn resolve(
    stored: &[LaunchTemplate],
    templates: &[String],
    edits: &TemplateFields,
    known_hosts: &[String],
    custom_agents: &[CustomAgent],
    spawn: bool,
    host_given: bool,
) -> anyhow::Result<Resolution> {
    resolve_with(
        stored,
        templates,
        edits,
        &Placement {
            known_hosts,
            known_recipes: &[],
            known_places: &[],
            custom_agents,
        },
        spawn,
        host_given,
    )
    .map(|(resolution, _)| resolution)
}

/// What a resolution may place a session on beyond the asking host: the
/// install identities a template may name, and the recipes and places a
/// template or the flags may target.
///
/// Non-spawn creates use [`resolve_placed`]. Even an ordinary create can
/// resolve an earlier recipe template before a later one replaces its target.
/// Spawn template resolution uses [`resolve`], with only the ordinary host catalog.
pub(crate) struct Placement<'a> {
    pub(crate) known_hosts: &'a [String],
    pub(crate) known_recipes: &'a [String],
    /// Every place that exists, ready or not and account places included, as
    /// [`TemplateContext::known_places`] asks.
    pub(crate) known_places: &'a [farhelm_proto::Place],
    /// The same catalog snapshot supplies the ID and both compiled command lines.
    pub(crate) custom_agents: &'a [CustomAgent],
}

/// Resolve a non-spawn create whose templates or flags may place
/// it in a NEW disposable environment (R-VZRF9, R-V8Z4G),
/// returning the recipe target beside the launch when the final placement is
/// one.
///
/// Templates apply in order with the usual rule that a later placement
/// replaces an earlier one, so `placement` must know the installed hosts, the
/// recipes and every place: a stack of an ordinary-host template and a recipe
/// template is valid, and only the final result says which kind of create it
/// is. With a recipe target the destination is the new environment's home or a
/// managed checkout, as template application enforces for any recipe target.
///
/// With `host_given`, the caller supplies the installed host. Refuse a
/// final recipe here, before any flag can erase the choice (R-D3FC0).
pub(crate) fn resolve_placed(
    stored: &[LaunchTemplate],
    templates: &[String],
    edits: &TemplateFields,
    placement: &Placement<'_>,
    host_given: bool,
) -> anyhow::Result<(Resolution, Option<farhelm_proto::LaunchTarget>)> {
    resolve_with(stored, templates, edits, placement, false, host_given)
}

/// Apply launch templates with the placement choices the caller can honor.
fn resolve_with(
    stored: &[LaunchTemplate],
    templates: &[String],
    edits: &TemplateFields,
    placement: &Placement<'_>,
    spawn: bool,
    host_given: bool,
) -> anyhow::Result<(Resolution, Option<farhelm_proto::LaunchTarget>)> {
    let named: Vec<_> = templates
        .iter()
        .map(|name| {
            stored
                .iter()
                .find(|template| &template.name == name)
                .ok_or_else(|| {
                    anyhow::Error::new(crate::SupervisorError::helm(
                        ErrorKind::NotFound,
                        format!(
                            "no template is named {name:?}; farhelm agent templates lists them"
                        ),
                    ))
                })
        })
        .collect::<anyhow::Result<_>>()?;
    // A host assignment can cancel an earlier recipe. Keep it in the fold
    // even when --host supersedes it. In that case its installation need
    // no longer exist, and none of these identities may route the request.
    let override_host = host_given && !spawn;
    let overridden: Vec<_>;
    let known_hosts = if override_host {
        overridden = named.iter().filter_map(|t| t.fields.host.clone()).collect();
        &overridden[..]
    } else {
        placement.known_hosts
    };
    let catalog = crate::launches::launcher_catalog();
    let context = TemplateContext {
        catalog: &catalog,
        known_hosts,
        known_recipes: placement.known_recipes,
        known_places: placement.known_places,
        host_fixed: spawn,
    };
    let mut state =
        apply_templates(&LauncherState::default(), named.iter().copied(), &context).map_err(|refusal| {
            // Both commands can stop at an earlier placement. Only the
            // last placement tells us whether create can accept --host.
            let last = named.iter().rev().find(|t| {
                t.fields.host.is_some() || t.fields.launch_target().is_some()
            });
            if spawn && refusal.field == "host" {
                let remedy = if last.is_some_and(|t| t.fields.host.is_none()) {
                    "If an earlier attempt might have succeeded, check farhelm agent sessions first. \
                     To start the session in a new sandbox or container, run farhelm agent create \
                     with the same --template flags in order, without --host or --idempotency-key."
                } else {
                    "Use farhelm agent create --host to create elsewhere."
                };
                invalid(format!(
                    "Template {:?} was not applied. Host: farhelm spawn always creates on its own host. {remedy}",
                    refusal.template
                ))
            } else if refusal.reason == Reason::UnknownHost
                && last.is_some_and(|t| t.fields.host.is_some())
            {
                // Missing recipes and places also fail on "host". Only an
                // installed host can be replaced on the command line.
                invalid(format!(
                    "{refusal} Use farhelm agent create --host NAME \
                     to choose a host, even if its name hasn't changed."
                ))
            } else {
                template_refusal(refusal, &named)
            }
        })?;
    if override_host {
        if state.target.is_some() {
            return Err(invalid(
                "--host would bypass the new sandbox or container selected by --template. \
                 If an earlier attempt might have succeeded, check farhelm agent sessions first. \
                 To use the sandbox or container, omit both --host and --idempotency-key."
                    .into(),
            ));
        }
        state.host = None;
    }
    // A mistyped agent name can parse as a custom ID. Resolve it before the
    // flags can produce a validation error meant for a registered agent.
    if let Some(Some(id)) = &edits.custom_agent {
        let inherited = match edits.kind.or(state.kind).unwrap_or(LauncherKind::Agent) {
            LauncherKind::Agent => state.harness,
            LauncherKind::Command => state.command_agent,
        };
        if edits
            .agent
            .or(inherited)
            .is_some_and(LaunchHarness::uses_custom_catalog)
            // Shape, not reservation: this asks whether the ID names a registration, and a registration saved
            // before its ID became a built-in word is still one. The CLI selector already gave built-ins priority.
            && farhelm_proto::custom_agents::validate_id_shape(id).is_ok()
            && !placement.custom_agents.iter().any(|agent| agent.id == *id)
        {
            return Err(crate::custom_agents::unknown_agent(
                id,
                placement.custom_agents,
            ));
        }
    }
    // Flag edits have no saved name. The same catalog matches apply whether
    // the model came from a template or directly from an argument.
    let mut flags = LaunchTemplate {
        name: String::new(),
        fields: edits.clone(),
    };
    // A request title is an exact name, as a hand edit is in the GUI. Set
    // the policy here so the CLI need not know about template name kinds.
    if flags.fields.name.is_some() {
        flags.fields.name_kind = Some(TemplateNameKind::Fixed);
    }
    let mut state = apply_template(&state, &flags, &context)
        .map_err(|refusal| flag_refusal(refusal, &state, edits))?;
    // An explicit flag answers for both command lines, including one
    // supplied by a template (R-RWJSJ, R-4WMR6). Apply it only after
    // the fold has had a chance to refuse --no-yolo for a custom agent.
    if let Some(answer) = edits.yolo {
        state.yolo = Some(answer);
    }

    let (cwd, github_repo) = match state.destination {
        // Ordinary creates check the resolved spelling in create_for_agent,
        // including an explicitly empty folder. Recipe launches bypass that
        // check, so keep refusing an empty destination here.
        Some(TemplateDestination::Folder(folder))
            if state.target.is_none() || !folder.is_empty() =>
        {
            (folder, None)
        }
        Some(TemplateDestination::Github(repo)) if spawn => {
            return Err(invalid(format!(
                "farhelm spawn cannot create a managed checkout of {repo}; \
                 use farhelm agent create --host with --gh, or pass --cwd with an existing folder"
            )));
        }
        Some(TemplateDestination::Github(repo)) => (String::new(), Some(repo)),
        _ => {
            return Err(invalid(
                "--cwd or --gh is required unless a template sets the destination".to_string(),
            ));
        }
    };
    // The launch is validated exactly as the REST create validates the same
    // request (`sessions::resolve_launch_request`); only the refusals for a
    // field nothing set are this path's own, because only here can a
    // template have been expected to set it.
    let request = match state.kind.unwrap_or(LauncherKind::Agent) {
        LauncherKind::Agent => {
            let Some(harness) = state.harness else {
                return Err(invalid(
                    "--agent is required for an agent launch unless a template or known model \
                     supplies the agent type; pass --command for a command launch"
                        .to_string(),
                ));
            };
            LaunchRequest::Agent {
                selection: LaunchSelection {
                    custom_agent: state.custom_agent,
                    guarded_reviewer: None,
                    permission_flags: state.permission_flags,
                    wrapper_prefix: state.wrapper_prefix,
                    container: state.container,
                    harness,
                    model: state.model,
                    effort: state.effort,
                    permissions: state.permissions,
                    workspace_trust: state.workspace_trust,
                },
            }
        }
        LauncherKind::Command => {
            if state.command.is_empty() {
                return Err(invalid(
                    "a command launch needs --command unless a template sets the command"
                        .to_string(),
                ));
            }
            let Some(yolo) = effective_command_yolo(state.command_agent, state.yolo) else {
                return Err(invalid(
                    "a command launch needs --yolo or --no-yolo unless templates supply \
                     a YOLO answer for every command line"
                        .to_string(),
                ));
            };
            LaunchRequest::Command(CommandLaunch {
                custom_agent: state.command_custom_agent,
                command: state.command,
                yolo,
                agent: state.command_agent,
                resume: state.resume_command,
            })
        }
    };
    let id = match &request {
        LaunchRequest::Agent { selection } => selection.custom_agent.as_deref(),
        LaunchRequest::Command(command) => command.custom_agent.as_deref(),
    };
    let registered = id.and_then(|id| placement.custom_agents.iter().find(|agent| agent.id == id));
    if let (Some(id), None) = (id, registered) {
        return Err(crate::custom_agents::unknown_agent(
            id,
            placement.custom_agents,
        ));
    }
    let launch = crate::sessions::resolve_launch_request(request, registered)?;
    // A template switch can leave an earlier prompt dormant. Only the final
    // program can receive it. The fold already refused an explicit unsupported edit.
    let prompt = state.prompt.filter(|_| {
        launch
            .agent_selection()
            .is_some_and(|selection| selection.harness.supports_initial_prompt(false))
    });
    launch
        .validate_initial_prompt(prompt.as_deref(), false)
        .map_err(invalid)?;
    let agent_wrapper_supplied = edits.wrapper_prefix.is_some()
        && launch
            .agent_selection()
            .is_some_and(|selection| selection.wrapper_prefix.is_some());
    Ok((
        Resolution {
            prompt,
            cwd,
            github_repo,
            launch,
            agent_wrapper_supplied,
            title: state.name,
            title_kind: state.name_kind,
            template_host: state.host,
        },
        state.target,
    ))
}

#[cfg(test)]
mod tests {
    /// A named template's wrapper was chosen through the template approval
    /// path; a flag that repeats it is still the agent's own choice. The
    /// resolved command is identical, so argv comparison cannot decide this.
    #[farhelm_testtrace::test]
    fn wrapper_provenance_follows_the_request_flag() {
        let words = vec!["with-endpoint".to_string(), "--".to_string()];
        let named = template(
            "wrapped",
            TemplateFields {
                agent: Some(LaunchHarness::Claude),
                wrapper_prefix: Some(Some(words.clone())),
                container: None,
                destination: folder("/work"),
                ..Default::default()
            },
        );
        let template_only = resolve(
            std::slice::from_ref(&named),
            &["wrapped".into()],
            &TemplateFields::default(),
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert!(!template_only.agent_wrapper_supplied);
        let flag_override = resolve(
            &[named],
            &["wrapped".into()],
            &TemplateFields {
                wrapper_prefix: Some(Some(words)),
                container: None,
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert!(flag_override.agent_wrapper_supplied);
        assert_eq!(template_only.launch, flag_override.launch);
    }

    /// Templates and explicit flags share one prompt field; later edits win
    /// without turning that transient message into the session's launch argv.
    #[test]
    fn initial_prompt_resolution_is_transient_and_explicit_flags_win() {
        let saved = template(
            "message",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                prompt: Some("template text".into()),
                destination: folder("/work"),
                ..Default::default()
            },
        );
        let resolved = resolve(
            std::slice::from_ref(&saved),
            &["message".into()],
            &TemplateFields {
                prompt: Some("--literal\nsecond".into()),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert_eq!(resolved.prompt.as_deref(), Some("--literal\nsecond"));
        assert!(
            !serde_json::to_string(&resolved.launch)
                .unwrap()
                .contains("--literal")
        );
        // The message survives the template fold but is not input to the resulting shell.
        let shell = resolve(
            &[saved],
            &["message".into()],
            &TemplateFields {
                agent: Some(LaunchHarness::Bash),
                ..TemplateFields::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert!(shell.launch.is_shell());
        assert_eq!(shell.prompt, None);
        let refused = resolve(
            &[],
            &[],
            &TemplateFields {
                command: Some("sh".into()),
                yolo: Some(false),
                kind: Some(LauncherKind::Command),
                prompt: Some("text".into()),
                destination: folder("/work"),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap_err();
        assert!(format!("{refused:#}").contains("--prompt"));
    }

    use super::*;

    /// A CLI effort override is folded after its template has selected the registration. `default`
    /// clears the template's effort, and a Command declaration keeps the ID without composing its command.
    /// Its mandatory YOLO answer must survive the CLI's usual precedence for explicit flags.
    #[farhelm_testtrace::test]
    fn custom_agent_choices_follow_template_and_command_rules() {
        let catalog = [CustomAgent {
            id: "acme-code".into(),
            display_name: "Acme Code".into(),
            command: "acme-code".into(),
            supports_resumption: true,
            supports_reporting: false,
        }];
        let template = LaunchTemplate {
            name: "acme".into(),
            fields: serde_json::from_value(serde_json::json!({
                "kind": "agent", "agent": "custom", "custom_agent": "acme-code",
                "effort": "deep_work", "destination": {"folder":"/work"},
            }))
            .unwrap(),
        };
        let named = ["acme".into()];
        let resolved = resolve(
            std::slice::from_ref(&template),
            &named,
            &TemplateFields {
                effort: Some(None),
                ..Default::default()
            },
            &[],
            &catalog,
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            resolved.launch.start_argv().unwrap(),
            ["acme-code", "{farhelm_args}"]
        );
        assert_eq!(resolved.launch.custom_reporting(), Some(false));

        let command = serde_json::from_value(serde_json::json!({
            "kind":"command", "agent":"custom", "custom_agent":"acme-code",
            "command":"exec alternate {farhelm_args}", "destination":{"folder":"/work"},
        }))
        .unwrap();
        let command_template = LaunchTemplate {
            name: "acme-command".into(),
            fields: command,
        };
        let resolved = resolve(
            std::slice::from_ref(&command_template),
            &["acme-command".into()],
            &TemplateFields::default(),
            &[],
            &catalog,
            false,
            false,
        )
        .unwrap();
        assert_eq!(resolved.launch.custom_agent(), Some("acme-code"));
        assert_eq!(resolved.launch.yolo(), Some(true));
        let refusal = message(
            resolve(
                std::slice::from_ref(&command_template),
                &["acme-command".into()],
                &TemplateFields {
                    yolo: Some(false),
                    ..Default::default()
                },
                &[],
                &catalog,
                false,
                false,
            )
            .unwrap_err(),
        );
        assert!(
            refusal.contains("--no-yolo") && refusal.contains("Custom agents"),
            "{refusal}"
        );
        assert_eq!(
            resolved.launch.display_command(),
            "exec alternate {farhelm_args}"
        );
        assert_eq!(
            resolved.launch.custom_reporting(),
            None,
            "the Command declaration supplies its own report contract"
        );
        assert!(resolve(&[], &[], &command_template.fields, &[], &[], false, false).is_err());
    }
    use farhelm_proto::{LaunchEffort, LaunchHarness};

    /// A syntactically valid ID can be a typo. The refusal must help the caller find a real agent
    /// even if its other flags would be invalid for a registered custom agent.
    #[farhelm_testtrace::test]
    fn an_unknown_explicit_agent_is_refused_before_its_other_flags() {
        let catalog = [CustomAgent {
            id: "acme-code".into(),
            display_name: "Acme Code".into(),
            command: "acme-code".into(),
            supports_resumption: false,
            supports_reporting: false,
        }];
        for flags in [
            serde_json::json!({"prompt": "hello"}),
            serde_json::json!({"permissions": "guarded"}),
            serde_json::json!({"model": "gpt-6.2-sol"}),
        ] {
            let mut edits: TemplateFields = serde_json::from_value(flags).unwrap();
            edits.agent = Some(LaunchHarness::Custom);
            edits.custom_agent = Some(Some("cluade".into()));
            edits.destination = folder("/work");
            let error = resolve(&[], &[], &edits, &[], &catalog, false, false).unwrap_err();
            let refusal = error.downcast_ref::<crate::SupervisorError>().unwrap();
            assert_eq!(refusal.kind(), ErrorKind::NotFound);
            assert!(refusal.message().contains("\"cluade\""), "{refusal}");
            assert!(
                refusal.message().contains("built-in types are"),
                "{refusal}"
            );
            assert!(
                refusal
                    .message()
                    .contains("registered custom agents are acme-code"),
                "{refusal}"
            );
        }
    }

    /// A retired agent type named by `--agent` is refused with the option to pass instead, when there is one.
    ///
    /// Why: the shared refusal names no option, since the app shows it, but an agent can act only on what the message
    /// tells it to type (R-BA5NJ). Specified: the replacement is named for a create, for one into a new environment
    /// (`--recipe`, and a template that targets a recipe) and for a spawn. Cursor's refusal has no replacement but
    /// still names `--agent`. An old template names the template and its field, and no option, because its agent type
    /// was not passed as a flag.
    #[farhelm_testtrace::test]
    fn a_retired_agent_flag_is_refused_with_the_option_to_use_instead() {
        let place = farhelm_proto::Place::PodmanHost(7);
        let placement = Placement {
            known_hosts: &[],
            known_recipes: &["box".to_string()],
            known_places: &[place],
            custom_agents: &[],
        };
        // What `--recipe box` puts in the edits, once the helm has picked the place, and what a template stores.
        let in_box = farhelm_proto::LaunchTarget::Environment {
            recipe: "box".into(),
            place,
        };
        let stored = [
            template(
                "in-box",
                TemplateFields {
                    target: Some(in_box.clone()),
                    ..Default::default()
                },
            ),
            template(
                "old",
                TemplateFields {
                    agent: Some(LaunchHarness::Grok),
                    ..Default::default()
                },
            ),
        ];
        let flags = |agent, target: Option<farhelm_proto::LaunchTarget>| TemplateFields {
            agent: Some(agent),
            target,
            destination: folder("/work"),
            ..Default::default()
        };
        let placed = |templates: &[String], edits: &TemplateFields| {
            message(resolve_placed(&stored, templates, edits, &placement, false).unwrap_err())
        };
        let plain = |spawn| {
            let edits = flags(LaunchHarness::Grok, None);
            message(resolve(&stored, &[], &edits, &[], &[], spawn, false).unwrap_err())
        };
        for refusal in [
            plain(false),
            plain(true),
            placed(&[], &flags(LaunchHarness::Grok, Some(in_box))),
            placed(&["in-box".into()], &flags(LaunchHarness::Grok, None)),
        ] {
            assert_eq!(
                refusal,
                "--agent: Grok (old) is no longer offered. Change or remove the agent type. Choose Grok Build 2.x \
                 instead. The option for it is --agent grok-build."
            );
        }

        let cursor = placed(&[], &flags(LaunchHarness::Cursor, None));
        assert!(
            cursor.starts_with("--agent: Cursor is no longer offered")
                && !cursor.contains("The option for it"),
            "{cursor}"
        );
        let old = placed(&["old".into()], &TemplateFields::default());
        assert!(
            old.contains("\"old\"")
                && old.contains("Agent type: Grok (old)")
                && old.contains("Choose Grok Build 2.x instead.")
                && !old.contains("--agent"),
            "{old}"
        );
    }

    fn template(name: &str, fields: TemplateFields) -> LaunchTemplate {
        LaunchTemplate {
            name: name.to_string(),
            fields,
        }
    }

    fn folder(path: &str) -> Option<TemplateDestination> {
        Some(TemplateDestination::Folder(path.to_string()))
    }

    fn message(error: anyhow::Error) -> String {
        format!("{error:#}")
    }

    /// Read the refusal with the same empty recipe catalog spawn has.
    /// The advice has to work before a create checks recipe availability.
    fn spawn_refusal(stored: &[LaunchTemplate], names: &[String]) -> String {
        let edits = TemplateFields::default();
        message(resolve(stored, names, &edits, &[], &[], true, false).unwrap_err())
    }

    /// The remedy for a refused spawn must keep the session isolated.
    /// Check the suggested create for both old sandbox templates and
    /// templates that name a particular container host.
    #[farhelm_testtrace::test]
    fn spawn_advice_preserves_the_templates_environment() {
        for (place, legacy) in [
            (farhelm_proto::Place::TensorlakeAccount, true),
            (farhelm_proto::Place::PodmanHost(7), false),
        ] {
            let target = farhelm_proto::LaunchTarget::Environment {
                recipe: "dev".into(),
                place,
            };
            let mut fields = TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("true".into()),
                yolo: Some(false),
                destination: folder("~"),
                ..Default::default()
            };
            if legacy {
                fields.recipe = Some("dev".into());
            } else {
                fields.target = Some(target.clone());
            }
            let stored = [template("isolated", fields)];
            let names = ["isolated".to_string()];
            let edits = TemplateFields::default();
            let advice = spawn_refusal(&stored, &names);
            assert!(advice.contains("\"isolated\""), "{advice}");
            assert!(advice.contains("farhelm agent sessions"), "{advice}");
            assert!(
                advice.contains("farhelm agent create with the same --template flags in order"),
                "{advice}"
            );
            assert!(
                advice.contains("without --host or --idempotency-key"),
                "{advice}"
            );
            let placement = Placement {
                custom_agents: &[],
                known_hosts: &[],
                known_recipes: &["dev".to_string()],
                known_places: &[place],
            };
            let (_, placed) = resolve_placed(&stored, &names, &edits, &placement, false).unwrap();
            assert_eq!(placed, Some(target));
        }
    }

    /// Spec: placement templates stack as in the launcher, a later placement
    /// replacing an earlier one, so an installed-host template under a recipe
    /// template resolves to the recipe target and the reverse order to the
    /// installed host. Only the latter allows a separate host (R-V8Z4G).
    ///
    /// Why: the agent path picks an environment launch or an ordinary create
    /// from this result, so judging by the first template instead would send
    /// a create to the wrong kind of machine or refuse a valid stack.
    #[farhelm_testtrace::test]
    fn placement_templates_stack_and_the_last_one_decides() {
        let target = farhelm_proto::LaunchTarget::Environment {
            recipe: "dev".into(),
            place: farhelm_proto::Place::PodmanHost(7),
        };
        let command = TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("true".into()),
            yolo: Some(false),
            ..Default::default()
        };
        let stored = [
            template(
                "on-host",
                TemplateFields {
                    host: Some("identity-builder".into()),
                    destination: folder("/work"),
                    ..command.clone()
                },
            ),
            template(
                "in-container",
                TemplateFields {
                    target: Some(target.clone()),
                    destination: folder("~"),
                    ..command.clone()
                },
            ),
        ];
        let placement = Placement {
            custom_agents: &[],
            known_hosts: &["identity-builder".to_string()],
            known_recipes: &["dev".to_string()],
            known_places: &[farhelm_proto::Place::PodmanHost(7)],
        };
        let resolved = |names: &[&str], placement: &Placement<'_>, host_given: bool| {
            let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
            resolve_placed(
                &stored,
                &names,
                &TemplateFields::default(),
                placement,
                host_given,
            )
            .unwrap()
        };
        // Both orders fail at the first placement on spawn. The advice
        // must still agree with what create will do with the whole stack.
        let isolated = spawn_refusal(&stored, &["on-host".into(), "in-container".into()]);
        assert!(
            isolated.contains("without --host or --idempotency-key"),
            "{isolated}"
        );
        let ordinary = spawn_refusal(&stored, &["in-container".into(), "on-host".into()]);
        assert!(
            ordinary.contains("farhelm agent create --host"),
            "{ordinary}"
        );
        let (resolution, placed) = resolved(&["on-host", "in-container"], &placement, false);
        assert_eq!(placed, Some(target.clone()));
        assert_eq!(
            resolution.cwd, "~",
            "a recipe target starts in the new home"
        );
        let (resolution, placed) = resolved(&["in-container", "on-host"], &placement, false);
        assert_eq!(placed, None);
        assert_eq!(
            resolution.template_host.as_deref(),
            Some("identity-builder")
        );
        // The saved install has gone away. Its assignment still cancels
        // the recipe, and only the explicit host can route the launch.
        let stale = Placement {
            known_hosts: &[],
            ..placement
        };
        // The advice must not send the caller straight into the refusal
        // for overriding a container with --host.
        for (names, suggest_host) in [
            (["on-host", "in-container"], false),
            (["in-container", "on-host"], true),
        ] {
            let refusal = resolve_placed(
                &stored,
                &names.map(String::from),
                &TemplateFields::default(),
                &stale,
                false,
            )
            .unwrap_err();
            assert_eq!(message(refusal).contains("--host"), suggest_host);
        }
        let (resolution, placed) = resolved(&["in-container", "on-host"], &stale, true);
        assert_eq!(placed, None);
        assert_eq!(resolution.template_host, None);
        assert_eq!(resolution.cwd, "/work");
    }

    /// Spec: templates apply first, in order, and the flags then act as
    /// further edits, so `--template my-codex --model gpt-6-luna` is
    /// `my-codex` with a different model; a template's folder and name
    /// satisfy `--cwd` and `--title`, and an explicit flag wins over them.
    ///
    /// Why: this is R-HVVWM's and R-RWJSJ's definition of how the CLI combines templates
    /// and flags, and the reason required flags may be omitted at all.
    /// Use a supported ordinary-host template here: retired container choices
    /// are refused before resolution and have their own refusal coverage.
    #[farhelm_testtrace::test]
    fn flags_edit_the_templates_result_and_win_over_it() {
        let stored = [template(
            "my-codex",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                model: Some(Some("gpt-6.1-sol".to_string())),
                effort: Some(Some(LaunchEffort::High.into())),
                destination: folder("/srv/a"),
                name: Some("from-template".to_string()),
                ..Default::default()
            },
        )];
        let resolved = resolve(
            &stored,
            &["my-codex".to_string()],
            &TemplateFields {
                model: Some(Some("gpt-6-luna".to_string())),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert_eq!(resolved.cwd, "/srv/a");
        assert_eq!(resolved.title.as_deref(), Some("from-template"));
        assert_eq!(resolved.title_kind, Some(TemplateNameKind::Base));
        let SessionLaunch::Agent { selection, .. } = &resolved.launch else {
            panic!("an agent launch: {:?}", resolved.launch);
        };
        assert_eq!(selection.harness, LaunchHarness::Codex);
        assert_eq!(selection.model.as_deref(), Some("gpt-6-luna"));
        assert_eq!(selection.effort, Some(LaunchEffort::High.into()));
        assert_eq!(selection.container, None);

        let resolved = resolve(
            &stored,
            &["my-codex".to_string()],
            &TemplateFields {
                destination: folder("/srv/b"),
                name: Some("explicit".to_string()),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert_eq!(resolved.cwd, "/srv/b", "an explicit --cwd wins");
        assert_eq!(resolved.title.as_deref(), Some("explicit"));
        assert_eq!(resolved.title_kind, Some(TemplateNameKind::Fixed));
        assert_eq!(resolved.launch.agent_selection().unwrap().container, None);
    }

    /// Template policy applies with its name, but an agent's own title is
    /// always exact. The helm enforces that even if an old CLI omits kind or
    /// a peer supplies Base alongside its explicit title.
    #[farhelm_testtrace::test]
    fn template_name_kinds_survive_resolution_but_request_titles_are_fixed() {
        for kind in [TemplateNameKind::Base, TemplateNameKind::Fixed] {
            let stored = [template(
                "named",
                TemplateFields {
                    name: Some("review".into()),
                    name_kind: Some(kind),
                    agent: Some(LaunchHarness::Codex),
                    destination: folder("/work"),
                    ..Default::default()
                },
            )];
            let named = resolve(
                &stored,
                &["named".into()],
                &TemplateFields::default(),
                &[],
                &[],
                false,
                false,
            )
            .unwrap();
            assert_eq!(named.title.as_deref(), Some("review"));
            assert_eq!(named.title_kind, Some(kind));
            for supplied in [None, Some(TemplateNameKind::Base)] {
                let explicit = resolve(
                    &stored,
                    &["named".into()],
                    &TemplateFields {
                        name: Some("exact".into()),
                        name_kind: supplied,
                        ..Default::default()
                    },
                    &[],
                    &[],
                    false,
                    false,
                )
                .unwrap();
                assert_eq!(explicit.title.as_deref(), Some("exact"));
                assert_eq!(explicit.title_kind, Some(TemplateNameKind::Fixed));
            }
        }
    }

    /// A resume template's "not YOLO" cannot erase a warning or answer
    /// for a start command left in place. In the other direction, a new
    /// resume command can't inherit "not YOLO" from a start command.
    /// An explicit --no-yolo still answers for both.
    #[farhelm_testtrace::test]
    fn stacked_command_templates_need_an_answer_for_every_command_line() {
        const START: &str = "claude {farhelm_args}";
        const RESUME: &str = "claude --resume {conversation} {farhelm_args}";
        let start = |yolo| TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Claude),
            command: Some(START.into()),
            destination: folder("/w"),
            yolo,
            ..Default::default()
        };
        let resume = |yolo| TemplateFields {
            resume_command: Some(Some(RESUME.into())),
            yolo,
            ..Default::default()
        };
        let no = TemplateFields {
            yolo: Some(false),
            ..Default::default()
        };
        let stored = [
            template("yolo-cmd", start(Some(true))),
            template("not-yolo-cmd", start(Some(false))),
            template("unanswered-cmd", start(None)),
            template("not-yolo-resume", resume(Some(false))),
            template("unanswered-resume", resume(None)),
            template("only-not-yolo", no.clone()),
        ];
        let launch = |names: &[&str], flags: &TemplateFields| {
            let names: Vec<String> = names.iter().map(|name| (*name).into()).collect();
            resolve(&stored, &names, flags, &[], &[], false, false)
        };
        let none = TemplateFields::default();
        for (names, flags, yolo, has_resume) in [
            (&["yolo-cmd", "not-yolo-resume"][..], &none, true, true),
            (&["yolo-cmd"][..], &no, false, false),
            (&["yolo-cmd"][..], &resume(Some(false)), false, true),
        ] {
            let resolved = launch(names, flags).unwrap();
            assert_eq!(
                resolved.launch,
                SessionLaunch::Command(CommandLaunch {
                    command: START.into(),
                    agent: Some(LaunchHarness::Claude),
                    custom_agent: None,
                    yolo,
                    resume: has_resume.then(|| RESUME.into()),
                }),
                "{names:?} with {flags:?}"
            );
        }
        for (names, flags) in [
            (&["not-yolo-cmd"][..], &resume(None)),
            (&["not-yolo-cmd", "unanswered-resume"][..], &none),
            (&["unanswered-cmd", "not-yolo-resume"][..], &none),
            (&["unanswered-cmd", "only-not-yolo"][..], &none),
        ] {
            let refusal = message(launch(names, flags).unwrap_err());
            assert!(
                refusal.contains("--yolo") && refusal.contains("--no-yolo"),
                "{names:?} with {flags:?}: {refusal}"
            );
        }
    }

    /// Spec: with no template, `--command` and its YOLO answer make a
    /// command launch with the declared agent type and resume command, and
    /// a missing folder, agent type or YOLO answer is refused naming the
    /// flag, with no remembered default filling it.
    ///
    /// Why: an agent's create must say everything the launch needs; a gap
    /// filled from the user's GUI defaults would launch something the agent
    /// never chose, which R-64YSH rules out for the CLI.
    #[farhelm_testtrace::test]
    fn a_launch_without_its_required_fields_is_refused_naming_the_flag() {
        let resolved = resolve(
            &[],
            &[],
            &TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(LaunchHarness::Claude),
                command: Some("claude {farhelm_args}".to_string()),
                yolo: Some(false),
                resume_command: Some(Some(
                    "claude --resume {conversation} {farhelm_args}".to_string(),
                )),
                destination: folder("/w"),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        )
        .unwrap();
        assert_eq!(
            resolved.launch,
            SessionLaunch::Command(CommandLaunch {
                custom_agent: None,
                command: "claude {farhelm_args}".to_string(),
                yolo: false,
                agent: Some(LaunchHarness::Claude),
                resume: Some("claude --resume {conversation} {farhelm_args}".to_string()),
            })
        );

        let no_folder = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            ..Default::default()
        };
        assert!(
            message(resolve(&[], &[], &no_folder, &[], &[], false, false).unwrap_err())
                .contains("--cwd")
        );
        let no_agent = TemplateFields {
            destination: folder("/w"),
            ..Default::default()
        };
        assert!(
            message(resolve(&[], &[], &no_agent, &[], &[], false, false).unwrap_err())
                .contains("--agent")
        );
        let no_yolo = TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("sh".to_string()),
            destination: folder("/w"),
            ..Default::default()
        };
        assert!(
            message(resolve(&[], &[], &no_yolo, &[], &[], false, false).unwrap_err())
                .contains("--no-yolo")
        );
    }

    /// A checkout template can leave a helper editing shared files.
    /// Spawn checks the final destination after templates and flags,
    /// but a folder override cannot undo a host choice (R-MA7AJ).
    #[farhelm_testtrace::test]
    fn spawn_accepts_a_folder_override_without_relaxing_placement() {
        let checkout = TemplateFields {
            agent: Some(LaunchHarness::Claude),
            destination: Some(TemplateDestination::Github("o/r".into())),
            ..Default::default()
        };
        let existing = TemplateFields {
            destination: folder("/shared"),
            ..Default::default()
        };
        let stored = [
            template("review", checkout.clone()),
            template("local", existing.clone()),
            template(
                "remote",
                TemplateFields {
                    host: Some("install-2".into()),
                    ..checkout
                },
            ),
        ];
        let spawn = |names: &[String], edits: &TemplateFields| {
            resolve(
                &stored,
                names,
                edits,
                &["install-2".into()],
                &[],
                true,
                false,
            )
        };
        for result in [
            spawn(&["review".into()], &existing),
            spawn(
                &["review".into(), "local".into()],
                &TemplateFields::default(),
            ),
        ] {
            let launch = result.expect("the folder replaces the checkout");
            assert_eq!(launch.cwd, "/shared");
            assert_eq!(launch.github_repo, None);
        }
        let refusal = message(spawn(&["remote".into()], &existing).unwrap_err());
        assert!(
            refusal.contains("spawn always creates on its own host"),
            "{refusal}"
        );
    }

    /// A suggested permission has to work for the selected agent. Shells
    /// take none, Goose has no Guarded, and a template can select a type
    /// with no alternative to YOLO before the flags are applied.
    #[farhelm_testtrace::test]
    fn command_flags_on_an_agent_launch_suggest_only_supported_permissions() {
        let refusal = |agent, yolo, resume_command| {
            let edits = TemplateFields {
                agent: Some(agent),
                yolo,
                resume_command,
                ..Default::default()
            };
            message(resolve(&[], &[], &edits, &[], &[], false, false).unwrap_err())
        };
        assert_eq!(
            refusal(LaunchHarness::Claude, Some(true), None),
            "--yolo is for --command launches. For agent launches (--agent), use --permissions yolo"
        );
        assert_eq!(
            refusal(LaunchHarness::Bash, Some(true), None),
            "--yolo is for --command launches only"
        );
        assert_eq!(
            refusal(LaunchHarness::Goose, Some(false), None),
            "--no-yolo is for --command launches. For agent launches (--agent), choose a mode with --permissions"
        );
        // A model alone can pick a YOLO-only agent before the incompatible
        // flag is refused. No alternative permission mode would work.
        let catalog = crate::launches::launcher_catalog();
        let model = catalog
            .iter()
            .find(|model| {
                !model.harness.is_retired()
                    && model.harness.offers_only_yolo()
                    && catalog.iter().filter(|other| other.id == model.id).count() == 1
            })
            .expect("a unique model that selects a YOLO-only agent");
        let inferred = TemplateFields {
            model: Some(Some(model.id.clone())),
            yolo: Some(false),
            ..Default::default()
        };
        assert_eq!(
            message(resolve(&[], &[], &inferred, &[], &[], false, false).unwrap_err()),
            "--no-yolo is for --command launches only"
        );
        for (resume, flag) in [
            (Some("tool".into()), "--resume-command"),
            (None, "--no-resume-command"),
        ] {
            assert_eq!(
                refusal(LaunchHarness::Claude, None, Some(resume)),
                format!(
                    "{flag} is for --command launches only. Omit it for agent launches (--agent)"
                )
            );
        }
        for &agent in LaunchHarness::ALL {
            for answer in [true, false] {
                let text = refusal(agent, Some(answer), None);
                if text.ends_with("choose a mode with --permissions") {
                    assert!(
                        LaunchPermission::ALL
                            .into_iter()
                            .any(|p| p != LaunchPermission::Yolo && agent.offers_permission(p)),
                        "{agent:?}: {text}"
                    );
                }
                if let Some((_, mode)) = text.split_once("--permissions ") {
                    assert!(
                        LaunchPermission::ALL
                            .into_iter()
                            .any(|p| p.wire_word() == mode && agent.offers_permission(p)),
                        "{agent:?}: {text}"
                    );
                }
            }
        }
        let pi = template(
            "pi",
            TemplateFields {
                agent: Some(LaunchHarness::Pi),
                ..Default::default()
            },
        );
        let edits = TemplateFields {
            yolo: Some(false),
            ..Default::default()
        };
        assert_eq!(
            message(resolve(&[pi], &["pi".into()], &edits, &[], &[], false, false).unwrap_err()),
            "--no-yolo is for --command launches only"
        );
    }

    /// The caller must remove every source of a command launch and any
    /// command-only options. Naming --command when only a template chose
    /// the command leaves the caller looking for a flag they never passed.
    #[farhelm_testtrace::test]
    fn command_launch_refusals_distinguish_templates_from_flags() {
        let command = TemplateFields {
            kind: Some(LauncherKind::Command),
            command: Some("tool".into()),
            ..Default::default()
        };
        let stored = [template("tool", command.clone())];
        let refusal = |names: &[String], edits: TemplateFields| {
            message(resolve(&stored, names, &edits, &[], &[], false, false).unwrap_err())
        };
        for (agent, problem, value) in [
            (LaunchHarness::Bash, "Bash is a shell", "bash"),
            (
                LaunchHarness::AntigravityAcp,
                "Antigravity (Farhelm) runs only as an agent launch",
                "antigravity-acp",
            ),
        ] {
            let text = refusal(
                &[],
                TemplateFields {
                    agent: Some(agent),
                    yolo: Some(true),
                    ..command.clone()
                },
            );
            assert_eq!(
                text,
                format!(
                    "{problem}. A command launch cannot declare {value}. \
                     To start it directly with --agent, leave out --command and --yolo"
                )
            );
        }
        let names = ["tool".into()];
        for (flags, omissions) in [
            (
                TemplateFields::default(),
                "the command template (--template)",
            ),
            (
                TemplateFields {
                    yolo: Some(true),
                    ..Default::default()
                },
                "the command template (--template) and --yolo",
            ),
            (
                command.clone(),
                "the command template (--template) and --command",
            ),
            (
                TemplateFields {
                    yolo: Some(false),
                    resume_command: Some(None),
                    ..command.clone()
                },
                "the command template (--template), --command, --no-yolo and --no-resume-command",
            ),
        ] {
            let text = refusal(
                &names,
                TemplateFields {
                    agent: Some(LaunchHarness::Bash),
                    ..flags
                },
            );
            assert_eq!(
                text,
                format!(
                    "Bash is a shell. A command launch cannot declare bash. \
                     To start it directly with --agent, leave out {omissions}"
                )
            );
        }
        let model = Some(Some("x".to_string()));
        assert_eq!(
            refusal(
                &[],
                TemplateFields {
                    model: model.clone(),
                    ..command
                }
            ),
            "--model is for --agent launches, not --command launches"
        );
        assert_eq!(
            refusal(
                &names,
                TemplateFields {
                    model,
                    yolo: Some(true),
                    ..Default::default()
                }
            ),
            "--model is for --agent launches. A template selected a command launch. \
             To use --model, leave out the command template (--template) and --yolo"
        );
    }

    /// A partial template can fit on its own but conflict with the preceding
    /// template. Name its field so the caller can change the stack before
    /// trying to override it with flags that would never get applied.
    #[farhelm_testtrace::test]
    fn incompatible_stacked_templates_name_the_template_and_field() {
        let stored = [
            template(
                "command",
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    ..Default::default()
                },
            ),
            template(
                "agent",
                TemplateFields {
                    kind: Some(LauncherKind::Agent),
                    ..Default::default()
                },
            ),
            template(
                "model",
                TemplateFields {
                    model: Some(Some("x".into())),
                    ..Default::default()
                },
            ),
            template(
                "answer",
                TemplateFields {
                    yolo: Some(true),
                    ..Default::default()
                },
            ),
            template(
                "shell",
                TemplateFields {
                    agent: Some(LaunchHarness::Bash),
                    ..Default::default()
                },
            ),
        ];
        for (first, next, expected) in [
            (
                "command",
                "model",
                "Model: This field requires an agent launch. Omit this --template flag or the earlier command template.",
            ),
            (
                "agent",
                "answer",
                "YOLO answer: This field requires a command launch. Omit this --template flag or put a command template before it. Farhelm applies --command after all templates.",
            ),
            (
                "command",
                "shell",
                "Agent type: A command launch cannot declare bash. Bash is a shell. Omit this --template flag.",
            ),
        ] {
            let text = message(
                resolve(
                    &stored,
                    &[first.into(), next.into()],
                    // Even --command cannot rescue the answer template.
                    &TemplateFields {
                        kind: Some(LauncherKind::Command),
                        command: Some("tool".into()),
                        ..Default::default()
                    },
                    &[],
                    &[],
                    false,
                    false,
                )
                .unwrap_err(),
            );
            assert_eq!(
                text,
                format!("Template {next:?} was not applied. {expected}")
            );
        }
    }

    /// An explicit kind or two incompatible fields can make a template
    /// impossible to apply. Neither case can be fixed by reordering.
    #[farhelm_testtrace::test]
    fn a_template_that_conflicts_with_itself_does_not_suggest_reordering() {
        for (kind, model) in [
            (Some(LauncherKind::Agent), None),
            (None, Some(Some("gpt-6-luna".into()))),
        ] {
            let stored = [template(
                "mixed",
                TemplateFields {
                    kind,
                    model,
                    command: Some("tool".into()),
                    ..Default::default()
                },
            )];
            let refusal = resolve(
                &stored,
                &["mixed".into()],
                &TemplateFields::default(),
                &[],
                &[],
                false,
                false,
            );
            assert_eq!(
                message(refusal.unwrap_err()),
                "Template \"mixed\" was not applied. Command: This field requires a command launch. \
             Omit this --template flag or edit the template's launch settings."
            );
        }
    }

    /// A flag and a saved field can fail the same check. Both need a
    /// complete sentence and the spellings the CLI accepts, even when the
    /// app has different names for the agent and permission.
    #[farhelm_testtrace::test]
    fn flag_and_template_refusals_use_cli_values_and_complete_sentences() {
        for (fields, flag, field, sentence) in [
            (
                TemplateFields {
                    agent: Some(LaunchHarness::GrokBuild),
                    model: Some(Some("x".into())),
                    ..Default::default()
                },
                "--model",
                "Model",
                "The grok-build session type does not take a model.",
            ),
            (
                TemplateFields {
                    agent: Some(LaunchHarness::Bash),
                    permissions: Some(Some(LaunchPermission::SmartApprove)),
                    ..Default::default()
                },
                "--permissions",
                "Permissions",
                "The bash session type does not offer the smart_approve permission mode.",
            ),
            (
                TemplateFields {
                    prompt: Some("bad\0prompt".into()),
                    ..Default::default()
                },
                "--prompt/--prompt-file",
                "Initial prompt",
                "An initial prompt cannot contain control characters other than newline and tab.",
            ),
        ] {
            let stored = [template("work", fields.clone())];
            let refusal = |names: &[String], edits: &TemplateFields| {
                message(resolve(&stored, names, edits, &[], &[], false, false).unwrap_err())
            };
            assert_eq!(refusal(&[], &fields), format!("{flag}: {sentence}"));
            assert_eq!(
                refusal(&["work".into()], &TemplateFields::default()),
                format!("Template \"work\" was not applied. {field}: {sentence}")
            );
        }
    }

    /// Spec: name an unknown template, a refused template and its field,
    /// or the flag at fault, including a recipe's folder and an unknown recipe.
    /// A spawn whose destination is a fresh GitHub checkout is refused, as is a
    /// template that sets a host on a spawn.
    ///
    /// Why: these are `CONTRACT/agent-cli-launch.md`'s CLI refusals. Each names what to change,
    /// because the caller is an agent that can only act on the message.
    #[farhelm_testtrace::test]
    fn refusals_name_the_template_or_flag_at_fault() {
        let stored = [
            template(
                "runner",
                TemplateFields {
                    kind: Some(LauncherKind::Command),
                    command: Some("sh".to_string()),
                    yolo: Some(false),
                    ..Default::default()
                },
            ),
            template(
                "checkout",
                TemplateFields {
                    agent: Some(LaunchHarness::Claude),
                    destination: Some(TemplateDestination::Github("o/r".to_string())),
                    ..Default::default()
                },
            ),
            template(
                "elsewhere",
                TemplateFields {
                    host: Some("install-2".to_string()),
                    ..Default::default()
                },
            ),
        ];
        let unknown = resolve(
            &stored,
            &["nope".to_string()],
            &TemplateFields::default(),
            &[],
            &[],
            false,
            false,
        );
        assert!(message(unknown.unwrap_err()).contains("no template is named \"nope\""));

        let flag = resolve(
            &stored,
            &["runner".to_string()],
            &TemplateFields {
                model: Some(Some("x".to_string())),
                destination: folder("/w"),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        );
        let flag = message(flag.unwrap_err());
        assert_eq!(
            flag,
            "--model is for --agent launches. A template selected a command launch. \
             To use --model, leave out the command template (--template)"
        );

        let in_recipe = |recipe: &str, destination| {
            let refusal = resolve_placed(
                &stored,
                &[],
                &TemplateFields {
                    target: Some(farhelm_proto::LaunchTarget::Environment {
                        recipe: recipe.to_string(),
                        place: farhelm_proto::Place::TensorlakeAccount,
                    }),
                    destination,
                    ..Default::default()
                },
                &Placement {
                    known_hosts: &[],
                    known_recipes: &["dev".to_string()],
                    known_places: &[farhelm_proto::Place::TensorlakeAccount],
                    custom_agents: &[],
                },
                false,
            );
            message(refusal.unwrap_err())
        };
        let away_from_home = in_recipe("dev", folder("/w"));
        assert!(
            away_from_home.starts_with("--cwd: Use the literal '~'"),
            "{away_from_home}"
        );
        let unknown_recipe = in_recipe("nope", None);
        assert_eq!(unknown_recipe, "--recipe: Recipe \"nope\" is unavailable.");

        let checkout = resolve(
            &stored,
            &["checkout".to_string()],
            &TemplateFields::default(),
            &[],
            &[],
            false,
            false,
        );
        assert_eq!(checkout.unwrap().github_repo.as_deref(), Some("o/r"));
        let spawned_checkout = resolve(
            &stored,
            &["checkout".to_string()],
            &TemplateFields::default(),
            &[],
            &[],
            true,
            false,
        );
        assert!(
            message(spawned_checkout.unwrap_err())
                .contains("spawn cannot create a managed checkout")
        );
        let overridden = resolve(
            &stored,
            &["checkout".to_string()],
            &TemplateFields {
                destination: folder("/w"),
                ..Default::default()
            },
            &[],
            &[],
            false,
            false,
        );
        assert!(
            overridden.is_ok(),
            "an explicit --cwd replaces the checkout"
        );

        let hosts = ["install-2".to_string()];
        let spawned = resolve(
            &stored,
            &["elsewhere".to_string()],
            &TemplateFields::default(),
            &hosts,
            &[],
            true,
            false,
        );
        let advice = message(spawned.unwrap_err());
        assert!(advice.contains("farhelm agent create --host"), "{advice}");
        let created = resolve(
            &stored,
            &["elsewhere".to_string(), "runner".to_string()],
            &TemplateFields {
                destination: folder("/w"),
                ..Default::default()
            },
            &hosts,
            &[],
            false,
            false,
        )
        .unwrap();
        assert_eq!(created.template_host.as_deref(), Some("install-2"));
    }
}
