//! Tests of Save as template: what the launcher offers and checks ([`super::save::Candidate`], without a window), and
//! the panel in the real launcher over the helm client's fake (its footer button, Enter and Escape, the refusals, a
//! refused save, and a saved template opening in the Templates editor).
//!
//! The oracle is `CONTRACT/templates.md` (the Save as template rules), the old app's `list/save_template.rs`
//! tests and the Save as template cases of `e2e/tests/templates.spec.ts` at reference commit `24bc0580`.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::launcher::{
    LaunchTemplate, LauncherKind, TemplateDestination, TemplateFields, TemplateNameKind,
};
use farhelm_proto::ui_channel::{
    Availability, CollectionChanges, HostView, Preferences, SessionRow,
};
use farhelm_proto::{
    CommandLaunch, LaunchEffort, LaunchHarness, LaunchPermission, LaunchSelection, LaunchTarget,
    Place, RestartOffer, SessionInfo, SessionLaunch,
};
use gpui::{Role, Styled as _, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use super::dialog_tests::{painted, push, template, templates_state};
use super::fields::Field;
use super::save::{Candidate, choice_text};
use crate::approvals::answers::ARM_DELAY;
use crate::approvals::region_tests as approvals;
use crate::components::EditCommand;
use crate::focus::Mark;
use crate::launcher::draft::{Install, LaunchDraft, RunsOn, Tab};
use crate::launcher::environment_launch_tests::container_draft;
use crate::launcher::folder_default_tests::edit_draft;
use crate::launcher::view_tests::{retarget_history_host, search_focused, with_real_text_system};
use crate::layers;
use crate::main_view::MainView;
use crate::session_list::host_rail::tests::texts_within;
use crate::session_list::tests::{listing, preferences, session};
use crate::test_support::{self, click, focused_id, keys, settle};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The helm's pinned host fixture's first host (id 1, identity `identity1`), and the same row with no recorded
/// identity, as id 2.
fn hosts() -> Vec<HostView> {
    let state = crate::launcher::view_tests::fixture_hosts(&[0]);
    let known: HostView = serde_json::from_value(state.entries[0].value.clone()).unwrap();
    let mut unknown = known.clone();
    unknown.id = 2;
    unknown.identity = None;
    vec![known, unknown]
}

/// New on host 1 in `~`, with no agent type and a passive remembered permission.
fn new_draft() -> LaunchDraft {
    LaunchDraft::new(Some(1), "~".into(), Some(LaunchPermission::Yolo))
}

/// An ordinary folder session with `launch` as its stored launch, which offers to resume its conversation.
fn session_of(launch: SessionLaunch) -> SessionInfo {
    let row: SessionRow = serde_json::from_value(test_support::session_entry("s1").value).unwrap();
    let mut info = row.info;
    info.cwd = "/src/project".into();
    info.title = "source".into();
    // The helm fixture's row is in a managed checkout, which a Clone would start a new checkout of, with a `-clone`
    // name.
    info.working_copy = None;
    info.github_repo = None;
    info.restart_offer = RestartOffer::Resume;
    info.launch = launch;
    info
}

/// The choices an agent launch of `harness` stored, with `permissions` as the permission it recorded and no others.
fn stored(harness: LaunchHarness, permissions: Option<LaunchPermission>) -> LaunchSelection {
    LaunchSelection {
        custom_agent: None,
        harness,
        model: None,
        effort: None,
        permissions,
        permission_flags: None,
        guarded_reviewer: None,
        workspace_trust: None,
        wrapper_prefix: None,
        container: None,
    }
}

/// A session that ran [`stored`]'s launch, with the resume command Restart with needs.
fn agent_session(harness: LaunchHarness, permissions: Option<LaunchPermission>) -> SessionInfo {
    let words = || vec!["agent".to_owned(), "{farhelm_args}".to_owned()];
    session_of(SessionLaunch::Agent {
        custom_reporting: None,
        selection: stored(harness, permissions),
        start: words(),
        resume: Some([words(), vec!["{conversation}".into()]].concat()),
    })
}

/// Whether Save as template would open on `draft` with the permission checked; a row that is not offered is not.
fn permission_checked(draft: &LaunchDraft) -> bool {
    Candidate::from_draft(draft, &hosts())
        .checked
        .contains(&Field::Permissions)
}

/// A Clone of a Codex session on host 1, its launch carrying a model, an effort, a permission and a wrapper prefix.
fn clone_draft() -> LaunchDraft {
    let info = session_of(SessionLaunch::Agent {
        custom_reporting: None,
        selection: LaunchSelection {
            custom_agent: None,
            harness: LaunchHarness::Codex,
            model: Some("gpt-6-luna".into()),
            effort: Some(LaunchEffort::High.into()),
            permissions: Some(LaunchPermission::Guarded),
            permission_flags: None,
            guarded_reviewer: None,
            workspace_trust: None,
            wrapper_prefix: Some(vec!["with-endpoint".into(), "--".into()]),
            container: None,
        },
        start: vec!["codex".into(), "{farhelm_args}".into()],
        resume: None,
    });
    LaunchDraft::clone_of(&info, Some(1))
}

/// The real main view over the fake helm holding `templates` and no approval requests (so a test can push one), with
/// the launcher opened on `draft` in a window tall enough for the whole panel, and the launcher's catalog read answered
/// with an empty catalog. A managed checkout's preview, if the draft asks for one, is refused with [`PREVIEW_REFUSAL`]
/// for every test that uses this. Every command sent so far is taken, so a test's later commands are its own.
pub(super) fn launcher_on<'a>(
    cx: &'a mut TestAppContext,
    draft: LaunchDraft,
    templates: &[LaunchTemplate],
) -> (FakeHelm, &'a mut VisualTestContext) {
    launcher_with_hosts(cx, draft, templates, &[0], json!([]))
}

/// [`launcher_on`] with the host fixture's hosts at `hosts` registered (host11, the eleventh, is an environment's)
/// and the release catalog that Save as template will see.
fn launcher_with_hosts<'a>(
    cx: &'a mut TestAppContext,
    draft: LaunchDraft,
    templates: &[LaunchTemplate],
    hosts: &[usize],
    catalog: serde_json::Value,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, window) = launcher_before_replies(cx, draft, templates, hosts);
    // The fake answers in order, so the main view's own start-up commands are answered too, plainly; the launcher's
    // catalog read gets the fixture catalog, and a managed checkout's preview is refused with [`PREVIEW_REFUSAL`].
    for sent in helm.commands() {
        if sent.path == "/api/github-checkout-preview" {
            helm.reply(sent.id, 400, Some(json!(PREVIEW_REFUSAL)));
            continue;
        }
        let body = (sent.path == "/api/launch-catalog").then(|| catalog.clone());
        helm.reply(sent.id, 200, body);
    }
    settle(window);
    (helm, window)
}

/// Open the launcher with its startup reads still outstanding so a test can open Save as template before
/// the catalog arrives. The caller owns all replies, including the main view's, in order.
fn launcher_before_replies<'a>(
    cx: &'a mut TestAppContext,
    draft: LaunchDraft,
    templates: &[LaunchTemplate],
    hosts: &[usize],
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, _connection) = test_support::started(cx);
    helm.connect(vec![
        listing(&["a"], &[session("a")]),
        crate::launcher::view_tests::fixture_hosts(hosts),
        preferences(&[], None),
        templates_state(templates, Availability::Available),
        approvals::waiting(&[]),
    ]);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    window.simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1600.)));
    window.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(crate::launcher::view::open(draft, &mark, window, cx).is_some());
    });
    settle(window);
    (helm, window)
}

/// New with Codex chosen by hand.
fn codex_draft() -> LaunchDraft {
    let mut draft = new_draft();
    draft.choose_harness(LaunchHarness::Codex, None, None);
    draft
}

/// Whether the launcher shows Codex as its chosen agent type: the launcher's draft, as the user sees it.
fn codex_chosen(cx: &mut VisualTestContext) -> bool {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some("launcher-harness-Codex"))
        .is_some_and(|node| node.toggled == Some(gpui::Toggled::True))
}

/// Type `name` into the open panel's name field and press Enter, checking that it sent one PUT under that name; returns
/// the save's command id and body.
fn save_as(
    helm: &mut FakeHelm,
    name: &str,
    cx: &mut VisualTestContext,
) -> (u64, serde_json::Value) {
    click(cx, "save-template-name");
    cx.simulate_input(name);
    keys(cx, "enter");
    let (id, method, path, body) = one(helm);
    assert_eq!(
        (method, path),
        (Method::Put, format!("/api/templates/{name}"))
    );
    (id, body)
}

/// Whether anything is drawn under the debug selector `selector`.
fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// The one command sent since the last call: its method, path and body.
fn one(helm: &mut FakeHelm) -> (u64, Method, String, serde_json::Value) {
    let sent = helm.commands();
    assert_eq!(sent.len(), 1, "one command: {sent:?}");
    let sent = sent.into_iter().next().unwrap();
    (
        sent.id,
        sent.method,
        sent.path,
        sent.body.unwrap_or_default(),
    )
}

// ---- What is offered and checked ----------------------------------------------------------------------------------

/// R-VB8K5: agent type, model and effort are checked whenever set, while remembered defaults are offered unchecked and
/// the host, folder and name are checked only after the user's own choice. A passive value that started checked would
/// quietly become a template edit. Specified: New with Codex, a model and an effort chosen offers its passive
/// permission, its prefilled host and folder and the empty wrapper prefix unchecked, and checks only agent type, model
/// and effort.
#[test]
fn new_checks_its_choices_and_offers_passive_values_unchecked() {
    let mut draft = codex_draft();
    draft.choose_custom_model("gpt-6-luna", None);
    draft.choose_effort(Some(LaunchEffort::High));
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(
        candidate.checked,
        vec![Field::Agent, Field::Model, Field::Effort]
    );
    let fields = &candidate.fields;
    assert_eq!(fields.permissions, Some(Some(LaunchPermission::Yolo)));
    assert_eq!(fields.host.as_deref(), Some("identity1"));
    assert_eq!(
        fields.destination,
        Some(TemplateDestination::Folder("~".into()))
    );
    assert_eq!(fields.wrapper_prefix, Some(None));
    assert_eq!(fields.name, None, "an empty name is not offered");
    assert_eq!(choice_text(Field::Wrapper, fields).as_deref(), Some("None"));
}

/// R-VB8K5: permissions and a wrapper prefix are checked only after an explicit choice, the host only after a hand
/// pick, a folder only after typing or picking it, and the session name after typing it. These read the draft's own
/// marks, set by its hand-edit methods. Specified: after each of those edits every one of them is checked; a typed name
/// is a base name; a hand-cleared wrapper prefix is saved as a reset.
#[test]
fn hand_edits_check_permissions_wrapper_host_folder_and_name() {
    let mut draft = codex_draft();
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft.edit_wrapper(String::new());
    draft.choose_host(1, "~".into());
    draft.edit_folder("/work".into());
    draft.edit_name("review".into());
    let candidate = Candidate::from_draft(&draft, &hosts());
    for field in [
        Field::Permissions,
        Field::Wrapper,
        Field::Host,
        Field::Destination,
        Field::Name,
    ] {
        assert!(candidate.checked.contains(&field), "{field:?}");
    }
    let saved = candidate.selected(&candidate.checked, None);
    assert_eq!(saved.wrapper_prefix, Some(None));
    assert_eq!(saved.name.as_deref(), Some("review"));
    assert_eq!(saved.name_kind, None, "a typed name is a base name");
}

