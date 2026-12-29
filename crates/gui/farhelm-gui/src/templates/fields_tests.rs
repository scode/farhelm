//! Tests of the template editor's model, without a window: which fields a switch offers, adding and removing them,
//! why a draft refuses saving, the name rules, and Duplicate's suggested name.
//!
//! The oracle is `CONTRACT/templates.md` and the old editor's model tests in `list/templates.rs` at reference
//! commit `24bc0580`. The editor saves its whole draft over the stored template (last write wins), so a field that
//! silently changes meaning between loading and saving would be written back wrong; these rules are pinned here rather
//! than only through the view.

use farhelm_proto::launcher::{
    EFFORT_ORDER, LaunchCatalogModel, LaunchTemplate, LauncherKind, TemplateDestination,
    TemplateFields, TemplateNameKind,
};
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission};

use super::fields::{
    Draft, Field, duplicate_name, effort_options, name_refusal, permission_options, taken_refusal,
};

impl Draft {
    /// Compare the words a screen reader gets, including escapes, without
    /// depending on how many runs the renderer puts in the sentence.
    fn refusal_words(&self, catalog: Option<&[LaunchCatalogModel]>) -> Option<String> {
        self.refusal(catalog)
            .map(|line| line.accessible_name().to_string())
    }
}

fn agent_fields(agent: Option<LaunchHarness>) -> TemplateFields {
    TemplateFields {
        kind: Some(LauncherKind::Agent),
        agent,
        ..TemplateFields::default()
    }
}

/// Pi is the fixture for an agent type that takes no initial prompt and offers only YOLO, so no Approvals field. Tests
/// that lean on that call this first, so a change to Pi's capabilities fails here as a stale premise rather than as a
/// behavior regression.
fn assert_pi_premise() {
    assert!(
        !LaunchHarness::Pi.supports_initial_prompt(false) && LaunchHarness::Pi.offers_only_yolo(),
        "premise: Pi takes no initial prompt and offers only YOLO"
    );
}

fn draft(fields: TemplateFields) -> Draft {
    Draft {
        name: "t".into(),
        fields,
        wrapper_input: None,
    }
}

/// Presence is what a template applies, whatever the value: a reset, an empty text and a false YOLO answer are all
/// set fields, and adding one never chooses another field on the user's behalf (a model adds no agent type).
#[test]
fn presence_decides_and_adding_chooses_nothing_else() {
    let mut fields = agent_fields(None);
    for field in [
        Field::Model,
        Field::Effort,
        Field::Permissions,
        Field::Wrapper,
    ] {
        assert!(!field.is_set(&fields));
        field.add(&mut fields);
        assert!(field.is_set(&fields), "{field:?} is set once added");
    }
    assert_eq!(fields.model, Some(None), "a model starts as the reset");
    assert_eq!(fields.agent, None, "adding a model chose no agent type");
    let mut command = TemplateFields {
        kind: Some(LauncherKind::Command),
        ..TemplateFields::default()
    };
    Field::Yolo.add(&mut command);
    assert_eq!(command.yolo, Some(false));
    assert!(
        Field::Yolo.is_set(&command),
        "a false answer is a set field"
    );
}

/// A new Agent field must start on a real choice on either tab. The first serialized agent
/// is still readable for old templates and can no longer supply that default.
#[test]
fn adding_an_agent_field_never_picks_a_retired_identity() {
    for kind in [LauncherKind::Agent, LauncherKind::Command] {
        let mut fields = TemplateFields {
            kind: Some(kind),
            ..TemplateFields::default()
        };
        Field::Agent.add(&mut fields);
        let agent = fields.agent.unwrap();
        assert!(LaunchHarness::BUILT_INS.contains(&agent));
        assert!(!agent.is_retired());
        assert!(kind != LauncherKind::Command || agent.declarable_by_command());
        assert!(Field::Agent.refusal(&fields, &[]).is_none());
    }
}

/// A session name owns its kind: adding it starts on base (no stored kind), and removing it takes a fixed kind with it,
/// so adding it back cannot revive a kind the user no longer sees (R-2FT2A: "adding starts on base"; "Removing the name
/// field removes its kind").
#[test]
fn a_session_name_owns_its_kind() {
    let mut fields = TemplateFields {
        name: Some("review".into()),
        name_kind: Some(TemplateNameKind::Fixed),
        ..TemplateFields::default()
    };
    Field::Name.remove(&mut fields);
    assert_eq!((fields.name.as_deref(), fields.name_kind), (None, None));
    Field::Name.add(&mut fields);
    assert_eq!((fields.name.as_deref(), fields.name_kind), (Some(""), None));
}

/// Removing Approvals takes the custom words that belong to them, so a later Custom choice cannot pick up stale words.
#[test]
fn removing_approvals_takes_their_custom_words() {
    let mut fields = TemplateFields {
        permissions: Some(Some(LaunchPermission::Custom)),
        permission_flags: Some(vec!["--sandbox".into()]),
        ..agent_fields(Some(LaunchHarness::Codex))
    };
    Field::Permissions.remove(&mut fields);
    assert_eq!((fields.permissions, fields.permission_flags), (None, None));
}

