//! Tests of the model field's rules, ported from the old app's `launch_composer.rs` tests at reference commit
//! `24bc0580`.

use farhelm_proto::LaunchHarness;
use farhelm_proto::launcher::LaunchCatalogModel;

use super::model::{
    ModelEnterTarget, ModelOption, model_enter_target, model_options, owned_elsewhere_message,
};

/// A catalog with one Codex and one Claude model, both named "...-fast".
fn catalog() -> Vec<LaunchCatalogModel> {
    vec![
        LaunchCatalogModel {
            id: "codex-fast".into(),
            family: "codex-fast".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        },
        LaunchCatalogModel {
            id: "claude-fast".into(),
            family: "claude-fast".into(),
            latest: true,
            harness: LaunchHarness::Claude,
            efforts: vec![],
        },
    ]
}

fn model(id: &str, harness: LaunchHarness) -> ModelOption {
    ModelOption::Model {
        id: id.into(),
        harness,
        latest: true,
    }
}

/// An older known ID still picks its one agent when typed. With a different explicit agent, it keeps working as
/// that agent's custom ID. The older section is a display grouping and does not change either result.
#[test]
fn an_older_id_is_recognized_when_typed_without_reserving_its_spelling() {
    let older = LaunchCatalogModel {
        id: "codex-classic".into(),
        family: "codex-fast".into(),
        latest: false,
        harness: LaunchHarness::Codex,
        efforts: vec![],
    };
    let catalog = [older].into_iter().chain(catalog()).collect::<Vec<_>>();
    let older_option = ModelOption::Model {
        id: "codex-classic".into(),
        harness: LaunchHarness::Codex,
        latest: false,
    };
    assert_eq!(
        model_options(&catalog, None, "", false),
        [
            ModelOption::HarnessDefault,
            model("codex-fast", LaunchHarness::Codex),
            model("claude-fast", LaunchHarness::Claude),
            older_option.clone(),
        ]
    );
    let options = model_options(&catalog, Some(LaunchHarness::Codex), "CLASSIC", false);
    assert_eq!(
        options,
        [
            ModelOption::HarnessDefault,
            older_option.clone(),
            ModelOption::ShowAll
        ]
    );
    assert_eq!(
        model_enter_target(&options, None, "codex-classic", &catalog, None),
        ModelEnterTarget::Option(older_option)
    );
    assert_eq!(
        model_enter_target(
            &options,
            None,
            "codex-classic",
            &catalog,
            Some(LaunchHarness::Claude)
        ),
        ModelEnterTarget::Custom {
            id: "codex-classic".into(),
            harness: LaunchHarness::Claude
        }
    );
}

/// The list keeps the default row for every agent type and filters only model ids, case-insensitively; with an agent
/// type chosen it lists that type's models unless shown all, and ends with the show-all toggle; with none chosen every
/// model is already listed, so there is no toggle (its label would change nothing). Why: a renderer that invented a
/// requirement, or a toggle that does nothing, would leave the user unable to pick a model they can launch with.
#[test]
fn model_options_filter_and_keep_harness_defaults() {
    let catalog = catalog();
    assert_eq!(
        model_options(&catalog, Some(LaunchHarness::Codex), "FAST", false),
        vec![
            ModelOption::HarnessDefault,
            model("codex-fast", LaunchHarness::Codex),
            ModelOption::ShowAll,
        ]
    );
    assert_eq!(
        model_options(&catalog, Some(LaunchHarness::Codex), "", true),
        vec![
            ModelOption::HarnessDefault,
            model("codex-fast", LaunchHarness::Codex),
            model("claude-fast", LaunchHarness::Claude),
            ModelOption::ShowAll,
        ]
    );
    assert_eq!(
        model_options(&catalog, None, "", false),
        vec![
            ModelOption::HarnessDefault,
            model("codex-fast", LaunchHarness::Codex),
            model("claude-fast", LaunchHarness::Claude),
        ]
    );
    assert!(
        model_options(&catalog, Some(LaunchHarness::GrokBuild), "", false).is_empty(),
        "an agent type with no model choice has no list"
    );
}