/// R-VB8K5: "a passive remembered value must not become a template edit". A remembered wrapper prefix loads on an
/// agent switch and must stay unchecked until edited. Specified: picking Codex with a remembered prefix offers it, shown
/// as its words, unchecked; editing it checks it.
#[test]
fn a_remembered_wrapper_prefix_is_offered_unchecked_until_edited() {
    let mut draft = new_draft();
    let remembered = vec!["with-endpoint".to_owned(), "--".to_owned()];
    draft.choose_harness(LaunchHarness::Codex, None, Some(&remembered));
    let passive = Candidate::from_draft(&draft, &hosts());
    assert!(!passive.checked.contains(&Field::Wrapper));
    assert_eq!(
        choice_text(Field::Wrapper, &passive.fields).as_deref(),
        Some("with-endpoint --")
    );
    draft.edit_wrapper("with-endpoint --profile work --".into());
    assert!(
        Candidate::from_draft(&draft, &hosts())
            .checked
            .contains(&Field::Wrapper)
    );
}

/// R-VB8K5: Clone's launch choices are checked, and the host and folder it inherited are offered unchecked. The
/// old launcher counted a restored launch as the user's own choices and Clone's placement as inherited. Specified: a
/// Clone checks agent type, model, effort, permissions and wrapper prefix, and offers host, folder and name unchecked.
#[test]
fn clone_checks_its_launch_choices_and_offers_its_placement_unchecked() {
    let candidate = Candidate::from_draft(&clone_draft(), &hosts());
    assert_eq!(
        candidate.checked,
        vec![
            Field::Agent,
            Field::Model,
            Field::Effort,
            Field::Permissions,
            Field::Wrapper
        ]
    );
    let fields = &candidate.fields;
    assert_eq!(fields.host.as_deref(), Some("identity1"));
    assert_eq!(
        fields.destination,
        Some(TemplateDestination::Folder("/src/project".into()))
    );
    assert_eq!(fields.name.as_deref(), Some("source"));
}

/// R-VB8K5: a launch that recorded no permission its agent offers "chooses none", so Save as template starts with
/// Permissions unchecked. Why: the launcher fills in a default for such a launch, and saving it unasked would make every
/// later use of the template reset the user's approvals. Specified: a Clone of a command session, and of one from before
/// launch kinds, on which an agent is then chosen; Clone, Restart with and its Reset choices for an agent session that
/// recorded none; and a recent setup that recorded none. The user's own choice checks it, and so does each of those
/// agent launches with a recorded permission.
#[test]
fn a_launch_that_recorded_no_permission_checks_none() {
    let command = SessionLaunch::Command(CommandLaunch {
        command: "my-agent".into(),
        yolo: false,
        agent: None,
        custom_agent: None,
        resume: None,
    });
    let legacy = SessionLaunch::Legacy {
        invocation: "old-agent --flag".into(),
        agent_kind: farhelm_proto::AgentKind::Generic,
        resume_template: None,
    };
    for launch in [command, legacy] {
        let mut draft = LaunchDraft::clone_of(&session_of(launch), Some(1));
        draft.choose_harness(LaunchHarness::Codex, None, None);
        assert_eq!(draft.tab, Tab::Agent, "the premise: the agent's choices");
        assert!(!permission_checked(&draft));
        draft.choose_permissions(Some(LaunchPermission::Guarded));
        assert!(permission_checked(&draft), "the user's own choice");
    }
    for recorded in [None, Some(LaunchPermission::Guarded)] {
        let source = agent_session(LaunchHarness::Codex, recorded);
        let chosen = recorded.is_some();
        let clone = LaunchDraft::clone_of(&source, Some(1));
        assert!(clone.agent.permissions.is_some(), "the premise: filled in");
        assert_eq!(permission_checked(&clone), chosen, "Clone, {recorded:?}");
        let mut restart = LaunchDraft::restart_with("s1", &source, Some(1)).expect("offered");
        assert!(restart.agent.permissions.is_some(), "the premise");
        assert_eq!(permission_checked(&restart), chosen, "Restart with");
        restart.choose_permissions(Some(LaunchPermission::Yolo));
        assert!(permission_checked(&restart));
        restart.reset_choices(None);
        assert_eq!(permission_checked(&restart), chosen, "Reset choices");
        let mut recent = new_draft();
        recent.restore_recent(&stored(LaunchHarness::Codex, recorded), None);
        assert_eq!(permission_checked(&recent), chosen, "a recent setup");
    }
}

/// Switching agents loses the check on a changed level and on a built-in YOLO default, even between agents that
/// both default to YOLO. A YOLO choice on Claude survives a switch to Codex. Otherwise a default could become a
/// template edit, or an explicit permission chosen even before the first agent could disappear (R-VB8K5).
#[test]
fn an_agent_switch_keeps_the_check_only_with_the_permission() {
    let clone = |harness, permission| {
        LaunchDraft::clone_of(&agent_session(harness, Some(permission)), Some(1))
    };
    let mut reset = clone(LaunchHarness::Claude, LaunchPermission::Yolo);
    apply_template(
        &mut reset,
        template_of(
            "reset",
            TemplateFields {
                permissions: Some(None),
                ..TemplateFields::default()
            },
        ),
    );
    assert!(
        permission_checked(&reset),
        "the premise: a template's reset"
    );
    for mut draft in [
        clone(LaunchHarness::Claude, LaunchPermission::Guarded),
        clone(LaunchHarness::Pi, LaunchPermission::Yolo),
        reset,
    ] {
        assert!(draft.agent.permissions_chosen, "the premise");
        draft.choose_harness(LaunchHarness::Goose, None, None);
        assert!(!permission_checked(&draft), "{:?}", draft.agent);
    }
    let mut kept = clone(LaunchHarness::Claude, LaunchPermission::Yolo);
    kept.choose_harness(LaunchHarness::Claude, None, None);
    assert!(permission_checked(&kept), "the same agent");
    kept.choose_harness(LaunchHarness::Codex, None, None);
    assert_eq!(kept.agent.permissions, Some(LaunchPermission::Yolo));
    assert!(permission_checked(&kept), "still the user's YOLO");
    for (first, checked) in [(LaunchHarness::Claude, true), (LaunchHarness::Goose, false)] {
        let mut draft = new_draft();
        draft.choose_permissions(Some(LaunchPermission::Guarded));
        draft.choose_harness(first, None, None);
        assert_eq!(permission_checked(&draft), checked, "{first:?} first");
    }
}

/// Codex and Claude both default to Guarded. A choice of that level survives the switch, even a template's reset
/// (stored as None), but the same level supplied passively must never turn into an edit in a saved template.
#[test]
fn a_shared_safe_default_keeps_only_a_chosen_or_restored_check() {
    let guarded = Some(LaunchPermission::Guarded);
    let mut passive = LaunchDraft::new(Some(1), "~".into(), None);
    passive.choose_harness(LaunchHarness::Codex, None, None);
    assert_eq!(passive.agent.permissions, guarded);
    let mut clicked = passive.clone();
    clicked.choose_permissions(guarded);
    passive.choose_harness(LaunchHarness::Claude, None, None);
    assert_eq!(passive.agent.permissions, guarded);
    assert!(!permission_checked(&passive));

    let mut remembered = codex_draft();
    assert_eq!(remembered.agent.permissions, Some(LaunchPermission::Yolo));
    remembered.choose_permissions(guarded);
    let mut recent = new_draft();
    recent.restore_recent(&stored(LaunchHarness::Codex, guarded), None);
    let templated = |mut draft: LaunchDraft, permissions| {
        apply_template(
            &mut draft,
            template_of(
                "choice",
                TemplateFields {
                    permissions: Some(permissions),
                    ..TemplateFields::default()
                },
            ),
        );
        assert_eq!(draft.agent.permissions, permissions);
        draft
    };
    for draft in [
        clicked,
        remembered,
        recent,
        clone_draft(),
        templated(codex_draft(), guarded),
        templated(codex_draft(), None),
    ] {
        assert_eq!(draft.agent.harness, Some(LaunchHarness::Codex));
        assert!(permission_checked(&draft));
        let mut same = draft.clone();
        same.choose_harness(LaunchHarness::Claude, None, None);
        assert_eq!(same.agent.permissions, guarded);
        assert!(permission_checked(&same));
        let mut changed = draft;
        changed.choose_harness(LaunchHarness::Goose, None, None);
        assert_eq!(changed.agent.permissions, Some(LaunchPermission::Yolo));
        assert!(!permission_checked(&changed));
    }
    let mut goose = new_draft();
    goose.choose_harness(LaunchHarness::Goose, None, None);
    goose.choose_permissions(Some(LaunchPermission::Yolo));
    for mut draft in [goose.clone(), templated(goose, None)] {
        assert!(permission_checked(&draft));
        draft.choose_harness(LaunchHarness::Pi, None, None);
        assert_eq!(draft.agent.permissions, Some(LaunchPermission::Yolo));
        // Pi doesn't offer a checkbox. Check the mark itself, or a leak would go unnoticed.
        assert!(!draft.agent.permissions_chosen);
    }
}

/// R-VB8K5: a nonempty initial prompt is checked, "shown by its escaped first line with an ellipsis when more lines
/// follow", and only the active tab's values are offered. Specified: the prompt is checked and shows its first line and
/// an ellipsis, while the full text is saved; for an agent that cannot take a prompt, or on the Command tab, it is not
/// offered.
#[test]
fn the_initial_prompt_is_checked_by_its_first_line_where_it_can_be_sent() {
    let mut draft = codex_draft();
    draft.edit_prompt("first\nsecond".into());
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert!(candidate.checked.contains(&Field::Prompt));
    assert_eq!(
        choice_text(Field::Prompt, &candidate.fields).as_deref(),
        Some("first…")
    );
    assert_eq!(
        candidate
            .selected(&candidate.checked, None)
            .prompt
            .as_deref(),
        Some("first\nsecond")
    );
    draft.choose_harness(LaunchHarness::Goose, None, None);
    assert_eq!(Candidate::from_draft(&draft, &hosts()).fields.prompt, None);
    draft.choose_tab(Tab::Command);
    assert_eq!(Candidate::from_draft(&draft, &hosts()).fields.prompt, None);
}

/// R-VB8K5: "Command, YOLO and opted-in resume are checked when set", and the saved template "always" has the active
/// launch kind. The Command tab must not save the dormant Agent tab's choices. Specified: on the Command tab with an agent
/// type chosen on the Agent tab and Resume off, Command, YOLO and the declared agent are checked and nothing of the agent
/// tab is offered; saving only the command keeps the command kind; switching Resume on offers it checked.
#[test]
fn the_command_tab_offers_only_its_own_fields() {
    let mut draft = codex_draft();
    draft.choose_tab(Tab::Command);
    draft.edit_command("printf hello".into());
    draft.choose_command_yolo(false);
    draft.choose_command_agent(Some(LaunchHarness::Claude));
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(
        candidate.checked,
        vec![Field::Command, Field::Yolo, Field::Agent]
    );
    assert_eq!(candidate.fields.agent, Some(LaunchHarness::Claude));
    assert_eq!(candidate.fields.permissions, None);
    assert_eq!(candidate.fields.resume_command, None);
    let only_command = candidate.selected(&[Field::Command], None);
    assert_eq!(only_command.kind, Some(LauncherKind::Command));
    assert_eq!((only_command.agent, only_command.yolo), (None, None));
    draft.choose_command_resume(true);
    draft.edit_command_resume("printf resume".into());
    assert!(
        Candidate::from_draft(&draft, &hosts())
            .checked
            .contains(&Field::Resume)
    );
}