/// R-867CZ: "don't switch offers only host, destination and session name"; Command offers the command's fields; Agent
/// offers the agent's, narrowed by the agent type's capabilities (Pi takes no initial prompt and offers only YOLO, so
/// no Approvals), and every agent-launch choice with no agent type. A retired container field is never offered.
#[test]
fn the_switch_and_agent_decide_what_is_offered() {
    let offered = |fields: &TemplateFields| -> Vec<Field> {
        Field::ALL
            .into_iter()
            .filter(|field| field.offered(fields))
            .collect()
    };
    assert_eq!(
        offered(&TemplateFields::default()),
        vec![Field::Host, Field::Destination, Field::Name]
    );
    assert_eq!(
        offered(&TemplateFields {
            kind: Some(LauncherKind::Command),
            ..TemplateFields::default()
        }),
        vec![
            Field::Command,
            Field::Yolo,
            Field::Agent,
            Field::Resume,
            Field::Host,
            Field::Destination,
            Field::Name
        ]
    );
    let any_agent = offered(&agent_fields(None));
    for field in [
        Field::Model,
        Field::Effort,
        Field::Permissions,
        Field::Wrapper,
        Field::Prompt,
    ] {
        assert!(any_agent.contains(&field), "{field:?} with no agent type");
    }
    assert_pi_premise();
    let pi = offered(&agent_fields(Some(LaunchHarness::Pi)));
    assert!(
        !pi.contains(&Field::Prompt) && !pi.contains(&Field::Permissions),
        "{pi:?}"
    );
    assert!(!any_agent.contains(&Field::Container));
}

/// An incompatible field stays visible and refuses saving until corrected or removed (R-BKGDB), naming the field.
/// A template with a model for Grok Build used to save and was then refused at every launch. A model no catalog
/// lists saves for an agent type that offers a model choice, and for an Agent template without an agent type,
/// which another template may supply (R-5EZHH). Any model, Default included, is refused for Grok Build and on
/// a Command template. With a retired agent type the
/// refusal is the agent row's, since the model may fit its replacement.
#[test]
fn incompatible_fields_refuse_saving_but_unknown_model_ids_fit() {
    let switched = draft(TemplateFields {
        kind: Some(LauncherKind::Command),
        command: Some("make".into()),
        effort: Some(Some(LaunchEffort::High.into())),
        ..TemplateFields::default()
    });
    assert_eq!(
        switched.refusal_words(None).as_deref(),
        Some("Effort: doesn't apply to this launch mode or agent. Remove it to save.")
    );
    let custom_model = draft(TemplateFields {
        model: Some(Some("not-in-any-catalog".into())),
        ..agent_fields(Some(LaunchHarness::Claude))
    });
    assert_eq!(custom_model.refusal_words(Some(&[])), None);
    let effort = draft(TemplateFields {
        effort: Some(None),
        ..agent_fields(Some(LaunchHarness::GrokBuild))
    });
    assert!(!LaunchHarness::GrokBuild.offers_effort());
    assert!(effort.refusal_words(None).unwrap().starts_with("Effort: "));
    assert!(
        !LaunchHarness::GrokBuild.offers_model(),
        "premise: Grok Build 2.x has no model choice"
    );
    for model in [Some("grok-anything".to_owned()), None] {
        let with_model = |fields| {
            draft(TemplateFields {
                model: Some(model.clone()),
                ..fields
            })
        };
        let unfit = "Model: doesn't apply to this launch mode or agent. Remove it to save.";
        assert_eq!(
            with_model(agent_fields(Some(LaunchHarness::GrokBuild)))
                .refusal_words(None)
                .as_deref(),
            Some(unfit),
            "{model:?} for an agent type without a model choice"
        );
        assert_eq!(
            with_model(TemplateFields {
                kind: Some(LauncherKind::Command),
                ..TemplateFields::default()
            })
            .refusal_words(None)
            .as_deref(),
            Some(unfit),
            "{model:?} on a Command template"
        );
        assert_eq!(
            with_model(agent_fields(None)).refusal_words(None),
            None,
            "{model:?} without an agent type"
        );
        assert!(
            with_model(agent_fields(Some(LaunchHarness::Grok)))
                .refusal_words(None)
                .is_some_and(|reason| reason.starts_with("Agent type: ")),
            "{model:?} with a retired agent type is refused for the agent"
        );
        assert_eq!(
            Field::Model.refusal(
                &with_model(agent_fields(Some(LaunchHarness::Grok))).fields,
                &[]
            ),
            None,
            "and the model's own row leaves it to the agent's"
        );
    }
    assert_pi_premise();
    let prompt = draft(TemplateFields {
        prompt: Some("hello".into()),
        ..agent_fields(Some(LaunchHarness::Pi))
    });
    assert!(
        prompt
            .refusal_words(None)
            .unwrap()
            .starts_with("Initial prompt: ")
    );
    let pi_yolo = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::Guarded)),
        ..agent_fields(Some(LaunchHarness::Pi))
    });
    assert!(
        pi_yolo
            .refusal_words(None)
            .is_some_and(|reason| reason.starts_with("Approvals: ")),
        "Pi offers no Approvals field at all"
    );
}

