//! Tests of applying launch templates to a launcher draft, without a window.
//!
//! The oracle is `CONTRACT/templates.md`, R-JCMPE (Restart with), this module's `INTERNALS.md` and the old app's
//! template tests at reference commit `24bc0580` (`list/create_form.rs` and `list/create_form/draft.rs`), where they
//! tested behavior rather than the old form's wiring. Check the side effects that replay owes the hand-edit methods
//! (R-VBXRE) and the combined YOLO answer it owes the fold (R-GGHZ4).

use std::collections::BTreeMap;

use farhelm_proto::launcher::{
    LaunchCatalogModel, LaunchTemplate, LauncherKind, TemplateContext, TemplateDestination,
    TemplateFields, TemplateNameKind, apply_template,
};
use farhelm_proto::session_requests::RestartSessionBody;
use farhelm_proto::ui_channel::{HostStateView, HostView, Preferences, SessionRow};
use farhelm_proto::{
    CommandLaunch, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget,
    Place, RestartOffer, SessionInfo, SessionLaunch,
};

use super::apply::{Applied, Context, Defaults, apply, apply_sequence, install_identity, snapshot};
use super::dispatch::sentence;
use super::summary::Part;
use crate::hosts::offers::HostKind;
use crate::launcher::draft::{EscalationReason, LaunchDraft, Tab};
use crate::launcher::request::{Account, Preview, Recipes, Target};

// ---------------------------------------------------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------------------------------------------------

/// Two hosts from the helm's pinned host list: 1 with install identity `install-one`, 2 with `install-two`. Both are
/// connected; the tests that need a mismatched or session-owned row change one.
fn hosts() -> Vec<HostView> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let mut one: HostView = serde_json::from_value(fixture["hosts"][0].clone()).unwrap();
    one.id = 1;
    one.identity = Some("install-one".into());
    let mut two = one.clone();
    two.id = 2;
    two.identity = Some("install-two".into());
    // The premise the host tests rely on: both rows offer a usable identity, on a host no environment owns. The
    // placement tests rely on both being container hosts, so each holds a container place.
    assert!(matches!(one.state, HostStateView::Connected { .. }));
    assert!(!one.is_session_owned);
    assert!(HostKind::of(&one).holds_containers());
    vec![one, two]
}

/// The fixture restricts Claude to High so template switches have to reconcile the previous effort.
fn catalog() -> Vec<LaunchCatalogModel> {
    vec![
        LaunchCatalogModel {
            id: "gpt-6-luna".into(),
            family: "luna".into(),
            latest: true,
            harness: LaunchHarness::Codex,
            efforts: vec![LaunchEffort::Low, LaunchEffort::High],
        },
        LaunchCatalogModel {
            id: "claude-fable-5-2".into(),
            family: "fable".into(),
            latest: true,
            harness: LaunchHarness::Claude,
            efforts: vec![LaunchEffort::High],
        },
    ]
}

/// The folder New would seed for a host: `/home/<id>`, so a test can tell which host seeded it.
fn default_folder(host: i64) -> String {
    format!("/home/{host}")
}

/// Everything a test applies against. Held in one place so each test can borrow a [`Context`] from it. The recipe
/// catalog lists `web` and `api`; the places a placement may name follow from the hosts (both are the helm's own kind,
/// which can hold containers).
struct Fixture {
    hosts: Vec<HostView>,
    catalog: Vec<LaunchCatalogModel>,
    preferences: Preferences,
    recipes: Vec<String>,
}

impl Fixture {
    fn new() -> Fixture {
        Fixture {
            hosts: hosts(),
            catalog: catalog(),
            preferences: Preferences {
                remembered_wrapper_prefixes: BTreeMap::from([(
                    LaunchHarness::Codex,
                    vec!["env".into(), "FOO='a b'".into()],
                )]),
                ..Preferences::default()
            },
            recipes: vec!["web".into(), "api".into()],
        }
    }

    fn context(&self) -> Context<'_> {
        Context {
            hosts: &self.hosts,
            catalog: Some(&self.catalog),
            defaults: super::apply::Defaults::Launcher {
                remembered: &self.preferences,
                default_folder: &default_folder,
            },
            recipes: Ok(&self.recipes),
        }
    }

    /// Most tests care about the resulting words. Use the dispatcher's own
    /// sentence so a hidden character reaches assertions as it would the user.
    fn apply(
        &self,
        draft: &mut LaunchDraft,
        templates: &[LaunchTemplate],
    ) -> Result<Applied, String> {
        apply(draft, templates, &self.context())
            .map_err(|parts| sentence("refusal", &parts).accessible_name().to_string())
    }

    /// Start with the same empty Agent choices as a sequence on the page. The fixture's
    /// remembered Codex prefix would expose an accidental use of the ordinary launcher defaults.
    fn sequence(&self, templates: &[LaunchTemplate]) -> (LaunchDraft, Applied) {
        let mut draft = new_draft();
        let context = Context {
            defaults: Defaults::Direct,
            ..self.context()
        };
        let applied = apply_sequence(&mut draft, templates, &context).unwrap();
        assert!(draft.agent.wrapper.is_empty());
        (draft, applied)
    }
}

fn template(name: &str, fields: TemplateFields) -> LaunchTemplate {
    LaunchTemplate {
        name: name.into(),
        fields,
    }
}

fn new_draft() -> LaunchDraft {
    LaunchDraft::new(Some(1), "~".into(), None)
}

/// Without a catalog we can still reject a custom effort on a built-in agent.
/// Explain which value failed without claiming the model has no effort settings.
#[test]
fn an_unread_catalog_does_not_rule_out_all_efforts() {
    let fixture = Fixture::new();
    let mut context = fixture.context();
    context.catalog = None;
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    let item = template(
        "work",
        TemplateFields {
            effort: Some(Some("long_run".to_owned().into())),
            ..TemplateFields::default()
        },
    );
    let parts = apply(&mut draft, &[item], &context).unwrap_err();
    check_isolates(&parts, &["work", "long_run"]);
    assert!(sentence("refusal", &parts).accessible_name().ends_with(
        "Effort: Codex doesn't offer \"long_run\" here. Change or remove Effort in Templates."
    ));
}

/// The same fold supplies both messages. The form can suggest a tab when the
/// user chose it, but switching tabs can't override a template's own choice.
/// The CLI has no tabs and needs the spellings it accepts (R-AZKKN).
#[test]
fn template_refusals_use_the_forms_labels_and_the_command_lines_words_respectively() {
    let fixture = Fixture::new();
    let context = TemplateContext {
        catalog: &fixture.catalog,
        known_hosts: &[],
        known_recipes: &fixture.recipes,
        known_places: &Place::all(&[1, 2]),
        host_fixed: false,
    };
    let model = TemplateFields {
        model: Some(Some("gpt-6-luna".into())),
        ..TemplateFields::default()
    };
    let command = TemplateFields {
        kind: Some(LauncherKind::Command),
        ..TemplateFields::default()
    };
    let claude = TemplateFields {
        agent: Some(LaunchHarness::Claude),
        ..TemplateFields::default()
    };
    for (tab, fields, form, terminal) in [
        (
            Tab::Agent,
            TemplateFields {
                agent: Some(LaunchHarness::GrokBuild),
                ..model.clone()
            },
            "Model: Grok Build 2.x has no model choice. Remove Model in Templates.",
            "Model: The grok-build session type does not take a model.",
        ),
        (
            Tab::Agent,
            TemplateFields {
                permissions: Some(Some(LaunchPermission::SmartApprove)),
                ..claude.clone()
            },
            "Approvals: Claude doesn't support Smart approve. Change or remove Approvals in Templates.",
            "Permissions: The claude session type does not offer the smart_approve permission mode.",
        ),
        (
            Tab::Agent,
            TemplateFields {
                effort: Some(Some(LaunchEffort::Low.into())),
                ..claude
            },
            "Effort: Claude doesn't offer \"Low\" for this model. Available choices: High.",
            "Effort: The claude session type does not offer \"low\" for this model. The choices are high.",
        ),
        (
            Tab::Command,
            model.clone(),
            "Model: This field requires an agent launch. Switch to the Agent tab.",
            "Model: This field requires an agent launch.",
        ),
        (
            Tab::Agent,
            TemplateFields {
                kind: command.kind,
                ..model.clone()
            },
            "Model: This field requires an agent launch. Edit the conflicting launch settings in Templates.",
            "Model: This field requires an agent launch.",
        ),
        (
            Tab::Command,
            TemplateFields {
                agent: Some(LaunchHarness::Bash),
                ..TemplateFields::default()
            },
            "Agent type: You can't use Bash with a command launch. Switch to the Agent tab.",
            "Agent type: A command launch cannot declare bash.",
        ),
        (
            Tab::Agent,
            TemplateFields {
                command: Some("pwd".into()),
                ..TemplateFields::default()
            },
            "Command: This field requires a command launch. Switch to the Command tab.",
            "Command: This field requires a command launch.",
        ),
    ] {
        let mut draft = new_draft();
        draft.choose_tab(tab);
        let item = template("work", fields);
        let before = snapshot(&draft, &fixture.hosts);
        let cli = apply_template(&before, &item, &context)
            .unwrap_err()
            .to_string();
        let gui = fixture.apply(&mut draft, &[item]).unwrap_err();
        let prefix = "Template \"work\" was not applied. ";
        assert_eq!(gui, format!("{prefix}{form}"));
        assert_eq!(cli, format!("{prefix}{terminal}"));
        assert_eq!(snapshot(&draft, &fixture.hosts), before);
    }

    let batch = [template("shell", command), template("choose", model)];
    let refusal = fixture.apply(&mut new_draft(), &batch).unwrap_err();
    assert!(
        refusal.contains("\"choose\" was not applied. Model:")
            && refusal.contains("in Templates.")
            && !refusal.contains("Agent tab"),
        "{refusal}"
    );
}

/// A whole sentence escaped as one string still lets right-to-left text
/// change the order of the surrounding words. Check each value before
/// layout and again in the text the dispatcher hands to the renderer.
fn check_isolates(parts: &[Part], values: &[&str]) {
    let drawn = sentence("refusal", parts).drawn_text();
    for &value in values {
        assert!(parts.contains(&Part::Host(value.to_owned())), "{parts:?}");
        assert!(
            !parts
                .iter()
                .any(|part| matches!(part, Part::Words(text) if text.contains(value))),
            "{parts:?}"
        );
        let escaped = value.replace('\u{202e}', "<U+202E>");
        assert!(
            crate::host_text::tests::paints_isolated(&drawn, &escaped),
            "{drawn:?}"
        );
    }
}

/// Right-to-left text in a template, catalog or host list must stay inside
/// its own part of a refusal. A listed host can still have a display name
/// after it stops accepting containers. Save and Apply quote a bad repository alike.
#[test]
fn refused_template_values_are_isolated_from_the_explanation() {
    let mut fixture = Fixture::new();
    let name = "תבנית";
    let host = "שרת\u{202e}x";
    let model = "מודל";
    let effort = "מאמץ";
    let repo = "ארגון/ספר";
    fixture.hosts[1].kind = "podman".into();
    fixture.hosts[1].name = host.into();
    assert!(!crate::launcher::request::is_container_host(
        &fixture.hosts[1]
    ));
    // Make the model unambiguously Codex's. Unknown IDs are allowed.
    fixture.catalog[0].id = model.into();
    let claude = TemplateFields {
        agent: Some(LaunchHarness::Claude),
        ..TemplateFields::default()
    };
    let repository = template(
        name,
        TemplateFields {
            destination: Some(TemplateDestination::Github(repo.into())),
            ..TemplateFields::default()
        },
    );
    let saved = super::fields::Draft::from_template(&repository)
        .refusal(None)
        .unwrap();
    assert!(crate::host_text::tests::paints_isolated(
        &saved.drawn_text(),
        repo
    ));
    for (item, raw) in [
        (placed(name, container("web", 2)), host),
        (
            template(
                name,
                TemplateFields {
                    model: Some(Some(model.into())),
                    ..claude.clone()
                },
            ),
            model,
        ),
        (
            template(
                name,
                TemplateFields {
                    effort: Some(Some(farhelm_proto::LaunchEffortValue::Custom(
                        effort.into(),
                    ))),
                    ..claude
                },
            ),
            effort,
        ),
        (repository, repo),
    ] {
        let parts = apply(&mut new_draft(), &[item], &fixture.context()).unwrap_err();
        check_isolates(&parts, &[name, raw]);
        if raw == repo {
            assert!(
                sentence("refusal", &parts)
                    .accessible_name()
                    .ends_with(saved.accessible_name().as_ref())
            );
        }
    }

    let recipe = "מתכון";
    let error = "תקלה";
    let context = Context {
        recipes: Err(error),
        ..fixture.context()
    };
    let parts = apply(
        &mut new_draft(),
        &[placed(name, container(recipe, 1))],
        &context,
    )
    .unwrap_err();
    check_isolates(&parts, &[name, recipe, error]);
}

/// Saving from the launcher and replaying the template must preserve both the registered ID and an effort
/// outside the built-in model catalog. Even an ID that has since become a built-in word still names the
/// registration. A template never captures the selector for one named start. Moving
/// to a different registration reports the choices that belonged to the first.
#[test]
fn custom_agent_template_replays_the_saved_registration_and_effort() {
    let fixture = Fixture::new();
    let agent = farhelm_proto::custom_agents::CustomAgent {
        id: "grok-build".into(),
        display_name: "Acme Code".into(),
        command: "acme-code".into(),
        supports_resumption: true,
        supports_reporting: false,
    };
    let mut source = new_draft();
    source.choose_custom_agent(&agent, Some(&fixture.catalog), None);
    source.agent.model = Some("deep-v2".into());
    source.agent.custom_effort = "extra-deep".into();
    source.edit_conversation("one-start".into());
    let expected = source.agent_selection().unwrap();
    let candidate = super::save::Candidate::from_draft(&source, &fixture.hosts);
    assert_eq!(candidate.fields.custom_agent, Some(Some(agent.id)));
    let mut draft = new_draft();
    fixture
        .apply(&mut draft, &[template("custom", candidate.fields)])
        .unwrap();
    assert_eq!(draft.agent_selection(), Some(expected));
    assert!(draft.conversation.is_empty());

    assert_eq!(draft.agent.model.as_deref(), Some("deep-v2"));
    assert_eq!(draft.agent.custom_effort, "extra-deep");
    let applied = fixture
        .apply(
            &mut draft,
            &[template(
                "other",
                TemplateFields {
                    agent: Some(LaunchHarness::Custom),
                    custom_agent: Some(Some("other-code".into())),
                    ..TemplateFields::default()
                },
            )],
        )
        .unwrap();
    let changed = draft.agent_selection().unwrap();
    assert_eq!(changed.custom_agent.as_deref(), Some("other-code"));
    assert_eq!((changed.model, changed.effort), (None, None));
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared model and effort when the agent changed.")
    );
}