/// R-VB8K5: "A GitHub repository is always checked", and a managed checkout's set-aside folder is not where the session
/// would run, so offering it would save a destination the user never chose. Specified: with a folder typed and then a
/// repository chosen, the destination offered is the repository, shown as `gh:owner/repo`, checked without any hand mark,
/// and saved in the template format as `{"github": "owner/repo"}`; with only typed repository text, no destination is
/// offered at all.
#[test]
fn a_chosen_repository_is_offered_checked_and_the_folder_is_not() {
    let mut draft = codex_draft();
    draft.edit_folder("/typed".into());
    draft.edit_repository_query("example/proj".into());
    let typed = Candidate::from_draft(&draft, &hosts());
    assert_eq!(
        typed.fields.destination, None,
        "typed repository text is no destination"
    );
    draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(
        candidate.fields.destination,
        Some(TemplateDestination::Github("example/project".into()))
    );
    assert!(candidate.checked.contains(&Field::Destination));
    assert_eq!(
        choice_text(Field::Destination, &candidate.fields).as_deref(),
        Some("gh:example/project")
    );
    let saved = serde_json::to_value(candidate.selected(&candidate.checked, None)).unwrap();
    assert_eq!(saved["destination"], json!({"github": "example/project"}));
}

/// A Clone into a managed checkout ignores the copied title it has not been told to keep (R-42FHY: "Clone into a
/// different repository, or of a source with no repository, ignores an untouched copied title"), so Save as template
/// must not offer that title as the session name. Specified: a Clone with a repository chosen offers no name; once a
/// name is typed, that name is offered, checked.
#[test]
fn a_clone_into_a_checkout_offers_no_copied_title() {
    let mut draft = clone_draft();
    assert_eq!(
        Candidate::from_draft(&draft, &hosts())
            .fields
            .name
            .as_deref(),
        Some("source"),
        "the premise: a Clone in a folder offers its copied title"
    );
    draft.choose_repository(farhelm_proto::parse_github_repo("example/project").unwrap());
    assert_eq!(Candidate::from_draft(&draft, &hosts()).fields.name, None);
    draft.edit_name("review".into());
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(candidate.fields.name.as_deref(), Some("review"));
    assert!(candidate.checked.contains(&Field::Name));
}

/// R-XHRZ4, R-0ZDVS: the session-name row defaults "to base for a typed name and retain[s] a template-supplied kind",
/// and a host without a usable install identity is omitted with an explanation. Specified: a name a template set as
/// Fixed is checked and offered as Fixed, and unchecking the name drops its kind; a host with no recorded identity is
/// not offered, and the panel is told why.
#[test]
fn a_template_name_keeps_its_kind_and_an_unidentified_host_is_omitted() {
    let mut draft = new_draft();
    draft.edit_name("app-review".into());
    draft.set_template_name_kind(TemplateNameKind::Fixed);
    draft.host = Some(2);
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert!(candidate.checked.contains(&Field::Name));
    assert_eq!(candidate.fields.name_kind, Some(TemplateNameKind::Fixed));
    assert_eq!(
        candidate
            .selected(&[], Some(TemplateNameKind::Fixed))
            .name_kind,
        None
    );
    assert_eq!(candidate.fields.host, None);
    assert_eq!(
        candidate.host_omitted.as_deref(),
        Some("This host isn't set up or verified yet, so it can't be saved in a template.")
    );
}

// ---- New environments ---------------------------------------------------------------------------------------------

/// The recipe `recipe` in a new container on host 1.
fn container(recipe: &str) -> LaunchTarget {
    LaunchTarget::Environment {
        recipe: recipe.into(),
        place: Place::PodmanHost(1),
    }
}

/// The recipe `recipe` in a new sandbox.
fn sandbox(recipe: &str) -> LaunchTarget {
    LaunchTarget::Environment {
        recipe: recipe.into(),
        place: Place::TensorlakeAccount,
    }
}

/// Pick the new environment `target` for `draft` as the Host menu does.
fn pick(draft: &mut LaunchDraft, target: LaunchTarget) {
    draft.choose_runs_on(RunsOn::of(Some(&target)), Some(target));
}

/// Apply `template` to `draft` as the launcher does, with `web` in the recipe catalog and [`hosts`] registered.
fn apply_template(draft: &mut LaunchDraft, template: LaunchTemplate) {
    super::apply::apply(
        draft,
        &[template],
        &super::apply::Context {
            hosts: &hosts(),
            catalog: Some(&[]),
            defaults: super::apply::Defaults::Launcher {
                remembered: &Preferences::default(),
                default_folder: &|_| "~".into(),
            },
            known_recipes: &["web".into()],
        },
    )
    .expect("the template applies");
}

/// Whether Save as template would open on `draft` with the Host row offered, and whether it would be checked.
fn host_row(draft: &LaunchDraft) -> (bool, bool) {
    let candidate = Candidate::from_draft(draft, &hosts());
    (
        Field::Host.is_set(&candidate.fields),
        candidate.checked.contains(&Field::Host),
    )
}

/// R-0ZDVS: a new environment is saved as the recipe and place that make another one, never as a host, and applying the
/// saved template must choose the same one again. Its folder is always its home, so it is not offered (R-VB8K5).
/// Specified, for a sandbox and a container picked by hand: the template holds the target, no host and no destination,
/// and applied to a fresh New it leaves that environment chosen. With a repository chosen, the repository is saved and
/// comes back too. With the Host row unchecked, neither the recipe nor the place is saved.
#[test]
fn a_new_environment_is_saved_as_its_recipe_and_place_and_applies_again() {
    for target in [sandbox("web"), container("web")] {
        let mut draft = codex_draft();
        draft.edit_folder("/typed".into());
        pick(&mut draft, target.clone());
        let candidate = Candidate::from_draft(&draft, &hosts());
        assert_eq!(candidate.host_omitted, None);
        let saved = candidate.selected(&candidate.checked, None);
        assert_eq!(
            (&saved.target, &saved.host, &saved.destination),
            (&Some(target.clone()), &None, &None)
        );
        let mut opened = new_draft();
        apply_template(&mut opened, template_of("box", saved));
        assert_eq!(opened.target, Some(target.clone()));

        let unchecked: Vec<Field> = candidate
            .checked
            .iter()
            .copied()
            .filter(|field| *field != Field::Host)
            .collect();
        let saved = candidate.selected(&unchecked, None);
        assert_eq!((saved.launch_target(), saved.host), (None, None));

        let repository = farhelm_proto::parse_github_repo("example/project").unwrap();
        draft.choose_repository(repository.clone());
        let candidate = Candidate::from_draft(&draft, &hosts());
        assert!(candidate.checked.contains(&Field::Destination));
        let saved = candidate.selected(&candidate.checked, None);
        assert_eq!(
            saved.destination,
            Some(TemplateDestination::Github("example/project".into()))
        );
        let mut opened = new_draft();
        apply_template(&mut opened, template_of("box", saved));
        assert_eq!(
            (
                opened.target,
                opened.checkout.and_then(|chosen| chosen.repo)
            ),
            (Some(target), Some(repository))
        );
    }
}

/// A template named `name` holding `fields`.
fn template_of(name: &str, fields: TemplateFields) -> LaunchTemplate {
    LaunchTemplate {
        name: name.into(),
        fields,
    }
}

/// R-VB8K5: a new environment starts checked once it is the user's choice. The marks are set by the draft's edits, some
/// of which change nothing when they repeat what is there, so a repeat could easily leave an environment that Clone or
/// New filled in looking like nobody chose it. Specified: checked after picking the environment, or taking a recent
/// setup or a template that sets it; unchecked when Clone or New beside an environment session filled it in; and
/// checked after all once that same environment, its recipe or its container host is picked, or an equal recent setup
/// or template is taken.
#[test]
fn a_new_environment_is_checked_once_it_is_the_users_choice() {
    let template = || {
        template_of(
            "box",
            TemplateFields {
                target: Some(container("web")),
                ..TemplateFields::default()
            },
        )
    };
    type Choice<'a> = (&'a str, &'a dyn Fn(&mut LaunchDraft));
    let whole: [Choice; 3] = [
        ("the Host menu", &|draft| pick(draft, container("web"))),
        ("a recent setup", &|draft| {
            draft.choose_placement(Some(container("web")))
        }),
        ("a template", &|draft| apply_template(draft, template())),
    ];
    let part: [Choice; 2] = [
        ("the recipe", &|draft| draft.choose_recipe("web".into())),
        ("the container host", &|draft| {
            draft.choose_container_host(1)
        }),
    ];
    for (choice, take) in whole {
        let mut draft = new_draft();
        take(&mut draft);
        assert_eq!(draft.target, Some(container("web")), "{choice}");
        assert_eq!(host_row(&draft), (true, true), "{choice}");
    }
    for (source, opened) in [("Clone", clone_draft()), ("New", new_draft())] {
        let mut seeded = opened;
        seeded.seed_target(container("web"));
        assert_eq!(host_row(&seeded), (true, false), "{source}");
        for (choice, take) in whole.into_iter().chain(part) {
            let mut draft = seeded.clone();
            take(&mut draft);
            assert_eq!(draft.target, seeded.target, "{source}, then {choice}");
            assert_eq!(host_row(&draft), (true, true), "{source}, then {choice}");
        }
    }
}

/// R-VB8K5 checks an ordinary host only after a hand pick, and an ordinary recent setup leaves an environment without
/// one. If choosing an environment counted as choosing the host, that would check a host the user never picked; if
/// leaving it cleared the host's mark, a host they did pick would be forgotten. Specified: with an environment picked
/// or filled in, an ordinary recent setup leaves the prefilled host unchecked, and leaves a host picked beforehand
/// checked.
#[test]
fn leaving_an_environment_keeps_what_was_said_about_the_host() {
    let mut picked = new_draft();
    pick(&mut picked, container("web"));
    let mut seeded = new_draft();
    seeded.seed_target(container("web"));
    let mut host_first = new_draft();
    host_first.choose_host(1, "~".into());
    pick(&mut host_first, container("web"));
    for (case, mut draft, checked) in [
        ("picked", picked, false),
        ("seeded", seeded, false),
        ("a host picked first", host_first, true),
    ] {
        assert!(draft.target.is_some(), "the premise: in an environment");
        draft.choose_placement(None);
        assert_eq!(draft.target, None, "{case}");
        assert_eq!(host_row(&draft), (true, checked), "{case}");
    }
}

