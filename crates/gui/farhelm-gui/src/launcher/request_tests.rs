//! Tests of a draft's launch check and request bodies, without a window.
//!
//! For refusals inherited from the old app, see `LaunchPrerequisites::refusal` and the submit-time checks in
//! `create_form.rs` at reference commit `24bc0580`. The body oracle is its `create_body` and `restart_request_body`
//! (`api.rs`), less the retry keys the GUI no longer sends.

use farhelm_proto::launcher::LaunchCatalogModel;
use farhelm_proto::ui_channel::{HostStateView, HostView};
use farhelm_proto::{
    CommandLaunch, ContainerConfig, ContainerEngine, DeleteGuard, LaunchEffort, LaunchHarness,
    LaunchPermission, LaunchSelection, RETIRED_CONTAINER_REASON, RestartOffer, SessionInfo,
    SessionLaunch,
};

use super::draft::{LaunchDraft, Mode, Tab};
use super::request::{Account, Preview, Recipes, Target};

/// The recipe catalog these tests check against: none read yet, which only a new environment's launch looks at.
static NO_CATALOG: Recipes = Recipes::Loading;

/// The Tensorlake account these tests check against: still being read, which only a new sandbox's launch looks at.
static NO_ACCOUNT: Account = Account::Reading;

/// Host 1 connected with connection 4, as the helm's pinned host list serves it; host 2 the same row never
/// connected (connection 0) and not connected now.
fn hosts() -> Vec<HostView> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../farhelm-helm/http-contract/host-list.json"
    ))
    .unwrap();
    let connected: HostView = serde_json::from_value(fixture["hosts"][0].clone()).unwrap();
    let mut never = connected.clone();
    never.id = 2;
    never.incarnation = 0;
    never.state = serde_json::from_value(serde_json::json!({
        "phase": "unreachable-reprobing", "cause": "transport-failure", "last_error": "down"
    }))
    .unwrap();
    // The premise every test here relies on: the fixture's first host is connected on connection 4.
    assert!(matches!(connected.state, HostStateView::Connected { .. }));
    assert_eq!((connected.id, connected.incarnation), (1, 4));
    vec![connected, never]
}

fn catalog() -> Vec<LaunchCatalogModel> {
    vec![LaunchCatalogModel {
        id: "gpt-6-luna".into(),
        family: "luna".into(),
        latest: true,
        harness: LaunchHarness::Codex,
        efforts: vec![LaunchEffort::Low],
    }]
}

fn target<'a>(hosts: &'a [HostView], catalog: Option<&'a [LaunchCatalogModel]>) -> Target<'a> {
    Target {
        hosts,
        catalog,
        preview: Preview::Waiting,
        recipes: &NO_CATALOG,
        account: &NO_ACCOUNT,
    }
}

fn draft() -> LaunchDraft {
    LaunchDraft::new(Some(1), "~/src".into(), None)
}

fn session(launch: SessionLaunch, offer: RestartOffer) -> SessionInfo {
    let mut info = super::draft_tests::session(launch);
    info.restart_offer = offer;
    info
}

fn agent_launch(selection: LaunchSelection) -> SessionLaunch {
    super::draft_tests::agent_launch(selection, true)
}

fn codex() -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness: LaunchHarness::Codex,
        model: None,
        effort: None,
        permissions: Some(LaunchPermission::Guarded),
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Why Launch is refused
// ---------------------------------------------------------------------------------------------------------------------

/// The reasons come one at a time, in the old app's order: a connected host first, then the tab's own fields (R-ZVB57:
/// "an incomplete attempt says why beside Launch"). A host the store lists but is not connected refuses as one that is
/// gone.
#[test]
fn refusals_name_the_first_thing_to_fix() {
    let hosts = hosts();
    let mut draft = draft();
    draft.host = Some(2);
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Choose a connected host before launching")
    );
    draft.host = Some(1);
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Choose an agent or shell before launching")
    );
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Custom));
    draft.edit_permission_flags("'unclosed".into());
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Enter valid custom permission flags before launching")
    );
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft.edit_wrapper("'unclosed".into());
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Correct the wrapper prefix before launching")
    );
    draft.edit_wrapper(String::new());
    assert_eq!(draft.refusal(target(&hosts, None), None), None);
}

/// A path the host cannot accept needs a remedy before any create can go out. Keep the path literal, even a
/// leading space before a slash. The host still decides whether an absolute or home-relative folder exists.
#[test]
fn invalid_folders_refuse_launch_before_create() {
    let hosts = hosts();
    let target = target(&hosts, None);
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Claude, None, None);
    assert!(draft.create_body(target).is_some(), "otherwise ready");
    for (folder, reason) in [
        ("", "Choose a folder"),
        (
            " /src",
            "Start the folder with / or ~/, for example ~/projects/app",
        ),
        (
            "~other/src",
            "~user isn't supported. Use ~, or start the folder with / or ~/",
        ),
    ] {
        draft.edit_folder(folder.into());
        assert_eq!(draft.refusal(target, None).as_deref(), Some(reason));
        assert!(draft.create_body(target).is_none(), "{folder:?}");
    }
    for folder in ["~", "~/src", "/src "] {
        draft.edit_folder(folder.into());
        assert_eq!(draft.create_body(target).unwrap().cwd, folder);
    }
}

/// New usually waits on `~`, which passes the syntax check anyway. Use an empty placeholder to prove the
/// check waits for the actual choice. An edit counts immediately unless put aside for a managed checkout.
#[test]
fn folder_validation_follows_the_active_destination() {
    use super::draft::{DestinationKind, FolderDefault};

    let mut draft = LaunchDraft::new(Some(1), String::new(), None);
    draft.folder_default = FolderDefault::Pending;
    assert!(draft.folder_default_waiting());
    assert_eq!(draft.folder_path_issue(), None);
    draft.edit_folder("app".into());
    assert!(draft.folder_path_issue().is_some());
    draft.choose_destination(DestinationKind::Checkout);
    assert_eq!(draft.folder.value(), "app");
    assert_eq!(draft.folder_path_issue(), None);
    draft.choose_destination(DestinationKind::Folder);
    assert!(draft.folder_path_issue().is_some());
}