/// In an open launcher a template naming a custom agent loads its remembered wrapper prefix, replacing the
/// previous agent's the way picking the agent by hand does (`each_custom_agent_loads_its_own_remembered_wrapper` covers
/// the hand pick); a wrapper the template names itself, or its explicit clear, overrides the remembered one.
///
/// Why: templates replay hand edits, and the wrapper memory is now per registration. Loading the shared slot, or
/// nothing, would let one custom agent's wrapper ride along into another's launch.
#[test]
fn a_templates_custom_agent_loads_that_registrations_wrapper() {
    let mut fixture = Fixture::new();
    fixture.preferences.remembered_custom_wrapper_prefixes = BTreeMap::from([
        ("acme".to_owned(), vec!["acme-env".to_owned()]),
        ("beta".to_owned(), vec!["beta-env".to_owned()]),
    ]);
    let pick = |id: &str, wrapper_prefix: Option<Option<Vec<String>>>| {
        template(
            id,
            TemplateFields {
                agent: Some(LaunchHarness::Custom),
                custom_agent: Some(Some(id.into())),
                wrapper_prefix,
                ..TemplateFields::default()
            },
        )
    };
    let mut draft = new_draft();
    fixture.apply(&mut draft, &[pick("acme", None)]).unwrap();
    assert_eq!(draft.agent.wrapper, "acme-env");
    // The same registrations in a direct launch get no prefix from memory. A switch must still keep
    // the previous template's explicit prefix, even though a hand edit would replace it.
    let direct = Context {
        defaults: super::apply::Defaults::Direct,
        ..fixture.context()
    };
    let mut fresh = new_draft();
    apply(&mut fresh, &[pick("beta", None)], &direct).unwrap();
    assert!(fresh.agent.wrapper.is_empty());
    let mut stacked = new_draft();
    let first = pick("acme", Some(Some(vec!["from-template".into()])));
    apply(&mut stacked, &[first, pick("beta", None)], &direct).unwrap();
    assert_eq!(stacked.agent.custom_agent.as_deref(), Some("beta"));
    assert_eq!(stacked.agent.wrapper, "from-template");

    draft.edit_wrapper("typed".into());
    fixture.apply(&mut draft, &[pick("beta", None)]).unwrap();
    assert_eq!(
        draft.agent.wrapper, "beta-env",
        "another registration replaces the typed prefix"
    );
    assert!(!draft.agent.wrapper_explicit);

    fixture
        .apply(
            &mut draft,
            &[pick("acme", Some(Some(vec!["template-wrap".into()])))],
        )
        .unwrap();
    assert_eq!(
        draft.agent.wrapper, "template-wrap",
        "the template's own prefix wins"
    );
    fixture
        .apply(&mut draft, &[pick("beta", Some(None))])
        .unwrap();
    assert_eq!(
        draft.agent.wrapper, "",
        "the template's explicit clear wins"
    );
}

/// A template switch uses the effort the custom field shows. A word Claude can use stays, while a custom-only
/// word clears with a notice. An unread catalog can cause the same loss.
#[test]
fn template_switch_to_builtin_reconciles_the_custom_effort() {
    let fixture = Fixture::new();
    for (word, model, catalog_loaded, expected) in [
        (
            "high",
            Some(Some("claude-fable-5-2")),
            true,
            Some(LaunchEffort::High),
        ),
        ("extra-deep", Some(Some("claude-fable-5-2")), true, None),
        ("extra-deep", Some(None), true, None),
        ("ultra", None, false, None),
    ] {
        let next = template(
            "Claude",
            TemplateFields {
                agent: Some(LaunchHarness::Claude),
                model: model.map(|id| id.map(str::to_owned)),
                ..TemplateFields::default()
            },
        );
        let mut draft = new_draft();
        draft.choose_harness(LaunchHarness::Custom, None, None);
        draft.agent.custom_agent = Some("acme-code".into());
        draft.agent.custom_effort = word.into();
        let mut context = fixture.context();
        if !catalog_loaded {
            context.catalog = None;
        }
        let applied = apply(&mut draft, &[next], &context).unwrap();
        let selected = draft
            .agent_selection()
            .expect("the template selects Claude");
        assert_eq!(
            (selected.harness, selected.effort),
            (LaunchHarness::Claude, expected.map(Into::into))
        );
        let cleared = applied
            .notice
            .flatten()
            .is_some_and(|notice| notice.contains("Cleared effort"));
        assert_eq!(cleared, expected.is_none(), "{word}");
    }
}

/// Generic Custom is a deliberate declaration with its own command. Its template clears a previously
/// selected registration. Its compulsory YOLO lasts only while Custom is selected, and the new command invalidates
/// the previous No. Switching back to a built-in must leave the question open.
#[test]
fn generic_custom_command_template_clears_an_old_registration() {
    let fixture = Fixture::new();
    let generic = |draft: &mut LaunchDraft| {
        draft.choose_tab(Tab::Command);
        draft.choose_command_agent(Some(LaunchHarness::Custom));
        draft.edit_command("my-agent {farhelm_args}".into());
    };
    let mut source = new_draft();
    generic(&mut source);
    let candidate = super::save::Candidate::from_draft(&source, &fixture.hosts);
    assert_eq!(candidate.fields.custom_agent, Some(None));
    assert_eq!(
        candidate.fields.yolo, None,
        "a declaration supplies an effective answer only"
    );
    let mut draft = new_draft();
    draft.choose_command_yolo(false);
    generic(&mut draft);
    let captured = super::save::Candidate::from_draft(&draft, &fixture.hosts);
    assert_eq!(captured.fields.yolo, None, "the earlier No is dormant");
    draft.command.custom_agent = Some("old-id".into());
    let non_yolo = template(
        "guarded",
        TemplateFields {
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    assert!(fixture.apply(&mut draft, &[non_yolo]).is_err());
    assert_eq!(draft.command.custom_agent.as_deref(), Some("old-id"));
    fixture
        .apply(&mut draft, &[template("generic", candidate.fields)])
        .unwrap();
    assert_eq!(draft.command.custom_agent, None);
    assert_eq!(draft.command.effective_yolo(), Some(true));
    let codex = template(
        "codex",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Codex),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[codex]).unwrap();
    assert_eq!(
        draft.command.effective_yolo(),
        None,
        "the earlier No didn't cover the command the Custom template supplied"
    );
}

/// A session as the helm serves it (its pinned list fixture), in `/src/project`, titled `source`, with `launch` as its
/// stored launch. A small copy of the launcher tests' own fixture, which is private to that module.
fn session(launch: SessionLaunch) -> SessionInfo {
    let row: SessionRow =
        serde_json::from_value(crate::test_support::session_entry("s1").value).unwrap();
    let mut info = row.info;
    info.cwd = "/src/project".into();
    info.title = "source".into();
    info.launch = launch;
    info
}

/// A Codex agent session stored with `model` and Guarded, a resume command and a captured conversation, as Restart with
/// opens it.
fn restart_session(model: Option<&str>) -> SessionInfo {
    let selection = LaunchSelection {
        custom_agent: None,
        harness: LaunchHarness::Codex,
        model: model.map(str::to_owned),
        effort: None,
        permissions: Some(LaunchPermission::Guarded),
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    };
    let mut session = session(SessionLaunch::Agent {
        custom_reporting: None,
        selection,
        start: vec!["codex".into(), "{farhelm_args}".into()],
        resume: Some(vec![
            "codex".into(),
            "{conversation}".into(),
            "{farhelm_args}".into(),
        ]),
    });
    session.restart_offer = RestartOffer::Resume;
    session
}

/// [`restart_session`] on `gpt-6-luna`, opened in Restart with.
fn restart_draft() -> LaunchDraft {
    LaunchDraft::restart_with("s1", &restart_session(Some("gpt-6-luna")), Some(1)).unwrap()
}

/// The restart a press of Restart with's main action would send for `draft`, checked against the fixture's hosts and
/// catalog with `live` as the session's stored launch; `None` while the launcher would refuse the press.
fn restart_body(
    fixture: &Fixture,
    draft: &LaunchDraft,
    live: &SessionLaunch,
) -> Option<RestartSessionBody> {
    let target = Target {
        hosts: &fixture.hosts,
        catalog: Some(&fixture.catalog),
        preview: Preview::Waiting,
        recipes: &Recipes::Loading,
        account: &Account::Reading,
    };
    draft.restart_body(target, Some(live), false)
}

// ---------------------------------------------------------------------------------------------------------------------
// Stacking and order
// ---------------------------------------------------------------------------------------------------------------------

/// In R-GGHZ4's example the project template supplies the final name and location. The model and effort from
/// the first template must survive replay for the pair to give the project the intended agent setup.
#[test]
fn templates_stack_with_the_later_winning_where_they_overlap() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let my_codex = template(
        "my-codex",
        TemplateFields {
            agent: Some(LaunchHarness::Codex),
            model: Some(Some("gpt-6-luna".into())),
            effort: Some(Some(LaunchEffort::High.into())),
            name: Some("codex-work".into()),
            ..TemplateFields::default()
        },
    );
    let webbuilder = template(
        "myproject-webbuilder",
        TemplateFields {
            host: Some("install-two".into()),
            destination: Some(TemplateDestination::Folder("/src/webbuilder".into())),
            name: Some("webbuilder".into()),
            name_kind: Some(TemplateNameKind::Fixed),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[my_codex, webbuilder]).unwrap();
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-6-luna"));
    assert_eq!(draft.agent.effort, Some(LaunchEffort::High));
    assert_eq!(draft.host, Some(2));
    assert_eq!(draft.folder.value(), "/src/webbuilder");
    assert_eq!(draft.name.value(), "webbuilder", "the later name wins");
    assert_eq!(
        draft.name_kind,
        Some(TemplateNameKind::Fixed),
        "and so does its kind"
    );
}

/// Adding a resume command can't use No to dismiss a warning or answer for the start command. Conversely,
/// an earlier No doesn't cover a new resume command (R-GGHZ4). Replay has to get this right even when the
/// start command came from a previous pick or a hand edit. A subsequent hand answer covers both.
#[test]
fn command_templates_combine_yolo_in_a_batch_across_picks_and_over_hand_edits() {
    let fixture = Fixture::new();
    let command = "claude {farhelm_args}";
    let resume = "claude --resume {conversation} {farhelm_args}";
    for (first, second, expected) in [
        (Some(true), Some(false), Some(true)),
        (None, Some(false), None),
        (Some(false), None, None),
    ] {
        let start = template(
            "start",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                agent: Some(LaunchHarness::Claude),
                command: Some(command.into()),
                yolo: first,
                ..TemplateFields::default()
            },
        );
        let add_resume = template(
            "resume",
            TemplateFields {
                resume_command: Some(Some(resume.into())),
                yolo: second,
                ..TemplateFields::default()
            },
        );
        let mut batch = new_draft();
        fixture
            .apply(&mut batch, &[start.clone(), add_resume.clone()])
            .unwrap();

        let mut picks = new_draft();
        fixture.apply(&mut picks, &[start]).unwrap();
        let mut hand = new_draft();
        hand.choose_tab(Tab::Command);
        hand.choose_command_agent(Some(LaunchHarness::Claude));
        hand.edit_command(command.into());
        if let Some(answer) = first {
            hand.choose_command_yolo(answer);
        }
        for draft in [&mut picks, &mut hand] {
            assert_eq!(draft.command.command, command);
            assert_eq!(draft.command.yolo, first);
            fixture
                .apply(draft, std::slice::from_ref(&add_resume))
                .unwrap();
        }
        for (source, mut draft) in [("batch", batch), ("picks", picks), ("hand", hand)] {
            assert_eq!(draft.command.command, command);
            assert!(draft.command.resume_on);
            assert_eq!(draft.command.resume, resume);
            assert_eq!(
                draft.command.yolo, expected,
                "{source}: {first:?} then {second:?}"
            );
            draft.choose_command_yolo(false);
            assert_eq!(draft.command.yolo, Some(false));
        }
    }
}

/// With Resume off the fold sees only the start command. A template can answer No for that
/// launch, but picking it twice mustn't let the retained command through without an answer.
#[test]
fn a_start_only_no_cannot_clear_a_hidden_resume_warning() {
    let fixture = Fixture::new();
    let submit = |draft: &LaunchDraft| {
        draft.create_body(Target {
            hosts: &fixture.hosts,
            catalog: Some(&fixture.catalog),
            preview: Preview::Waiting,
            recipes: &Recipes::Loading,
            account: &Account::Reading,
        })
    };
    let start = "claude {farhelm_args}  ";
    let resume = "  claude --resume {conversation} {farhelm_args}";
    let replacement = template(
        "start",
        TemplateFields {
            command: Some(start.into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    for prior in [None, Some(true), Some(false)] {
        let mut draft = new_draft();
        draft.choose_tab(Tab::Command);
        draft.choose_command_agent(Some(LaunchHarness::Claude));
        draft.edit_command("old {farhelm_args}".into());
        draft.choose_command_resume(true);
        draft.edit_command_resume(resume.into());
        if let Some(answer) = prior {
            draft.choose_command_yolo(answer);
        }
        draft.choose_command_resume(false);
        draft.choose_command_resume(true);
        assert_eq!(draft.command.yolo, prior);
        draft.choose_command_resume(false);

        for _ in 0..2 {
            fixture
                .apply(&mut draft, std::slice::from_ref(&replacement))
                .unwrap();
            let sent = submit(&draft).unwrap().command.unwrap();
            assert_eq!(sent.command, start);
            assert!(!sent.yolo);
            assert_eq!(sent.resume, None);
            let saved = super::save::Candidate::from_draft(&draft, &fixture.hosts);
            assert_eq!(saved.fields.resume_command, None);

            let mut restored = draft.clone();
            restored.choose_command_resume(true);
            assert_eq!(restored.command.resume, resume);
            assert_eq!(restored.command.command, start);
            if prior != Some(false) {
                assert_eq!(restored.command.effective_yolo(), None);
                assert!(submit(&restored).is_none());
                assert_eq!(
                    super::save::Candidate::from_draft(&restored, &fixture.hosts)
                        .fields
                        .yolo,
                    None
                );
                restored.choose_command_yolo(true);
            }
            let sent = submit(&restored).unwrap().command.unwrap();
            assert_eq!(sent.yolo, prior != Some(false));
            assert_eq!(sent.resume.as_deref(), Some(resume));
        }

        // A deliberate hand answer covers the hidden command too. Custom's automatic Yes doesn't.
        let mut manual = draft.clone();
        // Pressing an already selected No doesn't report a change.
        manual.choose_command_yolo(true);
        manual.choose_command_yolo(false);
        fixture
            .apply(&mut manual, std::slice::from_ref(&replacement))
            .unwrap();
        manual.choose_command_resume(true);
        assert!(!submit(&manual).unwrap().command.unwrap().yolo);
        draft.choose_command_agent(Some(LaunchHarness::Custom));
        draft.choose_command_resume(true);
        assert_eq!(draft.command.effective_yolo(), Some(true));
        draft.choose_command_agent(Some(LaunchHarness::Claude));
        assert_eq!(submit(&draft).is_some(), prior == Some(false));
    }
}

/// A replacement pair carries its own answer. Clearing the hidden line also retires the
/// coverage gap, so the next toggle mustn't undo either template's decision.
#[test]
fn replacing_or_clearing_resume_retires_the_hidden_line() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_tab(Tab::Command);
    draft.choose_command_agent(Some(LaunchHarness::Claude));
    draft.edit_command_resume("old {conversation} {farhelm_args}".into());
    let fields = TemplateFields {
        command: Some("claude {farhelm_args}".into()),
        yolo: Some(false),
        ..TemplateFields::default()
    };
    fixture
        .apply(&mut draft, &[template("start", fields.clone())])
        .unwrap();
    let mut uncovered = draft.clone();
    uncovered.choose_command_resume(true);
    assert_eq!(uncovered.command.yolo, None, "the old line needs an answer");

    for resume in [Some("new {conversation} {farhelm_args}".to_owned()), None] {
        let mut replaced = draft.clone();
        let pair = template(
            "pair",
            TemplateFields {
                resume_command: Some(resume.clone()),
                ..fields.clone()
            },
        );
        fixture.apply(&mut replaced, &[pair]).unwrap();
        assert_eq!(replaced.command.resume_on, resume.is_some());
        assert_eq!(replaced.command.resume, resume.unwrap_or_default());
        replaced.choose_command_resume(true);
        assert_eq!(replaced.command.yolo, Some(false));
    }
}

/// The launch kind applies before the agent type (R-DSP39), so a template that switches to Command and names an
/// agent declares that agent for the command. The Agent tab's own choices are left alone.
#[test]
fn the_launch_kind_applies_before_the_agent_type() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Claude, Some(&fixture.catalog), None);
    let declared = template(
        "declared",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Codex),
            command: Some("codex {farhelm_args}".into()),
            yolo: Some(false),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[declared]).unwrap();
    assert_eq!(draft.tab, Tab::Command);
    assert_eq!(draft.command.agent, Some(LaunchHarness::Codex));
    assert_eq!(draft.command.command, "codex {farhelm_args}");
    assert_eq!(draft.command.yolo, Some(false));
    assert_eq!(
        draft.agent.harness,
        Some(LaunchHarness::Claude),
        "the Agent tab keeps its draft"
    );
}

