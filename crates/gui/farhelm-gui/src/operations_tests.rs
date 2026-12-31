//! Tests of the operation store and of saving drafts through it, against the helm client's fake.
//!
//! The fake keeps ordered replies in order and lets unordered replies pass other work. Each reply settles its own
//! operation, even when both are in flight. The helpers come from the shared test harness (`test_support.rs`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_helm_client::{ApiPath, Lane, Method};
use farhelm_proto::DeleteGuard;
use farhelm_proto::ui_channel::{Collection, CollectionChanges, CollectionState, SessionRow};
use gpui::{
    AppContext as _, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use gpui_component::Root;
use serde_json::json;

use crate::components::{HoverHelp, TextInput, TextInputState};
use crate::drafts::{self, Draft, DraftInput};
use crate::host_text::HostText;
use crate::main_view::MainView;
use crate::operations::{
    self, Command, Failure, HelmMarker, NotStarted, OpKey, Operations, Outcome, Refusal, Settled,
    Tone, Work,
};
use crate::session::{self, Connection};
use crate::test_support::{self, keys, meta, session_entry, sessions, started};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// Every completion delivered, labeled by the test's name for the operation.
type Delivered = Rc<RefCell<Vec<(&'static str, Settled)>>>;

fn operations(cx: &mut TestAppContext) -> Entity<Operations> {
    match cx.update(|cx| session::current_operations(cx)) {
        Some(operations) => operations,
        None => panic!("the premise: a UI session is live"),
    }
}

/// Start `command` on session `session`, recording its completion under `label`.
fn start(
    operations: &Entity<Operations>,
    (session, command): (&str, Command),
    label: &'static str,
    delivered: &Delivered,
    cx: &mut TestAppContext,
) -> Result<(), NotStarted> {
    start_on(
        operations,
        &OpKey::session(session),
        command,
        label,
        delivered,
        cx,
    )
}

/// Start `command` as work on `key`, recording its completion under `label`.
fn start_on(
    operations: &Entity<Operations>,
    key: &OpKey,
    command: Command,
    label: &'static str,
    delivered: &Delivered,
    cx: &mut TestAppContext,
) -> Result<(), NotStarted> {
    let delivered = delivered.clone();
    cx.update(|cx| {
        operations.update(cx, |operations, cx| {
            operations.start(key, command, cx, move |settled, _| {
                delivered.borrow_mut().push((label, settled.clone()));
            })
        })
    })
}

/// A Rename of `session` to `title`, built here with [`Command::new`] rather than by the session list's own route code
/// (`session_list::rename::command`), so the store's tests stay the store's: a change to how the session list builds
/// its commands cannot break them, and they do not test it.
fn rename(session: &str, title: &str) -> Command {
    let path = ApiPath::api(&["sessions", session, "rename"]).unwrap();
    let body = Some(json!({ "title": title }));
    Command::new(
        Work::Rename,
        Method::Post,
        path,
        body,
        "POST /api/sessions/[session]/rename",
    )
}

/// A Delete of `session` with `guard`, built here as [`rename`] is. The guard's query flag is the session list's
/// route knowledge (its own tests check it); here the guard only has to travel as the command's work.
fn delete(session: &str, guard: DeleteGuard) -> Command {
    let path = ApiPath::api(&["sessions", session]).unwrap();
    Command::new(
        Work::Delete(guard),
        Method::Delete,
        path,
        None,
        "DELETE /api/sessions/[session]",
    )
}

/// A connected app whose sessions are `keys`.
fn connected(keys: &[&str], cx: &mut TestAppContext) -> (FakeHelm, Entity<Connection>) {
    let (mut fake, connection) = started(cx);
    fake.connect(vec![sessions(keys)]);
    cx.run_until_parked();
    (fake, connection)
}

// ---- The operation store -------------------------------------------------------------------------------------------

/// Pin the scheduling choice at the fake boundary, where it matters to the helm. Choose work independently of the
/// placeholder route so an accidental rule based on the HTTP method or path fails these assertions.
#[gpui::test]
fn each_work_kind_uses_its_declared_channel_lane(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let cases = [
        ("stop", Work::Stop, Lane::Unordered),
        (
            "delete",
            Work::Delete(DeleteGuard::Unconditional),
            Lane::Unordered,
        ),
        (
            "delete-environment",
            Work::EnvironmentDelete,
            Lane::Unordered,
        ),
        ("suspend", Work::Suspend, Lane::Unordered),
        ("resume", Work::Resume, Lane::Unordered),
        ("stop-and-suspend", Work::StopAndSuspend, Lane::Unordered),
        ("trash-delete", Work::TrashDelete, Lane::Unordered),
        ("enable-lingering", Work::EnableLingering, Lane::Unordered),
        ("dismiss-warning", Work::DismissHostWarning, Lane::Unordered),
        ("retry", Work::RetryHost, Lane::Unordered),
        ("probe", Work::Probe, Lane::Unordered),
        ("update-host", Work::UpdateHost, Lane::Unordered),
        ("uninstall-host", Work::UninstallHost, Lane::Unordered),
        ("rename", Work::Rename, Lane::Ordered),
        ("remove-host", Work::RemoveHost, Lane::Ordered),
        ("forget-host", Work::ForgetHost, Lane::Unordered),
    ];
    assert!(
        fake.commands().is_empty(),
        "the fixture sent no other commands"
    );
    for (name, work, _) in cases {
        let command = Command::new(
            work,
            Method::Post,
            ApiPath::api(&["test", name]).unwrap(),
            None,
            "test operation",
        );
        start(&operations, (name, command), name, &delivered, cx).unwrap();
    }
    let sent = fake.commands();
    assert_eq!(sent.len(), cases.len());
    for (sent, (name, _, expected)) in sent.iter().zip(cases) {
        assert_eq!(sent.path, format!("/api/test/{name}"));
        assert_eq!(sent.lane, expected, "{name}");
    }
}

/// One host that answers slowly must not hold up what the user does on another (R-AHFM9). A check of a host, and the
/// plan of its Update or Uninstall, waits on that host for up to 20 seconds, and as ordered work it kept every later
/// command waiting too.
///
/// Specified: with a check, an Update plan and an Uninstall plan out on three hosts, a Rename of a session on another
/// host is sent and answered while all three are still out.
#[gpui::test]
fn a_rename_is_answered_while_another_hosts_check_is_held(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let held = [
        ("2", Work::Probe, "probe"),
        ("3", Work::UpdateHost, "update"),
        ("4", Work::UninstallHost, "uninstall"),
    ];
    for (host, work, label) in held {
        let command = Command::new(
            work,
            Method::Post,
            ApiPath::api(&["hosts", host, label]).unwrap(),
            None,
            "test host planning",
        );
        start_on(
            &operations,
            &OpKey::host(host),
            command,
            label,
            &delivered,
            cx,
        )
        .unwrap();
    }
    start(
        &operations,
        ("a", rename("a", "new")),
        "rename",
        &delivered,
        cx,
    )
    .unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(
        sent.len(),
        4,
        "the premise: the three plans and the Rename are out"
    );
    fake.reply(sent[3].id, 200, None);
    cx.run_until_parked();
    let settled: Vec<&str> = delivered.borrow().iter().map(|(label, _)| *label).collect();
    assert_eq!(settled, ["rename"]);
    for (host, work, _) in held {
        assert_eq!(
            cx.update(|cx| operations.read(cx).in_flight(&OpKey::host(host))),
            Some(work),
            "host {host} is still being asked"
        );
    }
}

/// R-TS3PM names this test: independent actions on different sessions each keep
/// their completion handling until they settle. Specified: a Rename on `a` and a Delete on `b` are in flight together;
/// a second action on `a` is refused while its Rename runs; `a`'s refusal settles only `a` and is recorded on `a`'s
/// row while `b` stays in flight; then `b` settles with its own outcome. The row's failure stays until the next
/// operation on `a` starts, which clears it (the old app's rule: a row's error lasts until the retry that supersedes
/// it), and a refusal with no words names the command and its status with the session's id hidden.
#[gpui::test]
fn independent_work_on_two_sessions_keeps_its_own_completion(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let renaming = ("a", rename("a", "new"));
    start(&operations, renaming, "rename a", &delivered, cx).unwrap();
    let deleting = ("b", delete("b", DeleteGuard::NothingAlive));
    start(&operations, deleting, "delete b", &delivered, cx).unwrap();
    let again = ("a", delete("a", DeleteGuard::Unconditional));
    assert_eq!(
        start(&operations, again, "delete a", &delivered, cx),
        Err(NotStarted::Busy(Work::Rename)),
        "one operation per session"
    );
    cx.run_until_parked();

    let sent = fake.commands();
    let shown: Vec<_> = sent
        .iter()
        .map(|sent| (sent.method, sent.path.as_str()))
        .collect();
    assert_eq!(
        shown,
        vec![
            (Method::Post, "/api/sessions/a/rename"),
            (Method::Delete, "/api/sessions/b"),
        ],
        "both commands reached the helm, and the refused one did not"
    );
    assert_eq!(sent[0].body, Some(json!({ "title": "new" })));

    fake.reply(sent[0].id, 400, Some(json!("titles may not be empty ")));
    cx.run_until_parked();
    let refused = Outcome::Refused(Refusal {
        duplicate_identity: None,
        words: HostText::from_host("titles may not be empty"),
        status: 400,
        markers: Vec::new(),
    });
    let a_settled = Settled {
        outcome: refused.clone(),
        user_moved_on: false,
    };
    assert_eq!(*delivered.borrow(), vec![("rename a", a_settled.clone())]);
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(
            operations.in_flight(&OpKey::session("a")),
            None,
            "a settled"
        );
        assert_eq!(
            operations.in_flight(&OpKey::session("b")),
            Some(Work::Delete(DeleteGuard::NothingAlive)),
            "b is still in flight, as the Delete the command sent, guard included"
        );
        let failure = operations
            .failure(&OpKey::session("a"))
            .map(|failure| (failure.work, &failure.message));
        assert_eq!(
            failure,
            Some((
                Work::Rename,
                &HostText::from_host("titles may not be empty")
            ))
        );
        assert_eq!(
            operations.failure(&OpKey::session("b")),
            None,
            "a's refusal is a's alone"
        );
    });

    // A bare successful Delete answers `{}`: `archived` and the notice are left out when they say nothing.
    fake.reply(sent[1].id, 200, Some(json!({})));
    cx.run_until_parked();
    let b_settled = Settled {
        outcome: Outcome::Done(Some(json!({}))),
        user_moved_on: false,
    };
    assert_eq!(
        *delivered.borrow(),
        vec![("rename a", a_settled), ("delete b", b_settled)]
    );
    assert_eq!(
        cx.update(|cx| operations.read(cx).in_flight(&OpKey::session("b"))),
        None
    );
    assert!(
        cx.update(|cx| operations.read(cx).failure(&OpKey::session("a")).is_some()),
        "the premise: a's failure is still on its row"
    );

    let retry = ("a", rename("a", "newer"));
    start(&operations, retry, "rename a again", &delivered, cx).unwrap();
    assert_eq!(
        cx.update(|cx| operations.read(cx).failure(&OpKey::session("a")).cloned()),
        None,
        "starting again cleared the earlier failure"
    );
    cx.run_until_parked();
    let sent = fake.commands();
    fake.reply(sent[0].id, 409, None);
    cx.run_until_parked();
    let message = cx.update(|cx| {
        operations
            .read(cx)
            .failure(&OpKey::session("a"))
            .map(|failure| failure.message.clone())
    });
    assert_eq!(
        message,
        Some(HostText::from_host(
            "POST /api/sessions/[session]/rename: 409"
        )),
        "a refusal with no words names the command, not the session's id"
    );
}

