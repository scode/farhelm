//! Tests of the list's query: the status segments and the query they send with the rail's host, the open session every
//! send names and the send a new open session makes, the empty answer's sentence and links, the heading and segments
//! before the first listing, and the query's body, bookkeeping, refusal wording, empty-answer rule and switcher-pick
//! rule as pure functions. The open session a filter hides is `session_pane/carried_tests.rs`'s.
//!
//! Like the rail's tests, these run the real main view over the helm client's fake, which hands the test every command
//! the window sent, and read controls from GPUI's driver record of the frame by their ids: the segments are
//! `session-status-<label>`, the sentence `filter-empty`, its links `filter-show-all-hosts` and
//! `filter-show-all-statuses`. They share the rail's fixtures (`host_rail/tests.rs`): sessions a and b on host 2, a
//! open, over the local host, the long-named host 3 and host 2. The radio group's own keys (one tab stop, the arrows
//! moving and choosing with wrap, Space) are pinned by `components/tests.rs`
//! (`the_arrows_move_a_radio_groups_choice_and_focus_wrapping_past_unavailable_options`,
//! `tab_enters_a_radio_group_at_its_choice_and_leaves_it_in_one_press`,
//! `space_chooses_a_focused_radio_and_enter_goes_on_to_the_owner`); here only the old status spec's one arrow case
//! is checked, for the query it sends.