/// In an open launcher a template loads the chosen agent's remembered wrapper prefix just as
/// choosing the agent by hand does (R-KQFHG). A direct shortcut skips this step.
#[test]
fn a_templates_agent_loads_its_remembered_wrapper_prefix() {
    let fixture = Fixture::new();
    let mut by_hand = new_draft();
    by_hand.choose_harness(
        LaunchHarness::Codex,
        Some(&fixture.catalog),
        fixture
            .preferences
            .remembered_wrapper(LaunchHarness::Codex, None),
    );
    let mut by_template = new_draft();
    let codex = template(
        "codex",
        TemplateFields {
            agent: Some(LaunchHarness::Codex),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut by_template, &[codex]).unwrap();
    assert_eq!(by_template.agent.wrapper, "env FOO='a b'");
    assert_eq!(
        by_template, by_hand,
        "the template is exactly the hand edit"
    );
}

/// The wrapper prefix has three states (R-ATHWC): absent leaves the current prefix, including a remembered one;
/// present with words replaces it; present with no prefix clears it.
#[test]
fn a_wrapper_prefix_field_has_three_states() {
    let fixture = Fixture::new();
    let codex = |wrapper_prefix| {
        template(
            "codex",
            TemplateFields {
                agent: Some(LaunchHarness::Codex),
                wrapper_prefix,
                ..TemplateFields::default()
            },
        )
    };

    let mut absent = new_draft();
    fixture.apply(&mut absent, &[codex(None)]).unwrap();
    assert_eq!(
        absent.agent.wrapper, "env FOO='a b'",
        "absent keeps the remembered prefix"
    );

    let mut replaced = new_draft();
    fixture
        .apply(
            &mut replaced,
            &[codex(Some(Some(vec!["nice".into(), "-n5".into()])))],
        )
        .unwrap();
    assert_eq!(replaced.agent.wrapper, "nice -n5");

    let mut cleared = new_draft();
    fixture.apply(&mut cleared, &[codex(Some(None))]).unwrap();
    assert_eq!(
        cleared.agent.wrapper, "",
        "an explicit null overrides the remembered prefix"
    );
}

/// Custom flags travel with a template's Custom choice, and a later template's other permission clears them (R-P2C21:
/// "a later template setting another permission clears them").
#[test]
fn custom_words_are_cleared_by_a_later_templates_permission() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let custom = template(
        "custom",
        TemplateFields {
            agent: Some(LaunchHarness::Codex),
            permissions: Some(Some(LaunchPermission::Custom)),
            permission_flags: Some(vec!["--sandbox".into(), "read only".into()]),
            ..TemplateFields::default()
        },
    );
    fixture
        .apply(&mut draft, std::slice::from_ref(&custom))
        .unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Custom));
    assert_eq!(draft.agent.permission_flags, "--sandbox 'read only'");
    assert!(draft.agent.permissions_explicit);

    let guarded = template(
        "guarded",
        TemplateFields {
            permissions: Some(Some(LaunchPermission::Guarded)),
            ..TemplateFields::default()
        },
    );
    let mut stacked = new_draft();
    fixture.apply(&mut stacked, &[custom, guarded]).unwrap();
    assert_eq!(stacked.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(stacked.agent.permission_flags, "");
}

