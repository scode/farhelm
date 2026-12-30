//! Tests of a launch into a new container in the real main view over the helm client's fake, from its press to what
//! the run it is accepted onto ends in. The launcher opens on a draft already in a container of `web` on host1, as
//! the draft's Runs on edit leaves it; the switch that makes that edit is `environment_view_tests`'s.
//!
//! The helm answers an environment create 202 with `{host_id, run_id}` once it admits the launch, and the outcome
//! arrives on that run in the pushed host progress (R-74FT7). So every launch here is answered
//! in that order: the run pushed (the channel pushes what a command changed before its reply), the 202, then the run's
//! end, and for a completed run the read of the new host's sessions. The first host is 99, the run `r1`.
//! The test with two waiting forms gives the second its own host and run.
//!
//! The fleet is the helm's pinned fixture's first three hosts: host1 (connected, Podman usable), host2 (Podman not
//! installed) and host3 (no Podman check); the catalog holds `web`, on managed Ubuntu, which a container runs.

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::tensorlake::Settings;
use farhelm_proto::ui_channel::{
    Collection, CollectionChanges, CollectionState, HostView, KeyedEntry, Preferences,
};
use farhelm_proto::{LaunchTarget, Place, ProviderKind};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::draft::{LaunchDraft, RunsOn};
use super::environment_tests::recipe_json;
use super::launch_tests::command_draft;
use super::view::open;
use super::view_tests::{fixture_hosts, name_of, read, shown_refusal};
use crate::focus::Mark;
use crate::local_state;
use crate::main_view::MainView;
use crate::notices::{self, Notice};
use crate::session_list::tests::{listing, preferences_state, session};
use crate::test_support::{self, any_open, keys, meta, settle, started};

/// The new environment's host, which the helm registers as it admits the launch.
pub(super) const NEW_HOST: i64 = 99;
/// The run the launch's outcome lands on.
pub(super) const RUN: &str = "r1";

/// The pushed catalog holding `web`.
pub(crate) fn catalog() -> CollectionState {
    CollectionState {
        collection: Collection::Recipes,
        meta: meta(&["web"]),
        entries: vec![KeyedEntry {
            key: "web".into(),
            value: recipe_json("web", json!({ "kind": "tensorlake_ubuntu" })),
        }],
    }
}

/// Host progress with no run, as a helm that has run nothing pushes it.
pub(super) fn no_runs() -> CollectionState {
    CollectionState {
        collection: Collection::HostProgress,
        meta: meta(&[]),
        entries: Vec::new(),
    }
}

/// The launch's run on [`NEW_HOST`] as the helm lists it: `status` ("running", "completed" or "failed"), with one
/// step running while it runs, `message` as its reason, and `unknown` as its marker for an outcome the helm cannot
/// vouch for.
fn run(status: &str, message: Option<&str>, unknown: bool) -> Value {
    let step = if status == "running" {
        "running"
    } else {
        "completed"
    };
    json!({
        "host_id": NEW_HOST,
        "run_id": RUN,
        "operation": "add",
        "status": status,
        "steps": [{
            "step": "prepare",
            "name": "Preparing web on host1…",
            "paths": [],
            "explanation": null,
            "status": step,
            "message": null,
        }],
        "message": message,
        "outcome_unknown": unknown,
    })
}

/// Push host progress as holding `run` alone, under its host.
pub(super) fn push_run(helm: &mut FakeHelm, cx: &mut VisualTestContext, run: Value) {
    let key = HostView::key(run["host_id"].as_i64().expect("a host for this run"));
    helm.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[key.as_str()]),
        upsert: vec![KeyedEntry { key, value: run }],
        remove: Vec::new(),
    });
    settle(cx);
}

/// Push host progress with the launch's run gone.
fn drop_run(helm: &mut FakeHelm, cx: &mut VisualTestContext) {
    helm.push(CollectionChanges {
        collection: Collection::HostProgress,
        meta: meta(&[]),
        upsert: Vec::new(),
        remove: vec![HostView::key(NEW_HOST)],
    });
    settle(cx);
}

/// The real main view over the fake helm with the fixture's three hosts, session `a`, `preferences`, the catalog and
/// no runs, and the launcher opened on `draft`.
pub(super) fn window_with(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    hosts: CollectionState,
    preferences: Preferences,
) -> (FakeHelm, &mut VisualTestContext) {
    window_with_more(cx, draft, hosts, preferences, Vec::new())
}

/// [`window_with`], with `more` collections in the helm's first snapshot: the store ignores a push to a collection
/// that snapshot did not install, so a test that pushes one (the recipe places) must list it here first. A recipe
/// catalog among them takes the place of [`catalog`] (New sandbox's tests need built recipes).
pub(super) fn window_with_more(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    hosts: CollectionState,
    preferences: Preferences,
    mut more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    if !more
        .iter()
        .any(|state| state.collection == Collection::Recipes)
    {
        more.push(catalog());
    }
    window_with_only(cx, draft, hosts, preferences, more)
}

/// [`window_with_more`] with no recipe catalog unless `more` has one, as before the helm has sent it.
pub(super) fn window_with_only(
    cx: &mut TestAppContext,
    draft: LaunchDraft,
    hosts: CollectionState,
    preferences: Preferences,
    more: Vec<CollectionState>,
) -> (FakeHelm, &mut VisualTestContext) {
    let (mut helm, _connection) = started(cx);
    let mut snapshot = vec![
        listing(&["a"], &[session("a")]),
        hosts,
        preferences_state(preferences),
        no_runs(),
    ];
    snapshot.extend(more);
    helm.connect(snapshot);
    cx.run_until_parked();
    let (_, window) = test_support::open_view(cx, MainView::new);
    window.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(
            open(draft, &mark, window, cx).is_some(),
            "the launcher opened"
        );
    });
    settle(window);
    (helm, window)
}