use farhelm_helm_client::CommandError;
use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{Availability, CollectionMeta, ListCounts, Reply, SessionRow};
use gpui::{Role, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::{CUT_SENTENCE, Choice, Empty, Query, Status, empty, pick_hidden, refusal_sentence};
use crate::host_text::HostText;
use crate::operations;
use crate::session_list::host_rail::tests::{
    answer_everything, filtered, fleet_hosts, hosts, hover_help, label, node, one_query, pressed,
    queries, sent_queries, snapshot,
};
use crate::session_list::tests::{
    carrying, change, collections, listing, open_main, painted, preferences, selected, session,
};
use crate::test_support::{self, click, focused_id, frame, keys};

// ---- Fixtures ------------------------------------------------------------------------------------------------------

/// The long-named host 3's sentence form: the short name the rail's fixture gives it.
const HOST_3: &str = "Build fleet with a deliberately long caption";

/// Accept every query the window sent since the last look, after pushing the empty answer the helm would serve for the
/// last of them (0 of 2 sessions matched, complete); `gone` are the rows the answer takes away. Every caller has a
/// open, so the answer carries a outside the list as the helm carries the session its query names; an answer without
/// it would tell the list a was deleted, so `gone` never names a.
fn answer_empty(fake: &mut FakeHelm, cx: &mut VisualTestContext, gone: &[&str]) {
    let sent = queries(fake);
    assert_eq!(selected(cx).as_deref(), Some("a"), "the premise: a is open");
    fake.push(change(carrying(filtered(&[], 2, 0), "a"), &[], gone));
    for (command, _) in sent {
        fake.reply(command.id, 204, None);
    }
    cx.run_until_parked();
}

/// Take the one query the window sent since the last look, check that its body is `body`, and accept it.
fn accept_one(fake: &mut FakeHelm, cx: &mut VisualTestContext, body: Value) {
    let (query, sent) = one_query(fake);
    assert_eq!(sent, body);
    fake.reply(query.id, 204, None);
    cx.run_until_parked();
}

/// The ids of the empty sentence's links the frame drew, left to right.
fn links(cx: &mut VisualTestContext) -> Vec<&'static str> {
    let nodes = frame(cx);
    let mut drawn: Vec<(f32, &'static str)> = ["filter-show-all-hosts", "filter-show-all-statuses"]
        .into_iter()
        .filter_map(|id| node(&nodes, id).map(|node| (f32::from(node.bounds.left()), id)))
        .collect();
    drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
    drawn.into_iter().map(|(_, id)| id).collect()
}

/// A row as the switcher's read lists it: session `key` on `host`, in the status named by `state`.
fn row(key: &'static str, host: i64, state: &str) -> SessionRow {
    session(key)
        .host(host)
        .status(json!({ "state": state }))
        .row()
}

/// New and Clone keep either matching filter independently (R-9DXX9). A blocked Running row is a Waiting match,
/// and an unknown status in a create reply matches none of the three live segments.
#[test]
fn a_launch_keeps_each_filter_that_shows_it() {
    use farhelm_proto::SessionStatus::{Running, Unknown};

    let query = Query {
        host: Some(2),
        status: Status::Waiting,
    };
    assert_eq!(query.including_launch(Some(2), &Running, true), query);
    assert_eq!(
        query.including_launch(Some(3), &Running, true),
        Query {
            host: None,
            ..query
        }
    );
    assert_eq!(
        query.including_launch(Some(2), &Running, false),
        Query {
            status: Status::All,
            ..query
        }
    );
    assert_eq!(
        query.including_launch(Some(3), &Unknown, false),
        Query::default()
    );
}

// ---- The segments --------------------------------------------------------------------------------------------------

/// The segments are a native radio group in the old app (`role="radiogroup"`, "Session status"), and their words and
/// hover help are how a user learns that Idle leaves out ended sessions while All keeps them. Specified: the group is
/// drawn as a radio group named "Session status" with All checked; its four options, in order, are radio buttons named
/// All, Running, Waiting and Idle, each with the old hover help; with host 3 chosen, the chip is drawn after the
/// segments in their row (to their right on the same line, or below them).
#[gpui::test]
fn the_segments_are_a_radio_group_with_the_old_words_and_the_chip_after_them(
    cx: &mut TestAppContext,
) {
    let (mut fake, cx) = open_main(cx, snapshot());
    answer_everything(&mut fake);
    let nodes = frame(cx);
    let group = node(&nodes, "session-status").expect("the segments are drawn");
    assert_eq!(group.role, Some(Role::RadioGroup));
    assert_eq!(group.label.as_deref(), Some("Session status"));
    assert!(pressed(&nodes, "session-status-All"));
    let mut lefts = Vec::new();
    for (id, name, help) in [
        (
            "session-status-All",
            "All",
            "Show every session, including ended sessions",
        ),
        (
            "session-status-Running",
            "Running",
            "Show sessions whose agents are working",
        ),
        (
            "session-status-Waiting",
            "Waiting",
            "Show sessions that need your attention",
        ),
        (
            "session-status-Idle",
            "Idle",
            "Show running sessions whose agents are idle",
        ),
    ] {
        let nodes = frame(cx);
        let option = node(&nodes, id).unwrap();
        assert_eq!(option.role, Some(Role::RadioButton), "{id}");
        assert_eq!(option.label.as_deref(), Some(name));
        lefts.push(option.bounds.left());
        assert_eq!(hover_help(cx, id).as_deref(), Some(help));
    }
    assert!(
        lefts.windows(2).all(|pair| pair[0] < pair[1]),
        "in order: {lefts:?}"
    );

    click(cx, "host-rail-host-3");
    let nodes = frame(cx);
    let (segments, chip) = (
        node(&nodes, "session-status").unwrap().bounds,
        node(&nodes, "host-filter-chip").unwrap().bounds,
    );
    assert!(
        chip.left() >= segments.right() || chip.top() >= segments.bottom(),
        "the chip {chip:?} comes after the segments {segments:?}"
    );
}

/// The helm replaces its whole query on every send (R-EJKGK), so a status sent without the host
/// would silently widen the list to every host, and the other way round, and a send without the open session would
/// stop the helm carrying it while a filter hides it; and R-Y45SE wants the query sent at once and nothing sent for the
/// choice already in force. Specified, every body naming the open session a as `selected`: a click on Running sends
/// `{"status": "running"}` and checks it before any reply; a second click sends nothing; host 3 then sends `{"host": 3,
/// "status": "running"}`; Waiting and Idle each send host 3 with their word; Left on the focused Idle chooses Waiting
/// and sends it (the old status spec's arrow case); All sends `{"host": 3}`; with Waiting chosen again, the chip sends
/// `{"status": "waiting"}`. The open session stays open throughout.
#[gpui::test]
fn every_query_carries_both_the_host_and_the_status(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot());
    answer_everything(&mut fake);
    let open = selected(cx);
    assert!(open.is_some(), "the premise: a session is open");

    click(cx, "session-status-Running");
    let (query, body) = one_query(&mut fake);
    assert_eq!(body, json!({ "status": "running", "selected": "a" }));
    let nodes = frame(cx);
    assert!(
        pressed(&nodes, "session-status-Running"),
        "checked before the reply"
    );
    assert!(!pressed(&nodes, "session-status-All"));
    fake.reply(query.id, 204, None);
    cx.run_until_parked();
    click(cx, "session-status-Running");
    assert_eq!(queries(&mut fake).len(), 0, "the same choice sends nothing");

    click(cx, "host-rail-host-3");
    accept_one(
        &mut fake,
        cx,
        json!({ "host": 3, "status": "running", "selected": "a" }),
    );
    click(cx, "session-status-Waiting");
    accept_one(
        &mut fake,
        cx,
        json!({ "host": 3, "status": "waiting", "selected": "a" }),
    );
    click(cx, "session-status-Idle");
    accept_one(
        &mut fake,
        cx,
        json!({ "host": 3, "status": "idle", "selected": "a" }),
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("session-status-Idle"),
        "the premise: the click focused Idle"
    );
    keys(cx, "left");
    accept_one(
        &mut fake,
        cx,
        json!({ "host": 3, "status": "waiting", "selected": "a" }),
    );
    click(cx, "session-status-All");
    accept_one(&mut fake, cx, json!({ "host": 3, "selected": "a" }));
    click(cx, "session-status-Waiting");
    accept_one(
        &mut fake,
        cx,
        json!({ "host": 3, "status": "waiting", "selected": "a" }),
    );
    click(cx, "host-filter-chip");
    accept_one(
        &mut fake,
        cx,
        json!({ "status": "waiting", "selected": "a" }),
    );
    assert!(pressed(&frame(cx), "session-status-Waiting"));
    assert_eq!(selected(cx), open);
}