/// A model only one agent type offers picks that type when none is chosen, as typing it by hand does (R-98DHP: "a
/// bare `gpt-6-luna` picks Codex"); a model id the catalog does not list is kept as the chosen agent's custom model,
/// so a later agent switch clears it as it would a hand-typed one.
#[test]
fn a_model_picks_its_only_agent_and_a_custom_id_keeps_its_owner() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let luna = template(
        "luna",
        TemplateFields {
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[luna]).unwrap();
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-6-luna"));
    let mut by_hand = new_draft();
    by_hand.choose_catalog_model(
        LaunchHarness::Codex,
        "gpt-6-luna",
        Some(&fixture.catalog),
        fixture
            .preferences
            .remembered_wrapper(LaunchHarness::Codex, None),
    );
    assert_eq!(
        draft, by_hand,
        "the template is the same pick from the model list"
    );

    let custom = template(
        "custom-model",
        TemplateFields {
            agent: Some(LaunchHarness::Claude),
            model: Some(Some("claude-private-preview".into())),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[custom]).unwrap();
    assert_eq!(draft.agent.model.as_deref(), Some("claude-private-preview"));
    assert_eq!(draft.agent.model_owner, Some(LaunchHarness::Claude));
}

/// A model-only template for an older known ID sets both choices in the visible draft. Replay must use the
/// inferred agent's catalog edit so it retains the original model and its supported effort.
#[test]
fn an_older_model_template_applies_its_inferred_agent_to_the_draft() {
    let mut fixture = Fixture::new();
    for (id, family, harness, effort) in [
        (
            "gpt-6-astra",
            "astra",
            LaunchHarness::Codex,
            Some(LaunchEffort::Low),
        ),
        ("opencode/gpt-6.1-sol", "sol", LaunchHarness::OpenCode, None),
    ] {
        fixture.catalog.push(LaunchCatalogModel {
            id: id.into(),
            family: family.into(),
            latest: false,
            harness,
            efforts: effort.into_iter().collect(),
        });
        let mut draft = new_draft();
        assert_eq!(draft.agent.harness, None);
        let saved = template(
            "older model",
            TemplateFields {
                model: Some(Some(id.into())),
                effort: effort.map(|value| Some(value.into())),
                ..TemplateFields::default()
            },
        );
        fixture.apply(&mut draft, &[saved]).unwrap();
        assert_eq!(draft.agent.harness, Some(harness), "{id}");
        assert_eq!(draft.agent.model.as_deref(), Some(id));
        assert_eq!(draft.agent.model_owner, Some(harness));
        assert_eq!(draft.agent.effort, effort);
    }
}

/// Applying a template for a program that cannot receive the initial prompt leaves it dormant, as a hand edit does.
/// An explicit prompt edit still replaces it, and switching back makes the text eligible for the next request.
#[test]
fn the_prompt_follows_the_shared_fold() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    draft.edit_prompt("draft message".into());
    let message = template(
        "message",
        TemplateFields {
            prompt: Some("from the template".into()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[message]).unwrap();
    assert_eq!(draft.prompt, "from the template");

    for harness in [LaunchHarness::Bash, LaunchHarness::Zsh, LaunchHarness::Pi] {
        let unsupported = template(
            "switch",
            TemplateFields {
                agent: Some(harness),
                ..TemplateFields::default()
            },
        );
        fixture.apply(&mut draft, &[unsupported]).unwrap();
        assert_eq!(draft.agent.harness, Some(harness));
        assert_eq!(draft.prompt, "from the template");
        assert_eq!(draft.active_prompt(), None);
        draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
        assert_eq!(draft.active_prompt(), Some("from the template"));
    }
}

/// R-04NHW: an initial prompt survives unrelated template applications, and a template that sets it, to the empty
/// text included, replaces it (the old "initial prompt launcher template stacking" case). A dormant prompt, kept while
/// the Command tab is chosen or while the agent type takes none, must not be dropped by a template that never names the
/// prompt, or a name-only template would silently lose the message. Specified: a Codex draft's prompt is cleared by a
/// template setting `prompt: ""`; set again, it survives a name-only template applied on the Command tab and another
/// applied with Goose chosen by hand, and is still the draft's once Codex is chosen again.
#[test]
fn an_unrelated_template_leaves_a_dormant_prompt_and_an_empty_one_clears_it() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    draft.edit_prompt("draft message".into());
    let clear = template(
        "clear",
        TemplateFields {
            prompt: Some(String::new()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[clear]).unwrap();
    assert_eq!(draft.prompt, "", "the empty prompt cleared it");

    draft.edit_prompt("draft message".into());
    let name_only = template(
        "name-only",
        TemplateFields {
            name: Some("unrelated edit".into()),
            ..TemplateFields::default()
        },
    );
    draft.choose_tab(Tab::Command);
    fixture
        .apply(&mut draft, std::slice::from_ref(&name_only))
        .unwrap();
    assert_eq!(draft.prompt, "draft message", "kept on the Command tab");
    draft.choose_tab(Tab::Agent);
    assert!(
        !LaunchHarness::Goose.supports_initial_prompt(false),
        "the premise: Goose takes no initial prompt"
    );
    draft.choose_harness(LaunchHarness::Goose, Some(&fixture.catalog), None);
    fixture.apply(&mut draft, &[name_only]).unwrap();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    assert_eq!(
        draft.prompt, "draft message",
        "kept with Goose, and the draft's again with Codex"
    );
}

/// R-TQZ9Q: a command template may carry a resume command, and an explicit `null` resets the choice, the way choosing
/// harness default by hand does (the old "a template fills the command tab and the folder, and a reset clears a
/// choice"). Specified: a command template declaring Claude, with a resume command, turns Resume on with that
/// text; on a Codex draft, a template with effort High sets it, and a later template with `effort: null` resets it to
/// the default.
#[test]
fn a_template_fills_the_resume_command_and_a_null_effort_resets_the_choice() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let command = template(
        "command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Claude),
            command: Some("claude {farhelm_args}".into()),
            resume_command: Some(Some("claude --resume {conversation} {farhelm_args}".into())),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[command]).unwrap();
    assert_eq!(draft.tab, Tab::Command);
    assert!(draft.command.resume_on, "Resume is on");
    assert_eq!(
        draft.command.resume,
        "claude --resume {conversation} {farhelm_args}"
    );

    let mut draft = new_draft();
    let high = template(
        "high",
        TemplateFields {
            agent: Some(LaunchHarness::Codex),
            model: Some(Some("gpt-6-luna".into())),
            effort: Some(Some(LaunchEffort::High.into())),
            ..TemplateFields::default()
        },
    );
    let reset = template(
        "reset",
        TemplateFields {
            effort: Some(None),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[high]).unwrap();
    assert_eq!(draft.agent.effort, Some(LaunchEffort::High), "the premise");
    fixture.apply(&mut draft, &[reset]).unwrap();
    assert_eq!(draft.agent.effort, None, "the reset chose the default");
}

/// R-5YPHQ: a template's workspace-trust field, from before trust left the launcher, "is ignored when applied".
/// Refusing it would make every such old template unusable. Ignoring it is structural beyond that: the draft has no
/// trust to set and the launch selection carries none, so the test pins only that the field is not refused. Specified:
/// Codex templates with `workspace_trust` true, false and null each apply without refusal.
#[test]
fn an_old_templates_workspace_trust_is_ignored_when_applied() {
    let fixture = Fixture::new();
    for trust in [Some(true), Some(false), None] {
        let mut draft = new_draft();
        let old = template(
            "old",
            TemplateFields {
                kind: Some(LauncherKind::Agent),
                agent: Some(LaunchHarness::Codex),
                workspace_trust: Some(trust),
                ..TemplateFields::default()
            },
        );
        fixture
            .apply(&mut draft, &[old])
            .unwrap_or_else(|refusal| panic!("{trust:?}: {refusal}"));
    }
}

/// A retired container choice in a stored template is shown so it can be removed, but applying it is refused (R-TWC9W:
/// retired container selections in a stored setup are "dropped or refused, with an explanation"), naming the field,
/// with nothing applied; a template that applied part of it would start a session the container settings no longer
/// describe. Specified: a Codex template carrying a container object is refused with a reason naming the container, and
/// the draft keeps its agent type unchosen.
#[test]
fn a_retired_container_template_is_refused_and_changes_nothing() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let before = draft.clone();
    let retired = template(
        "retired",
        TemplateFields {
            agent: Some(LaunchHarness::Codex),
            container: Some(Some(farhelm_proto::ContainerConfig {
                engine: farhelm_proto::ContainerEngine::Podman,
                image: "localhost/agent:latest".into(),
                api_proxy_port: 42000,
                github_token_file: None,
            })),
            ..TemplateFields::default()
        },
    );
    let refusal = fixture.apply(&mut draft, &[retired]).unwrap_err();
    assert!(refusal.to_lowercase().contains("container"), "{refusal}");
    assert_eq!(draft, before, "nothing applied");
}

// ---------------------------------------------------------------------------------------------------------------------
// Refusals
// ---------------------------------------------------------------------------------------------------------------------

/// A later valid agent must never mask a retired one. Both forms of the old choice refuse
/// the whole sequence, including earlier changes to unrelated fields.
#[test]
fn a_cursor_template_refuses_the_batch_even_when_overridden() {
    check_retired_batch(LaunchHarness::Cursor, LaunchHarness::Claude);
}

/// Sharing a program and hook file doesn't make the retired choice a valid step toward a 2.x launch.
#[test]
fn a_grok_template_refuses_the_batch_even_when_overridden() {
    check_retired_batch(LaunchHarness::Grok, LaunchHarness::GrokBuild);
}

/// Check both tabs and a destination change, so dropping only the incompatible step would fail the test.
fn check_retired_batch(retired: LaunchHarness, replacement: LaunchHarness) {
    let fixture = Fixture::new();
    for kind in [LauncherKind::Agent, LauncherKind::Command] {
        let mut draft = new_draft();
        let before = draft.clone();
        let step = |name, agent| {
            template(
                name,
                TemplateFields {
                    kind: Some(kind),
                    agent: Some(agent),
                    ..TemplateFields::default()
                },
            )
        };
        let first = template(
            "folder",
            TemplateFields {
                destination: Some(TemplateDestination::Folder("/other".into())),
                ..TemplateFields::default()
            },
        );
        let refusal = fixture
            .apply(
                &mut draft,
                &[first, step("obsolete", retired), step("later", replacement)],
            )
            .unwrap_err();
        assert!(
            refusal.contains("obsolete")
                && refusal.contains(retired.display_name())
                && refusal.contains("Agent type:")
                && !refusal.contains("--agent"),
            "{refusal}"
        );
        assert_eq!(draft, before);
    }
}

/// A Clone of a Cursor or old Grok session keeps the retired agent selected, and the launcher shows it as a read-only
/// summary with no Initial prompt box. A prompt-only template accepted there would sit unseen until Enter on a
/// replacement agent chose it and launched in one key press, sending the message without its preview or the escaped
/// warning for invisible formatting (R-C4JRZ). Specified: on such a Clone a prompt-only template is refused naming the
/// initial prompt and leaves the draft as it was; a template that also picks an offered agent applies, and its prompt is
/// the one the next request would send.
#[test]
fn a_template_prompt_is_refused_on_a_retired_agent_clone() {
    let fixture = Fixture::new();
    for (retired, offered) in [
        (LaunchHarness::Cursor, LaunchHarness::Claude),
        (LaunchHarness::Grok, LaunchHarness::GrokBuild),
    ] {
        let source = session(SessionLaunch::Agent {
            custom_reporting: None,
            selection: LaunchSelection {
                custom_agent: None,
                harness: retired,
                model: None,
                effort: None,
                permissions: None,
                permission_flags: None,
                guarded_reviewer: None,
                workspace_trust: None,
                wrapper_prefix: None,
                container: None,
            },
            start: vec!["agent".into(), "{farhelm_args}".into()],
            resume: None,
        });
        let mut draft = LaunchDraft::clone_of(&source, Some(1));
        assert_eq!(
            draft.agent.harness,
            Some(retired),
            "the premise: Clone keeps the retired agent"
        );
        let before = draft.clone();
        let prompt_only = template(
            "message",
            TemplateFields {
                prompt: Some("from the template".into()),
                ..TemplateFields::default()
            },
        );
        let refusal = fixture.apply(&mut draft, &[prompt_only]).unwrap_err();
        assert!(
            refusal.contains("message")
                && refusal.contains("Initial prompt:")
                && refusal.contains("Choose another agent type"),
            "{retired:?}: {refusal}"
        );
        assert_eq!(draft, before, "{retired:?}: nothing applied");

        let switching = template(
            "switch",
            TemplateFields {
                agent: Some(offered),
                prompt: Some("from the template".into()),
                ..TemplateFields::default()
            },
        );
        fixture.apply(&mut draft, &[switching]).unwrap();
        assert_eq!(draft.agent.harness, Some(offered));
        assert_eq!(
            draft.active_prompt(),
            Some("from the template"),
            "{retired:?}"
        );
    }
}

/// A template whose field does not apply is refused naming the field, and nothing from it is applied (R-94924). Within
/// a batch, a later refusal takes back nothing because nothing was applied yet: one press, one pick or one completed
/// sequence is one refusal unit.
#[test]
fn a_refusal_anywhere_in_the_batch_leaves_the_draft_unchanged() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_tab(Tab::Command);
    let before = draft.clone();
    let model_on_command = template(
        "model-on-command",
        TemplateFields {
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    );
    let refusal = fixture
        .apply(&mut draft, std::slice::from_ref(&model_on_command))
        .unwrap_err();
    assert_eq!(
        refusal,
        "Template \"model-on-command\" was not applied. Model: This field requires an agent launch. Switch to the Agent tab."
    );
    assert_eq!(draft, before);

    let fine = template(
        "fine",
        TemplateFields {
            command: Some("make dev".into()),
            ..TemplateFields::default()
        },
    );
    assert!(
        fixture
            .apply(&mut draft, &[fine, model_on_command])
            .is_err()
    );
    assert_eq!(
        draft, before,
        "the first template's edits did not land either"
    );
}

/// A template names a host by its recorded install identity, so a row in the identity-mismatch phase (whose recorded
/// identity belongs to the install it used to reach) and a session-owned environment host never match. The template
/// is refused rather than aimed at the successor.
#[test]
fn a_host_is_matched_only_by_a_usable_install_identity() {
    let mut fixture = Fixture::new();
    fixture.hosts[1].state = HostStateView::IdentityMismatch {
        recorded: "install-two".into(),
        reported: "install-three".into(),
    };
    assert_eq!(install_identity(&fixture.hosts[1]), None);
    let mut draft = new_draft();
    let before = draft.clone();
    let two = template(
        "two",
        TemplateFields {
            host: Some("install-two".into()),
            ..TemplateFields::default()
        },
    );
    let refusal = fixture
        .apply(&mut draft, std::slice::from_ref(&two))
        .unwrap_err();
    assert!(
        refusal.contains("Host: This host is unavailable. Choose a host in Templates."),
        "{refusal}"
    );
    assert_eq!(draft, before);

    let mut owned = Fixture::new();
    owned.hosts[1].is_session_owned = true;
    let refusal = owned.apply(&mut draft, &[two]).unwrap_err();
    assert!(
        refusal.contains("Host: This host is unavailable. Choose a host in Templates."),
        "{refusal}"
    );
}

/// A host change by template re-seeds a folder the user has not typed or picked, through the same hand edit as
/// choosing the host, and leaves a typed folder alone (R-QNDMB).
#[test]
fn a_templates_host_reseeds_only_an_untouched_folder() {
    let fixture = Fixture::new();
    let two = template(
        "two",
        TemplateFields {
            host: Some("install-two".into()),
            ..TemplateFields::default()
        },
    );
    let mut untouched = new_draft();
    fixture
        .apply(&mut untouched, std::slice::from_ref(&two))
        .unwrap();
    assert_eq!(
        (untouched.host, untouched.folder.value().as_str()),
        (Some(2), "/home/2")
    );

    let mut typed = new_draft();
    typed.edit_folder("/mine".into());
    fixture.apply(&mut typed, &[two]).unwrap();
    assert_eq!(
        (typed.host, typed.folder.value().as_str()),
        (Some(2), "/mine")
    );
}

/// A template that names both a host and a folder binds the folder to that host's installation, so once the host row
/// names another one, Launch is refused until the host or folder is chosen again. A template that names only a folder
/// binds it to nothing, also when an earlier template in the same press named the host, and so does a later template's
/// folder. Why: R-N5PTQ and R-EJQPF: the template means the folder on the machine it names; the same path on the machine
/// that took over the row can hold different work, and the launcher is the only guard (R-YX48Z).
#[test]
fn a_templates_folder_is_bound_to_the_host_it_names() {
    let fixture = Fixture::new();
    let fields = |host: Option<&str>, folder: Option<&str>| TemplateFields {
        host: host.map(str::to_owned),
        destination: folder.map(|folder| TemplateDestination::Folder(folder.into())),
        ..TemplateFields::default()
    };
    let both = template("both", fields(Some("install-two"), Some("/srv/work")));
    let host_only = template("host", fields(Some("install-two"), None));
    let folder_only = template("folder", fields(None, Some("/srv/work")));
    let mut retargeted = fixture.hosts.clone();
    retargeted[1].identity = Some("install-three".into());

    let mut bound = new_draft();
    fixture
        .apply(&mut bound, std::slice::from_ref(&both))
        .unwrap();
    assert_eq!(
        (bound.host, bound.folder.value().as_str()),
        (Some(2), "/srv/work")
    );
    assert!(
        !bound.folder_installation_moved(&fixture.hosts),
        "same install"
    );
    assert!(bound.folder_installation_moved(&retargeted), "retargeted");

    let mut typed = bound.clone();
    typed.edit_folder("/srv/work".into());
    assert!(
        !typed.folder_installation_moved(&retargeted),
        "the folder chosen again"
    );
    let mut chosen = bound.clone();
    chosen.choose_host(2, default_folder(2));
    assert!(
        !chosen.folder_installation_moved(&retargeted),
        "the host chosen again"
    );

    for (what, batch) in [
        ("a folder alone", vec![folder_only.clone()]),
        (
            "host and folder from two templates",
            vec![host_only, folder_only.clone()],
        ),
        ("a later template's folder", vec![both, folder_only]),
    ] {
        let mut unbound = new_draft();
        fixture.apply(&mut unbound, &batch).unwrap();
        assert_eq!(unbound.folder.value(), "/srv/work", "{what}");
        assert_eq!(unbound.folder_install, None, "{what}");
    }
}

/// A template's repository destination is the repository field's choice (R-VBXRE), so it goes through
/// `LaunchDraft::choose_repository`, which also asks the helm for a new checkout preview; a folder destination is the
/// folder edit, which also returns a checkout draft to that folder. Specified: a repository template makes the
/// destination a managed checkout of that repository, chosen once, with the set-aside folder as it was; a later folder
/// template returns the draft to that folder.
#[test]
fn a_repository_destination_chooses_that_repository() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let folder_before = draft.folder.clone();
    let repo = template(
        "repo",
        TemplateFields {
            destination: Some(TemplateDestination::Github("Example/Project".into())),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[repo]).unwrap();
    let checkout = draft.checkout.clone().expect("a managed checkout");
    let chosen = checkout.repo.expect("a chosen repository");
    assert_eq!(
        (chosen.owner.as_str(), chosen.name.as_str()),
        ("example", "project")
    );
    assert_eq!(
        draft.preview_generation, 1,
        "chosen as a hand pick is, once"
    );
    assert_eq!(
        draft.folder, folder_before,
        "the folder is set aside, not changed"
    );

    let folder = template(
        "folder",
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/work".into())),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[folder]).unwrap();
    assert_eq!(
        (draft.checkout.clone(), draft.folder.value().as_str()),
        (None, "/work")
    );
}

/// A repository the shared fold takes as text must still be one the launcher can choose, or applying it would leave the
/// destination half-set. The old app refused it in its own two sentences: one for text that is no `owner/repo` pair at
/// all, one for a pair the rules refuse (a URL, a branch suffix, a bad name). Specified: `not a repo` and `a/b/c` are
/// each refused with the same reason as in the editor, and the draft is unchanged.
#[test]
fn a_destination_that_is_not_a_repository_is_refused() {
    let fixture = Fixture::new();
    for (text, reason) in [
        ("not a repo", "expected owner/repo"),
        ("a/b/c", "use owner/repo without a URL or branch"),
    ] {
        let mut draft = new_draft();
        let before = draft.clone();
        let bad = template(
            "bad",
            TemplateFields {
                destination: Some(TemplateDestination::Github(text.into())),
                ..TemplateFields::default()
            },
        );
        assert_eq!(
            fixture.apply(&mut draft, &[bad]).unwrap_err(),
            format!(
                "Template \"bad\" was not applied. Destination: {text:?} is not a GitHub repository ({reason})."
            )
        );
        assert_eq!(draft, before);
    }
}

/// The snapshot is what Save as template and the held-value checks read, so it must say what the launcher would launch
/// into: the chosen repository while a checkout is chosen, never the set-aside folder, and nothing for typed repository
/// text no one chose (the old `launcher_snapshot`: an unselected query "is an editor draft, not a reusable
/// destination"). Specified: a typed folder, then a typed repository query, then a chosen repository, read as the
/// folder, no destination, and the repository; applying the snapshot's destination to a fresh draft chooses it again.
#[test]
fn the_snapshot_reads_a_chosen_repository_as_the_destination() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.edit_folder("/typed".into());
    assert_eq!(
        snapshot(&draft, &fixture.hosts).destination,
        Some(TemplateDestination::Folder("/typed".into()))
    );
    draft.edit_repository_query("example/proj".into());
    assert_eq!(snapshot(&draft, &fixture.hosts).destination, None);
    draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
    let destination = snapshot(&draft, &fixture.hosts).destination;
    assert_eq!(
        destination,
        Some(TemplateDestination::Github("example/project".into()))
    );

    let mut fresh = new_draft();
    let again = template(
        "again",
        TemplateFields {
            destination,
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut fresh, &[again]).unwrap();
    assert_eq!(
        fresh.checkout.and_then(|checkout| checkout.repo),
        draft.checkout.and_then(|checkout| checkout.repo)
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Held values: Replace with and Restart with
// ---------------------------------------------------------------------------------------------------------------------

/// Replace with holds the host. A template naming the same host applies its other fields with the host left alone; one
/// naming another host is refused (R-94924: a template "that changes a field the current launcher mode holds fixed,
/// such as Replace with's host or folder").
#[test]
fn replace_with_drops_an_equal_host_and_refuses_another() {
    let fixture = Fixture::new();
    let session = session(SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: "make dev".into(),
        yolo: false,
        agent: None,
        resume: None,
    }));
    let mut draft = LaunchDraft::replace_with("s1", &session, Some(1));
    let same_host = template(
        "same-host",
        TemplateFields {
            host: Some("install-one".into()),
            command: Some("make test".into()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[same_host]).unwrap();
    assert_eq!(draft.command.command, "make test");
    assert_eq!(draft.host, Some(1));
    assert_eq!(
        draft.folder.value(),
        "/src/project",
        "an equal host is no host change, so no re-seed"
    );

    let before = draft.clone();
    let other_host = template(
        "other-host",
        TemplateFields {
            host: Some("install-two".into()),
            ..TemplateFields::default()
        },
    );
    let refusal = fixture.apply(&mut draft, &[other_host]).unwrap_err();
    assert!(
        refusal.contains("Host: This session's host cannot change."),
        "{refusal}"
    );
    assert_eq!(draft, before);
}

/// Replace with holds the source's folder too (R-J31VM: the destination stays the source's). A template
/// repeating that folder, trailing slash and all, applies its other fields with the folder left alone; one naming
/// another folder, or any repository, is refused whole. Why: applying the rest while dropping the destination would
/// launch somewhere other than the template says, and taking it would move the replacement out of the source's folder
/// or checkout.
#[test]
fn replace_with_drops_an_equal_folder_and_refuses_another_destination() {
    let fixture = Fixture::new();
    let session = session(SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: "make dev".into(),
        yolo: false,
        agent: None,
        resume: None,
    }));
    let mut draft = LaunchDraft::replace_with("s1", &session, Some(1));
    assert_eq!(
        draft.folder.value(),
        "/src/project",
        "the premise: the source's folder"
    );
    let same_folder = template(
        "same-folder",
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/src/project/".into())),
            command: Some("make test".into()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[same_folder]).unwrap();
    assert_eq!(draft.command.command, "make test");
    assert_eq!(draft.folder.value(), "/src/project");

    for (name, destination) in [
        (
            "other-folder",
            TemplateDestination::Folder("/srv/elsewhere".into()),
        ),
        (
            "repository",
            TemplateDestination::Github("acme/widget".into()),
        ),
    ] {
        let before = draft.clone();
        let moving = template(
            name,
            TemplateFields {
                destination: Some(destination),
                command: Some("make lint".into()),
                ..TemplateFields::default()
            },
        );
        let refusal = fixture.apply(&mut draft, &[moving]).unwrap_err();
        assert!(
            refusal.contains("Destination: This session's folder cannot change."),
            "{name}: {refusal}"
        );
        assert_eq!(draft, before, "{name}: nothing from it is applied");
    }
}

/// Restart with holds the launch kind, the agent type, the host, the folder and the name. A template that repeats them
/// exactly (the folder with a trailing slash, the title byte for byte) applies silently as nothing for those fields,
/// and its other edits land. Without the removal, every one of those fields would be refused as a change to a held
/// field, so the template applying at all is what this pins.
#[test]
fn restart_with_applies_equal_held_values_as_nothing() {
    let fixture = Fixture::new();
    let mut draft = restart_draft();
    let repeat = template(
        "repeat",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Codex),
            host: Some("install-one".into()),
            destination: Some(TemplateDestination::Folder("/src/project/".into())),
            name: Some("source".into()),
            name_kind: Some(TemplateNameKind::Fixed),
            permissions: Some(Some(LaunchPermission::Yolo)),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[repeat]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert_eq!(
        draft.name_kind, None,
        "a repeated name brings no template kind with it"
    );
    assert_eq!(draft.folder.value(), "/src/project");
}

/// Restart with keeps the launch kind, agent type, host, folder and session name fixed and never sends an initial
/// prompt, so a template that would change one of them must be refused whole, naming the field, or a partly applied
/// batch would restart with edits the user never saw as one unit (the old `restart-with.spec.ts` case "restart with
/// refuses a template's held ${field} atomically", over the same six fields). Specified: beside a Low effort, which
/// alone applies, a template changing the launch kind, the agent type, the host (another install, not a placement), the
/// folder, the session name or the initial prompt is refused naming that field, and the draft is
/// unchanged, the effort included.
#[test]
fn restart_with_refuses_a_change_to_a_held_field() {
    // A plain function pointer per field, so the different closures can share one array.
    type Change = fn(&mut TemplateFields);
    let fixture = Fixture::new();
    let low = TemplateFields {
        effort: Some(Some(LaunchEffort::Low.into())),
        ..TemplateFields::default()
    };
    fixture
        .apply(&mut restart_draft(), &[template("low", low.clone())])
        .expect("the premise: the effort alone applies");
    let changes: [(&str, Change); 6] = [
        ("Launch kind", |f| f.kind = Some(LauncherKind::Command)),
        ("Agent type", |f| f.agent = Some(LaunchHarness::Claude)),
        ("Host", |f| f.host = Some("install-two".into())),
        ("Destination", |f| {
            f.destination = Some(TemplateDestination::Folder("/other-folder".into()))
        }),
        ("Session name", |f| f.name = Some("source-other".into())),
        ("Initial prompt", |f| f.prompt = Some("hello".into())),
    ];
    for (field, change) in changes {
        let mut fields = low.clone();
        change(&mut fields);
        let mut draft = restart_draft();
        let before = draft.clone();
        assert_eq!(
            fixture
                .apply(&mut draft, &[template("held", fields)])
                .unwrap_err(),
            format!(
                "Template \"held\" was not applied. {field}: You can't change this field when restarting a session."
            )
        );
        assert_eq!(draft, before, "{field}: nothing applied");
    }
}

/// In Restart with, a template's explicit permission reset asks for the agent's guarded default rather than the
/// historical unset value the stored command may carry, so it reads as the change the helm would make.
#[test]
fn restart_with_resets_permissions_to_todays_default() {
    let fixture = Fixture::new();
    let mut draft = restart_draft();
    draft.choose_permissions(Some(LaunchPermission::Yolo));
    let reset = template(
        "reset",
        TemplateFields {
            permissions: Some(None),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[reset]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
}

/// A partial agent template is how a user keeps resume settings, so in Restart with it must change what a restart may
/// change and reach the restart it sends; the tests above pin only what is dropped or refused (the old
/// `restart-with.spec.ts` case "restart with applies an allowed partial agent template"). Specified: on a Codex session
/// stored with no model and no permission, a template choosing `gpt-6-luna`, Low effort, a permission reset and the
/// wrapper prefix `env RESUME_MODE=1` keeps Codex, and the restart sends exactly that selection, the reset as Guarded,
/// and no command edit.
#[test]
fn restart_with_applies_a_partial_agent_template_and_sends_its_choices() {
    let fixture = Fixture::new();
    let mut session = restart_session(None);
    // No stored permission, as the old case's session had, so the reset's Guarded is a change the body must carry.
    if let SessionLaunch::Agent { selection, .. } = &mut session.launch {
        selection.permissions = None;
    }
    let mut draft = LaunchDraft::restart_with("s1", &session, Some(1)).unwrap();
    let settings = template(
        "resume-settings",
        TemplateFields {
            model: Some(Some("gpt-6-luna".into())),
            effort: Some(Some(LaunchEffort::Low.into())),
            permissions: Some(None),
            wrapper_prefix: Some(Some(vec!["env".into(), "RESUME_MODE=1".into()])),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[settings]).unwrap();
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
    let body = restart_body(&fixture, &draft, &session.launch).expect("the template made an edit");
    assert_eq!(
        body.with,
        Some(LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: Some("gpt-6-luna".into()),
            effort: Some(LaunchEffort::Low.into()),
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: Some(vec!["env".into(), "RESUME_MODE=1".into()]),
            container: None,
        })
    );
    assert_eq!(body.with_command, None);
}

/// A command template edits only a command launch's own fields, so it needs no launch kind or agent type to apply in
/// Restart with, and the session keeps its declared agent and Resume (the old `restart-with.spec.ts` case "restart with
/// applies an allowed partial command template"). Specified: on a Claude command session with a resume command, a
/// template setting only a new command, a new resume command and YOLO keeps the Command tab with Resume on, and the
/// restart sends that command launch for Claude, and no agent edit.
#[test]
fn restart_with_applies_a_partial_command_template_and_sends_it() {
    let fixture = Fixture::new();
    let mut session = session(SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: "claude {farhelm_args}".into(),
        yolo: false,
        agent: Some(LaunchHarness::Claude),
        resume: Some("claude --resume {conversation} {farhelm_args}".into()),
    }));
    session.restart_offer = RestartOffer::Resume;
    let mut draft = LaunchDraft::restart_with("s1", &session, Some(1)).unwrap();
    let command = "claude --model sonnet {farhelm_args}";
    let resume = "claude --model sonnet --resume {conversation} {farhelm_args}";
    let edit = template(
        "resume-command",
        TemplateFields {
            command: Some(command.into()),
            resume_command: Some(Some(resume.into())),
            yolo: Some(true),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[edit]).unwrap();
    assert_eq!(draft.tab, Tab::Command);
    assert!(draft.command.resume_on, "Resume stays on");
    let body = restart_body(&fixture, &draft, &session.launch).expect("the template made an edit");
    assert_eq!(
        body.with_command,
        Some(CommandLaunch {
            custom_agent: None,
            command: command.into(),
            yolo: true,
            agent: Some(LaunchHarness::Claude),
            resume: Some(resume.into()),
        })
    );
    assert_eq!(body.with, None);
}

/// Restart with retains the session's resume command. A replacement start command's No can't dismiss its
/// YOLO warning, and a stored No can't cover an unanswered replacement (R-GGHZ4). In the latter case
/// Restart with must withhold the request until the user answers.
#[test]
fn restart_with_combines_yolo_with_the_stored_command() {
    let fixture = Fixture::new();
    let resume = "claude --resume {conversation} {farhelm_args}";
    let replacement = "claude --model sonnet {farhelm_args}";
    for (stored, answer, expected) in [(true, Some(false), Some(true)), (false, None, None)] {
        let mut session = session(SessionLaunch::Command(CommandLaunch {
            custom_agent: None,
            command: "claude {farhelm_args}".into(),
            yolo: stored,
            agent: Some(LaunchHarness::Claude),
            resume: Some(resume.into()),
        }));
        session.restart_offer = RestartOffer::Resume;
        let mut draft = LaunchDraft::restart_with("s1", &session, Some(1)).unwrap();
        assert!(draft.command.resume_on);
        assert_eq!(draft.command.resume, resume);
        assert_eq!(draft.command.yolo, Some(stored));
        let edit = template(
            "start",
            TemplateFields {
                command: Some(replacement.into()),
                yolo: answer,
                ..TemplateFields::default()
            },
        );
        fixture.apply(&mut draft, &[edit]).unwrap();
        assert_eq!(draft.command.command, replacement);
        assert_eq!(draft.command.resume, resume);
        assert_eq!(draft.command.yolo, expected);
        if expected.is_none() {
            assert!(restart_body(&fixture, &draft, &session.launch).is_none());
            draft.choose_command_yolo(false);
        }
        let body = restart_body(&fixture, &draft, &session.launch).unwrap();
        assert_eq!(body.with_command.unwrap().yolo, stored);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The escalation banner and the session name's kind
// ---------------------------------------------------------------------------------------------------------------------

/// The banner is judged once per batch, against the draft from before it: two templates that switch Codex to Claude
/// and then to Pi raise one banner from Codex's Guarded to Pi's YOLO, whose Undo is the draft before the press. A
/// switching template that chooses the permission itself raises none, since a direct choice never does.
#[test]
fn escalation_is_judged_once_for_the_batch() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    let before = draft.clone();
    let agent = |name: &str, harness| {
        template(
            name,
            TemplateFields {
                agent: Some(harness),
                ..TemplateFields::default()
            },
        )
    };
    let edit = fixture
        .apply(
            &mut draft,
            &[
                agent("claude", LaunchHarness::Claude),
                agent("pi", LaunchHarness::Pi),
            ],
        )
        .unwrap();
    assert!(edit.switched_agent);
    let escalation = edit.escalation.expect("Guarded to YOLO is an escalation");
    assert_eq!(
        escalation.undo_help(),
        "Revert to your settings from before this change"
    );
    assert_eq!(escalation.before, Some(LaunchPermission::Guarded));
    assert_eq!(escalation.after, Some(LaunchPermission::Yolo));
    assert_eq!(*escalation.undo, before);

    let mut chosen = before.clone();
    let pi_yolo = template(
        "pi-yolo",
        TemplateFields {
            agent: Some(LaunchHarness::Pi),
            permissions: Some(Some(LaunchPermission::Yolo)),
            ..TemplateFields::default()
        },
    );
    let edit = fixture.apply(&mut chosen, &[pi_yolo]).unwrap();
    assert!(edit.switched_agent);
    assert_eq!(edit.escalation, None);
}

/// A template switching away from the dormant Agent choice must warn even without a
/// reset. Undo covers edits made before the switch and returns to the original tab.
#[test]
fn a_template_switch_compares_the_agent_draft_kept_on_command() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_tab(Tab::Command);
    assert_eq!(draft.tab, Tab::Command);
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    let before = draft.clone();
    let folder = template(
        "folder",
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/other".into())),
            ..TemplateFields::default()
        },
    );
    let mut pi = agent_template(LaunchHarness::Pi, None);
    pi.fields.kind = Some(LauncherKind::Agent);
    let applied = fixture.apply(&mut draft, &[folder, pi]).unwrap();
    assert_eq!(draft.folder.value(), "/other");
    assert_eq!(draft.tab, Tab::Agent);
    let escalation = applied.escalation.expect("Pi only offers YOLO");
    assert_eq!(
        escalation.message(),
        "Permissions changed: Guarded → YOLO - Pi doesn't support Guarded."
    );
    assert_eq!(
        escalation.undo_help(),
        "Revert to your settings from before this change"
    );
    assert_eq!(*escalation.undo, before);
}

/// A template's name is a base name unless it says fixed; typing in Name afterwards makes it the user's exact name and
/// drops the kind (R-DAS1X: "Typing in Name or accepting `name:` makes it the user's exact name").
#[test]
fn a_templates_name_kind_lasts_until_the_name_is_typed() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let named = template(
        "named",
        TemplateFields {
            name: Some("webbuilder".into()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[named]).unwrap();
    assert_eq!(
        draft.name_kind,
        Some(TemplateNameKind::Base),
        "absent kind means base"
    );
    assert_eq!(
        snapshot(&draft, &fixture.hosts).name_kind,
        Some(TemplateNameKind::Base)
    );
    draft.edit_name("webbuilder".into());
    assert_eq!(draft.name_kind, None);
}

/// R-M7QSN: a template base name "takes its first free candidate from the base", so a second template's base starts its
/// own search. Carrying the first one's number over would name the checkout and the session `docs-3` with `docs` free.
/// Reapplying the same base without an intervening exact name keeps its place.
/// Specified: with a repository chosen and base `review` moved on to `review-3`, applying `review` again leaves
/// `review-3`, and applying `docs` gives `docs`.
#[test]
fn a_different_base_name_starts_its_own_numbering() {
    let fixture = Fixture::new();
    let named = |name: &str| {
        template(
            name,
            TemplateFields {
                name: Some(name.into()),
                ..TemplateFields::default()
            },
        )
    };
    let mut draft = new_draft();
    draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
    fixture.apply(&mut draft, &[named("review")]).unwrap();
    assert!(draft.advance_checkout_name("review"));
    assert!(draft.advance_checkout_name("review-2"));
    assert_eq!(draft.checkout_title(), "review-3", "the premise");

    fixture.apply(&mut draft, &[named("review")]).unwrap();
    assert_eq!(draft.checkout_title(), "review-3");
    fixture.apply(&mut draft, &[named("docs")]).unwrap();
    assert_eq!(draft.checkout_title(), "docs");
}

/// An exact name between two applications of the same base ends the old search. Otherwise a folder freed in the
/// meantime would be skipped. Without the intervening edit the same template keeps its current number (R-M7QSN).
#[test]
fn an_exact_name_restarts_numbering_when_the_base_returns() {
    let fixture = Fixture::new();
    let named = |name_kind| {
        template(
            "docs",
            TemplateFields {
                name: Some("docs".into()),
                name_kind,
                ..TemplateFields::default()
            },
        )
    };
    for exact in [None, Some(TemplateNameKind::Fixed)] {
        let mut draft = new_draft();
        draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
        fixture.apply(&mut draft, &[named(None)]).unwrap();
        assert!(draft.advance_checkout_name("docs"));
        assert_eq!(draft.checkout_title(), "docs-2");
        fixture.apply(&mut draft, &[named(None)]).unwrap();
        assert_eq!(draft.checkout_title(), "docs-2");

        match exact {
            Some(kind) => {
                fixture.apply(&mut draft, &[named(Some(kind))]).unwrap();
            }
            None => draft.edit_name("docs".into()),
        }
        assert_eq!(draft.name_kind, exact);
        assert_eq!(draft.checkout_title(), "docs");
        assert!(draft.numbered_base().is_none());
        fixture.apply(&mut draft, &[named(None)]).unwrap();
        assert_eq!(draft.checkout_title(), "docs");
        assert!(draft.advance_checkout_name("docs"));
        assert_eq!(draft.checkout_title(), "docs-2");
    }
}

/// A batch replays all the name edits before the next draw. Going through a fixed name starts a fresh preview
/// even when the first and last bases are both unsuffixed `docs`. Reapplying the base alone keeps the preview.
/// A batch that also goes through a folder drops and recreates the checkout, so cover that separately.
#[test]
fn a_fixed_name_mid_batch_starts_a_fresh_preview_for_the_same_base() {
    let fixture = Fixture::new();
    let named = |id: &str, kind| {
        template(
            id,
            TemplateFields {
                name: Some("docs".into()),
                name_kind: Some(kind),
                ..TemplateFields::default()
            },
        )
    };
    for via_folder in [false, true] {
        let mut draft = new_draft();
        draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
        let mut base = named("numbered", TemplateNameKind::Base);
        let mut fixed = named("exact", TemplateNameKind::Fixed);
        fixture
            .apply(&mut draft, std::slice::from_ref(&base))
            .unwrap();
        assert_eq!(draft.numbered_base().as_deref(), Some("docs"));
        let first = draft.preview_generation;
        fixture
            .apply(&mut draft, std::slice::from_ref(&base))
            .unwrap();
        assert_eq!(draft.preview_generation, first);

        if via_folder {
            fixed.fields.destination = Some(TemplateDestination::Folder("/work".into()));
            base.fields.destination = Some(TemplateDestination::Github("example/project".into()));
        }
        fixture.apply(&mut draft, &[fixed, base]).unwrap();
        assert_eq!(draft.numbered_base().as_deref(), Some("docs"));
        assert_eq!(draft.checkout_title(), "docs");
        assert_ne!(draft.preview_generation, first);
    }
}

/// The snapshot reads the host by its usable install identity and leaves out text that does not parse, so Save as
/// template never captures a half-typed wrapper or a mismatched host's predecessor identity.
#[test]
fn the_snapshot_reads_identities_and_skips_unparsed_text() {
    let mut fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    draft.edit_wrapper("env 'unterminated".into());
    let state = snapshot(&draft, &fixture.hosts);
    assert_eq!(state.host.as_deref(), Some("install-one"));
    assert_eq!(state.wrapper_prefix, None);
    assert_eq!(state.kind, Some(LauncherKind::Agent));

    fixture.hosts[0].state = HostStateView::IdentityMismatch {
        recorded: "install-one".into(),
        reported: "install-other".into(),
    };
    assert_eq!(snapshot(&draft, &fixture.hosts).host, None);
}

/// In a Command restart, a template's explicit reset of the resume command would switch Resume off, which Restart with
/// does not allow (R-JCMPE: "Initial prompts, and clearing a command's resume choice, remain refused").
#[test]
fn restart_with_refuses_clearing_a_commands_resume() {
    let fixture = Fixture::new();
    let mut session = session(SessionLaunch::Command(CommandLaunch {
        custom_agent: None,
        command: "codex {farhelm_args}".into(),
        yolo: false,
        agent: Some(LaunchHarness::Codex),
        resume: Some("codex resume {conversation} {farhelm_args}".into()),
    }));
    session.restart_offer = RestartOffer::Resume;
    let mut draft = LaunchDraft::restart_with("s1", &session, Some(1)).unwrap();
    assert_eq!(
        draft.tab,
        Tab::Command,
        "the premise: a command launch restarts on the Command tab"
    );
    let before = draft.clone();
    let reset = template(
        "reset",
        TemplateFields {
            resume_command: Some(None),
            ..TemplateFields::default()
        },
    );
    let refusal = fixture.apply(&mut draft, &[reset]).unwrap_err();
    assert!(
        refusal.contains("Resume command: You can't change this field when restarting a session."),
        "{refusal}"
    );
    assert_eq!(draft, before);
}

/// A permission chosen before the batch's last agent switch does not hide the banner: on OMP a template choosing
/// Approve and then one switching to Pi, which offers only YOLO, still warns, because the switch is what changed the
/// permission. Only the switching template's own choice hides it (`escalation_is_judged_once_for_the_batch`).
#[test]
fn a_permission_chosen_before_the_last_switch_still_raises_the_banner() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Omp, Some(&fixture.catalog), None);
    let approve = template(
        "approve",
        TemplateFields {
            permissions: Some(Some(LaunchPermission::Approve)),
            ..TemplateFields::default()
        },
    );
    let pi = template(
        "pi",
        TemplateFields {
            agent: Some(LaunchHarness::Pi),
            ..TemplateFields::default()
        },
    );
    let applied = fixture.apply(&mut draft, &[approve, pi]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(
        applied.escalation.is_some(),
        "the switch to Pi made the permission more dangerous"
    );
}

/// A batch that switches agents and back still reports a switch, so the view takes down a banner an earlier switch
/// raised (its Undo would take back this batch too). A batch that makes no edit to the agent controls leaves their
/// notice alone rather than clearing it.
#[test]
fn a_batch_reports_any_switch_and_leaves_an_untouched_notice() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    let agent = |name: &str, harness| {
        template(
            name,
            TemplateFields {
                agent: Some(harness),
                ..TemplateFields::default()
            },
        )
    };
    let there_and_back = fixture
        .apply(
            &mut draft,
            &[
                agent("claude", LaunchHarness::Claude),
                agent("codex", LaunchHarness::Codex),
            ],
        )
        .unwrap();
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
    assert!(there_and_back.switched_agent);

    let folder = template(
        "folder",
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/src/other".into())),
            ..TemplateFields::default()
        },
    );
    let applied = fixture.apply(&mut draft, &[folder]).unwrap();
    assert_eq!(
        applied,
        Applied {
            template: Some("folder".into()),
            folder_set: true,
            ..Applied::default()
        },
        "the form records the applied template and that it set the folder, and leaves the agent notice alone"
    );
}

/// A permission a later template chooses after the batch's last agent switch is a direct choice, not the switch's
/// doing: stacking `claude` and then a YOLO template on Codex's Guarded raises no banner, as the old app raised none.
#[test]
fn a_permission_chosen_after_the_last_switch_raises_no_banner() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    assert_eq!(
        draft.agent.permissions,
        Some(LaunchPermission::Guarded),
        "the premise: Codex starts below YOLO, so a banner could be raised"
    );
    let claude = template(
        "claude",
        TemplateFields {
            agent: Some(LaunchHarness::Claude),
            ..TemplateFields::default()
        },
    );
    let yolo = template(
        "yolo",
        TemplateFields {
            permissions: Some(Some(LaunchPermission::Yolo)),
            ..TemplateFields::default()
        },
    );
    let applied = fixture.apply(&mut draft, &[claude, yolo]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(applied.switched_agent);
    assert_eq!(applied.escalation, None);
}

/// An edit a later template makes after the switch leaves the switch's banner up, as the old app did: there, only an
/// agent switch replaced the banner, so stacking `pi` and then a template that switches to the Command tab on Codex's
/// Guarded still warns that Pi moved Guarded to YOLO, and its Undo goes back to before the press.
#[test]
fn a_later_edit_after_the_switch_keeps_the_switchs_banner() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    draft.choose_effort(Some(LaunchEffort::Low));
    assert_eq!(draft.agent.effort, Some(LaunchEffort::Low));
    let before = draft.clone();
    let pi = template(
        "pi",
        TemplateFields {
            agent: Some(LaunchHarness::Pi),
            ..TemplateFields::default()
        },
    );
    let command = template(
        "command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            ..TemplateFields::default()
        },
    );
    let applied = fixture.apply(&mut draft, &[pi, command]).unwrap();
    assert_eq!(draft.tab, Tab::Command);
    assert_eq!(draft.agent.effort, None);
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared effort when the agent changed.")
    );
    let escalation = applied
        .escalation
        .expect("the switch to Pi raised the banner before the later edit");
    assert_eq!(escalation.after, Some(LaunchPermission::Yolo));
    assert_eq!(*escalation.undo, before);
}

