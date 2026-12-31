//! Tests of the composer search's rules: what a query means, which rows it offers in which order, which row is
//! preselected and what an empty result says. Ported from the old app's `launch_composer.rs` search tests at reference
//! commit `24bc0580` (named in each test's docs), minus the rows whose data the app does not read yet (Browse and
//! repositories).
//!
//! Every test calls [`search`] with plain inputs, no window: the search is a function of the query and the draft's
//! values, so the view's tests only need to show that a row it draws applies.

use farhelm_proto::launcher::LaunchCatalogModel;
use farhelm_proto::session_requests::{FolderHistoryEntry, LaunchHistoryEntry, LaunchHistoryReply};
use farhelm_proto::ui_channel::HostView;
use farhelm_proto::{LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection};

use super::draft::Tab;
use super::search::{
    Group, HistoryState, Inputs, Message, Results, Row, Scope, SearchPermission, scoped, search,
};
use crate::host_text::{HostSentence, HostText};
use crate::hosts::tests::{aliased, connected, connecting, host};
use crate::templates::rows::{Row as TemplateRow, TemplateMark};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// A catalog with two Codex models (one named so it contains an effort's word) and a Claude model named exactly as
/// its agent type, so the exact-match priority between groups can be pinned.
fn catalog() -> Vec<LaunchCatalogModel> {
    vec![
        LaunchCatalogModel {
            id: "gpt-fast".into(),
            family: "gpt-fast".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![LaunchEffort::Low, LaunchEffort::High],
        },
        LaunchCatalogModel {
            id: "medium-context".into(),
            family: "medium-context".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![LaunchEffort::Medium],
        },
        LaunchCatalogModel {
            id: "claude".into(),
            family: "sonnet".into(),
            latest: true,
            harness: LaunchHarness::Claude,
            efforts: vec![LaunchEffort::Medium, LaunchEffort::Max],
        },
    ]
}

/// The local host under an alias; an ssh host that is not connected, so its list name carries its phase; and a
/// connected ssh host named `build`, listed after `build.example` so an exact `host:build` must pick the second row.
fn hosts() -> Vec<HostView> {
    let mut local = host(1, "local", connected());
    local.name = "workstation alias".to_owned();
    vec![
        local,
        aliased(
            host(2, "ssh", connecting(1, None)),
            "build.example",
            "dev@build.example",
        ),
        aliased(host(3, "ssh", connected()), "build", "dev@build"),
    ]
}

/// What a search reads: the tab, the chosen agent type, permission and model, the catalog and whether its read is still
/// out, the registry's hosts, the templates' rows and the chosen host's launch history. The constructors start from
/// [`catalog`] as read and [`hosts`], with an editable destination, no permission or model chosen, no templates and
/// no history read. Tests supply the Host menu’s environment offers separately.
struct Draft {
    tab: Tab,
    harness: Option<LaunchHarness>,
    permissions: Option<LaunchPermission>,
    model: Option<&'static str>,
    catalog: Option<Vec<LaunchCatalogModel>>,
    catalog_pending: bool,
    custom_agents: Vec<farhelm_proto::custom_agents::CustomAgent>,
    repository_history: super::search::RepositoryHistory,
    hosts: Vec<HostView>,
    offered_environments: Vec<farhelm_proto::ProviderKind>,
    templates: Result<Vec<TemplateRow>, HostSentence>,
    history: Option<LaunchHistoryReply>,
    folder_fixed: bool,
    recents_held: bool,
    missing_setup: fn(&LaunchHistoryEntry) -> bool,
    host_history: HistoryState,
    environment_history: HistoryState,
}

impl Draft {
    fn agent(harness: Option<LaunchHarness>) -> Self {
        Draft {
            tab: Tab::Agent,
            harness,
            permissions: None,
            model: None,
            catalog: Some(catalog()),
            catalog_pending: false,
            custom_agents: Vec::new(),
            repository_history: super::search::RepositoryHistory::Loaded(Vec::new()),
            hosts: hosts(),
            offered_environments: Vec::new(),
            templates: Ok(Vec::new()),
            history: None,
            folder_fixed: false,
            recents_held: false,
            missing_setup: |_| false,
            host_history: HistoryState::Read,
            environment_history: HistoryState::Read,
        }
    }

    fn command() -> Self {
        Draft {
            tab: Tab::Command,
            ..Draft::agent(None)
        }
    }

    fn search(&self, query: &str) -> Results {
        let placement = placement();
        let custom_agents: Vec<_> = self.custom_agents.iter().collect();
        search(&Inputs {
            query,
            tab: self.tab,
            harness: self.harness,
            permissions: self.permissions,
            model: self.model,
            catalog: self.catalog.as_deref(),
            custom_agents: &custom_agents,
            catalog_pending: self.catalog_pending,
            hosts: &self.hosts,
            offered_environments: &self.offered_environments,
            templates: self.templates.as_deref(),
            history: self.history.as_ref(),
            folder_fixed: self.folder_fixed,
            recents_held: self.recents_held,
            missing_setup: &self.missing_setup,
            host_history: self.host_history,
            environment_history: self.environment_history,
            host: Some(&placement),
            repositories: &[],
            repository_history: &self.repository_history,
        })
    }

    fn rows(&self, query: &str) -> Vec<Row> {
        self.search(query).rows
    }
}

/// A catalog registration is findable by stable ID or its current display name. An exact ID wins
/// over an effort with the same spelling so changing the displayed name keeps the shortcut usable.
#[test]
fn custom_agent_search_matches_id_and_display_name() {
    let mut draft = Draft::agent(Some(LaunchHarness::Claude));
    draft
        .custom_agents
        .push(farhelm_proto::custom_agents::CustomAgent {
            id: "high".into(),
            display_name: "Acme Code".into(),
            command: "acme-code".into(),
            supports_resumption: true,
            supports_reporting: true,
        });
    for query in ["high", "harness:acme code"] {
        let results = draft.search(query);
        assert!(
            matches!(&results.rows[results.default], Row::CustomAgent { id, .. } if id == "high"),
            "{query}: {results:?}"
        );
    }
}

fn permissions(list: &[SearchPermission]) -> Vec<Row> {
    list.iter().copied().map(Row::Permission).collect()
}

fn model(id: &str, harness: LaunchHarness) -> Row {
    Row::Model {
        id: id.to_owned(),
        harness,
        latest: true,
    }
}

/// A family word can prefer a later option without moving it in search. With no agent selected,
/// its first offering wins unless the word is itself an exact agent name.
#[test]
fn exact_family_words_preselect_current_models_without_reordering() {
    let row = |id: &str, harness, family: &str, latest| LaunchCatalogModel {
        id: id.into(),
        family: family.into(),
        latest,
        harness,
        efforts: Vec::new(),
    };
    let mut draft = Draft {
        catalog: Some(vec![
            row("gpt-6.1-sol", LaunchHarness::Codex, "sol", false),
            row("solstice", LaunchHarness::Codex, "solstice", true),
            row("gpt-6.2-sol", LaunchHarness::Codex, "sol", true),
            row("openai/gpt-6.2-sol", LaunchHarness::Pi, "sol", true),
            row("x-ai/grok-4.5", LaunchHarness::Pi, "grok", false),
            row("x-ai/grok-4.6", LaunchHarness::Pi, "grok", true),
        ]),
        ..Draft::agent(None)
    };
    let exact = draft.search("SoL");
    assert_eq!(exact.rows[0], model("solstice", LaunchHarness::Codex));
    assert_eq!(exact.default, 1);
    assert_eq!(
        exact.rows[exact.default],
        model("gpt-6.2-sol", LaunchHarness::Codex)
    );
    assert_eq!(draft.search("so").default, 0);
    let grok = draft.search("GrOk");
    let current = model("x-ai/grok-4.6", LaunchHarness::Pi);
    assert!(
        grok.rows.contains(&current),
        "the model family also matches"
    );
    assert_eq!(
        grok.rows[grok.default],
        Row::Harness(LaunchHarness::GrokBuild)
    );
    assert_eq!(
        grok.rows[grok.default]
            .words("agent", &Default::default())
            .accessible_name()
            .as_ref(),
        "Agent: Grok Build 2.x"
    );
    for query in ["grok-", "grok-4.6", "model:grok"] {
        let result = draft.search(query);
        assert_eq!(result.rows[result.default], current, "{query}");
    }
    draft.harness = Some(LaunchHarness::Codex);
    assert!(draft.rows("grok").is_empty(), "Codex has no Grok model");
    draft.harness = Some(LaunchHarness::Pi);
    let result = draft.search("grok");
    assert_eq!(result.rows[result.default], current);
}

/// Picking a Codex model alone must never opt the user into the experiment. Once they pick Codex (Farhelm),
/// the very same catalog entry must keep that choice.
#[test]
fn codex_model_search_preserves_an_explicit_direct_choice() {
    for chosen in [
        None,
        Some(LaunchHarness::Codex),
        Some(LaunchHarness::CodexDirect),
    ] {
        let result = Draft::agent(chosen).search("gpt-fast");
        assert_eq!(
            result.rows[result.default],
            model("gpt-fast", chosen.unwrap_or(LaunchHarness::Codex))
        );
    }
}

/// R-5N5HH: Antigravity (Farhelm) borrows Antigravity (TUI)'s models, so both agents offer the one Neon model, and the
/// experimental agent must never be picked for a user who only named the model. Specified: with one Neon model in the
/// catalog, listed for Antigravity (TUI), searching `neon` preselects it for that agent with no agent chosen and with
/// that agent chosen, and for Antigravity (Farhelm) only once the user chose Antigravity (Farhelm).
#[test]
fn neon_prefers_antigravity_tui_until_its_farhelm_variant_is_chosen() {
    let mut draft = Draft {
        catalog: Some(vec![LaunchCatalogModel {
            id: "gemini-4-neon".into(),
            family: "neon".into(),
            latest: true,
            harness: LaunchHarness::Antigravity,
            efforts: Vec::new(),
        }]),
        ..Draft::agent(None)
    };
    for (chosen, expected) in [
        (None, LaunchHarness::Antigravity),
        (Some(LaunchHarness::Antigravity), LaunchHarness::Antigravity),
        (
            Some(LaunchHarness::AntigravityAcp),
            LaunchHarness::AntigravityAcp,
        ),
    ] {
        draft.harness = chosen;
        let result = draft.search("neon");
        assert_eq!(
            result.rows[result.default],
            model("gemini-4-neon", expected),
            "with {chosen:?} chosen"
        );
    }
}

/// A chosen agent that Farhelm no longer offers, or a chosen shell, counts as no agent for agent and model words
/// (R-5N5HH): `grok` preselects the offered Grok whether or not the model list is read, a registered agent's ID its
/// registration, and a family word its owner's model. Why: such words are how the user leaves an agent nobody can
/// launch, or a shell. Read as a search of that agent's models they found nothing, and the results pointed to a Model
/// field the form does not have.
#[test]
fn agent_and_model_words_work_over_a_retired_agent_or_a_shell() {
    let catalog = vec![LaunchCatalogModel {
        id: "claude-opus-5-6".into(),
        family: "opus".into(),
        latest: true,
        harness: LaunchHarness::Claude,
        efforts: Vec::new(),
    }];
    for chosen in [
        LaunchHarness::Grok,
        LaunchHarness::Cursor,
        LaunchHarness::Bash,
        LaunchHarness::Zsh,
    ] {
        let read = Draft {
            catalog: Some(catalog.clone()),
            ..Draft::agent(Some(chosen))
        };
        let unread = Draft {
            catalog: None,
            catalog_pending: true,
            ..Draft::agent(Some(chosen))
        };
        for draft in [&read, &unread] {
            let grok = draft.search("grok");
            assert_eq!(
                grok.rows.get(grok.default),
                Some(&Row::Harness(LaunchHarness::GrokBuild)),
                "{chosen:?}"
            );
        }
        let opus = read.search("opus");
        assert_eq!(
            opus.rows.get(opus.default),
            Some(&model("claude-opus-5-6", LaunchHarness::Claude)),
            "{chosen:?}"
        );
        assert_eq!(
            unread.search("opus").message.map(|message| message.text),
            Some("Loading models…"),
            "{chosen:?}: a family word still waits for the list"
        );

        let registered = Draft {
            custom_agents: vec![farhelm_proto::custom_agents::CustomAgent {
                id: "opus".into(),
                display_name: "Acme Code".into(),
                command: "acme-code".into(),
                supports_resumption: true,
                supports_reporting: true,
            }],
            ..read
        };
        let opus = registered.search("opus");
        assert!(
            matches!(opus.rows.get(opus.default), Some(Row::CustomAgent { id, .. }) if id == "opus"),
            "{chosen:?}: {opus:?}"
        );
    }
}