// ---- The empty answer ----------------------------------------------------------------------------------------------

/// When two rail captions say render-west, the chip and the empty answer must identify which host the
/// filter picked. Otherwise the empty answer can look like the other host lost its sessions.
#[gpui::test]
fn a_colliding_host_expands_the_chip_and_empty_sentence(cx: &mut TestAppContext) {
    let mut listed = fleet_hosts();
    listed.push(crate::session_list::host_rail::tests::remote(
        5,
        "dev@render-west.lab.invalid",
    ));
    let (mut fake, cx) = open_main(
        cx,
        vec![
            listing(&["a", "b"], &[session("a"), session("b")]),
            preferences(&["a"], None),
            hosts(&listed),
        ],
    );
    answer_everything(&mut fake);
    click(cx, "host-rail-host-5");
    answer_empty(&mut fake, cx, &["b"]);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "host-filter-chip"),
        "Filtered to host dev@render-west.lab.invalid; remove filter"
    );
    assert_eq!(
        label(&nodes, "filter-empty"),
        "No sessions on dev@render-west.lab.invalid."
    );
}

/// R-S7722: "An empty filtered list names its filters", in the old sentences, and offers a link for each filter it
/// names, Show all hosts before Show all statuses; this is the old app's full table of complete empty answers. The
/// empty fleet's own "No sessions" (All and All) is `an_empty_fleet_says_so_in_the_list_and_the_pane`'s. Specified, for
/// each status and host chosen in turn and answered with an empty, complete listing: the sentence's accessible text and
/// the links drawn, left to right, and the links' hover help. Only Waiting explains detection limits,
/// with or without a host filter, so an empty answer doesn't imply that every agent's prompts are detected.
#[gpui::test]
fn every_empty_answer_names_its_filters_with_a_link_per_filter(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot());
    answer_everything(&mut fake);
    let both = vec!["filter-show-all-hosts", "filter-show-all-statuses"];
    let cases: [(&str, &str, String, Vec<&str>); 7] = [
        (
            "host-rail-all",
            "session-status-Running",
            "No running sessions.".into(),
            vec!["filter-show-all-statuses"],
        ),
        (
            "host-rail-all",
            "session-status-Waiting",
            "No waiting sessions.".into(),
            vec!["filter-show-all-statuses"],
        ),
        (
            "host-rail-all",
            "session-status-Idle",
            "No idle sessions.".into(),
            vec!["filter-show-all-statuses"],
        ),
        (
            "host-rail-host-3",
            "session-status-All",
            format!("No sessions on {HOST_3}."),
            vec!["filter-show-all-hosts"],
        ),
        (
            "host-rail-host-3",
            "session-status-Running",
            format!("No running sessions on {HOST_3}."),
            both.clone(),
        ),
        (
            "host-rail-host-3",
            "session-status-Waiting",
            format!("No waiting sessions on {HOST_3}."),
            both.clone(),
        ),
        (
            "host-rail-host-3",
            "session-status-Idle",
            format!("No idle sessions on {HOST_3}."),
            both,
        ),
    ];
    let mut gone: &[&str] = &["b"];
    for (host, status, sentence, drawn) in cases {
        click(cx, host);
        click(cx, status);
        answer_empty(&mut fake, cx, gone);
        gone = &[];
        let nodes = frame(cx);
        assert_eq!(label(&nodes, "filter-empty"), sentence, "{host} {status}");
        let note = node(&nodes, "filter-waiting-note");
        if status == "session-status-Waiting" {
            let note = note.expect("Waiting explains which agents can appear");
            assert_eq!(note.role, Some(Role::Label));
            assert_eq!(
                test_support::spoken(note),
                Some(crate::settings::waiting_filter_note().as_str())
            );
            assert!(note.bounds.top() >= node(&nodes, "filter-empty").unwrap().bounds.bottom());
            assert!(note.bounds.bottom() <= node(&nodes, drawn[0]).unwrap().bounds.top());
        } else {
            assert!(note.is_none(), "{host} {status}");
        }
        assert_eq!(links(cx), drawn, "{host} {status}");
    }
    assert_eq!(
        hover_help(cx, "filter-show-all-hosts").as_deref(),
        Some("Show all hosts: remove the host filter")
    );
    assert_eq!(
        hover_help(cx, "filter-show-all-statuses").as_deref(),
        Some("Show all statuses: remove the status filter")
    );
}