/// Enter applies only a row moved to, or the typed text's own meaning, never the first row by default, which could
/// erase a valid choice (R-95K17). Specified: a row moved to wins over the text; blank text does nothing; another agent
/// type's model typed under Codex is said, not applied (typing never switches the agent); with no agent chosen a known
/// id names its catalog owner and spelling; a custom id keeps its trimmed spelling under the chosen agent, and needs an
/// agent when none is chosen; a stale row index does nothing.
#[test]
fn model_enter_target_distinguishes_navigation_and_draft_semantics() {
    let catalog = catalog();
    let codex = Some(LaunchHarness::Codex);
    let options = model_options(&catalog, codex, "fast", false);
    assert_eq!(
        model_enter_target(&options, Some(1), "unfinished-custom", &catalog, codex),
        ModelEnterTarget::Option(model("codex-fast", LaunchHarness::Codex)),
        "navigation wins over the draft"
    );
    assert_eq!(
        model_enter_target(&options, None, "  ", &catalog, codex),
        ModelEnterTarget::Nothing,
        "a blank draft keeps the current choice"
    );
    assert_eq!(
        model_enter_target(&options, None, "CLAUDE-FAST", &catalog, codex),
        ModelEnterTarget::OwnedElsewhere {
            id: "CLAUDE-FAST".into(),
            chosen: LaunchHarness::Codex,
            owners: vec![LaunchHarness::Claude],
        },
        "typing another agent's model does not switch the chosen agent"
    );
    assert_eq!(
        model_enter_target(&options, None, " CLAUDE-FAST ", &catalog, None),
        ModelEnterTarget::Option(model("claude-fast", LaunchHarness::Claude)),
        "with no agent chosen, a known id names its canonical catalog owner"
    );
    assert_eq!(
        model_enter_target(&options, None, "CODEX-FAST", &catalog, codex),
        ModelEnterTarget::Option(model("codex-fast", LaunchHarness::Codex)),
        "the chosen agent's own model takes its catalog spelling"
    );
    assert_eq!(
        model_enter_target(&options, None, " custom-id ", &catalog, codex),
        ModelEnterTarget::Custom {
            id: "custom-id".into(),
            harness: LaunchHarness::Codex,
        },
        "a custom id drops surrounding whitespace and carries its agent"
    );
    assert_eq!(
        model_enter_target(&options, None, " custom-id ", &catalog, None),
        ModelEnterTarget::NeedsHarness("custom-id".into()),
        "a custom id has no owner to infer"
    );
    assert_eq!(
        model_enter_target(&options, Some(options.len()), "custom-id", &catalog, codex),
        ModelEnterTarget::Nothing,
        "a stale row index does not fall through to the draft"
    );
}

/// Both shorthand and exact IDs name the current agent in the refusal. Only a sole owner is named as the next choice.
#[test]
fn wrong_agent_refusal_names_a_sole_owner_without_listing_multiple_owners() {
    let catalog = [
        ("claude-fable-5-2", "fable", LaunchHarness::Claude),
        ("x-ai/grok-4.6", "grok", LaunchHarness::Pi),
        ("x-ai/grok-4.6", "grok", LaunchHarness::Goose),
    ]
    .map(|(id, family, harness)| LaunchCatalogModel {
        id: id.into(),
        family: family.into(),
        harness,
        latest: true,
        efforts: Vec::new(),
    });
    for (query, instruction) in [
        ("fable", "Switch to Claude to use it."),
        ("claude-fable-5-2", "Switch to Claude to use it."),
        ("grok", "Switch to an agent that offers it."),
        ("x-ai/grok-4.6", "Switch to an agent that offers it."),
    ] {
        let target = model_enter_target(&[], None, query, &catalog, Some(LaunchHarness::Codex));
        let ModelEnterTarget::OwnedElsewhere { id, chosen, owners } = target else {
            panic!("expected an ownership refusal for {query}, got {target:?}");
        };
        assert_eq!(
            owned_elsewhere_message(&id, chosen, &owners),
            format!("Codex doesn't offer {query}. {instruction}")
        );
    }
}

/// An agent type that borrows another's catalog offers those rows as its own, while the rows keep naming their one
/// owner (R-98DHP, R-CYK8Y). Specified: with Antigravity (Farhelm) chosen the list holds Antigravity's Gemini rows
/// under Antigravity (Farhelm), and show-all adds the other agents' rows without repeating them; the family word and
/// the exact id both resolve to that row for Antigravity (Farhelm); with no agent chosen the same family word still
/// names Antigravity, the owner. Why this matters: a row under the owner would switch the agent type when picked, and a
/// lookup against the chosen type itself would leave Antigravity (Farhelm) with no models at all.
#[test]
fn a_borrowed_catalog_is_offered_as_the_borrowers_own() {
    let catalog = vec![
        LaunchCatalogModel {
            id: "gemini-4-neon".into(),
            family: "neon".into(),
            latest: true,
            harness: LaunchHarness::Antigravity,
            efforts: vec![],
        },
        LaunchCatalogModel {
            id: "codex-fast".into(),
            family: "codex-fast".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        },
    ];
    let acp = Some(LaunchHarness::AntigravityAcp);
    let neon = model("gemini-4-neon", LaunchHarness::AntigravityAcp);
    assert_eq!(
        model_options(&catalog, acp, "", false),
        [
            ModelOption::HarnessDefault,
            neon.clone(),
            ModelOption::ShowAll
        ]
    );
    assert_eq!(
        model_options(&catalog, acp, "", true),
        [
            ModelOption::HarnessDefault,
            model("codex-fast", LaunchHarness::Codex),
            neon.clone(),
            ModelOption::ShowAll,
        ],
        "show-all lists each row once, the borrowed one under the chosen type"
    );
    for typed in ["neon", "gemini-4-neon"] {
        assert_eq!(
            model_enter_target(&[], None, typed, &catalog, acp),
            ModelEnterTarget::Option(neon.clone()),
            "{typed}"
        );
    }
    assert_eq!(
        model_enter_target(&[], None, "neon", &catalog, None),
        ModelEnterTarget::Option(model("gemini-4-neon", LaunchHarness::Antigravity))
    );
}