/// Permission and effort words over a chosen agent that Farhelm no longer offers behave as with no agent: YOLO and
/// Guarded are offered, an effort asks for a harness. Over a shell they stay what they were, because a shell takes
/// neither (R-8TXJ4). Why: over the old agent, "yolo" offered to name the session "yolo".
#[test]
fn choice_words_treat_a_retired_agent_as_none_but_not_a_shell() {
    for retired in [LaunchHarness::Grok, LaunchHarness::Cursor] {
        let draft = Draft::agent(Some(retired));
        for (query, permission) in [
            ("yolo", SearchPermission::Yolo),
            ("guarded", SearchPermission::Guarded),
            ("perms:yolo", SearchPermission::Yolo),
        ] {
            assert_eq!(draft.rows(query), permissions(&[permission]), "{query}");
        }
        for query in ["high", "effort:", "approve"] {
            let results = draft.search(query);
            assert!(results.rows.is_empty(), "{query}: {results:?}");
            assert_eq!(
                results.message.map(|message| message.text),
                Some("Choose an agent first"),
                "{query}"
            );
        }
    }
    let shell = Draft::agent(Some(LaunchHarness::Bash));
    assert_eq!(shell.rows("yolo"), name("yolo"));
    assert_eq!(shell.rows("high"), name("high"));
    assert!(shell.rows("perms:").is_empty());
}

/// While a retired agent's saved Custom flags are shown, neither YOLO nor Guarded is offered and the words ask for a
/// harness first. Why: choosing either would remove the flags, which stay readable until the user switches agents
/// (R-P2C21, R-6HS4Y). An offered agent's own Custom permission hides nothing.
#[test]
fn saved_custom_flags_of_a_retired_agent_hold_back_permission_words() {
    let custom = |harness| Draft {
        permissions: Some(LaunchPermission::Custom),
        ..Draft::agent(Some(harness))
    };
    for query in ["yolo", "guarded", "perms:", "perms:yolo"] {
        let results = custom(LaunchHarness::Grok).search(query);
        assert!(results.rows.is_empty(), "{query}: {results:?}");
        assert_eq!(
            results.message,
            Some(Message {
                text: "Choose an agent first",
                warning: true
            }),
            "{query}"
        );
        assert!(
            !custom(LaunchHarness::Codex).rows(query).is_empty(),
            "{query}"
        );
    }
}

/// A missing setting makes refining the query pointless, even before the model list arrives.
#[test]
fn empty_scopes_explain_unavailable_settings() {
    let grok = Draft {
        catalog: None,
        catalog_pending: true,
        ..Draft::agent(Some(LaunchHarness::GrokBuild))
    };
    for (draft, query, expected) in [
        (grok, "model:x", "This agent has no model choice"),
        (
            Draft::agent(Some(LaunchHarness::GrokBuild)),
            "effort:",
            "This agent has no effort setting",
        ),
        (
            Draft::agent(Some(LaunchHarness::OpenCode)),
            "effort:",
            "This agent has no effort setting",
        ),
        (
            Draft::agent(Some(LaunchHarness::Bash)),
            "effort:",
            "Shells have no effort setting",
        ),
        (
            Draft::agent(Some(LaunchHarness::Zsh)),
            "perms:",
            "Shells have no permission setting",
        ),
        (
            Draft::agent(Some(LaunchHarness::Custom)),
            "effort:unknown",
            "No effort matches",
        ),
        (
            Draft::command(),
            "effort:",
            "Commands have no effort setting",
        ),
        (
            Draft::command(),
            "perms:",
            "Use “Runs in YOLO mode” for a command",
        ),
    ] {
        assert_eq!(
            draft.search(query).message.map(|message| message.text),
            Some(expected),
            "{query}"
        );
    }
}

/// Whole product names choose the agent, and shell aliases keep matching folders visible.
/// Exact IDs still take precedence so a newly recognized alias cannot steal a shortcut.
#[test]
fn whole_aliases_yield_to_exact_ids() {
    let mut draft = with_history(None, vec![], &["~/src/terminal"]);
    for (query, harness) in [
        ("Claude Code", LaunchHarness::Claude),
        ("harness:MUSE CODE", LaunchHarness::Muse),
    ] {
        let results = draft.search(query);
        assert_eq!(results.rows[results.default], Row::Harness(harness));
    }
    for query in ["shell", "TERMINAL"] {
        let results = draft.search(query);
        assert_eq!(
            results.rows[results.default],
            Row::Harness(LaunchHarness::Bash)
        );
        assert!(results.rows.contains(&Row::Harness(LaunchHarness::Zsh)));
    }
    assert!(
        draft
            .rows("terminal")
            .contains(&Row::Folder("~/src/terminal".into()))
    );
    let mut entry = catalog().remove(0);
    entry.id = "terminal".into();
    draft.catalog = Some(vec![entry]);
    let results = draft.search("terminal");
    assert_eq!(
        results.rows[results.default],
        model("terminal", LaunchHarness::Codex)
    );
    draft
        .custom_agents
        .push(farhelm_proto::custom_agents::CustomAgent {
            id: "terminal".into(),
            display_name: "Acme Code".into(),
            command: "acme-code".into(),
            supports_resumption: true,
            supports_reporting: true,
        });
    let results = draft.search("terminal");
    assert!(
        matches!(&results.rows[results.default], Row::CustomAgent { id, .. } if id == "terminal")
    );
}

/// Alias fragments must leave folder, effort and model shortcuts alone.
#[test]
fn alias_fragments_do_not_preempt_other_choices() {
    let draft = with_history(None, vec![], &["~/src/farhelm", "~/src/termtest"]);
    for (query, path) in [("hel", "~/src/farhelm"), ("term", "~/src/termtest")] {
        let results = draft.search(query);
        assert_eq!(results.rows[results.default], Row::Folder(path.into()));
        assert!(!results.rows.iter().any(|row| row.group() == Group::Shells));
    }
    let mut draft = Draft::agent(Some(LaunchHarness::Muse));
    draft.catalog = Some(vec![
        LaunchCatalogModel {
            id: "muse".into(),
            family: "muse".into(),
            latest: true,
            harness: LaunchHarness::Muse,
            efforts: vec![LaunchEffort::Minimal],
        },
        LaunchCatalogModel {
            id: "gemini".into(),
            family: "gemini".into(),
            latest: true,
            harness: LaunchHarness::Antigravity,
            efforts: vec![],
        },
    ]);
    assert_eq!(
        draft.rows("min"),
        vec![Row::Effort(Some(LaunchEffort::Minimal))]
    );
    draft.harness = Some(LaunchHarness::Antigravity);
    assert_eq!(
        draft.rows("min"),
        vec![model("gemini", LaunchHarness::Antigravity)]
    );
}

/// The menu's environment choices follow ordinary hosts under host: only.
/// An alias on the local host must not displace its shortcut.
#[test]
fn host_search_appends_the_offered_environments() {
    use farhelm_proto::ProviderKind;
    let draft = Draft {
        offered_environments: vec![ProviderKind::Tensorlake, ProviderKind::Podman],
        ..Draft::agent(None)
    };
    let sandbox = Row::NewEnvironment(ProviderKind::Tensorlake);
    let container = Row::NewEnvironment(ProviderKind::Podman);
    assert_eq!(
        draft.rows("host:NEW"),
        vec![sandbox.clone(), container.clone()]
    );
    assert!(
        draft
            .rows("host:")
            .ends_with(&[sandbox.clone(), container.clone()])
    );
    assert_eq!(draft.rows("host:sandbox"), vec![sandbox]);
    assert_eq!(draft.rows("host:container"), vec![container]);
    assert!(matches!(
        draft.rows("host:local").as_slice(),
        [Row::Host { id: 1, .. }]
    ));
    assert!(
        !draft
            .rows("sandbox")
            .iter()
            .any(|row| row.group() == Group::Hosts)
    );
}

/// A model query that finds nothing names the Model field only when the form shows one: not for a shell, an agent no
/// longer offered, or the Command tab. Why: the words sent the user to a field
/// that was not there (R-PZ31S).
#[test]
fn a_model_miss_names_the_model_field_only_where_there_is_one() {
    let without = [
        Draft::agent(Some(LaunchHarness::Bash)),
        Draft::agent(Some(LaunchHarness::Grok)),
        Draft::agent(Some(LaunchHarness::Cursor)),
        Draft::command(),
    ];
    for draft in without {
        assert_eq!(
            draft.search("model:nope").message,
            Some(Message {
                text: "No model matches",
                warning: true
            }),
            "{:?} {:?}",
            draft.tab,
            draft.harness
        );
    }
    for harness in [None, Some(LaunchHarness::Codex)] {
        assert_eq!(
            Draft::agent(harness).search("model:nope").message,
            Some(Message {
                text: "No model matches. Enter a custom model ID in the Model field instead.",
                warning: true
            }),
            "{harness:?}"
        );
    }
}

/// The reserved model family only defers the spelling when the user means a model.
#[test]
fn bare_grok_can_choose_its_agent_before_the_catalog_arrives() {
    let draft = Draft {
        catalog: None,
        catalog_pending: true,
        ..Draft::agent(None)
    };
    let result = draft.search("grok");
    assert_eq!(
        result.rows[result.default],
        Row::Harness(LaunchHarness::GrokBuild)
    );
    let model = draft.search("model:grok");
    assert!(model.rows.is_empty());
    assert_eq!(model.message.unwrap().text, "Loading models…");
}

/// With no agent chosen, a bare family word preselects the matching registration even while
/// models load. Once Claude is chosen the same word must wait for its model, or Enter would
/// switch agents. Explicit labels disambiguate in either direction.
#[test]
fn a_registered_agent_id_and_a_family_word_share_the_bare_shortcut() {
    let mut draft = Draft {
        custom_agents: vec![farhelm_proto::custom_agents::CustomAgent {
            id: "opus".into(),
            display_name: "Acme Code".into(),
            command: "acme-code".into(),
            supports_resumption: true,
            supports_reporting: true,
        }],
        catalog: None,
        catalog_pending: true,
        ..Draft::agent(None)
    };
    let agent = Row::CustomAgent {
        id: "opus".into(),
        label: HostText::from_host("Acme Code"),
    };
    let bare = draft.search("OpUs");
    assert_eq!(bare.rows[bare.default], agent);
    let explicit = draft.search("model:opus");
    draft.harness = Some(LaunchHarness::Claude);
    for result in [explicit, draft.search("OpUs")] {
        assert!(result.rows.is_empty());
        assert_eq!(result.message.unwrap().text, "Loading models…");
    }

    draft.catalog_pending = false;
    draft.catalog = Some(vec![LaunchCatalogModel {
        id: "claude-opus-5-6".into(),
        family: "opus".into(),
        latest: true,
        harness: LaunchHarness::Claude,
        efforts: Vec::new(),
    }]);
    assert_eq!(draft.rows("harness:opus"), vec![agent.clone()]);
    let current = model("claude-opus-5-6", LaunchHarness::Claude);
    let chosen = draft.search("OpUs");
    assert_eq!(chosen.rows[chosen.default], current);
    draft.harness = None;
    let bare = draft.search("OpUs");
    assert!(bare.rows.contains(&current));
    assert_eq!(bare.rows[bare.default], agent);
    let explicit = draft.search("model:opus");
    assert_eq!(explicit.rows[explicit.default], current);

    draft.harness = Some(LaunchHarness::Codex);
    assert!(draft.rows("opus").is_empty(), "Codex has no Opus model");
}