/// A wrapped Waiting explanation can consume the space left below host warnings. Constrain the window
/// instead of depending on a particular set of warnings, and check that Tab reveals both clear links.
/// Changing the list order must bring the explanation back into view even with no rows (R-3E27M).
#[test]
fn tab_reveals_the_clear_links_below_the_waiting_note() {
    use gpui::{px, size};
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let (mut fake, cx) = open_main(cx, snapshot());
        answer_everything(&mut fake);
        click(cx, "host-rail-host-3");
        click(cx, "session-status-Waiting");
        answer_empty(&mut fake, cx, &["b"]);
        cx.simulate_resize(size(px(900.), px(300.)));
        test_support::settle(cx);
        let body = test_support::bounds(cx, "filter-empty-body");
        let last = "filter-show-all-statuses";
        assert!(
            node(&frame(cx), last).is_none_or(|link| link.bounds.bottom() > body.bottom()),
            "the premise: the links need scrolling"
        );
        for (tabs, id) in [("tab tab", "filter-show-all-hosts"), ("tab", last)] {
            keys(cx, tabs);
            test_support::settle(cx);
            assert_eq!(focused_id(cx).as_deref(), Some(id));
            let link = test_support::bounds(cx, id);
            assert!(
                link.top() >= body.top() && link.bottom() <= body.bottom(),
                "{id}: {link:?} in {body:?}"
            );
        }
        // Leave the scrolling region so focus doesn't request another reveal of the last link.
        keys(cx, "shift-tab shift-tab");
        test_support::settle(cx);
        assert!(node(&frame(cx), "filter-empty").is_none_or(|n| n.bounds.top() < body.top()));
        crate::session_list::order::tests::stored_order(&mut fake, Some("title"), cx);
        test_support::settle(cx);
        let nodes = frame(cx);
        assert_eq!(
            node(&nodes, "filter-empty").unwrap().bounds.top(),
            test_support::bounds(cx, "filter-empty-body").top()
        );
    });
}

/// Each link clears only its own filter (the old status spec: Show all statuses keeps the host, Show all hosts keeps
/// the status), and both take away the control the user just used, so focus moves to the rail's All (R-P9JZX); the
/// sentence and its waiting note keep describing the answered query until the helm answers the new one.
/// With host 3 and Waiting answered empty, Show all statuses sends `{"host": 3}` (also naming open session a), leaves focus on
/// All, checks All at once and keeps "No waiting sessions on <host 3>." until its empty answer, which reads "No
/// sessions on <host 3>."; with Waiting chosen again and answered empty, Enter on Show all hosts (reached by Tab from
/// Waiting, past the chip) sends `{"status": "waiting"}`, leaves focus on All, takes the chip away, and its empty
/// answer reads "No waiting sessions."
#[gpui::test]
fn each_link_clears_its_own_filter_and_focuses_all(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot());
    answer_everything(&mut fake);
    click(cx, "host-rail-host-3");
    click(cx, "session-status-Waiting");
    answer_empty(&mut fake, cx, &["b"]);
    assert_eq!(
        label(&frame(cx), "filter-empty"),
        format!("No waiting sessions on {HOST_3}."),
        "the premise: host 3 and Waiting answered empty"
    );

    click(cx, "filter-show-all-statuses");
    let (held, body) = one_query(&mut fake);
    assert_eq!(body, json!({ "host": 3, "selected": "a" }));
    assert_eq!(focused_id(cx).as_deref(), Some("host-rail-all"));
    let nodes = frame(cx);
    assert!(
        pressed(&nodes, "session-status-All"),
        "the choice moved at once"
    );
    assert_eq!(
        label(&nodes, "filter-empty"),
        format!("No waiting sessions on {HOST_3}."),
        "the sentence names the answered query until the reply"
    );
    assert!(node(&nodes, "filter-waiting-note").is_some());
    fake.push(change(filtered(&[], 2, 0), &[], &[]));
    fake.reply(held.id, 204, None);
    cx.run_until_parked();
    assert_eq!(
        label(&frame(cx), "filter-empty"),
        format!("No sessions on {HOST_3}.")
    );
    assert!(node(&frame(cx), "filter-waiting-note").is_none());

    click(cx, "session-status-Waiting");
    answer_empty(&mut fake, cx, &[]);
    // From the clicked Waiting, past the chip, to the first link (Linux's rule, where Tab reaches every control).
    keys(cx, "tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("filter-show-all-hosts"),
        "the premise: Show all hosts has focus"
    );
    keys(cx, "enter");
    let (cleared, body) = one_query(&mut fake);
    assert_eq!(body, json!({ "status": "waiting", "selected": "a" }));
    assert_eq!(focused_id(cx).as_deref(), Some("host-rail-all"));
    assert!(node(&frame(cx), "host-filter-chip").is_none());
    fake.push(change(filtered(&[], 2, 0), &[], &[]));
    fake.reply(cleared.id, 204, None);
    cx.run_until_parked();
    assert_eq!(label(&frame(cx), "filter-empty"), "No waiting sessions.");
}