/// A valid folder launch can start preparing on a resumable environment. A create still needs a fresh connection,
/// so the same draft cannot build its create request while the host remains paused or stopped.
#[test]
fn a_resumable_environment_allows_the_press_before_it_can_create() {
    let mut hosts = hosts();
    let mut draft = draft();
    draft.host = Some(2);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    for kind in ["tensorlake", "podman"] {
        hosts[1].kind = kind.into();
        for state in [
            HostStateView::Suspended {
                observed_at: 1,
                suspended_by_farhelm_at: Some(1),
                suspend_cause: farhelm_proto::SuspendCause::User,
                resume_failed: None,
            },
            HostStateView::Stopped { start_failed: None },
        ] {
            hosts[1].state = state;
            assert_eq!(draft.refusal(target(&hosts, None), None), None, "{kind}");
            assert!(draft.create_body(target(&hosts, None)).is_none());
        }
    }
}

/// R-6J06Y: a suspended sandbox whose setup never finished can be resumed in Hosts, but not by a launch. The Resume would
/// start charges, and the connection the launch then waits for could not come before setup is run again.
///
/// New, Clone and Replace with must all explain how to finish setup. Folder still distinguishes a host that
/// offers Resume from one that can't be reached.
#[test]
fn an_unfinished_sandbox_is_not_woken_by_a_launch() {
    let mut view = crate::hosts::tests::made_from(2, "gpubox", "rust-dev", false);
    view.state = HostStateView::Suspended {
        observed_at: 1,
        suspended_by_farhelm_at: None,
        suspend_cause: farhelm_proto::SuspendCause::Unknown,
        resume_failed: None,
    };
    view.identity = None;
    let mut draft = draft();
    draft.host = Some(2);
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    assert_eq!(
        draft.host_refusal(std::slice::from_ref(&view)),
        None,
        "the premise: the same sandbox is woken once its setup finished"
    );
    view.environment.as_mut().unwrap().setup_unfinished = true;
    let hosts = [view];
    assert!(draft.can_wake(&hosts[0]));
    for mode in [
        Mode::New,
        Mode::Clone {
            source: "s1".into(),
        },
        Mode::ReplaceWith {
            source: "s1".into(),
        },
    ] {
        draft.mode = mode;
        assert_eq!(
            draft.refusal(target(&hosts, None), None).as_deref(),
            Some(
                "This sandbox's setup hasn't finished. Open Hosts to resume it and run setup again."
            )
        );
    }
}

/// A stopped container normally starts on launch. If setup failed, the refusal must point to deletion
/// in Hosts (R-45WQF, R-ESEV3).
#[test]
fn an_unfinished_stopped_container_is_refused_with_the_delete_remedy() {
    let mut view = super::wake_tests::stopped_container(None);
    view.is_session_owned = true;
    let environment = view.environment.as_mut().unwrap();
    environment.target = super::environment_tests::container("rust-dev", 1);
    environment.setup_unfinished = true;
    let mut draft = draft();
    draft.host = Some(view.id);
    assert!(draft.can_wake(&view));
    assert_eq!(
        draft.refusal(target(&[view], None), None).as_deref(),
        Some(
            "This container's setup hasn't finished. Open Hosts to delete it, then start a new one."
        )
    );
}

/// A failed setup alone doesn't mean the sandbox is suspended. When it is unreachable, sending the user to
/// Resume would point to a control Hosts doesn't offer.
#[test]
fn an_unfinished_unreachable_sandbox_keeps_the_connection_refusal() {
    let mut view = crate::hosts::tests::made_from(2, "gpubox", "rust-dev", false);
    view.state = HostStateView::Unreachable {
        cause: "transport-failure".into(),
        last_error: "down".into(),
    };
    view.environment.as_mut().unwrap().setup_unfinished = true;
    let mut draft = draft();
    draft.host = Some(view.id);
    assert!(!draft.can_wake(&view));
    assert_eq!(
        draft.refusal(target(&[view], None), None).as_deref(),
        Some("Choose a connected host before launching")
    );
}

/// A folder that is still New's default for an installation the host row no longer names waits, as a pending default
/// does, even before the launcher decides it again while drawing; a folder the user took from that installation's
/// history is refused instead. Why: in the frame between the registry's push and the next draw, a press must not send
/// the old installation's last folder to the new one (R-EJQPF).
#[test]
fn a_folder_from_a_retargeted_installation_never_launches() {
    let hosts = hosts();
    let mut retargeted = hosts.clone();
    retargeted[0].identity = Some("replacement-install".into());
    let mut draft = draft();
    draft.choose_tab(Tab::Command);
    draft.edit_command("true".into());
    draft.choose_command_yolo(false);
    draft.folder_default = super::draft::FolderDefault::Pending;
    draft.settle_folder_default(
        Some("/srv/work".into()),
        super::draft::Install::of(&hosts[0]),
    );
    assert_eq!(
        draft.refusal(target(&hosts, None), None),
        None,
        "the premise"
    );
    assert_eq!(
        draft.refusal(target(&retargeted, None), None).as_deref(),
        Some(super::request::FOLDER_DEFAULT_WAITING)
    );
    let mut taken = draft.clone();
    taken.take_history_folder("/srv/work".into(), super::draft::Install::of(&hosts[0]));
    assert_eq!(
        taken.refusal(target(&retargeted, None), None).as_deref(),
        Some(super::draft::FOLDER_INSTALLATION_MOVED)
    );
}