/// An id such as `openai/gpt-6-luna` could prompt an agent switch. Under OpenCode the provider comes first so
/// the user learns how to use the configured model. A bare family word still gets the ordinary ownership advice.
#[test]
fn opencode_checks_the_provider_before_catalog_ownership() {
    let catalog = [
        ("openai/gpt-6-luna", "luna", LaunchHarness::Pi),
        ("opencode/gpt-6-luna", "luna", LaunchHarness::OpenCode),
        ("claude-fable-5-2", "fable", LaunchHarness::Claude),
    ]
    .map(|(id, family, harness)| LaunchCatalogModel {
        id: id.into(),
        family: family.into(),
        latest: true,
        harness,
        efforts: vec![],
    });
    let agent = LaunchHarness::OpenCode;
    for id in ["openai/gpt-6-luna", "OpenCode/GPT-6-Luna", "opencode/"] {
        let reason = agent.validate_builtin_model_id(id).unwrap_err();
        assert!(reason.contains("Agent default"));
        assert_eq!(
            model_enter_target(&[], None, id, &catalog, Some(agent)),
            ModelEnterTarget::InvalidModel(reason),
            "{id}"
        );
    }
    assert_eq!(
        model_enter_target(&[], None, " fable ", &catalog, Some(agent)),
        ModelEnterTarget::OwnedElsewhere {
            id: "fable".into(),
            chosen: agent,
            owners: vec![LaunchHarness::Claude],
        }
    );
}

/// OpenCode accepts a bare Zen model name as well as its `opencode/` spelling, and some bare names are also another
/// agent's catalog ids; comparing the typed text made Enter treat an OpenCode draft's bare name as that other agent's
/// model. Why this matters: OpenCode's own model would be refused. Specified: under OpenCode the bare spelling is
/// OpenCode's model and keeps the typed text, and `opencode/` plus the name in any case is its catalog row; with no agent
/// chosen the bare name names its one plain owner; OpenCode's qualified id typed under Codex is said, not applied.
#[test]
fn bare_opencode_names_stay_opencode_models() {
    let catalog = vec![
        LaunchCatalogModel {
            id: "gpt-6-luna".into(),
            family: "luna".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        },
        LaunchCatalogModel {
            id: "opencode/gpt-6-luna".into(),
            family: "luna".into(),
            latest: true,
            harness: LaunchHarness::OpenCode,
            efforts: vec![],
        },
    ];
    let opencode = Some(LaunchHarness::OpenCode);
    assert_eq!(
        model_enter_target(&[], None, "gpt-6-luna", &catalog, opencode),
        ModelEnterTarget::Custom {
            id: "gpt-6-luna".into(),
            harness: LaunchHarness::OpenCode,
        },
        "the bare spelling is OpenCode's model and keeps the typed text"
    );
    assert_eq!(
        model_enter_target(&[], None, " opencode/GPT-6-Luna ", &catalog, opencode),
        ModelEnterTarget::Option(model("opencode/gpt-6-luna", LaunchHarness::OpenCode)),
        "the catalog spelling canonicalizes to its row"
    );
    assert_eq!(
        model_enter_target(&[], None, " gpt-6-luna ", &catalog, None),
        ModelEnterTarget::Option(model("gpt-6-luna", LaunchHarness::Codex)),
        "with no agent chosen the bare name names its plain owner"
    );
    assert_eq!(
        model_enter_target(
            &[],
            None,
            "opencode/gpt-6-luna",
            &catalog,
            Some(LaunchHarness::Codex)
        ),
        ModelEnterTarget::OwnedElsewhere {
            id: "opencode/gpt-6-luna".into(),
            chosen: LaunchHarness::Codex,
            owners: vec![LaunchHarness::OpenCode],
        },
        "OpenCode's qualified id does not switch a Codex draft"
    );
}

/// Under OpenCode, its bare spelling typed in another case still names the catalog row, canonical spelling included,
/// since the helm compares spellings exactly. Why: it is the one input that tells the exact-spelling rule apart from a
/// case-insensitive one (old `bare_opencode_names_stay_opencode_models`, its upper-case case).
#[test]
fn a_bare_opencode_name_in_another_case_is_its_catalog_row() {
    let catalog = vec![LaunchCatalogModel {
        id: "opencode/gpt-6-luna".into(),
        family: "luna".into(),
        latest: true,
        harness: LaunchHarness::OpenCode,
        efforts: vec![],
    }];
    assert_eq!(
        model_enter_target(
            &[],
            None,
            "GPT-6-LUNA",
            &catalog,
            Some(LaunchHarness::OpenCode)
        ),
        ModelEnterTarget::Option(model("opencode/gpt-6-luna", LaunchHarness::OpenCode))
    );
}