/// R-W4RZH: "a truncated listing keeps its qualified no-match message": a listing the helm's cap cut was not read to
/// the end, so it cannot claim that no session matches. Specified: Waiting answered with a cut, empty listing (0 of 2
/// matched, truncated) shows the sentence "No matches found in the loaded sessions (the full list couldn't be loaded)."
/// and no link or waiting note, beside the count line's own warning.
#[gpui::test]
fn a_cut_empty_answer_says_only_what_could_be_read(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot());
    answer_everything(&mut fake);
    click(cx, "session-status-Waiting");
    let (query, _) = one_query(&mut fake);
    let mut cut = filtered(&[], 2, 0);
    cut.counts = Some(ListCounts {
        total: 2,
        matching: Some(0),
        truncated: true,
    });
    fake.push(change(cut, &[], &["a", "b"]));
    fake.reply(query.id, 204, None);
    cx.run_until_parked();
    assert_eq!(
        label(&frame(cx), "filter-empty"),
        "No matches found in the loaded sessions (the full list couldn't be loaded)."
    );
    assert_eq!(links(cx), Vec::<&str>::new());
    assert!(node(&frame(cx), "filter-waiting-note").is_none());
    let texts = painted(&frame(cx));
    assert!(
        texts
            .iter()
            .any(|text| text == "Showing 0 of 0 matching sessions (2 total; list truncated)"),
        "{texts:?}"
    );
}

// ---- Before the first listing, and the selection -------------------------------------------------------------------

/// The old app kept the title and the segments usable while the first read was pending (the old `sidebar.spec.ts` and
/// `filters.spec.ts` cases), so a user can narrow the list before it arrives. Specified: over a snapshot without the
/// sessions collection, the frame paints the title "Recently active" and "Loading sessions…", draws the segments with
/// All checked, and a click on Running sends `{"status": "running"}`. A screen reader can read "Loading sessions…" in
/// the list and in the pane beside it (R-R6TZG).
#[gpui::test]
fn the_heading_and_segments_are_drawn_before_the_first_listing(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, vec![preferences(&[], None), hosts(&fleet_hosts())]);
    answer_everything(&mut fake);
    let nodes = frame(cx);
    let texts = painted(&nodes);
    for line in ["Recently active", "Loading sessions…"] {
        assert!(texts.iter().any(|text| text == line), "{line}: {texts:?}");
    }
    for id in ["session-list-status", "main-loading-sessions"] {
        let read = test_support::label(cx, id);
        assert_eq!(read.as_deref(), Some("Loading sessions…"), "{id}");
    }
    assert!(pressed(&nodes, "session-status-All"));
    click(cx, "session-status-Running");
    let (_, body) = one_query(&mut fake);
    assert_eq!(body, json!({ "status": "running" }));
}

/// The helm carries only the session the query names, so the query has to follow the open session: a click on another
/// row while a filter is in force must name the new session without widening or changing the filter, and choosing the
/// open session again must not send anything (the helm answers one query at a time, so a spare send delays the next
/// real one). Specified: the first settle at startup sends `{"selected": "a"}`; with Running chosen and answered,
/// a click on b sends `{"status": "running", "selected": "b"}`, a second click on b sends nothing, and Running stays
/// checked.
#[gpui::test]
fn a_new_open_session_sends_the_query_in_force_naming_it(cx: &mut TestAppContext) {
    let (mut fake, cx) = open_main(cx, snapshot());
    assert_eq!(
        sent_queries(&mut fake),
        [json!({ "selected": "a" })],
        "the startup selection is named"
    );
    click(cx, "session-status-Running");
    accept_one(
        &mut fake,
        cx,
        json!({ "status": "running", "selected": "a" }),
    );

    click(cx, "session-row-b");
    assert_eq!(selected(cx).as_deref(), Some("b"), "the premise: b opened");
    assert_eq!(
        sent_queries(&mut fake),
        [json!({ "status": "running", "selected": "b" })]
    );
    click(cx, "session-row-b");
    assert_eq!(sent_queries(&mut fake), Vec::<Value>::new());
    assert!(pressed(&frame(cx), "session-status-Running"));
}

// ---- Pure functions ------------------------------------------------------------------------------------------------