/// [`command_draft`] in a new container of `web` on host1, as New container's segment enters it.
pub(crate) fn container_draft() -> LaunchDraft {
    let mut draft = command_draft();
    draft.choose_runs_on(
        RunsOn::New(ProviderKind::Podman),
        Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::PodmanHost(1),
        }),
    );
    draft
}

/// The preferences every window here starts with: the Welcome card seen, no container host remembered.
pub(super) fn plain_preferences() -> Preferences {
    Preferences {
        welcome_seen: Some(true),
        ..Preferences::default()
    }
}

/// [`window_with`] on [`container_draft`], host1 to host3 and [`plain_preferences`].
fn window(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    window_with(
        cx,
        container_draft(),
        fixture_hosts(&[0, 1, 2]),
        plain_preferences(),
    )
}

/// Answer every command the window sent (an empty catalog for `launch-catalog`, an empty history, nothing for the rest)
/// round after round, except those `keep` picks, which are returned unanswered.
pub(crate) fn answer_except(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    keep: impl Fn(&FakeCommand) -> bool,
) -> Vec<FakeCommand> {
    answer_with(helm, cx, None, keep)
}

/// [`answer_except`], with the Tensorlake account read answered with `account`; with `None` it gets no body, so the
/// launcher holds the account as unreadable, which no container test here depends on.
pub(crate) fn answer_with(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    account: Option<&Settings>,
    keep: impl Fn(&FakeCommand) -> bool,
) -> Vec<FakeCommand> {
    answer_reads(helm, cx, account, None, keep)
}

/// [`answer_except`] until the launcher reads the Tensorlake account, then hold that read and return it, for a test
/// that leaves it out or fails it. The fake answers in order, so every later command stays unanswered too.
pub(super) fn hold_account_read(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    let held = std::cell::Cell::new(false);
    let mut kept = answer_except(helm, cx, |command| {
        held.set(held.get() || command.path == "/api/tensorlake");
        held.get()
    });
    assert!(held.get(), "the launcher reads the account as it opens");
    kept.remove(0)
}

/// [`answer_with`], with the helm's history of launches into new environments answered with `environments`; with
/// `None` it gets no body, so the launcher offers none of them.
pub(crate) fn answer_reads(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    account: Option<&Settings>,
    environments: Option<&Value>,
    keep: impl Fn(&FakeCommand) -> bool,
) -> Vec<FakeCommand> {
    let mut kept = Vec::new();
    loop {
        cx.run_until_parked();
        let mut answered = false;
        for command in helm.commands() {
            if keep(&command) {
                kept.push(command);
                continue;
            }
            let body = if command.path == "/api/tensorlake" {
                account.map(|account| serde_json::to_value(account).unwrap())
            } else if command.path.ends_with("launch-catalog")
                || command.path == "/api/github-repositories"
            {
                Some(json!([]))
            } else if command.path == "/api/environment-launch-history" {
                environments.cloned()
            } else if command.path.starts_with("/api/launch-history") {
                Some(json!({ "launches": [], "folders": [], "checkout_config_revision": 1 }))
            } else {
                None
            };
            helm.reply(command.id, 200, body);
            answered = true;
        }
        settle(cx);
        if !answered {
            return kept;
        }
    }
}

/// Press Launch on the container draft and return the one environment create it sent, the launcher hidden.
fn launch_container(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    answer_except(helm, cx, |_| false);
    test_support::click(cx, "launcher-launch");
    let sent = answer_except(helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    let [create] = &sent[..] else {
        panic!("one press sent one environment create, not {sent:?}");
    };
    assert!(!any_open(cx), "the launcher hid while its create is out");
    create.clone()
}

/// The run pushed, then the create answered 202 naming it, as the helm admits a launch.
fn accept(helm: &mut FakeHelm, cx: &mut VisualTestContext, create: &FakeCommand) {
    push_run(helm, cx, run("running", None, false));
    helm.reply(
        create.id,
        202,
        Some(json!({ "host_id": NEW_HOST, "run_id": RUN })),
    );
    settle(cx);
}

/// The run completed, with session `key` made on the new host: the helm lists it, and the window's read of the host's
/// sessions, sent once although the store changes again while it is out, is answered with it.
fn complete(helm: &mut FakeHelm, cx: &mut VisualTestContext, key: &'static str) {
    let rows = [session("a"), session(key)];
    helm.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: listing(&["a", key], &rows).meta,
        upsert: rows.iter().map(|row| row.entry()).collect(),
        remove: Vec::new(),
    });
    push_run(helm, cx, run("completed", None, false));
    // Another store change while the read is out must not send a second one (`RunWait::reading`).
    push_run(helm, cx, run("completed", None, false));
    let host = format!("/api/sessions?host={NEW_HOST}");
    let reads = answer_except(helm, cx, |command| command.path == host);
    let [read] = &reads[..] else {
        panic!("the completed run's host was read once, not {reads:?}");
    };
    helm.reply(
        read.id,
        200,
        Some(json!({ "sessions": [session(key).entry().value], "total": 1, "truncated": false })),
    );
    settle(cx);
}

/// The session the window has selected.
fn selected(cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|_, cx| local_state::selected(cx))
}

/// Whether the launcher counts as busy for New and for the host registry's changes.
fn busy(cx: &mut VisualTestContext) -> bool {
    cx.update(|_, cx| super::launch::busy(cx))
}

// ---- Launching ------------------------------------------------------------------------------------------------------