/// A Command template switched to Agent keeps its command, which comes before the agent in row order.
/// Save must still ask for the retired agent's replacement first, even with a malformed wrapper (R-V8RAK).
#[test]
fn a_retired_agent_precedes_mode_and_wrapper_refusals() {
    let agent = LaunchHarness::Grok;
    let retired = agent.require_offered().unwrap_err();
    let mut edit = draft(TemplateFields {
        command: Some("run".into()),
        ..agent_fields(Some(agent))
    });
    let expected = format!("Agent type: {retired}");
    assert_eq!(edit.refusal_words(None).as_deref(), Some(expected.as_str()));
    edit.fields.wrapper_prefix = Some(None);
    edit.wrapper_input = Some("env 'open".into());
    assert_eq!(edit.refusal_words(None).as_deref(), Some(expected.as_str()));
    edit.fields.agent = Some(LaunchHarness::Codex);
    edit.wrapper_input = None;
    assert!(edit.refusal_words(None).unwrap().starts_with("Command: "));
}

/// The catalog can rule out a current model only for a known agent. Without either input a refusal would
/// block saving a partial template, or a save during a failed catalog read, without evidence of a mismatch.
#[test]
fn model_ownership_needs_a_catalog_and_an_agent() {
    let catalog = [LaunchCatalogModel {
        id: "codex-only".into(),
        family: "only".into(),
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: vec![],
    }];
    let mut partial = draft(TemplateFields {
        model: Some(Some(" codex-only ".into())),
        ..agent_fields(None)
    });
    assert_eq!(partial.refusal_words(Some(&catalog)), None);
    partial.fields.agent = Some(LaunchHarness::Claude);
    assert_eq!(partial.refusal_words(None), None);
    let reason = partial.refusal_words(Some(&catalog)).unwrap();
    assert!(
        reason.starts_with("Model: ") && reason.contains("Switch to Codex"),
        "{reason}"
    );
    assert!(!reason.contains("codex-only"));
    partial.fields.model = Some(Some("unknown".into()));
    assert_eq!(partial.refusal_words(Some(&catalog)), None);
    partial.fields.agent = None;
    partial.fields.model = Some(Some("   ".into()));
    assert!(
        partial
            .refusal_words(None)
            .unwrap()
            .starts_with("Model: enter a model ID")
    );
    partial.fields.model = Some(None);
    assert_eq!(
        partial.refusal_words(None),
        None,
        "an explicit default still fits"
    );
}

/// A freshly added folder needs a value only on Save. Once filled, the row has enough information to
/// explain an unsupported home shorthand without revealing any of the stored path.
#[test]
fn an_empty_folder_waits_for_save_but_a_named_home_marks_the_row() {
    let mut edit = Draft::default();
    Field::Destination.add(&mut edit.fields);
    let issues = farhelm_proto::launcher::check_template_save_values(&edit.fields, None);
    assert_eq!(Field::Destination.refusal(&edit.fields, &issues), None);
    assert_eq!(
        edit.refusal_words(None).as_deref(),
        Some("Enter a destination, or remove this field")
    );
    edit.fields.destination = Some(TemplateDestination::Folder("~someone/work".into()));
    let issues = farhelm_proto::launcher::check_template_save_values(&edit.fields, None);
    let reason = Field::Destination.refusal(&edit.fields, &issues).unwrap();
    assert!(
        reason.contains("~user isn't supported") && !reason.contains("someone"),
        "{reason}"
    );
    assert_eq!(
        edit.refusal_words(None),
        Some(format!("Destination: {reason}"))
    );
}

/// Why: the editor used to refuse only a shell on a Command template, so a template switched from Agent to Command
/// with Antigravity (Farhelm) saved and then failed on every application (R-BKGDB, R-MDN9D). Specified: on the Command
/// switch, Bash, Zsh and Antigravity (Farhelm) refuse saving on the agent type row with the reason from
/// `command_agent_refusal`. On the Agent switch they fit, and an agent a command may declare fits the Command switch.
#[test]
fn a_command_template_refuses_an_agent_no_command_may_declare() {
    let command = |agent| {
        draft(TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(agent),
            ..TemplateFields::default()
        })
    };
    for agent in [
        LaunchHarness::Bash,
        LaunchHarness::Zsh,
        LaunchHarness::AntigravityAcp,
    ] {
        let reason = farhelm_proto::launcher::command_agent_refusal(agent).unwrap();
        assert_eq!(
            command(agent).refusal_words(None),
            Some(format!("Agent type: {reason}"))
        );
        assert_eq!(draft(agent_fields(Some(agent))).refusal_words(None), None);
    }
    assert_eq!(
        command(LaunchHarness::Antigravity).refusal_words(None),
        None
    );
}