/// The Command tab asks for a command and for the YOLO answer, which has no default (R-TFMRJ: "The user states whether
/// the command bypasses" safety checks); a placeholder the shared command rule refuses is refused here too,
/// capitalized. A command left on the Command tab does not refuse an agent launch.
#[test]
fn the_command_tab_needs_a_command_and_a_yolo_answer() {
    let hosts = hosts();
    let mut draft = draft();
    draft.choose_tab(Tab::Command);
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Enter an agent command before launching")
    );
    draft.edit_command("run '{cwd}'".into());
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("Choose whether this command runs in YOLO mode before launching")
    );
    draft.choose_command_yolo(false);
    let rule = draft
        .command_launch()
        .unwrap()
        .validate()
        .expect_err("a quoted placeholder breaks the shared rule");
    let shown = draft
        .refusal(target(&hosts, None), None)
        .expect("a quoted placeholder is refused");
    assert_eq!(shown.to_lowercase(), rule.to_lowercase());
    assert!(shown.starts_with(char::is_uppercase), "{shown}");

    draft.choose_harness(LaunchHarness::Codex, None, None);
    assert_eq!(draft.tab, Tab::Agent);
    assert_eq!(draft.refusal(target(&hosts, None), None), None);
}

/// A template can supply a provider OpenCode can't use. Launch must explain how to clear the model, including
/// when a saved draft also fails the catalog check. A spelling already in the draft is checked as stored.
#[test]
fn a_saved_model_gets_the_same_check_before_catalog_ownership() {
    use crate::templates::apply::{Context, Defaults, apply};
    use farhelm_proto::launcher::{LaunchTemplate, TemplateFields};

    let hosts = hosts();
    let catalog = [LaunchCatalogModel {
        id: "openai/gpt-6-luna".into(),
        family: "luna".into(),
        latest: true,
        harness: LaunchHarness::Pi,
        efforts: vec![],
    }];
    let mut draft = draft();
    let agent = LaunchHarness::OpenCode;
    let saved = "anthropic/claude-x";
    let template = LaunchTemplate {
        name: "work".into(),
        fields: TemplateFields {
            agent: Some(agent),
            model: Some(Some(saved.into())),
            ..TemplateFields::default()
        },
    };
    let context = Context {
        hosts: &hosts,
        catalog: Some(&catalog),
        defaults: Defaults::Direct,
        recipes: Ok(&[]),
    };
    apply(&mut draft, &[template], &context).unwrap();
    assert_eq!(draft.agent.model.as_deref(), Some(saved));
    let provider = agent.validate_builtin_model_id(saved).unwrap_err();
    assert!(provider.contains("Agent default"));
    assert_eq!(
        draft.refusal(target(&hosts, Some(&catalog)), None),
        Some(provider)
    );
    draft.choose_default_model();
    assert_eq!(draft.refusal(target(&hosts, Some(&catalog)), None), None);

    for id in ["openai/gpt-6-luna", " zen ", "{cwd}", ""] {
        draft.agent.model = Some(id.into());
        let reason = agent.validate_builtin_model_id(id).unwrap_err();
        assert_eq!(
            draft.refusal(target(&hosts, Some(&catalog)), None),
            Some(reason),
            "{id}"
        );
    }
}

/// A model the catalog says belongs to another agent cannot launch once the catalog has been read; without a catalog
/// read the same choice is not refused, because a slow read says nothing about whether it still fits.
#[test]
fn a_catalog_misfit_refuses_only_against_a_read_catalog() {
    let hosts = hosts();
    let catalog = catalog();
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Claude, None, None);
    draft.agent.model = Some("gpt-6-luna".into());
    assert_eq!(draft.refusal(target(&hosts, None), None), None);
    assert_eq!(
        draft
            .refusal(target(&hosts, Some(&catalog)), None)
            .as_deref(),
        Some("Claude doesn't offer gpt-6-luna. Switch to Codex to use it.")
    );
}

/// Older entries neither reserve a spelling nor count as current owners. A borrowed catalog
/// counts for using the model, but doesn't turn a sole owner into several.
#[test]
fn saved_model_ownership_counts_only_current_catalog_rows() {
    let hosts = hosts();
    let mut catalog = catalog();
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Claude, None, None);
    draft.agent.model = Some(catalog[0].id.clone());
    catalog[0].latest = false;
    assert_eq!(draft.refusal(target(&hosts, Some(&catalog)), None), None);
    catalog.push(LaunchCatalogModel {
        harness: LaunchHarness::Antigravity,
        latest: true,
        ..catalog[0].clone()
    });
    assert_eq!(
        draft
            .refusal(target(&hosts, Some(&catalog)), None)
            .as_deref(),
        Some("Claude doesn't offer gpt-6-luna. Switch to Antigravity to use it.")
    );
    catalog[0].latest = true;
    assert_eq!(
        draft
            .refusal(target(&hosts, Some(&catalog)), None)
            .as_deref(),
        Some("Claude doesn't offer gpt-6-luna. Switch to an agent that offers it.")
    );
    draft.agent.harness = Some(LaunchHarness::AntigravityAcp);
    assert_eq!(draft.refusal(target(&hosts, Some(&catalog)), None), None);
}