/// R-0ZDVS: an environment with no recipe chosen is left out, with an explanation. A stored empty recipe would name an
/// environment no launch could make. Specified: New sandbox entered with an empty catalog offers no Host row and says
/// to choose a recipe, not that the host isn't set up.
#[test]
fn an_environment_without_a_recipe_is_left_out_with_its_own_reason() {
    let mut draft = codex_draft();
    pick(&mut draft, sandbox(""));
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(candidate.fields.launch_target(), None);
    assert!(!candidate.checked.contains(&Field::Host));
    assert_eq!(
        candidate.host_omitted.as_deref(),
        Some("Choose a recipe to save the new sandbox in the template.")
    );
}

// ---- The panel in the launcher -------------------------------------------------------------------------------------

/// R-A646P, R-MRGZF: "Cancel comes first, then quiet Reset choices and Save as template where offered. The main action
/// comes last", and Replace with does not offer Save as template. Specified: New's footer has the four in that order.
#[gpui::test]
fn the_footer_offers_save_as_template_before_the_main_action(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, codex_draft(), &[]);
    let order: Vec<String> = test_support::frame(cx)
        .into_iter()
        .filter_map(|node| node.element_id.map(|id| id.to_string()))
        .filter(|id| {
            [
                "launcher-cancel",
                "launcher-reset",
                "launcher-save-template",
                "launcher-launch",
            ]
            .contains(&id.as_str())
        })
        .collect();
    assert_eq!(
        order,
        [
            "launcher-cancel",
            "launcher-reset",
            "launcher-save-template",
            "launcher-launch"
        ]
    );
}

/// R-THAAP, R-0ZDVS: "Enter in the name field saves without launching", the saved template "contains exactly the
/// checked fields plus always the active launch kind", and "Successful saving closes the launcher and opens the new
/// template in the Templates editor". Specified: the panel opens with focus in its name field and holds Launch; typing
/// a name and Enter sends one PUT of the checked fields and no create; once the helm stores it, the launcher is gone
/// and Templates shows the new template in its editor.
#[gpui::test]
fn enter_saves_the_checked_fields_and_opens_the_new_template(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    assert!(painted(cx).contains("Choose what to include in this template"));
    // Typed before any click: focus went to the name field when the panel opened.
    cx.simulate_input("my-codex");
    click(cx, "launcher-launch");
    assert!(
        helm.commands().is_empty(),
        "Launch waits while the panel is open"
    );
    click(cx, "save-template-name");
    keys(cx, "enter");
    let (id, method, path, body) = one(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/templates/my-codex")
    );
    assert_eq!(body, json!({"kind": "agent", "agent": "codex"}));
    let saved = template(
        "my-codex",
        TemplateFields {
            kind: Some(LauncherKind::Agent),
            agent: Some(LaunchHarness::Codex),
            ..TemplateFields::default()
        },
    );
    push(&mut helm, &[saved], Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(!drawn(cx, "launcher"), "the launcher closed");
    let editor_name = cx.update(|_, cx| {
        let dialog =
            layers::last_opened::<super::dialog::TemplatesDialog>(cx).expect("Templates opened");
        dialog
            .read(cx)
            .editor
            .as_ref()
            .map(|editor| editor.draft().name.clone())
    });
    assert_eq!(editor_name.as_deref(), Some("my-codex"));
}

/// The catalog available at Save decides model ownership (R-V8RAK). A late reply must catch the incompatible
/// model without losing the name or rechecking a folder the user left out while the read was pending.
#[gpui::test]
fn save_as_template_uses_a_catalog_received_while_open(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.choose_custom_model("claude-only", None);
    draft.edit_folder("/project".into());
    let (mut helm, cx) = launcher_before_replies(cx, draft, &[], &[0]);
    let pending = helm.commands();
    assert!(
        pending
            .iter()
            .any(|sent| sent.path == "/api/launch-catalog")
    );
    click(cx, "launcher-save-template");
    assert!(panel_name_focused(cx));
    cx.simulate_input("partial");
    click(cx, "save-template-field-destination");

    for sent in pending {
        let body = (sent.path == "/api/launch-catalog")
            .then(|| json!([{"id":"claude-only", "harness":"claude", "efforts":[]}]));
        helm.reply(sent.id, 200, body);
    }
    settle(cx);
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    assert!(painted(cx).contains("Switch to Claude"), "{}", painted(cx));
    assert!(helm.commands().is_empty());
    click(cx, "save-template-field-agent");
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    let (_, method, path, body) = one(&mut helm);
    assert_eq!(method, Method::Put);
    assert_eq!(path, "/api/templates/partial");
    assert_eq!(body, json!({"kind":"agent", "model":"claude-only"}));
}

/// Save as template must check the selected fields, since users can drop the agent or destination without
/// changing the launch. A current Claude model fails for Codex, then the relative folder fails. Leaving both
/// agent and folder out saves a partial template with just the trimmed ID and its launch kind.
#[gpui::test]
fn save_as_template_checks_the_selected_model_and_folder(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.choose_custom_model(" claude-only ", None);
    draft.edit_folder("relative".into());
    let catalog = json!([{"id":"claude-only", "harness":"claude", "efforts":[]}]);
    let (mut helm, cx) = launcher_with_hosts(cx, draft, &[], &[0], catalog);
    click(cx, "launcher-save-template");
    assert!(panel_name_focused(cx));
    cx.simulate_input("partial");
    keys(cx, "enter");
    assert!(painted(cx).contains("Switch to Claude"), "{}", painted(cx));
    assert!(helm.commands().is_empty());
    click(cx, "save-template-field-agent");
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    assert!(
        painted(cx).contains("start the folder path with / or ~/"),
        "{}",
        painted(cx)
    );
    assert!(helm.commands().is_empty());
    click(cx, "save-template-field-destination");
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    let (_, method, path, body) = one(&mut helm);
    assert_eq!(method, Method::Put);
    assert_eq!(path, "/api/templates/partial");
    assert_eq!(body, json!({"kind":"agent", "model":"claude-only"}));
}

/// Unchecking the agent can't make a model with inner spaces valid. The user must still be able to
/// leave the broken field out and save the rest of a launcher draft.
#[gpui::test]
fn save_as_template_refuses_model_whitespace_even_without_an_agent(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.choose_custom_model("bad model", None);
    let (mut helm, cx) = launcher_on(cx, draft, &[]);
    click(cx, "launcher-save-template");
    assert!(panel_name_focused(cx));
    cx.simulate_input("partial");
    click(cx, "save-template-field-agent");
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    assert!(
        painted(cx).contains("enter a model ID without spaces"),
        "{}",
        painted(cx)
    );
    assert!(helm.commands().is_empty());
    click(cx, "save-template-field-model");
    crate::launcher::view_tests::click_in_body(cx, "save-template-save");
    let (_, method, path, body) = one(&mut helm);
    assert_eq!(method, Method::Put);
    assert_eq!(path, "/api/templates/partial");
    assert_eq!(body, json!({"kind":"agent"}));
}

/// R-THAAP: "Save as template refuses a taken name without overwriting", and it always applies the new-name
/// rule (R-Y9CTY). Specified: a name with whitespace, one with a slash, and then a taken name are each refused in the
/// panel with nothing sent. Editing the taken name clears its refusal so the new name doesn't look taken too.
#[gpui::test]
fn a_spaced_or_taken_name_is_refused_without_a_write(cx: &mut TestAppContext) {
    let taken = template("taken", TemplateFields::default());
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[taken]);
    click(cx, "launcher-save-template");
    click(cx, "save-template-name");
    cx.simulate_input("bad name");
    keys(cx, "enter");
    assert!(
        painted(cx).contains("cannot contain whitespace"),
        "{}",
        painted(cx)
    );
    cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
    cx.simulate_input("web/api");
    keys(cx, "enter");
    assert!(
        painted(cx).contains("A new template name cannot contain / or \\"),
        "{}",
        painted(cx)
    );
    cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
    cx.simulate_input("taken");
    click(cx, "save-template-save");
    assert!(painted(cx).contains("already exists"), "{}", painted(cx));
    click(cx, "save-template-name");
    assert!(panel_name_focused(cx));
    cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
    cx.simulate_input("taken-2");
    test_support::show_next_frame(cx);
    assert!(!drawn(cx, "save-template-error"));
    assert!(helm.commands().is_empty());
}

/// Both ways of taking a bound folder, with the host explicitly chosen so both boxes start checked. The registry
/// still names the original machine when this returns. Tests choose which side of opening the panel it changes on.
fn bound_folder(from_template: bool) -> LaunchDraft {
    let mut draft = codex_draft();
    if from_template {
        apply_template(
            &mut draft,
            template_of(
                "work",
                TemplateFields {
                    host: Some("identity1".into()),
                    destination: Some(TemplateDestination::Folder("/work".into())),
                    ..TemplateFields::default()
                },
            ),
        );
    } else {
        draft.choose_host(1, "~".into());
        draft.take_history_folder("/work".into(), Install::of(&hosts()[0]));
    }
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert!(candidate.checked.contains(&Field::Host));
    assert!(candidate.checked.contains(&Field::Destination));
    assert_eq!(draft.folder_install, Some(Install::of(&hosts()[0])));
    assert!(!candidate.folder_host_mismatch);
    draft
}

/// Complete the launcher's refresh commands before measuring whether Save sent a write. The refresh itself
/// can include POSTs, so check for a template write by its path.
fn replace_installation(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    retarget_history_host(helm, cx);
    for command in helm.commands() {
        assert!(!command.path.starts_with("/api/templates"), "{command:?}");
        let body = (command.path == "/api/launch-catalog").then(|| json!([]));
        helm.reply(command.id, 200, body);
    }
    settle(cx);
}

/// A folder taken from history or a template could mean different work on the replacement machine. Warn before
/// Save, refuse without a write, and remove both messages as soon as either field is unchecked. Verify the PUT
/// still includes the other field so the guard can't silently drop both.
#[gpui::test]
fn a_moved_folder_saves_only_apart_from_its_host(cx: &mut TestAppContext) {
    for (from_template, uncheck, remaining) in [
        (
            false,
            "save-template-field-host",
            json!({"kind":"agent","agent":"codex","destination":{"folder":"/work"}}),
        ),
        (
            true,
            "save-template-field-destination",
            json!({"kind":"agent","agent":"codex","host":"replacement-installation"}),
        ),
    ] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, bound_folder(from_template), &[]);
        replace_installation(&mut helm, cx);
        click(cx, "launcher-save-template");
        assert!(panel_name_focused(cx));
        assert!(drawn(cx, "save-template-folder-warning"));
        assert!(test_support::frame(cx).into_iter().any(|node| {
            node.element_id.as_deref() == Some("save-template-folder-warning")
                && node.role == Some(gpui::Role::Status)
        }));
        assert!(painted(cx).contains("different machine or Farhelm setup"));
        assert!(!drawn(cx, "save-template-error"));
        cx.update(|_, cx| {
            let palette = crate::theme::palette(cx);
            assert_eq!(
                super::save_panel::folder_warning(palette)
                    .text_style()
                    .color,
                Some(crate::theme::color(palette.warn))
            );
        });
        cx.simulate_input("keep");
        keys(cx, "enter");
        assert!(drawn(cx, "save-template-error"));
        assert!(painted(cx).contains("Can't save this host and folder together"));
        assert!(helm.commands().is_empty());
        // The pinned refusal shortens the checklist's viewport. Scroll to the choice before clicking it.
        crate::launcher::view_tests::click_in_body(cx, uncheck);
        test_support::show_next_frame(cx);
        assert!(!drawn(cx, "save-template-folder-warning"));
        assert!(!drawn(cx, "save-template-error"));
        crate::launcher::view_tests::click_in_body(cx, "save-template-save");
        let (_, method, path, body) = one(&mut helm);
        assert_eq!(
            (method, path.as_str()),
            (Method::Put, "/api/templates/keep")
        );
        assert_eq!(body, remaining);
    }
}