/// Text that is not `owner/repo` can never become a checkout, so Save refuses it in application's words (R-6BFEX). Why:
/// a pasted web address or a missing owner used to save silently, and every later launch from the template was refused.
/// Specified: a repository without an owner, one given as a URL, and one with an invisible character are refused, the
/// last with that character escaped; a valid one saves; an empty one keeps the sentence every empty text has; a folder
/// gets the folder check even when its name looks like a repository missing its owner.
#[test]
fn a_repository_that_does_not_parse_refuses_saving() {
    let refusal = |destination| {
        draft(TemplateFields {
            destination: Some(destination),
            ..agent_fields(None)
        })
        .refusal_words(None)
    };
    let github = |text: &str| refusal(TemplateDestination::Github(text.into()));
    assert_eq!(
        github("project").as_deref(),
        Some("Destination: \"project\" is not a GitHub repository (expected owner/repo).")
    );
    assert_eq!(
        github("https://github.com/acme/project").as_deref(),
        Some(
            "Destination: \"https://github.com/acme/project\" is not a GitHub repository \
             (use owner/repo without a URL or branch)."
        )
    );
    assert_eq!(
        github("acme/pro\u{202E}ject").as_deref(),
        Some(
            "Destination: \"acme/pro<U+202E>ject\" is not a GitHub repository \
             (use owner/repo without a URL or branch)."
        )
    );
    assert_eq!(github("acme/project"), None);
    assert_eq!(
        github("").as_deref(),
        Some("Enter a destination, or remove this field")
    );
    assert_eq!(
        refusal(TemplateDestination::Folder("/project".into())),
        None
    );
    assert_eq!(
        refusal(TemplateDestination::Folder("project".into())).as_deref(),
        Some("Destination: start the folder path with / or ~/, or use ~ for home.")
    );
}

/// A new environment saves only with a recipe, and with no folder but its home. Why: application refuses the other
/// templates whatever launcher they meet (R-43XN2), so one that saved could never be used, and the user would learn it
/// only at the launch. Specified, for a container's target and for an older template that stores only a recipe name:
/// without a recipe, the draft refuses in Save as template's words; with one, a folder refuses on the Destination row
/// until it is `~` or a repository; the same folder without a new environment is saveable.
#[test]
fn a_new_environment_needs_a_recipe_and_its_own_home() {
    let container = |recipe: &str| TemplateFields {
        target: Some(farhelm_proto::LaunchTarget::Environment {
            recipe: recipe.into(),
            place: farhelm_proto::Place::PodmanHost(2),
        }),
        ..agent_fields(None)
    };
    let recipe_only = |recipe: &str| TemplateFields {
        recipe: Some(recipe.into()),
        ..agent_fields(None)
    };
    let folder = |text: &str| Some(TemplateDestination::Folder(text.into()));
    let refusal = |fields: TemplateFields, destination: Option<TemplateDestination>| {
        draft(TemplateFields {
            destination,
            ..fields
        })
        .refusal_words(None)
    };
    assert_eq!(refusal(agent_fields(None), folder("/src/project")), None);
    for (fields, noun) in [
        (&container as &dyn Fn(&str) -> TemplateFields, "container"),
        (&recipe_only, "sandbox"),
    ] {
        assert_eq!(
            refusal(fields(""), None),
            Some(format!(
                "Choose a recipe to save the new {noun} in the template."
            ))
        );
        assert_eq!(refusal(fields("web"), None), None, "{noun}");
        let refused = refusal(fields("web"), folder("/src/project")).expect("a refusal");
        let reason = format!("Destination: a new {noun} always starts in its own home folder.");
        assert!(refused.starts_with(&reason), "{refused}");
        assert_eq!(refusal(fields("web"), folder("~")), None, "{noun}");
        let checkout = Some(TemplateDestination::Github("acme/bar".into()));
        assert_eq!(refusal(fields("web"), checkout), None, "{noun}");
    }
}

/// An explicit permission the agent offers stays saveable even when it is that agent's default, and with no agent type
/// every permission is offered, since another template may supply the agent.
#[test]
fn explicit_permissions_stay_saveable_and_partial_templates_offer_all() {
    assert!(
        LaunchHarness::Codex.offers_permission(LaunchPermission::Guarded),
        "premise: Codex offers Guarded"
    );
    let codex = permission_options(Some(LaunchHarness::Codex));
    assert!(
        codex
            .iter()
            .any(|(value, _)| *value == Some(LaunchPermission::Guarded))
    );
    assert_eq!(codex[0].0, None, "the reset comes first");
    assert!(codex[0].1.ends_with("(reset to default)"), "{:?}", codex[0]);
    let any = permission_options(None);
    assert_eq!(any.len(), LaunchPermission::ALL.len() + 1);
    let explicit = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::Guarded)),
        ..agent_fields(Some(LaunchHarness::Codex))
    });
    assert_eq!(explicit.refusal_words(None), None);
}

/// Effort choices follow the agent type and model in a catalog that was read; before one is read, or with no agent
/// type, every effort is offered, so nothing is refused for lack of a catalog.
#[test]
fn effort_choices_follow_a_read_catalog_only() {
    let catalog = vec![LaunchCatalogModel {
        id: "gpt-6-luna".into(),
        family: "luna".into(),
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: vec![LaunchEffort::Low],
    }];
    let fields = TemplateFields {
        model: Some(Some("gpt-6-luna".into())),
        effort: Some(Some(LaunchEffort::High.into())),
        ..agent_fields(Some(LaunchHarness::Codex))
    };
    let read = effort_options(&fields, Some(&catalog));
    assert_eq!(
        read.iter().map(|(value, _)| *value).collect::<Vec<_>>(),
        vec![None, Some(LaunchEffort::Low)]
    );
    assert_eq!(effort_options(&fields, None).len(), 1 + EFFORT_ORDER.len());
    assert_eq!(
        effort_options(&fields, Some(&[])),
        effort_options(&fields, None)
    );
    assert!(
        draft(fields.clone()).refusal_words(Some(&catalog)).is_some_and(
            |reason| reason.starts_with("Effort: this agent or model doesn't support")
        )
    );
    assert_eq!(
        draft(fields).refusal_words(None),
        None,
        "no catalog, no catalog-based refusal"
    );
}

