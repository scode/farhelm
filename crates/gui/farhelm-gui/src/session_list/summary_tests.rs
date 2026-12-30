//! Tests of a session row's hover help beside the sidebar: the summary card on the row's open control (what it says for
//! each kind of session, in either density, from the pointer and on keyboard focus) and every row mark asking for the
//! beside placement. Controls carry a ring and can show their own help on keyboard focus. Status marks carry a notch.
//!
//! [`Summary::of`] lets tests check the card's facts across session, environment and host states without opening a window.
//! Window tests use the real main view over the helm client's fake. GPUI's driver record gives the painted words,
//! [`layers::shown_tooltip`] the placement and ring. GPUI's test clock starts at [`TEST_NOW`].

use std::time::Duration;

use farhelm_helm_client::fake::FakeHelm;
use farhelm_proto::ui_channel::{HostStateView, Preferences};
use gpui::{Hsla, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::environment_tests::{
    Provider, connected, deleting, environment_host, registry, suspended_at,
};
use super::host_rail::tests::{hosts, local, remote};
use super::row_tests::{node, texts_within};
use super::summary::{ACTIONS_HINT, CLICK_HINT, CardStatus, Fact, SUMMARY_ID_PREFIX, Summary};
use super::tests::{
    Fixture, TEST_NOW, collections, listing, open_main, preferences_state, selected, session,
};
use crate::host_text::tests::{painted_words, paints_isolated};
use crate::layers::{self, ShownTooltip, TooltipSide};
use crate::local_time::{self, Zone};
use crate::session_list::status::{Ended, Live};
use crate::test_support::{self, frame};
use crate::theme::{self, metrics};

// ---- Fixtures -------------------------------------------------------------------------------------------------------

/// An hour before [`TEST_NOW`], when every fixture here was created: `2025-07-01 22:59:58 UTC`.
const CREATED: i64 = TEST_NOW - 3_600;

/// Two minutes before [`TEST_NOW`], when every fixture here was last active: `2025-07-01 23:57:58 UTC`.
const ACTIVE: i64 = TEST_NOW - 120;

/// A session on the local host, created at [`CREATED`], last active at [`ACTIVE`] and seen then, in an ordinary folder.
fn local_session(key: &'static str) -> Fixture {
    session(key)
        .title("Fix the widget")
        .host(1)
        .host_name("this machine")
        .created(CREATED)
        .activity(ACTIVE)
        .seen(Some(ACTIVE))
        .unmanaged()
}

/// An agent launch of `harness` with `permissions` (`null` for none) and these start words, as the helm stores one.
fn agent(harness: &str, permissions: Value) -> Value {
    json!({
        "kind": "agent",
        "selection": {"harness": harness, "permissions": permissions},
        "start": [harness, "{farhelm_args}"],
        "resume": null,
    })
}

/// The viewer's zone in the pure card tests: two hours east of UTC, so both fixture times move into the next day and a
/// stamp still written in UTC would show.
const VIEWER: Zone = Zone::fixed(2 * 3_600);

/// `row`'s card as [`Summary::of`] decides it over the local host and host 3, at [`TEST_NOW`], in [`VIEWER`]'s zone.
fn summary_of(row: &Fixture) -> Summary {
    let collections = collections(vec![
        listing(&[row.key], std::slice::from_ref(row)),
        hosts(&[local(), remote(3, "ops@host3.example.invalid")]),
    ]);
    Summary::of(
        row.key,
        &row.row(),
        &collections,
        Some(TEST_NOW),
        VIEWER,
        None,
    )
}

/// A card's facts as a reader sees them: each label, and its value's words with host values escaped.
fn facts(summary: &Summary) -> Vec<(&'static str, String)> {
    summary
        .facts
        .iter()
        .map(|fact| {
            (
                fact.label(),
                fact.value("fact".into()).accessible_name().to_string(),
            )
        })
        .collect()
}

// ---- What the card says ---------------------------------------------------------------------------------------------

/// The card should identify the same environment as the row even when the registry name
/// gives no hint of the recipe. A right-to-left place name must stay inside its own
/// isolate so it cannot reorder the provider's words.
#[test]
fn environment_summary_matches_the_sidebar() {
    let row = session("a").host(2).host_name("farhelm-sess-a12f").row();
    for (provider, expected) in [
        (Provider::Sandbox, "dev sandbox"),
        (Provider::Container, "dev container on בית<U+202E>"),
    ] {
        let mut host = environment_host(provider, connected());
        host.name = row.host_name.clone();
        let environment = host.environment.as_mut().unwrap();
        environment.name = host.name.clone();
        if let Some(place) = environment.place_name.as_mut() {
            *place = "בית\u{202e}".into();
        }
        let store = collections(vec![registry(&host)]);
        let summary = Summary::of("a", &row, &store, Some(TEST_NOW), VIEWER, None);
        let fact = &summary.facts[0];
        assert!(matches!(fact, Fact::Host { mark: Some(_), .. }));
        let value = fact.value("fact".into());
        assert_eq!(value.accessible_name().as_ref(), expected);
        let drawn = value.drawn_text();
        assert!(paints_isolated(&drawn, "dev"), "{drawn:?}");
        if host.environment.unwrap().place_name.is_some() {
            assert!(paints_isolated(&drawn, "בית<U+202E>"), "{drawn:?}");
        }
    }
}

/// The card is where a row's abbreviated facts are recorded in full (R-SEM24: an abbreviation is never the only place
/// a value is recorded), so a missing or reworded fact loses information the row itself does not show. Specified, for
/// a running local Codex session with no recorded permission, model gpt-5 and high effort:
/// title `Fix the widget`, status `Running` with its mark, agent line `Codex · YOLO · Model: gpt-5 · Effort: High`, and
/// the facts Host `Local (this machine)` (with the host's mark), Directory `/home/user/src/a` unabbreviated, Started
/// `2025-07-02 00:59:58` and Last active `2m · 2025-07-02 01:57:58`, each the viewer's local time two hours east of
/// UTC with no zone named; no Checkout for an ordinary folder.
#[test]
fn a_running_sessions_card_names_its_agent_host_folder_and_times() {
    let mut saved = agent("codex", Value::Null);
    saved["selection"]["model"] = json!("gpt-5");
    saved["selection"]["effort"] = json!("high");
    let summary = summary_of(&local_session("a").launch(saved));
    assert_eq!(summary.title.raw(), "Fix the widget");
    assert_eq!(summary.status, Some(CardStatus::Live(Live::Running)));
    assert_eq!(summary.status.map(CardStatus::word), Some("Running"));
    assert_eq!(
        summary.agent.accessible_name(),
        "Codex · YOLO · Model: gpt-5 · Effort: High"
    );
    assert_eq!(
        facts(&summary),
        [
            ("Host", "Local (this machine)".to_owned()),
            ("Folder", "/home/user/src/a".to_owned()),
            ("Started", "2025-07-02 00:59:58".to_owned()),
            ("Last active", "2m · 2025-07-02 01:57:58".to_owned()),
        ]
    );
    assert!(
        matches!(summary.facts[0], Fact::Host { mark: Some(_), .. }),
        "the local host is placed, so its mark is drawn"
    );
}

/// An idle session with output nobody looked at is the one live status whose card word is longer than one word, and a
/// guarded launch names its mode the way the launcher does. Specified: an idle Claude session launched guarded on host
/// 3, unseen since before its last activity, reads status `Idle — new output`, agent line `Claude · Guarded`, and Host
/// `ops@host3.example.invalid`, the helm's full name for it (the row says `host3`).
#[test]
fn an_idle_sessions_card_names_its_unseen_output_and_its_guarded_launch() {
    let row = local_session("b")
        .status(json!({"state": "idle"}))
        .seen(Some(ACTIVE - 60))
        .host(3)
        .host_name("ops@host3.example.invalid")
        .launch(agent("claude", json!("guarded")));
    let summary = summary_of(&row);
    assert_eq!(summary.status, Some(CardStatus::Live(Live::IdleUnseen)));
    assert_eq!(
        summary.status.map(CardStatus::word),
        Some("Idle — new output")
    );
    assert_eq!(summary.agent.accessible_name(), "Claude · Guarded");
    assert_eq!(
        facts(&summary)[0],
        ("Host", "ops@host3.example.invalid".to_owned())
    );
}

/// Keep the header short without losing why the program exited. Details includes the code and stop annotation.
/// A command launch names its program and adds any observed YOLO mode.
#[test]
fn an_exited_sessions_card_says_exited_and_names_its_commands_program() {
    let launch = json!({
        "kind": "command",
        "command": "claude --resume x",
        "yolo": false,
        "agent": "claude",
        "resume": null,
    });
    let row = local_session("c")
        .status(json!({"state": "exited", "exit_code": 17}))
        .annotation("stopped by user")
        .launch(launch)
        .invocation("/usr/local/bin/claude --resume x");
    let summary = summary_of(&row);
    assert_eq!(summary.status, Some(CardStatus::Ended(Ended::Exited)));
    assert_eq!(summary.status.map(CardStatus::word), Some("Exited"));
    assert_eq!(
        facts(&summary)[0],
        ("Details", "Exited (code 17) — stopped by user".to_owned())
    );
    assert_eq!(summary.agent.accessible_name(), "claude");
    let observed = summary_of(&row.screen_yolo());
    assert_eq!(observed.agent.accessible_name(), "claude, YOLO observed");
}

/// An unknown exit code is worth spelling out. An interruption has nothing to add to the header.
#[test]
fn the_card_distinguishes_a_missing_exit_code_from_an_interruption() {
    let exit =
        summary_of(&local_session("x").status(json!({"state": "exited", "exit_code": null})));
    assert_eq!(
        facts(&exit)[0],
        ("Details", "Exited (code unknown)".to_owned())
    );
    let interrupted = summary_of(&local_session("x").status(json!({"state": "interrupted"})));
    assert_eq!(
        interrupted.status,
        Some(CardStatus::Ended(Ended::Interrupted))
    );
    assert_eq!(facts(&interrupted)[0].0, "Host");
}

/// The user needs the local remedy even if the supervisor never classified the session.
/// A stale Running reading keeps its word, and an unclassified one gets no status from the cause.
#[test]
fn a_stale_cards_host_state_is_independent_of_its_status() {
    let mut registry = hosts(&[local()]);
    registry.entries[0].value["state"] = json!(crate::hosts::tests::local_down("dial refused"));
    for (state, expected) in [
        ("running", Some(CardStatus::Live(Live::Running))),
        ("unknown", None),
    ] {
        let row = local_session("x").stale().status(json!({"state": state}));
        let collections = collections(vec![
            listing(&["x"], std::slice::from_ref(&row)),
            registry.clone(),
        ]);
        let card = Summary::of("x", &row.row(), &collections, Some(TEST_NOW), VIEWER, None);
        assert_eq!(card.status, expected);
        let expected_help = "Local supervisor not running: this is the session's last-known state. \
                             Quit and reopen Farhelm to start the local supervisor.";
        assert_eq!(facts(&card)[0], ("Host state", expected_help.to_owned()));
    }
}

/// Only a suspended environment can promise that processes will resume. Deletion takes precedence over the
/// stale cause so a failed deletion can point to Hosts for retry.
#[test]
fn the_card_distinguishes_suspension_stop_and_deletion() {
    let row = local_session("x").host(2).stale();
    for (provider, state, expected) in [
        (
            Provider::Sandbox,
            suspended_at(0),
            "Suspended — processes are paused and will pick up where they left off when you resume",
        ),
        (
            Provider::Container,
            HostStateView::Stopped { start_failed: None },
            "Host stopped: this is the session's last-known state",
        ),
        (
            Provider::Sandbox,
            deleting(None),
            "Deleting… — This session's sandbox is being deleted, so its actions are unavailable",
        ),
        (
            Provider::Container,
            deleting(Some("busy")),
            "Delete failed — Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry deleting it.",
        ),
    ] {
        let collections = collections(vec![
            listing(&["x"], std::slice::from_ref(&row)),
            registry(&environment_host(provider, state)),
        ]);
        let card = Summary::of("x", &row.row(), &collections, Some(TEST_NOW), VIEWER, None);
        let facts = facts(&card);
        assert_eq!(facts[0], ("Host state", expected.to_owned()));
        assert_eq!(facts[1].0, "Host");
    }
}

/// R-XJB4D, R-X3YRS: a directly integrated agent's protocol reporting a switch to a mode without asking is observed
/// YOLO like a status-line reading, and the card was where the desktop once kept reading it as Guarded. The card must
/// add the observation without dropping the launch facts, so the user still sees that the session started Guarded.
/// A missing report leaves current permissions unknown. A legacy latch
/// alone gives a warning without attributing it to an observation.
#[test]
fn a_direct_agents_card_adds_yolo_observed_and_keeps_its_guarded_launch() {
    let row = local_session("d").launch(agent("antigravity-acp", json!("guarded")));
    assert_eq!(
        summary_of(&row).agent.accessible_name(),
        "Antigravity (Farhelm) · Guarded · Current permissions are unknown"
    );
    let row = row.screen_yolo();
    assert_eq!(
        summary_of(&row).agent.accessible_name(),
        "Antigravity (Farhelm) · Guarded · The agent may have run without permission checks. Current permissions are unknown"
    );
    let observed = farhelm_proto::direct_agent::permissions::PermissionSummary {
        observed_unrestricted: true,
        ..Default::default()
    };
    assert_eq!(
        summary_of(&row.permission_summary(observed))
            .agent
            .accessible_name(),
        "Antigravity (Farhelm) · Guarded · YOLO observed. Current permissions are unknown"
    );
    // A Guarded conflict ends the exchange. Losing the current setting
    // must not erase the observation, even on a launch that requested YOLO.
    for (mode, label) in [("guarded", "Guarded"), ("yolo", "YOLO")] {
        let row = local_session("c")
            .launch(agent("claude-direct", json!(mode)))
            .screen_yolo()
            .permission_summary(observed);
        assert_eq!(
            summary_of(&row).agent.accessible_name(),
            format!("Claude (Farhelm) · {label} · YOLO observed. Current permissions are unknown")
        );
    }
}

/// A managed checkout's session works in a folder Farhelm made, and the card is where the user sees which repository
/// it is and which of its checkouts, with the session's own folder in full beside it. Specified: a session of the helm
/// fixture's checkout of `octo/widgets` at `/home/user/src/widgets`, working in `/home/user/src/widgets/api`, lists
/// Host, Checkout `octo/widgets · widgets`, Directory `/home/user/src/widgets/api`, Started and Last active, in that
/// order.
#[test]
fn a_managed_checkouts_card_names_the_repository_and_the_checkouts_folder() {
    let row = session("d")
        .host(1)
        .host_name("this machine")
        .created(CREATED)
        .activity(ACTIVE)
        .seen(Some(ACTIVE))
        .cwd("/home/user/src/widgets/api");
    assert_eq!(
        facts(&summary_of(&row)),
        [
            ("Host", "Local (this machine)".to_owned()),
            ("Checkout", "octo/widgets · widgets".to_owned()),
            ("Folder", "/home/user/src/widgets/api".to_owned()),
            ("Started", "2025-07-02 00:59:58".to_owned()),
            ("Last active", "2m · 2025-07-02 01:57:58".to_owned()),
        ]
    );
}

/// Before the first registry read, a stale card says it's checking the host. Missing stamps and a missing host name
/// stay absent so the card invents neither a 1970 time nor a locality mark for a host it can't place.
#[test]
fn a_card_leaves_out_what_the_session_does_not_say() {
    let row = local_session("e")
        .host(9)
        .host_name("")
        .created(0)
        .activity(0)
        .stale();
    let collections = collections(vec![listing(&["e"], std::slice::from_ref(&row))]);
    let summary = Summary::of("e", &row.row(), &collections, None, VIEWER, None);
    let checking = (
        "Host state",
        "Checking host: this is the session's last-known state".to_owned(),
    );
    assert_eq!(
        facts(&summary),
        [checking.clone(), ("Folder", "/home/user/src/e".to_owned())]
    );
    assert!(summary.stale);
    assert_eq!(summary.status, Some(CardStatus::Live(Live::Running)));

    let named = row.host_name("unplaced-host");
    let summary = Summary::of("e", &named.row(), &collections, None, VIEWER, None);
    assert_eq!(
        facts(&summary),
        [
            checking,
            ("Host", "unplaced-host".to_owned()),
            ("Folder", "/home/user/src/e".to_owned()),
        ]
    );
    assert!(matches!(summary.facts[1], Fact::Host { mark: None, .. }));
}

// ---- The card and the marks beside the sidebar ----------------------------------------------------------------------

/// The real main view over `rows` with the first one open and compact `compact`, the local host and host 3 registered.
fn open_rows<'a>(
    cx: &'a mut TestAppContext,
    rows: &[Fixture],
    compact: bool,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let order: Vec<&str> = rows.iter().map(|row| row.key).collect();
    let preferences = Preferences {
        compact: Some(compact),
        visit_history: vec![order[0].to_owned()],
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    open_main(
        cx,
        vec![
            listing(&order, rows),
            preferences_state(preferences),
            hosts(&[local(), remote(3, "ops@host3.example.invalid")]),
        ],
    )
}

/// The tooltip showing once the pointer has moved from a corner of the control drawn under `row` onto `at` and rested
/// for the hover delay; fails when none shows. A corner of the row is inside its padding, clear of every mark, so a mark
/// reached from there is the latest hover, as a pointer reaches it.
fn shown_at(cx: &mut VisualTestContext, row: &str, at: Point<Pixels>) -> ShownTooltip {
    let corner = match node(&frame(cx), row) {
        Some(row) => row.bounds.origin + point(px(2.), px(2.)),
        None => panic!("{row} was not drawn"),
    };
    for at in [corner, at] {
        cx.simulate_mouse_move(at, None, Modifiers::none());
        test_support::settle(cx);
    }
    test_support::advance(cx, layers::HOVER_DELAY);
    test_support::redraw(cx);
    match cx.update(|window, cx| layers::shown_tooltip(window, cx)) {
        Some(shown) => shown,
        None => panic!("no tooltip shows"),
    }
}

/// [`shown_at`] the middle of the element drawn under `target`, inside `row`.
fn shown_over(cx: &mut VisualTestContext, row: &str, target: &str) -> ShownTooltip {
    let at = match node(&frame(cx), target) {
        Some(target) => target.bounds.center(),
        None => panic!("{target} was not drawn"),
    };
    shown_at(cx, row, at)
}

/// [`shown_at`] the middle of `key`'s title, clear of every mark: the row's own hover, its summary card.
fn card_over_title(cx: &mut VisualTestContext, key: &str, title: &str) -> ShownTooltip {
    let row = format!("session-row-{key}");
    let at = texts_within(&frame(cx), &row)
        .into_iter()
        .find(|text| text.text.as_ref() == title)
        .unwrap_or_else(|| panic!("{key}'s title was not painted"))
        .bounds
        .center();
    shown_at(cx, &row, at)
}

/// The words painted inside `key`'s card, top to bottom, with the isolates around host values taken out.
fn card_words(cx: &mut VisualTestContext, key: &str) -> Vec<String> {
    texts_within(&frame(cx), &format!("{SUMMARY_ID_PREFIX}{key}"))
        .into_iter()
        .map(|text| painted_words(&text.text))
        .collect()
}

/// The words [`card_words`] reads from the card of a [`local_session`] keyed `key` (its directory is `/home/user/src/`
/// and the key), top to bottom: the header, each fact under its label, and the footer, with the times in the app's zone
/// as a test pins it five hours west of UTC (`local_time::pin(-5 * 3_600, cx)`).
fn local_card_words(key: &str) -> Vec<String> {
    [
        "Fix the widget",
        "Running",
        "Codex · YOLO · Model: gpt-5 · Effort: High",
        "Host",
        "Local (this machine)",
        "Folder",
        &format!("/home/user/src/{key}"),
        "Started",
        "2025-07-01 17:59:58",
        "Last active",
        "2m · 2025-07-01 18:57:58",
        CLICK_HINT,
        ACTIONS_HINT,
    ]
    .map(str::to_owned)
    .into()
}

/// Whether `key`'s card is in the frame at all: the layer manager draws its view only while it shows.
fn card_drawn(cx: &mut VisualTestContext, key: &str) -> bool {
    node(&frame(cx), &format!("{SUMMARY_ID_PREFIX}{key}")).is_some()
}

/// The theme's accent and on-fill inks as the ring paints them.
fn ring_inks(cx: &mut VisualTestContext) -> (Hsla, Hsla) {
    cx.update(|_, cx| {
        let palette = theme::palette(cx);
        (theme::color(palette.accent), theme::color(palette.on_fill))
    })
}

/// R-G2PSX: "The summary card opens from the title or any unmarked part of the open button", and (R-2XVX8) it sits
/// "just right of the sidebar", with a notch pointing back to the row. "A thin accent ring identifies a control while
/// its help shows." On a selected row the ring uses the on-fill ink. Specified, over a running local session `b` beside
/// the open session `a`: resting on b's title shows its card beside the sidebar, reporting the row's words `Running —
/// open this session`, with the accent ring painted at b's open control's own bounds with square corners and the notch
/// drawn; the card paints exactly `Fix the widget`, `Running`, the agent line, Host `Local (this machine)`, Directory,
/// Started, Last active (both times in the app's zone, pinned five hours west of UTC), `Click to open` and `⋯ For
/// actions`, in that order; resting on the open row a's title shows a's card with its ring in the on-fill ink.
#[gpui::test]
fn a_rows_title_shows_its_summary_card_beside_the_sidebar_with_its_ring(cx: &mut TestAppContext) {
    let (_fake, cx) = open_rows(cx, &[local_session("a"), local_session("b")], false);
    cx.update(|_, cx| local_time::pin(-5 * 3_600, cx));
    let (accent, on_fill) = ring_inks(cx);
    let shown = card_over_title(cx, "b", "Fix the widget");
    assert_eq!(shown.side(), TooltipSide::Beside);
    assert_eq!(shown.text, "Running — open this session");
    let control = node(&frame(cx), "session-row-b")
        .expect("b's open control is drawn")
        .bounds;
    let Some(ring) = shown.ring() else {
        panic!("a ring is painted on b's open control");
    };
    assert_eq!(
        (ring.bounds, ring.color, ring.radius),
        (control, accent, px(0.))
    );
    assert!(
        cx.debug_bounds("tooltip-notch").is_some(),
        "the notch shows"
    );
    assert_eq!(card_words(cx, "b"), local_card_words("b"));

    let shown = card_over_title(cx, "a", "Fix the widget");
    assert_eq!(shown.side(), TooltipSide::Beside);
    assert_eq!(shown.ring().map(|ring| ring.color), Some(on_fill));
    assert_eq!(card_words(cx, "a")[0], "Fix the widget");
}

/// The help of the mark drawn under `target` in `row` that the pointer rests on, checked as that mark's own and not the
/// row's summary card, whose help is beside the sidebar with a ring too: it shows beside the sidebar, says `words` (or
/// starts with them, for help longer than a test should spell out), and its ring is painted in `color` with `radius`
/// corners exactly on the mark's own bounds, inside its 1-pixel border when it has one (`bordered`).
#[allow(
    clippy::too_many_arguments,
    reason = "one mark's expected help, ring and border"
)]
fn assert_mark_help(
    cx: &mut VisualTestContext,
    row: &str,
    target: &str,
    words: &str,
    color: Hsla,
    radius: Pixels,
    bordered: bool,
) {
    let shown = shown_over(cx, row, target);
    check_mark_help(cx, &shown, target, words, color, radius, bordered);
}