/// R-55JHY: a recipe launch has its own route and never falls through to the
/// ordinary create. Specified: the press sends one `POST /api/environment-sessions` naming `web` on host1's place,
/// unconfirmed, with a create in `~` naming no host.
#[gpui::test]
fn a_new_container_sends_one_environment_create(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    let body = create.body.expect("a create carries a body");
    assert_eq!(body["recipe"], json!("web"));
    assert_eq!(body["place"], json!({ "kind": "podman_host", "host": 1 }));
    assert_eq!(body["confirmed"], json!(false));
    assert_eq!(body["request"]["cwd"], json!("~"));
    assert_eq!(body["request"]["host"], Value::Null);
}

/// The session pane's New-as-focus-home relies on the session opening from the pushed outcome, never from the 202, and
/// R-C6E1B's "A successful New or Clone opens its session only while ... the user has pressed no key" applies to the
/// whole create. Specified: after the 202 nothing opens and the launcher stays busy; once the run completes and the new
/// host's session `b` is read, `b` opens, as an ordinary create's reply opens its session.
#[gpui::test]
fn a_completed_run_opens_its_session_only_then(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    assert!(
        busy(cx),
        "the 202 settled nothing: the launch is still in flight"
    );
    assert!(!any_open(cx));
    complete(&mut helm, cx, "b");
    assert_eq!(
        selected(cx).as_deref(),
        Some("b"),
        "the run's session opened"
    );
    assert!(!busy(cx), "and the launch is over");
}

/// A host filter can exclude the new session from every push. The launcher's
/// separate read can still report a failed launch. A newer ordinary row, even
/// one since filtered away, must take precedence over that delayed reply.
#[gpui::test]
fn a_failed_launch_can_be_known_only_from_the_environment_read(cx: &mut TestAppContext) {
    check_launch_read(cx, OrdinaryRow::Never);
}

/// A delayed failure must not revive a Copy offer the listing has already retired.
#[gpui::test]
fn a_hidden_ordinary_row_supersedes_the_failed_environment_read(cx: &mut TestAppContext) {
    check_launch_read(cx, OrdinaryRow::AfterReadStarts);
}

/// Removing a row can happen after the read starts even though the status
/// in that row predates it. The removal supplies no fresh delivery evidence.
#[gpui::test]
fn filtering_an_older_row_does_not_override_the_environment_read(cx: &mut TestAppContext) {
    check_launch_read(cx, OrdinaryRow::BeforeReadStarts);
}

/// A complete list can prove deletion after a filter already removed the
/// row. The delayed lookup must not revive a warning for an unreachable chat.
#[gpui::test]
fn a_complete_list_settles_an_older_filtered_launch(cx: &mut TestAppContext) {
    check_launch_read(cx, OrdinaryRow::DeletedAfterFilter);
}

/// A list can predate the new host’s first refresh. With no prior row at
/// all, the failed lookup result is the first evidence for this session.
#[gpui::test]
fn an_early_list_can_miss_the_new_host_session(cx: &mut TestAppContext) {
    check_launch_read(cx, OrdinaryRow::NotYetListed);
}

/// When the ordinary status arrives relative to the host lookup. The
/// lookup always reports failure and the final filtered list omits the row.
#[derive(Clone, Copy)]
enum OrdinaryRow {
    Never,
    BeforeReadStarts,
    AfterReadStarts,
    DeletedAfterFilter,
    NotYetListed,
}

/// Keep the user on another session so selection cannot reveal the new row.
/// Check which observation supplies the fallback labels at Quit, including
/// when only the lookup ever saw the session.
fn check_launch_read(cx: &mut TestAppContext, ordinary: OrdinaryRow) {
    use crate::session_list::tests::{change, listing_meta};
    use farhelm_proto::{LaunchHarness, LaunchPermission};

    let mut draft = container_draft();
    draft.choose_tab(super::draft::Tab::Agent);
    let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    draft.edit_prompt("inspect".into());
    let (mut helm, cx) = window_with(cx, draft, fixture_hosts(&[0, 1, 2]), plain_preferences());
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    keys(cx, "x");
    let filtered = |removed: &[&str]| {
        let mut meta = listing_meta(&["a"], 2, false);
        meta.counts.as_mut().unwrap().matching = Some(1);
        change(meta, &[], removed)
    };
    let show = || {
        change(
            listing_meta(&["a", "b"], 2, false),
            &[session("b").host(NEW_HOST).status(json!({"state":"idle"}))],
            &[],
        )
    };
    helm.push(filtered(&[]));
    if matches!(
        ordinary,
        OrdinaryRow::BeforeReadStarts | OrdinaryRow::DeletedAfterFilter
    ) {
        helm.push(show());
        settle(cx);
    }
    push_run(&mut helm, cx, run("completed", None, false));
    let host = format!("/api/sessions?host={NEW_HOST}");
    let reads = answer_except(&mut helm, cx, |command| command.path == host);
    assert_eq!(reads.len(), 1);
    let resolved = matches!(ordinary, OrdinaryRow::AfterReadStarts);
    if resolved {
        helm.push(show());
    }
    if !matches!(ordinary, OrdinaryRow::Never | OrdinaryRow::NotYetListed) {
        helm.push(filtered(&["b"]));
        settle(cx);
    }
    let deleted = matches!(ordinary, OrdinaryRow::DeletedAfterFilter);
    if deleted || matches!(ordinary, OrdinaryRow::NotYetListed) {
        helm.push(change(listing_meta(&["a"], 1, false), &[], &[]));
        helm.push(filtered(&[]));
        settle(cx);
    }
    let mut failed = session("b")
        .host(NEW_HOST)
        .title("from lookup")
        .host_name("new environment")
        .status(json!({"state":"error", "detail":"launch failed"}))
        .terminal_missing()
        .entry()
        .value;
    failed["creation_seq"] = json!(1);
    helm.reply(
        reads[0].id,
        200,
        Some(json!({"sessions":[failed], "total":1, "truncated":false})),
    );
    settle(cx);
    cx.update(|_, cx| {
        let slot = crate::drafts::last_queue("b", cx).expect("identified launch");
        assert_eq!(slot.borrow().initial(), Some(("inspect", false)));
        let label = crate::drafts::hidden_label("b", cx);
        if deleted {
            assert!(label.is_none());
        } else {
            let label = label.expect("last known session");
            assert_eq!(
                label.title.raw(),
                if resolved { "b" } else { "from lookup" }
            );
            if !resolved {
                let empty = farhelm_helm_client::Collections::default();
                assert_eq!(label.host_name(&empty).unwrap().raw(), "new environment");
            }
        }
        assert_eq!(
            crate::drafts::unfinished(cx).is_empty(),
            resolved || deleted
        );
        assert_eq!(
            crate::drafts::replacement_loss("b", cx),
            !(resolved || deleted)
        );
    });
}