/// Replies come in the order queries were sent, and the helm serves the last query it accepted; a refusal of a query
/// the user already replaced must not undo the newer choice, and a refusal puts back both dimensions. Specified:
/// choosing the current query sends nothing; a refusal of a superseded query changes nothing; an accepted query becomes
/// the answered one; a refusal of the latest puts the choice back to the answered one, host and status, with its words;
/// a new choice drops the words.
#[test]
fn a_refusal_undoes_only_the_latest_choice() {
    let host = |host| Query {
        host,
        status: Status::All,
    };
    let mut choice = Choice::default();
    assert_eq!(
        choice.choose(Query::default(), None),
        None,
        "All is the choice to begin with"
    );
    let first = choice.choose(host(Some(3)), None).unwrap();
    let second = choice.choose(host(Some(2)), None).unwrap();
    choice.settle(first, host(Some(3)), None, Err(HostText::from_host("no")));
    assert_eq!(
        (choice.chosen(), choice.answered()),
        (host(Some(2)), Query::default())
    );
    assert!(
        choice.refusal().is_none(),
        "a superseded refusal is not shown"
    );
    choice.settle(second, host(Some(2)), None, Ok(()));
    assert_eq!(choice.answered(), host(Some(2)));
    let both = Query {
        host: None,
        status: Status::Idle,
    };
    let third = choice.choose(both, None).unwrap();
    choice.settle(third, both, None, Err(HostText::from_host("no")));
    assert_eq!(
        (choice.chosen(), choice.answered()),
        (host(Some(2)), host(Some(2)))
    );
    assert_eq!(choice.refusal(), Some(&HostText::from_host("no")));
    assert!(choice.choose(both, None).is_some());
    assert!(choice.refusal().is_none(), "a new choice drops the words");
}

/// The status sounds record a changed view's statuses silently, and they can tell a view change from a session that
/// started waiting only through this value, because the helm pushes a new query's listing before its reply and the
/// listing does not say which query it answers. A value that stayed put through the change would ring for every
/// waiting session the new view shows; one that moved when only the open session's naming changed would swallow a real
/// edge. Specified: a fresh choice answers view 0; a filter change is `None` until its reply, accepted or refused, and
/// then names a new view; going there and back with both queries unanswered stays `None` until the second reply, so the
/// first reply alone does not settle it; a send that only names another open session keeps the view.
#[test]
fn the_listing_view_is_unknown_while_a_filter_change_is_unanswered() {
    let host = |host| Query {
        host,
        status: Status::All,
    };
    let mut choice = Choice::default();
    assert_eq!(choice.listing_view(), Some(0));

    let narrowed = choice.choose(host(Some(2)), None).unwrap();
    assert_eq!(choice.listing_view(), None, "unanswered");
    choice.settle(narrowed, host(Some(2)), None, Ok(()));
    let view = choice.listing_view();
    assert!(view.is_some_and(|view| view != 0), "a new view: {view:?}");

    let named = choice.choose(host(Some(2)), Some("a")).unwrap();
    assert_eq!(choice.listing_view(), view, "naming alone keeps the view");
    choice.settle(named, host(Some(2)), Some("a"), Ok(()));
    assert_eq!(choice.listing_view(), view);

    let away = choice.choose(host(None), Some("a")).unwrap();
    let back = choice.choose(host(Some(2)), Some("a")).unwrap();
    choice.settle(away, host(None), Some("a"), Ok(()));
    assert_eq!(
        choice.listing_view(),
        None,
        "the way back is still unanswered"
    );
    choice.settle(
        back,
        host(Some(2)),
        Some("a"),
        Err(HostText::from_host("no")),
    );
    let returned = choice.listing_view();
    assert!(
        returned.is_some_and(|returned| Some(returned) != view),
        "coming back is another view change: {returned:?}"
    );
}

/// The body is the wire contract with the helm's `SessionQuery`, which refuses unknown fields. The GUI tests pin every
/// body that names a filter or an open session; this is the one they never see. Specified: All and All with nothing
/// open encode as exactly `{}`, with no `selected` and never a `sort`.
#[test]
fn the_unfiltered_query_with_nothing_open_is_an_empty_body() {
    assert_eq!(
        serde_json::to_value(Query::default().body(None)).unwrap(),
        json!({})
    );
}

/// The quick switcher's widening of a hidden pick changes the filters and the open session in one send, and the helm
/// can refuse it. It then still serves the accepted filters naming the old open session, so the picked session would go
/// uncarried (no header actions, no details bar, no Rename) until the next change, unless the refusal puts that naming
/// back for the reply's handler to correct. The correction must not loop either. Specified, with All answered naming a:
/// host 3 naming c is refused, which puts All back and makes All naming c a send again, which keeps the refusal's
/// words; that send, refused in turn, leaves All naming c as already sent, so the same pair sends nothing.
#[test]
fn a_refused_filter_change_names_the_open_session_again_once() {
    let mut choice = Choice::default();
    let first = choice.choose(Query::default(), Some("a")).unwrap();
    choice.settle(first, Query::default(), Some("a"), Ok(()));
    let widened = Query {
        host: Some(3),
        status: Status::All,
    };
    let refused = choice.choose(widened, Some("c")).unwrap();
    choice.settle(refused, widened, Some("c"), Err(HostText::from_host("no")));
    assert_eq!(
        choice.chosen(),
        Query::default(),
        "the premise: All is back"
    );

    let again = choice
        .choose(Query::default(), Some("c"))
        .expect("the accepted filters are sent again, naming c");
    assert_eq!(
        choice.refusal(),
        Some(&HostText::from_host("no")),
        "the re-send keeps the refusal's words"
    );
    choice.settle(
        again,
        Query::default(),
        Some("c"),
        Err(HostText::from_host("no")),
    );
    assert_eq!(choice.choose(Query::default(), Some("c")), None, "no loop");
}