/// A known model can be stricter than its agent. Name the effort, but don't echo a model id
/// that may have come from the source host.
#[test]
fn saved_effort_refusal_distinguishes_a_selected_model() {
    let hosts = hosts();
    let mut catalog = catalog();
    catalog.push(LaunchCatalogModel {
        id: "another".into(),
        efforts: vec![LaunchEffort::High],
        ..catalog[0].clone()
    });
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_effort(Some(LaunchEffort::High));
    assert_eq!(draft.refusal(target(&hosts, Some(&catalog)), None), None);
    draft.agent.model = Some(catalog[0].id.clone());
    assert_eq!(draft.refusal(target(&hosts, None), None), None);
    assert_eq!(
        draft
            .refusal(target(&hosts, Some(&catalog)), None)
            .as_deref(),
        Some(
            "Codex doesn't offer High effort for this model. Choose another effort before launching."
        )
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Create and Replace with bodies
// ---------------------------------------------------------------------------------------------------------------------

/// An agent launch's create carries the host, the connection the launcher saw, the folder as typed, the choices with
/// an omitted permission resolved to the agent's default, and the prompt and conversation where the agent takes them;
/// a blank name is left out so the helm generates one.
#[test]
fn an_agent_create_body_carries_the_draft() {
    let hosts = hosts();
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Claude, None, Some(&["nice".to_owned()]));
    draft.choose_effort(Some(LaunchEffort::High));
    draft.edit_prompt("first\nmessage".into());
    draft.edit_conversation("0123".into());
    draft.edit_name("   ".into());
    let body = draft
        .create_body(target(&hosts, None))
        .expect("a complete draft");
    assert_eq!(body.host, Some(1));
    assert_eq!(body.expected_incarnation, Some(4));
    assert_eq!(body.cwd, "~/src");
    assert_eq!(body.title, None);
    assert!(body.command.is_none());
    let launch = body.launch.expect("an agent launch");
    assert_eq!(launch.harness, LaunchHarness::Claude);
    assert_eq!(launch.effort, Some(LaunchEffort::High.into()));
    assert_eq!(
        launch.permissions,
        Some(LaunchPermission::Guarded),
        "Claude's default, resolved"
    );
    assert_eq!(launch.wrapper_prefix, Some(vec!["nice".to_owned()]));
    assert_eq!(body.prompt.as_deref(), Some("first\nmessage"));
    assert_eq!(body.conversation.as_deref(), Some("0123"));
    assert!(!body.confirm_yolo);
}

/// Each agent type's create carries exactly the choices the launcher shows for it and nothing that agent cannot take: a
/// typed or catalog model, its effort and its permission as chosen, a model or effort carried from another agent
/// cleared on the switch, and an untouched model omitted so the agent's configured one is used; no flags, wrapper or
/// trust ride along. Why: the old app checked each agent's request body end to end (the `cursor-composer`,
/// `grok-composer`, `omp-composer` and `opencode` specs at the reference commit matched the whole launch, and
/// `model-defaults` its harness, model and permission), because a draft that shows one choice but sends another
/// launches an agent the user did not ask for. The helm turns these selections into argv; this pins only what the
/// launcher sends.
#[test]
fn each_agent_types_create_carries_only_what_it_takes() {
    use LaunchEffort::{High, Max};
    use LaunchHarness::{Codex, Goose, GrokBuild, Omp, OpenCode, Pi};
    use LaunchPermission::{Approve, Guarded, Yolo};
    let hosts = hosts();
    let catalog = vec![LaunchCatalogModel {
        id: "x-ai/grok-4.6".into(),
        family: "grok-4.6".into(),
        latest: true,
        harness: Omp,
        efforts: vec![Max],
    }];
    let sent = |case: &str, draft: &LaunchDraft| {
        draft
            .create_body(target(&hosts, Some(&catalog)))
            .and_then(|body| body.launch)
            .unwrap_or_else(|| panic!("{case}: an agent launch"))
    };
    // The whole launch the old specs matched: these four choices and nothing else.
    let launch = |harness, model: Option<&str>, effort, permissions| LaunchSelection {
        custom_agent: None,
        harness,
        model: model.map(str::to_owned),
        effort,
        permissions,
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    };

    // Each case: what it is, its edits from New (given the catalog), and the launch it sends.
    type Edits = fn(&mut LaunchDraft, &[LaunchCatalogModel]);
    let cases: [(&str, Edits, LaunchSelection); 4] = [
        (
            "A former Cursor model name typed literally on Codex",
            |draft, catalog| {
                draft.choose_harness(Codex, Some(catalog), None);
                draft.choose_permissions(Some(Yolo));
                draft.choose_custom_model("composer-2.5", Some(catalog));
            },
            launch(Codex, Some("composer-2.5"), None, Some(Yolo)),
        ),
        (
            "Grok Build 2.x after Codex's typed model and High",
            |draft, catalog| {
                draft.choose_harness(Codex, Some(catalog), None);
                draft.choose_custom_model("stale-custom-model", Some(catalog));
                draft.choose_effort(Some(High));
                draft.choose_harness(GrokBuild, Some(catalog), None);
                draft.choose_permissions(Some(Guarded));
            },
            launch(GrokBuild, None, None, Some(Guarded)),
        ),
        (
            "OMP with a catalog model, Max and Approve",
            |draft, catalog| {
                draft.choose_harness(Omp, Some(catalog), None);
                draft.choose_catalog_model(Omp, "x-ai/grok-4.6", Some(catalog), None);
                draft.choose_effort(Some(Max));
                draft.choose_permissions(Some(Approve));
            },
            launch(Omp, Some("x-ai/grok-4.6"), Some(Max.into()), Some(Approve)),
        ),
        (
            "OpenCode after Codex's High, with a typed model sent as written",
            |draft, catalog| {
                draft.choose_harness(Codex, Some(catalog), None);
                draft.choose_effort(Some(High));
                draft.choose_harness(OpenCode, Some(catalog), None);
                draft.choose_custom_model("custom'42;$literal", Some(catalog));
            },
            launch(OpenCode, Some("custom'42;$literal"), None, Some(Yolo)),
        ),
    ];
    for (case, edits, expected) in cases {
        let mut draft = draft();
        edits(&mut draft, &catalog);
        assert_eq!(sent(case, &draft), expected, "{case}");
    }

    // The `model-defaults` cases: an agent alone, its configured model omitted and its default permission sent.
    for (harness, permission) in [(OpenCode, Yolo), (Goose, Yolo), (Pi, Yolo), (Omp, Guarded)] {
        let mut draft = draft();
        draft.choose_harness(harness, Some(&catalog), None);
        let case = format!("{harness:?} alone");
        assert_eq!(
            sent(&case, &draft),
            launch(harness, None, None, Some(permission)),
            "{case}"
        );
    }
}

/// A launch that stored a workspace trust choice does not pass it on: a Clone of it creates without one, for each
/// agent type the old case tried (R-3WWNF: "the old remembered trust value is neither read nor written").
/// Why: the old `goose-pi-composer` spec checked that a trust value from before its removal never reached a create; a
/// Clone copies a stored launch verbatim, so it is one way such a value could come back.
#[test]
fn a_stored_trust_choice_is_never_sent_again() {
    let hosts = hosts();
    for (harness, permissions) in [
        (LaunchHarness::Pi, LaunchPermission::Yolo),
        (LaunchHarness::Codex, LaunchPermission::Guarded),
        (LaunchHarness::Claude, LaunchPermission::Guarded),
        (LaunchHarness::Muse, LaunchPermission::Guarded),
    ] {
        let stored = LaunchSelection {
            harness,
            permissions: Some(permissions),
            workspace_trust: Some(true),
            ..codex()
        };
        let source = session(agent_launch(stored), RestartOffer::Resume);
        let clone = LaunchDraft::clone_of(&source, Some(1));
        let launch = clone
            .create_body(target(&hosts, None))
            .and_then(|body| body.launch)
            .unwrap_or_else(|| panic!("{harness:?}: a Clone launches"));
        assert_eq!(
            (launch.harness, launch.workspace_trust),
            (harness, None),
            "{harness:?}"
        );
    }
}

/// The initial prompt goes only where it can be sent: Goose offers no box, so its draft's dormant prompt stays in the
/// draft and out of the request (R-0Z8G0: "Goose, Pi, shells and command launches offer no Initial prompt box").
#[test]
fn a_prompt_the_agent_cannot_take_stays_out_of_the_body() {
    let hosts = hosts();
    let mut draft = draft();
    draft.edit_prompt("hello".into());
    draft.choose_harness(LaunchHarness::Goose, None, None);
    let body = draft.create_body(target(&hosts, None)).unwrap();
    assert_eq!(body.prompt, None);
    assert_eq!(draft.prompt, "hello");
}

/// A retired agent is editable in Clone and Replace with. Keeping its Custom flags or wrapper on a new
/// agent would silently change what the user chose to run. The ordinary source and destination guards still apply.
#[test]
fn a_saved_cursor_agent_requires_a_new_choice_on_the_active_tab() {
    let hosts = hosts();
    let target = target(&hosts, None);
    let launch = super::draft_tests::agent_launch(
        LaunchSelection {
            harness: LaunchHarness::Cursor,
            model: Some("composer-2.5".into()),
            permissions: Some(LaunchPermission::Custom),
            permission_flags: Some(vec!["--old".into()]),
            wrapper_prefix: Some(vec!["old-wrapper".into()]),
            ..codex()
        },
        false,
    );
    let source = session(launch, RestartOffer::default());
    let mut clone = LaunchDraft::clone_of(&source, Some(1));
    let mut replace = LaunchDraft::replace_with("s1", &source, Some(1));
    for draft in [&clone, &replace] {
        assert_eq!(draft.agent.harness, Some(LaunchHarness::Cursor));
        assert_eq!(draft.agent.wrapper, "old-wrapper");
        assert_eq!(draft.agent.permission_flags, "--old");
        assert_eq!(draft.agent.model.as_deref(), Some("composer-2.5"));
        let reason = draft.refusal(target, None).unwrap();
        assert!(
            reason.contains("Cursor") && reason.contains("agent type"),
            "{reason}"
        );
    }
    assert!(clone.create_body(target).is_none());
    assert!(
        replace
            .replace_body(target, DeleteGuard::AgentEnded)
            .is_none()
    );
    clone.choose_tab(Tab::Command);
    clone.edit_command("cursor-agent".into());
    assert!(
        clone.create_body(target).is_none(),
        "a new command needs a YOLO answer"
    );
    clone.choose_command_yolo(false);
    let created = clone.create_body(target).unwrap();
    assert_eq!(created.command.unwrap().command, "cursor-agent");
    assert!(created.launch.is_none());
    assert_eq!(clone.agent.harness, Some(LaunchHarness::Cursor));

    replace.choose_harness(LaunchHarness::Codex, None, Some(&["new-wrapper".into()]));
    assert_eq!(replace.agent.permission_flags, "");
    let replaced = replace
        .replace_body(target, DeleteGuard::AgentEnded)
        .unwrap();
    assert!(replaced.only_if_agent_ended);
    let with = replaced.with.unwrap();
    assert_eq!(with.title.as_deref(), Some("source"));
    assert_eq!(with.cwd, "/src/project");
    assert_eq!(with.host, Some(1));
    let agent = with.launch.unwrap();
    assert_eq!(agent.harness, LaunchHarness::Codex);
    assert!(agent.model.is_none() && agent.permission_flags.is_none());
    assert_eq!(agent.wrapper_prefix, Some(vec!["new-wrapper".into()]));
}

/// A saved resume command and even a stale offer must never let Restart with change the launch type.
/// Clone and Replace with can change it explicitly, but Custom words and the wrapper belong to the old type.
#[test]
fn switching_to_grok_build_requires_an_explicit_choice() {
    let hosts = hosts();
    let target = target(&hosts, None);
    let stored = LaunchSelection {
        harness: LaunchHarness::Grok,
        permissions: Some(LaunchPermission::Custom),
        permission_flags: Some(vec!["--old".into()]),
        wrapper_prefix: Some(vec!["old-wrapper".into()]),
        ..codex()
    };
    let source = session(agent_launch(stored.clone()), RestartOffer::Resume);
    assert!(source.launch.has_resume());
    assert!(LaunchDraft::restart_with("s1", &source, Some(1)).is_none());
    let mut clone = LaunchDraft::clone_of(&source, Some(1));
    let mut replace = LaunchDraft::replace_with("s1", &source, Some(1));
    assert!(clone.create_body(target).is_none());
    assert!(
        replace
            .replace_body(target, DeleteGuard::AgentEnded)
            .is_none()
    );
    for draft in [&mut clone, &mut replace] {
        assert_eq!(draft.agent_selection().as_ref(), Some(&stored));
        let refusal = draft.refusal(target, None).unwrap();
        assert!(
            refusal.contains("Choose Grok Build 2.x instead.") && !refusal.contains("--agent"),
            "the app has no command line to type the option into: {refusal}"
        );
        draft.choose_harness(LaunchHarness::GrokBuild, None, None);
        assert_eq!(draft.agent.permission_flags, "");
        assert_eq!(draft.agent.wrapper, "");
    }
    let replacement = replace
        .replace_body(target, DeleteGuard::AgentEnded)
        .unwrap();
    assert!(replacement.only_if_agent_ended);
    for body in [
        clone.create_body(target).unwrap(),
        replacement.with.unwrap(),
    ] {
        let selection = body.launch.unwrap();
        assert_eq!(selection.harness, LaunchHarness::GrokBuild);
        assert_eq!(selection.permissions, Some(LaunchPermission::Guarded));
        assert_eq!(selection.permission_flags, None);
        assert_eq!(selection.wrapper_prefix, None);
    }
}

/// An authored command can still invoke the same program once its declaration is gone. Clearing it
/// leaves the text for the user to repair and keeps Resume dormant. A switch to Agent ignores both.
#[test]
fn a_retired_declaration_leaves_command_repairs_to_the_user() {
    check_command_repairs(LaunchHarness::Cursor, "cursor-agent");
    check_command_repairs(LaunchHarness::Grok, "grok");
}

/// Using the same executable a new installation might run guards against inferring the type from its name.
fn check_command_repairs(retired: LaunchHarness, program: &str) {
    let hosts = hosts();
    let target = target(&hosts, None);
    let saved = CommandLaunch {
        custom_agent: None,
        command: format!("{program}  {{farhelm_args}}"),
        yolo: false,
        agent: Some(retired),
        resume: Some("my-resume {conversation} {farhelm_args}".into()),
    };
    let source = session(SessionLaunch::Command(saved.clone()), RestartOffer::Resume);
    assert!(LaunchDraft::restart_with("s1", &source, Some(1)).is_none());
    let mut clone = LaunchDraft::clone_of(&source, Some(1));
    let mut replace = LaunchDraft::replace_with("s1", &source, Some(1));
    for draft in [&clone, &replace] {
        assert_eq!(draft.tab, Tab::Command);
        assert_eq!(draft.command_launch().as_ref(), Some(&saved));
        assert!(
            draft
                .refusal(target, None)
                .unwrap()
                .contains(retired.display_name())
        );
    }
    assert!(clone.create_body(target).is_none());
    assert!(
        replace
            .replace_body(target, DeleteGuard::AgentEnded)
            .is_none()
    );
    clone.choose_harness(LaunchHarness::Codex, None, None);
    assert_eq!(
        clone.create_body(target).unwrap().launch.unwrap().harness,
        LaunchHarness::Codex
    );
    assert_eq!(clone.command_launch().as_ref(), Some(&saved));

    replace.choose_command_agent(None);
    assert_eq!(replace.command.command, saved.command);
    assert_eq!(Some(&replace.command.resume), saved.resume.as_ref());
    assert!(
        replace
            .refusal(target, None)
            .unwrap()
            .contains("{farhelm_args}")
    );
    replace.edit_command(format!("{program}  --mine"));
    let with = replace
        .replace_body(target, DeleteGuard::AgentEnded)
        .unwrap()
        .with
        .unwrap();
    assert_eq!(
        with.command,
        Some(CommandLaunch {
            command: format!("{program}  --mine"),
            agent: None,
            resume: None,
            yolo: false,
            custom_agent: None,
        })
    );
}

/// A command launch's create sends the command as written with its YOLO answer and declared agent; the resume command
/// only while Resume is on, and no prompt or conversation. A name is sent byte for byte.
#[test]
fn a_command_create_body_sends_the_command_as_written() {
    let hosts = hosts();
    let mut draft = draft();
    draft.edit_prompt("not for commands".into());
    draft.choose_tab(Tab::Command);
    draft.edit_command("claude {farhelm_args}".into());
    draft.choose_command_yolo(true);
    draft.choose_command_agent(Some(LaunchHarness::Claude));
    draft.edit_command_resume("claude --resume {conversation} {farhelm_args}".into());
    draft.edit_name(" my session ".into());
    let body = draft.create_body(target(&hosts, None)).unwrap();
    assert_eq!(
        body.command,
        Some(CommandLaunch {
            custom_agent: None,
            command: "claude {farhelm_args}".into(),
            yolo: true,
            agent: Some(LaunchHarness::Claude),
            resume: None,
        })
    );
    assert_eq!(body.prompt, None);
    assert_eq!(body.title.as_deref(), Some(" my session "));
    draft.choose_command_resume(true);
    let resumed = draft.create_body(target(&hosts, None)).unwrap();
    assert_eq!(
        resumed
            .command
            .and_then(|command| command.resume)
            .as_deref(),
        Some("claude --resume {conversation} {farhelm_args}")
    );
}

/// Specified: with Claude and YOLO chosen on Agent, a Command create sends no agent launch, keeps `run  --fast`
/// byte for byte, and leaves the agent choices intact. Why: Command must submit its own draft without destroying the
/// choices waiting on Agent ("New's command tab keeps the agent draft dormant and preserves the raw invocation",
/// `e2e/tests/composer-word-search.spec.ts` at `24bc0580`, its create half).
#[test]
fn a_command_launch_leaves_the_agent_draft_dormant() {
    let hosts = hosts();
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Claude, None, None);
    draft.choose_permissions(Some(LaunchPermission::Yolo));
    draft.choose_tab(Tab::Command);
    draft.edit_command("run  --fast".into());
    draft.choose_command_yolo(false);
    let body = draft.create_body(target(&hosts, None)).unwrap();
    assert_eq!(body.launch, None);
    assert_eq!(body.command.unwrap().command, "run  --fast");
    assert_eq!(draft.agent.harness, Some(LaunchHarness::Claude));
    assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
}