/// [`assert_mark_help`]'s checks of `shown`, however it was called up (the pointer resting on the mark, or keyboard
/// focus landing on it): the mark's own help beside the sidebar, saying or starting with `words`, its ring in `color`
/// with `radius` corners on the mark's own bounds (inside its 1-pixel border when `bordered`).
fn check_mark_help(
    cx: &mut VisualTestContext,
    shown: &ShownTooltip,
    target: &str,
    words: &str,
    color: Hsla,
    radius: Pixels,
    bordered: bool,
) {
    assert_eq!(shown.side(), TooltipSide::Beside, "{target}");
    assert!(
        shown.text.starts_with(words),
        "{target}: its own help, not the card's: {:?}",
        shown.text
    );
    let ring = shown.ring().unwrap_or_else(|| panic!("{target}: a ring"));
    let mut bounds = node(&frame(cx), target)
        .unwrap_or_else(|| panic!("{target} was not drawn"))
        .bounds;
    if bordered {
        bounds = gpui::Bounds::new(
            bounds.origin + point(px(1.), px(1.)),
            gpui::size(bounds.size.width - px(2.), bounds.size.height - px(2.)),
        );
    }
    assert_eq!(
        (ring.bounds, ring.color, ring.radius),
        (bounds, color, radius),
        "{target}: the ring on the mark itself"
    );
}