/// The selection rules read the open session's absence from a filtered listing as its deletion only through
/// `serves_named`, so it must hold exactly while the helm serves a query naming the key with nothing later in flight:
/// any sooner undoes a fresh pick, any later misses a deletion. Specified: nothing is named before any send; All naming
/// a names it only once accepted; a send naming b in flight names neither a nor b; its acceptance names b alone; a
/// refused send naming c leaves b named, since the helm still serves the query that named b.
#[test]
fn the_query_in_force_names_a_session_once_answered_with_nothing_in_flight() {
    let mut choice = Choice::default();
    assert!(!choice.serves_named("a"), "nothing sent");
    let first = choice.choose(Query::default(), Some("a")).unwrap();
    assert!(!choice.serves_named("a"), "sent, not yet answered");
    choice.settle(first, Query::default(), Some("a"), Ok(()));
    assert!(choice.serves_named("a"));

    let second = choice.choose(Query::default(), Some("b")).unwrap();
    assert!(
        !choice.serves_named("a") && !choice.serves_named("b"),
        "a query in flight"
    );
    choice.settle(second, Query::default(), Some("b"), Ok(()));
    assert!(choice.serves_named("b") && !choice.serves_named("a"));

    let third = choice.choose(Query::default(), Some("c")).unwrap();
    choice.settle(
        third,
        Query::default(),
        Some("c"),
        Err(HostText::from_host("no")),
    );
    assert!(
        choice.serves_named("b") && !choice.serves_named("c"),
        "a refusal leaves the query the helm serves"
    );
}

/// A refused query must put the answered choice back rather than leave a choice shown that the helm is not serving,
/// with one line under the heading: the lead and the helm's words in the store's shared refusal wording. The lost row
/// pins the premise that the shared send hands a lost command over as an error, which this list then handles like any
/// refusal; it cannot be made in process (the reset that loses it drops the wait first), so both answers are built with
/// the store's own `operations::answer`. Specified, with All answered and Idle on host 2 chosen in turn: a 400 whose
/// words hold a direction override puts All back and reads "Could not show those sessions: unknown status <U+202E>x"; a
/// lost command puts All back too and reads the same lead, followed by the helm client's own words for the loss.
#[test]
fn a_refused_or_lost_query_puts_the_answered_choice_back_with_one_line() {
    let idle_on_2 = Query {
        host: Some(2),
        status: Status::Idle,
    };
    let refused = Reply {
        duplicate_identity: None,
        id: 0,
        status: 400,
        markers: Vec::new(),
        body: Some(json!("unknown status \u{202E}x")),
    };
    // The lost row matches only the lead: the words after it are the helm client's, worded in another crate.
    for (answer, line, whole) in [
        (
            Ok(refused),
            "Could not show those sessions: unknown status <U+202E>x",
            true,
        ),
        (
            Err(CommandError::Reset),
            "Could not show those sessions: ",
            false,
        ),
    ] {
        let mut choice = Choice::default();
        let number = choice.choose(idle_on_2, None).unwrap();
        let answer = operations::answer(answer, "PUT /ui/session-query");
        choice.settle(
            number,
            idle_on_2,
            None,
            answer.map(|_| ()).map_err(|failure| failure.words),
        );
        assert_eq!(choice.chosen(), Query::default(), "{line}");
        let words = choice.refusal().expect("the refusal is kept");
        let shown = refusal_sentence(words).accessible_name();
        if whole {
            assert_eq!(shown, line);
        } else {
            assert!(shown.starts_with(line), "{shown}");
        }
    }
}