/// Replace with sends this draft's create and the delete precondition matching what the launcher showed about the
/// source (R-2PHC8); an incomplete draft sends nothing. The body never says its settings were copied from the source:
/// the user reviewed them here, and that mark would make the helm forget the choice (R-0S4WZ).
#[test]
fn a_replace_with_body_carries_the_create_and_the_shown_guard() {
    let hosts = hosts();
    let source = session(agent_launch(codex()), RestartOffer::Resume);
    let draft = LaunchDraft::replace_with("s1", &source, Some(1));
    let body = draft
        .replace_body(target(&hosts, None), DeleteGuard::AgentEnded)
        .unwrap();
    assert!(body.only_if_agent_ended && !body.only_if_nothing_alive);
    assert!(!body.settings_from_source);
    let nothing_alive = draft
        .replace_body(target(&hosts, None), DeleteGuard::NothingAlive)
        .unwrap();
    assert!(nothing_alive.only_if_nothing_alive && !nothing_alive.only_if_agent_ended);
    assert_eq!(
        body.with
            .and_then(|with| with.launch)
            .map(|launch| launch.harness),
        Some(LaunchHarness::Codex)
    );
    let incomplete = LaunchDraft::new(Some(1), "~".into(), None);
    assert!(
        incomplete
            .replace_body(target(&hosts, None), DeleteGuard::NothingAlive)
            .is_none()
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// Restart with
// ---------------------------------------------------------------------------------------------------------------------

/// Restart with's main action stays inactive until a setting changes or a conversation is named, and its request is
/// the edited launch in the baseline's shape (R-RXD4A). Custom flags with spaces round-trip through
/// their editor, so an untouched Custom launch is not taken for an edit.
#[test]
fn restart_with_needs_an_edit_and_sends_it() {
    let hosts = hosts();
    let mut stored = codex();
    stored.permissions = Some(LaunchPermission::Custom);
    stored.permission_flags = Some(vec!["--sandbox".into(), "danger full".into()]);
    let launch = agent_launch(stored);
    let mut draft = LaunchDraft::restart_with(
        "s1",
        &session(launch.clone(), RestartOffer::Resume),
        Some(1),
    )
    .unwrap();
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("Change a setting before restarting")
    );
    draft.choose_effort(Some(LaunchEffort::Low));
    let body = draft
        .restart_body(target(&hosts, None), Some(&launch), true)
        .expect("an edit");
    assert_eq!(body.expected_incarnation, Some(hosts[0].incarnation));
    let with = body.with.expect("an agent edit");
    assert_eq!(with.effort, Some(LaunchEffort::Low.into()));
    assert_eq!(
        with.permission_flags,
        Some(vec!["--sandbox".to_owned(), "danger full".to_owned()])
    );
    assert!(body.stop_if_running && body.with_command.is_none());
}

/// Restart with gives the helm the connection token for an identity-less host so the request cannot be rerouted to
/// a later connection before the supervisor sees it.
#[test]
fn restart_with_pins_the_connection_when_the_host_has_no_identity() {
    let mut hosts = hosts();
    let host = hosts.iter_mut().find(|host| host.id == 1).unwrap();
    host.identity = None;
    let incarnation = host.incarnation;
    assert_ne!(incarnation, 0);
    let launch = agent_launch(codex());
    let mut draft = LaunchDraft::restart_with(
        "s1",
        &session(launch.clone(), RestartOffer::Resume),
        Some(1),
    )
    .unwrap();
    draft.choose_effort(Some(LaunchEffort::Low));
    let body = draft
        .restart_body(target(&hosts, None), Some(&launch), false)
        .expect("an edit on a connected host");
    assert_eq!(body.expected_incarnation, Some(incarnation));
    assert!(!body.confirm_yolo);
}

/// A session with no captured conversation must name one to restart; a stored launch that changed since the launcher
/// opened refuses rather than restarting with edits made against the old one.
#[test]
fn restart_with_refuses_a_missing_conversation_and_a_changed_launch() {
    let hosts = hosts();
    let launch = agent_launch(codex());
    let mut draft = LaunchDraft::restart_with(
        "s1",
        &session(launch.clone(), RestartOffer::default()),
        Some(1),
    )
    .unwrap();
    draft.choose_effort(Some(LaunchEffort::Low));
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("Enter a conversation ID to restart")
    );
    draft.edit_conversation("0123".into());
    assert_eq!(draft.refusal(target(&hosts, None), Some(&launch)), None);

    let mut changed = codex();
    changed.model = Some("gpt-6-luna".into());
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&agent_launch(changed)))
            .as_deref(),
        Some("This session's settings changed. Close this dialog and open Restart with… again.")
    );
}