/// A present text left empty refuses saving with the old wording, and a wrapper prefix that does not parse refuses
/// with the parser's own reason; neither is silently dropped from the saved template.
#[test]
fn unfinished_text_refuses_saving() {
    let empty_command = draft(TemplateFields {
        kind: Some(LauncherKind::Command),
        command: Some(String::new()),
        ..TemplateFields::default()
    });
    assert_eq!(
        empty_command.refusal_words(None).as_deref(),
        Some("Enter a command, or remove this field")
    );
    let empty_host = draft(TemplateFields {
        host: Some(String::new()),
        ..TemplateFields::default()
    });
    assert_eq!(
        empty_host.refusal_words(None).as_deref(),
        Some("Choose a host, or remove this field")
    );
    let mut quote = draft(agent_fields(Some(LaunchHarness::Codex)));
    quote.fields.wrapper_prefix = Some(None);
    quote.wrapper_input = Some("env 'open".into());
    let reason = quote.refusal_words(None).unwrap();
    assert!(
        reason.chars().next().is_some_and(char::is_uppercase),
        "{reason}"
    );
}

/// A template from before the switch existed opens with the switch its fields imply, in the draft only, and an older
/// template's workspace-trust field is dropped; either makes the draft differ from the stored template, so saving
/// stores the switch and drops the trust (R-867CZ, R-5YPHQ).
#[test]
fn opening_infers_the_switch_and_drops_trust_in_the_draft() {
    let stored = LaunchTemplate {
        name: "legacy".into(),
        fields: TemplateFields {
            command: Some("make dev".into()),
            workspace_trust: Some(Some(true)),
            ..TemplateFields::default()
        },
    };
    let opened = Draft::from_template(&stored);
    assert_eq!(opened.fields.kind, Some(LauncherKind::Command));
    assert_eq!(opened.fields.workspace_trust, None);
    assert_ne!(
        opened.template(),
        stored,
        "the draft is unsaved against the stored template"
    );
    let placement_only = LaunchTemplate {
        name: "place".into(),
        fields: TemplateFields {
            destination: Some(TemplateDestination::Folder("/src".into())),
            ..TemplateFields::default()
        },
    };
    assert_eq!(
        Draft::from_template(&placement_only).fields.kind,
        None,
        "placement alone implies no switch"
    );
}

/// A loaded value with characters that change how its text reads makes the field read-only, shown escaped; an initial
/// prompt keeps newline, tab and ordinary emoji editable, while invisible formatting or a selector outside an emoji
/// makes it read-only too.
#[test]
fn unsafe_text_makes_a_field_read_only() {
    let fields = TemplateFields {
        name: Some("a\u{200B}b".into()),
        prompt: Some("line one\n\tline two \u{2764}\u{fe0f}".into()),
        model: Some(Some("m\u{7}".into())),
        ..agent_fields(None)
    };
    assert!(Field::Name.read_only(&fields));
    assert!(
        !Field::Prompt.read_only(&fields),
        "newline, tab and an emoji's own selector stay editable"
    );
    assert!(Field::Model.read_only(&fields));
    for hidden in ["hidden\u{202E}text", "line one\nrm\u{fe0f}"] {
        let formatted = TemplateFields {
            prompt: Some(hidden.into()),
            ..fields.clone()
        };
        assert!(Field::Prompt.read_only(&formatted), "{hidden:?}");
    }
}

/// A retired containerized field is shown so it can be removed, refuses saving with the retired reason, and is never
/// offered for adding.
#[test]
fn a_retired_container_field_refuses_until_removed() {
    let fields = TemplateFields {
        container: Some(None),
        ..agent_fields(Some(LaunchHarness::Claude))
    };
    assert!(Field::Container.is_set(&fields));
    assert!(!Field::Container.offered(&fields));
    assert_eq!(
        draft(fields).refusal_words(None),
        Some(format!(
            "Containerized: {}",
            farhelm_proto::RETIRED_CONTAINER_REASON
        ))
    );
}

/// Saving under the template's own name never checks the name (a stored name with a space or a slash keeps saving); a
/// new or renamed name refuses whitespace, `/` and `\` (R-G1759) and a name another template has, and cannot be proven
/// free while the helm could not read its templates.
#[test]
fn new_and_renamed_names_must_be_free_and_unspaced() {
    let names = ["my codex", "review", "web/api"];
    for stored in ["my codex", "web/api"] {
        assert_eq!(name_refusal(Some(stored), stored, Some(&names)), None);
    }
    for separated in ["web/new", "web\\new"] {
        assert_eq!(
            name_refusal(Some("web/api"), separated, Some(&names))
                .map(|reason| reason.accessible_name())
                .as_deref(),
            Some("A new template name cannot contain / or \\"),
            "{separated:?}"
        );
    }
    assert!(
        name_refusal(Some("review"), "my codex", Some(&names))
            .is_some_and(|reason| reason.accessible_name().contains("whitespace"))
    );
    assert_eq!(
        name_refusal(None, "review", Some(&names))
            .map(|reason| reason.accessible_name())
            .as_deref(),
        Some("A template named \"review\" already exists. Edit that one or choose another name.")
    );
    assert_eq!(name_refusal(None, "fresh", Some(&names)), None);
    assert!(name_refusal(None, "fresh", None).is_some_and(|reason| {
        reason
            .accessible_name()
            .contains("Couldn't load the template list")
    }));
}