/// A retarget or a new folder in the launcher must not rewrite an open panel's offer. The PUT still pairs the
/// original identity with its own folder, even though a new panel would offer different values.
#[gpui::test]
fn an_open_panel_keeps_the_installation_and_folder_it_offered(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, bound_folder(true), &[]);
    click(cx, "launcher-save-template");
    assert!(panel_name_focused(cx));
    replace_installation(&mut helm, cx);
    edit_draft(cx, |draft| draft.edit_folder("/new".into()));
    assert!(!drawn(cx, "save-template-folder-warning"));
    let (_, body) = save_as(&mut helm, "keep", cx);
    assert_eq!(body["host"], "identity1");
    assert_eq!(body["destination"], json!({"folder":"/work"}));
}

/// Reopening is what captures a new host or folder pick. Even a same-host pick counts, but editing the launcher
/// under the old panel must not make that panel's captured mismatch disappear.
#[gpui::test]
fn reopening_after_a_host_or_folder_pick_allows_both_fields(cx: &mut TestAppContext) {
    for pick_host in [true, false] {
        let mut app = cx.new_app();
        let (mut helm, cx) = launcher_on(&mut app, bound_folder(false), &[]);
        replace_installation(&mut helm, cx);
        click(cx, "launcher-save-template");
        assert!(drawn(cx, "save-template-folder-warning"));
        edit_draft(cx, |draft| {
            if pick_host {
                draft.choose_host(1, "~".into());
            } else {
                draft.edit_folder("/new".into());
            }
        });
        let folder = if pick_host { "/work" } else { "/new" };
        let edited = crate::launcher::view_tests::draft(cx);
        assert_eq!(edited.folder.value(), folder);
        assert!(edited.folder_install.is_none());
        test_support::show_next_frame(cx);
        assert!(drawn(cx, "save-template-folder-warning"));

        // The warning can push Cancel below the fold. Escape from the name field closes the panel without
        // depending on scroll position. Check focus on both sides so we know the next save uses a new panel.
        assert!(panel_name_focused(cx));
        keys(cx, "escape");
        test_support::show_next_frame(cx);
        assert!(!drawn(cx, "save-template-panel"));
        assert!(search_focused(cx));
        click(cx, "launcher-save-template");
        test_support::show_next_frame(cx);
        assert!(panel_name_focused(cx));
        assert!(!drawn(cx, "save-template-folder-warning"));
        let (_, body) = save_as(&mut helm, "both", cx);
        assert_eq!(body["host"], "replacement-installation");
        assert_eq!(body["destination"], json!({"folder":folder}));
    }
}

/// Why this matters: Save as template opens its panel on the key press and puts focus in the name field, so an Enter
/// held a little too long used to save at once and greet the user with a complaint about the missing name (R-TJPYT).
///
/// Specified: Enter on the button opens the panel with focus in the name field, and its repeats bring up no complaint.
/// A fresh Enter does.
#[gpui::test]
fn enter_held_on_save_as_template_does_not_save(cx: &mut TestAppContext) {
    const COMPLAINT: &str = "template needs a name";
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    for _ in 0..80 {
        if focused_id(cx).as_deref() == Some("launcher-save-template") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("launcher-save-template"),
        "the premise: focus is on the button"
    );
    test_support::press(cx, "enter", false);
    assert!(
        test_support::focus_in(cx, "save-template-name"),
        "the premise: the panel opened with focus in its name field"
    );
    test_support::press(cx, "enter", true);
    test_support::press(cx, "enter", true);
    assert!(!painted(cx).contains(COMPLAINT), "{}", painted(cx));
    keys(cx, "enter");
    assert!(painted(cx).contains(COMPLAINT), "{}", painted(cx));
    assert!(helm.commands().is_empty(), "nothing was sent");
}

/// An Enter held in the name field sent the save again as soon as the helm refused it, for as long as the key stayed
/// down, as the launcher's own Enter never does. Specified: with a good name, a fresh Enter sends one save; once the
/// helm has refused it, the key's repeats send nothing and its words stay; the next fresh Enter sends the save again.
/// With a taken name, a fresh Enter shows the refusal below the footer, and a repeat sends nothing even once that name is free.
#[gpui::test]
fn enter_held_in_the_name_field_saves_once(cx: &mut TestAppContext) {
    let taken = template("taken", TemplateFields::default());
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[taken]);
    click(cx, "launcher-save-template");
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
    assert!(
        test_support::focus_in(cx, "save-template-name"),
        "the premise: the field still has the keyboard"
    );
    test_support::press(cx, "enter", true);
    test_support::press(cx, "enter", true);
    assert!(helm.commands().is_empty(), "a held Enter saved again");
    assert!(painted(cx).contains("fixture template save refused"));
    keys(cx, "enter");
    let (id, ..) = one(&mut helm);
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);

    cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
    cx.simulate_input("taken");
    keys(cx, "enter");
    assert!(painted(cx).contains("already exists"), "{}", painted(cx));
    let state = templates_state(&[], Availability::Available);
    helm.push(CollectionChanges {
        collection: state.collection,
        meta: state.meta,
        upsert: state.entries,
        remove: vec!["taken".into()],
    });
    settle(cx);
    test_support::press(cx, "enter", true);
    assert!(
        helm.commands().is_empty(),
        "a held Enter saved under a name that has just become free"
    );
}

/// R-THAAP: "errors preserve the launcher draft", and a failed save is reported and never retried (R-ZAXXN, R-9VCZC).
/// While the save is out the launcher holds still, so its refusal has somewhere to be said. Specified: while the PUT is
/// in flight Cancel, the header Close and Escape do nothing; the helm's refusal shows below the footer, the launcher stays
/// with Codex still chosen, and nothing more is sent.
#[gpui::test]
fn a_refused_save_is_reported_and_keeps_the_launcher(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    click(cx, "save-template-name");
    cx.simulate_input("my-codex");
    keys(cx, "enter");
    let (id, ..) = one(&mut helm);
    click(cx, "launcher-cancel");
    click(cx, "launcher-close");
    keys(cx, "escape");
    assert!(
        drawn(cx, "launcher") && drawn(cx, "save-template-panel"),
        "Cancel, Close and Escape wait for the save"
    );
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture template save refused"));
    assert!(drawn(cx, "launcher") && drawn(cx, "save-template-panel"));
    assert!(codex_chosen(cx), "the launcher's draft stayed");
    assert!(helm.commands().is_empty(), "nothing was retried");
}

/// Tab to the launcher footer can scroll the name out of view. Read the open panel itself.
fn panel_name(cx: &mut VisualTestContext) -> String {
    crate::launcher::view_tests::read(cx, |launcher, _, cx| {
        launcher
            .save_panel_for_tests()
            .expect("Save as template is still open")
            .read(cx)
            .typed_name(cx)
            .to_string()
    })
}

/// The launcher's exits and the panel's own Cancel all discard the typed name. The name field
/// saves on Enter, so the checklist heading takes focus after skipping those exits.
#[gpui::test]
fn a_card_keeps_the_template_name(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    approvals::push(&mut helm, &[approvals::stop("a", "box")], &[]);
    settle(cx);
    click(cx, "launcher-save-template");
    assert!(panel_name_focused(cx));
    keys(cx, "m i n e");
    assert_eq!(panel_name(cx), "mine");
    for target in ["save-template-cancel", "launcher-cancel", "launcher-close"] {
        crate::launcher::replace_with_tests::tab_to_chip(cx, target);
        keys(cx, crate::actions::FOCUS_APPROVAL_CHORD);
        assert_eq!(focused_id(cx).as_deref(), Some("approval-a-from-copy"));
        if target == "launcher-close" {
            approvals::push(&mut helm, &[], &["a"]);
            settle(cx);
        } else {
            keys(cx, "escape");
        }
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("save-template-choices-heading")
        );
        keys(cx, "enter");
        assert_eq!(panel_name(cx), "mine");
        assert!(helm.commands().is_empty(), "no answer, save or launch");
    }
    crate::launcher::replace_with_tests::tab_to_chip(cx, "save-template-cancel");
    keys(cx, "enter");
    assert!(!drawn(cx, "save-template-panel"));
    assert!(search_focused(cx));
}

/// On Linux a mouse-down can blur the query before the release reaches Close. Give that
/// blur a whole frame. One click must hide just the results, the next just the panel,
/// and only the third can discard the first message. Exercise both results presentations.
#[gpui::test]
fn close_dismisses_one_part_of_the_launcher_per_click(cx: &mut TestAppContext) {
    for width in [800., 1400.] {
        let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
        cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(1400.)));
        settle(cx);
        crate::launcher::view_tests::click_in_body(cx, "launcher-prompt");
        assert!(test_support::focus_in(cx, "launcher-prompt"));
        keys(cx, "h i");
        assert_eq!(crate::launcher::view_tests::shown_draft(cx).prompt, "hi");
        click(cx, "launcher-save-template");
        assert!(panel_name_focused(cx));
        keys(cx, "m i n e");
        assert_eq!(panel_name(cx), "mine");
        click(cx, "launcher-search-row");
        assert!(search_focused(cx));
        keys(cx, "c o d");
        assert!(drawn(cx, "launcher-search-results"));
        test_support::show_next_frame(cx);
        let [press, release] = test_support::click_at(test_support::center(cx, "launcher-close"));
        cx.update(|window, cx| {
            window.dispatch_event(press, cx);
        });
        test_support::show_next_frame(cx);
        cx.update(|window, cx| {
            window.dispatch_event(release, cx);
        });
        settle(cx);
        assert!(!drawn(cx, "launcher-search-results"));
        assert_eq!(crate::launcher::view_tests::search_text(cx), "cod");
        assert_eq!(panel_name(cx), "mine");
        click(cx, "launcher-close");
        assert!(!drawn(cx, "save-template-panel"));
        assert_eq!(crate::launcher::view_tests::shown_draft(cx).prompt, "hi");
        assert!(search_focused(cx));
        click(cx, "launcher-close");
        assert!(!drawn(cx, "launcher"));
        assert!(helm.commands().is_empty());
    }
}

/// R-THAAP: "Escape returns to the launcher", and the old panel took the launcher's Escape first. Specified: Escape
/// with the panel open closes only the panel, the launcher and its Codex choice stay, and the next Escape closes the
/// launcher.
#[gpui::test]
fn escape_closes_the_panel_and_keeps_the_launcher(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    assert!(
        drawn(cx, "save-template-panel"),
        "the premise: the panel is open"
    );
    keys(cx, "escape");
    assert!(!drawn(cx, "save-template-panel"));
    assert!(drawn(cx, "launcher") && codex_chosen(cx));
    keys(cx, "escape");
    assert!(!drawn(cx, "launcher"));
}