/// One notification, unread, as the helm lists it; its row draws a loud bell.
fn one_note() -> Value {
    json!([{ "seq": 5, "at": ACTIVE, "text": "Look at this" }])
}

/// Two pinned sessions with unread notifications, a timed muted wait and a stale session. Both tests hover the same
/// row layout to distinguish pressable controls from status marks.
fn open_rows_with_marks(cx: &mut TestAppContext) -> (FakeHelm, &mut VisualTestContext) {
    let unreachable = json!({
        "phase": "unreachable-reprobing",
        "cause": "transport-failure",
        "last_error": "timed out",
    });
    let rows = [
        local_session("a").pinned(1).notifications(one_note(), 0),
        local_session("b").pinned(2).notifications(one_note(), 0),
        local_session("s").host(3).stale(),
        local_session("w")
            .status(json!({"state": "waiting"}))
            .muted(Some((TEST_NOW + 120) * 1_000)),
    ];
    let order = ["a", "b", "s", "w"];
    let preferences = Preferences {
        visit_history: vec!["a".to_owned()],
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    let mut registry = hosts(&[local(), remote(3, "ops@host3.example.invalid")]);
    registry.entries[1].value["state"] = unreachable;
    let (fake, cx) = open_main(
        cx,
        vec![
            listing(&order, &rows),
            preferences_state(preferences),
            registry,
        ],
    );
    assert_eq!(selected(cx).as_deref(), Some("a"), "a is the open row");
    (fake, cx)
}

/// A mark's own help covers the neighboring rows if beside placement is lost. Its words distinguish it from
/// the summary card, and the notch shows which mark they describe.
fn assert_status_help(
    cx: &mut VisualTestContext,
    row: &str,
    target: &str,
    words: &str,
) -> ShownTooltip {
    let shown = shown_over(cx, row, target);
    assert_eq!(shown.side(), TooltipSide::Beside, "{target}");
    assert!(shown.text.starts_with(words), "{target}: {:?}", shown.text);
    assert_status_notch(cx, target, &shown);
    assert!(shown.ring().is_none(), "{target} is a status mark");
    shown
}

/// Ringless help must track its own mark, including among neighbors that would give the same notch height.
pub(super) fn assert_status_notch(cx: &mut VisualTestContext, target: &str, shown: &ShownTooltip) {
    let bounds = node(&frame(cx), target).expect("drawn status mark").bounds;
    assert_eq!(shown.target_bounds(), Some(bounds), "{target}");
    assert!(cx.debug_bounds("tooltip-notch").is_some(), "{target}");
}

/// Status marks sit among controls in both selected and unselected rows. Each mark keeps its own help and
/// notch beside the sidebar. The muted waiting mark names the deadline in the viewer's time zone, without
/// the action wording of the separate Unmute control.
#[gpui::test]
fn status_marks_show_help_beside_the_sidebar_without_a_ring(cx: &mut TestAppContext) {
    let (_fake, cx) = open_rows_with_marks(cx);
    let age = "Last activity 2025-07-01 23:57:58";
    for (target, words) in [
        (
            "session-row-b-host",
            "Local: on this machine, where the helm runs",
        ),
        ("session-row-b-agent", "Codex — "),
        ("session-row-b-age", age),
        ("session-row-b-pin", "Pinned"),
    ] {
        assert_status_help(cx, "session-row-b", target, words);
    }
    assert_status_help(cx, "session-row-a", "session-row-a-age", age);
    assert_status_help(
        cx,
        "session-row-s",
        "session-row-s-cause",
        "Host unreachable, retrying: this is the session's last-known state. Farhelm keeps trying to connect. See Hosts for details.",
    );
    cx.update(|_, cx| local_time::pin(-5 * 3_600, cx));
    test_support::redraw(cx);
    let muted = "Waiting — Muted until 19:01";
    let shown = assert_status_help(cx, "session-row-w", "session-seen-w", muted);
    assert_eq!(shown.text, muted);
    assert_eq!(
        test_support::label(cx, "session-seen-w").as_deref(),
        Some(muted)
    );
}

/// A ring identifies which control the help belongs to. The dot, grip, bell and menu keep their own beside
/// help and ring, including the selected row's inverse ink and the menu button's rounded corners.
#[gpui::test]
fn row_controls_show_help_beside_the_sidebar_with_a_ring(cx: &mut TestAppContext) {
    let (_fake, cx) = open_rows_with_marks(cx);
    let (accent, on_fill) = ring_inks(cx);
    let square = px(0.);
    let button_radius = metrics::RADIUS_SM - px(1.);
    let bell = "Notifications (1 unread). Click to view.";
    for (target, words, radius, bordered) in [
        ("session-seen-b", "Running — Mark unread", square, false),
        (
            "session-pin-grip-b",
            "Drag to reorder pinned sessions",
            square,
            false,
        ),
        ("session-bell-b", bell, square, false),
        (
            "session-menu-b",
            "Session actions: rename, clone, replace, stop, delete and more",
            button_radius,
            true,
        ),
    ] {
        assert_mark_help(cx, "session-row-b", target, words, accent, radius, bordered);
    }
    for (target, words) in [
        ("session-seen-a", "Running — Mark unread"),
        ("session-pin-grip-a", "Drag to reorder pinned sessions"),
        ("session-bell-a", bell),
    ] {
        assert_mark_help(cx, "session-row-a", target, words, on_fill, square, false);
    }
}

/// A compact row hides its last line, and R-SEM24 points to the card for what it hides ("the directory appears in full
/// in the row's hover summary card"; the Compact item says the folder is "shown on hover"); the old app showed the same
/// card in either density. The card's words stay what the compact row's description said, so a screen reader still
/// hears the hidden ended wording and cause. Specified, in compact mode, over a row `x` that exited with code 17 on the
/// host 3 where Farhelm isn't running, the card reports both the last exit and the host problem
/// beside the sidebar and shows the full folder. Each mark keeps its own help with a notch and no ring.
#[gpui::test]
fn a_compact_row_shows_the_same_card_with_its_hidden_folder(cx: &mut TestAppContext) {
    let unreachable = serde_json::to_value(crate::hosts::tests::remote_down()).unwrap();
    let rows = [
        local_session("a"),
        local_session("x")
            .title("Exited one")
            .host(3)
            .host_name("ops@host3.example.invalid")
            .stale()
            .status(json!({"state": "exited", "exit_code": 17})),
    ];
    let preferences = Preferences {
        compact: Some(true),
        visit_history: vec!["a".to_owned()],
        welcome_seen: Some(true),
        ..Preferences::default()
    };
    let mut registry = hosts(&[local(), remote(3, "ops@host3.example.invalid")]);
    registry.entries[1].value["state"] = unreachable;
    let (_fake, cx) = open_main(
        cx,
        vec![
            listing(&["a", "x"], &rows),
            preferences_state(preferences),
            registry,
        ],
    );
    let shown = card_over_title(cx, "x", "Exited one");
    assert_eq!(shown.side(), TooltipSide::Beside);
    assert_eq!(
        shown.text,
        "Exited (code 17) · Host isn't running Farhelm · /home/user/src/x — open this session"
    );
    let words = card_words(cx, "x");
    assert_eq!(&words[..2], ["Exited one", "Exited"]);
    assert_eq!(
        &words[3..8],
        [
            "Details",
            "Exited (code 17)",
            "Host state",
            "Host isn't running Farhelm: this is the session's last-known state",
            "Host"
        ]
    );
    assert!(
        words
            .windows(2)
            .any(|pair| pair == ["Folder", "/home/user/src/x"]),
        "the hidden folder in full: {words:?}"
    );
    for (target, words) in [
        ("session-row-x-ended", "Exited (code 17)"),
        (
            "session-row-x-cause",
            "Host isn't running Farhelm: this is the session's last-known state",
        ),
    ] {
        assert_status_help(cx, "session-row-x", target, words);
    }
}

// ---- On keyboard focus ----------------------------------------------------------------------------------------------

/// A keyboard user can't hover the compact row's error icon or clock. Tab exposes both on the card,
/// even when the host has reconnected and the session listing hasn't caught up.
/// The failure stays escaped, with the Error label only in the header.
#[gpui::test]
fn a_compact_card_on_focus_shows_the_failure_and_host_state(cx: &mut TestAppContext) {
    let rows = [
        local_session("a"),
        local_session("b")
            .host(3)
            .stale()
            .status(json!({"state": "error", "detail": "bad\u{202e}path"})),
    ];
    let (_fake, cx) = open_rows(cx, &rows, true);
    focus_on_as_menu_button(cx);
    key(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-b")
    );
    wait_hover_delay(cx);
    let words = card_words(cx, "b");
    assert_eq!(words[1], "Error");
    assert_eq!(
        &words[3..8],
        [
            "Details",
            "bad<U+202E>path",
            "Host state",
            "Refreshing session: this is the session's last-known state",
            "Host"
        ]
    );
}

/// Press `chord` and draw the frame it changes, which is where a control sees keyboard focus land on it.
fn key(cx: &mut VisualTestContext, chord: &str) {
    test_support::keys(cx, chord);
    test_support::redraw(cx);
}

/// The tooltip showing now, if any.
fn showing(cx: &mut VisualTestContext) -> Option<ShownTooltip> {
    cx.update(|window, cx| layers::shown_tooltip(window, cx))
}

/// Focus on `a`'s actions button, as the keyboard leaves it when Escape closes the menu a click opened there, so the
/// next Tab is a keyboard move onto `b`'s open control (the dot before it is no tab stop). Checks that premise. The
/// pointer is then parked in the middle of the main pane, away from the rows, so every help a test sees afterwards is
/// what keyboard focus called up, not the pointer's help on the button the click left it resting on.
fn focus_on_as_menu_button(cx: &mut VisualTestContext) {
    test_support::click(cx, "session-menu-a");
    key(cx, "escape");
    let sidebar_edge = test_support::bounds(cx, "session-row-a").right();
    let viewport = cx.update(|window, _| window.viewport_size());
    let parked = point((sidebar_edge + viewport.width) / 2., viewport.height * 0.6);
    cx.simulate_mouse_move(parked, None, Modifiers::none());
    test_support::redraw(cx);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-menu-a"),
        "the premise: focus is on a's actions button"
    );
}