/// The empty answer's evidence rule (the old `no_match_line`): only an available listing with no rows, answering a
/// query that narrows, which matched nothing may be named, with its filters when complete and only as a cut answer
/// when the cap cut it. Specified: a complete empty answer to Waiting on host 3 is that query's; a cut one is `Cut`;
/// none is named under All (the empty fleet's), with rows on screen, with matches counted, or for a failed read.
#[test]
fn only_a_narrowed_available_empty_answer_is_named() {
    let waiting = Query {
        host: Some(3),
        status: Status::Waiting,
    };
    let complete = filtered(&[], 5, 0);
    assert_eq!(empty(&complete, 0, waiting), Some(Empty::Filtered(waiting)));
    assert_eq!(empty(&complete, 0, Query::default()), None, "All and All");
    assert_eq!(empty(&complete, 1, waiting), None, "rows on screen");
    assert_eq!(
        empty(&filtered(&[], 5, 2), 0, waiting),
        None,
        "matches counted"
    );
    let mut cut = filtered(&[], 5, 0);
    cut.counts = Some(ListCounts {
        total: 5,
        matching: Some(0),
        truncated: true,
    });
    assert_eq!(empty(&cut, 0, waiting), Some(Empty::Cut));
    let mut failed: CollectionMeta = filtered(&[], 5, 0);
    failed.availability = Availability::Unavailable {
        error: "down".into(),
    };
    assert_eq!(empty(&failed, 0, waiting), None, "a failed read");
    assert_eq!(
        CUT_SENTENCE,
        "No matches found in the loaded sessions (the full list couldn't be loaded)."
    );
}

/// Whether a switcher pick is hidden decides whether the filters reset under the user (the old
/// `switcher_pick_hidden` and its unit cases): the list's own listing decides when it answers the chosen query, since
/// the switcher's snapshot can be stale; otherwise the picked row's host and status do, and only the three offered live
/// statuses match a status. Specified, with host 2 and Idle chosen and answered over a complete listing of b: b is
/// shown even though the switcher's row calls it running; a, absent, is hidden even though its row is idle on host 2.
/// With the query still in flight, the rows decide: idle on host 2 is shown, running or on host 3 is hidden, and an
/// exited row is hidden under any status. Under All on every host, nothing is hidden; a cut listing without the row
/// falls back to the row.
#[test]
fn a_pick_is_hidden_by_the_answered_listing_or_else_by_its_row() {
    let idle_on_2 = Query {
        host: Some(2),
        status: Status::Idle,
    };
    let mut answered = Choice::default();
    let number = answered.choose(idle_on_2, None).unwrap();
    answered.settle(number, idle_on_2, None, Ok(()));
    let mut listing_b = listing(&["b"], &[session("b")]);
    listing_b.meta = filtered(&["b"], 3, 1);
    let current = collections(vec![listing_b.clone()]);
    assert!(!pick_hidden(&answered, &current, &row("b", 2, "running")));
    assert!(pick_hidden(&answered, &current, &row("a", 2, "idle")));

    let mut in_flight = Choice::default();
    in_flight.choose(idle_on_2, None).unwrap();
    assert!(!pick_hidden(&in_flight, &current, &row("a", 2, "idle")));
    assert!(pick_hidden(&in_flight, &current, &row("a", 2, "running")));
    assert!(pick_hidden(&in_flight, &current, &row("a", 3, "idle")));
    let exited = session("a")
        .host(2)
        .status(json!({ "state": "exited", "exit_code": 0 }))
        .row();
    assert!(pick_hidden(&in_flight, &current, &exited));

    assert!(!pick_hidden(
        &Choice::default(),
        &current,
        &row("a", 3, "exited")
    ));

    let mut cut = listing_b;
    cut.meta.counts = Some(ListCounts {
        total: 3,
        matching: Some(1),
        truncated: true,
    });
    let cut = collections(vec![cut]);
    assert!(
        !pick_hidden(&answered, &cut, &row("a", 2, "idle")),
        "the row decides"
    );
    assert!(pick_hidden(&answered, &cut, &row("a", 2, "waiting")));
}

/// The Waiting segment promises the sessions that need the user, and a session whose agent said it is blocked
/// (`farhelm agent notify`) is one, so the local answer (a switcher pick while a query is in flight, say) must count it
/// as waiting, as the helm's own filter does, and the three live segments must stay disjoint. Specified: a blocked
/// running, idle or unclassified row is shown under Waiting and All and hidden under Running and Idle; a blocked row
/// that exited is shown under All alone; unblocked rows keep their own segment.
#[test]
fn a_blocked_row_shows_under_waiting_and_never_under_running_or_idle() {
    let shows = |state: &str, blocked: bool| {
        let fixture = session("a").status(json!({ "state": state }));
        let row = if blocked { fixture.blocked() } else { fixture }.row();
        Status::SEGMENTS.map(|segment| segment.shows(&row))
    };
    // In segment order: All, Running, Waiting, Idle.
    for state in ["running", "idle", "unknown"] {
        assert_eq!(shows(state, true), [true, false, true, false], "{state}");
    }
    let exited = session("a")
        .status(json!({ "state": "exited", "exit_code": 0 }))
        .blocked()
        .row();
    assert_eq!(
        Status::SEGMENTS.map(|segment| segment.shows(&exited)),
        [true, false, false, false]
    );
    assert_eq!(shows("running", false), [true, true, false, false]);
    assert_eq!(shows("idle", false), [true, false, false, true]);
}