/// A template that chooses the agent type `harness` and, when given, a permission with it.
fn agent_template(harness: LaunchHarness, permission: Option<LaunchPermission>) -> LaunchTemplate {
    template(
        &format!("{harness:?}"),
        TemplateFields {
            agent: Some(harness),
            permissions: permission.map(Some),
            ..TemplateFields::default()
        },
    )
}

/// New with Goose set to ask before each action, the safest permission the tests below start from.
fn goose_on_approve(fixture: &Fixture) -> LaunchDraft {
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Goose, Some(&fixture.catalog), None);
    draft.choose_permissions(Some(LaunchPermission::Approve));
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Approve));
    draft
}

/// A reset leaves the default up to the agent, unlike naming YOLO in the template.
fn permission_reset() -> LaunchTemplate {
    template(
        "reset",
        TemplateFields {
            permissions: Some(None),
            ..TemplateFields::default()
        },
    )
}

/// A sequence has no visible starting agent. Even a model-inferred agent's default counts,
/// and passing through a shell or explicitly picking YOLO before the last switch can't hide
/// the most recent safer mode. Undo must still restore the whole intrinsic draft.
#[test]
fn direct_sequence_compares_every_earlier_agent() {
    use LaunchHarness::{Bash, Codex, Goose, Pi};
    use LaunchPermission::{Approve, Guarded, Yolo};
    let fixture = Fixture::new();
    let inferred = template(
        "model",
        TemplateFields {
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    );
    let (seed, _) = fixture.sequence(std::slice::from_ref(&inferred));
    assert_eq!(seed.agent.harness, Some(Codex));
    assert_eq!(
        Codex.request_permission(seed.agent.permissions),
        Some(Guarded)
    );
    for batch in [
        vec![inferred, agent_template(Pi, None)],
        vec![
            agent_template(Codex, Some(Guarded)),
            agent_template(Pi, None),
        ],
        vec![
            agent_template(Goose, Some(Approve)),
            agent_template(Codex, None),
            agent_template(Bash, None),
            agent_template(Goose, Some(Yolo)),
            agent_template(Pi, None),
        ],
    ] {
        let (draft, applied) = fixture.sequence(&batch);
        assert_eq!(draft.agent.harness, Some(Pi));
        let warning = applied.escalation.unwrap();
        assert_eq!((warning.before, warning.after), (Some(Guarded), Some(Yolo)));
        assert_eq!(warning.reason, EscalationReason::Unsupported);
        assert_eq!(*warning.undo, new_draft());
        assert_eq!(
            applied.notice.flatten().as_deref(),
            batch[0]
                .fields
                .model
                .is_some()
                .then_some("Cleared model because a later template changed the setup.")
        );
        let mut visible = new_draft();
        assert!(
            fixture
                .apply(&mut visible, &batch)
                .unwrap()
                .escalation
                .is_none()
        );
    }
}

/// A named mode on or after the last switch is deliberate. Resetting it, even to the
/// same mode, makes the default automatic again. The banner explains the last cause.
#[test]
fn direct_sequence_respects_explicit_modes_and_resets() {
    use LaunchHarness::{Bash, Codex, Goose, Omp};
    use LaunchPermission::{Approve, Guarded, Yolo};
    let fixture = Fixture::new();
    let approve = agent_template(Goose, Some(Approve));
    let mut batch = vec![
        approve.clone(),
        agent_template(Codex, None),
        agent_template(Omp, None),
    ];
    let (_, applied) = fixture.sequence(&batch);
    let warning = applied.escalation.unwrap();
    assert_eq!(
        (warning.before, warning.after),
        (Some(Approve), Some(Guarded))
    );
    assert_eq!(warning.reason, EscalationReason::TemplateSequence);
    batch.push(agent_template(Goose, Some(Yolo)));
    let (_, applied) = fixture.sequence(&batch);
    assert_eq!(applied.escalation, None);
    assert_eq!(applied.notice, Some(None));
    batch.push(permission_reset());
    let (_, applied) = fixture.sequence(&batch);
    let warning = applied.escalation.unwrap();
    assert_eq!((warning.before, warning.after), (Some(Guarded), Some(Yolo)));
    assert_eq!(warning.reason, EscalationReason::TemplateReset);
    let mut explicit = permission_reset();
    explicit.fields.permissions = Some(Some(Yolo));
    batch.push(explicit);
    assert_eq!(fixture.sequence(&batch).1.escalation, None);
    let (_, shell) = fixture.sequence(&[approve, agent_template(Bash, None)]);
    assert_eq!(shell.escalation, None);
    assert!(
        shell
            .notice
            .flatten()
            .unwrap()
            .contains("Bash starts a shell")
    );
    assert_eq!(
        fixture
            .sequence(&[agent_template(Goose, None)])
            .1
            .escalation,
        None
    );
}

/// The model can disappear before the template choosing effort even runs. Keep both
/// losses through the round trip, cancelling each independently on replacement or clear.
/// Don't blame the model when the final agent has no effort setting at all.
#[test]
fn direct_sequence_reports_only_surviving_losses() {
    use LaunchHarness::{Claude, Codex, GrokBuild, OpenCode};
    let fixture = Fixture::new();
    let mut model = agent_template(Codex, None);
    model.fields.model = Some(Some("gpt-6-luna".into()));
    let mut effort = agent_template(Claude, None);
    effort.fields.effort = Some(Some(LaunchEffort::High.into()));
    let mut no_effort = agent_template(OpenCode, None);
    no_effort.fields.model = Some(Some("opencode/glm-5.3".into()));
    let (draft, applied) = fixture.sequence(&[effort.clone(), no_effort]);
    assert_eq!(draft.agent.model.as_deref(), Some("opencode/glm-5.3"));
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared effort because a later template changed the setup.")
    );
    let mut batch = vec![
        model.clone(),
        effort,
        agent_template(GrokBuild, None),
        agent_template(Codex, None),
    ];
    let (draft, applied) = fixture.sequence(&batch);
    assert_eq!((draft.agent.model, draft.agent.effort), (None, None));
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared model and effort because a later template changed the setup.")
    );
    assert_eq!(applied.escalation, None);
    batch.push(model);
    let (draft, applied) = fixture.sequence(&batch);
    assert_eq!(draft.agent.model.as_deref(), Some("gpt-6-luna"));
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared effort because a later template changed the setup.")
    );
    for value in [None, Some(LaunchEffort::Low), Some(LaunchEffort::High)] {
        let mut last = agent_template(Codex, None);
        last.fields.effort = Some(value.map(Into::into));
        batch.push(last);
        let (draft, applied) = fixture.sequence(&batch);
        assert_eq!(draft.agent.effort, value);
        assert_eq!(applied.notice, Some(None));
        batch.pop();
    }
}