/// A completed run can outlive the read that locates its new session. Preserve the submitted text
/// without guessing a session ID or submitting a second environment create. A hidden character
/// distinguishes the submitted text from the spelling a user can select in the editor.
#[gpui::test]
fn a_failed_session_read_keeps_the_first_message(cx: &mut TestAppContext) {
    check_failed_lookup(cx, false, None);
}

/// A background completion must name the waiting form without opening over the user's next task.
#[gpui::test]
fn a_failed_session_read_names_the_waiting_launch(cx: &mut TestAppContext) {
    check_failed_lookup(cx, true, None);
}

/// A child can sort before the original if both started in the same second. Without a
/// creation sequence, Copy must stay in the launcher even when the read returned both.
#[gpui::test]
fn a_tied_session_read_keeps_the_first_message(cx: &mut TestAppContext) {
    let rows = ["child", "original"].map(|id| {
        let mut row = session(id).host(NEW_HOST).created(100).entry().value;
        row["creation_seq"] = Value::Null;
        row
    });
    assert_eq!(rows[0]["created_at"], 100);
    assert_eq!(rows[1]["created_at"], 100);
    check_failed_lookup(
        cx,
        false,
        Some(json!({"sessions": rows, "total": 2, "truncated": false})),
    );
}

/// A child may be the only survivor by the time the desktop reads the host. It must
/// never receive the launch copy, even if its clock also makes it look older.
#[test]
fn only_the_first_environment_create_can_own_the_message() {
    use super::launch::environment_session;
    let mut original = session("original")
        .host(NEW_HOST)
        .created(100)
        .entry()
        .value;
    let mut child = session("child").host(NEW_HOST).created(99).entry().value;
    original["creation_seq"] = json!(1);
    child["creation_seq"] = json!(2);
    let list = |rows: &[Value], truncated: bool| {
        serde_json::from_value(
            json!({"sessions": rows, "total": rows.len(), "truncated": truncated}),
        )
        .unwrap()
    };
    let both = [child, original];
    assert!(environment_session(list(&both, true), true).is_none());
    assert!(environment_session(list(&both[..1], false), true).is_none());
    assert_eq!(
        environment_session(list(&both, false), true)
            .unwrap()
            .info
            .id,
        "original"
    );
    assert_eq!(
        environment_session(list(&both, false), false)
            .unwrap()
            .info
            .id,
        "child"
    );
}

/// The same copy must survive opening a notice, editing the draft and closing the form.
fn check_failed_lookup(cx: &mut TestAppContext, moved_on: bool, reply: Option<Value>) {
    use farhelm_proto::{LaunchHarness, LaunchPermission};
    let mut draft = container_draft();
    draft.choose_tab(super::draft::Tab::Agent);
    let _ = draft.choose_harness(LaunchHarness::Codex, None, None);
    draft.choose_permissions(Some(LaunchPermission::Guarded));
    let text = "find\u{200b}this";
    draft.edit_prompt(text.into());
    draft.edit_name("needle".into());
    let (mut helm, cx) = window_with(cx, draft, fixture_hosts(&[0, 1, 2]), plain_preferences());
    let create = launch_container(&mut helm, cx);
    assert_eq!(create.body.as_ref().unwrap()["request"]["prompt"], text);
    accept(&mut helm, cx, &create);
    if moved_on {
        keys(cx, "x");
    }
    push_run(&mut helm, cx, run("completed", None, false));
    let host = format!("/api/sessions?host={NEW_HOST}");
    let reads = answer_except(&mut helm, cx, |command| command.path == host);
    assert_eq!(reads.len(), 1);
    helm.reply(reads[0].id, if reply.is_some() { 200 } else { 503 }, reply);
    settle(cx);
    if moved_on {
        assert!(!any_open(cx));
        assert!(test_support::notice_words(cx).unwrap().contains("needle"));
        test_support::click(cx, "notice-open-launcher-LaunchSessionUnreadable");
    }
    assert!(shown_refusal(cx).unwrap().contains("session was created"));
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.prompt.clone()),
        text
    );
    super::folder_default_tests::edit_draft(cx, |draft| draft.edit_prompt("new draft".into()));
    test_support::click(cx, "copy-unidentified-0");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(text)
    );
    test_support::click(cx, "launcher-cancel");
    assert!(cx.update(super::entry::open_new));
    settle(cx);
    assert!(name_of(cx, "copy-unidentified-0").is_some());
    assert!(
        answer_except(&mut helm, cx, |command| command.path
            == "/api/environment-sessions")
        .is_empty()
    );
}

/// R-PZA4M and R-KYPFG: a success the user moved on from moves nothing, and the pill "says Started “name”".
/// Specified: a key press after the press, then the run completing with `b`: the selection stays and the Started
/// report names `b`.
#[gpui::test]
fn a_completed_run_the_user_moved_on_from_reports_started(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    let before = selected(cx);
    keys(cx, "x");
    complete(&mut helm, cx, "b");
    assert_eq!(selected(cx), before, "the selection stayed");
    assert_eq!(
        name_of(cx, "launch-started-report").as_deref(),
        Some("Started “b”")
    );
}