/// A refusal can appear in the completion's dialog or on the session after the dialog closes.
/// Both need the raw identity. Even when their fallback wording matches, a newer conflict
/// must survive a Dismiss aimed at the old one.
#[gpui::test]
fn duplicate_refusals_keep_the_raw_identity_on_the_key_and_completion(cx: &mut TestAppContext) {
    use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, DuplicateIdentitySurface};

    let (mut fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    start(
        &operations,
        ("a", rename("a", "x")),
        "rename",
        &delivered,
        cx,
    )
    .unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 1);
    let duplicate = DuplicateIdentityRefusal {
        identity: "prod 1".into(),
        holder_name: Some("holder".into()),
        surface: DuplicateIdentitySurface::HostAction {
            host_name: "target".into(),
        },
    };
    fake.reply_duplicate(
        sent[0].id,
        409,
        vec![],
        Some(json!("prod<U+0020>1")),
        duplicate.clone(),
    );
    cx.run_until_parked();

    let Outcome::Refused(refusal) = &delivered.borrow()[0].1.outcome else {
        panic!("the duplicate must refuse the operation");
    };
    assert_eq!(refusal.duplicate_identity.as_ref(), Some(&duplicate));
    let line = cx.update(|cx| {
        operations
            .read(cx)
            .failure(&OpKey::session("a"))
            .unwrap()
            .clone()
    });
    assert_eq!(line.duplicate_identity.as_ref(), Some(&duplicate));
    let mut newer = line.clone();
    newer.duplicate_identity.as_mut().unwrap().identity = "prod<U+0020>1".into();
    assert!(!line.same_line(&newer));
}

/// A feature answers some refusals instead of showing them: the launcher asks its YOLO question on a 409 the helm
/// marked for confirmation, and keeps a launch's draft on a 504 whose work goes on. Words alone cannot carry that (they
/// are written for people and can quote a supervisor), and the store used to hand a completion nothing else. Specified:
/// a refused operation's completion gets the reply's status and its helm markers, as sent, beside its words; the key
/// records the words. Only a 504 with the helm's reply-bound marker starts a wait (R-4NHYT).
#[gpui::test]
fn a_refused_operation_keeps_its_status_and_markers_beside_its_words(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    start(
        &operations,
        ("a", rename("a", "x")),
        "marked",
        &delivered,
        cx,
    )
    .unwrap();
    start(
        &operations,
        ("b", rename("b", "y")),
        "timed out",
        &delivered,
        cx,
    )
    .unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 2, "the premise: both commands reached the helm");

    let markers = vec![HelmMarker::CreateUnaccepted, HelmMarker::YoloConfirmation];
    fake.reply_marked(
        sent[0].id,
        409,
        markers.clone(),
        Some(json!("confirm YOLO")),
    );
    fake.reply(sent[1].id, 504, Some(json!("the host did not answer")));
    cx.run_until_parked();

    let marked = Refusal {
        duplicate_identity: None,
        words: HostText::from_host("confirm YOLO"),
        status: 409,
        markers,
    };
    let timed_out = Refusal {
        duplicate_identity: None,
        words: HostText::from_host("the host did not answer"),
        status: 504,
        markers: Vec::new(),
    };
    let outcomes: Vec<_> = delivered
        .borrow()
        .iter()
        .map(|(label, settled)| (*label, settled.outcome.clone()))
        .collect();
    assert_eq!(
        outcomes,
        vec![
            ("marked", Outcome::Refused(marked.clone())),
            ("timed out", Outcome::Refused(timed_out.clone())),
        ]
    );
    assert!(marked.has(HelmMarker::YoloConfirmation));
    assert!(!timed_out.has(HelmMarker::YoloConfirmation));
    let recorded = cx.update(|cx| {
        operations
            .read(cx)
            .failure(&OpKey::session("a"))
            .map(|failure| failure.message.clone())
    });
    assert_eq!(
        recorded,
        Some(HostText::from_host("confirm YOLO")),
        "the key keeps the words"
    );
    // Exercise status and marker independently. Even a stray marker on a refusal with another status
    // can't turn it into a waiting line.
    for (status, markers, waiting) in [
        (504, vec![], false),
        (409, vec![HelmMarker::HostReplyBound], false),
        (504, vec![HelmMarker::HostReplyBound], true),
    ] {
        start(
            &operations,
            ("a", rename("a", "x")),
            "retry",
            &delivered,
            cx,
        )
        .unwrap();
        cx.run_until_parked();
        let [sent] = &fake.commands()[..] else {
            panic!("one Rename was sent")
        };
        fake.reply_marked(sent.id, status, markers, Some(json!("same words")));
        cx.run_until_parked();
        let tone = cx.update(|cx| {
            operations
                .read(cx)
                .failure(&OpKey::session("a"))
                .unwrap()
                .tone
        });
        assert_eq!(matches!(tone, Tone::ReplyBound(_)), waiting);
    }
}

/// Why this matters: while a Delete runs, its row says what is happening ("stopping the agent", "stopping its terminal
/// tabs" or "deleting", R-GDF5Z), and the only honest source for that is the precondition the
/// request actually carries. Were the in-flight work recorded apart from the command, a caller could start an
/// unconditional Delete while the row claimed there was nothing alive to stop.
///
/// Specification: for each guard, a started Delete is in flight as `Work::Delete` with the guard its command carries.
/// (Which query flag each guard puts on the route is the session list's, and its Delete tests check that.)
#[gpui::test]
fn a_delete_in_flight_reports_the_guard_its_command_sent(cx: &mut TestAppContext) {
    let guards = [
        ("a", DeleteGuard::Unconditional),
        ("b", DeleteGuard::AgentEnded),
        ("c", DeleteGuard::NothingAlive),
        ("d", DeleteGuard::NoTabs),
    ];
    let (mut fake, _connection) = connected(&guards.map(|(key, _)| key), cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    for (key, guard) in guards {
        let deleting = (key, delete(key, guard));
        start(&operations, deleting, "delete", &delivered, cx).unwrap();
    }
    cx.run_until_parked();
    assert_eq!(
        fake.commands().len(),
        guards.len(),
        "the premise: every Delete was sent"
    );
    for (key, guard) in guards {
        assert_eq!(
            cx.update(|cx| operations.read(cx).in_flight(&OpKey::session(key))),
            Some(Work::Delete(guard)),
            "{key} is in flight with its own guard"
        );
    }
}

/// The design's core claim: the store, not the view that started the work, owns its completion. The old GUI once lost
/// the outcome of a Delete, Stop or rename because the component whose scope held its task was unmounted (`auth.rs`'s
/// `GateState` at reference commit `24bc0580`). Specified: a Rename saved from an editor whose view is gone before the
/// reply still settles in the store: the session is no longer busy and its refusal is on its row.
#[gpui::test]
fn work_started_from_a_view_settles_after_the_view_is_gone(cx: &mut TestAppContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(vec![titled("old")]);
    cx.run_until_parked();
    let editor = open_editor("a", cx);
    cx.update(|cx| {
        editor.update(cx, |editor, cx| {
            assert!(editor.title.edit("new".to_owned()));
            editor.save(cx)
        })
    })
    .unwrap();
    let gone = editor.downgrade();
    drop(editor);
    cx.run_until_parked();
    assert!(gone.upgrade().is_none(), "the premise: the view is gone");
    let operations = operations(cx);
    assert_eq!(
        cx.update(|cx| operations.read(cx).in_flight(&OpKey::session("a"))),
        Some(Work::Rename),
        "the work outlived its view"
    );

    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: the save reached the helm");
    fake.reply(sent[0].id, 400, Some(json!("refused")));
    cx.run_until_parked();
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(
            operations.in_flight(&OpKey::session("a")),
            None,
            "the store settled it"
        );
        let failure = operations
            .failure(&OpKey::session("a"))
            .map(|failure| (failure.work, failure.message.clone()));
        assert_eq!(
            failure,
            Some((Work::Rename, HostText::from_host("refused")))
        );
    });
}