/// The refusal for a missing conversation asks for what the field above it is called: a session file for Pi and OMP, a
/// session ID for Goose, a conversation ID for Claude, and the last also while no agent is chosen (R-QD59H).
/// A malformed value names the same field and spells out that the session file needs a path.
///
/// Why: a user of OMP who is told to enter a conversation ID looks for a field that isn't there, and for an ID that
/// OMP doesn't have.
#[test]
fn restart_with_asks_for_what_the_agent_calls_its_conversation() {
    let hosts = hosts();
    for (harness, name, refused) in [
        (LaunchHarness::Pi, "session file", "Session file path"),
        (LaunchHarness::Omp, "session file", "Session file path"),
        (LaunchHarness::Goose, "session ID", "Session ID"),
        (LaunchHarness::Claude, "conversation ID", "Conversation ID"),
    ] {
        let mut selection = codex();
        selection.harness = harness;
        selection.permissions = None;
        let launch = agent_launch(selection);
        let mut draft = LaunchDraft::restart_with(
            "s1",
            &session(launch.clone(), RestartOffer::default()),
            Some(1),
        )
        .unwrap();
        assert_eq!(
            draft.refusal(target(&hosts, None), Some(&launch)),
            Some(format!("Enter a {name} to restart")),
            "{harness:?}"
        );
        draft.edit_conversation("-x".into());
        assert_eq!(
            draft.refusal(target(&hosts, None), Some(&launch)),
            Some(format!("{refused} must not start with a dash")),
            "{harness:?}"
        );
        draft.agent.harness = None;
        assert_eq!(draft.conversation_name(), "conversation ID");
    }
}