/// Whether focus is in the open Save as template panel's name field. Shared with the dispatcher tests, whose shortcuts
/// must not reach a draft under the panel.
pub(super) fn panel_name_focused(cx: &mut VisualTestContext) -> bool {
    crate::launcher::view_tests::read(cx, |launcher, window, cx| {
        launcher
            .save_panel_for_tests()
            .is_some_and(|panel| panel.read(cx).name_focus(cx).is_focused(window))
    })
}

/// Leaving the panel without saving puts the user back where the launcher starts them, the search box, as the old panel
/// returned to the composer's search; focus left in a panel that is gone would leave the next key nowhere. Specified:
/// opening the panel puts focus in its name field; Escape closes it with focus in the search box; opened again, its
/// Cancel does the same.
#[gpui::test]
fn escape_or_cancel_puts_focus_back_in_the_search_box(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, codex_draft(), &[]);
    for leave in ["escape", "cancel"] {
        click(cx, "launcher-save-template");
        assert!(
            panel_name_focused(cx),
            "{leave}: the premise: the panel's name field holds focus"
        );
        if leave == "escape" {
            keys(cx, "escape");
        } else {
            click(cx, "save-template-cancel");
        }
        assert!(
            !drawn(cx, "save-template-panel"),
            "{leave}: the panel closed"
        );
        assert!(search_focused(cx), "{leave}: focus is in the search box");
    }
    assert!(
        drawn(cx, "launcher") && codex_chosen(cx),
        "the launcher stayed"
    );
}

/// The rest of the old "save as template handles body Escape before the launcher", which pressed Escape with focus on
/// the page body, outside the panel. The panel takes Escape from anywhere in the launcher so stepping out of it
/// does not discard the session draft. At 1100 by 560, the open panel scrolls in the body while the header stays
/// visible. Both Escape after Shift+Tab leaves the panel and Cancel inside it close the panel and return focus to
/// the pinned command field, preserving the draft's choice of Codex.
#[gpui::test]
fn escape_from_outside_the_panel_returns_focus_to_the_pinned_command_field(
    cx: &mut TestAppContext,
) {
    let (_helm, cx) = launcher_on(cx, codex_draft(), &[]);
    cx.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(560.)));
    settle(cx);
    let command = test_support::bounds(cx, "launcher-search-box");
    assert!(command.bottom() <= test_support::bounds(cx, "launcher-body").top());
    // The walks below are bounded by the launcher's few dozen stops, so each reaches its target or fails loudly.
    for _ in 0..40 {
        if test_support::focused_id(cx).as_deref() == Some("launcher-cancel") {
            break;
        }
        keys(cx, "tab");
    }
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("launcher-cancel"),
        "the premise: Tab crossed the whole body"
    );
    for leave in ["escape", "cancel"] {
        click(cx, "launcher-save-template");
        assert!(
            drawn(cx, "save-template-panel"),
            "{leave}: the panel opened"
        );
        assert!(
            test_support::bounds(cx, "launcher-search-box").bottom()
                <= test_support::bounds(cx, "launcher-body").top(),
            "{leave}: the header is above the open panel's scrolling body"
        );
        if leave == "escape" {
            keys(cx, "shift-tab");
            let panel = test_support::bounds(cx, "save-template-panel");
            let focused = test_support::frame(cx)
                .into_iter()
                .find(|node| node.flags.focused && node.element_id.is_some())
                .map(|node| node.bounds);
            assert!(
                focused.is_some_and(|at| at.bottom() <= panel.top()),
                "the premise: focus left the panel for a launcher control above it: {focused:?}"
            );
            keys(cx, "escape");
        } else {
            // Cancel sits below the fold, under the checklist, so it is reached as a keyboard user reaches it.
            for _ in 0..30 {
                if test_support::focused_id(cx).as_deref() == Some("save-template-cancel") {
                    break;
                }
                keys(cx, "tab");
            }
            assert_eq!(
                test_support::focused_id(cx).as_deref(),
                Some("save-template-cancel"),
                "the premise: Tab reached Cancel"
            );
            keys(cx, "enter");
        }
        assert!(
            !drawn(cx, "save-template-panel"),
            "{leave}: the panel closed"
        );
        assert!(
            drawn(cx, "launcher") && codex_chosen(cx),
            "{leave}: not New"
        );
        assert!(search_focused(cx), "{leave}: focus is in the search box");
        let command = test_support::bounds(cx, "launcher-search-box");
        assert!(command.bottom() <= test_support::bounds(cx, "launcher-body").top());
    }
    keys(cx, "escape");
    assert!(!drawn(cx, "launcher"));
}

/// R-V4P1S: a result that arrives after the user moved focus moves none. A save's refusal is such
/// a result, so it must leave focus where the user is: in the panel's name field if they stayed, in the launcher's
/// search box if they went there while the save was out (the old spec's "save as template refusal respects … focus").
/// Specified: a save refused with focus left in the name field keeps it there; a second save, with the search box
/// clicked while it is out, is refused with focus still in the search box. Both refusals show below the footer.
#[gpui::test]
fn a_refused_save_leaves_focus_where_the_user_put_it(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    assert!(
        panel_name_focused(cx),
        "the premise: focus stayed in the name field"
    );
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture template save refused"));
    assert!(
        panel_name_focused(cx),
        "the refusal kept focus in the name field"
    );

    keys(cx, "enter");
    let (id, method, path, _) = one(&mut helm);
    assert_eq!(
        (method, path.as_str()),
        (Method::Put, "/api/templates/my-codex")
    );
    click(cx, "launcher-search-box");
    assert!(
        search_focused(cx),
        "the premise: the user moved to the search box while the save was out"
    );
    helm.reply(id, 409, Some(json!("fixture template save refused again")));
    settle(cx);
    assert!(painted(cx).contains("fixture template save refused again"));
    assert!(
        search_focused(cx),
        "the refusal left focus where the user put it"
    );
    assert!(drawn(cx, "save-template-panel"), "the panel stays");
}

/// R-1Q5TH keeps agent approval cards usable over a dialog, so a user can answer one while Save as template's save is
/// out. The answer leaves focus where they were typing (R-EN4P4), and R-V4P1S says the save's refusal moves it no
/// more than the answer did: a next key that went to the card or to a launcher control would do something the user
/// didn't ask for. Specified: with the launcher open on a Codex draft and a stop request waiting, the save of
/// `my-codex` is out; a click on the card's Deny sends that answer with focus still in the panel's name field; with
/// the answer still out, the helm's refusal of the save is shown below the footer. Focus is in the name field then and
/// after the answer is accepted, the launcher and its panel stay, and nothing more is sent.
#[gpui::test]
fn a_refused_save_leaves_focus_alone_after_a_card_was_answered(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    // A click focuses the control it presses, as it does on Linux. Pinned because elsewhere no button takes focus from
    // a click, and the card's buttons leaving it alone would go untested.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    approvals::push(&mut helm, &[approvals::stop("a", "box")], &[]);
    settle(cx);
    // Past the answer bar's pause, which starts again whenever the waiting list changes, so the press answers.
    test_support::advance(cx, ARM_DELAY);
    // Moving the clock also lets the launcher's folder check go out; answered plainly, as `launcher_on` answers the
    // launcher's start-up commands, so the save's PUT is the next command.
    for sent in helm.commands() {
        helm.reply(sent.id, 200, None);
    }
    settle(cx);
    assert!(
        test_support::label(cx, "approval-a-answer-deny").is_some() && drawn(cx, "launcher"),
        "the premise: the card waits beside the open launcher"
    );
    click(cx, "launcher-save-template");
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    click(cx, "approval-a-answer-deny");
    let (answer, method, path, body) = one(&mut helm);
    assert_eq!(
        (method, path.as_str(), body),
        (
            Method::Post,
            "/api/approvals/a",
            json!({ "answer": "deny" })
        ),
        "the press answered the card"
    );
    assert!(
        panel_name_focused(cx),
        "answering the card left focus in the name field"
    );
    // The fake helm answers in command order, so the save, sent first, is refused while the answer is still out.
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture template save refused"));
    assert!(
        panel_name_focused(cx),
        "the refusal left focus in the name field"
    );
    assert!(drawn(cx, "launcher") && drawn(cx, "save-template-panel"));
    helm.reply(answer, 200, None);
    settle(cx);
    assert!(
        panel_name_focused(cx),
        "the accepted answer left focus in the name field"
    );
    assert!(helm.commands().is_empty(), "nothing more was sent");
}

/// What [`launcher_with_hosts`] answers a managed checkout's preview with: the helm's refusal when a fixed name's
/// folder is taken, which no renaming will fix.
const PREVIEW_REFUSAL: &str = "the checkout folder for review already exists";

/// Save as template captures the draft, not the checkout's preview, so it must work while the preview is refused (the
/// old github-checkouts "save as template keeps the fixed name", whose preview refused the fixed name's taken folder);
/// a template is how the user keeps a setup the helm cannot launch right now. Specified: with a managed checkout of
/// `acme/bar` chosen, the fixed session name `review`, and the preview refused with the helm's words, Save as template
/// opens, and Enter saves the repository and `review` as a fixed name.
#[gpui::test]
fn save_as_template_works_while_the_checkout_preview_is_refused(cx: &mut TestAppContext) {
    let mut draft = checkout_base_draft();
    draft.set_template_name_kind(TemplateNameKind::Fixed);
    let (mut helm, cx) = launcher_on(cx, draft, &[]);
    assert_eq!(
        test_support::label(cx, "launcher-preview-error").as_deref(),
        Some(PREVIEW_REFUSAL),
        "the premise: the preview is refused"
    );
    click(cx, "launcher-save-template");
    assert!(drawn(cx, "save-template-panel"), "the panel opened");
    let (_, body) = save_as(&mut helm, "web-review", cx);
    assert_eq!(body["destination"], json!({"github": "acme/bar"}));
    assert_eq!(body["name"], json!("review"));
    assert_eq!(body["name_kind"], json!("fixed"));
}

/// After Launch refuses a wrapper prefix that does not parse, Save as template gives its own reason on a plain line
/// and opens no panel. Both refusals appear in the footer, where a lingering "Not launched." would describe the
/// wrong action (R-169ME and launch-refusal.spec.ts, line 306 at the reference commit).
#[gpui::test]
fn a_wrapper_that_does_not_parse_refuses_on_a_plain_line(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.edit_wrapper("with-endpoint 'unclosed".into());
    let (_helm, cx) = launcher_on(cx, draft, &[]);
    click(cx, "launcher-launch");
    assert!(
        drawn(cx, "launcher-refusal"),
        "the premise: Launch was refused"
    );
    assert!(painted(cx).contains("Not launched. Correct the wrapper prefix before launching"));
    click(cx, "launcher-save-template");
    assert!(!drawn(cx, "save-template-panel"));
    assert!(
        !drawn(cx, "launcher-refusal"),
        "the launch alert was replaced"
    );
    // The wrapper field also explains the parse error. Read the footer's own text to check this action's refusal.
    let frame = test_support::frame(cx);
    let refusal = "launcher-save-template-refusal";
    assert!(
        texts_within(&frame, refusal).iter().any(|line| {
            !line.visible_bounds.is_empty() && line.text.starts_with("Invalid wrapper prefix:")
        }),
        "Save as template paints its own wrapper error"
    );
    assert!(!painted(cx).contains("Not launched."));
}