/// A Stop whose host could not close a tab, or a Replace whose removal of its source reported something, succeeded but
/// left words the row must show, in the place and for as long as a refusal's words. Specified: a note on a key shows as
/// its failure with the work and words given; a second note replaces it; starting work on the key clears it; and a
/// note on a retired store records nothing.
#[gpui::test]
fn a_partial_result_shows_where_a_refusal_does_until_the_next_start(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let first = operations(cx);
    let key = OpKey::session("a");
    let note = |operations: &Entity<Operations>, words: &str, cx: &mut TestAppContext| {
        let message = HostText::from_host(words);
        cx.update(|cx| {
            operations.update(cx, |operations, cx| {
                operations.note(&key, Work::Save, message, cx)
            })
        });
    };
    note(&first, "the tab stayed open", cx);
    note(&first, "the host kept one tab", cx);
    assert_eq!(
        cx.update(|cx| first.read(cx).failure(&key).cloned()),
        Some(Failure {
            duplicate_identity: None,
            work: Work::Save,
            message: HostText::from_host("the host kept one tab"),
            detail: None,
            tone: Tone::Danger,
            dismissed_wait: false,
            bulk_skip: None,
            recipe_users: Vec::new(),
            yolo_allowed_on: None,
            lingering_mismatch_at: None,
            dismissal_warnings: None,
        }),
        "the later note is what the row shows"
    );
    let delivered = Delivered::default();
    start(
        &first,
        ("a", rename("a", "new")),
        "rename a",
        &delivered,
        cx,
    )
    .unwrap();
    assert_eq!(
        cx.update(|cx| first.read(cx).failure(&key).cloned()),
        None,
        "starting work on the key cleared the note"
    );

    fake.break_channel();
    fake.connect(vec![sessions(&["a"])]);
    cx.run_until_parked();
    assert_eq!(
        start(&first, ("a", rename("a", "late")), "late", &delivered, cx),
        Err(NotStarted::Retired),
        "the premise: the reconnect retired the first store"
    );
    note(&first, "after the reset", cx);
    assert_eq!(
        cx.update(|cx| first.read(cx).failure(&key).cloned()),
        None,
        "the retired store recorded nothing"
    );
}

/// Forget the record on `key`, as a feature does once it has shown the refusal somewhere else.
fn forget(operations: &Entity<Operations>, key: &OpKey, cx: &mut TestAppContext) {
    cx.update(|cx| operations.update(cx, |operations, cx| operations.forget(key, cx)));
}

/// Settings shows a refused Update plan in a dialog while the user is still where they pressed, and the old app showed
/// that refusal only there; were the store's record left on the host's key, the host's row would report the one
/// refusal a second time. Specified: forgetting a key's recorded refusal removes it and notifies the store's observers
/// once; a refusal recorded on another key stays as it was; and forgetting a key with no record (the one just
/// forgotten, and one that never had any) changes nothing and does not notify.
#[gpui::test]
fn forgetting_a_refusal_drops_that_keys_record_alone_and_notifies(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&[], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let (shown, kept, never) = (OpKey::host("a"), OpKey::host("b"), OpKey::host("c"));
    for (key, id) in [(&shown, "a"), (&kept, "b")] {
        let save = save_on(&["hosts", id], "PUT /api/hosts/[host]");
        start_on(&operations, key, save, "save", &delivered, cx).unwrap();
    }
    cx.run_until_parked();
    let sent = fake.commands();
    fake.reply(sent[0].id, 409, Some(json!("the plan is stale")));
    fake.reply(sent[1].id, 422, Some(json!("the host is busy")));
    cx.run_until_parked();
    let failure = |key: &OpKey, cx: &mut TestAppContext| {
        cx.update(|cx| {
            operations
                .read(cx)
                .failure(key)
                .map(|failure| failure.message.clone())
        })
    };
    let busy = Some(HostText::from_host("the host is busy"));
    assert_eq!(
        failure(&shown, cx),
        Some(HostText::from_host("the plan is stale")),
        "the premise: the first host's refusal is recorded"
    );
    assert_eq!(failure(&kept, cx), busy, "the premise: so is the second's");

    let notified = Rc::new(Cell::new(0));
    let counted = notified.clone();
    let _observing =
        cx.update(|cx| cx.observe(&operations, move |_, _| counted.set(counted.get() + 1)));
    forget(&operations, &shown, cx);
    cx.run_until_parked();
    assert_eq!(failure(&shown, cx), None, "the forgotten record is gone");
    assert_eq!(failure(&kept, cx), busy, "another key's refusal stays");
    assert_eq!(notified.get(), 1, "forgetting a record notifies observers");

    forget(&operations, &shown, cx);
    forget(&operations, &never, cx);
    cx.run_until_parked();
    assert_eq!(notified.get(), 1, "forgetting nothing redraws nothing");
    assert_eq!(failure(&kept, cx), busy, "and changes nothing");
}

/// Forgetting answers a refusal the feature already showed. It must not reach work still out on the same key: that
/// work's busy state is what refuses a second request meanwhile, and its own refusal, which nothing has shown yet, must
/// still be recorded. Specified: with a save in flight on a host's key, a note made beside it (the one way a record
/// sits next to work in flight) is forgotten and the save is still in flight; the save then settles through its
/// completion, refused, and its refusal is recorded on the key.
#[gpui::test]
fn forgetting_leaves_work_in_flight_on_the_key_alone(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&[], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let key = OpKey::host("a");
    let save = save_on(&["hosts", "a"], "PUT /api/hosts/[host]");
    start_on(&operations, &key, save, "save", &delivered, cx).unwrap();
    let state = |cx: &mut TestAppContext| {
        cx.update(|cx| {
            let operations = operations.read(cx);
            let words = operations
                .failure(&key)
                .map(|failure| failure.message.clone());
            (operations.in_flight(&key), words)
        })
    };
    let out = Some(Work::Save);
    let left_over = HostText::from_host("left over");
    cx.update(|cx| {
        operations.update(cx, |operations, cx| {
            operations.note(&key, Work::Save, left_over.clone(), cx)
        })
    });
    let premise = "the premise: a record sits beside the work in flight";
    assert_eq!(state(cx), (out, Some(left_over)), "{premise}");
    forget(&operations, &key, cx);
    assert_eq!(state(cx), (out, None), "only the record went");

    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: one save reached the helm");
    fake.reply(sent[0].id, 409, Some(json!("refused")));
    cx.run_until_parked();
    let statuses: Vec<_> = delivered
        .borrow()
        .iter()
        .map(|(label, settled)| match &settled.outcome {
            Outcome::Refused(refusal) => (*label, refusal.status),
            other => panic!("{label} settled as {other:?}, not refused"),
        })
        .collect();
    assert_eq!(statuses, [("save", 409)], "the save's completion ran");
    let words = Some(HostText::from_host("refused"));
    assert_eq!(state(cx), (None, words), "and its refusal is recorded");
}

/// A reset drops the UI's waiting, never the helm's work: R-S6GA7 says dropping a waiter never cancels work the helm
/// accepted, and R-PFA82 that a completion queued across a reset must not reach the new UI session. Specified: with a
/// Rename and a Delete in flight, a reply already on the feed when the channel breaks reaches no completion, the
/// rebuilt session starts with nothing in flight, the GUI sends the helm nothing more (no cancel), the failures the
/// retired store recorded are gone with it, and the retired store starts nothing.
#[gpui::test]
fn a_reset_drops_pending_completions_without_cancelling_the_helms_work(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b", "c"], cx);
    let first = operations(cx);
    let delivered = Delivered::default();
    start(&first, ("c", rename("c", "x")), "rename c", &delivered, cx).unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    fake.reply(sent[0].id, 400, Some(json!("refused")));
    cx.run_until_parked();
    assert!(
        cx.update(|cx| first.read(cx).failure(&OpKey::session("c")).is_some()),
        "the premise: c's refusal is on its row"
    );
    delivered.borrow_mut().clear();

    start(
        &first,
        ("a", rename("a", "new")),
        "rename a",
        &delivered,
        cx,
    )
    .unwrap();
    let deleting = ("b", delete("b", DeleteGuard::Unconditional));
    start(&first, deleting, "delete b", &delivered, cx).unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 2, "the premise: both commands reached the helm");

    fake.reply(sent[0].id, 200, Some(json!({})));
    fake.break_channel();
    fake.connect(vec![sessions(&["a", "b", "c"])]);
    cx.run_until_parked();

    assert!(
        delivered.borrow().is_empty(),
        "no completion reached anyone"
    );
    assert!(
        fake.commands().is_empty(),
        "nothing was sent to undo the helm's work"
    );
    let second = operations(cx);
    assert_ne!(
        first.entity_id(),
        second.entity_id(),
        "the reconnect built a new store"
    );
    cx.update(|cx| {
        assert_eq!(
            first.read(cx).in_flight(&OpKey::session("b")),
            None,
            "the retired store holds nothing"
        );
        assert_eq!(
            first.read(cx).failure(&OpKey::session("c")),
            None,
            "its failures went with it"
        );
        assert_eq!(second.read(cx).in_flight(&OpKey::session("a")), None);
        assert_eq!(second.read(cx).in_flight(&OpKey::session("b")), None);
        assert_eq!(second.read(cx).failure(&OpKey::session("c")), None);
    });
    let late = ("a", rename("a", "late"));
    assert_eq!(
        start(&first, late, "late", &delivered, cx),
        Err(NotStarted::Retired)
    );
}