/// With no conversation captured, naming one is enough to restart: the request sends the stored launch unchanged with
/// the named conversation beside it, never inside the launch (restart-with.spec's "named restart with requires a target
/// when no conversation was captured"). Why: the helm resumes the named conversation only from the request's own
/// field, and a draft that also required a setting change would leave such a session impossible to resume as launched.
#[test]
fn a_named_conversation_alone_restarts_the_stored_launch() {
    let hosts = hosts();
    let launch = agent_launch(codex());
    let mut draft = LaunchDraft::restart_with(
        "s1",
        &session(launch.clone(), RestartOffer::default()),
        Some(1),
    )
    .unwrap();
    draft.edit_conversation("named-conversation".into());
    let body = draft
        .restart_body(target(&hosts, None), Some(&launch), false)
        .expect("a named conversation is enough");
    assert_eq!(body.with, Some(codex()));
    assert_eq!(body.conversation.as_deref(), Some("named-conversation"));
}

/// Restart with has two command fields. An edit must get the shared validator's reason for the right one,
/// unless the held host itself is unavailable. An untouched launch still asks for an edit first.
#[test]
fn restart_with_names_its_command_and_host_problems() {
    let hosts = hosts();
    let stored = CommandLaunch {
        custom_agent: None,
        command: "claude {farhelm_args}".into(),
        yolo: false,
        agent: Some(LaunchHarness::Claude),
        resume: Some("claude --resume {conversation} {farhelm_args}".into()),
    };
    let launch = SessionLaunch::Command(stored);
    let mut draft = LaunchDraft::restart_with(
        "s1",
        &session(launch.clone(), RestartOffer::Resume),
        Some(1),
    )
    .unwrap();
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("Change a setting before restarting")
    );
    draft.edit_command("claude".into());
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("Command must contain {farhelm_args} as a whole argument")
    );
    draft.edit_command("claude {farhelm_args}".into());
    draft.edit_command_resume("claude --resume '{conversation}' {farhelm_args}".into());
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("Resume command: write {conversation} unquoted as its own word")
    );

    draft.host = Some(2);
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some("This session's host is unavailable. Wait for it to reconnect before restarting.")
    );
    draft.host = Some(99);
    assert_eq!(
        draft
            .refusal(target(&hosts, None), Some(&launch))
            .as_deref(),
        Some(
            "Couldn't confirm this session's host. Close this dialog and open Restart with… again."
        )
    );
}