/// Blaming the model sends the user looking for another one, so it must be true that another one would help. A listed
/// model takes the blame alone only when some other model of the agent offers the lost level. The same holds in an open
/// launcher, which can still hold a level from an agent picked before the model list was read. No earlier template is to
/// blame there.
#[test]
fn a_listed_model_takes_the_blame_only_when_another_takes_the_effort() {
    use LaunchHarness::{Claude, Codex};
    let mut fixture = Fixture::new();
    let offers_max = |id: &str, harness| LaunchCatalogModel {
        id: id.into(),
        family: "other".into(),
        latest: false,
        harness,
        efforts: vec![LaunchEffort::Max],
    };
    fixture.catalog.push(offers_max("claude-max", Claude));
    let mut effort = agent_template(Claude, None);
    effort.fields.effort = Some(Some(LaunchEffort::Max.into()));
    let mut model = agent_template(Codex, None);
    model.fields.model = Some(Some("gpt-6-luna".into()));
    let only_model = template(
        "model",
        TemplateFields {
            model: Some(Some("gpt-6-luna".into())),
            ..TemplateFields::default()
        },
    );
    for expected in [
        "Cleared effort because that model or agent doesn't support it.",
        "Cleared effort because that model doesn't support it.",
    ] {
        let (draft, applied) = fixture.sequence(&[effort.clone(), model.clone()]);
        assert_eq!(draft.agent.model.as_deref(), Some("gpt-6-luna"));
        assert_eq!(draft.agent.effort, None);
        assert_eq!(applied.notice.flatten().as_deref(), Some(expected));

        let mut draft = new_draft();
        draft.choose_harness(Claude, None, None);
        draft.choose_effort(Some(LaunchEffort::Max));
        draft.choose_harness(Codex, None, None);
        assert_eq!(draft.agent.effort, Some(LaunchEffort::Max));
        let applied = fixture
            .apply(&mut draft, std::slice::from_ref(&only_model))
            .unwrap();
        assert_eq!(draft.agent.effort, None);
        assert_eq!(applied.notice.flatten().as_deref(), Some(expected));
        // Only the second pass has a Codex model that takes the level.
        fixture.catalog.push(offers_max("codex-max", Codex));
    }
}

/// Losing a mode without crossing a danger group still needs a notice. A later
/// explicit choice, a reset or a return to the requested mode cancels the loss.
#[test]
fn direct_sequence_reports_a_lost_approval_once() {
    use LaunchHarness::{Codex, Goose};
    use LaunchPermission::{Guarded, SmartApprove, Yolo};
    let fixture = Fixture::new();
    let mut batch = vec![
        agent_template(Goose, Some(SmartApprove)),
        agent_template(Codex, None),
    ];
    // An intervening default supplies the banner baseline, but it
    // cannot stand in for the user's earlier choice in the notice.
    let (_, warned) = fixture.sequence(&[
        agent_template(Goose, Some(LaunchPermission::Approve)),
        agent_template(Codex, None),
        agent_template(LaunchHarness::Pi, None),
    ]);
    assert_eq!(warned.escalation.unwrap().before, Some(Guarded));
    assert_eq!(
        warned.notice.flatten().as_deref(),
        Some("Also dropped the earlier permission choice (Approve).")
    );
    let (draft, applied) = fixture.sequence(&batch);
    assert_eq!(draft.agent.permissions, Some(Guarded));
    assert_eq!(applied.escalation, None);
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some(
            "Permissions switched to Guarded (this agent's default) because the previous mode isn't available."
        )
    );
    for last in [
        permission_reset(),
        agent_template(Codex, Some(Yolo)),
        agent_template(Goose, Some(SmartApprove)),
    ] {
        batch.push(last);
        let (_, applied) = fixture.sequence(&batch);
        assert_eq!(applied.escalation, None);
        assert_eq!(applied.notice, Some(None));
        batch.pop();
    }
}

/// A final Command leaves the Agent settings dormant. Keep their loss visible without
/// borrowing their escalation or overriding the command's own YOLO answer.
#[test]
fn direct_sequence_ending_on_command_keeps_its_own_answer() {
    let fixture = Fixture::new();
    let (draft, applied) = fixture.sequence(&[
        agent_template(LaunchHarness::Codex, Some(LaunchPermission::Guarded)),
        agent_template(LaunchHarness::Pi, None),
        template(
            "command",
            TemplateFields {
                kind: Some(LauncherKind::Command),
                command: Some("echo hello".into()),
                yolo: Some(false),
                ..TemplateFields::default()
            },
        ),
    ]);
    assert_eq!(draft.tab, Tab::Command);
    assert_eq!(draft.command.yolo, Some(false));
    assert_eq!(applied.escalation, None);
    assert!(
        applied
            .notice
            .flatten()
            .unwrap()
            .contains("Permissions switched to YOLO")
    );
}

/// An agent in a later template can't legitimize an ownerless permission. The earlier
/// name must not leak into the draft used to show the refusal.
#[test]
fn direct_sequence_refuses_ownerless_permissions_atomically() {
    let fixture = Fixture::new();
    let context = Context {
        defaults: Defaults::Direct,
        ..fixture.context()
    };
    let mut draft = new_draft();
    let mut permission = permission_reset();
    permission.fields.permissions = Some(Some(LaunchPermission::Guarded));
    let error = apply_sequence(
        &mut draft,
        &[
            template(
                "name",
                TemplateFields {
                    name: Some("example".into()),
                    ..TemplateFields::default()
                },
            ),
            permission,
            agent_template(LaunchHarness::Codex, None),
        ],
        &context,
    )
    .unwrap_err();
    let error = sentence("error", &error).accessible_name();
    assert!(
        error.contains("Approvals: This setting requires an agent type."),
        "{error}"
    );
    assert_eq!(draft, new_draft());
}

/// The last reset can itself escalate, even if an earlier template named a mode or
/// a later one hides the Agent draft. Undo must go back past every template.
#[test]
fn the_last_reset_compares_with_the_start_of_the_batch() {
    let fixture = Fixture::new();
    let codex = agent_template(LaunchHarness::Codex, None);
    let goose = agent_template(LaunchHarness::Goose, None);
    let command = template(
        "command",
        TemplateFields {
            kind: Some(LauncherKind::Command),
            ..TemplateFields::default()
        },
    );
    for (batch, final_agent) in [
        (vec![permission_reset()], LaunchHarness::Goose),
        (
            vec![codex.clone(), goose, permission_reset()],
            LaunchHarness::Goose,
        ),
        (
            vec![
                agent_template(LaunchHarness::Codex, Some(LaunchPermission::Yolo)),
                permission_reset(),
            ],
            LaunchHarness::Codex,
        ),
        (
            vec![
                codex,
                agent_template(LaunchHarness::Goose, Some(LaunchPermission::Approve)),
                permission_reset(),
            ],
            LaunchHarness::Goose,
        ),
        (vec![permission_reset(), command], LaunchHarness::Goose),
    ] {
        let mut draft = goose_on_approve(&fixture);
        let before = draft.clone();
        let applied = fixture.apply(&mut draft, &batch).unwrap();
        assert_eq!(draft.agent.harness, Some(final_agent));
        assert_eq!(draft.agent.permissions, None);
        assert_eq!(applied.notice, Some(None));
        let escalation = applied
            .escalation
            .expect("the default is riskier than Approve");
        assert_eq!(escalation.after, final_agent.omitted_permission());
        assert_eq!(
            escalation.message(),
            if escalation.after == Some(LaunchPermission::Guarded) {
                "Permissions changed: Approve → Guarded - a template reset permissions to Codex's default."
            } else {
                "Permissions changed: Approve → YOLO - a template reset permissions to Goose's default."
            }
        );
        assert_eq!(
            escalation.undo_help(),
            "Revert to your settings from before this change"
        );
        assert_eq!(*escalation.undo, before);
    }
}