/// Command saves project only the visible tab's choices. An unfinished wrapper on the Agent tab must not prevent
/// saving an independent command draft (launcher-tabs.spec's dormant invalid wrapper case).
#[gpui::test]
fn a_dormant_invalid_wrapper_does_not_block_saving_a_command_template(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.edit_wrapper("with-endpoint 'unfinished".into());
    draft.choose_tab(Tab::Command);
    draft.edit_command("printf hello".into());
    let (mut helm, cx) = launcher_on(cx, draft, &[]);
    let shown = crate::launcher::view_tests::shown_draft(cx);
    assert_eq!(shown.tab, Tab::Command);
    assert!(farhelm_proto::split_wrapper_prefix(&shown.agent.wrapper).is_err());
    click(cx, "launcher-save-template");
    assert!(
        drawn(cx, "save-template-panel"),
        "the visible command can be saved"
    );
    assert!(drawn(cx, "save-template-field-command"));
    assert!(!drawn(cx, "save-template-field-wrapper"));
    let (_, body) = save_as(&mut helm, "command-only", cx);
    assert_eq!(body["command"], json!("printf hello"));
    assert!(
        body.get("wrapper_prefix").is_none(),
        "the hidden wrapper is not part of the save"
    );
}

/// R-MRGZF: Replace with does not offer Save as template. Specified: Replace with's footer has no Save as template.
#[gpui::test]
fn replace_with_offers_no_save_as_template(cx: &mut TestAppContext) {
    let row: SessionRow = serde_json::from_value(test_support::session_entry("s1").value).unwrap();
    let replace = LaunchDraft::replace_with("s1", &row.info, Some(1));
    let (_helm, window) = launcher_on(cx, replace, &[]);
    assert!(
        drawn(window, "launcher"),
        "the premise: the launcher is open"
    );
    assert!(!drawn(window, "launcher-save-template"));
}

/// The old footer left Save as template out on a host a disposable environment owns, whose identity names the
/// environment rather than a place a later launch can go. Specified: a launcher on host11, an environment's host, has
/// no Save as template.
#[gpui::test]
fn an_environments_host_offers_no_save_as_template(cx: &mut TestAppContext) {
    let draft = LaunchDraft::new(Some(11), "~".into(), None);
    let (_helm, window) = launcher_with_hosts(cx, draft, &[], &[0, 10], json!([]));
    assert!(
        drawn(window, "launcher"),
        "the premise: the launcher is open"
    );
    assert!(!drawn(window, "launcher-save-template"));
}

/// The words the open panel draws in its Host row, without the marks that isolate host text; empty when it has none.
fn host_row_words(cx: &mut VisualTestContext) -> String {
    texts_within(&test_support::frame(cx), "save-template-value-host")
        .iter()
        .flat_map(|line| line.text.chars())
        .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
        .collect()
}

/// R-MRGZF, R-0ZDVS: a launch into a new environment offers Save as template like any other, so a sandbox or container
/// set up once in the launcher does not have to be built again in the Templates dialog. The old footer hid it there.
/// Specified: a launcher on host1 whose draft is in a new container of `web` there offers it; the panel names the
/// environment as the footer does and offers no folder; saving stores the recipe and place and no host.
#[gpui::test]
fn a_new_environments_launch_saves_its_recipe_and_place(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, container_draft(), &[]);
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).target,
        Some(container("web")),
        "the premise: the launcher's draft is in a new container"
    );
    click(cx, "launcher-save-template");
    assert_eq!(host_row_words(cx), "web container on host1");
    assert!(!drawn(cx, "save-template-choice-destination"));
    let checkbox = test_support::center(cx, "save-template-field-host");
    cx.simulate_mouse_move(checkbox, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    let help = cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
    assert_eq!(
        help.map(|shown| shown.text.to_string()).as_deref(),
        Some("Keep this new container in the template"),
        "a host is never what is kept (R-0ZDVS)"
    );
    let (_, body) = save_as(&mut helm, "web-box", cx);
    assert_eq!(
        body["target"],
        serde_json::to_value(container("web")).unwrap()
    );
    assert_eq!((body.get("host"), body.get("destination")), (None, None));
}

/// R-0ZDVS: a place that can't be saved is left out with an explanation, or the user would save a template that goes
/// nowhere in particular and learn of it only when using it. Specified: with New sandbox chosen and no recipe, the
/// panel has no Host row and says to choose one; on a host whose identity no longer matches it has no Host row either, says
/// that the host isn't set up or verified, and saves a template without a host. No host to save means no warning
/// about saving it with a folder, even one from a different installation.
#[gpui::test]
fn the_panel_says_why_a_place_is_left_out(cx: &mut TestAppContext) {
    const UNVERIFIED: &str =
        "This host isn't set up or verified yet, so it can't be saved in a template.";
    let mut app = cx.new_app();
    let mut draft = codex_draft();
    pick(&mut draft, sandbox(""));
    let (_helm, no_recipe) = launcher_on(&mut app, draft, &[]);
    click(no_recipe, "launcher-save-template");
    assert!(
        drawn(no_recipe, "save-template-panel"),
        "the premise: the panel is open"
    );
    assert!(!drawn(no_recipe, "save-template-choice-host"));
    assert!(drawn(no_recipe, "save-template-host-omitted"));
    let shown = painted(no_recipe);
    assert!(shown.contains("Choose a recipe to save the new sandbox in the template."));

    // The host fixture's fifth host, host5, reported another identity than the one recorded for it.
    let mut draft = codex_draft();
    draft.choose_host(5, "~".into());
    draft.take_history_folder(
        "/work".into(),
        Install {
            host: 5,
            identity: Some("previous-installation".into()),
        },
    );
    let (mut helm, cx) = launcher_with_hosts(cx, draft, &[], &[0, 4], json!([]));
    assert_eq!(
        crate::launcher::view_tests::shown_draft(cx).host,
        Some(5),
        "the premise: the launcher is on the host that can't be saved"
    );
    click(cx, "launcher-save-template");
    assert!(!drawn(cx, "save-template-choice-host"));
    assert!(drawn(cx, "save-template-host-omitted"));
    assert!(painted(cx).contains(UNVERIFIED));
    assert!(!drawn(cx, "save-template-folder-warning"));
    let (_, body) = save_as(&mut helm, "kept", cx);
    assert_eq!((body.get("host"), body.get("target")), (None, None));
}

/// A remembered YOLO looks like a value to save even while unchecked. Explain the two launch paths
/// before the user decides, and verify that checking the box actually pins that mode.
#[gpui::test]
fn approvals_explains_the_omission_and_saves_the_mode_on_request(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    assert!(painted(cx).contains("Unchecked leaves the mode unspecified."));
    let checkbox = test_support::center(cx, "save-template-field-permissions");
    cx.simulate_mouse_move(checkbox, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    let help = cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
    let text = help.expect("Approvals hover help").text.to_string();
    assert!(text.contains("doesn't set an approval mode (such as Guarded or YOLO)"));
    assert!(text.contains("session launcher keeps the mode shown"));
    assert!(text.contains("by name or shortcut uses the agent's default"));
    // Waiting for the tooltip also lets New check the folder. Count the save separately.
    for request in helm.commands() {
        assert_eq!(request.path, "/api/browse-directory");
    }
    click(cx, "save-template-field-permissions");
    let (_, body) = save_as(&mut helm, "explicit", cx);
    assert_eq!(body["permissions"], "yolo");
}

/// The panel's own controls decide what is saved: R-0ZDVS, "A saved template contains exactly the checked fields",
/// and the session-name row "offers base or fixed name" (R-XHRZ4). Specified: with Codex and a typed name, unchecking
/// Agent type and choosing Fixed name saves the launch kind and the name as fixed, without the agent type.
#[gpui::test]
fn unchecking_a_field_and_choosing_fixed_change_what_is_saved(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    draft.edit_name("review".into());
    let (mut helm, cx) = launcher_on(cx, draft, &[]);
    click(cx, "launcher-save-template");
    click(cx, "save-template-field-agent");
    click(cx, "save-template-name-kind-Fixed name");
    let (_, body) = save_as(&mut helm, "kept", cx);
    assert_eq!(
        body,
        json!({"kind": "agent", "name": "review", "name_kind": "fixed"})
    );
}

/// The panel opens at the end of the launcher's body, below the fold in the app's default window; the name field it
/// focuses must be on screen to type into. Specified: at 1100 by 760, opening the panel scrolls the body so the name
/// field shows above the pinned footer, with focus in it. (The old app's WebKit `focus()` centered the field and so
/// showed part of the checklist too; the parity file records the difference.)
#[gpui::test]
fn opening_the_panel_brings_its_name_field_into_view(cx: &mut TestAppContext) {
    let (_helm, cx) = launcher_on(cx, codex_draft(), &[]);
    cx.simulate_resize(gpui::size(gpui::px(1100.), gpui::px(760.)));
    settle(cx);
    let before = test_support::bounds(cx, "launcher-folder-row");
    click(cx, "launcher-save-template");
    settle(cx);
    assert!(
        test_support::bounds(cx, "launcher-folder-row").top() < before.top(),
        "the premise: the panel opened below the fold, so the body scrolled"
    );
    let footer = test_support::bounds(cx, "launcher-cancel");
    let field = test_support::bounds(cx, "save-template-name");
    assert!(
        field.bottom() <= footer.top() && field.top() >= gpui::px(0.),
        "{field:?} above {footer:?}"
    );
    cx.simulate_input("typed");
    assert!(painted(cx).contains("typed"), "focus is in the name field");
}

/// A node still has bounds when clipped by a scroll region. Keep the visible part too so an
/// offscreen refusal can't pass just because it was laid out.
fn launcher_node(cx: &mut VisualTestContext, id: &str) -> gpui::DriverNode {
    test_support::frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("{id} was not drawn"))
}

/// The pinned message is fully readable and leaves the focused field clear of the taller footer.
fn check_feedback(cx: &mut VisualTestContext, id: &str, role: Role, words: &str) {
    let message = launcher_node(cx, id);
    let notices = test_support::bounds(cx, "launcher-notices");
    let footer = test_support::bounds(cx, "launcher-cancel");
    assert_eq!(message.role, Some(role));
    assert!(
        message.label.as_deref().unwrap().contains(words),
        "{:?}",
        message.label
    );
    assert!(!message.bounds.is_empty());
    assert_eq!(message.visible_bounds, message.bounds, "{id}");
    assert!(footer.bottom() <= notices.top() && notices.top() <= message.bounds.top());
    assert!(message.bounds.bottom() <= notices.bottom());
    assert!(panel_name_focused(cx));
    let name = launcher_node(cx, "save-template-name");
    assert_eq!(name.visible_bounds, name.bounds, "name field clipped");
    assert!(name.bounds.bottom() <= footer.top());
}