/// An exact family query still means that family before the catalog arrives. It must not preselect an older
/// launch or set the session name. Other typed names still have their usual fallback.
#[test]
fn a_family_search_waits_for_the_release_catalog() {
    let draft = Draft {
        catalog: None,
        catalog_pending: true,
        ..with_history(
            Some(LaunchHarness::Codex),
            vec![launch("/a", LaunchHarness::Codex, Some("gpt-6.1-sol"))],
            &[],
        )
    };
    assert!(
        draft
            .rows("gpt-6.1-sol")
            .contains(&history_model("gpt-6.1-sol", LaunchHarness::Codex)),
        "the premise: the older Sol is still selectable by its ID"
    );
    let pending = draft.search("sol");
    assert!(pending.rows.is_empty());
    assert_eq!(
        pending.message,
        Some(Message {
            text: "Loading models…",
            warning: false
        })
    );
    assert_eq!(draft.rows("scratch"), vec![Row::Name("scratch".to_owned())]);
}

/// Exact older IDs can be selected from model search. An earlier setup remains available as history even when
/// the older catalog row is also present. The grouping is based on catalog generation, not table order.
#[test]
fn older_model_search_groups_known_rows_and_keeps_past_launches() {
    let older = LaunchCatalogModel {
        id: "gpt-fast-classic".into(),
        family: "gpt-fast".into(),
        latest: false,
        harness: LaunchHarness::Codex,
        efforts: vec![],
    };
    let past = launch("/a", LaunchHarness::Codex, Some(&older.id));
    let draft = Draft {
        catalog: Some([older].into_iter().chain(catalog()).collect()),
        ..with_history(Some(LaunchHarness::Codex), vec![past.clone()], &[])
    };
    let broad = draft.search("model:gpt-fast");
    assert_eq!(
        broad
            .groups()
            .into_iter()
            .map(|(group, _)| group)
            .collect::<Vec<_>>(),
        [Group::Models, Group::OlderModels]
    );
    assert_eq!(broad.rows[0], model("gpt-fast", LaunchHarness::Codex));
    assert_eq!(
        broad.rows[1],
        history_model("gpt-fast-classic", LaunchHarness::Codex)
    );
    let older_row = Row::Model {
        id: "gpt-fast-classic".into(),
        harness: LaunchHarness::Codex,
        latest: false,
    };
    assert_eq!(broad.rows[2], older_row);
    assert_eq!(draft.rows("recent:gpt-fast-classic"), [recent(past)]);

    let without_history = Draft {
        history: None,
        ..draft
    };
    let exact = without_history.search("model:gpt-fast-classic");
    assert_eq!(exact.rows[exact.default], older_row);
    let claude = Draft {
        harness: Some(LaunchHarness::Claude),
        ..without_history
    };
    assert!(claude.rows("model:gpt-fast-classic").is_empty());
}

fn efforts(list: &[Option<LaunchEffort>]) -> Vec<Row> {
    list.iter().copied().map(Row::Effort).collect()
}

fn name(text: &str) -> Vec<Row> {
    vec![Row::Name(text.to_owned())]
}

/// A draft on the Agent tab with no agent type, holding the templates `names` in that order, as the templates' rows
/// give them (only the name matters to the search).
fn with_templates(names: &[&str]) -> Draft {
    Draft {
        templates: Ok(names
            .iter()
            .map(|name| TemplateRow {
                name: (*name).to_owned(),
                summary: Vec::new(),
                mark: TemplateMark::Template,
                opens_new: true,
                marked: false,
                key: None,
            })
            .collect()),
        ..Draft::agent(None)
    }
}

/// The template rows of `rows`, by name.
fn template_names(rows: &[Row]) -> Vec<&str> {
    rows.iter()
        .filter_map(|row| match row {
            Row::Template(name) => Some(name.as_str()),
            _ => None,
        })
        .collect()
}

// ---- The query -----------------------------------------------------------------------------------------------------

/// Only a known label before the first colon scopes a query, case-insensitively and with both sides trimmed;
/// anything else keeps the whole query unlabelled. Why: a model id such as `vendor:model:v2`, or a folder typed with a
/// space before its colon, must keep its ordinary meaning rather than turn into an empty scope (old
/// `scoped_query_recognizes_known_labels_without_reparsing_unknown_ones`).
#[test]
fn only_known_labels_before_the_first_colon_scope_a_query() {
    assert_eq!(scoped("  HARNESS: cod "), (Scope::Harness, "cod"));
    assert_eq!(
        scoped("model:provider/model:v2"),
        (Scope::Model, "provider/model:v2")
    );
    assert_eq!(scoped("Perms:"), (Scope::Perms, ""));
    assert_eq!(scoped("TL:x"), (Scope::Templates, "x"));
    assert_eq!(scoped("gh:owner/repo"), (Scope::Github, "owner/repo"));
    assert_eq!(scoped("folder : /tmp"), (Scope::All, "folder : /tmp"));
    assert_eq!(scoped("vendor:model:v2"), (Scope::All, "vendor:model:v2"));
    assert_eq!(scoped(" plain "), (Scope::All, "plain"));
}

/// The retired `trust:` labels and words that look like commands are ordinary text: they offer nothing but the name
/// fallback. Why: search only ever changes the draft, so no text typed into it may act on its own (old
/// `trust_labels_no_longer_offer_launch_actions` and `search_never_treats_its_text_as_a_command`).
#[test]
fn unknown_labels_and_command_words_only_name_the_session() {
    let draft = Draft::agent(Some(LaunchHarness::Codex));
    for query in ["trust:", "trust:true", "trust:false", "command", "run-this"] {
        assert_eq!(draft.rows(query), name(query), "{query}");
    }
}

// ---- The name fallback and the missing harness ---------------------------------------------------------------------

/// Unlabelled text that matched nothing offers "Set session name" with the trimmed text, colons and all; blank text,
/// labelled text and text that matched something offer no fallback. Why: Enter on a typed name must name the session,
/// but a scoped query with no match has to say so rather than quietly become a name (old
/// `unmatched_search_offers_only_explicit_name_fallbacks`).
#[test]
fn only_unmatched_unlabelled_text_falls_back_to_a_name() {
    let draft = Draft::agent(None);
    for query in ["asdf", "  foo:bar  ", "highway", "yolanda"] {
        assert_eq!(draft.rows(query), name(query.trim()), "{query}");
    }
    for query in [
        "",
        "   ",
        "host:missing",
        "name:",
        "gh:bad",
        "model:bad",
        "tl:",
        "folder:x",
        "recent:",
    ] {
        assert!(draft.rows(query).is_empty(), "{query}");
    }
    assert_eq!(
        draft.rows("codex"),
        vec![
            Row::Harness(LaunchHarness::Codex),
            Row::Harness(LaunchHarness::CodexDirect)
        ],
        "a match leaves no fallback"
    );
}

/// On the Agent tab with no agent type, an effort or permission word (whole, any case) and every `effort:` or `perms:`
/// query offers nothing and says "Choose an agent first" as a warning; on the Command tab the same bare words name
/// the session. Why: the user typed a choice that cannot apply yet, and turning it into a session name would hide that
/// (old `search_choice_words_explain_the_missing_harness`).
#[test]
fn choice_words_before_a_harness_say_to_choose_one() {
    // No catalog models, so a word such as `medium` cannot match a model's id (which it rightly would) and only the
    // choice-word rule decides.
    let agent = Draft {
        catalog: Some(Vec::new()),
        ..Draft::agent(None)
    };
    let command = Draft {
        catalog: Some(Vec::new()),
        ..Draft::command()
    };
    let warning = Some(Message {
        text: "Choose an agent first",
        warning: true,
    });
    for query in [
        "off",
        "minimal",
        "low",
        "medium",
        "HIGH",
        " xhigh ",
        "max",
        "ultra",
        "default",
        "custom",
        "approve",
        "smart approve",
        "chat",
        "effort:",
        "perms:xyz",
    ] {
        let results = agent.search(query);
        assert!(results.rows.is_empty(), "{query}");
        assert_eq!(results.message, warning, "{query}");
        if scoped(query).0 == Scope::All {
            assert_eq!(command.rows(query), name(query.trim()), "{query}");
        }
    }
    assert_eq!(agent.rows("own"), name("own"));
}

// ---- Empty results -------------------------------------------------------------------------------------------------