/// Duplicate suggests `<name>-copy`, then `-copy-2` and so on until free, with whitespace, `/` and `\` replaced by `-`,
/// cut to fit the helm's 128-byte name limit at a character boundary.
#[test]
fn duplicate_names_are_free_unspaced_and_fit_the_limit() {
    assert_eq!(duplicate_name("review", &["review"]), "review-copy");
    assert_eq!(
        duplicate_name("review", &["review", "review-copy"]),
        "review-copy-2"
    );
    assert_eq!(duplicate_name("my codex", &[]), "my-codex-copy");
    assert_eq!(duplicate_name("web/api", &[]), "web-api-copy");
    assert_eq!(duplicate_name("web\\api", &[]), "web-api-copy");
    let long = "é".repeat(80);
    let copy = duplicate_name(&long, &[]);
    assert!(
        copy.len() <= farhelm_proto::launcher::TEMPLATE_NAME_CAP,
        "{}",
        copy.len()
    );
    assert!(copy.ends_with("-copy"));
}

/// Approvals are narrowed to what the agent type offers: changing the agent keeps the stored choice, visible, and
/// refuses saving until it is reset or removed, so one agent's approval vocabulary never leaks into another agent's
/// template (R-BKGDB: "Incompatible template fields stay visible and prevent saving until corrected or removed").
/// Ported from the old `agent_changes_flag_approvals_but_keep_arbitrary_models`.
#[test]
fn changing_the_agent_flags_approvals_it_does_not_offer() {
    assert!(
        LaunchHarness::Goose.offers_permission(LaunchPermission::SmartApprove)
            && !LaunchHarness::Claude.offers_permission(LaunchPermission::SmartApprove),
        "premise: Goose offers SmartApprove and Claude does not"
    );
    let mut goose = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::SmartApprove)),
        ..agent_fields(Some(LaunchHarness::Goose))
    });
    assert_eq!(goose.refusal_words(None), None);
    goose.fields.agent = Some(LaunchHarness::Claude);
    assert_eq!(
        goose.refusal_words(None).as_deref(),
        Some("Approvals: this agent doesn't support this approval mode. Change or remove it.")
    );
    assert_eq!(
        goose.fields.permissions,
        Some(Some(LaunchPermission::SmartApprove)),
        "the stored choice stays until the user changes it"
    );
    goose.fields.permissions = Some(None);
    assert_eq!(
        goose.refusal_words(None),
        None,
        "the reset fits every agent"
    );
    assert_eq!(
        permission_options(Some(LaunchHarness::Claude)),
        vec![
            (
                None,
                "Guarded · Claude auto mode (reset to default)".to_owned()
            ),
            (
                Some(LaunchPermission::Guarded),
                "Guarded · Claude auto mode".to_owned()
            ),
            (Some(LaunchPermission::Yolo), "YOLO".to_owned()),
            (Some(LaunchPermission::Custom), "Custom".to_owned()),
        ]
    );
    let omp: Vec<_> = permission_options(Some(LaunchHarness::Omp))
        .into_iter()
        .map(|(value, _)| value)
        .collect();
    assert!(omp.contains(&Some(LaunchPermission::Approve)));
    assert!(!omp.contains(&Some(LaunchPermission::SmartApprove)));
}

/// Custom words belong to the Custom choice: Custom without words, or words under another choice, refuse saving with
/// the shared rule's reason, the one the helm applies at every admission path.
#[test]
fn custom_words_must_match_their_choice() {
    assert!(
        LaunchHarness::Codex.offers_permission(LaunchPermission::Custom),
        "premise: Codex offers Custom"
    );
    let custom_without_words = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::Custom)),
        ..agent_fields(Some(LaunchHarness::Codex))
    });
    assert_eq!(
        custom_without_words.refusal_words(None).as_deref(),
        Some("Custom permissions need permission flags")
    );
    let stray_words = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::Guarded)),
        permission_flags: Some(vec!["--sandbox".into()]),
        ..agent_fields(Some(LaunchHarness::Codex))
    });
    assert_eq!(
        stray_words.refusal_words(None).as_deref(),
        Some("Permission flags are only allowed with custom permissions")
    );
    let custom = draft(TemplateFields {
        permissions: Some(Some(LaunchPermission::Custom)),
        permission_flags: Some(vec!["--sandbox".into()]),
        ..agent_fields(Some(LaunchHarness::Codex))
    });
    assert_eq!(custom.refusal_words(None), None);
}