/// Let the hover delay pass and draw the frame that shows what it woke.
fn wait_hover_delay(cx: &mut VisualTestContext) {
    test_support::advance(cx, layers::HOVER_DELAY);
    test_support::redraw(cx);
}

/// R-G2PSX: the summary card opens "from the title or any unmarked part of the open button, in either
/// density and on keyboard focus", and the old app showed it when Tab landed on the open button, after the same 300 ms
/// as for the pointer, taking it down when focus left. Without it a keyboard user never sees the card, which is where
/// the facts the row abbreviates are recorded in full, the directory above all. Specified, over the open session `a`
/// and a running local session `b`: Tab from a's actions button onto b's open control shows nothing 1 ms before the
/// hover delay and b's card once it ends, beside the sidebar, reporting `Running — open this session`, with the accent
/// ring on b's open control and the notch drawn, its painted words exactly those the pointer's card paints (in the
/// same pinned zone); Shift+Tab back onto a's actions button takes the card down and shows that button's own help
/// instead, at once; Shift+Tab onto the open row a's open control shows a's card with its ring in the on-fill ink;
/// Escape puts it away, and it stays away past the delay while focus rests there.
#[gpui::test]
fn tab_onto_a_rows_open_control_shows_its_card_until_focus_moves_on(cx: &mut TestAppContext) {
    let (_fake, cx) = open_rows(cx, &[local_session("a"), local_session("b")], false);
    cx.update(|_, cx| local_time::pin(-5 * 3_600, cx));
    let (accent, on_fill) = ring_inks(cx);
    focus_on_as_menu_button(cx);
    key(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-b"),
        "the premise: Tab reached b's open control"
    );
    test_support::advance(cx, layers::HOVER_DELAY - Duration::from_millis(1));
    test_support::redraw(cx);
    assert!(showing(cx).is_none(), "nothing before the hover delay");
    test_support::advance(cx, Duration::from_millis(1));
    test_support::redraw(cx);
    let Some(shown) = showing(cx) else {
        panic!("b's card shows once the delay ends");
    };
    assert_eq!(shown.side(), TooltipSide::Beside);
    assert_eq!(shown.text, "Running — open this session");
    let control = node(&frame(cx), "session-row-b")
        .expect("b's open control is drawn")
        .bounds;
    assert_eq!(
        shown
            .ring()
            .map(|ring| (ring.bounds, ring.color, ring.radius)),
        Some((control, accent, px(0.))),
        "the ring on b's open control"
    );
    assert!(
        cx.debug_bounds("tooltip-notch").is_some(),
        "the notch shows"
    );
    assert_eq!(card_words(cx, "b"), local_card_words("b"));

    key(cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-menu-a"),
        "the premise: Shift+Tab went back to a's actions button"
    );
    assert!(!card_drawn(cx, "b"), "b's card went with focus");
    let shown = showing(cx).expect("the actions button's own help shows at once");
    assert!(
        shown.text.starts_with("Session actions: "),
        "the button's help, not a card: {:?}",
        shown.text
    );

    key(cx, "shift-tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-a"),
        "the premise: Shift+Tab reached the open row's open control"
    );
    let Some(shown) = showing(cx) else {
        panic!("a's card shows at once, in the grace the button's help left");
    };
    assert_eq!(shown.text, "Running — open this session");
    assert_eq!(shown.ring().map(|ring| ring.color), Some(on_fill));
    assert_eq!(card_words(cx, "a"), local_card_words("a"));

    key(cx, "escape");
    wait_hover_delay(cx);
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-a"),
        "the premise: focus still rests on a's open control"
    );
    assert!(showing(cx).is_none(), "Escape put the card away");
    assert!(!card_drawn(cx, "a"), "and it is not painted");
}