/// Every label's empty result has its own words, and hints or pending reads are drawn in the ordinary color. A query
/// that matched nothing is a warning; an empty box says
/// nothing; a catalog read that failed is not loading. Why: a refusal presented as help, or a pending read as a failure
/// (or a failure as pending), misleads (old `empty_search_messages_cover_labels_and_loading`).
#[test]
fn empty_results_say_why_and_warn_only_on_a_miss() {
    let draft = Draft {
        templates: with_templates(&["deploy"]).templates,
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    let cases = [
        (
            "   ",
            "Type to filter options, or clear this box to launch",
            false,
        ),
        ("name:", "Type a session name after name:", false),
        ("host:nope", "No host matches", true),
        ("harness:nope", "No agent or shell matches", true),
        (
            "model:nope",
            "No model matches. Enter a custom model ID in the Model field instead.",
            true,
        ),
        ("effort:nope", "No effort matches", true),
        ("perms:nope", "No permissions match", true),
        ("folder:nope", "No folder matches", true),
        ("recent:nope", "No recent setup matches", true),
        ("gh:", "Type owner/repo to choose a repository", false),
        (
            "gh:nope",
            "No repository matches. Type owner/repo directly.",
            true,
        ),
        ("tl:nope", "No template matches", true),
    ];
    for (query, text, warning) in cases {
        assert_eq!(
            draft.search(query).message,
            Some(Message { text, warning }),
            "{query}"
        );
    }
    assert_eq!(draft.search("").message, None);
    let loading = Draft {
        catalog: None,
        catalog_pending: true,
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    assert_eq!(
        loading.search("model:x").message,
        Some(Message {
            text: "Loading models…",
            warning: false
        })
    );
    let failed = Draft {
        catalog: None,
        catalog_pending: false,
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    assert_eq!(
        failed.search("model:x").message,
        Some(Message {
            text: "No model matches. Enter a custom model ID in the Model field instead.",
            warning: true
        }),
        "a failed read has nothing to wait for"
    );
    assert_eq!(draft.search("codex").message, None, "rows leave no message");
    let loading = Draft {
        repository_history: super::search::RepositoryHistory::Loading,
        ..draft
    };
    assert_eq!(
        loading.search("gh:nope").message,
        Some(Message {
            text: "Loading repositories…",
            warning: false,
        })
    );
}

// ---- Names and hosts -----------------------------------------------------------------------------------------------

/// `name:` takes its whole trimmed value as the name, colons included; `host:` filters the registry by its name or its
/// listed label, `host:local` finds the local row under any alias, `host:` alone lists every host, and an exact name
/// preselects its row. Why: the two labels exist so that a name or a host can be chosen without the other kinds
/// competing (old `name_and_host_labels_offer_only_their_intended_actions`).
#[test]
fn name_and_host_labels_offer_only_their_own_rows() {
    let draft = Draft::agent(None);
    assert_eq!(draft.rows("NAME:  fix: parser  "), name("fix: parser"));
    let ids = |query: &str| -> Vec<i64> {
        draft
            .rows(query)
            .into_iter()
            .map(|row| match row {
                Row::Host { id, .. } => id,
                other => panic!("{query}: not a host row: {other:?}"),
            })
            .collect()
    };
    assert_eq!(ids("host:local"), vec![1]);
    assert_eq!(ids("host:LOCAL"), vec![1]);
    assert_eq!(ids("host:BUILD"), vec![2, 3]);
    assert_eq!(
        ids("host:connecting"),
        vec![2],
        "the label's phase matches too"
    );
    assert_eq!(ids("host:"), vec![1, 2, 3]);
    assert!(ids("host:missing").is_empty());
    assert!(
        draft
            .rows("build")
            .iter()
            .all(|row| row.group() != Group::Hosts),
        "hosts need host:"
    );
    // `build.example` comes first in the registry, but `build` is the exact name.
    assert_eq!(draft.search("host:build").default, 1);
}

/// A right-to-left name must not reorder the missing sandbox's phase. Search still matches the raw name
/// across the phase boundary, while the accessible name spells out hidden characters.
#[test]
fn a_missing_sandbox_keeps_its_phase_outside_the_host_name() {
    let mut draft = Draft::agent(None);
    let mut sandbox = crate::hosts::tests::made_from(4, "שרת\u{200F}", "web", false);
    sandbox.state = farhelm_proto::ui_channel::HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: "missing sandbox".into(),
    };
    let environment = sandbox.environment.as_mut().unwrap();
    environment.running_state = farhelm_proto::EnvironmentRunningState::NotRunning;
    environment.confirmed_missing = true;
    draft.hosts = vec![sandbox];

    let rows = draft.rows("host:שרת\u{200F} (unreachable)");
    assert_eq!(rows.len(), 1);
    let words = rows[0].words("host", &Default::default());
    assert_eq!(
        words.accessible_name().as_ref(),
        "Host: שרת<U+200F> (Unreachable)"
    );
    assert!(crate::host_text::tests::paints_isolated(
        &words.drawn_text(),
        "שרת<U+200F>"
    ));
}

/// Session-owned hosts (a container or sandbox made for one session) are never offered. Why: a new session cannot be
/// placed on another session's own environment (the host list shows one only while it is already the chosen host).
#[test]
fn session_owned_hosts_are_not_offered() {
    let mut draft = Draft::agent(None);
    draft.hosts[1].is_session_owned = true;
    assert_eq!(draft.rows("host:").len(), 2);
}

// ---- Permissions ---------------------------------------------------------------------------------------------------

/// `perms:` lists exactly the choices the chosen agent type offers, in the fixed order, matching each choice's word by
/// its start. Why: the search must never offer a mode the helm would refuse for that agent, and the table that decides
/// is the shared one in `farhelm-proto` (old `permission_search_actions_follow_harness_capabilities`).
#[test]
fn permission_rows_follow_the_agents_capabilities() {
    use SearchPermission::{Approve, Chat, Custom, Guarded, SmartApprove, Yolo};
    let perms = |harness: LaunchHarness, query: &str| Draft::agent(Some(harness)).rows(query);
    assert_eq!(
        perms(LaunchHarness::Codex, "perms:"),
        permissions(&[Yolo, Guarded, Custom])
    );
    assert_eq!(perms(LaunchHarness::Codex, "perms:y"), permissions(&[Yolo]));
    assert_eq!(
        perms(LaunchHarness::Codex, "perms:g"),
        permissions(&[Guarded])
    );
    assert_eq!(perms(LaunchHarness::Pi, "perms:"), permissions(&[Yolo]));
    assert_eq!(
        perms(LaunchHarness::Goose, "perms:"),
        permissions(&[Yolo, Approve, SmartApprove, Chat])
    );
    assert_eq!(
        perms(LaunchHarness::Omp, "perms:"),
        permissions(&[Yolo, Guarded, Custom, Approve])
    );
    // Nobody can launch it, so it counts as no agent type (R-6HS4Y).
    assert_eq!(
        perms(LaunchHarness::Cursor, "perms:"),
        permissions(&[Yolo, Guarded])
    );
    assert!(perms(LaunchHarness::Pi, "perms:default").is_empty());
    assert_eq!(
        perms(LaunchHarness::Goose, "perms:smart"),
        permissions(&[SmartApprove])
    );
    assert_eq!(
        perms(LaunchHarness::Goose, "perms:smart approve"),
        permissions(&[SmartApprove])
    );
    // By the word's start only: these are inside `guarded` and `approve`.
    assert!(perms(LaunchHarness::Codex, "perms:ar").is_empty());
    assert!(perms(LaunchHarness::Goose, "perms:prove").is_empty());
    assert!(Draft::command().rows("perms:yolo").is_empty());
}

/// Before an agent type is chosen, `yolo` and `guarded`, bare (by any part of the word) or after `perms:`, offer
/// exactly their one row on the Agent tab and nothing on the Command tab; other permission words need a harness. Why:
/// YOLO and Guarded are the two choices a draft can hold before its agent, and the Command tab declares YOLO separately
/// (old `permissions_before_a_harness_belong_only_to_the_agent_tab` and
/// `bare_yolo_and_guarded_offer_permissions_and_preselect_exactly`).
#[test]
fn bare_yolo_and_guarded_work_before_a_harness_on_the_agent_tab_only() {
    let agent = Draft::agent(None);
    assert_eq!(agent.rows("yolo"), permissions(&[SearchPermission::Yolo]));
    assert_eq!(
        agent.rows("GUARDED"),
        permissions(&[SearchPermission::Guarded])
    );
    // Part of `guarded` and of no agent's name, which would add that agent's row.
    assert_eq!(
        agent.rows("uard"),
        permissions(&[SearchPermission::Guarded])
    );
    assert_eq!(
        agent.rows("perms:y"),
        permissions(&[SearchPermission::Yolo])
    );
    assert_eq!(
        agent.rows("perms:guarded"),
        permissions(&[SearchPermission::Guarded])
    );
    assert!(agent.rows("approve").is_empty());
    assert!(agent.rows("perms:approve").is_empty());
    let command = Draft::command();
    assert_eq!(command.rows("yolo"), name("yolo"));
    let codex = Draft::agent(Some(LaunchHarness::Codex));
    assert!(
        !codex
            .rows("custom")
            .contains(&Row::Permission(SearchPermission::Custom)),
        "an unlabelled query offers only YOLO and Guarded"
    );
}

// ---- Efforts and models --------------------------------------------------------------------------------------------

/// Effort rows are offered only with an agent type chosen, from the chosen model's own efforts or else every effort
/// the agent's catalog models offer; `effort:` lists Default first when the agent has an effort control at all, with or
/// without a catalog, and an unlabelled `default` never offers it. Why: an effort the model does not take would be
/// refused at launch (old `search_offers_efforts_only_for_a_selected_compatible_harness` and
/// `scoped_default_effort_follows_harness_capability_without_a_catalog`).
#[test]
fn effort_rows_follow_the_agent_and_its_model() {
    let codex = Draft::agent(Some(LaunchHarness::Codex));
    assert_eq!(
        codex.rows("effort:"),
        efforts(&[
            None,
            Some(LaunchEffort::Low),
            Some(LaunchEffort::Medium),
            Some(LaunchEffort::High)
        ])
    );
    let fast = Draft {
        model: Some("gpt-fast"),
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    assert_eq!(
        fast.rows("effort:"),
        efforts(&[None, Some(LaunchEffort::Low), Some(LaunchEffort::High)])
    );
    assert_eq!(fast.rows("hi"), efforts(&[Some(LaunchEffort::High)]));
    let no_catalog = Draft {
        catalog: None,
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    assert_eq!(no_catalog.rows("effort:"), efforts(&[None]));
    assert!(
        Draft::agent(Some(LaunchHarness::GrokBuild))
            .rows("effort:")
            .is_empty()
    );
    assert!(!codex.rows("default").contains(&Row::Effort(None)));
    assert!(Draft::command().rows("effort:").is_empty());
}

/// Until the model list is read, an effort word or an `effort:` query over a built-in agent with efforts offers no rows
/// and says that the efforts are loading, or that they could not be loaded. `effort:default` still offers its row, since
/// Default does not come from the list. Why: "high" and Enter used to name the session "high" while the effort stayed
/// unchanged.
#[test]
fn effort_words_wait_for_the_model_list() {
    let unread = |pending| Draft {
        catalog: None,
        catalog_pending: pending,
        ..Draft::agent(Some(LaunchHarness::Codex))
    };
    for (pending, text) in [
        (true, "Loading efforts…"),
        (
            false,
            "Couldn't load efforts. Use Retry next to the model list error, then try again.",
        ),
    ] {
        for query in ["high", "HIGH", "minimal", "effort:high"] {
            let results = unread(pending).search(query);
            assert!(results.rows.is_empty(), "{query}: {results:?}");
            assert_eq!(
                results.message,
                Some(Message {
                    text,
                    warning: !pending
                }),
                "{query}"
            );
        }
        assert_eq!(unread(pending).rows("effort:default"), efforts(&[None]));
    }
}

/// The wait covers only whole effort words over an agent whose efforts the model list names. A longer word, a custom
/// agent, an agent without efforts, the Command tab, and a list that has been read keep naming the session, and rows
/// that do match still show. During the wait itself, `name:` still names the session with the word. Why: anywhere else
/// there is nothing to wait for, so the word gets the name row that other unmatched text gets (R-CZ78B).
#[test]
fn only_an_awaited_effort_word_is_held_back_from_the_name_row() {
    let unread = |draft| Draft {
        catalog: None,
        catalog_pending: true,
        ..draft
    };
    let codex = || Draft::agent(Some(LaunchHarness::Codex));
    assert_eq!(unread(codex()).rows("highway"), name("highway"));
    assert_eq!(unread(codex()).rows("default"), name("default"));
    assert_eq!(unread(codex()).rows("name:high"), name("high"));
    for harness in [LaunchHarness::Custom, LaunchHarness::OpenCode] {
        assert_eq!(
            unread(Draft::agent(Some(harness))).rows("high"),
            name("high"),
            "{harness:?}"
        );
    }
    assert_eq!(unread(Draft::command()).rows("high"), name("high"));
    assert_eq!(
        codex().rows("ultra"),
        name("ultra"),
        "a read list settles that no model offers it"
    );
    let with_folder = unread(with_history(
        Some(LaunchHarness::Codex),
        Vec::new(),
        &["/work/high"],
    ));
    assert_eq!(
        with_folder.rows("high"),
        vec![Row::Folder("/work/high".to_owned())]
    );
}

/// With an agent type chosen on the Agent tab, model rows are that agent's catalog models; with none, or on the
/// Command tab, every agent's, each with its owner, in catalog order. An unlabelled colon id still finds its model, and
/// under `model:` the exact id is preselected even when a longer one comes first. Why: choosing another agent's model
/// switches the agent, which the search must offer only when no agent is chosen (old
/// `search_models_follow_the_selected_harness` and `scoped_harness_and_model_exact_words_select_the_matching_row`).
#[test]
fn model_rows_follow_the_chosen_agent() {
    assert_eq!(
        Draft::agent(Some(LaunchHarness::Claude)).rows("model:"),
        vec![model("claude", LaunchHarness::Claude)]
    );
    let every = vec![
        model("gpt-fast", LaunchHarness::Codex),
        model("medium-context", LaunchHarness::Codex),
        model("claude", LaunchHarness::Claude),
    ];
    assert_eq!(Draft::agent(None).rows("model:"), every);
    assert_eq!(
        Draft {
            harness: Some(LaunchHarness::Claude),
            ..Draft::command()
        }
        .rows("model:"),
        every
    );
    let mut colon = Draft::agent(None);
    colon.catalog = Some(vec![LaunchCatalogModel {
        id: "vendor:model:v2".into(),
        family: "vendor:model:v2".into(),
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: vec![],
    }]);
    assert_eq!(
        colon.rows("vendor:model:v2"),
        vec![model("vendor:model:v2", LaunchHarness::Codex)]
    );
    assert_eq!(
        colon.rows("model:vendor:model:v2"),
        vec![model("vendor:model:v2", LaunchHarness::Codex)]
    );
    let mut longer_first = Draft::agent(None);
    longer_first.catalog = Some(vec![
        LaunchCatalogModel {
            id: "gpt-fast-x".into(),
            family: "gpt-fast-x".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        },
        LaunchCatalogModel {
            id: "gpt-fast".into(),
            family: "gpt-fast".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        },
    ]);
    assert_eq!(longer_first.search("model:GPT-FAST").default, 1);
}

/// Every agent type stays discoverable by search, and `harness:` alone lists
/// them in the launcher's order. An agent type missing from search could only be chosen by hand (old
/// `scoped_and_unscoped_search_offer_omp`). Typing "antigravity" offers both the TUI agent and its ACP variant,
/// TUI first, since the variant's name begins with the same word.
#[test]
fn every_agent_type_is_discoverable() {
    let draft = Draft::agent(None);
    let harnesses = draft.rows("harness:");
    assert_eq!(harnesses.len(), LaunchHarness::BUILT_INS.len());
    assert!(draft.rows("harness:cursor").is_empty());
    assert!(harnesses.windows(3).any(|group| {
        group
            == [
                Row::Harness(LaunchHarness::Claude),
                Row::Harness(LaunchHarness::ClaudeDirect),
                Row::Harness(LaunchHarness::Antigravity),
            ]
    }));
    assert_eq!(draft.rows("omp"), vec![Row::Harness(LaunchHarness::Omp)]);
    assert_eq!(
        draft.rows("grok"),
        vec![Row::Harness(LaunchHarness::GrokBuild)]
    );
    assert_eq!(
        draft.rows("antigravity"),
        vec![
            Row::Harness(LaunchHarness::Antigravity),
            Row::Harness(LaunchHarness::AntigravityAcp),
        ]
    );
    assert_eq!(
        draft.rows("harness:open"),
        vec![Row::Harness(LaunchHarness::OpenCode)]
    );
}

// ---- Order and the preselected row ---------------------------------------------------------------------------------

/// Rows come grouped in the fixed order (names, hosts, agent types, models, efforts, permissions, folders), and an
/// exact unlabelled word preselects an effort before a permission, a model and an agent type, else the first row.
/// Why: `medium` must land on the effort and not a model named `medium-context`, while `claude` lands on the model
/// named exactly that (old `grouped_search_results_places_efforts_between_models_and_folders` and
/// `default_search_index_prefers_exact_specific_words`).
#[test]
fn rows_are_grouped_and_the_exact_word_is_preselected() {
    let codex = Draft::agent(Some(LaunchHarness::Codex));
    let medium = codex.search("medium");
    assert_eq!(
        medium.rows,
        vec![
            model("medium-context", LaunchHarness::Codex),
            Row::Effort(Some(LaunchEffort::Medium))
        ]
    );
    assert_eq!(medium.default, 1);
    let groups: Vec<Group> = medium
        .groups()
        .into_iter()
        .map(|(group, _)| group)
        .collect();
    assert_eq!(groups, vec![Group::Models, Group::Efforts]);

    let claude = Draft::agent(None).search("claude");
    assert_eq!(
        claude.rows,
        vec![
            Row::Harness(LaunchHarness::Claude),
            Row::Harness(LaunchHarness::ClaudeDirect),
            model("claude", LaunchHarness::Claude)
        ]
    );
    assert_eq!(claude.default, 2);

    let partial = Draft::agent(None).search("c");
    assert!(partial.rows.len() > 1);
    assert_eq!(partial.default, 0, "no exact word: the first row");
}

/// A path-shaped value (starting with `/`, `~` or `.`, or holding a slash) offers "Use this path" with the value as
/// typed, unlabelled or under `folder:`, in the Folders group after every other kind. Why: typing a folder and pressing
/// Enter must set it, and `folder:` is how to say a word is a folder; `gh:` names a repository, so it never offers a
/// local path (old `path_search_groups_explicit_actions_before_folder_history`, without the history rows, and
/// `scoped_search_empty_kinds_are_bounded_and_gh_is_local_free`).
#[test]
fn a_path_offers_use_this_path() {
    let draft = Draft::agent(None);
    assert_eq!(
        draft.rows("~/src"),
        vec![
            Row::UsePath("~/src".to_owned()),
            Row::BrowsePath("~/src".to_owned())
        ]
    );
    assert_eq!(
        draft.rows("folder: ./a b "),
        vec![
            Row::UsePath("./a b".to_owned()),
            Row::BrowsePath("./a b".to_owned())
        ]
    );
    assert!(draft.rows("folder:plain").is_empty());
    assert!(
        draft.rows("gh:gh:owner/repo").is_empty(),
        "gh: offers no local rows"
    );
    assert!(draft.rows("gh:/tmp").is_empty(), "gh: offers no local rows");
    let mixed = Draft {
        catalog: Some(vec![LaunchCatalogModel {
            id: "org/model".into(),
            family: "model".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![],
        }]),
        ..Draft::agent(None)
    };
    assert_eq!(
        mixed.rows("org/"),
        vec![
            model("org/model", LaunchHarness::Codex),
            Row::UsePath("org/".to_owned()),
            Row::BrowsePath("org/".to_owned())
        ]
    );
}

// ---- The launch history: saved folders, recent setups and past models ----------------------------------------------

/// The chosen host as the history rows name it.
fn placement() -> super::view::HostLabel {
    HostText::from_host("Local (this machine)").into()
}

/// A launch of `harness` with `model` (else its default) in the folder `cwd`, every other choice left to its default.
fn launch(cwd: &str, harness: LaunchHarness, model: Option<&str>) -> LaunchHistoryEntry {
    LaunchHistoryEntry {
        host: 1,
        target: None,
        github_repo: None,
        canonical_cwd: Some(cwd.to_owned()),
        cwd: cwd.to_owned(),
        selection: LaunchSelection {
            custom_agent: None,
            harness,
            model: model.map(str::to_owned),
            effort: None,
            permissions: None,
            permission_flags: None,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: None,
            container: None,
        },
        created_at: 0,
        creation_seq: None,
    }
}

/// A saved folder, as typed.
fn folder(display: &str) -> FolderHistoryEntry {
    FolderHistoryEntry {
        host: 1,
        canonical_cwd: display.to_owned(),
        canonical_proven: true,
        display_cwd: display.to_owned(),
        created_at: 0,
        creation_seq: None,
    }
}

/// A draft on the Agent tab with `harness` chosen, whose host's history holds `launches` and `folders`, newest first.
fn with_history(
    harness: Option<LaunchHarness>,
    launches: Vec<LaunchHistoryEntry>,
    folders: &[&str],
) -> Draft {
    Draft {
        history: Some(LaunchHistoryReply {
            launches,
            folders: folders.iter().map(|path| folder(path)).collect(),
            checkout_config_revision: 1,
            needs_checkout_root: false,
        }),
        ..Draft::agent(harness)
    }
}

fn recent(entry: LaunchHistoryEntry) -> Row {
    Row::Recent {
        entry: Box::new(entry),
        placement: placement(),
    }
}

fn history_model(id: &str, harness: LaunchHarness) -> Row {
    Row::HistoryModel {
        id: id.to_owned(),
        harness,
    }
}

/// Searching history must not restore a retired setup indirectly via a past model row. Another agent
/// can still use that same literal spelling, and the folder remains a destination in its own right.
#[test]
fn a_retired_model_owner_disappears_from_history_search() {
    let id = "composer-2.5";
    let other = launch("/other", LaunchHarness::Claude, Some(id));
    let draft = with_history(
        None,
        vec![
            launch("/work", LaunchHarness::Cursor, Some(id)),
            other.clone(),
        ],
        &["/work"],
    );
    assert_eq!(draft.rows("recent:"), vec![recent(other)]);
    assert_eq!(
        draft.rows("model:composer"),
        vec![history_model(id, LaunchHarness::Claude)]
    );
    assert_eq!(draft.rows("folder:work"), vec![Row::Folder("/work".into())]);
}

/// A typed path offers "Use this path" first, then every saved folder holding the text, in the history's order
/// (newest first) and uncapped. Why: the typed path is what Enter takes, and the saved folders are the next best
/// guesses (old `path_search_groups_explicit_actions_before_folder_history`, less its Browse row, which is not built).
#[test]
fn a_typed_path_comes_before_the_saved_folders() {
    let draft = with_history(
        None,
        Vec::new(),
        &["~/work/helm", "/srv/other", "~/work/helm-old"],
    );
    assert_eq!(
        draft.rows("~/work/helm"),
        vec![
            Row::UsePath("~/work/helm".to_owned()),
            Row::BrowsePath("~/work/helm".to_owned()),
            Row::Folder("~/work/helm".to_owned()),
            Row::Folder("~/work/helm-old".to_owned()),
        ]
    );
    // A word that is not a path still finds saved folders, and is not taken as a session name.
    assert_eq!(
        draft.rows("srv"),
        vec![Row::Folder("/srv/other".to_owned())]
    );
}

/// `folder:` alone lists every saved folder and `recent:` alone every recent setup, while an empty unlabelled box
/// offers nothing and `gh:` offers nothing local. Why: a bare label is how to browse one kind, and an empty box must not
/// cover the launcher (old `scoped_search_empty_kinds_are_bounded_and_gh_is_local_free`).
#[test]
fn a_bare_label_lists_its_whole_kind() {
    let codex = launch("/a", LaunchHarness::Codex, None);
    let draft = with_history(None, vec![codex.clone()], &["/a", "/b"]);
    assert_eq!(
        draft.rows("folder:"),
        vec![Row::Folder("/a".to_owned()), Row::Folder("/b".to_owned())]
    );
    assert_eq!(draft.rows("RECENT:"), vec![recent(codex)]);
    assert!(draft.rows("").is_empty());
    assert!(draft.rows("gh:/a").is_empty());
}

/// Direct agents say who draws their interface in parentheses, and people keep Farhelm's own checkouts in folders
/// named after it (R-EYQVX). With an editable folder, `helm` preselects a matching saved folder or, failing that,
/// a setup in a matching folder. All three agents come last, even for `h` which also matches Bash and Zsh in their own
/// group. Without a folder or setup, `farhelm` picks the first direct agent, as `harness:farhelm` always does.
#[test]
fn an_agent_found_only_in_parentheses_ranks_below_folders_and_setups() {
    let agent = Row::Harness(LaunchHarness::CodexDirect);
    let other = Row::Harness(LaunchHarness::AntigravityAcp);
    assert_eq!(
        agent
            .words("w", &Default::default())
            .accessible_name()
            .as_ref(),
        "Agent: Codex (Farhelm)",
        "the premise"
    );
    let entry = launch("/home/dev/farhelm", LaunchHarness::Codex, None);
    let saved = Row::Folder("/home/dev/farhelm".into());
    let mut draft = with_history(None, vec![entry.clone()], &["/home/dev/farhelm"]);
    let both = draft.search("helm");
    assert_eq!(both.default, 0);
    assert_eq!(
        both.rows,
        vec![
            saved.clone(),
            recent(entry.clone()),
            agent.clone(),
            Row::Harness(LaunchHarness::ClaudeDirect),
            other.clone()
        ]
    );

    assert_eq!(
        draft.rows("h"),
        [
            Row::Harness(LaunchHarness::Bash),
            Row::Harness(LaunchHarness::Zsh),
            saved,
            recent(entry.clone()),
            agent.clone(),
            Row::Harness(LaunchHarness::ClaudeDirect),
            other.clone(),
        ]
    );

    draft.history.as_mut().unwrap().folders.clear();
    let setup = draft.search("helm");
    assert_eq!(setup.rows[setup.default], recent(entry));

    for query in ["harness:farhelm", "harness:helm"] {
        let labelled = draft.search(query);
        assert_eq!(labelled.rows[labelled.default], agent, "{query}");
    }
    assert_eq!(
        draft.rows("harness:h"),
        [
            agent.clone(),
            Row::Harness(LaunchHarness::ClaudeDirect),
            other,
            Row::Harness(LaunchHarness::Bash),
            Row::Harness(LaunchHarness::Zsh),
        ]
    );
    draft.history = None;
    let alone = draft.search("farhelm");
    assert_eq!(alone.rows[alone.default], agent);
}

/// A setup that matches by folder and still appears in history, but can't fill the draft (R-TWC9W).
fn retired_setup() -> LaunchHistoryEntry {
    let mut entry = launch("/farhelm-old", LaunchHarness::Codex, None);
    entry.selection = super::recents_view_tests::retired_container(entry.selection);
    entry
}

/// Typing `farhelm` shouldn't change projects just because a previous session used a direct agent.
/// Even a retired project match can't promote those setups. Explicit searches keep history order
/// but default to the first usable setup, even when it matches only in parentheses.
#[test]
fn suffix_only_setups_yield_to_agents_with_either_folder_policy() {
    let weak = launch("/other", LaunchHarness::CodexDirect, None);
    let another = launch("/elsewhere", LaunchHarness::AntigravityAcp, None);
    for folder_fixed in [false, true] {
        for (launches, first_usable) in [
            (vec![weak.clone(), another.clone()], 0),
            (vec![retired_setup(), weak.clone()], 1),
        ] {
            let setups: Vec<_> = launches.iter().cloned().map(recent).collect();
            let draft = Draft {
                folder_fixed,
                ..with_history(None, launches, &[])
            };
            let scoped = draft.search("recent:farhelm");
            assert_eq!(scoped.rows, setups);
            assert_eq!(scoped.default, first_usable);
            let agents = draft.rows("harness:farhelm");
            assert_eq!(agents[0], Row::Harness(LaunchHarness::CodexDirect));
            let result = draft.search("FaRhElM");
            assert_eq!(result.rows[result.default], agents[0]);
            assert_eq!(result.rows, [agents, setups].concat());
        }
    }
}

/// A missing target stays visible in history but can't win Enter just because
/// its setup was more recent. With no usable match nothing is preselected.
#[test]
fn missing_targets_keep_search_order_without_winning_enter() {
    let gone = launch("/farhelm-gone", LaunchHarness::Claude, None);
    let usable = launch("/farhelm-here", LaunchHarness::Codex, None);
    for launches in [vec![gone.clone()], vec![gone.clone(), usable]] {
        let expected = launches.iter().cloned().map(recent).collect::<Vec<_>>();
        let draft = Draft {
            missing_setup: |entry| entry.cwd == "/farhelm-gone",
            ..with_history(None, launches, &[])
        };
        let result = draft.search("recent:farhelm");
        assert_eq!(result.rows, expected);
        assert_eq!(result.default, 1);
    }
}

/// A direct agent's suffix mustn't mask a second hit in the destination or model. Scope model
/// suggestions to another agent so the setup competes with agents without a separate past-model row.
#[test]
fn the_first_usable_match_beyond_the_suffix_wins_without_reordering_history() {
    let weak = launch("/other", LaunchHarness::CodexDirect, None);
    let retired = retired_setup();
    let last = launch("/farhelm-last", LaunchHarness::Claude, None);
    for folder_fixed in [false, true] {
        for first in [
            launch("/Farhelm", LaunchHarness::CodexDirect, None),
            launch(
                "/work",
                LaunchHarness::CodexDirect,
                Some("my-Farhelm-model"),
            ),
        ] {
            let launches = vec![weak.clone(), retired.clone(), first.clone(), last.clone()];
            let setups: Vec<_> = launches.iter().cloned().map(recent).collect();
            let draft = Draft {
                folder_fixed,
                ..with_history(Some(LaunchHarness::Claude), launches, &[])
            };
            let scoped = draft.search("recent:farhelm");
            assert_eq!(scoped.rows, setups);
            assert_eq!(scoped.default, 0);
            let result = draft.search("farhelm");
            assert_eq!(result.rows[result.default], recent(first));
            assert_eq!(
                result.rows,
                [setups, draft.rows("harness:farhelm")].concat()
            );
        }
    }
}

/// A new environment fixes its folder but a whole setup can take the draft elsewhere. Skip the retired container
/// setup for Enter without splitting the group or changing the order in which the user sees the setups (R-EYQVX).
#[test]
fn fixed_folder_prefers_the_first_usable_matching_setup() {
    let retired = retired_setup();
    let first = launch("/farhelm", LaunchHarness::Claude, None);
    let second = launch("/farhelm-other", LaunchHarness::Codex, None);
    let draft = Draft {
        folder_fixed: true,
        ..with_history(
            None,
            vec![retired.clone(), first.clone(), second.clone()],
            &["/farhelm"],
        )
    };
    let setups = [recent(retired), recent(first), recent(second)];
    let scoped = draft.search("recent:farhelm");
    assert_eq!(scoped.rows, setups);
    assert_eq!(scoped.default, 1, "Enter skips the retired first row");

    let result = draft.search("farhelm");
    assert_eq!(
        result
            .groups()
            .into_iter()
            .map(|(group, _)| group)
            .collect::<Vec<_>>(),
        [Group::RecentSetups, Group::Harnesses, Group::Folders]
    );
    assert_eq!(&result.rows[..3], &setups);
    assert_eq!(result.rows[result.default], setups[1]);

    // Even with a usable setup and parenthetical agents, the earlier shell group keeps Enter.
    let shells = draft.search("h");
    assert_eq!(
        shells.rows[shells.default],
        Row::Harness(LaunchHarness::Bash)
    );
}

/// A setup that doesn't match the query can't promote a retired match. Replace rules out even a matching setup
/// because it holds the destination. In either case, and with no matching setup, Enter takes the first agent (R-EYQVX).
#[test]
fn unavailable_history_ranks_after_parenthetical_agents() {
    let retired = retired_setup();
    let usable = launch("/farhelm", LaunchHarness::Claude, None);
    let unrelated = launch("/other", LaunchHarness::Claude, None);
    for (recents_held, launches, expected) in [
        (false, vec![], vec![]),
        (
            false,
            vec![retired.clone(), unrelated],
            vec![recent(retired)],
        ),
        (true, vec![usable.clone()], vec![recent(usable)]),
    ] {
        let draft = Draft {
            folder_fixed: true,
            recents_held,
            ..with_history(None, launches, &["/farhelm"])
        };
        let agents = draft.rows("harness:farhelm");
        assert_eq!(agents[0], Row::Harness(LaunchHarness::CodexDirect));
        let folders = draft.rows("folder:farhelm");
        assert_eq!(folders, [Row::Folder("/farhelm".into())]);
        assert_eq!(draft.rows("recent:farhelm"), expected);
        let result = draft.search("farhelm");
        assert_eq!(result.rows[result.default], agents[0]);
        assert_eq!(result.rows, [agents, folders, expected].concat());
    }
}

/// The fixed-folder exception needs a built-in match and all such matches must be in parentheses. In particular
/// it can't move history around for unrelated queries or take over a model family or shell shortcut.
#[test]
fn fixing_the_folder_keeps_other_search_priorities() {
    let path = "/project/alias/sonnet/bash";
    let mut draft = with_history(
        None,
        vec![launch(path, LaunchHarness::Claude, Some("bash"))],
        &[path],
    );
    // A substring hit ahead of the family ensures that defaulting to row zero would be observable.
    draft.catalog.as_mut().unwrap()[0].id = "sonnet-extra".into();
    let mixed = draft.search("l");
    assert!(mixed.rows.contains(&Row::Harness(LaunchHarness::Claude)));
    assert!(
        mixed
            .rows
            .contains(&Row::Harness(LaunchHarness::AntigravityAcp))
    );
    let unrelated = draft.search("project");
    assert_eq!(unrelated.rows[0], Row::Folder(path.into()));
    assert!(matches!(unrelated.rows[1], Row::Recent { .. }));
    draft.folder_fixed = true;
    assert_eq!(draft.search("l"), mixed);
    assert_eq!(draft.search("project"), unrelated);
    let shell = draft.search("bash");
    assert_eq!(shell.rows[shell.default], Row::Harness(LaunchHarness::Bash));
    let family = draft.search("sonnet");
    assert_eq!(family.rows[0], model("sonnet-extra", LaunchHarness::Codex));
    assert_eq!(
        family.rows[family.default],
        model("claude", LaunchHarness::Claude)
    );
}

/// The group of built-in agents moves as a whole, so its heading shows once. Specified, with a matching folder: `l`,
/// which Claude's name holds too, leaves the group above the folder, with every agent in it together; `(`, which only
/// the parentheses hold, moves it below.
#[test]
fn agents_that_match_by_name_keep_the_group_in_its_place() {
    let draft = with_history(None, Vec::new(), &["/srv/old (l)"]);
    let groups = |query: &str| {
        let mut groups: Vec<_> = draft
            .rows(query)
            .iter()
            .map(|row| row.group().label())
            .collect();
        groups.dedup();
        groups
    };
    let by_name = draft.rows("l");
    assert!(by_name.contains(&Row::Harness(LaunchHarness::Claude)));
    assert!(by_name.contains(&Row::Harness(LaunchHarness::AntigravityAcp)));
    let listed = groups("l");
    assert_eq!(listed.first(), Some(&"Agents"), "{listed:?}");
    assert_eq!(
        listed.iter().filter(|label| **label == "Agents").count(),
        1,
        "{listed:?}"
    );
    assert_eq!(groups("("), ["Folders", "Agents"]);
}

/// `folder:` offers only folders and `recent:` only recent setups, while unlabelled text offers both. Why: a label
/// narrows the search to one kind; a setup that started in a folder is not a folder (old
/// `folder_scope_does_not_broaden_into_unlabelled_recent_search`).
#[test]
fn a_label_does_not_broaden_into_the_other_history_kind() {
    let codex = launch("/home/u/project", LaunchHarness::Codex, None);
    let draft = with_history(None, vec![codex.clone()], &["/home/u/project"]);
    let saved = Row::Folder("/home/u/project".to_owned());
    assert_eq!(draft.rows("folder:project"), vec![saved.clone()]);
    assert_eq!(draft.rows("recent:project"), vec![recent(codex.clone())]);
    assert_eq!(draft.rows("project"), vec![saved, recent(codex)]);
}

/// Saved folders and recent setups match the folder as it was typed, so the visible `<U+202E>` spelling of a hidden
/// character matches only a folder that literally holds that text. Why: what is drawn escaped must not stand for the
/// character it hides, or typing the escape would find a folder whose name reads differently (old
/// `folder_and_recent_search_match_raw_paths`).
#[test]
fn history_rows_match_the_raw_folder() {
    let hidden = launch("/tmp/\u{202e}x", LaunchHarness::Codex, None);
    let literal = launch("/tmp/<U+202E>y", LaunchHarness::Codex, None);
    let draft = with_history(
        None,
        vec![hidden, literal.clone()],
        &["/tmp/\u{202e}x", "/tmp/<U+202E>y"],
    );
    assert_eq!(
        draft.rows("folder:<u+202e>"),
        vec![Row::Folder("/tmp/<U+202E>y".to_owned())]
    );
    assert_eq!(draft.rows("recent:<u+202e>"), vec![recent(literal)]);
    assert_eq!(
        draft.rows("folder:\u{202e}"),
        vec![Row::Folder("/tmp/\u{202e}x".to_owned())],
        "the hidden character itself finds the folder holding it"
    );
}

/// An unlabelled query matches a setup by destination, agent type and model, excluding effort and permissions,
/// and it sits last, after the agent types and models the same word finds. Why: each row is one kind of choice, and a
/// word naming an agent type should offer the type itself before whole setups (old `search_keeps_choice_kinds_separate`).
#[test]
fn recent_setups_match_their_place_agent_and_model() {
    let mut claude = launch("/w", LaunchHarness::Claude, None);
    claude.selection.effort = Some(LaunchEffort::Max.into());
    let draft = with_history(None, vec![claude.clone()], &[]);
    assert_eq!(
        draft.rows("clau"),
        vec![
            Row::Harness(LaunchHarness::Claude),
            Row::Harness(LaunchHarness::ClaudeDirect),
            model("claude", LaunchHarness::Claude),
            recent(claude),
        ]
    );
    let recents = |query: &str| {
        draft
            .rows(query)
            .into_iter()
            .filter(|row| row.group() == Group::RecentSetups)
            .count()
    };
    assert_eq!(recents("max"), 0);
    assert_eq!(recents("guarded"), 0);
    assert_eq!(recents("recent:max"), 1);
    assert_eq!(recents("recent:guarded code"), 1);
    assert_eq!(recents("recent:/w"), 1);
    let custom = launch("/v", LaunchHarness::Codex, Some("zz-model"));
    let by_model = with_history(None, vec![custom.clone()], &[]);
    assert_eq!(
        by_model.rows("recent:zz"),
        vec![recent(custom)],
        "the model is matched"
    );
}

/// A scoped search can combine raw saved values and the words on one row.
/// Bare effort and permission words must still be useful for editing the draft.
#[test]
fn recent_words_describe_one_setup_in_any_order() {
    let path = "/home/example/src/widgets";
    let mut entry = launch(path, LaunchHarness::Codex, Some("fast"));
    entry.selection.effort = Some(LaunchEffort::High.into());
    entry.selection.wrapper_prefix = Some(vec!["wrap".into(), "x\u{200f}".into()]);
    let draft = with_history(None, vec![entry.clone()], &[path]);
    for query in [
        "recent:HIGH wrap local",
        "recent:codex   widgets",
        "recent:~/src",
        "recent:guarded fast",
        "recent:x\u{200f}",
    ] {
        assert_eq!(draft.rows(query), vec![recent(entry.clone())], "{query}");
    }
    assert!(draft.rows("recent:<u+200f>").is_empty());
    assert!(!draft.rows("high").contains(&recent(entry.clone())));
    assert!(draft.rows("~/src").contains(&recent(entry)));
    for query in ["~/src", "folder:~/src"] {
        assert!(draft.rows(query).contains(&Row::Folder(path.into())));
    }
    for agent in [LaunchHarness::Pi, LaunchHarness::Goose] {
        let draft = with_history(None, vec![launch("/w", agent, None)], &[]);
        assert_eq!(draft.rows("recent:yolo").len(), 1);
        assert!(
            !draft
                .rows("yolo")
                .iter()
                .any(|row| row.group() == Group::RecentSetups)
        );
    }
}

/// Shell summaries omit all agent settings. Even the implicit Default label
/// would create a false hit for a choice that cannot be made on a shell.
#[test]
fn recent_shells_match_only_their_visible_shell_words() {
    for shell in [LaunchHarness::Bash, LaunchHarness::Zsh] {
        let draft = with_history(None, vec![launch("/w", shell, None)], &[]);
        assert_eq!(draft.rows("recent:shell").len(), 1);
        for query in ["recent:default", "recent:terminal", "recent:yolo"] {
            assert!(draft.rows(query).is_empty(), "{query}");
        }
    }
}

/// A saved setup follows a registration through renames. The ID still finds the setup when the registration is gone.
#[test]
fn custom_recent_search_matches_the_saved_id_and_current_name() {
    let mut entry = launch("/work", LaunchHarness::Custom, None);
    entry.selection.custom_agent = Some("checkout-helper".into());
    let mut draft = with_history(None, vec![entry.clone()], &[]);
    draft
        .custom_agents
        .push(farhelm_proto::custom_agents::CustomAgent {
            id: "checkout-helper".into(),
            display_name: "Équipe Code".into(),
            command: "helper".into(),
            supports_resumption: false,
            supports_reporting: false,
        });
    for query in ["recent:checkout-helper", "recent:équipe code"] {
        assert_eq!(draft.rows(query), vec![recent(entry.clone())]);
    }
    draft.custom_agents.clear();
    assert!(draft.rows("recent:équipe code").is_empty());
    assert_eq!(draft.rows("recent:checkout-helper"), vec![recent(entry)]);
}

/// Recent setups in search are every setup the history holds, in the strip's order (most launched, then newest),
/// neither capped at the strip's three nor narrowed by the draft's choices. Why: the strip shows the likely few, and
/// search is how to reach the rest (old `search_and_ordinary_recents_share_complete_ranking_before_the_cap`).
#[test]
fn recent_setups_are_ranked_and_uncapped() {
    let newest = launch("/1", LaunchHarness::Codex, None);
    let often = launch("/2", LaunchHarness::Claude, None);
    let older = launch("/3", LaunchHarness::Codex, None);
    let oldest = launch("/4", LaunchHarness::Codex, None);
    let draft = with_history(
        // A chosen Codex narrows the strip, not these rows.
        Some(LaunchHarness::Codex),
        vec![
            newest.clone(),
            often.clone(),
            older.clone(),
            often.clone(),
            oldest.clone(),
        ],
        &[],
    );
    assert_eq!(
        draft.rows("recent:/"),
        vec![recent(often), recent(newest), recent(older), recent(oldest)]
    );
}

/// A recent setup that made a new environment names that environment's recipe and place, not the chosen host, beside
/// the host's own setup naming the host. Why: R-RHA5A, recent setups carry "the recipe and place together",
/// and taking the row goes there, so a row naming the chosen host would say it launches somewhere it does not (the old
/// search row's `recent_placement_label`).
#[test]
fn an_environment_setup_names_its_own_placement() {
    let mut sandbox = launch("~", LaunchHarness::Codex, None);
    sandbox.target = Some(farhelm_proto::LaunchTarget::Environment {
        recipe: "web".into(),
        place: farhelm_proto::Place::TensorlakeAccount,
    });
    let plain = launch("~", LaunchHarness::Claude, None);
    let draft = with_history(None, vec![sandbox.clone(), plain.clone()], &[]);
    assert_eq!(draft.rows("recent:sandbox web").len(), 1);
    assert!(draft.rows("recent:claude web").is_empty());
    assert_eq!(
        draft.rows("recent:"),
        vec![
            Row::Recent {
                entry: Box::new(sandbox),
                placement: HostText::from_host("web sandbox").into(),
            },
            recent(plain),
        ]
    );
}

/// A model an earlier launch used that the catalog does not list is offered after the catalog's models, with the agent
/// type it ran with, once however often it ran, and only for the chosen agent type when one is chosen. A current
/// model is offered only as the catalog's choice, including when history has an alternate spelling. A custom model
/// ID typed once stays within reach, and a selected agent type narrows every model row (old
/// `search_offers_a_used_custom_model_with_its_harness` and `search_models_follow_the_selected_harness`).
#[test]
fn past_models_follow_the_catalogs() {
    let launches = vec![
        launch("/a", LaunchHarness::Codex, Some("release/candidate.42")),
        launch("/a", LaunchHarness::Claude, Some("candidate-x")),
        launch("/b", LaunchHarness::Codex, Some("release/candidate.42")),
        launch("/a", LaunchHarness::Codex, Some("gpt-fast")),
        launch("/a", LaunchHarness::OpenCode, Some("big")),
    ];
    let models = |draft: &Draft, query: &str| -> Vec<Row> {
        draft
            .rows(query)
            .into_iter()
            .filter(|row| row.group() == Group::Models)
            .collect()
    };
    let any = Draft {
        catalog: Some(
            catalog()
                .into_iter()
                .chain([LaunchCatalogModel {
                    id: "opencode/big".into(),
                    family: "big".into(),
                    latest: true,
                    harness: LaunchHarness::OpenCode,
                    efforts: vec![],
                }])
                .collect(),
        ),
        ..with_history(None, launches.clone(), &[])
    };
    assert_eq!(
        models(&any, "candidate"),
        vec![
            history_model("release/candidate.42", LaunchHarness::Codex),
            history_model("candidate-x", LaunchHarness::Claude),
        ]
    );
    assert_eq!(
        models(&any, "model:gpt-fast"),
        vec![model("gpt-fast", LaunchHarness::Codex)],
        "a catalog model is not offered twice"
    );
    assert_eq!(
        models(&any, "model:big"),
        vec![model("opencode/big", LaunchHarness::OpenCode)],
        "the catalog's spelling of a past model is the catalog's row"
    );
    let codex = with_history(Some(LaunchHarness::Codex), launches, &[]);
    assert_eq!(
        models(&codex, "model:candidate"),
        vec![history_model("release/candidate.42", LaunchHarness::Codex)]
    );
}

/// A custom model recalled from history can share a shell's name. A bare
/// search word keeps the shell shortcut, while a model search still finds
/// the saved agent choice.
#[test]
fn exact_shell_search_takes_priority_over_a_past_model() {
    let draft = with_history(
        None,
        vec![launch("/a", LaunchHarness::Codex, Some("bash"))],
        &[],
    );
    let results = draft.search("bash");
    assert!(
        results
            .rows
            .contains(&history_model("bash", LaunchHarness::Codex))
    );
    assert_eq!(
        results.rows[results.default],
        Row::Harness(LaunchHarness::Bash)
    );
    assert_eq!(
        draft.rows("model:bash"),
        vec![history_model("bash", LaunchHarness::Codex)]
    );
}

/// With no history to offer (no host chosen, or nothing in it), no saved folder, recent setup or past model is offered,
/// and a `folder:` word that is not a path says it has no match. Why: these rows belong to the chosen host's history
/// only; offering a stale one would fill another host's folder. A history that was not read is another case, with its
/// own words ([`an_unread_history_is_not_a_miss`]).
#[test]
fn no_history_offers_no_history_rows() {
    let draft = Draft::agent(None);
    assert!(draft.rows("recent:").is_empty());
    assert!(draft.rows("folder:").is_empty());
    assert_eq!(
        draft.search("folder:src").message,
        Some(Message {
            text: "No folder matches",
            warning: true
        })
    );
}

/// While a history was not read, a `folder:` or `recent:` query with no rows says so in place of "no match". `folder:`
/// speaks of the host's history alone; `recent:` searches the launches into new environments too, so it says "no match"
/// only when both were read, and otherwise reports a read still out before a failed one before a missing connection.
/// Why: "No folder matches" told the user that a folder they had used was gone, when nobody had looked (R-PZ31S).
#[test]
fn an_unread_history_is_not_a_miss() {
    use HistoryState::{Failed, Loading, NotConnected, Read};
    let message = |host_history, environment_history, query: &str| {
        let results = Draft {
            host_history,
            environment_history,
            ..Draft::agent(None)
        }
        .search(query);
        assert!(results.rows.is_empty(), "{query}: {results:?}");
        let message = results.message.expect("an empty result says why");
        assert_eq!(
            message.warning,
            !message.text.starts_with("Loading"),
            "only a read still out is a hint: {message:?}"
        );
        message.text
    };
    for environment in [Read, Failed, Loading] {
        for (host, text) in [
            (Read, "No folder matches"),
            (
                NotConnected,
                "This host isn't connected, so its recent folders can't be searched. Type a path instead.",
            ),
            (Failed, "Couldn't load recent folders. Type a path instead."),
            (Loading, "Loading recent folders…"),
        ] {
            assert_eq!(message(host, environment, "folder:src"), text);
        }
    }
    let failed = "Couldn't load all recent setups. Close this dialog and reopen it to try again.";
    for (host, environment, text) in [
        (Read, Read, "No recent setup matches"),
        (
            NotConnected,
            Read,
            "This host isn't connected, so its recent setups can't be searched.",
        ),
        (Failed, Read, failed),
        (Read, Failed, failed),
        (NotConnected, Failed, failed),
        (Loading, Read, "Loading recent setups…"),
        (Read, Loading, "Loading recent setups…"),
        (Failed, Loading, "Loading recent setups…"),
        (NotConnected, Loading, "Loading recent setups…"),
    ] {
        assert_eq!(
            message(host, environment, "recent:src"),
            text,
            "{host:?} {environment:?}"
        );
    }
    let offered = Draft {
        host_history: Failed,
        ..with_history(None, Vec::new(), &["/work/src"])
    };
    assert_eq!(
        offered.rows("folder:src"),
        vec![Row::Folder("/work/src".to_owned())],
        "a row that is offered shows whatever the state"
    );
}

/// The user still needs to know why history is missing, but typing a path can't help with a fixed folder.
/// The recent setup retry advice applies in either case (R-PZ31S).
#[test]
fn a_fixed_folder_suppresses_only_the_path_advice() {
    for (host_history, cause) in [
        (
            HistoryState::NotConnected,
            "This host isn't connected, so its recent folders can't be searched.",
        ),
        (HistoryState::Failed, "Couldn't load recent folders."),
    ] {
        let mut draft = Draft {
            host_history,
            ..Draft::agent(None)
        };
        let recent = draft.search("recent:src");
        let editable = draft.search("folder:src").message.unwrap();
        assert_eq!(editable.text, format!("{cause} Type a path instead."));
        draft.folder_fixed = true;
        assert_eq!(
            draft.search("folder:src").message,
            Some(Message {
                text: cause,
                warning: true
            })
        );
        assert_eq!(draft.search("recent:src"), recent);
    }
}

/// A recent setup's row names the whole setup, host values escaped, and its hover help says the same without the
/// lead; a saved folder reads as a typed path does. Why: the row's accessible name is what a screen reader and the old
/// end-to-end tests found it by (old `.launch-composer-search-recent` `aria-label` and `search_result_tooltip`).
#[test]
fn history_row_words() {
    let collections = Default::default();
    let mut codex = launch("/w\u{202e}", LaunchHarness::Codex, Some("model\u{202e}one"));
    codex.selection.effort = Some(LaunchEffort::High.into());
    codex.selection.permissions = Some(LaunchPermission::Yolo);
    let row = recent(codex);
    assert_eq!(
        row.words("w", &collections).accessible_name().as_ref(),
        "Recent setup: /w<U+202E> · Local (this machine) · Codex · Model: model<U+202E>one · Effort: High · Permissions: YOLO"
    );
    assert_eq!(
        row.help(None, "h", &collections).accessible_name().as_ref(),
        "/w<U+202E> · Local (this machine) · Codex · Model: model<U+202E>one · Effort: High · Permissions: YOLO"
    );
    assert_eq!(
        Row::Folder("/srv".to_owned())
            .words("w", &collections)
            .accessible_name()
            .as_ref(),
        "Use this path: /srv"
    );
    assert_eq!(
        history_model("custom", LaunchHarness::Claude)
            .words("w", &collections)
            .accessible_name()
            .as_ref(),
        "Model: custom · Claude · past launch"
    );
}

// ---- Words and hover help ------------------------------------------------------------------------------------------

/// A row's words and hover help name host values escaped, as every host text is, and use the old app's wording. Why:
/// a session name or a model id with a hidden character must read the same in a tooltip as on screen (old
/// `search_result_tooltips_escape_names`).
#[test]
fn row_words_and_help_escape_host_values() {
    let collections = Default::default();
    let hidden = "a\u{202e}b";
    let row = Row::Name(hidden.to_owned());
    assert_eq!(
        row.words("w", &collections).accessible_name().as_ref(),
        "Set session name: a<U+202E>b"
    );
    assert_eq!(
        row.help(None, "h", &collections).accessible_name().as_ref(),
        "Use \"a<U+202E>b\" as the session's name"
    );
    assert_eq!(
        model("m", LaunchHarness::Codex)
            .words("w", &collections)
            .accessible_name()
            .as_ref(),
        "Model: m · Codex"
    );
    assert_eq!(
        Row::Permission(SearchPermission::Guarded)
            .help(None, "h", &collections)
            .accessible_name()
            .as_ref(),
        "Choose an agent to see how its guarded mode works"
    );
    assert_eq!(
        Row::Effort(None)
            .words("w", &collections)
            .accessible_name()
            .as_ref(),
        "Effort: Default"
    );
}

// ---- Templates -------------------------------------------------------------------------------------------------------

/// R-5D77E: "`tl:name` in launcher search offers templates by name". Only the `tl:` scope offers them, by a
/// case-insensitive part of the name (`tl:` alone lists them all), and an exact name is preselected: an unlabelled
/// query is about the launch being built, so template names there would crowd out its agent types and models (old
/// `templates_are_offered_only_under_tl`). Specified: with `my-codex` and `Web-Builder`, `tl:web` offers
/// `Web-Builder` alone; `TL:` offers both in order; `codex` offers no template; `tl:ÉCR` finds `écrire-project` (Unicode
/// case folding); `tl:my-codex` offers it under the Templates group, preselected.
#[test]
fn templates_are_offered_only_under_tl() {
    let draft = with_templates(&["my-codex", "Web-Builder"]);
    assert_eq!(draft.rows("tl:web"), [Row::Template("Web-Builder".into())]);
    assert_eq!(
        template_names(&draft.rows("TL:")),
        ["my-codex", "Web-Builder"]
    );
    assert!(
        template_names(&draft.rows("codex")).is_empty(),
        "unlabelled: no templates"
    );
    // The filter folds case as Rust's Unicode lowercase does, which ASCII folding would not: `ÉCR` finds `écrire`.
    let accented = with_templates(&["écrire-project", "web"]);
    assert_eq!(template_names(&accented.rows("tl:ÉCR")), ["écrire-project"]);
    let results = draft.search("tl:my-codex");
    assert_eq!(results.groups()[0].0, Group::Templates);
    assert_eq!(results.default, 0);
}

/// The exact-name preselection must fold case the way template names are matched, Unicode lowercase both ways, or
/// Enter would apply the first partial name rather than the full name typed (old
/// `template_exact_priority_uses_unicode_lowercase`). Specified: with `<name>-project` listed before `<name>`, both
/// match, and the second is preselected, for `écrire` against `Écrire` and `ÉCRIRE` against `écrire`.
#[test]
fn the_exact_template_name_is_preselected_by_unicode_lowercase() {
    for (query, exact) in [("écrire", "Écrire"), ("ÉCRIRE", "écrire")] {
        let project = format!("{exact}-project");
        let draft = with_templates(&[project.as_str(), exact]);
        let results = draft.search(&format!("tl:{query}"));
        assert_eq!(results.rows.len(), 2, "{query}: both names match");
        assert_eq!(results.default, 1, "{query}: the exact name is preselected");
    }
}

/// Template results follow all of the agent and shell choices before showing models. The group is headed
/// "Templates". Its rows keep their own escaped name and hover help distinct from agent matches.
#[test]
fn template_rows_sit_between_harnesses_and_models_in_the_old_words() {
    let collections = Default::default();
    assert_eq!(Group::Harnesses as u8 + 1, Group::CustomAgents as u8);
    assert_eq!(Group::CustomAgents as u8 + 1, Group::Shells as u8);
    assert_eq!(Group::Shells as u8 + 1, Group::Templates as u8);
    assert_eq!(Group::Templates as u8 + 1, Group::Models as u8);
    assert_eq!(Group::Templates.label(), "Templates");
    let row = Row::Template("a\u{202e}b".into());
    assert_eq!(
        row.words("w", &collections).accessible_name().as_ref(),
        "Template: a<U+202E>b"
    );
    assert_eq!(
        row.help(None, "h", &collections).accessible_name().as_ref(),
        "Apply this template's settings"
    );
}

/// Changing the search cannot help when there are no templates. Both a bare prefix and a name should explain
/// that in ordinary text, without the warning color of an unmatched query (R-PZ31S).
#[test]
fn an_empty_template_catalog_is_not_a_search_miss() {
    let draft = with_templates(&[]);
    for query in ["tl:", "tl:nope"] {
        let results = draft.search(query);
        assert!(results.rows.is_empty());
        assert_eq!(
            results.message,
            Some(Message {
                text: "No templates yet",
                warning: false
            }),
            "{query}"
        );
    }
}

/// R-PZ31S: for a template list that cannot be read, "the reason shows in the results area". Saying "No template
/// matches" instead would tell the user their template is gone. Specified: with the templates unavailable, `tl:` offers
/// no rows and no message, and its reason is the one the templates give ("Couldn't load templates: busy").
#[test]
fn unavailable_templates_are_the_reason_under_tl() {
    let reason = HostSentence::new("r")
        .text("Couldn't load templates: ")
        .host(&HostText::from_host("busy"));
    let draft = Draft {
        templates: Err(reason),
        ..Draft::agent(None)
    };
    let results = draft.search("tl:");
    assert_eq!((results.rows.len(), results.message), (0, None));
    assert_eq!(
        results
            .reason
            .map(|reason| reason.accessible_name().to_string())
            .as_deref(),
        Some("Couldn't load templates: busy")
    );
    assert_eq!(draft.search("codex").reason, None, "only under tl:");
}

/// Which search rows draw the Experimental badge, and what they then say to a screen reader and on hover (R-X7A0R,
/// R-4J7VJ). Why: the views draw the badge wherever [`Row::experimental`] holds and name the row through
/// [`Row::label`], so a row that lost the flag would drop the badge and its spoken word together, and only a built-in
/// agent type carries the mark (`super::recents::experimental_setup`).
///
/// Specified: the Antigravity (Farhelm) agent type, a catalog model of it and a past launch's model of it are
/// experimental, and so is a recent setup that ran it; the terminal Antigravity's rows are not, and neither is a recent
/// setup of a registered custom agent, whatever agent type its selection carries. An experimental non-recent row's
/// name ends with " · Experimental" after its words, which separate the agent's name with " · " because that name ends
/// with a parenthesis itself; a recent setup's name is its words unchanged. The Antigravity (Farhelm) row's hover help
/// ends with the sentence that explains the badge.
#[test]
fn experimental_rows_are_flagged_named_and_explained() {
    use super::words::{EXPERIMENTAL_BADGE, EXPERIMENTAL_HINT};
    use farhelm_helm_client::Collections;

    let collections = Collections::default();
    let acp = LaunchHarness::AntigravityAcp;
    let model = |harness| Row::Model {
        id: "gemini-4-neon".into(),
        harness,
        latest: true,
    };
    for (row, named) in [
        (Row::Harness(acp), "Agent: Antigravity (Farhelm)"),
        (model(acp), "Model: gemini-4-neon · Antigravity (Farhelm)"),
        (
            history_model("gemini-3-pro", acp),
            "Model: gemini-3-pro · Antigravity (Farhelm) · past launch",
        ),
    ] {
        assert!(row.experimental(&collections), "{row:?}");
        let words = row.words("row", &collections);
        assert_eq!(words.accessible_name().as_ref(), named, "{row:?}");
        assert_eq!(
            row.label(&words, &collections),
            format!("{} · {EXPERIMENTAL_BADGE}", words.accessible_name()),
            "{row:?}"
        );
    }
    let terminal = LaunchHarness::Antigravity;
    for row in [
        Row::Harness(terminal),
        model(terminal),
        history_model("gemini-3-pro", terminal),
    ] {
        assert!(!row.experimental(&collections), "{row:?}");
        let words = row.words("row", &collections);
        assert_eq!(
            row.label(&words, &collections),
            words.accessible_name(),
            "{row:?}"
        );
    }

    let ran_acp = recent(launch("/tmp", acp, None));
    assert!(ran_acp.experimental(&collections));
    let words = ran_acp.words("row", &collections);
    assert_eq!(ran_acp.label(&words, &collections), words.accessible_name());
    let mut custom = launch("/tmp", acp, None);
    custom.selection.custom_agent = Some("my-agent".into());
    assert!(
        !recent(custom).experimental(&collections),
        "a custom agent's setup is not badged"
    );

    let help = Row::Harness(acp)
        .help(Some(acp), "help", &collections)
        .accessible_name();
    assert!(help.ends_with(EXPERIMENTAL_HINT), "{help}");
    let plain = Row::Harness(terminal)
        .help(Some(terminal), "help", &collections)
        .accessible_name();
    assert!(!plain.contains(EXPERIMENTAL_HINT), "{plain}");
}

/// Two saved folders typed the same way are one result. Why this matters: the helm keys saved folders by the resolved
/// path, so a symlink or a moved home can leave two entries with one spelling, and a result's element id names its
/// choice (R-SAMRN, R-VZ0AB): two identical rows would share one id, and with it their hover, tooltip and press.
///
/// Specified: with `/work` saved twice under different resolved paths and `/other` once, `folder:` lists `/work` once,
/// then `/other`.
#[test]
fn a_folder_saved_twice_with_one_spelling_is_one_result() {
    let mut draft = with_history(None, Vec::new(), &["/work", "/work", "/other"]);
    let history = draft.history.as_mut().expect("the fixture has history");
    history.folders[1].canonical_cwd = "/srv/work".into();
    assert_eq!(
        draft.rows("folder:"),
        vec![Row::Folder("/work".into()), Row::Folder("/other".into())]
    );
}