/// A completion that would move focus, open a dialog or switch sessions must first ask whether the user moved on
/// (R-51X61), and the answer has to come from the moment the work started, not when it settled.
/// Specified: work during which the user pressed a key settles with `user_moved_on`; work during which they did
/// nothing settles without it.
#[gpui::test]
fn a_completion_says_whether_the_user_moved_on_since_the_work_started(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b"], cx);
    let (_, window) = cx.add_window_view(|window, cx| {
        let main = cx.new(|cx| MainView::new(window, cx));
        Root::new(main, window, cx)
    });
    // Simulated windows start inactive, and an inactive window has no focus path for keys to follow.
    window.update(|window, _| window.activate_window());
    window.run_until_parked();
    // The main view's session list opens a session and tells the helm. Answer that first: the fake answers commands
    // in the order they were sent, and the replies below are for the renames.
    for command in fake.commands() {
        fake.reply(command.id, 204, None);
    }
    let operations = operations(window);
    let delivered = Delivered::default();

    start(
        &operations,
        ("a", rename("a", "x")),
        "typed",
        &delivered,
        window,
    )
    .unwrap();
    window.simulate_keystrokes("x");
    window.run_until_parked();
    let sent = fake.commands();
    fake.reply(sent[0].id, 200, None);
    window.run_until_parked();

    start(
        &operations,
        ("b", rename("b", "y")),
        "idle",
        &delivered,
        window,
    )
    .unwrap();
    window.run_until_parked();
    let sent = fake.commands();
    fake.reply(sent[0].id, 200, None);
    window.run_until_parked();

    let moved: Vec<_> = delivered
        .borrow()
        .iter()
        .map(|(label, settled)| (*label, settled.user_moved_on))
        .collect();
    assert_eq!(moved, vec![("typed", true), ("idle", false)]);
}

/// A save of something other than a session, as the settings and templates editors send: `PUT` on `path` with an
/// empty body. The route does not matter to the store, only that the command names its work.
fn save_on(path: &[&str], shown: &'static str) -> Command {
    let path = ApiPath::api(path).unwrap();
    Command::new(Work::Save, Method::Put, path, Some(json!({})), shown)
}

/// Adding a host and a confirmed Update answer 202: the helm accepted long work and carries on with it, reporting its
/// progress and result in the hosts it pushes. Settling that as done would claim a success nobody has seen yet, and
/// keeping the key busy would block the next action until the work ends. A new host has no id until the helm accepts
/// it, so its work goes under a fresh key of its own. Specified: a host addition under `OpKey::new_host_add` settles on
/// a 202 as accepted with the reply's body, its key is no longer busy, and nothing is recorded as a failure; a second
/// addition under another fresh key runs beside the first; and any other 2xx (a 201) still settles as done.
#[gpui::test]
fn an_accepted_reply_ends_the_work_without_claiming_success_or_failure(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&[], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let (first, second) = (OpKey::new_host_add(), OpKey::new_host_add());
    assert_ne!(
        first, second,
        "the premise: each addition has a key of its own"
    );
    let add = || {
        let path = ApiPath::api(&["hosts", "provision"]).unwrap();
        Command::new(
            Work::Save,
            Method::Post,
            path,
            Some(json!({})),
            "POST /api/hosts/provision",
        )
    };
    start_on(&operations, &first, add(), "add first", &delivered, cx).unwrap();
    start_on(&operations, &second, add(), "add second", &delivered, cx).unwrap();
    assert_eq!(
        cx.update(|cx| operations.read(cx).in_flight(&first)),
        Some(Work::Save),
        "the premise: the first addition holds its key"
    );
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(
        sent.len(),
        2,
        "the premise: both additions reached the helm"
    );
    fake.reply(
        sent[0].id,
        202,
        Some(json!({ "host_id": "h1", "run_id": "r1" })),
    );
    fake.reply(sent[1].id, 201, Some(json!({})));
    cx.run_until_parked();
    let outcomes: Vec<_> = delivered
        .borrow()
        .iter()
        .map(|(label, settled)| (*label, settled.outcome.clone()))
        .collect();
    assert_eq!(
        outcomes,
        vec![
            (
                "add first",
                Outcome::Accepted(Some(json!({ "host_id": "h1", "run_id": "r1" })))
            ),
            ("add second", Outcome::Done(Some(json!({})))),
        ]
    );
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(
            operations.in_flight(&first),
            None,
            "the accepted work no longer holds its key"
        );
        assert_eq!(operations.failure(&first), None, "and nothing failed");
    });
}

/// Settings saves the preferences and a host's settings, templates saves a template, and none of them is a session;
/// before the store took keys of other kinds, such work could not use it, and its busy state and refusals had nowhere
/// to live. Specified: work keyed by a host and by a template runs beside a session's, all three named by the same id
/// string, which must not make them collide; each is busy only on its own key (a second save of the host is refused,
/// the session is not); each refusal (the host's, then the template's) is recorded on its own key alone; and the
/// session's work settles with its own outcome.
#[gpui::test]
fn work_on_a_host_and_a_template_keeps_its_own_busy_state_and_refusal(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["x"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let (host, template, session) = (OpKey::host("x"), OpKey::template("x"), OpKey::session("x"));
    let host_save = || save_on(&["hosts", "x"], "PUT /api/hosts/[host]");
    start_on(&operations, &host, host_save(), "save host", &delivered, cx).unwrap();
    let template_save = save_on(&["templates", "x"], "PUT /api/templates/[template]");
    start_on(
        &operations,
        &template,
        template_save,
        "save template",
        &delivered,
        cx,
    )
    .unwrap();
    start(
        &operations,
        ("x", rename("x", "new")),
        "rename session",
        &delivered,
        cx,
    )
    .unwrap();
    assert_eq!(
        start_on(
            &operations,
            &host,
            host_save(),
            "save host again",
            &delivered,
            cx
        ),
        Err(NotStarted::Busy(Work::Save)),
        "one operation per key: the host's second save waits for its first"
    );
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(operations.in_flight(&host), Some(Work::Save));
        assert_eq!(operations.in_flight(&template), Some(Work::Save));
        assert_eq!(
            operations.in_flight(&session),
            Some(Work::Rename),
            "the same id string is another key"
        );
    });
    cx.run_until_parked();
    let sent = fake.commands();
    let paths: Vec<_> = sent.iter().map(|sent| sent.path.as_str()).collect();
    assert_eq!(
        paths,
        ["/api/hosts/x", "/api/templates/x", "/api/sessions/x/rename"],
        "the three commands reached the helm in order, and the refused one did not"
    );

    fake.reply(sent[0].id, 409, None);
    cx.run_until_parked();
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(operations.in_flight(&host), None, "the host's save settled");
        let words = HostText::from_host("PUT /api/hosts/[host]: 409");
        assert_eq!(
            operations
                .failure(&host)
                .map(|failure| (failure.work, &failure.message)),
            Some((Work::Save, &words)),
            "the refusal names the route with the host's id hidden"
        );
        assert_eq!(
            operations.failure(&template),
            None,
            "the host's refusal is the host's alone"
        );
        assert_eq!(operations.failure(&session), None);
        assert_eq!(
            operations.in_flight(&template),
            Some(Work::Save),
            "the template's save is still in flight"
        );
    });

    fake.reply(sent[1].id, 422, Some(json!("a template needs an agent")));
    fake.reply(sent[2].id, 200, None);
    cx.run_until_parked();
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(
            operations
                .failure(&template)
                .map(|failure| (failure.work, &failure.message)),
            Some((
                Work::Save,
                &HostText::from_host("a template needs an agent")
            )),
            "the template's refusal is on the template's key"
        );
        assert_eq!(operations.failure(&session), None, "and on no other");
        assert!(
            operations.failure(&host).is_some(),
            "the host's is still the host's"
        );
    });
    let outcomes: Vec<_> = delivered
        .borrow()
        .iter()
        .map(|(label, settled)| (*label, settled.outcome.clone()))
        .collect();
    assert_eq!(
        outcomes,
        vec![
            (
                "save host",
                Outcome::Refused(Refusal {
                    duplicate_identity: None,
                    words: HostText::from_host("PUT /api/hosts/[host]: 409"),
                    status: 409,
                    markers: Vec::new(),
                })
            ),
            (
                "save template",
                Outcome::Refused(Refusal {
                    duplicate_identity: None,
                    words: HostText::from_host("a template needs an agent"),
                    status: 422,
                    markers: Vec::new(),
                })
            ),
            ("rename session", Outcome::Done(None)),
        ]
    );
}

// ---- Saving drafts -------------------------------------------------------------------------------------------------

/// A stand-in for the Rename editor: the session it edits, its title draft, and what its completion saw.
struct Editor {
    session: String,
    title: Draft<String>,
    settled: Vec<Outcome>,
}

impl Editor {
    /// The editor's Save, as the Rename dialog will call it.
    fn save(&mut self, cx: &mut gpui::Context<Editor>) -> Result<(), NotStarted> {
        let session = self.session.clone();
        drafts::save(
            self,
            |editor| &mut editor.title,
            &OpKey::session(&session),
            |title| Ok(rename(&session, title)),
            cx,
            |editor, settled, _| editor.settled.push(settled.outcome.clone()),
        )
    }
}

/// An editor over session `key`'s title as the store holds it now.
fn open_editor(key: &str, cx: &mut TestAppContext) -> Entity<Editor> {
    let title = cx.update(|cx| {
        let store = session::current_store(cx).unwrap();
        store
            .read(cx)
            .collections()
            .get::<SessionRow>(key)
            .unwrap()
            .info
            .title
            .clone()
    });
    cx.new(|_| Editor {
        session: key.to_owned(),
        title: Draft::load(title),
        settled: Vec::new(),
    })
}