/// A wrapper text that parses but has not reached the fields yet refuses with its own wording rather than saving the
/// stale word list.
#[test]
fn a_wrapper_text_not_yet_written_refuses() {
    let mut pending = draft(agent_fields(Some(LaunchHarness::Codex)));
    pending.fields.wrapper_prefix = Some(None);
    pending.wrapper_input = Some("env A=1".into());
    assert_eq!(
        pending.refusal_words(None).as_deref(),
        Some("Wrapper prefix changed while saving. Review it and try again.")
    );
}

/// Every single-line text field shares one read-only boundary, so a model, folder, repository, command or session name
/// cannot hide characters the inputs would show wrongly or lose; a line break counts in all of them, and so does a
/// selector that belongs to no emoji (R-07RYQ). Ordinary Unicode, an emoji with its own selector, a keycap, the literal
/// escape text, an empty value, a reset and an absent field stay editable. Ported from the old
/// `unsafe_editor_values_require_read_only_escaped_display`, without its escaped strings, which the view draws.
#[test]
fn single_line_fields_share_the_read_only_boundary() {
    let single_line = [
        Field::Name,
        Field::Model,
        Field::Destination,
        Field::Command,
        Field::Resume,
        Field::Wrapper,
    ];
    let with = |raw: &str, destination: fn(String) -> TemplateDestination| TemplateFields {
        name: Some(raw.into()),
        model: Some(Some(raw.into())),
        destination: Some(destination(raw.into())),
        command: Some(raw.into()),
        resume_command: Some(Some(raw.into())),
        wrapper_prefix: Some(Some(vec![raw.into()])),
        ..TemplateFields::default()
    };
    for raw in [
        "model\u{200b}",
        "/tmp/\u{202e}project",
        "first\r\nsecond",
        "a\nb",
        "/srv/app\u{fe0f}",
        "a\u{180b}b",
        "\u{2764}\u{fe0e}",
    ] {
        for destination in [TemplateDestination::Folder, TemplateDestination::Github] {
            let fields = with(raw, destination);
            for field in single_line {
                assert!(field.read_only(&fields), "{field:?} with {raw:?}");
            }
        }
    }
    for raw in [
        "",
        "ordinary model",
        "/tmp/项目",
        "literal<U+200B>",
        "\u{2764}\u{fe0f}",
        "step 1\u{fe0f}\u{20e3}",
    ] {
        let fields = with(raw, TemplateDestination::Folder);
        for field in single_line {
            assert!(!field.read_only(&fields), "{field:?} with {raw:?}");
        }
    }
    let reset = TemplateFields {
        model: Some(None),
        resume_command: Some(None),
        wrapper_prefix: Some(None),
        ..TemplateFields::default()
    };
    for field in single_line {
        assert!(
            !field.read_only(&TemplateFields::default()),
            "{field:?} absent"
        );
        assert!(!field.read_only(&reset), "{field:?} reset");
    }
}

/// Custom approvals' words share that boundary through the Approvals field, whose Custom box shows them: before
/// 2026-12-13 the box drew stored words as typed, so a hidden character an agent wrote into a template's flags stayed
/// hidden in the one place a person reviews them (R-FFS9P, R-07RYQ). Specified: a word holding invisible formatting, a
/// direction override, a selector outside an emoji or a line break makes Approvals read-only while Custom is chosen;
/// the same words beside another choice, which no box shows, leave it editable, as do ordinary words, an emoji with its
/// own selector, the literal escape text and no words.
#[test]
fn custom_words_with_hidden_characters_make_approvals_read_only() {
    let with = |permission: LaunchPermission, words: &[&str]| TemplateFields {
        permissions: Some(Some(permission)),
        permission_flags: Some(words.iter().map(|word| (*word).to_owned()).collect()),
        ..agent_fields(None)
    };
    for raw in ["ask\u{200b}me", "\u{202e}--yolo", "a\nb", "--safe\u{fe0f}"] {
        assert!(
            Field::Permissions.read_only(&with(LaunchPermission::Custom, &["--mode", raw])),
            "Custom with {raw:?}"
        );
        assert!(
            !Field::Permissions.read_only(&with(LaunchPermission::Guarded, &["--mode", raw])),
            "Guarded beside {raw:?}"
        );
    }
    for raw in ["ask me", "literal<U+200B>", "项目", "\u{2764}\u{fe0f}"] {
        assert!(
            !Field::Permissions.read_only(&with(LaunchPermission::Custom, &["--mode", raw])),
            "Custom with {raw:?}"
        );
    }
    let no_words = TemplateFields {
        permission_flags: None,
        ..with(LaunchPermission::Custom, &[])
    };
    assert!(
        !Field::Permissions.read_only(&no_words),
        "Custom without words"
    );
}

/// The Host field covers an older environment placement too, so a template carrying only a recipe shows a Host field
/// the user can remove, and removing it takes the recipe and target with it rather than leaving a placement the editor
/// no longer shows.
#[test]
fn the_host_field_covers_and_removes_a_placement() {
    let mut recipe_only = TemplateFields {
        recipe: Some("rust".into()),
        ..TemplateFields::default()
    };
    assert!(Field::Host.is_set(&recipe_only));
    Field::Host.remove(&mut recipe_only);
    assert_eq!(
        (recipe_only.host, recipe_only.recipe, recipe_only.target),
        (None, None, None)
    );
    let mut placed = TemplateFields {
        host: Some("build".into()),
        target: Some(farhelm_proto::LaunchTarget::Environment {
            recipe: "rust".into(),
            place: farhelm_proto::Place::TensorlakeAccount,
        }),
        ..TemplateFields::default()
    };
    Field::Host.remove(&mut placed);
    assert_eq!((placed.host, placed.target), (None, None));
}