/// Bash itself has no permission. A batch passing through it still compares the
/// agent on each end, including a reset in the very template that picks Goose.
#[test]
fn a_shell_in_the_middle_does_not_hide_a_reset() {
    let fixture = Fixture::new();
    let mut draft = goose_on_approve(&fixture);
    let before = draft.clone();
    let mut reset = permission_reset();
    reset.fields.agent = Some(LaunchHarness::Goose);
    let applied = fixture
        .apply(
            &mut draft,
            &[agent_template(LaunchHarness::Bash, None), reset],
        )
        .unwrap();
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Goose));
    let escalation = applied.escalation.unwrap();
    assert_eq!(
        escalation.message(),
        "Permissions changed: Approve → YOLO - a template reset permissions to Goose's default."
    );
    assert_eq!(*escalation.undo, before);
}

/// Restart with holds the agent fixed, but a reset still replaces the saved Approve
/// with today's default. The warning and Undo must cover that change too.
#[test]
fn a_reset_warns_even_in_restart_with() {
    let fixture = Fixture::new();
    let mut source = session(SessionLaunch::Agent {
        custom_reporting: None,
        selection: goose_on_approve(&fixture).agent_selection().unwrap(),
        start: vec!["goose".into(), "{farhelm_args}".into()],
        resume: Some(vec![
            "goose".into(),
            "{conversation}".into(),
            "{farhelm_args}".into(),
        ]),
    });
    source.restart_offer = RestartOffer::Resume;
    let mut draft = LaunchDraft::restart_with("s1", &source, Some(1)).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Approve));
    let before = draft.clone();
    let applied = fixture.apply(&mut draft, &[permission_reset()]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(!applied.switched_agent);
    let escalation = applied.escalation.unwrap();
    assert_eq!(
        escalation.message(),
        "Permissions changed: Approve → YOLO - a template reset permissions to Goose's default."
    );
    assert_eq!(*escalation.undo, before);
}

/// Resetting to an equal or safer default must leave an earlier banner alone. Reporting
/// an agent switch here would make the view take that banner down.
#[test]
fn a_harmless_reset_is_not_an_agent_switch() {
    let fixture = Fixture::new();
    for mode in [LaunchPermission::Guarded, LaunchPermission::Yolo] {
        let mut draft = new_draft();
        draft.choose_harness(LaunchHarness::Codex, None, None);
        draft.choose_permissions(Some(mode));
        assert_eq!(draft.agent.permissions, Some(mode));
        let applied = fixture.apply(&mut draft, &[permission_reset()]).unwrap();
        assert_eq!(draft.agent.permissions, None);
        assert!(!applied.switched_agent);
        assert_eq!(applied.escalation, None);
        assert_eq!(applied.notice, Some(None));
    }
}

/// A batch that ends on the agent it began with is judged like any other (R-4XYRN).
/// Codex offers no Approve, and Goose comes back with its own
/// default, YOLO: without the banner the session would run unasked and nothing would have said so. The usual reason,
/// that the agent doesn't support Approve, would be false here (R-2456G). Specified: Goose on Approve, then a Codex and
/// a Goose template together, warns of Approve to YOLO in the templates' own words, and its Undo is the first draft.
#[test]
fn templates_that_return_to_the_first_agent_still_raise_the_banner() {
    let fixture = Fixture::new();
    let mut draft = goose_on_approve(&fixture);
    let before = draft.clone();
    let applied = fixture
        .apply(
            &mut draft,
            &[
                agent_template(LaunchHarness::Codex, None),
                agent_template(LaunchHarness::Goose, None),
            ],
        )
        .unwrap();
    assert_eq!(draft.agent.harness, before.agent.harness, "the premise");
    assert_eq!(
        applied.notice,
        Some(None),
        "only the red banner explains this"
    );
    let escalation = applied.escalation.expect("Approve to YOLO");
    assert_eq!(
        escalation.undo_help(),
        "Revert to your settings from before this change"
    );
    assert_eq!(
        escalation.message(),
        "Permissions changed: Approve → YOLO - an earlier template switched agents or changed permissions."
    );
    assert_eq!(*escalation.undo, before);
}

/// The templates' own reason is needed whenever the last agent offers the earlier permission, not only on a return to
/// the first agent: OMP offers Approve too, so "OMP doesn't support Approve" would be as false (R-2456G). Specified:
/// Goose on Approve, then Codex and OMP together, warns of Approve to Guarded in those words.
#[test]
fn templates_that_end_on_another_agent_with_the_permission_say_they_dropped_it() {
    let fixture = Fixture::new();
    let mut draft = goose_on_approve(&fixture);
    let applied = fixture
        .apply(
            &mut draft,
            &[
                agent_template(LaunchHarness::Codex, None),
                agent_template(LaunchHarness::Omp, None),
            ],
        )
        .unwrap();
    assert_eq!(
        applied.escalation.expect("Approve to Guarded").message(),
        "Permissions changed: Approve → Guarded - an earlier template switched agents or changed permissions."
    );
}

/// The user sees one action, and its result is more dangerous than what they had set,
/// whichever template in the middle did it (R-5RZZ4). Specified: Goose on Approve, then Codex
/// with YOLO and Goose, warns; the same with the last template naming YOLO itself does not.
#[test]
fn a_permission_an_earlier_template_set_raises_the_banner_and_the_last_ones_does_not() {
    let fixture = Fixture::new();
    let codex = agent_template(LaunchHarness::Codex, Some(LaunchPermission::Yolo));
    let mut draft = goose_on_approve(&fixture);
    let applied = fixture
        .apply(
            &mut draft,
            &[codex.clone(), agent_template(LaunchHarness::Goose, None)],
        )
        .unwrap();
    let escalation = applied.escalation.expect("Approve to YOLO");
    assert_eq!(
        (escalation.before, escalation.after),
        (
            Some(LaunchPermission::Approve),
            Some(LaunchPermission::Yolo)
        )
    );

    let mut draft = goose_on_approve(&fixture);
    let goose = agent_template(LaunchHarness::Goose, Some(LaunchPermission::Yolo));
    let applied = fixture.apply(&mut draft, &[codex, goose]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(applied.switched_agent);
    assert_eq!(applied.escalation, None, "the last template's own choice");
}

/// R-5RZZ4 counts a mode a later template names as chosen directly too. Without that,
/// the banner could say "Approve → YOLO" over a launcher that ends on Approve, or warn about a permission the user's
/// own last template names. Check that a named mode supersedes either a switch or a reset.
#[test]
fn a_permission_only_template_after_the_last_switch_raises_no_banner() {
    let fixture = Fixture::new();
    for last in [LaunchPermission::Approve, LaunchPermission::Yolo] {
        let there_and_back = [
            agent_template(LaunchHarness::Codex, None),
            agent_template(LaunchHarness::Goose, None),
        ];
        let mut draft = goose_on_approve(&fixture);
        let applied = fixture.apply(&mut draft, &there_and_back).unwrap();
        assert!(
            applied.escalation.is_some(),
            "the premise: the switches escalate"
        );

        let permission = template(
            "permission",
            TemplateFields {
                permissions: Some(Some(last)),
                ..TemplateFields::default()
            },
        );
        let [codex, goose] = there_and_back;
        let mut draft = goose_on_approve(&fixture);
        let applied = fixture
            .apply(&mut draft, &[codex, goose, permission.clone()])
            .unwrap();
        assert_eq!(draft.agent.permissions, Some(last));
        assert!(applied.switched_agent);
        assert_eq!(applied.escalation, None, "{last:?} was chosen directly");
        assert_eq!(
            applied.notice,
            Some(None),
            "the last template's mode is deliberate"
        );
        let mut draft = goose_on_approve(&fixture);
        let applied = fixture
            .apply(&mut draft, &[permission_reset(), permission])
            .unwrap();
        assert_eq!(draft.agent.permissions, Some(last));
        assert_eq!(applied.escalation, None);
        assert_eq!(applied.notice, Some(None));
    }
}

/// Coming back to an agent is no warning by itself, and neither is an explicitly named mode
/// (R-5RZZ4). Specified: Codex, Claude and Codex again, Guarded throughout, raises nothing;
/// a template that only sets YOLO on Goose raises nothing either.
#[test]
fn unchanged_permissions_and_explicit_modes_raise_no_banner() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    assert_eq!(
        draft.agent.permissions,
        Some(LaunchPermission::Guarded),
        "the premise: a banner could be raised"
    );
    let there_and_back = [
        agent_template(LaunchHarness::Claude, None),
        agent_template(LaunchHarness::Codex, None),
    ];
    let applied = fixture.apply(&mut draft, &there_and_back).unwrap();
    assert!(applied.switched_agent);
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(applied.escalation, None);

    let mut draft = goose_on_approve(&fixture);
    let yolo = template(
        "yolo",
        TemplateFields {
            permissions: Some(Some(LaunchPermission::Yolo)),
            ..TemplateFields::default()
        },
    );
    let applied = fixture.apply(&mut draft, &[yolo]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert_eq!(applied.escalation, None);
}

// ---------------------------------------------------------------------------------------------------------------------
// Net changes to Agent choices
// ---------------------------------------------------------------------------------------------------------------------

/// An explicit final choice wins over a default reached during replay. A notice claiming
/// Goose switched to YOLO would contradict the Approve control beside it.
#[test]
fn a_template_naming_approve_never_reports_the_intermediate_yolo() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    let goose = agent_template(LaunchHarness::Goose, Some(LaunchPermission::Approve));
    let applied = fixture.apply(&mut draft, &[goose]).unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Approve));
    assert_eq!(applied.escalation, None);
    assert_eq!(applied.notice, Some(None));
}

/// A switch can keep a template's requested mode, including an earlier reset to
/// default. The form shows what was asked for and shouldn't report a loss.
#[test]
fn a_later_switch_can_keep_a_templates_permission_choice() {
    let fixture = Fixture::new();
    let mut guarded = permission_reset();
    guarded.fields.permissions = Some(Some(LaunchPermission::Guarded));
    for (first, last, expected) in [
        (
            permission_reset(),
            LaunchHarness::Claude,
            LaunchPermission::Guarded,
        ),
        (guarded, LaunchHarness::Claude, LaunchPermission::Guarded),
        (
            agent_template(LaunchHarness::Goose, Some(LaunchPermission::Approve)),
            LaunchHarness::Omp,
            LaunchPermission::Approve,
        ),
    ] {
        let mut draft = new_draft();
        draft.choose_harness(LaunchHarness::Codex, None, None);
        draft.choose_permissions(Some(LaunchPermission::Yolo));
        assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
        let applied = fixture
            .apply(&mut draft, &[first, agent_template(last, None)])
            .unwrap();
        assert_eq!(draft.agent.permissions, Some(expected));
        assert_eq!(applied.escalation, None);
        assert_eq!(applied.notice, Some(None));
    }
}

/// A reset does not choose the mode a later switch supplies. The red banner
/// still covers the net escalation even when the notice has nothing to say.
#[test]
fn an_earlier_reset_does_not_hide_a_later_escalation() {
    let fixture = Fixture::new();
    let mut draft = goose_on_approve(&fixture);
    let applied = fixture
        .apply(
            &mut draft,
            &[
                permission_reset(),
                agent_template(LaunchHarness::Codex, None),
            ],
        )
        .unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(
        applied.escalation.unwrap().message(),
        "Permissions changed: Approve → Guarded - Codex doesn't support Approve."
    );
    assert_eq!(applied.notice, Some(None));
}

/// A same-tier fallback raises no banner. The notice alone explains why an
/// unavailable Smart approve became Guarded, even if a template repeated it.
#[test]
fn an_unavailable_mode_is_reported_without_an_escalation() {
    let fixture = Fixture::new();
    for repeat in [false, true] {
        let mut draft = goose_on_approve(&fixture);
        draft.choose_permissions(Some(LaunchPermission::SmartApprove));
        assert_eq!(
            draft.agent.permissions,
            Some(LaunchPermission::SmartApprove)
        );
        let mut batch = Vec::new();
        if repeat {
            batch.push(agent_template(
                LaunchHarness::Goose,
                Some(LaunchPermission::SmartApprove),
            ));
        }
        batch.push(agent_template(LaunchHarness::Codex, None));
        let applied = fixture.apply(&mut draft, &batch).unwrap();
        assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
        assert_eq!(applied.escalation, None);
        assert_eq!(
            applied.notice.flatten().as_deref(),
            Some(
                "Permissions switched to Guarded (this agent's default) because the previous mode isn't available."
            )
        );
    }
}

/// Losing a typed model on the Codex to Claude switch (R-TZYXB) tells us nothing about whether Claude accepts that spelling.
#[test]
fn a_typed_model_lost_on_a_switch_is_not_reported_as_unsupported() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
    draft.choose_custom_model("private-model", Some(&fixture.catalog));
    assert_eq!(draft.agent.model.as_deref(), Some("private-model"));
    assert_eq!(draft.agent.model_owner, Some(LaunchHarness::Codex));
    let applied = fixture
        .apply(&mut draft, &[agent_template(LaunchHarness::Claude, None)])
        .unwrap();
    assert_eq!(draft.agent.model, None);
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some("Cleared model when the agent changed.")
    );
}

/// A mode the new agent offers can still be lost. Custom flags belong to
/// one agent and choosing Goose's own default doesn't pin it on Codex.
#[test]
fn a_switch_reports_a_lost_permission_even_if_the_new_agent_offers_it() {
    let fixture = Fixture::new();
    for (from, permission, to, expected) in [
        (
            LaunchHarness::Codex,
            LaunchPermission::Custom,
            LaunchHarness::Claude,
            "Permissions switched to Guarded because Custom flags didn't carry over when the agent changed.",
        ),
        (
            LaunchHarness::Goose,
            LaunchPermission::Yolo,
            LaunchHarness::Codex,
            "Permissions switched to Guarded because YOLO didn't carry over when the agent changed.",
        ),
    ] {
        let mut draft = new_draft();
        draft.choose_harness(from, None, None);
        draft.choose_permissions(Some(permission));
        if permission == LaunchPermission::Custom {
            draft.edit_permission_flags("--some-flag".into());
        }
        assert_eq!(draft.agent.permissions, Some(permission));
        assert!(draft.agent.permissions_chosen);
        assert!(to.offers_permission(permission));
        let applied = fixture
            .apply(&mut draft, &[agent_template(to, None)])
            .unwrap();
        assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
        assert!(draft.agent.permission_flags.is_empty());
        assert_eq!(applied.escalation, None);
        assert_eq!(applied.notice.flatten().as_deref(), Some(expected));
    }
}

/// A fallback can outlive the deliberate choice that led to it. The next
/// template shouldn't report that automatic YOLO as a choice the user lost.
#[test]
fn a_switch_silently_drops_a_previous_fallback() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft.choose_harness(LaunchHarness::Goose, None, None);
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(draft.agent.permissions_explicit);
    assert!(!draft.agent.permissions_chosen);
    let applied = fixture
        .apply(&mut draft, &[agent_template(LaunchHarness::Codex, None)])
        .unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(applied.escalation, None);
    assert_eq!(applied.notice, Some(None));
}

/// A model and effort Codex supports can disappear on the way back to Codex.
/// Attribute the loss to the earlier template without calling Bash an agent.
#[test]
fn a_round_trip_reports_lost_choices_for_the_final_agent() {
    let fixture = Fixture::new();
    for via in [LaunchHarness::Claude, LaunchHarness::Bash] {
        let mut draft = new_draft();
        draft.choose_catalog_model(
            LaunchHarness::Codex,
            "gpt-6-luna",
            Some(&fixture.catalog),
            None,
        );
        draft.choose_effort(Some(LaunchEffort::Low));
        assert_eq!(draft.agent.model.as_deref(), Some("gpt-6-luna"));
        assert_eq!(draft.agent.effort, Some(LaunchEffort::Low));
        let applied = fixture
            .apply(
                &mut draft,
                &[
                    agent_template(via, None),
                    agent_template(LaunchHarness::Codex, None),
                ],
            )
            .unwrap();
        assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
        assert_eq!((draft.agent.model, draft.agent.effort), (None, None));
        assert_eq!(
            applied.notice.flatten().as_deref(),
            Some("Cleared model and effort because an earlier template changed your settings.")
        );
    }
}