/// The sessions collection with one row, `a`, titled `title`.
fn titled(title: &str) -> CollectionState {
    let mut entry = session_entry("a");
    entry.value["title"] = json!(title);
    CollectionState {
        collection: Collection::Sessions,
        meta: meta(&["a"]),
        entries: vec![entry],
    }
}

/// R-P63VN names this test: load, save untouched, compare. An untouched draft must send back the
/// helm's own bytes; an editor that sent its escaped presentation, or trimmed or repaired the title, would rename the
/// session to something the user never typed. Specified: a title holding a direction override, a zero-width
/// character, a literal `<U+` and surrounding spaces, loaded from the store and saved untouched, goes out as exactly
/// those bytes.
#[gpui::test]
fn a_draft_saved_untouched_sends_the_helms_own_bytes(cx: &mut TestAppContext) {
    let raw = " fix\u{202E}lmth.exe <U+0041>\u{200B} ";
    let (mut fake, _connection) = started(cx);
    fake.connect(vec![titled(raw)]);
    cx.run_until_parked();
    let editor = open_editor("a", cx);
    assert_eq!(
        cx.update(|cx| editor.read(cx).title.value().clone()),
        raw,
        "the premise: loaded raw"
    );

    cx.update(|cx| editor.update(cx, |editor, cx| editor.save(cx)))
        .unwrap();
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].path, "/api/sessions/a/rename");
    assert_eq!(
        sent[0].body,
        Some(json!({ "title": raw })),
        "the title went out byte for byte"
    );
}

/// R-XRY0V, the Rename rule: a refusal leaves the draft and its error visible for correction, and R-68T9A adds that
/// a failed save is reported, never retried and never treated as saved. Specified: a touched draft follows no push;
/// a draft whose save is in flight says so and refuses edits, and a second Save meanwhile is refused; the refusal keeps
/// the typed title and the touched mark, records the helm's words, reaches the editor's completion, and sends nothing
/// more.
#[gpui::test]
fn a_refused_save_keeps_the_draft_and_is_not_retried(cx: &mut TestAppContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(vec![titled("old")]);
    cx.run_until_parked();
    let editor = open_editor("a", cx);
    let took =
        cx.update(|cx| editor.update(cx, |editor, _| editor.title.edit("bad\ttitle".to_owned())));
    assert!(took, "the premise: the field is touched");
    fake.push(CollectionChanges {
        collection: Collection::Sessions,
        meta: meta(&["a"]),
        upsert: titled("renamed elsewhere").entries,
        remove: vec![],
    });
    cx.run_until_parked();
    let pushed = cx.update(|cx| {
        let store = session::current_store(cx).unwrap();
        store
            .read(cx)
            .collections()
            .get::<SessionRow>("a")
            .unwrap()
            .info
            .title
            .clone()
    });
    assert_eq!(
        pushed, "renamed elsewhere",
        "the premise: the push reached the store"
    );
    let followed = cx.update(|cx| editor.update(cx, |editor, _| editor.title.follow(pushed)));
    assert!(!followed, "the push did not overwrite the touched draft");

    cx.update(|cx| editor.update(cx, |editor, cx| editor.save(cx)))
        .unwrap();
    assert!(
        cx.update(|cx| editor.read(cx).title.is_saving()),
        "the editor can draw its Save busy"
    );
    let late = cx.update(|cx| {
        editor.update(cx, |editor, _| {
            editor.title.edit("typed while saving".to_owned())
        })
    });
    assert!(!late, "an edit while saving is refused");
    let again = cx.update(|cx| editor.update(cx, |editor, cx| editor.save(cx)));
    assert_eq!(
        again,
        Err(NotStarted::Busy(Work::Rename)),
        "Save again while saving does nothing"
    );
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 1);
    fake.reply(sent[0].id, 400, Some(json!("a title is a single line")));
    cx.run_until_parked();

    let words = HostText::from_host("a title is a single line");
    cx.update(|cx| {
        let editor = editor.read(cx);
        assert_eq!(
            editor.title.value(),
            "bad\ttitle",
            "the typed title is still there"
        );
        assert!(editor.title.is_touched() && !editor.title.is_saving());
        assert_eq!(editor.title.refusal(), Some(&words));
        let refused = Refusal {
            duplicate_identity: None,
            words: words.clone(),
            status: 400,
            markers: Vec::new(),
        };
        assert_eq!(editor.settled, vec![Outcome::Refused(refused)]);
    });
    assert!(
        fake.commands().is_empty(),
        "the failed save was not retried"
    );
}

/// A stand-in for a template editor: one draft field, saved as work on the template it edits.
struct TemplateEditor {
    prompt: Draft<String>,
    settled: Vec<Outcome>,
}

impl TemplateEditor {
    /// The editor's Save: the prompt as the template's whole body, keyed by the template's name.
    fn save(&mut self, cx: &mut gpui::Context<TemplateEditor>) -> Result<(), NotStarted> {
        drafts::save(
            self,
            |editor| &mut editor.prompt,
            &OpKey::template("t"),
            |prompt| {
                let path = ApiPath::api(&["templates", "t"])?;
                let body = Some(json!({ "prompt": prompt }));
                Ok(Command::new(
                    Work::Save,
                    Method::Put,
                    path,
                    body,
                    "PUT /api/templates/[template]",
                ))
            },
            cx,
            |editor, settled, _| editor.settled.push(settled.outcome.clone()),
        )
    }
}

/// Drafts are not only session titles: the template and settings editors save drafts too, and `drafts::save` used to
/// take a session id. Specified: a draft saved under a template's key goes out as its editor's command, the
/// store shows the template's key busy (and no session's) while it is in flight, and once the helm answers the draft
/// is settled as saved and the editor's completion runs.
#[gpui::test]
fn a_draft_saves_as_work_on_a_template(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["t"], cx);
    let editor = cx.new(|_| TemplateEditor {
        prompt: Draft::load("old".to_owned()),
        settled: Vec::new(),
    });
    let took =
        cx.update(|cx| editor.update(cx, |editor, _| editor.prompt.edit("new prompt".to_owned())));
    assert!(took, "the premise: the field is touched");
    cx.update(|cx| editor.update(cx, |editor, cx| editor.save(cx)))
        .unwrap();
    let operations = operations(cx);
    cx.update(|cx| {
        let operations = operations.read(cx);
        assert_eq!(
            operations.in_flight(&OpKey::template("t")),
            Some(Work::Save)
        );
        assert_eq!(
            operations.in_flight(&OpKey::session("t")),
            None,
            "no session is busy"
        );
        assert!(editor.read(cx).prompt.is_saving());
    });
    cx.run_until_parked();
    let sent = fake.commands();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        (sent[0].method, sent[0].path.as_str()),
        (Method::Put, "/api/templates/t")
    );
    assert_eq!(sent[0].body, Some(json!({ "prompt": "new prompt" })));

    fake.reply(sent[0].id, 200, None);
    cx.run_until_parked();
    cx.update(|cx| {
        let editor = editor.read(cx);
        assert!(
            !editor.prompt.is_saving() && !editor.prompt.is_touched(),
            "the save counted as saved"
        );
        assert_eq!(editor.settled, vec![Outcome::Done(None)]);
        assert_eq!(operations.read(cx).in_flight(&OpKey::template("t")), None);
    });
}

// ---- A text field bound to a draft ---------------------------------------------------------------------------------

/// A stand-in editor with one text field bound to a draft, drawn in a window so the field is real: what a settings or
/// template field will be. Its field is whichever kind `make` builds; Enter in a field that submits saves it as work
/// on a template.
struct FieldEditor {
    prompt: DraftInput,
    settled: Vec<Outcome>,
}

impl FieldEditor {
    fn new(
        value: &str,
        make: MakeInput,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        let input = make(window, cx);
        let prompt = DraftInput::new(
            value,
            input,
            |editor: &mut Self| &mut editor.prompt,
            Self::submit,
            window,
            cx,
        );
        FieldEditor {
            prompt,
            settled: Vec::new(),
        }
    }

    /// Enter in the field.
    fn submit(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) {
        let _ = DraftInput::save(
            self,
            |editor| &mut editor.prompt,
            &OpKey::template("t"),
            |prompt| {
                let path = ApiPath::api(&["templates", "t"])?;
                let body = Some(json!({ "prompt": prompt }));
                Ok(Command::new(
                    Work::Save,
                    Method::Put,
                    path,
                    body,
                    "PUT /api/templates/[template]",
                ))
            },
            window,
            cx,
            |editor, settled, _| editor.settled.push(settled.outcome.clone()),
        );
    }
}

impl Render for FieldEditor {
    fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "field-box".into())
            .w(px(300.))
            .child(TextInput::new(
                "prompt",
                self.prompt.input(),
                "Prompt",
                HoverHelp::tooltip("The template's prompt"),
            ))
    }
}

/// How a test makes its editor's field: a one-line field ([`TextInputState::new`]) or a growing box.
type MakeInput = fn(&mut Window, &mut gpui::App) -> TextInputState;

/// A growing box four rows tall, as the old template prompt started.
fn growing_box(window: &mut Window, cx: &mut gpui::App) -> TextInputState {
    TextInputState::new_growing(4, window, cx)
}

/// A connected app with a window holding a [`FieldEditor`] over `value` in a field `make` builds, its field focused.
fn open_field<'a>(
    value: &str,
    make: MakeInput,
    cx: &'a mut TestAppContext,
) -> (FakeHelm, Entity<FieldEditor>, &'a mut VisualTestContext) {
    let (mut fake, _connection) = started(cx);
    fake.connect(vec![sessions(&[])]);
    cx.run_until_parked();
    let value = value.to_owned();
    let (editor, cx) = test_support::open_view(cx, move |window, cx| {
        FieldEditor::new(&value, make, window, cx)
    });
    test_support::click(cx, "field-box");
    (fake, editor, cx)
}