/// R-PRE6K: "When New was never shown and success selects the session, the naming dialog opens". An environment
/// create's success goes through the same settle, so a hidden quick launch into a container is named too. Specified: a
/// launcher prepared out of sight on a container draft launches without showing; its run's completion opens `b` with
/// the naming editor over it.
#[gpui::test]
fn an_unseen_quick_launch_into_a_container_is_handed_to_naming(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    answer_except(&mut helm, cx, |_| false);
    test_support::click(cx, "launcher-cancel");
    let draft = container_draft();
    cx.update(|window, cx| {
        let finish = |_: &mut LaunchDraft, _: super::draft::Catalog<'_>, _: &gpui::App| {
            super::view::Prepared::Launch { notice: None }
        };
        assert!(super::view::prepare_unseen(
            draft,
            Mark::take(cx),
            finish,
            window,
            cx
        ));
    });
    // While the template is unresolved the host held by the draft may be
    // unrelated to the environment that will actually be created.
    test_support::advance(cx, std::time::Duration::from_secs(3));
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Preparing launch…")
    );
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    let [create] = &sent[..] else {
        panic!("the quick launch sent one environment create, not {sent:?}");
    };
    assert!(!any_open(cx), "the launcher was never shown");
    accept(&mut helm, cx, create);
    complete(&mut helm, cx, "b");
    assert_eq!(selected(cx).as_deref(), Some("b"));
    assert!(
        name_of(cx, "rename-cancel").is_some(),
        "the naming editor opened over it, not the launcher"
    );
}

/// A definite failure already starts with "Not launched." (R-0NTQR). The launcher must not say it twice,
/// and the recipe and place must survive, or a retry means choosing them again (R-1ZYR9).
/// The launcher comes back with both lines in one announcement and on screen, still set to
/// launch a container of `web` on host1.
#[gpui::test]
fn a_failed_run_brings_the_launcher_back_with_its_recipe_and_place(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    const ERROR: &str = "Not launched. the image did not build\nno space left";
    push_run(&mut helm, cx, run("failed", Some(ERROR), false));
    assert!(any_open(cx), "the launcher came back");
    assert_eq!(shown_refusal(cx).as_deref(), Some(ERROR));
    let painted = crate::session_list::tests::painted(&test_support::frame(cx)).join("\n");
    assert!(painted.contains(ERROR), "{painted}");
    assert_eq!(
        test_support::announced(cx, "launcher-refusal-words"),
        Some((ERROR.into(), gpui::accesskit::Live::Polite))
    );
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.target.clone()),
        Some(LaunchTarget::Environment {
            recipe: "web".into(),
            place: Place::PodmanHost(1),
        })
    );
    assert!(!busy(cx));
}

/// The helm pushes the run before its 202, so the look at the run made as the 202 arrives must find it: nothing else
/// may come to wake the launch. Specified: a run already failed when the 202 arrives brings the launcher back at once,
/// with no later push.
#[gpui::test]
fn the_look_at_the_202_sees_the_run(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    push_run(
        &mut helm,
        cx,
        run("failed", Some("Not launched. no room"), false),
    );
    helm.reply(
        create.id,
        202,
        Some(json!({ "host_id": NEW_HOST, "run_id": RUN })),
    );
    settle(cx);
    assert_eq!(shown_refusal(cx).as_deref(), Some("Not launched. no room"));
}

/// R-HDMPT: "If a run the client waits for has left the listing, the client cannot learn how the launch ended; Hosts
/// shows whatever environment it left." The launcher must say that rather than "Not launched.", since the environment
/// may exist. Specified: the run is listed, then goes; the launcher comes back with its own words for that, without the
/// lead.
#[gpui::test]
fn a_run_that_goes_away_comes_back_without_not_launched(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    drop_run(&mut helm, cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Farhelm lost track of this launch. Check Hosts to see if it started before trying again."
        )
    );
}

/// The notice offering a launcher whose launch ended unknown says to check Hosts, since the environment may exist; a
/// lost run is such an ending. Specified: a key press after the 202, then the run going away: nothing opens, and the
/// environment notice, not the not-launched one, is posted.
#[gpui::test]
fn a_lost_run_the_user_moved_on_from_has_the_environment_notice(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    keys(cx, "x");
    drop_run(&mut helm, cx);
    assert!(!any_open(cx));
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::WaitingLaunch(launch)] if launch.kind == notices::LaunchNotice::EnvironmentUnknown)
    );
    assert_eq!(
        posted[0].text().as_ref(),
        "Farhelm lost track of this launch. Check Hosts to see if it started before trying again."
    );
}

/// A 202 that names no run leaves nothing to follow, so the launch's end cannot be learned, and the launcher must say
/// so rather than wait for good. Specified: a 202 with an empty body brings the launcher back with its words for an
/// unknown outcome, without "Not launched.", and the launch is no longer in flight.
#[gpui::test]
fn a_202_naming_no_run_comes_back_as_unknown(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    helm.reply(create.id, 202, Some(json!({})));
    settle(cx);
    assert_eq!(
        shown_refusal(cx).as_deref(),
        Some(
            "Farhelm lost track of this launch. Check Hosts to see if it started before trying again."
        )
    );
    assert!(!busy(cx));
}

/// A panicked task gives no evidence about cleanup. Keep its own explanation intact when the user
/// has moved on, even on an unnamed form (R-7K6YC).
#[gpui::test]
fn an_unknown_outcome_the_user_moved_on_from_has_its_own_notice(cx: &mut TestAppContext) {
    const PANIC: &str = "The launch task ended without a result. Check Hosts for the named environment before launching again.";
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    keys(cx, "x");
    push_run(&mut helm, cx, run("failed", Some(PANIC), true));
    assert!(!any_open(cx));
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        matches!(posted.as_slice(), [Notice::WaitingLaunch(launch)] if launch.kind == notices::LaunchNotice::EnvironmentUnknown)
    );
    assert_eq!(posted[0].text().as_ref(), PANIC);
}