/// A retired containerized field refuses saving only while present: removing it, the one thing the editor offers, makes
/// the draft saveable again.
#[test]
fn removing_a_retired_container_field_makes_the_draft_saveable() {
    let mut retired = draft(TemplateFields {
        container: Some(None),
        ..agent_fields(Some(LaunchHarness::Claude))
    });
    assert!(
        retired.refusal_words(None).is_some(),
        "premise: it refuses while present"
    );
    Field::Container.remove(&mut retired.fields);
    assert_eq!(retired.refusal_words(None), None);
}

/// A new template starts on the Agent switch with nothing set and no name, and that empty set of fields is saveable:
/// a template need not form a complete launch, and the name rules run separately at the save.
#[test]
fn a_new_template_starts_on_agent_with_nothing_set() {
    let new = Draft::default();
    assert_eq!(new.name, "");
    assert_eq!(new.fields.kind, Some(LauncherKind::Agent));
    assert_eq!(
        new.fields,
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            ..TemplateFields::default()
        },
        "nothing else is set, a session-name kind included"
    );
    assert_eq!(new.refusal_words(None), None);
}

/// Opening a template from before the switch existed infers the switch from its fields, in the draft only, so merely
/// looking at a template never rewrites it; the draft reads as unsaved exactly when a switch was inferred. An agent type
/// implies Agent, a YOLO answer or a resume command implies Command, and a name alone implies no switch. Ported from the
/// old `legacy_kind_is_inferred_without_changing_the_stored_template`.
#[test]
fn opening_infers_the_switch_from_each_field_kind() {
    for (fields, kind) in [
        (
            TemplateFields {
                agent: Some(LaunchHarness::Claude),
                ..TemplateFields::default()
            },
            Some(LauncherKind::Agent),
        ),
        (
            TemplateFields {
                yolo: Some(false),
                ..TemplateFields::default()
            },
            Some(LauncherKind::Command),
        ),
        (
            TemplateFields {
                resume_command: Some(None),
                ..TemplateFields::default()
            },
            Some(LauncherKind::Command),
        ),
        (
            TemplateFields {
                name: Some("review".into()),
                ..TemplateFields::default()
            },
            None,
        ),
    ] {
        let stored = LaunchTemplate {
            name: "legacy".into(),
            fields: fields.clone(),
        };
        let opened = Draft::from_template(&stored);
        assert_eq!(stored.fields, fields, "opening is not a write");
        assert_eq!(
            opened.fields,
            TemplateFields {
                kind,
                ..fields.clone()
            }
        );
        assert_eq!(opened.template() != stored, kind.is_some(), "{fields:?}");
    }
}

/// Saving the open template under its own name is never refused, not even while the template list could not be read:
/// the save replaces the template the user is editing, which is the point (last write wins). A rename onto another
/// template's name is refused like a new name.
#[test]
fn the_open_name_always_saves_and_a_rename_must_be_free() {
    let names = ["build", "review"];
    for listed in [Some(&names[..]), Some(&[][..]), None] {
        assert_eq!(
            name_refusal(Some("review"), "review", listed),
            None,
            "{listed:?}"
        );
    }
    assert_eq!(
        name_refusal(Some("build"), "review", Some(&names))
            .map(|reason| reason.accessible_name())
            .as_deref(),
        Some("A template named \"review\" already exists. Edit that one or choose another name.")
    );
}

/// Names from before the new-name rule keep their delete Undo: Undo restores the loaded copy under its old name and
/// checks only that no other template has taken it, never the new-name rule (R-G1759). Ported from the old
/// `historical_spaced_names_keep_save_and_delete_undo`; if the new-name rule crept into this check, deleting an old
/// template would silently lose its restoration.
#[test]
fn spaced_historical_names_keep_their_undo() {
    for name in [
        "old template",
        "old\u{a0}template",
        "old/template",
        "old\\template",
    ] {
        assert!(
            farhelm_proto::launcher::check_new_template_name(name).is_err(),
            "premise: {name:?} is refused as a new name"
        );
        assert_eq!(taken_refusal(name, Some(&[])), None);
        assert_eq!(
            name_refusal(Some(name), name, None),
            None,
            "and keeps saving"
        );
        assert!(taken_refusal(name, Some(&[name])).is_some(), "taken again");
        assert!(taken_refusal(name, None).is_some(), "unproven while unread");
    }
}

/// Duplicate's whitespace mapping covers Unicode whitespace too, so a copy of an old spaced name is always a valid new
/// name: the new-name rule it must pass refuses Unicode whitespace as well (R-G1759).
#[test]
fn duplicate_replaces_unicode_whitespace() {
    let copy = duplicate_name("my\u{a0}project name", &[]);
    assert_eq!(copy, "my-project-name-copy");
    assert!(farhelm_proto::launcher::check_new_template_name(&copy).is_ok());
}