/// The field's text now.
fn shown(editor: &Entity<FieldEditor>, cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| editor.read(cx).prompt.input().text(cx).to_string())
}

/// Hand the field a pushed value, as the editor's store observer does.
fn push(editor: &Entity<FieldEditor>, value: &str, cx: &mut VisualTestContext) {
    let value = value.to_owned();
    cx.update(|window, cx| {
        editor.update(cx, |editor, cx| editor.prompt.follow(&value, window, cx))
    });
    test_support::settle(cx);
}

/// The rule the bound field exists to keep for every editor at once: a refresh never changes what the user is typing
/// (R-RBT5F), while a field the user has not touched shows the current value. Specified:
/// an untouched field shows a pushed value; once the user types, the draft holds the field's text and a later push
/// changes neither.
#[gpui::test]
fn a_bound_field_follows_pushes_until_the_user_types(cx: &mut TestAppContext) {
    let (_fake, editor, cx) = open_field("old", TextInputState::new, cx);
    push(&editor, "pushed", cx);
    assert_eq!(
        shown(&editor, cx),
        "pushed",
        "the untouched field followed the push"
    );
    keys(cx, "end x");
    assert_eq!(shown(&editor, cx), "pushedx", "the premise: the user typed");
    assert!(
        cx.update(|_, cx| editor.read(cx).prompt.draft().is_touched()),
        "and the draft knows it"
    );
    push(&editor, "pushed again", cx);
    assert_eq!(
        shown(&editor, cx),
        "pushedx",
        "the push left the typed text alone"
    );
    assert_eq!(
        cx.update(|_, cx| editor.read(cx).prompt.draft().value().clone()),
        "pushedx"
    );
}

/// While a save is in flight the text on screen must stay the text sent: a push shown then would display a value the
/// helm is not saving, and a keystroke taken then would be lost when the save's success clears the touched mark.
/// Specified: Enter saves the field's text; while it is in flight a typed letter and a push both leave the field as
/// sent; once the save is done the draft counts as saved and a letter typed then lands where the caret was, at the
/// start, which tells the field held read-only (caret untouched) from the backstop that puts the text back (caret moved
/// to the end) and from a field left read-only (the letter refused).
#[gpui::test]
fn a_bound_field_is_read_only_and_shows_no_push_while_saving(cx: &mut TestAppContext) {
    let (mut fake, editor, cx) = open_field("old", TextInputState::new, cx);
    keys(cx, "end x home enter");
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: Enter saved the field");
    assert_eq!(sent[0].body, Some(json!({ "prompt": "oldx" })));
    keys(cx, "y");
    push(&editor, "pushed", cx);
    assert_eq!(
        shown(&editor, cx),
        "oldx",
        "neither the letter nor the push changed the field mid-save"
    );
    fake.reply(sent[0].id, 200, None);
    test_support::settle(cx);
    assert!(
        cx.update(|_, cx| !editor.read(cx).prompt.draft().is_touched()),
        "the save counted as saved"
    );
    // The caret sits at the start. Putting the text back moves a one-line field's caret to the end, so had read-only
    // not kept "y" out, the backstop's put-back would leave this letter at the end instead; and had the save's end
    // not lifted read-only, the letter would not land at all.
    keys(cx, "z");
    assert_eq!(
        shown(&editor, cx),
        "zoldx",
        "once saved, the field takes typing again where the caret was"
    );
}

/// A save the helm refused leaves the draft as the user had it, but an untouched field did not follow pushes while it
/// was saving: saving it again must not send back a value someone else has since replaced. Specified: an untouched
/// field saved, pushed during the save, and refused takes up the pushed value; a touched one refused the same way keeps
/// the user's text.
#[gpui::test]
fn after_a_refused_save_only_an_untouched_field_takes_up_the_last_push(cx: &mut TestAppContext) {
    let (mut fake, editor, cx) = open_field("old", TextInputState::new, cx);
    keys(cx, "enter");
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: the untouched field was saved");
    push(&editor, "replaced elsewhere", cx);
    assert_eq!(
        shown(&editor, cx),
        "old",
        "the premise: not shown while saving"
    );
    fake.reply(sent[0].id, 409, Some(json!("changed meanwhile")));
    test_support::settle(cx);
    assert_eq!(
        shown(&editor, cx),
        "replaced elsewhere",
        "the untouched field took up the push after the refusal"
    );

    keys(cx, "end x enter");
    test_support::settle(cx);
    let sent = fake.commands();
    assert_eq!(sent.len(), 1, "the premise: the touched field was saved");
    push(&editor, "replaced again", cx);
    fake.reply(sent[0].id, 409, Some(json!("changed meanwhile")));
    test_support::settle(cx);
    assert_eq!(
        shown(&editor, cx),
        "replaced elsewherex",
        "the touched field kept the user's text"
    );
    let refusal = cx.update(|_, cx| editor.read(cx).prompt.draft().refusal().cloned());
    assert_eq!(
        refusal,
        Some(HostText::from_host("changed meanwhile")),
        "and holds the refusal to show"
    );
}

/// The draft-bound field must work over both kinds of field the editors to come will use: one-line fields and the
/// growing box. Specified, over a growing box: an untouched box follows a push; typing a line break mirrors the
/// two-line text into the draft and saves nothing (Enter, which saves a one-line field, is a line break here); a push
/// after that leaves the typed text alone.
#[gpui::test]
fn a_bound_growing_box_mirrors_line_breaks_and_follows_pushes_until_touched(
    cx: &mut TestAppContext,
) {
    let (mut fake, editor, cx) = open_field("old", growing_box, cx);
    push(&editor, "first line", cx);
    assert_eq!(
        shown(&editor, cx),
        "first line",
        "the untouched box followed the push"
    );
    keys(cx, "end enter x");
    test_support::settle(cx);
    assert_eq!(
        shown(&editor, cx),
        "first line\nx",
        "Enter typed a line break"
    );
    assert_eq!(
        cx.update(|_, cx| editor.read(cx).prompt.draft().value().clone()),
        "first line\nx"
    );
    assert!(fake.commands().is_empty(), "Enter saved nothing");
    push(&editor, "pushed meanwhile", cx);
    assert_eq!(
        shown(&editor, cx),
        "first line\nx",
        "the push left the typed text alone"
    );
}

// ---- Commands without a key: writes nobody shows, and reads ----------------------------------------------------------