/// A Clone and a New launch can both need inspection in Hosts. The shared notice must follow the
/// newest draft, then expose the older one's own warning even though that draft has no name. Mixing
/// up the two cleanup failures might send the user to delete the wrong container (R-0NTQR, R-G2CDR).
/// Keep the cleanup and launch diagnoses on separate lines in the banner and its announcement.
#[gpui::test]
fn waiting_container_launches_keep_their_own_cleanup_warnings(cx: &mut TestAppContext) {
    use super::draft::Mode;
    let (mut helm, cx) = window(cx);
    let warning = |name: &str| {
        format!(
            "The session may have started. Check Hosts before deleting anything or launching again. \
             Cleaning up container {name} failed: host1 is offline.\nThe host didn't confirm the launch: connection closed"
        )
    };
    let first = warning("older");
    let second = warning("later\u{202e}");
    let escaped = warning("later<U+202E>");
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    keys(cx, "x");
    push_run(&mut helm, cx, run("failed", Some(&first), true));
    assert!(!any_open(cx));
    assert!(!busy(cx));
    // Neither the current progress listing nor the newest form can supply the first warning later.
    drop_run(&mut helm, cx);

    let mut clone = container_draft();
    clone.mode = Mode::Clone { source: "a".into() };
    clone.edit_name("second".into());
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(open(clone, &mark, window, cx).is_some());
    });
    settle(cx);
    let create = launch_container(&mut helm, cx);
    let next_run = |status, message, unknown| {
        let mut next = run(status, message, unknown);
        next["host_id"] = json!(NEW_HOST + 1);
        next["run_id"] = json!("r2");
        next
    };
    push_run(&mut helm, cx, next_run("running", None, false));
    helm.reply(
        create.id,
        202,
        Some(json!({"host_id": NEW_HOST + 1, "run_id": "r2"})),
    );
    settle(cx);
    assert!(busy(cx));
    keys(cx, "x");
    push_run(&mut helm, cx, next_run("failed", Some(&second), true));
    assert!(!any_open(cx));
    let posted = cx.update(|_, cx| notices::posted_with_sequence(cx));
    let [(sequence, _)] = posted.as_slice() else {
        panic!("one shared notice")
    };
    let id = format!("notice-words-{sequence}");
    const COUNT: &str = "notice-more-EnvironmentLaunchUnknown";
    const OPEN: &str = "notice-open-launcher-EnvironmentLaunchUnknown";
    let painted = crate::session_list::tests::painted(&test_support::frame(cx)).join("\n");
    assert!(painted.contains(&escaped), "{painted}");
    assert_eq!(
        test_support::announced(cx, &id),
        Some((
            format!("“second” — {escaped}"),
            gpui::accesskit::Live::Polite
        ))
    );
    assert_eq!(name_of(cx, COUNT).as_deref(), Some("(+1 more waiting)"));
    test_support::click(cx, OPEN);
    assert_eq!(shown_refusal(cx), Some(escaped));
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.mode.clone()),
        Mode::Clone { source: "a".into() }
    );
    keys(cx, "escape");
    assert_eq!(
        test_support::announced(cx, &id),
        Some((first.clone(), gpui::accesskit::Live::Polite))
    );
    assert_eq!(name_of(cx, COUNT), None);
    test_support::click(cx, OPEN);
    assert_eq!(shown_refusal(cx), Some(first));
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.mode.clone()),
        Mode::New
    );
    assert!(cx.update(|_, cx| notices::posted(cx)).is_empty());
    assert!(
        !helm
            .commands()
            .iter()
            .any(|command| command.path == "/api/environment-sessions")
    );
}