/// Goose's default doesn't follow the user back to Codex. Codex does offer YOLO,
/// so a notice claiming it doesn't would give the wrong remedy.
#[test]
fn a_round_trip_explains_the_loss_of_an_explicit_permission() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Yolo));
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    let applied = fixture
        .apply(
            &mut draft,
            &[
                agent_template(LaunchHarness::Goose, None),
                agent_template(LaunchHarness::Codex, None),
            ],
        )
        .unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(
        applied.notice.flatten().as_deref(),
        Some(
            "Permissions switched to Guarded (this agent's default) because an earlier template changed your settings."
        )
    );
}

/// Even when the round trip drops a remembered YOLO, the user didn't choose it
/// for this draft. There should be no notice claiming their permission was lost.
#[test]
fn a_round_trip_silently_drops_a_passive_permission() {
    let fixture = Fixture::new();
    let mut draft = LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Yolo));
    draft.choose_harness(LaunchHarness::Codex, None, None);
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(!draft.agent.permissions_explicit);
    let applied = fixture
        .apply(
            &mut draft,
            &[
                agent_template(LaunchHarness::Goose, None),
                agent_template(LaunchHarness::Codex, None),
            ],
        )
        .unwrap();
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Guarded));
    assert_eq!(applied.notice, Some(None));
}

/// The model step used to overwrite the agent switch's notice. Keep the loss of Low
/// unless the template itself asked for the default effort.
#[test]
fn a_templates_model_does_not_hide_the_effort_its_agent_cleared() {
    let fixture = Fixture::new();
    for clear in [false, true] {
        let mut draft = new_draft();
        draft.choose_harness(LaunchHarness::Codex, Some(&fixture.catalog), None);
        draft.choose_effort(Some(LaunchEffort::Low));
        assert_eq!(draft.agent.effort, Some(LaunchEffort::Low));
        let mut claude = agent_template(LaunchHarness::Claude, None);
        claude.fields.model = Some(Some("claude-fable-5-2".into()));
        claude.fields.effort = clear.then_some(None);
        let applied = fixture.apply(&mut draft, &[claude]).unwrap();
        assert_eq!(draft.agent.model.as_deref(), Some("claude-fable-5-2"));
        assert_eq!(draft.agent.effort, None);
        assert_eq!(
            applied.notice.unwrap().as_deref(),
            (!clear).then_some("Cleared effort when the agent changed.")
        );
    }
}

/// When another model still offers Low, the new model alone explains the loss.
/// A later return to the original model changes that explanation. So does a
/// switch to another agent that offers Low, where blaming the switch would be false.
#[test]
fn an_effort_lost_on_a_model_change_is_explained_for_the_final_model() {
    let mut fixture = Fixture::new();
    let claude = fixture
        .catalog
        .iter_mut()
        .find(|model| model.offered_by(LaunchHarness::Claude))
        .unwrap();
    claude.efforts.push(LaunchEffort::Low);
    fixture.catalog.push(LaunchCatalogModel {
        id: "high-only".into(),
        family: "other".into(),
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: vec![LaunchEffort::High],
    });
    let model = |id: &str| {
        template(
            id,
            TemplateFields {
                model: Some(Some(id.into())),
                ..TemplateFields::default()
            },
        )
    };
    // A direct switch would preserve Low. Only the intervening model can cost us the effort.
    let mut direct = new_draft();
    direct.choose_catalog_model(
        LaunchHarness::Codex,
        "gpt-6-luna",
        Some(&fixture.catalog),
        None,
    );
    direct.choose_effort(Some(LaunchEffort::Low));
    direct.choose_harness(LaunchHarness::Claude, Some(&fixture.catalog), None);
    assert_eq!(direct.agent.effort, Some(LaunchEffort::Low));
    for (batch, expected) in [
        (
            vec![model("high-only")],
            "Cleared effort because that model doesn't support it.",
        ),
        (
            vec![model("high-only"), model("gpt-6-luna")],
            "Cleared effort because an earlier template changed your settings.",
        ),
        (
            vec![
                model("high-only"),
                agent_template(LaunchHarness::Claude, None),
            ],
            "Cleared model when the agent changed. Cleared effort because an earlier template changed your settings.",
        ),
    ] {
        let mut draft = new_draft();
        draft.choose_catalog_model(
            LaunchHarness::Codex,
            "gpt-6-luna",
            Some(&fixture.catalog),
            None,
        );
        draft.choose_effort(Some(LaunchEffort::Low));
        assert_eq!(draft.agent.effort, Some(LaunchEffort::Low));
        let applied = fixture.apply(&mut draft, &batch).unwrap();
        assert_eq!(draft.agent.effort, None);
        assert_eq!(applied.notice.flatten().as_deref(), Some(expected));
    }
}

/// The view treats Some(None) as an instruction to erase the old notice. An edit
/// outside the Agent controls must leave that notice alone, even on a tab change.
#[test]
fn unrelated_templates_leave_an_existing_notice_alone() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    for fields in [
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/other".into())),
            ..Default::default()
        },
        TemplateFields {
            name: Some("name".into()),
            ..Default::default()
        },
        TemplateFields {
            wrapper_prefix: Some(None),
            ..Default::default()
        },
        TemplateFields {
            prompt: Some("prompt".into()),
            ..Default::default()
        },
        TemplateFields {
            kind: Some(LauncherKind::Command),
            agent: Some(LaunchHarness::Claude),
            ..Default::default()
        },
    ] {
        let applied = fixture
            .apply(&mut draft, &[template("edit", fields)])
            .unwrap();
        assert_eq!(applied.notice, None);
    }
    assert_eq!(draft.tab, Tab::Command);
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
}

// ---------------------------------------------------------------------------------------------------------------------
// Environment placements
// ---------------------------------------------------------------------------------------------------------------------

/// The target a container template of `recipe` on host `host` stores.
fn container(recipe: &str, host: i64) -> LaunchTarget {
    LaunchTarget::Environment {
        recipe: recipe.into(),
        place: Place::PodmanHost(host),
    }
}

/// A template named `name` that places sessions at `target` and sets nothing else.
fn placed(name: &str, target: LaunchTarget) -> LaunchTemplate {
    template(
        name,
        TemplateFields {
            target: Some(target),
            ..TemplateFields::default()
        },
    )
}

/// R-RHA5A: templates "carry the recipe and place together", and applying one is the same as choosing it by
/// hand, so a container template must land as New container does: the target set, the folder at the environment's home
/// whatever folder the draft had, and the Host row's host kept underneath for when the user leaves the environment. The
/// snapshot, which the fold and Save as template read, then reports the target and not that host, which the launch
/// never uses. A container host whose Podman check has no result still counts as a known place: whether it can take a
/// container now is the launcher's refusal, not the template's. Specified: a fresh New on host 1 in `/home/1`, given a
/// template of `web` on host 2, whose check has no result, holds that target, `~` as its folder, and still host 1, and
/// its snapshot names the target and no host.
#[test]
fn a_container_template_enters_a_new_container_at_its_home() {
    let mut fixture = Fixture::new();
    fixture.hosts[1].container_check = None;
    let mut draft = LaunchDraft::new(Some(1), "/home/1".into(), None);
    fixture
        .apply(&mut draft, &[placed("web-box", container("web", 2))])
        .unwrap();
    assert_eq!(draft.target, Some(container("web", 2)));
    assert_eq!(draft.folder.value(), "~", "the environment's home");
    assert_eq!(
        draft.host,
        Some(1),
        "the Host row's host is kept underneath"
    );
    let state = snapshot(&draft, &fixture.hosts);
    assert_eq!(
        (state.host, state.target),
        (None, Some(container("web", 2)))
    );
}

/// A press of the Runs on segment already chosen keeps the recipe and place, so a template for that segment must change
/// its recipe and host as choosing them in their own fields does, or it would leave the old ones; and like those fields
/// it must change nothing else. Specified: a draft already in a container of `web` on host 1, with a typed name, given a
/// template of `api` on host 2, differs from before in its target alone.
#[test]
fn a_template_for_the_chosen_segment_changes_only_its_recipe_and_host() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    fixture
        .apply(&mut draft, &[placed("web-box", container("web", 1))])
        .unwrap();
    draft.edit_name("review".into());
    let before = draft.clone();
    assert_eq!(
        before.target,
        Some(container("web", 1)),
        "the premise: in a container"
    );
    fixture
        .apply(&mut draft, &[placed("api-box", container("api", 2))])
        .unwrap();
    let expected = LaunchDraft {
        target: Some(container("api", 2)),
        ..before
    };
    assert_eq!(draft, expected);
}

/// Templates saved before targets existed store a recipe alone, and the proto reads it as that recipe on the Tensorlake
/// account; such a template must keep launching where it always did. Specified: a template with only `recipe: web`
/// leaves the draft in a new sandbox of `web`.
#[test]
fn a_legacy_recipe_template_becomes_a_sandbox_target() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let legacy = template(
        "legacy",
        TemplateFields {
            recipe: Some("web".into()),
            ..TemplateFields::default()
        },
    );
    fixture.apply(&mut draft, &[legacy]).unwrap();
    assert_eq!(
        draft.target,
        Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::TensorlakeAccount,
        })
    );
}

/// R-RHA5A: "a missing recipe or removed place host makes that placement inapplicable", and a template that does not
/// apply changes nothing; a placement on a host that is gone, or that is an environment's own, must not launch
/// somewhere else either. Specified: a target naming the unknown recipe `gone`, one on host 7 (no such host) and one on
/// host 2 once it is a container's own host are each refused, naming the recipe or the place, with the draft as before.
#[test]
fn a_missing_recipe_or_removed_place_host_is_refused_with_nothing_applied() {
    let mut fixture = Fixture::new();
    // An environment's own host can hold no containers, whatever else its row says.
    fixture.hosts[1].kind = "podman".into();
    let mut draft = new_draft();
    let before = draft.clone();
    for (target, words) in [
        (container("gone", 1), "Recipe \"gone\" is unavailable."),
        (container("web", 7), "The container host is unavailable."),
        (container("web", 2), "Choose a container host in Templates."),
    ] {
        let refusal = fixture
            .apply(&mut draft, &[placed("box", target)])
            .unwrap_err();
        assert!(refusal.contains(words), "{refusal}");
        assert_eq!(draft, before, "nothing applied");
    }
}

/// Placement is one choice: an installed host or a new environment (R-43XN2: a template carries its recipe and place
/// "separately from an installed-host identity, never both"). A later template's host must therefore take the launch
/// out of the environment, as picking a host by hand does, or it would launch into the environment the user stacked a
/// host over. Specified: a batch of a container template and then a template of host 2 leaves no target and host 2
/// chosen.
#[test]
fn a_template_host_leaves_the_environment() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    let host_two = template(
        "host-two",
        TemplateFields {
            host: Some("install-two".into()),
            ..TemplateFields::default()
        },
    );
    fixture
        .apply(
            &mut draft,
            &[placed("web-box", container("web", 1)), host_two],
        )
        .unwrap();
    assert_eq!(draft.target, None);
    assert_eq!(draft.host, Some(2));
}

/// Restart with keeps the session where it runs (R-2YBBH), so a template that would move it into a new
/// environment must be refused rather than ignored, and, as the old app did, under the host it holds. Specified: a
/// container template in Restart with is refused naming the host as kept fixed, and the draft is as before.
#[test]
fn restart_with_refuses_a_placement() {
    let fixture = Fixture::new();
    let mut draft = restart_draft();
    let before = draft.clone();
    let refusal = fixture
        .apply(&mut draft, &[placed("web-box", container("web", 1))])
        .unwrap_err();
    assert!(
        refusal.contains("Host: This session's host cannot change."),
        "{refusal}"
    );
    assert_eq!(draft, before, "nothing applied");
}

/// R-43XN2: missing recipes are "inapplicable, and so is a recipe with a non-home Folder", and a new environment's
/// folder is fixed to its home, so a template's other folder cannot apply there; applied in part (the replay's folder
/// edit is ignored under a target), the template would break the all-or-nothing rule. Specified: a draft already in a
/// container of `web` can switch to an existing host before applying folder `/x`. When one or two templates
/// supply both choices, the remedy has to point to Templates. Each refusal leaves the draft as before.
#[test]
fn a_template_folder_is_refused_in_a_new_environment() {
    let fixture = Fixture::new();
    let folder = template(
        "folder",
        TemplateFields {
            destination: Some(TemplateDestination::Folder("/x".into())),
            ..TemplateFields::default()
        },
    );
    let mut draft = new_draft();
    fixture
        .apply(&mut draft, &[placed("web-box", container("web", 1))])
        .unwrap();
    let before = draft.clone();
    assert_eq!(
        before.target,
        Some(container("web", 1)),
        "the premise: in a container"
    );
    let refusal = fixture
        .apply(&mut draft, std::slice::from_ref(&folder))
        .unwrap_err();
    assert!(
        refusal.contains("Folder:") && refusal.contains("choose an existing host"),
        "{refusal}"
    );
    assert_eq!(draft, before, "nothing applied");

    let mut draft = new_draft();
    let before = draft.clone();
    let mut combined = folder.clone();
    combined.fields.recipe = Some("web".into());
    for batch in [
        vec![combined],
        vec![placed("web-box", container("web", 1)), folder],
    ] {
        let refusal = fixture.apply(&mut draft, &batch).unwrap_err();
        assert!(
            refusal.contains("Folder:")
                && refusal.contains("in Templates.")
                && !refusal.contains("existing host"),
            "{refusal}"
        );
        assert_eq!(draft, before, "nothing applied");
    }
}

/// A template of a new container of `web` that also starts in its home folder.
fn container_at_home() -> LaunchTemplate {
    template(
        "web-home",
        TemplateFields {
            target: Some(container("web", 1)),
            destination: Some(TemplateDestination::Folder("~".into())),
            ..TemplateFields::default()
        },
    )
}

/// A template whose destination is the repository `example/project`.
fn repository_template() -> LaunchTemplate {
    template(
        "repo",
        TemplateFields {
            destination: Some(TemplateDestination::Github("example/project".into())),
            ..TemplateFields::default()
        },
    )
}

/// A template that puts sessions in the home folder of a new environment replaces a repository chosen before it,
/// as pressing Folder in the form does (R-GGHZ4, R-VBXRE). The folder is fixed
/// there, so its text cannot show the change; a repository left chosen would be cloned at Launch instead, in a quick
/// sequence without the user ever seeing the form. Specified: with the repository chosen by hand, and with it chosen by
/// an earlier template of the same batch, the draft ends in the container on Folder, with no checkout and folder `~`.
#[test]
fn a_new_environments_home_folder_replaces_a_chosen_repository() {
    let fixture = Fixture::new();
    let mut by_hand = new_draft();
    by_hand.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
    assert!(
        by_hand.checkout.is_some(),
        "the premise: a chosen repository"
    );
    fixture.apply(&mut by_hand, &[container_at_home()]).unwrap();

    let mut in_one_batch = new_draft();
    fixture
        .apply(
            &mut in_one_batch,
            &[repository_template(), container_at_home()],
        )
        .unwrap();

    for (what, draft) in [("by hand", by_hand), ("in one batch", in_one_batch)] {
        assert_eq!(draft.target, Some(container("web", 1)), "{what}");
        assert_eq!(draft.checkout, None, "{what}");
        assert_eq!(draft.folder.value(), "~", "{what}");
    }
}

/// The other half of the test above: a template that names only the environment says nothing about the destination, so
/// a chosen repository stays and the environment launches as a checkout of it. Clearing it would drop a choice no
/// template overlapped (R-GGHZ4).
#[test]
fn an_environment_alone_keeps_a_chosen_repository() {
    let fixture = Fixture::new();
    let mut draft = new_draft();
    fixture
        .apply(
            &mut draft,
            &[
                repository_template(),
                placed("web-box", container("web", 1)),
            ],
        )
        .unwrap();
    assert_eq!(draft.target, Some(container("web", 1)));
    let repo = draft.checkout.and_then(|checkout| checkout.repo);
    assert_eq!(
        repo,
        Some(farhelm_proto::parse_github_repo("example/project").unwrap())
    );
}