/// The initial prompt is checked by the shared rule (control characters other than newline and tab are refused), and
/// an agent that cannot combine a prompt with a named conversation (Muse) refuses the pair rather than dropping one.
#[test]
fn the_initial_prompt_is_checked_before_launch() {
    let hosts = hosts();
    let mut draft = draft();
    draft.choose_harness(LaunchHarness::Muse, None, None);
    draft.edit_prompt("bell\u{7}".into());
    let rule = farhelm_proto::launcher::check_initial_prompt("bell\u{7}").unwrap_err();
    let shown = draft
        .refusal(target(&hosts, None), None)
        .expect("a bell is refused");
    assert_eq!(shown.to_lowercase(), rule.to_lowercase());
    assert!(shown.starts_with(char::is_uppercase), "{shown}");
    draft.edit_prompt("hello".into());
    draft.edit_conversation("0123".into());
    assert_eq!(
        draft.refusal(target(&hosts, None), None).as_deref(),
        Some("This agent can't take an initial prompt when resuming a conversation.")
    );
}

/// A session from before containerized sessions were retired supports Delete only (R-6BR2C): its Clone keeps the
/// container choice and refuses to launch rather than quietly starting an ordinary session.
#[test]
fn a_retired_container_launch_is_refused() {
    let hosts = hosts();
    let mut stored = codex();
    stored.container = Some(ContainerConfig {
        engine: ContainerEngine::Podman,
        image: "ubuntu".into(),
        api_proxy_port: 8080,
        github_token_file: None,
    });
    let clone = LaunchDraft::clone_of(
        &session(agent_launch(stored), RestartOffer::Resume),
        Some(1),
    );
    assert_eq!(
        clone.refusal(target(&hosts, None), None).as_deref(),
        Some(RETIRED_CONTAINER_REASON)
    );
}