/// A container or sandbox can take minutes to start. A refused form that waits meanwhile may be back to have its
/// folder corrected (R-G2CDR), so Browse must not wait for the other launch to end. An ordinary create differs: the
/// ordered channel answers it before the read. Specified: with a refused New waiting and a Clone's container still
/// starting, New opened from its notice browses its host, and Use changes Folder.
#[gpui::test]
fn a_waiting_form_can_browse_while_another_launch_is_out(cx: &mut TestAppContext) {
    use super::draft::Mode;
    let hosts = fixture_hosts(&[0, 1, 2]);
    let (mut helm, cx) = window_with(cx, command_draft(), hosts, plain_preferences());
    let refused = super::launch_tests::press(&mut helm, cx, "/api/sessions");
    keys(cx, "x");
    helm.reply(refused.id, 409, Some(json!("host1 is not connected")));
    settle(cx);
    assert!(!any_open(cx), "the premise: New waits behind its notice");

    let mut clone = container_draft();
    clone.mode = Mode::Clone { source: "a".into() };
    cx.update(|window, cx| {
        let mark = Mark::take(cx);
        assert!(open(clone, &mark, window, cx).is_some());
    });
    settle(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    test_support::click(cx, "notice-open-launcher-LaunchNotStarted");
    settle(cx);
    assert_eq!(
        read(cx, |launcher, _, _| launcher.draft.mode.clone()),
        Mode::New
    );
    assert!(busy(cx), "the premise: the container is still starting");

    test_support::click(cx, "launcher-browse");
    let request = super::browse_tests::asked(&mut helm, cx, "~");
    let listing = json!({"cwd": "/picked", "parent": "/", "children": [], "truncated": false});
    helm.reply(request, 200, Some(listing));
    settle(cx);
    test_support::click(cx, "launcher-browse-use");
    let folder = read(cx, |launcher, _, _| launcher.draft.folder.value().clone());
    assert_eq!(folder, "/picked");
    assert!(busy(cx), "the other launch goes on");
}

/// Drafts do not survive a reset (decided by the maintainer for the migration), and the launch's wait goes with them:
/// nothing may act on a run of a UI session that is gone. Specified: a reset while the run runs leaves no launcher, no
/// notice and nothing busy, and the run's end pushed to the new session brings nothing back.
#[gpui::test]
fn a_reset_during_the_wait_leaves_nothing_behind(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    helm.break_channel();
    helm.connect(vec![listing(&["a"], &[session("a")]), no_runs()]);
    settle(cx);
    assert!(!busy(cx), "the wait went with the UI session");
    push_run(
        &mut helm,
        cx,
        run("failed", Some("Not launched. no room"), false),
    );
    assert!(!any_open(cx), "the run's end brought nothing back");
    let posted = cx.update(|_, cx| notices::posted(cx));
    assert!(
        !posted
            .iter()
            .any(|notice| matches!(notice, Notice::WaitingLaunch(_))),
        "only the reset's own notice may show: {posted:?}"
    );
}

/// R-0762X: "Launches and host-registry changes exclude each other." An environment create's
/// operation key clears on the 202 while the launch goes on for minutes, so the launcher's busy state is what holds the
/// host registry's side back. Specified: after the 202, while the run runs, Add host's submission sends no probe and
/// says why, a host's Update sends nothing, host2's Remove sends no removal, and host2's menu names the launch as what
/// its Retry waits for (R-X9EF2). The Update refusal holds through the handoff
/// to the run. Its last push alone changes the advice to try again (R-1AZV3).
#[gpui::test]
fn host_changes_wait_for_the_whole_environment_create(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    let update_line = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let lines = crate::hosts::setup::panel_lines(cx);
            assert_eq!(lines.len(), 1);
            lines[0].accessible_name().to_string()
        })
    };
    let blocked = format!("Update host2: {}", crate::hosts::LAUNCH_IN_FLIGHT);
    assert!(cx.update(|_, cx| crate::hosts::launch_in_flight(cx)));
    cx.update(|window, cx| crate::hosts::update::start(2, Mark::take(cx), window, cx));
    settle(cx);
    assert_eq!(helm.commands(), []);
    assert_eq!(update_line(cx), blocked);
    accept(&mut helm, cx, &create);
    assert!(cx.update(|_, cx| crate::hosts::launch_in_flight(cx)));
    assert_eq!(update_line(cx), blocked);

    // A right press on the avatar opens the host's menu.
    let avatar = test_support::center(cx, "host-rail-host-2");
    cx.simulate_mouse_down(avatar, gpui::MouseButton::Right, gpui::Modifiers::none());
    cx.simulate_mouse_up(avatar, gpui::MouseButton::Right, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(
        test_support::label(cx, "host-menu-retry").as_deref(),
        Some("Retry: wait for the pending launch to finish")
    );
    keys(cx, "escape");

    cx.update(|window, cx| {
        let opener = cx.focus_handle();
        assert!(crate::hosts::add::open(&opener, &Mark::take(cx), window, cx).is_some());
    });
    settle(cx);
    cx.simulate_input("dev@newbox");
    keys(cx, "enter");
    assert_eq!(helm.commands(), [], "Add host probed nothing");
    assert!(
        test_support::label(cx, "add-host-error")
            .is_some_and(|line| line.contains(crate::hosts::LAUNCH_IN_FLIGHT)),
        "{:?}",
        test_support::label(cx, "add-host-error")
    );
    keys(cx, "escape");

    cx.update(|window, cx| crate::hosts::update::start(2, Mark::take(cx), window, cx));
    settle(cx);
    assert_eq!(helm.commands(), [], "Update sent nothing");
    let lines = cx.update(|_, cx| crate::hosts::setup::panel_lines(cx));
    assert!(
        lines.iter().any(|line| line
            .accessible_name()
            .contains(crate::hosts::LAUNCH_IN_FLIGHT)),
        "and the Hosts panel's line says why"
    );

    cx.update(|window, cx| {
        assert!(crate::hosts::remove::ask(2, &Mark::take(cx), window, cx).is_some());
    });
    settle(cx);
    test_support::click(cx, "prompt-confirm");
    assert_eq!(helm.commands(), [], "Remove sent nothing");
    assert!(
        test_support::label(cx, "host-remove-not-started")
            .is_some_and(|line| line.contains(crate::hosts::LAUNCH_IN_FLIGHT)),
        "and the question says why: {:?}",
        test_support::label(cx, "host-remove-not-started")
    );
    keys(cx, "escape");

    push_run(
        &mut helm,
        cx,
        run("failed", Some("Not launched. no room"), false),
    );
    assert!(!cx.update(|_, cx| crate::hosts::launch_in_flight(cx)));
    assert_eq!(
        update_line(cx),
        "Update host2: didn't start because a session was launching. Try again."
    );
    assert!(
        !helm
            .commands()
            .iter()
            .any(|command| command.path.starts_with("/api/hosts"))
    );
}

/// R-778KG: progress shows "Preparing <recipe> on <host>…", "Creating a <recipe> container on <host>…" and the later
/// steps, each with elapsed time, rather than the plain "Launching … on <host>…", since the steps take minutes.
/// Specified: two seconds after the press of an accepted container launch, the progress pill is named by the run's
/// running step.
#[gpui::test]
fn the_progress_pill_names_the_runs_step(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Preparing web on host1…")
    );
}

/// The explanation [`accept_explained`] gives the run's running step.
const EXPLANATION: &str = "Pulling the base image";

/// The message [`accept_explained`] gives the same step: the build's latest line.
const MESSAGE: &str = "STEP 2/5: RUN apt-get update";