/// Enter in the newly opened panel used to put the refusal at the far end of the checklist.
/// At the default size the local error, pending write and helm error must each appear without
/// scrolling to Save or obscuring the name the user can correct. Editing the checklist clears the error.
#[test]
fn save_feedback_stays_in_view() {
    with_real_text_system(|cx| {
        let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
        cx.simulate_resize(size(px(1100.), px(760.)));
        settle(cx);
        click(cx, "launcher-save-template");
        assert!(panel_name_focused(cx));
        assert!(
            test_support::bounds(cx, "save-template-save").top()
                > test_support::bounds(cx, "launcher-body").bottom()
        );
        cx.simulate_input("bad name");
        keys(cx, "enter");
        assert!(helm.commands().is_empty());
        check_feedback(
            cx,
            "save-template-error",
            Role::Alert,
            "cannot contain whitespace",
        );

        cx.update(|window, cx| window.dispatch_action(EditCommand::SelectAll.action(), cx));
        cx.simulate_input("good");
        keys(cx, "enter");
        let (id, method, path, _) = one(&mut helm);
        assert_eq!(
            (method, path.as_str()),
            (Method::Put, "/api/templates/good")
        );
        check_feedback(cx, "save-template-saving", Role::Status, "Saving…");
        helm.reply(id, 409, Some(json!("fixture template save refused")));
        settle(cx);
        check_feedback(
            cx,
            "save-template-error",
            Role::Alert,
            "fixture template save refused",
        );
        crate::launcher::replace_with_tests::tab_to_chip(cx, "save-template-field-agent");
        keys(cx, "space");
        assert!(!drawn(cx, "save-template-error"));
    });
}

/// Wheel to the end so the name keeps focus for Enter. A redraw must respect that scroll even
/// when there's an earlier save message at the top.
fn scroll_to_launch_failure_end(cx: &mut VisualTestContext) {
    let position = test_support::center(cx, "launcher-notices");
    cx.simulate_mouse_move(position, None, gpui::Modifiers::none());
    cx.simulate_event(gpui::ScrollEvent {
        position,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-5000.))),
        ..Default::default()
    });
    test_support::redraw(cx);
    let failure = launcher_node(cx, "launcher-refusal");
    assert!(failure.visible_bounds.top() > failure.bounds.top());
    assert_eq!(failure.visible_bounds.bottom(), failure.bounds.bottom());
    assert!(panel_name_focused(cx));
}

/// A failed Restart with leaves both the working-agent warning and a long failure beside
/// the actions. Even in the smallest window, each refusal must reveal itself once, including
/// another Enter with the same invalid name after scrolling back to read the failure.
#[test]
fn save_feedback_reveals_once_over_scrolled_launch_messages() {
    for viewport in [size(px(1100.), px(760.)), crate::bootstrap::MIN_WINDOW_SIZE] {
        with_real_text_system(|cx| {
            let source = agent_session(LaunchHarness::Codex, Some(LaunchPermission::Yolo));
            let mut sessions =
                listing(&["a"], &[session("a").host(1).launch(json!(source.launch))]);
            sessions.entries[0].value["host_identity"] = json!("identity1");
            let main = test_support::open_main(
                cx,
                vec![
                    sessions,
                    crate::launcher::view_tests::fixture_hosts(&[0]),
                    preferences(&[], None),
                    templates_state(&[], Availability::Available),
                ],
            );
            let (mut helm, cx) = (main.helm, main.cx);
            cx.simulate_resize(viewport);
            settle(cx);
            assert!(
                cx.update(|window, cx| crate::launcher::entry::open_restart_with("a", window, cx))
            );
            edit_draft(cx, |draft| {
                draft.choose_permissions(Some(LaunchPermission::Guarded))
            });
            let restart =
                crate::launcher::launch_tests::press(&mut helm, cx, "/api/sessions/a/restart");
            helm.reply(
                restart.id,
                409,
                Some(json!("The folder could not be prepared. ".repeat(30))),
            );
            settle(cx);
            click(cx, "launcher-save-template");
            assert!(panel_name_focused(cx));
            cx.simulate_input("bad name");
            settle(cx);
            assert!(drawn(cx, "launcher-source-warning"));
            assert!(drawn(cx, "launcher-refusal"));
            for _ in 0..2 {
                scroll_to_launch_failure_end(cx);
                keys(cx, "enter");
                check_feedback(
                    cx,
                    "save-template-error",
                    Role::Alert,
                    "cannot contain whitespace",
                );
                let message = launcher_node(cx, "save-template-error");
                assert!(
                    message.bounds.bottom()
                        <= test_support::bounds(cx, "launcher-source-warning").top()
                );
            }
        });
    }
}

/// R-V4P1S: "Once the user has moved on, a later result moves no focus, opens no dialog", closing its own subject
/// being the one thing a completion still does. The old launcher opened Templates whatever the user did meanwhile;
/// here a press while the save is out keeps Templates closed. Specified: after a click during the save, its success
/// closes the launcher and opens no dialog.
#[gpui::test]
fn a_save_the_user_moved_on_from_opens_no_dialog(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    // A click inside Farhelm while the save is out: the user has moved on.
    click(cx, "save-template-name");
    let saved = template("my-codex", TemplateFields::default());
    push(&mut helm, &[saved], Availability::Available, cx);
    helm.reply(id, 200, None);
    settle(cx);
    assert!(!drawn(cx, "launcher"), "the launcher closed");
    assert!(!test_support::any_open(cx), "no Templates dialog opened");
}

/// Cancel and the header Close do nothing while the save is out, and they must look it, as the old launcher disabled
/// Cancel then: a live-looking button that silently refuses misleads. Specified: before the save both take a click;
/// while the PUT is in flight neither does, Cancel staying focusable as a busy button does (the frame draws its Close
/// unavailable instead).
#[gpui::test]
fn cancel_and_close_are_drawn_busy_during_the_save(cx: &mut TestAppContext) {
    let (mut helm, cx) = launcher_on(cx, codex_draft(), &[]);
    click(cx, "launcher-save-template");
    for id in ["launcher-cancel", "launcher-close"] {
        assert!(
            launcher_node(cx, id).flags.click,
            "the premise: {id} takes a click"
        );
    }
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    let cancel = launcher_node(cx, "launcher-cancel");
    assert!(
        cancel.flags.focusable && !cancel.flags.click,
        "Cancel is busy"
    );
    assert!(
        !launcher_node(cx, "launcher-close").flags.click,
        "Close is unavailable"
    );
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
}

// ---- A template base in a managed checkout, and Launch during the save --------------------------------------------

/// New on host 1 with a managed checkout of `acme/bar` chosen and `review` as the session name, set by a launch
/// template as a base name, as template application sets it.
fn checkout_base_draft() -> LaunchDraft {
    let mut draft = LaunchDraft::new(Some(1), "~".into(), None);
    draft.choose_repository(farhelm_proto::parse_github_repo("acme/bar").unwrap());
    draft.edit_name("review".into());
    draft.set_template_name_kind(TemplateNameKind::Base);
    draft
}

/// R-XHRZ4: "a base is saved as its original text, never the numbered name" the launcher displays (the old
/// github-checkouts "save as template keeps the unnumbered base"). Saving `review-2` would make every later session
/// from the template start one number further on. Specified: with the helm having answered `review` as taken, so the
/// Name field shows `review-2`, Save as template offers the name checked, its row showing `review`, and with the
/// panel's default kind saves `review` as a base name (no `name_kind`), with the repository.
#[test]
fn save_as_template_keeps_the_unnumbered_base_after_the_name_moved_on() {
    let mut draft = checkout_base_draft();
    let title = draft.checkout_title();
    assert!(
        draft.advance_checkout_name(&title),
        "the premise: the base name moves on"
    );
    assert_eq!(
        draft.shown_name(),
        "review-2",
        "the premise: the field shows the numbered name"
    );
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert!(
        candidate.checked.contains(&Field::Name),
        "the name is checked"
    );
    assert_eq!(
        choice_text(Field::Name, &candidate.fields).as_deref(),
        Some("review"),
        "its row shows the base"
    );
    let saved =
        serde_json::to_value(candidate.selected(&candidate.checked, candidate.fields.name_kind))
            .unwrap();
    assert_eq!(saved["name"], json!("review"));
    assert_eq!(saved.get("name_kind"), None, "a base name");
    assert_eq!(saved["destination"], json!({"github": "acme/bar"}));
}

/// R-XHRZ4 again, for the name nobody typed: a Clone into its source's repository starts on `<title>-clone`, and the
/// number a taken folder adds is no part of that name either. Specified: with `source-clone` taken, so the Name field
/// shows `source-clone-2`, Save as template offers `source-clone`, unchecked, as a base name.
#[test]
fn a_clones_default_name_is_offered_without_its_number() {
    let row: SessionRow = serde_json::from_value(test_support::session_entry("s1").value).unwrap();
    let mut info = row.info;
    assert!(
        info.working_copy.is_some(),
        "the premise: a session in a managed checkout"
    );
    info.title = "source".into();
    let mut draft = LaunchDraft::clone_of(&info, Some(1));
    let title = draft.checkout_title();
    assert!(
        draft.advance_checkout_name(&title),
        "the premise: the default name moves on"
    );
    assert_eq!(draft.shown_name(), "source-clone-2", "the premise");
    let candidate = Candidate::from_draft(&draft, &hosts());
    assert_eq!(candidate.fields.name.as_deref(), Some("source-clone"));
    assert_eq!(candidate.fields.name_kind, None, "a base name");
    assert!(!candidate.checked.contains(&Field::Name));
}

/// While Save as template's panel is open the launcher holds its Launch: a press is refused with "Finish or cancel
/// saving the template before launching", since a launch beside the panel would start a session the user had not
/// finished choosing to keep (the launcher's `TEMPLATE_PANEL_OPEN`). The old launcher marked Launch unavailable
/// (`aria-disabled`) during the save while it kept focus, and its "save as template refusal respects launch focus"
/// case checked that the refusal left focus there. Specified: a Codex draft with Guarded chosen, which Launch would
/// start at once with the panel closed, with the save of `my-codex` out: a click on Launch sends nothing, says the
/// panel's refusal, and leaves focus on Launch; the helm's refusal of the save is shown and focus is still on Launch,
/// with no create sent.
#[gpui::test]
fn launch_sends_nothing_while_the_save_is_out_and_keeps_its_focus(cx: &mut TestAppContext) {
    let mut draft = codex_draft();
    // Guarded, so no YOLO question can be what stops the press.
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    let (mut helm, cx) = launcher_on(cx, draft, &[]);
    // A click focuses the button it presses, as it does on Linux; pinned so the premise holds on every platform.
    cx.update(|_, cx| crate::focus::set_click_focuses_controls(true, cx));
    click(cx, "launcher-save-template");
    let (id, _) = save_as(&mut helm, "my-codex", cx);
    click(cx, "launcher-launch");
    assert!(helm.commands().is_empty(), "Launch sent no create");
    assert!(
        painted(cx).contains("Finish or cancel saving the template before launching"),
        "the panel's refusal stopped the press: {}",
        painted(cx)
    );
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("launcher-launch"),
        "focus is on Launch"
    );
    helm.reply(id, 409, Some(json!("fixture template save refused")));
    settle(cx);
    assert!(painted(cx).contains("fixture template save refused"));
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("launcher-launch"),
        "the refusal left focus on Launch"
    );
    assert!(helm.commands().is_empty(), "and nothing was launched");
}