/// The old app showed every focus-visible control's help on keyboard focus, and inside a row a focused mark is what
/// the user is on, so its own help must show rather than the card of the open control around it; that help sits beside
/// the sidebar like the pointer's, or it would cover the rows below. Specified, over the open session `a` and a running
/// local session `b` with one unread notification: Tab onto b's open control shows its card; Tab onto b's bell shows
/// the bell's own help (`Notifications (1 unread). Click to view.`) at once, beside the sidebar with the accent ring
/// square on the bell, and b's card is no longer painted; Tab onto b's actions button shows its own help (`Session
/// actions: …`) with the ring following the button's corners inside its edge.
#[gpui::test]
fn a_focused_row_mark_shows_its_own_help_beside_the_sidebar_not_the_card(cx: &mut TestAppContext) {
    let rows = [
        local_session("a"),
        local_session("b").notifications(one_note(), 0),
    ];
    let (_fake, cx) = open_rows(cx, &rows, false);
    let (accent, _) = ring_inks(cx);
    focus_on_as_menu_button(cx);
    key(cx, "tab");
    assert_eq!(
        test_support::focused_id(cx).as_deref(),
        Some("session-row-b"),
        "the premise: Tab reached b's open control"
    );
    wait_hover_delay(cx);
    assert!(card_drawn(cx, "b"), "the premise: b's card is drawn");
    assert_eq!(
        showing(cx).map(|shown| shown.text.to_string()),
        Some("Running — open this session".to_owned()),
        "the premise: b's card shows on its open control"
    );

    let button_radius = metrics::RADIUS_SM - px(1.);
    for (target, words, radius, bordered) in [
        (
            "session-bell-b",
            "Notifications (1 unread). Click to view.",
            px(0.),
            false,
        ),
        (
            "session-menu-b",
            "Session actions: rename, clone, replace, stop, delete and more",
            button_radius,
            true,
        ),
    ] {
        key(cx, "tab");
        assert_eq!(
            test_support::focused_id(cx).as_deref(),
            Some(target),
            "the premise: Tab reached {target}"
        );
        let shown = showing(cx).unwrap_or_else(|| panic!("{target}: its help shows at once"));
        check_mark_help(cx, &shown, target, words, accent, radius, bordered);
        assert!(!card_drawn(cx, "b"), "{target}: the card is gone");
    }
}