/// [`accept`], with the run's running step carrying [`EXPLANATION`] and [`MESSAGE`].
fn accept_explained(helm: &mut FakeHelm, cx: &mut VisualTestContext, create: &FakeCommand) {
    let mut running = run("running", None, false);
    running["steps"][0]["explanation"] = json!(EXPLANATION);
    running["steps"][0]["message"] = json!(MESSAGE);
    push_run(helm, cx, running);
    helm.reply(
        create.id,
        202,
        Some(json!({ "host_id": NEW_HOST, "run_id": RUN })),
    );
    settle(cx);
}

/// R-E733N: the pending pill shows "elapsed seconds", and the run starts as the helm admits the launch,
/// just after the press. Counted from the pill's first draw instead, the first step would read "0 s" after the user
/// had already waited two seconds. Specified: two seconds after the press of an accepted container launch, the pill
/// is named by the run's first step and paints "2 s", not "0 s".
#[gpui::test]
fn the_progress_pills_first_step_counts_from_the_press(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept(&mut helm, cx, &create);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert_eq!(
        name_of(cx, "launch-progress").as_deref(),
        Some("Preparing web on host1…"),
        "the premise: the pill shows the run's step"
    );
    let painted = crate::session_list::tests::painted(&test_support::frame(cx));
    assert!(
        painted.iter().any(|line| line == "2 s"),
        "the step counts from the press, in {painted:?}"
    );
}

/// The pill is a status named by its words, so its name must say all that the status shows, a step's explanation
/// included. Specified: two seconds after the press of an accepted container
/// launch whose running step has an explanation, the pill is named by the step and then its explanation. The step's
/// message is a line of its own, named by its words, and is not in the pill's name: an image build changes it many times
/// a minute.
#[gpui::test]
fn the_progress_pill_names_its_steps_explanation(cx: &mut TestAppContext) {
    let (mut helm, cx) = window(cx);
    let create = launch_container(&mut helm, cx);
    accept_explained(&mut helm, cx, &create);
    test_support::advance(cx, std::time::Duration::from_millis(2_100));
    assert_eq!(
        name_of(cx, "launch-progress"),
        Some(format!("Preparing web on host1… {EXPLANATION}"))
    );
    assert_eq!(
        name_of(cx, "launch-progress-message").as_deref(),
        Some(MESSAGE)
    );
}

// ---- A quick launch on a container host with no Podman check result ------------------------------------------------

/// A Podman check with no result yet, as the helm pushes it for every host after it restarts.
fn unchecked() -> Value {
    json!({ "checked_at": null, "refreshing": false, "usable": false, "reason": null })
}

/// Host1 as the fixture has it, with `check` as its Podman check.
fn host1_with(check: Value) -> KeyedEntry {
    let mut host = fixture_hosts(&[0]).entries.remove(0);
    host.value["container_check"] = check;
    host
}

/// After a helm restart no host has a Podman check result until something asks, and a template's quick launch prepares
/// its launcher without showing it, so the launcher's opening never asked for it. Without its own ask it came back with
/// "this host needs a Podman check" and nothing checked the host until the user opened Settings or a new launcher.
/// Specified: a launcher prepared out of sight on host1's container draft, with host1 never checked, asks for host1's
/// check exactly once and sends no create; it comes back shown with that refusal; once host1's result is pushed usable,
/// Launch sends one environment create.
#[gpui::test]
fn a_quick_launch_asks_for_the_checks_and_comes_back_until_one_answers(cx: &mut TestAppContext) {
    let mut hosts = fixture_hosts(&[0, 1, 2]);
    hosts.entries[0] = host1_with(unchecked());
    let (mut helm, cx) = window_with(cx, container_draft(), hosts, plain_preferences());
    answer_except(&mut helm, cx, |_| false);
    test_support::click(cx, "launcher-cancel");
    assert!(!any_open(cx), "the premise: the opened launcher is gone");
    cx.update(|window, cx| {
        let finish = |_: &mut LaunchDraft, _: super::draft::Catalog<'_>, _: &gpui::App| {
            super::view::Prepared::Launch { notice: None }
        };
        assert!(super::view::prepare_unseen(
            container_draft(),
            Mark::take(cx),
            finish,
            window,
            cx
        ));
    });
    // Take the queued commands before answering any, so the probe requests can be counted separately.
    cx.run_until_parked();
    let taken = helm.commands();
    let asks = taken
        .iter()
        .filter(|command| command.path == "/api/hosts/1/podman-probe")
        .count();
    let paths: Vec<&str> = taken.iter().map(|command| command.path.as_str()).collect();
    assert_eq!(
        asks, 1,
        "the quick launch asked for host1's check once, in {paths:?}"
    );
    for command in &taken {
        let body = command.path.ends_with("launch-catalog").then(|| json!([]));
        helm.reply(command.id, 200, body);
    }
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    assert_eq!(sent, [], "and sent no create while host1 is unchecked");
    assert!(any_open(cx), "the refused quick launch came back shown");
    assert!(
        shown_refusal(cx).is_some_and(|refusal| refusal.contains("This host needs a Podman check")),
        "with the unchecked host's refusal, not {:?}",
        shown_refusal(cx)
    );

    let usable = host1_with(
        json!({ "checked_at": 1_700_000_400, "refreshing": false, "usable": true, "reason": null }),
    );
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&["1", "2", "3"]),
        upsert: vec![usable],
        remove: Vec::new(),
    });
    settle(cx);
    test_support::click(cx, "launcher-launch");
    let sent = answer_except(&mut helm, cx, |command| {
        command.path == "/api/environment-sessions"
    });
    let [create] = &sent[..] else {
        panic!("Launch sent one environment create once host1 was usable, not {sent:?}");
    };
    assert_eq!(create.path, "/api/environment-sessions");
}