/// A write whose result no control shows (a remembered preference, the automatic seen mark) goes around the store,
/// and before `operations::send` existed each such caller worded its refusal with its own copy of the store's rule,
/// which drifts the moment either side changes. Specified, without a channel: any 2xx (a 202's and a body-less 204's
/// included) hands on the reply's body as sent; a refusal is the helm's words trimmed, or the JSON it sent, or, with no
/// words, the command as `shown` names it and the status, the store's wording (`Outcome::Refused`); a lost command
/// says so.
#[test]
fn a_keyless_sends_answer_is_its_body_and_its_refusal_is_worded_as_an_operations() {
    use farhelm_helm_client::CommandError;
    use farhelm_proto::ui_channel::Reply;

    let answered = |status, body| {
        let reply = Ok(Reply {
            duplicate_identity: None,
            id: 0,
            status,
            markers: Vec::new(),
            body,
        });
        operations::answer(reply, "PUT /api/x").map_err(|failure| failure.words)
    };
    assert_eq!(
        answered(200, Some(json!({ "a": 1 }))),
        Ok(Some(json!({ "a": 1 })))
    );
    assert_eq!(
        answered(202, Some(json!("later"))),
        Ok(Some(json!("later")))
    );
    assert_eq!(answered(204, None), Ok(None));
    let refused = |words: &str| Err(HostText::from_host(words));
    assert_eq!(
        answered(400, Some(json!(" not here "))),
        refused("not here")
    );
    assert_eq!(
        answered(409, Some(json!({ "error": "busy" }))),
        refused(r#"{"error":"busy"}"#)
    );
    assert_eq!(answered(404, None), refused("PUT /api/x: 404"));
    assert_eq!(answered(500, Some(json!(" "))), refused("PUT /api/x: 500"));
    assert_eq!(
        answered(500, Some(json!("\u{a0}"))),
        refused("PUT /api/x: 500")
    );
    assert_eq!(
        operations::answer(Err(CommandError::Reset), "PUT /api/x").map_err(|failure| failure.words),
        refused("the connection to the helm is resetting")
    );
}

/// The point of the keyless send is that a write around the store and an operation through it say the helm's reason
/// the same way, so the test compares the two on the wire rather than against a copy of the rule. Specified: with no
/// UI session `operations::send` sends nothing and says so; with one it sends the caller's method, path and body; a
/// 200's body reaches its callback, which may read the store; a refusal without words, and one with untrimmed words,
/// reach it in exactly the words an operation refused with the same reply records on its key; and a send made before
/// the channel breaks never calls back.
#[gpui::test]
fn a_keyless_send_hands_back_the_body_or_the_refusal_an_operation_would_record(
    cx: &mut TestAppContext,
) {
    /// Each answer, and whether the store could be read from the callback that received it.
    type Answers = Rc<RefCell<Vec<(Result<Option<serde_json::Value>, HostText>, bool)>>>;
    let send = |answers: &Answers, cx: &mut TestAppContext| {
        let answers = answers.clone();
        cx.update(move |cx| {
            let path = ApiPath::api(&["example"]).unwrap();
            let body = Some(json!({ "width": 240 }));
            operations::send(
                Method::Put,
                path,
                body,
                "PUT /api/example",
                cx,
                move |answer, cx| {
                    let store_read = session::current_store(cx).is_some_and(|store| {
                        let _ = store.read(cx).collections();
                        true
                    });
                    answers.borrow_mut().push((answer, store_read))
                },
            )
        })
    };
    let answers = Answers::default();
    assert!(!send(&answers, cx), "with no connection, nothing is sent");
    let (mut fake, _connection) = connected(&["a"], cx);

    assert!(
        send(&answers, cx),
        "the premise: a live UI session sends it"
    );
    cx.run_until_parked();
    let sent = fake.commands();
    let shown: Vec<_> = sent
        .iter()
        .map(|sent| (sent.method, sent.path.as_str(), sent.body.clone()))
        .collect();
    assert_eq!(
        shown,
        vec![(Method::Put, "/api/example", Some(json!({ "width": 240 })))]
    );
    fake.reply(sent[0].id, 200, Some(json!({ "sidebar_width": 240 })));
    cx.run_until_parked();
    assert_eq!(
        *answers.borrow(),
        vec![(Ok(Some(json!({ "sidebar_width": 240 }))), true)],
        "the body arrived, and its callback read the store"
    );

    // The same two refusals, once to a keyless send and once to an operation: the words must match.
    let operations = operations(cx);
    let delivered = Delivered::default();
    for (status, body) in [
        (409, None),
        (400, Some(json!("  titles may not be empty "))),
    ] {
        answers.borrow_mut().clear();
        assert!(send(&answers, cx), "the premise: the send is sent");
        start(
            &operations,
            ("a", rename("a", "x")),
            "rename",
            &delivered,
            cx,
        )
        .unwrap();
        cx.run_until_parked();
        let sent = fake.commands();
        assert_eq!(sent.len(), 2, "the premise: both commands reached the helm");
        for command in &sent {
            fake.reply(command.id, status, body.clone());
        }
        cx.run_until_parked();
        let recorded = cx.update(|cx| {
            operations
                .read(cx)
                .failure(&OpKey::session("a"))
                .map(|failure| failure.message.clone())
        });
        let Some(recorded) = recorded else {
            panic!("the premise: the operation's refusal is recorded on its key");
        };
        let words = |shown: &str| {
            recorded
                .raw()
                .replace("POST /api/sessions/[session]/rename", shown)
        };
        assert_eq!(
            *answers.borrow(),
            vec![(Err(HostText::from_host(words("PUT /api/example"))), true)],
            "a {status} reached the send in the operation's words, naming the send"
        );
    }

    assert!(send(&answers, cx), "the premise: the last send is sent");
    cx.run_until_parked();
    assert_eq!(
        fake.commands().len(),
        1,
        "the premise: the last send reached the helm"
    );
    answers.borrow_mut().clear();
    fake.break_channel();
    cx.run_until_parked();
    assert!(
        answers.borrow().is_empty(),
        "the send the reset dropped never called back"
    );
}

// ---- Reads ----------------------------------------------------------------------------------------------------------

/// Every read a feature makes (the quick switcher's listing, the launcher's and Settings' lookups) shows a failure in
/// the same words an operation's refusal uses, so the helm's reason reads the same wherever it surfaces; before this
/// helper each read copied that wording. Specified: any 2xx body (a 202's included) decodes as the caller's type; a
/// refusal is the helm's words trimmed, or the JSON it sent, or, with no words, the read as `shown` names it and the
/// status, exactly as the store words a refusal (`Outcome::Refused`); a body that does not decode, a 2xx with no body,
/// and a channel error each say so.
#[test]
fn a_reads_answer_decodes_and_its_refusal_is_worded_as_an_operations() {
    use farhelm_helm_client::CommandError;
    use farhelm_proto::ui_channel::Reply;

    let decoded = |status, body| {
        let reply = Ok(Reply {
            duplicate_identity: None,
            id: 0,
            status,
            markers: Vec::new(),
            body,
        });
        operations::decode::<Vec<String>>(
            operations::answer(reply, "GET /api/x").map_err(|failure| failure.words),
            "GET /api/x",
        )
    };
    let words = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(decoded(200, Some(json!(["a", "b"]))), Ok(words.clone()));
    assert_eq!(decoded(202, Some(json!(["a", "b"]))), Ok(words));
    let refused = |words: &str| Err(HostText::from_host(words));
    assert_eq!(decoded(400, Some(json!(" not here "))), refused("not here"));
    assert_eq!(
        decoded(409, Some(json!({ "error": "busy" }))),
        refused(r#"{"error":"busy"}"#)
    );
    assert_eq!(decoded(404, None), refused("GET /api/x: 404"));
    assert_eq!(decoded(500, Some(json!(""))), refused("GET /api/x: 500"));
    let wrong_shape = decoded(200, Some(json!({ "x": 1 })));
    let prefix = "Couldn't read the helm's response to GET /api/x: ";
    assert!(
        matches!(&wrong_shape, Err(words) if words.raw().starts_with(prefix)),
        "an answer of the wrong shape says so: {wrong_shape:?}"
    );
    assert_eq!(
        decoded(204, None),
        refused("The helm returned an empty response to GET /api/x")
    );
    assert_eq!(
        operations::decode::<Vec<String>>(
            operations::answer(Err(CommandError::Reset), "GET /api/x")
                .map_err(|failure| failure.words),
            "GET /api/x"
        ),
        refused("the connection to the helm is resetting")
    );
}

/// A read is the one way a feature asks the helm for something it does not push, so it must reach the helm as a plain
/// GET on the caller's route and come back to the caller, free to read the store when it does (a callback run inside
/// the UI session's update would panic on that), and a read that a reset made pointless must not come back at all (the
/// reset already reports the lost connection). Specified: with no connection, and with a connection that has no UI
/// session yet, `operations::read` sends nothing and says so; with one, it sends a GET with no body on its path, and
/// its callback receives the decoded answer and can read the store; a read sent before the channel breaks never calls
/// back.
#[gpui::test]
fn a_read_sends_a_get_and_hands_back_the_answer_unless_a_reset_drops_it(cx: &mut TestAppContext) {
    /// Each answer, and whether the store could be read from the callback that received it.
    type Answers = Rc<RefCell<Vec<(Result<Vec<String>, HostText>, bool)>>>;
    let send = |answers: &Answers, cx: &mut TestAppContext| {
        let answers = answers.clone();
        cx.update(move |cx| {
            let path = ApiPath::api(&["example"]).unwrap();
            operations::read(path, "GET /api/example", cx, move |answer, cx| {
                let store_read = session::current_store(cx).is_some_and(|store| {
                    let _ = store.read(cx).collections();
                    true
                });
                answers.borrow_mut().push((answer, store_read))
            })
        })
    };
    let answers = Answers::default();
    assert!(!send(&answers, cx), "with no connection, nothing is sent");
    let (mut fake, _connection) = started(cx);
    assert!(
        !send(&answers, cx),
        "with a connection but no UI session yet, nothing is sent"
    );
    fake.connect(vec![sessions(&[])]);
    cx.run_until_parked();

    assert!(
        send(&answers, cx),
        "the premise: a live UI session sends it"
    );
    cx.run_until_parked();
    let sent = fake.commands();
    let shown: Vec<_> = sent
        .iter()
        .map(|sent| (sent.method, sent.path.as_str(), sent.body.clone()))
        .collect();
    assert_eq!(shown, vec![(Method::Get, "/api/example", None)]);
    fake.reply(sent[0].id, 200, Some(json!(["h1"])));
    cx.run_until_parked();
    assert_eq!(
        *answers.borrow(),
        vec![(Ok(vec!["h1".to_owned()]), true)],
        "the answer arrived, and its callback read the store"
    );

    assert!(send(&answers, cx), "the premise: the second read is sent");
    cx.run_until_parked();
    let second = fake.commands();
    assert_eq!(
        second.len(),
        1,
        "the premise: the second read reached the helm"
    );
    fake.break_channel();
    cx.run_until_parked();
    assert_eq!(
        answers.borrow().len(),
        1,
        "the read the reset dropped never called back"
    );
}

// ---- Classifying work ----------------------------------------------------------------------------------------------

/// The kinds of work the operation store defined when the two classifications were added, each with what it is decided
/// to be: whether it creates a session, then whether it changes the host registry. One Delete stands for all its
/// guards, since the guard never changes either answer. A kind of work added later is pinned in its own area's tests,
/// not here (this file is not an extension point). A slice, so its type carries no length to edit.
const CLASSIFIED: &[(Work, bool, bool)] = &[
    (Work::Rename, false, false),
    (Work::Delete(DeleteGuard::Unconditional), false, false),
    (Work::Save, false, false),
    (Work::Stop, false, false),
    (Work::Replace, true, false),
    (Work::Seen { read: true }, false, false),
    (Work::Restart, true, false),
    (Work::Probe, false, true),
    (Work::Setup, false, true),
    (Work::TunnelOpen, false, false),
    (Work::TunnelClose, false, false),
    (Work::Launch, true, false),
    (Work::RemoveHost, false, true),
    (Work::Answer, false, false),
];

/// The host registry's side refuses a Remove while a session is being created anywhere (and is to refuse Add host and
/// a host's destination save), and is to read "being created" from this method alone, so one flipped arm silently lets
/// a host go mid-launch or blocks it for nothing. Specified: of the kinds of work in the table, New and Clone
/// (`Launch`), `Restart` and `Replace` create a session, and no other does.
#[test]
fn work_that_creates_a_session_is_launch_restart_and_replace() {
    for &(work, creates, _) in CLASSIFIED {
        assert_eq!(work.creates_a_session(), creates, "{work:?}");
    }
}

/// The launcher refuses a launch while the host registry is changing, reading "changing" from this method alone,
/// so one flipped arm lets a launch race a registry change or blocks it for nothing. Specified: of the kinds of work in
/// the table, a host `Probe`, a host `Setup` and a `RemoveHost` change the registry, and no other does, a host's
/// destination `Save` included (launches do not refuse during it).
#[test]
fn work_that_changes_the_host_registry_is_probe_setup_and_remove_host() {
    for &(work, _, changes) in CLASSIFIED {
        assert_eq!(work.changes_host_registry(), changes, "{work:?}");
    }
}

// ---- Holds ---------------------------------------------------------------------------------------------------------

/// Hold `key` for `work` in `operations`.
fn hold(
    operations: &Entity<Operations>,
    key: &OpKey,
    work: Work,
    cx: &mut TestAppContext,
) -> Result<(), NotStarted> {
    cx.update(|cx| operations.update(cx, |operations, cx| operations.hold(key, work, cx)))
}

/// Release `key`'s hold in `operations`.
fn release(operations: &Entity<Operations>, key: &OpKey, cx: &mut TestAppContext) {
    cx.update(|cx| operations.update(cx, |operations, cx| operations.release(key, cx)));
}

/// What `operations` reports in flight on `key`.
fn in_flight(
    operations: &Entity<Operations>,
    key: &OpKey,
    cx: &mut TestAppContext,
) -> Option<Work> {
    cx.update(|cx| operations.read(cx).in_flight(key))
}

/// An individual goal check and a batch can reserve the same work. Only a batch's Restart and Replace
/// get the queued line, and releasing a row must leave no indication for the next owner of the key.
#[gpui::test]
fn only_bulk_starts_report_a_queued_hold(cx: &mut TestAppContext) {
    let (_fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let key = OpKey::session("a");
    cx.update(|cx| {
        operations.update(cx, |ops, cx| {
            for work in [Work::Restart, Work::Replace] {
                ops.hold_queued(&key, work, cx).unwrap();
                assert_eq!(ops.in_flight(&key), Some(work));
                assert_eq!(ops.queued(&key), Some(work));
                ops.release(&key, cx);
                assert_eq!(ops.queued(&key), None);

                ops.hold(&key, work, cx).unwrap();
                assert_eq!(ops.in_flight(&key), Some(work));
                assert_eq!(ops.queued(&key), None);
                ops.release(&key, cx);
            }
            ops.hold_queued(&key, Work::Stop, cx).unwrap();
            assert_eq!(ops.in_flight(&key), Some(Work::Stop));
            assert_eq!(ops.queued(&key), None);
        });
    });
}

/// Why this matters: a bulk Stop or Delete row queued behind its host's other rows must read as pending everywhere the
/// store is read (R-7VQSH: "Accepted queued rows stay pending until done"), or another action
/// could start on it before its turn. Specified: a held Delete is reported by `in_flight` and `any_in_flight` as that
/// Delete, guard included, a start on the key is refused as busy with it, and nothing is sent.
#[gpui::test]
fn a_hold_reads_as_its_work_in_flight_and_refuses_a_start(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let key = OpKey::session("a");
    let work = Work::Delete(DeleteGuard::NothingAlive);
    hold(&operations, &key, work, cx).unwrap();
    assert_eq!(in_flight(&operations, &key, cx), Some(work));
    assert!(cx.update(|cx| {
        operations
            .read(cx)
            .any_in_flight(|running| matches!(running, Work::Delete(_)))
    }));
    let delivered = Delivered::default();
    assert_eq!(
        start(
            &operations,
            ("a", rename("a", "x")),
            "rename a",
            &delivered,
            cx
        ),
        Err(NotStarted::Busy(work))
    );
    cx.run_until_parked();
    assert!(fake.commands().is_empty(), "a hold sends nothing");
}

/// Why this matters: a hold is a reservation like a start, so it must obey the same exclusion and never outlive a
/// retired store, or a queued row could take a key that another request owns. Specified: holding a key with a Rename in
/// flight is refused as busy with it and leaves the Rename in flight; holding on a store a reset retired is refused as
/// retired and holds nothing.
#[gpui::test]
fn a_hold_is_refused_on_a_busy_key_and_by_a_retired_store(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b"], cx);
    let first = operations(cx);
    let delivered = Delivered::default();
    let key = OpKey::session("a");
    start(&first, ("a", rename("a", "x")), "rename a", &delivered, cx).unwrap();
    assert_eq!(
        hold(&first, &key, Work::Stop, cx),
        Err(NotStarted::Busy(Work::Rename))
    );
    assert_eq!(in_flight(&first, &key, cx), Some(Work::Rename));

    fake.break_channel();
    cx.run_until_parked();
    let b = OpKey::session("b");
    assert_eq!(hold(&first, &b, Work::Stop, cx), Err(NotStarted::Retired));
    assert_eq!(in_flight(&first, &b, cx), None);
}

/// Why this matters: a hold starts the row's new work as far as the user can see, and the old app cleared a row's error
/// when it admitted a bulk row, as a start clears the key's last failure. Specified: with a partial result recorded on
/// a, holding a clears it.
#[gpui::test]
fn holding_clears_the_keys_last_failure(cx: &mut TestAppContext) {
    let (_fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let key = OpKey::session("a");
    cx.update(|cx| {
        operations.update(cx, |operations, cx| {
            operations.note(
                &key,
                Work::Stop,
                HostText::from_host("a tab stayed open"),
                cx,
            )
        })
    });
    assert!(
        cx.update(|cx| operations.read(cx).failure(&key).is_some()),
        "the premise"
    );
    hold(&operations, &key, Work::Stop, cx).unwrap();
    assert_eq!(
        cx.update(|cx| operations.read(cx).failure(&key).cloned()),
        None
    );
}

/// Why this matters: the holder releases a row right before its turn's request, which must then start; and a release
/// that came late (after the hold already gave way to the real request) must not drop the live request's entry, or the
/// row would read idle and refuse nothing while its Stop is out. Specified: releasing a held Stop leaves nothing in
/// flight and a Stop then starts and is sent; a second release of the same work leaves that Stop in flight.
#[gpui::test]
fn release_ends_only_a_hold_never_a_started_request(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let operations = operations(cx);
    let key = OpKey::session("a");
    hold(&operations, &key, Work::Stop, cx).unwrap();
    release(&operations, &key, cx);
    assert_eq!(in_flight(&operations, &key, cx), None);

    let stop = Command::new(
        Work::Stop,
        Method::Post,
        ApiPath::api(&["sessions", "a", "stop"]).unwrap(),
        Some(json!({})),
        "POST /api/sessions/[session]/stop",
    );
    let delivered = Delivered::default();
    start(&operations, ("a", stop), "stop a", &delivered, cx).unwrap();
    cx.run_until_parked();
    assert_eq!(fake.commands().len(), 1, "the Stop was sent");
    release(&operations, &key, cx);
    assert_eq!(
        in_flight(&operations, &key, cx),
        Some(Work::Stop),
        "the started Stop stays in flight"
    );
}

/// Why this matters: holds belong to their UI session; one that outlived a reset would leave a row pending for good
/// and, as a Delete, hold the automatic selection back forever. Specified: a held Delete on a is gone from the store a
/// reset retired.
#[gpui::test]
fn a_reset_drops_holds(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a"], cx);
    let first = operations(cx);
    let key = OpKey::session("a");
    let work = Work::Delete(DeleteGuard::NothingAlive);
    hold(&first, &key, work, cx).unwrap();

    fake.break_channel();
    cx.run_until_parked();
    assert_eq!(in_flight(&first, &key, cx), None);
}

/// Why this matters: a held key must refuse exactly what a started one does, or a queued bulk row could be taken by
/// another action, or hold a key a start could not. This pins that holds and starts refuse alike today, including the
/// two cases no other test covers: holding a key already held, and a refused start leaving the hold in place. A new
/// admission rule needs its own case here. Specified: on a key with a Rename in flight, on a key already held for a
/// Stop, and on a store a reset retired, a hold and a start are refused with the same reason (busy with that Rename,
/// busy with that Stop, retired), and the key's work is left as it was.
#[gpui::test]
fn a_hold_and_a_start_are_refused_alike(cx: &mut TestAppContext) {
    let (mut fake, _connection) = connected(&["a", "b", "c"], cx);
    let operations = operations(cx);
    let delivered = Delivered::default();
    let (a, b, c) = (
        OpKey::session("a"),
        OpKey::session("b"),
        OpKey::session("c"),
    );
    start(
        &operations,
        ("a", rename("a", "x")),
        "rename a",
        &delivered,
        cx,
    )
    .unwrap();
    hold(&operations, &b, Work::Stop, cx).unwrap();

    for (key, session, busy) in [(&a, "a", Work::Rename), (&b, "b", Work::Stop)] {
        assert_eq!(
            hold(&operations, key, Work::Stop, cx),
            Err(NotStarted::Busy(busy)),
            "a hold on {session}"
        );
        let again = (session, rename(session, "y"));
        assert_eq!(
            start(&operations, again, "again", &delivered, cx),
            Err(NotStarted::Busy(busy)),
            "a start on {session}"
        );
        assert_eq!(
            in_flight(&operations, key, cx),
            Some(busy),
            "{session} is unchanged"
        );
    }

    fake.break_channel();
    cx.run_until_parked();
    assert_eq!(
        hold(&operations, &c, Work::Stop, cx),
        Err(NotStarted::Retired)
    );
    assert_eq!(
        start(
            &operations,
            ("c", rename("c", "z")),
            "rename c",
            &delivered,
            cx
        ),
        Err(NotStarted::Retired)
    );
}
