//! Tests of Settings → Containers ([`super::containers`]) over the helm client's fake: the container hosts the section
//! lists from the pushed hosts and their Podman checks, the checks it asks for, the leftovers it reads, Delete's
//! question and its requests, failed reads, and refresh rounds.
//!
//! The dialog is opened from the gear as in the dialog's own tests (`super::tests`), whose helpers these share. Every
//! step ends in one of the shared harness's step helpers, so the focus and layer invariants are checked after each.

use farhelm_helm_client::Method;
use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_proto::ui_channel::{
    Availability, Collection, CollectionChanges, ContainerCheckView, DuplicateIdentityRefusal,
    DuplicateIdentitySurface, HostStateView, HostView, Preferences,
};
use gpui::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::Section;
use super::recipe_tests::{pressable, words as painted_words};
use super::tensorlake_tests::press;
use super::tests::{
    InFront, ask_to_close_over_a_draft, available, drawn, finish_a_closing_checkout_save, heading,
    label_of, open_rail, open_rail_with, open_rail_with_hosts, open_settings, painted, push_hosts,
    reach, section_button, sent, start_a_closing_checkout_save, type_a_checkout_draft,
};
use crate::hosts::tests::{aliased, connected, host, hosts};
use crate::test_support::{any_open, center, click, focused_id, frame, keys, settle};

// ---- Helpers -------------------------------------------------------------------------------------------------------

/// The leftovers read Containers sends as it is shown and on each Refresh.
const LEFTOVERS: &str = "/api/container-orphans";

/// The Delete of [`leftover`]'s container, whose id is 64 times `a`.
const LEFTOVER_DELETE: &str = "containers-leftover-podman_host:7-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa-delete";

/// The same for a container whose id is 64 times `b`.
const ABOVE_DELETE: &str = "containers-leftover-podman_host:7-bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-delete";

/// A leftover as `GET /api/container-orphans` answers it: named `name` on container host 7, with host row `host` if any.
fn leftover(name: &str, host: Option<i64>) -> Value {
    json!({ "id": "a".repeat(64), "name": name, "place": { "kind": "podman_host", "host": 7 }, "role": "session",
            "host": host })
}

/// A whole listing as `GET /api/container-orphans` answers it: the leftovers, and the hosts the helm did not ask, by id
/// and name.
fn listed(containers: Value, not_asked: &[(i64, &str)]) -> Value {
    let not_asked: Vec<Value> = not_asked
        .iter()
        .map(|(id, name)| json!({ "id": id, "name": name }))
        .collect();
    json!({ "containers": containers, "not_asked": not_asked })
}

/// Container host `id` named `name` (its alias) as the hosts collection carries it: an ssh host whose check is running
/// or not (`refreshing`), with the latest finished check's `result`: `None` when no check of its current address has
/// finished, else when it ended and why it failed (`None`: it passed).
fn container_host(
    id: i64,
    name: &str,
    refreshing: bool,
    result: Option<(u64, Option<&str>)>,
) -> HostView {
    let mut view = aliased(
        host(id, "ssh", connected()),
        name,
        &format!("dev@{name}.invalid"),
    );
    view.container_check = Some(ContainerCheckView {
        checked_at: result.map(|(at, _)| at),
        refreshing,
        usable: matches!(result, Some((_, None))),
        reason: result.and_then(|(_, reason)| reason.map(str::to_owned)),
        lingering_command: None,
        check_id: result.map(|(at, _)| at),
        lingering_target: None,
        lingering_unverified: false,
        duplicate_identity: None,
    });
    view
}

/// [`container_host`], usable, whose account does not linger, so the row warns that sessions there may end.
fn warning_host(id: i64, name: &str) -> HostView {
    let mut view = container_host(id, name, false, Some((100, None)));
    if let Some(check) = view.container_check.as_mut() {
        check.lingering_command = Some("sudo loginctl enable-linger dev".into());
        check.lingering_target = Some("shown-account".into());
    }
    view
}

/// `commands` as (method, path).
fn paths(commands: &[FakeCommand]) -> Vec<(Method, String)> {
    commands
        .iter()
        .map(|command| (command.method, command.path.clone()))
        .collect()
}

/// The commands sent since the last call, as (method, path).
fn sent_paths(helm: &mut FakeHelm) -> Vec<(Method, String)> {
    paths(&sent(helm))
}

/// A check of each of `hosts`, in order, as (method, path).
fn checks_of(hosts: &[i64]) -> Vec<(Method, String)> {
    hosts
        .iter()
        .map(|host| (Method::Post, format!("/api/hosts/{host}/podman-probe")))
        .collect()
}

/// What one round sends, split: the leftovers read's id, and the checks of the container hosts it asked for.
struct Round {
    leftovers: u64,
    checks: Vec<FakeCommand>,
}

/// The commands a round just sent ([`Round`]), after checking they are the leftovers read and then a check of each of
/// `hosts`, in order, and nothing else.
fn round(helm: &mut FakeHelm, hosts: &[i64]) -> Round {
    let commands = sent(helm);
    let mut expected = vec![(Method::Get, LEFTOVERS.to_string())];
    expected.extend(checks_of(hosts));
    assert_eq!(
        paths(&commands),
        expected,
        "the leftovers read, then a check of each container host"
    );
    Round {
        leftovers: commands[0].id,
        checks: commands[1..].to_vec(),
    }
}

/// Open Settings and show Containers, returning what its first round sent ([`round`]), a check of each of `hosts`.
fn show_containers(helm: &mut FakeHelm, cx: &mut VisualTestContext, hosts: &[i64]) -> Round {
    open_settings(cx);
    assert_eq!(sent(helm), [], "the premise: Sessions reads nothing");
    click(cx, section_button(Section::Containers));
    assert_eq!(heading(cx).as_deref(), Some("Containers"));
    round(helm, hosts)
}

/// Answer `checks` with 202 and no body, as the helm answers a check it started in the background.
fn answer_checks(helm: &mut FakeHelm, checks: &[FakeCommand], cx: &mut VisualTestContext) {
    for check in checks {
        helm.reply(check.id, 202, None);
    }
    settle(cx);
}

/// Show Containers checking `hosts`, with the leftovers read answered by `leftovers` and the checks answered (202),
/// after which nothing is out.
fn show_containers_with(
    helm: &mut FakeHelm,
    cx: &mut VisualTestContext,
    hosts: &[i64],
    leftovers: Value,
) {
    let first = show_containers(helm, cx, hosts);
    helm.reply(first.leftovers, 200, Some(leftovers));
    answer_checks(helm, &first.checks, cx);
    assert_eq!(sent(helm), [], "nothing follows the checks by itself");
}

// ---- The container hosts -------------------------------------------------------------------------------------------

/// The plain check reason already spells the space. Drawing that reason as host text
/// would make the ID look like a different one that literally contains the escape.
/// Check the painted row and its spoken status as the host list changes.
#[gpui::test]
fn a_container_check_distinguishes_a_space_from_a_literal_escape(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[]);
    show_containers_with(&mut helm, cx, &[], listed(json!([]), &[]));
    for (identity, expected) in [
        ("prod 1", "prod<U+0020>1"),
        ("prod<U+0020>1", "prod<U+003C>U+0020>1"),
    ] {
        let reason = format!("Farhelm ID \"{expected}\"");
        let mut view = container_host(7, "build-box", false, Some((100, Some(&reason))));
        view.state = HostStateView::Duplicate {
            twin: 8,
            identity: identity.into(),
        };
        let check = view.container_check.as_mut().unwrap();
        check.duplicate_identity = Some(DuplicateIdentityRefusal {
            identity: identity.into(),
            holder_name: Some("אב\nbox".into()),
            surface: DuplicateIdentitySurface::ContainerCheck,
        });
        push_hosts(&mut helm, &[view], cx);
        let label = label_of(cx, "containers-host-7-state").unwrap();
        assert!(label.contains("Hosts panel in the main window"), "{label}");
        let drawn = painted(cx);
        for value in [expected, "אב<U+000A>box"] {
            assert!(label.contains(value), "{label}");
            assert!(
                crate::host_text::tests::paints_isolated(&drawn, value),
                "{drawn}"
            );
        }
    }
}

/// R-DNXMR: "Settings → Containers shows probe status per host"; the old section listed every
/// host that can hold containers with Ready or the check's reason and "· Refreshing…", and asked for a fresh check of
/// each when it opened. The hosts and their checks are pushed, so the rows draw at once; the leftovers are not, so the
/// section reads them once per opening. Specified: with build-box passed, gpu-1 failed and checking, and a Tensorlake
/// host (which carries no check), showing Containers sends the leftovers read and then a check of build-box and of
/// gpu-1, in that order and nothing else; the rows read "build-box Ready" and "gpu-1 Podman is not installed on this
/// host · Refreshing…" before anything answers, the Tensorlake host is not listed, and the leftovers read as being
/// read; once answered with none, they read "None found"; the checks' answers send nothing; showing another section and
/// Containers again sends nothing.
#[gpui::test]
fn containers_lists_the_pushed_container_hosts_reads_the_leftovers_once_and_checks_each_host(
    cx: &mut TestAppContext,
) {
    let mut sandbox = host(9, "tensorlake", connected());
    sandbox.name = "sandbox-host".into();
    let not_installed = Some((100, Some("Podman is not installed on this host")));
    let (mut helm, cx, _gear) = open_rail_with_hosts(
        cx,
        &[
            container_host(7, "build-box", false, Some((100, None))),
            container_host(8, "gpu-1", true, not_installed),
            sandbox,
        ],
    );
    let first = show_containers(&mut helm, cx, &[7, 8]);
    let shown = painted_words(cx);
    assert!(shown.contains("build-box Ready"), "{shown}");
    assert!(
        shown.contains("gpu-1 Podman is not installed on this host · Refreshing…"),
        "{shown}"
    );
    assert!(
        !shown.contains("sandbox-host"),
        "a sandbox is not a container host: {shown}"
    );
    assert!(shown.contains("Checking…"), "{shown}");

    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);
    assert!(painted(cx).contains("None found"));
    answer_checks(&mut helm, &first.checks, cx);
    assert_eq!(sent(&mut helm), [], "the checks' answers send nothing");

    click(cx, section_button(Section::Hosts));
    click(cx, section_button(Section::Containers));
    assert_eq!(sent(&mut helm), [], "read and checked once per opening");
}

/// A complete empty result can get old while Settings stays open. Both buttons must check the hosts too,
/// replace that result with progress, and stay busy together until the new listing answers. The displayed
/// minute belongs to the reply, even if the request and a later redraw fall in different minutes.
#[gpui::test]
fn both_refresh_buttons_check_again_and_show_the_local_time(cx: &mut TestAppContext) {
    const REFRESH: [&str; 2] = ["containers-refresh", "containers-leftovers-refresh"];
    let (mut helm, cx, _gear) = open_rail_with_hosts(
        cx,
        &[container_host(7, "build-box", false, Some((100, None)))],
    );
    cx.update(|_, cx| crate::local_time::pin(-5 * 3_600, cx));
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));
    for (button, expected) in REFRESH.into_iter().zip(["18:59", "19:00"]) {
        assert_eq!(pressable(cx, button), Some(true));
        press(cx, button);
        assert_eq!(focused_id(cx).as_deref(), Some(button));
        let read = round(&mut helm, &[7]);
        let status = frame(cx)
            .into_iter()
            .find(|node| node.element_id.as_deref() == Some("containers-leftovers-reading"))
            .expect("a read shows progress");
        assert_eq!(status.role, Some(gpui::Role::Status));
        assert_eq!(status.label.as_deref(), Some("Checking…"));
        assert!(!drawn(cx, "containers-leftovers-none"));
        for id in REFRESH {
            assert_eq!(available(cx, id), Some(true));
            assert_eq!(pressable(cx, id), Some(false));
        }
        if button == REFRESH[1] {
            // The test clock starts at 23:59:58 UTC.
            crate::test_support::advance(cx, std::time::Duration::from_secs(3));
        }
        helm.reply(read.leftovers, 200, Some(listed(json!([]), &[])));
        answer_checks(&mut helm, &read.checks, cx);
        assert_eq!(
            label_of(cx, "containers-leftovers-none"),
            Some(format!("None found · checked {expected}"))
        );
        assert!(!drawn(cx, "containers-leftovers-reading"));
        assert_eq!(focused_id(cx).as_deref(), Some(button));
    }
    crate::test_support::advance(cx, std::time::Duration::from_secs(60));
    cx.update(|window, _| window.refresh());
    settle(cx);
    assert_eq!(
        label_of(cx, "containers-leftovers-none").as_deref(),
        Some("None found · checked 19:00")
    );
}

/// "None found" would be untrue of a container host the helm never asked, so the hosts it names show instead, also
/// beside leftovers found elsewhere and beside the reason of a later read that failed. The names are the user's or a
/// host's own, so a hidden character in one is spelled out. Specified: with no leftovers and two hosts not asked, the
/// section reads "Not checked:" and both names, and not "None found"; a Refresh that finds a leftover and one host not
/// asked shows both; a failed Refresh keeps them; and one that asked every host and found nothing reads "None found".
#[gpui::test]
fn hosts_the_listing_did_not_ask_show_instead_of_none_found(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with_hosts(
        cx,
        &[container_host(7, "build-box", false, Some((100, None)))],
    );
    show_containers_with(
        &mut helm,
        cx,
        &[7],
        listed(json!([]), &[(7, "build-box"), (8, "gpu\u{202e}1")]),
    );
    let shown = painted_words(cx);
    assert!(
        shown.contains("Not checked: build-box, gpu<U+202E>1"),
        "{shown}"
    );
    assert!(!shown.contains("None found"), "{shown}");
    let line = "containers-leftovers-not-checked";
    let node = frame(cx)
        .into_iter()
        .find(|node| node.element_id.as_deref() == Some(line));
    let role = node.and_then(|node| node.role);
    assert_eq!(role, Some(gpui::Role::Status), "as None found is");

    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7]);
    let found = listed(json!([leftover("build-check", None)]), &[(8, "gpu-1")]);
    helm.reply(next.leftovers, 200, Some(found));
    answer_checks(&mut helm, &next.checks, cx);
    let both = |cx: &mut VisualTestContext| {
        let shown = painted_words(cx);
        shown.contains("build-check") && shown.contains("Not checked: gpu-1")
    };
    assert!(both(cx), "{}", painted_words(cx));

    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7]);
    helm.reply(next.leftovers, 502, Some(json!("the host is away")));
    answer_checks(&mut helm, &next.checks, cx);
    assert!(drawn(cx, "containers-leftovers-error"));
    assert!(both(cx), "{}", painted_words(cx));

    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7]);
    helm.reply(next.leftovers, 200, Some(listed(json!([]), &[])));
    answer_checks(&mut helm, &next.checks, cx);
    let shown = painted_words(cx);
    assert!(
        shown.contains("None found") && !shown.contains("Not checked"),
        "{shown}"
    );
}

/// The listing is not read again when a host joins or moves, so its "None found" would then be claimed of a host the
/// helm never asked. Specified: after a listing that asked every host and found nothing, gpu-1 pushed in shows as
/// "Not checked" instead of "None found"; build-box moved to a new address joins it; moved back, and gpu-1 gone, the
/// section reads "None found" again.
#[gpui::test]
fn a_host_the_listing_could_not_know_is_not_covered_by_none_found(cx: &mut TestAppContext) {
    let ready = Some((100, None));
    let build_box = container_host(7, "build-box", false, ready);
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&build_box));
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));
    assert!(painted_words(cx).contains("None found"));

    let gpu = container_host(8, "gpu-1", false, ready);
    push_hosts(&mut helm, &[build_box.clone(), gpu.clone()], cx);
    let shown = painted_words(cx);
    assert!(
        shown.contains("Not checked: gpu-1") && !shown.contains("None found"),
        "{shown}"
    );

    let mut moved = build_box.clone();
    moved.destination = Some("dev@moved.invalid".into());
    push_hosts(&mut helm, &[moved, gpu], cx);
    let shown = painted_words(cx);
    assert!(shown.contains("Not checked: build-box, gpu-1"), "{shown}");

    let only = hosts(&[build_box]);
    helm.push(CollectionChanges {
        collection: only.collection,
        meta: only.meta,
        upsert: only.entries,
        remove: vec![HostView::key(8)],
    });
    settle(cx);
    let shown = painted_words(cx);
    assert!(
        shown.contains("None found") && !shown.contains("Not checked"),
        "{shown}"
    );
}

/// Two container hosts can have the same name, so the section tells them apart by ID: matched by name, a host that
/// joined after the listing would pass for the one the listing did not ask. Specified: the listing did not ask
/// build-box, and a second host named build-box is pushed in; both show as "Not checked".
#[gpui::test]
fn two_unchecked_hosts_with_one_name_both_show(cx: &mut TestAppContext) {
    let first = container_host(7, "build-box", false, Some((100, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&first));
    let skipped = listed(json!([]), &[(7, "build-box")]);
    show_containers_with(&mut helm, cx, &[7], skipped);
    let second = container_host(8, "build-box", false, Some((100, None)));
    push_hosts(&mut helm, &[first, second], cx);
    let shown = painted_words(cx);
    assert!(
        shown.contains("Not checked: build-box, build-box"),
        "{shown}"
    );
}

/// The hosts collection pushes a host's check when it starts and when it ends, whoever started it, so the row must
/// follow the push alone, with nothing read for it, and "· Refreshing…" must follow the check itself. Specified: with
/// build-box never checked and gpu-1 passed, the rows read "this host needs a Podman check" and Ready; build-box pushed
/// running adds "· Refreshing…"; pushed with a failed result, it reads that result's reason and drops the mark; gpu-1
/// pushed failed, then passed, reads its reason, then Ready; and nothing is sent throughout.
#[gpui::test]
fn a_pushed_result_changes_the_row_with_no_request_sent(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with_hosts(
        cx,
        &[
            container_host(7, "build-box", false, None),
            container_host(8, "gpu-1", false, Some((100, None))),
        ],
    );
    show_containers_with(&mut helm, cx, &[7, 8], listed(json!([]), &[]));
    let shown = painted_words(cx);
    assert!(
        shown.contains("build-box Needs a Podman check gpu-1 Ready"),
        "{shown}"
    );
    assert!(
        !shown.contains("Refreshing…"),
        "premise: no check is running"
    );

    let gpu_ready = container_host(8, "gpu-1", false, Some((100, None)));
    push_hosts(
        &mut helm,
        &[
            container_host(7, "build-box", true, None),
            gpu_ready.clone(),
        ],
        cx,
    );
    let shown = painted_words(cx);
    assert!(
        shown.contains("build-box Needs a Podman check · Refreshing…"),
        "{shown}"
    );
    let not_installed = Some((200, Some("Podman is not installed on this host")));
    let build_failed = container_host(7, "build-box", false, not_installed);
    push_hosts(&mut helm, &[build_failed.clone(), gpu_ready], cx);
    let shown = painted_words(cx);
    assert!(
        shown.contains("build-box Podman is not installed on this host"),
        "{shown}"
    );
    assert!(!shown.contains("Refreshing…"), "the push ended the mark");

    let cgroup = Some((300, Some("the systemd cgroup manager is not in use")));
    push_hosts(
        &mut helm,
        &[
            build_failed.clone(),
            container_host(8, "gpu-1", false, cgroup),
        ],
        cx,
    );
    assert!(painted_words(cx).contains("gpu-1 the systemd cgroup manager is not in use"));
    push_hosts(
        &mut helm,
        &[
            build_failed,
            container_host(8, "gpu-1", false, Some((400, None))),
        ],
        cx,
    );
    assert!(painted_words(cx).contains("gpu-1 Ready"));
    assert_eq!(sent(&mut helm), [], "a pushed result sends nothing");
}

/// The helm checks a host on its own only when a container launch or reconnect needs it; the old section's re-read on
/// every fleet notice is what checked a host added, or given a new address, while it was open. So the section must ask
/// for a check of such a host as the push shows it, and only once, since a check whose result never arrives would
/// otherwise be asked for on every push. Specified: with build-box listed and checked, gpu-1 pushed in with no result
/// shows its row and sends one `POST /api/hosts/8/podman-probe`; the same push again sends nothing; build-box renamed
/// to big-box at the same address shows the new name and sends nothing; build-box moved to a new address while a check
/// still runs (refreshing, no result) sends nothing, since that check's result is for the old address; once it ends
/// with no result, one check of host 7 goes out; moved back to its first address with no result, host 7 is checked
/// again; gpu-1 pushed out takes its row away and sends nothing.
#[gpui::test]
fn a_host_added_or_moved_while_shown_is_checked_once(cx: &mut TestAppContext) {
    let ready = Some((100, None));
    let build_box = container_host(7, "build-box", false, ready);
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&build_box));
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));

    let gpu = container_host(8, "gpu-1", false, None);
    push_hosts(&mut helm, &[build_box.clone(), gpu.clone()], cx);
    assert!(painted_words(cx).contains("build-box Ready gpu-1 Needs a Podman check"));
    assert_eq!(
        sent_paths(&mut helm),
        checks_of(&[8]),
        "the new host is checked"
    );
    push_hosts(&mut helm, &[build_box.clone(), gpu.clone()], cx);
    assert_eq!(sent(&mut helm), [], "and only once");

    let mut renamed = build_box.clone();
    renamed.name = "big-box".into();
    renamed.alias = Some("big-box".into());
    push_hosts(&mut helm, &[renamed.clone(), gpu.clone()], cx);
    let shown = painted_words(cx);
    assert!(shown.contains("big-box Ready"), "{shown}");
    assert!(!shown.contains("build-box"), "{shown}");
    assert_eq!(sent(&mut helm), [], "a rename keeps the address");

    let at = |destination: &str, refreshing: bool| {
        let mut host = container_host(7, "build-box", refreshing, None);
        host.name = "big-box".into();
        host.alias = Some("big-box".into());
        host.destination = Some(destination.into());
        host
    };
    push_hosts(&mut helm, &[at("dev@moved.invalid", true), gpu.clone()], cx);
    assert_eq!(sent(&mut helm), [], "a check still runs");
    push_hosts(
        &mut helm,
        &[at("dev@moved.invalid", false), gpu.clone()],
        cx,
    );
    assert_eq!(
        sent_paths(&mut helm),
        checks_of(&[7]),
        "a new address is checked afresh"
    );
    let back = at("dev@build-box.invalid", false);
    push_hosts(&mut helm, &[back.clone(), gpu], cx);
    assert_eq!(
        sent_paths(&mut helm),
        checks_of(&[7]),
        "moved back, the first address is checked again"
    );

    let only = hosts(&[back]);
    helm.push(CollectionChanges {
        collection: only.collection,
        meta: only.meta,
        upsert: only.entries,
        remove: vec![HostView::key(8)],
    });
    settle(cx);
    assert!(!painted(cx).contains("gpu-1"));
    assert_eq!(sent(&mut helm), [], "a host going sends nothing");
}

/// The old places read replaced the hosts with the helm's refusal of a check until its next read, which the next fleet
/// notice brought; here that lasts until the push brings a newer result for the refused host, or Refresh. The refusal
/// must stay readable through an unrelated push, and must not hide a newer result for its own host. Specified: with
/// build-box and gpu-1 checked and gpu-1's check refused, the refusal shows where the hosts were; a push of a newer
/// result for build-box leaves it; a push of a newer result for gpu-1 ends it and shows both rows, with nothing sent;
/// gpu-1's check refused again in the next round shows again until Refresh starts another.
#[gpui::test]
fn a_refused_check_shows_until_its_hosts_next_result(cx: &mut TestAppContext) {
    let ready = |id, name| container_host(id, name, false, Some((100, None)));
    let (mut helm, cx, _gear) =
        open_rail_with_hosts(cx, &[ready(7, "build-box"), ready(8, "gpu-1")]);
    let first = show_containers(&mut helm, cx, &[7, 8]);
    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    helm.reply(first.checks[0].id, 202, None);
    helm.reply(
        first.checks[1].id,
        503,
        Some(json!("fixture check refusal")),
    );
    settle(cx);
    assert!(drawn(cx, "containers-hosts-error"));
    assert!(painted(cx).contains("fixture check refusal"));

    let not_installed = Some((200, Some("Podman is not installed on this host")));
    let build_failed = container_host(7, "build-box", false, not_installed);
    push_hosts(&mut helm, &[build_failed.clone(), ready(8, "gpu-1")], cx);
    let shown = painted(cx);
    assert!(
        shown.contains("fixture check refusal"),
        "the refusal stays: {shown}"
    );
    assert!(!shown.contains("Podman is not installed"), "{shown}");

    let gpu_newer = container_host(8, "gpu-1", false, Some((300, None)));
    push_hosts(&mut helm, &[build_failed.clone(), gpu_newer], cx);
    let shown = painted_words(cx);
    assert!(!shown.contains("fixture check refusal"), "{shown}");
    assert!(
        shown.contains("build-box Podman is not installed on this host gpu-1 Ready"),
        "{shown}"
    );
    assert_eq!(sent(&mut helm), [], "a push sends nothing");

    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7, 8]);
    helm.reply(next.leftovers, 200, Some(listed(json!([]), &[])));
    helm.reply(next.checks[0].id, 202, None);
    helm.reply(next.checks[1].id, 503, Some(json!("fixture check refusal")));
    settle(cx);
    assert!(painted(cx).contains("fixture check refusal"));
    click(cx, "containers-refresh");
    let last = round(&mut helm, &[7, 8]);
    assert!(
        !painted(cx).contains("fixture check refusal"),
        "Refresh starts over"
    );
    helm.reply(last.leftovers, 200, Some(listed(json!([]), &[])));
    answer_checks(&mut helm, &last.checks, cx);
}

/// Refresh starts over, so it must take a shown refusal away at once, whatever pressed it: a click redraws the window
/// by itself, but a key press does not, and the leftovers' answer that would otherwise redraw can wait up to the helm's
/// host bound. Specified: with gpu-1's check refused and shown, Refresh pressed with Space sends a new round, and the
/// frame drawn for that press, read without asking for another, no longer shows the refusal.
#[gpui::test]
fn refresh_from_the_keyboard_takes_a_refusal_away_at_once(cx: &mut TestAppContext) {
    let ready = |id, name| container_host(id, name, false, Some((100, None)));
    let (mut helm, cx, _gear) =
        open_rail_with_hosts(cx, &[ready(7, "build-box"), ready(8, "gpu-1")]);
    let first = show_containers(&mut helm, cx, &[7, 8]);
    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    helm.reply(first.checks[0].id, 202, None);
    helm.reply(
        first.checks[1].id,
        503,
        Some(json!("fixture check refusal")),
    );
    settle(cx);
    assert!(
        painted(cx).contains("fixture check refusal"),
        "premise: the refusal shows"
    );

    reach(cx, "containers-refresh");
    keys(cx, "space");
    let next = round(&mut helm, &[7, 8]);
    // The frame as last drawn: `painted` would ask for a redraw of its own and hide a missing one.
    let drawn: Vec<String> = cx.update(|window, _| {
        window
            .driver_nodes()
            .iter()
            .flat_map(|node| node.texts.iter().map(|line| line.text.to_string()))
            .collect()
    });
    assert!(
        !drawn
            .iter()
            .any(|line| line.contains("fixture check refusal")),
        "{drawn:?}"
    );
    helm.reply(next.leftovers, 200, Some(listed(json!([]), &[])));
    answer_checks(&mut helm, &next.checks, cx);
}

/// The usual refusal of a check is of a host removed between the push the section listed it from and the request, so
/// a stale "not found" must not stay in place of the hosts until Refresh. Specified: with build-box and gpu-1 checked
/// and gpu-1's check refused, the refusal shows where the hosts were; a push that removes gpu-1 ends it and shows
/// build-box's row, with nothing sent.
#[gpui::test]
fn a_refused_checks_line_goes_with_its_host(cx: &mut TestAppContext) {
    let build_box = container_host(7, "build-box", false, Some((100, None)));
    let gpu = container_host(8, "gpu-1", false, Some((100, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[build_box.clone(), gpu]);
    let first = show_containers(&mut helm, cx, &[7, 8]);
    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    helm.reply(first.checks[0].id, 202, None);
    helm.reply(
        first.checks[1].id,
        404,
        Some(json!("fixture host not found")),
    );
    settle(cx);
    assert!(
        painted(cx).contains("fixture host not found"),
        "premise: the refusal shows"
    );

    let only = hosts(std::slice::from_ref(&build_box));
    helm.push(CollectionChanges {
        collection: only.collection,
        meta: only.meta,
        upsert: only.entries,
        remove: vec![HostView::key(8)],
    });
    settle(cx);
    let shown = painted_words(cx);
    assert!(!shown.contains("fixture host not found"), "{shown}");
    assert!(!drawn(cx, "containers-hosts-error"));
    assert!(shown.contains("build-box Ready"), "{shown}");
    assert_eq!(sent(&mut helm), [], "no Refresh, and nothing read");
}

/// The old section kept a failed read an error ("A failed discovery must stay an error; an empty list promises no
/// leftovers"), and a host that did not answer within the helm's bound reaches the GUI as such a failure. The hosts are
/// pushed now, so their failure is the hosts collection's: the helm could not read its registry, and the hosts it still
/// lists may be gone, so none is checked. Specified: with the hosts collection unavailable but still listing build-box,
/// Containers shows the helm's reason where the hosts would be and asks for no check; a refused leftovers read shows
/// its reason instead of "None found"; once the hosts list is pushed available, the round checks build-box, though it
/// has a result, as a round checks every host, and a second push sends nothing.
#[gpui::test]
fn failed_container_reads_show_their_reasons_and_never_none_found(cx: &mut TestAppContext) {
    let build_box = container_host(7, "build-box", false, Some((100, None)));
    let mut unreadable = hosts(std::slice::from_ref(&build_box));
    unreadable.meta.availability = Availability::Unavailable {
        error: "fixture registry refusal".into(),
    };
    assert_eq!(unreadable.collection, Collection::Hosts);
    let (mut helm, cx, _gear) = open_rail_with(cx, &Preferences::default(), vec![unreadable]);
    let first = show_containers(&mut helm, cx, &[]);
    helm.reply(
        first.leftovers,
        504,
        Some(json!("the host did not answer within 20 seconds")),
    );
    settle(cx);
    let shown = painted(cx);
    assert!(shown.contains("fixture registry refusal"), "{shown}");
    assert!(
        shown.contains("the host did not answer within 20 seconds"),
        "{shown}"
    );
    assert!(!shown.contains("None found"), "{shown}");
    assert!(drawn(cx, "containers-hosts-error") && drawn(cx, "containers-leftovers-error"));

    push_hosts(&mut helm, std::slice::from_ref(&build_box), cx);
    assert!(painted_words(cx).contains("build-box Ready"));
    assert_eq!(
        sent_paths(&mut helm),
        checks_of(&[7]),
        "the round's checks, now"
    );
    push_hosts(&mut helm, &[build_box], cx);
    assert_eq!(sent(&mut helm), []);
}

/// An unreachable place can fail a whole refresh. Keep the last known containers and error visible while checking, then use
/// the next successful listing as the new answer, even if it is empty.
#[gpui::test]
fn a_failed_refresh_keeps_the_previous_leftovers_until_a_read_succeeds(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("build-check", None)]), &[]),
    );
    assert!(drawn(cx, LEFTOVER_DELETE));

    click(cx, "containers-refresh");
    let failed = round(&mut helm, &[]);
    helm.reply(
        failed.leftovers,
        502,
        Some(json!("container host unreachable")),
    );
    settle(cx);
    assert!(drawn(cx, LEFTOVER_DELETE));
    assert!(drawn(cx, "containers-leftovers-error"));
    assert!(painted(cx).contains("container host unreachable"));

    click(cx, "containers-refresh");
    let recovered = round(&mut helm, &[]);
    assert!(drawn(cx, LEFTOVER_DELETE));
    assert!(drawn(cx, "containers-leftovers-error"));
    assert_eq!(
        label_of(cx, "containers-leftovers-reading").as_deref(),
        Some("Checking…")
    );
    helm.reply(recovered.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);
    assert!(drawn(cx, "containers-leftovers-none"));
    assert!(!drawn(cx, "containers-leftovers-error"));
    assert!(!drawn(cx, LEFTOVER_DELETE));
}

// ---- Delete --------------------------------------------------------------------------------------------------------

/// Generated names alone don't tell two hosts' leftovers apart. Delete
/// must repeat the row's escaped facts and local time for screen readers
/// too, even if the registry renames the host while the question is open.
#[gpui::test]
fn a_leftover_delete_repeats_the_rows_escaped_details_and_keeps_them(cx: &mut TestAppContext) {
    let mut host = container_host(7, "gpu\u{202e}1", false, Some((100, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&host));
    cx.update(|_, cx| crate::local_time::pin(2 * 3_600, cx));
    let mut row = leftover("run\u{202e}1", None);
    row["recipe"] = json!("dev\u{202e}2");
    row["status"] = json!("exited");
    row["created_at"] = json!(1_793_714_525);
    show_containers_with(&mut helm, cx, &[7], listed(json!([row]), &[]));
    let details = LEFTOVER_DELETE.replace("-delete", "-details");
    let expected = "Session container for dev<U+202E>2 on gpu<U+202E>1 · Created 2026-11-03 16:02:05 · Last known state: Stopped";
    assert_eq!(label_of(cx, &details).as_deref(), Some(expected));
    click(cx, LEFTOVER_DELETE);
    assert_eq!(
        label_of(cx, "containers-delete-name").as_deref(),
        Some("Delete container run<U+202E>1?")
    );
    assert_eq!(
        label_of(cx, "containers-delete-details").as_deref(),
        Some(expected)
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    host.name = "new name".into();
    host.alias = Some(host.name.clone());
    push_hosts(&mut helm, &[host], cx);
    assert!(label_of(cx, &details).unwrap().contains("on new name"));
    assert_eq!(
        label_of(cx, "containers-delete-details").as_deref(),
        Some(expected)
    );
}

/// A hand-started container can inherit the helper's labels. Only
/// matching reserved names without a host row get the helper tooltip and warning.
/// With the host gone, both the list and the question say so.
#[gpui::test]
fn only_rowless_helpers_with_matching_names_omit_the_unpushed_work_warning(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(&mut helm, cx, &[], listed(json!([]), &[]));
    let details = LEFTOVER_DELETE.replace("-delete", "-details");
    for (role, name, host, state, purpose, shown_state, helper) in [
        (
            "build",
            "farhelm-build-x",
            None,
            "running",
            "Image build helper",
            "Running",
            true,
        ),
        (
            "prepare",
            "farhelm-prepare-x",
            None,
            "paused",
            "Image preparation helper",
            "Paused",
            true,
        ),
        (
            "build",
            "farhelm-build-x",
            Some(8),
            "created",
            "Container",
            "Created",
            false,
        ),
        (
            "build",
            "manual",
            None,
            "stopped",
            "Container",
            "Stopped",
            false,
        ),
        (
            "prepare",
            "farhelm-build-x",
            None,
            "exited",
            "Container",
            "Stopped",
            false,
        ),
        (
            "unknown",
            "farhelm-build-x",
            None,
            "new\u{202e}state",
            "Container",
            "new<U+202E>state",
            false,
        ),
    ] {
        click(cx, "containers-refresh");
        let next = round(&mut helm, &[]);
        let mut row = leftover(name, host);
        row["role"] = json!(role);
        row["status"] = json!(state);
        helm.reply(next.leftovers, 200, Some(listed(json!([row]), &[])));
        settle(cx);
        let expected = format!("{purpose} on a removed host · Last known state: {shown_state}");
        assert_eq!(label_of(cx, &details), Some(expected.clone()));
        let at = center(cx, LEFTOVER_DELETE);
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        crate::test_support::advance(cx, crate::layers::HOVER_DELAY);
        let help = if helper {
            "Delete this temporary image helper and its files"
        } else {
            "Delete this container and all its processes and files"
        };
        assert_eq!(
            cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
                .map(|tooltip| tooltip.text)
                .as_deref(),
            Some(help)
        );
        click(cx, LEFTOVER_DELETE);
        assert_eq!(label_of(cx, "containers-delete-details"), Some(expected));
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        let warning = label_of(cx, "containers-delete-consequence").unwrap();
        assert_eq!(
            warning.contains("none of your sessions or checkouts"),
            helper,
            "{warning}"
        );
        assert_eq!(
            warning.contains("Every session, process, file and unpushed change"),
            !helper,
            "{warning}"
        );
        click(cx, "prompt-cancel");
    }
}

/// R-DNXMR: a container's removal destroys every session, process, file and unpushed change in it, so Delete must
/// always ask, Cancel must send nothing, and the confirmed request must name only the row that was asked about (its
/// place and canonical id; the helm rechecks ownership). A refusal must stay visible with the helm's words and leave
/// the row, so the user can retry ("retryable failure"). Specified: Delete on a leftover without a host row asks
/// a question naming it, with focus on Cancel and nothing sent; Cancel closes it with nothing sent; Delete
/// container sends `DELETE /api/container-orphans` with that place and id, while Refresh takes no press; the helm's
/// refusal keeps both lines on screen and in the alert's name so the cause stays readable. The row stays
/// and a second confirmed Delete that succeeds reads the leftovers
/// again.
#[gpui::test]
fn a_leftover_delete_asks_sends_its_place_and_id_and_shows_a_refusal(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("Interrupted launch", None)]), &[]),
    );
    click(cx, LEFTOVER_DELETE);
    let shown = painted_words(cx);
    // The name is a host part of its own, so the painted text has a break around it.
    assert!(
        shown.contains("Delete container Interrupted launch"),
        "{shown}"
    );
    assert!(
        shown.contains(
            "Every session, process, file and unpushed change in it will be permanently removed."
        ),
        "{shown}"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert_eq!(sent(&mut helm), [], "asking sends nothing");
    click(cx, "prompt-cancel");
    assert!(!drawn(cx, "prompt-confirm"), "Cancel closed the question");
    assert_eq!(sent(&mut helm), [], "Cancel sends nothing");

    click(cx, LEFTOVER_DELETE);
    click(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    assert_eq!(deletes.len(), 1, "{deletes:?}");
    assert_eq!(
        (deletes[0].method, deletes[0].path.as_str()),
        (Method::Delete, "/api/container-orphans")
    );
    assert_eq!(
        deletes[0].body,
        Some(json!({ "place": { "kind": "podman_host", "host": 7 }, "id": "a".repeat(64) }))
    );
    assert_eq!(
        (
            available(cx, "containers-refresh"),
            pressable(cx, "containers-refresh")
        ),
        (Some(true), Some(false)),
        "busy while it is out"
    );
    const FAILURE: &str = "container cleanup did not finish:\nfixture refusal";
    helm.reply(deletes[0].id, 502, Some(json!(FAILURE)));
    settle(cx);
    assert_eq!(
        label_of(cx, "containers-delete-error").as_deref(),
        Some(FAILURE)
    );
    let lines = crate::session_list::tests::painted(&frame(cx)).join("\n");
    assert!(lines.contains(FAILURE), "{lines}");
    assert!(painted(cx).contains("Interrupted launch"), "the row stays");
    assert_eq!(sent(&mut helm), [], "a refusal reads nothing");

    click(cx, LEFTOVER_DELETE);
    assert!(
        !painted(cx).contains("fixture refusal"),
        "asking again clears the old refusal"
    );
    click(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    helm.reply(deletes[0].id, 200, Some(json!({})));
    settle(cx);
    let reads = sent(&mut helm);
    assert_eq!(
        paths(&reads),
        [(Method::Get, LEFTOVERS.to_string())],
        "a done Delete reads the leftovers again"
    );
    assert!(drawn(cx, "containers-leftovers-reading"));
    assert!(!drawn(cx, "containers-leftovers-none"));
    assert!(!drawn(cx, LEFTOVER_DELETE));
    helm.reply(reads[0].id, 502, Some(json!("another host unreachable")));
    settle(cx);
    assert!(drawn(cx, "containers-leftovers-error"));
    assert!(!drawn(cx, LEFTOVER_DELETE), "the deleted row stays gone");
}

/// R-ZQ9X6 and R-RW94D: focus belongs to the container, not to its place in the list, as in the leftover sandbox list
/// (`focus_follows_a_sandbox_and_goes_to_refresh_when_it_is_gone`): a refresh must never leave focus on another
/// container's Delete, also when a dialog or the container's own question had focus as the refresh answered.
///
/// Specified: with focus on a container's Delete while a Refresh is out, an answer that lists another container above it
/// leaves focus there. An answer without that container then leaves focus on Refresh: at once, or when the dialog over
/// Settings or the Delete question that was in front closes.
#[gpui::test]
fn focus_follows_a_container_and_goes_to_refresh_when_it_is_gone(cx: &mut TestAppContext) {
    let another = |id: &str, name: &str| {
        let mut row = leftover(name, None);
        row["id"] = json!(id.repeat(64));
        row
    };
    let chosen = leftover("Interrupted launch", None);
    let (above, below) = (another("b", "Above"), another("c", "Below"));
    for in_front in InFront::ALL {
        let mut app = cx.new_app();
        let (mut helm, cx, _gear) = open_rail(&mut app, &Preferences::default());
        show_containers_with(&mut helm, cx, &[], listed(json!([chosen, below]), &[]));

        press(cx, "containers-refresh");
        let moved = round(&mut helm, &[]);
        reach(cx, LEFTOVER_DELETE);
        helm.reply(
            moved.leftovers,
            200,
            Some(listed(json!([above, chosen, below]), &[])),
        );
        settle(cx);
        assert!(painted(cx).contains("Above"));
        assert_eq!(
            focused_id(cx).as_deref(),
            Some(LEFTOVER_DELETE),
            "{in_front:?}: focus stays with the container"
        );

        press(cx, "containers-refresh");
        let gone = round(&mut helm, &[]);
        reach(cx, LEFTOVER_DELETE);
        in_front.open(cx, ABOVE_DELETE);
        helm.reply(
            gone.leftovers,
            200,
            Some(listed(json!([above, below]), &[])),
        );
        settle(cx);
        in_front.close(cx);
        assert_eq!(
            focused_id(cx).as_deref(),
            Some("containers-refresh"),
            "{in_front:?}"
        );
        assert_eq!(sent(&mut helm), [], "nothing was deleted");
    }
}

/// R-DNXMR: the reason a Delete did not finish is the only sign of a refused container's trouble, so it must stay while
/// the container may still be there, and an answer such as "the list shows whether the container is gone" must not stay
/// beside a list that shows it is.
///
/// Specified: a listing is out as the Delete is confirmed, and the Delete is refused. The reason stays when that
/// listing answers without the container, after a listing that fails, after one that has the container, and after one
/// that lacks it but names its host as not asked. A listing that lacks it and names only another host ends it.
#[gpui::test]
fn a_failed_deletes_reason_stays_until_a_later_listing_shows_the_container_gone(
    cx: &mut TestAppContext,
) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let left = json!([leftover("Interrupted launch", None)]);
    show_containers_with(&mut helm, cx, &[], listed(left.clone(), &[]));
    click(cx, "containers-refresh");
    let earlier = round(&mut helm, &[]);
    let delete = confirm_the_leftover_delete(&mut helm, cx);
    helm.reply(delete.id, 504, Some(json!("fixture: still deleting")));
    settle(cx);
    let shown = |cx: &mut VisualTestContext| {
        label_of(cx, "containers-delete-error").as_deref() == Some("fixture: still deleting")
    };
    assert!(shown(cx), "the premise: the reason shows");

    helm.reply(earlier.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);
    assert!(!drawn(cx, LEFTOVER_DELETE), "the premise: it was applied");
    assert!(shown(cx), "sent before the Delete was answered");

    for (status, answer, stays, why) in [
        (502, json!("fixture: host away"), true, "a failed listing"),
        (200, listed(left, &[]), true, "still listed"),
        (
            200,
            listed(json!([]), &[(7, "build-box")]),
            true,
            "its host was not asked",
        ),
        (
            200,
            listed(json!([]), &[(8, "gpu-1")]),
            false,
            "gone from its host",
        ),
    ] {
        click(cx, "containers-refresh");
        let next = round(&mut helm, &[]);
        assert!(shown(cx), "Refresh alone ends nothing");
        helm.reply(next.leftovers, status, Some(answer));
        settle(cx);
        assert_eq!(shown(cx), stays, "{why}");
    }
}

/// R-DNXMR: a container's host can be removed from Farhelm while the reason shows, and no listing will ever name that
/// host again, so waiting for an answer from it would keep the reason for good. Specified: with a refused Delete on
/// build-box, a listing that did not ask build-box keeps the reason; once build-box is gone from the hosts, the next
/// listing, which names no host, ends it.
#[gpui::test]
fn a_failed_deletes_reason_ends_after_its_host_was_removed(cx: &mut TestAppContext) {
    let build_box = container_host(7, "build-box", false, Some((100, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&build_box));
    let left = listed(json!([leftover("Interrupted launch", None)]), &[]);
    show_containers_with(&mut helm, cx, &[7], left);
    let delete = confirm_the_leftover_delete(&mut helm, cx);
    helm.reply(delete.id, 502, Some(json!("fixture refusal")));
    settle(cx);
    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7]);
    let skipped = listed(json!([]), &[(7, "build-box")]);
    helm.reply(next.leftovers, 200, Some(skipped));
    answer_checks(&mut helm, &next.checks, cx);
    assert!(drawn(cx, "containers-delete-error"));

    let none = hosts(&[]);
    helm.push(CollectionChanges {
        collection: none.collection,
        meta: none.meta,
        upsert: Vec::new(),
        remove: vec![HostView::key(7)],
    });
    settle(cx);
    click(cx, "containers-refresh");
    let next = round(&mut helm, &[]);
    helm.reply(next.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);
    assert!(!drawn(cx, "containers-delete-error"));
}

/// The same container ID can occur on another host. Only the row the question named may say Deleting…,
/// though every Delete and both Refresh buttons must ignore presses until the reply.
#[gpui::test]
fn a_delete_marks_only_the_confirmed_container_on_its_host(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let mut other = leftover("Other", None);
    other["place"]["host"] = json!(8);
    let other_delete = LEFTOVER_DELETE.replace("host:7", "host:8");
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("Chosen", None), other]), &[]),
    );
    assert_eq!(label_of(cx, &other_delete).as_deref(), Some("Delete"));
    press(cx, LEFTOVER_DELETE);
    press(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    assert_eq!(paths(&deletes), [(Method::Delete, LEFTOVERS.to_string())]);
    assert_eq!(label_of(cx, LEFTOVER_DELETE).as_deref(), Some("Deleting…"));
    assert_eq!(label_of(cx, &other_delete).as_deref(), Some("Delete"));
    for id in [
        LEFTOVER_DELETE,
        &other_delete,
        "containers-refresh",
        "containers-leftovers-refresh",
    ] {
        assert_eq!(available(cx, id), Some(true), "{id}");
        assert_eq!(pressable(cx, id), Some(false), "{id}");
    }
    helm.reply(deletes[0].id, 502, Some(json!("refused")));
    settle(cx);
    assert_eq!(label_of(cx, LEFTOVER_DELETE).as_deref(), Some("Delete"));
    assert_eq!(pressable(cx, LEFTOVER_DELETE), Some(true));
}

/// A keyboard user who confirms a Delete waits for the helm on that row, so the row's Delete must keep focus meanwhile
/// (R-DK175, R-7P3DR). A disabled Delete dropped it, and focus landed on whichever control was closest, which can be
/// another container's Delete.
///
/// Specified: with three containers and a listing out, Delete is confirmed on the second by keyboard. Its Delete then has
/// focus and is busy. The listing answers without the first container, and focus is still on the second one's Delete.
/// Once the Delete is done and its row is gone, focus is on Refresh, busy with the listing that follows, and not on the
/// Delete of the third container, which is now closer than that Refresh.
#[gpui::test]
fn a_confirmed_delete_keeps_focus_on_its_row_until_the_container_is_gone(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let chosen = leftover("Interrupted launch", None);
    let mut above = leftover("Above", None);
    above["id"] = json!("b".repeat(64));
    const BELOW_DELETE: &str = "containers-leftover-podman_host:7-cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc-delete";
    let mut below = leftover("Below", None);
    below["id"] = json!("c".repeat(64));
    let all = listed(json!([above, chosen, below]), &[]);
    show_containers_with(&mut helm, cx, &[], all);
    press(cx, "containers-refresh");
    let listing = round(&mut helm, &[]);

    press(cx, LEFTOVER_DELETE);
    press(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    assert_eq!(
        paths(&deletes),
        [(Method::Delete, "/api/container-orphans".to_string())]
    );
    let held = |cx: &mut VisualTestContext, when: &str| {
        assert_eq!(focused_id(cx).as_deref(), Some(LEFTOVER_DELETE), "{when}");
        assert_eq!(pressable(cx, LEFTOVER_DELETE), Some(false), "{when}: busy");
    };
    held(cx, "the answered question gives focus back");

    let rest = listed(json!([chosen, below]), &[]);
    helm.reply(listing.leftovers, 200, Some(rest));
    settle(cx);
    assert!(!drawn(cx, ABOVE_DELETE), "the premise: the row above went");
    held(cx, "the rows moved under it");
    let held_at = center(cx, LEFTOVER_DELETE);

    helm.reply(deletes[0].id, 200, None);
    settle(cx);
    assert!(!drawn(cx, LEFTOVER_DELETE));
    // The new read inserts Checking… above the remaining row, so its center moves too.
    assert!(
        (center(cx, BELOW_DELETE).y - held_at.y).abs()
            < (center(cx, "containers-refresh").y - held_at.y).abs(),
        "another Delete is closer vertically than the intended Refresh"
    );
    assert!(drawn(cx, "containers-leftovers-refresh"));
    assert_eq!(focused_id(cx).as_deref(), Some("containers-refresh"));
    assert_eq!(pressable(cx, "containers-refresh"), Some(false));
    round(&mut helm, &[]);
}

/// R-56SP9: a closing Save that finishes while a leftover's confirmed Delete is out leaves Settings open, so the
/// Delete's outcome is shown where the person can read it. The Delete is the list's own inline work, not a layer
/// (R-4F46F), so the check for a newer dialog that keeps Settings open did not see it, and Settings closed with the
/// Delete still out, its failure shown to nobody.
///
/// Specified: with a leftover listed, a post-clone command typed on Checkouts, and Close and Save, the leftover's Delete
/// is confirmed on Containers while the Save is out (the premise: its `DELETE` is out). The Save's done answer leaves
/// Settings open on Containers; the Delete's refusal then shows its reason there.
#[gpui::test]
fn a_closing_save_keeps_settings_open_while_a_leftover_delete_is_out(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("Interrupted launch", None)]), &[]),
    );
    let save = start_a_closing_checkout_save(&mut helm, cx);

    click(cx, section_button(Section::Containers));
    assert_eq!(
        sent(&mut helm),
        [],
        "showing Containers again reads nothing"
    );
    click(cx, LEFTOVER_DELETE);
    click(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    assert_eq!(
        paths(&deletes),
        [(Method::Delete, "/api/container-orphans".to_string())],
        "the premise: the Delete is out while the Save is"
    );

    finish_a_closing_checkout_save(&mut helm, cx, save);
    assert!(any_open(cx), "Settings stays open");
    assert_eq!(heading(cx).as_deref(), Some("Containers"));
    helm.reply(
        deletes[0].id,
        502,
        Some(json!("container cleanup did not finish: fixture refusal")),
    );
    settle(cx);
    assert!(
        painted(cx).contains("container cleanup did not finish: fixture refusal"),
        "the Delete's refusal is shown in the Settings that stayed open"
    );
}

/// Confirm the Delete of the one leftover on the shown Containers page, returning the `DELETE`, unanswered.
fn confirm_the_leftover_delete(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> FakeCommand {
    click(cx, LEFTOVER_DELETE);
    click(cx, "prompt-confirm");
    let deletes = sent(helm);
    assert_eq!(
        paths(&deletes),
        [(Method::Delete, "/api/container-orphans".to_string())],
        "the premise: the Delete is out"
    );
    deletes.into_iter().next().unwrap()
}

/// A successful save still cannot dismiss an unanswered Delete (R-56SP9). If the user waited,
/// show the question directly, even when they left it behind before closing Settings.
#[gpui::test]
fn a_closing_save_keeps_settings_open_under_a_question_left_on_another_page(
    cx: &mut TestAppContext,
) {
    close_with_delete_question(cx, false);
}

/// A click into Search leaves Checkouts visible. Keep the keyboard there and identify the question
/// instead of switching pages. Returning to Containers must still show the unanswered question.
#[gpui::test]
fn a_closing_save_reports_a_delete_question_after_a_click(cx: &mut TestAppContext) {
    close_with_delete_question(cx, true);
}

/// Only the click during the write differs. Neither path may send a Delete or reload the list.
fn close_with_delete_question(cx: &mut TestAppContext, moved: bool) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("Interrupted launch", None)]), &[]),
    );
    click(cx, LEFTOVER_DELETE);
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: the Delete question is open"
    );
    let save = start_a_closing_checkout_save(&mut helm, cx);
    assert_eq!(
        heading(cx).as_deref(),
        Some("Checkouts"),
        "the premise: the close's Save runs from Checkouts"
    );
    if moved {
        click(cx, "settings-search-field");
    }
    finish_a_closing_checkout_save(&mut helm, cx, save);
    assert!(any_open(cx), "Settings stays open");
    if moved {
        assert_eq!(heading(cx).as_deref(), Some("Checkouts"));
        assert!(crate::test_support::focus_in(cx, "settings-search-field"));
        let line = super::tests::close_outcome(cx);
        assert!(
            line.contains("deletion") && line.contains("Containers"),
            "{line}"
        );
        click(cx, section_button(Section::Containers));
    }
    assert_eq!(heading(cx).as_deref(), Some("Containers"));
    assert_eq!(
        sent(&mut helm),
        [],
        "showing Containers again reads nothing"
    );
    assert!(
        drawn(cx, "prompt-confirm"),
        "the question is still waiting for its answer"
    );
}

/// R-818J3 and R-2805S: an import drops the leftover lists' pages, so one that went ahead while a leftover's Delete
/// question waited would dismiss that question unanswered, though the container it asks about is still there; the
/// import is refused instead, as a closing Save waits for the question (R-56SP9). Specified: with a leftover's Delete
/// question opened on Containers, Import configuration… on Export & import says in the Import card that a
/// Delete is still open and sends nothing; showing Containers again finds the question still waiting for its answer.
#[gpui::test]
fn an_import_is_refused_while_a_leftover_delete_question_is_open(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("Interrupted launch", None)]), &[]),
    );
    click(cx, LEFTOVER_DELETE);
    assert!(
        drawn(cx, "prompt-confirm"),
        "the premise: the Delete question is open"
    );
    click(cx, section_button(Section::Transfer));
    click(cx, super::transfer::IMPORT_ID);
    settle(cx);
    let line = label_of(cx, super::transfer::IMPORT_OUTCOME_ID).expect("the refusal's line");
    assert!(
        line.starts_with(
            "Not imported: a container or sandbox deletion is still waiting for confirmation or running."
        ),
        "{line}"
    );
    assert_eq!(sent(&mut helm), [], "nothing is sent");
    click(cx, section_button(Section::Containers));
    assert!(
        drawn(cx, "prompt-confirm"),
        "the question is still waiting for its answer"
    );
}

/// R-56SP9 holds Settings open over a leftover Delete only when a closing Save finishes. An ordinary close does not
/// wait for leftover cleanup (R-NR1D5), and the close question's Discard is the person's own answer, so neither may
/// start waiting on it.
///
/// Specified: with a leftover's Delete confirmed and out, Close closes Settings at once and sends nothing. Opened again
/// (the first Delete answered meanwhile) with a post-clone command typed on Checkouts and then a leftover's Delete
/// confirmed and out on Containers, Close asks, and its Discard closes Settings too, sending nothing.
#[gpui::test]
fn an_ordinary_close_and_a_discard_do_not_wait_for_a_leftover_delete(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let listed = listed(json!([leftover("Interrupted launch", None)]), &[]);
    show_containers_with(&mut helm, cx, &[], listed.clone());
    let first = confirm_the_leftover_delete(&mut helm, cx);
    click(cx, "settings-close");
    assert!(!any_open(cx), "Close does not wait for the Delete");
    assert_eq!(sent(&mut helm), []);
    // Answered before the next opening, so that only that opening's own commands are out below.
    helm.reply(
        first.id,
        502,
        Some(json!("container cleanup did not finish: fixture refusal")),
    );
    settle(cx);

    open_settings(cx);
    type_a_checkout_draft(&mut helm, cx);
    click(cx, section_button(Section::Containers));
    let second = round(&mut helm, &[]);
    helm.reply(second.leftovers, 200, Some(listed));
    settle(cx);
    confirm_the_leftover_delete(&mut helm, cx);
    ask_to_close_over_a_draft(cx);
    click(cx, "prompt-alternative-0");
    assert!(!any_open(cx), "Discard does not wait for the Delete either");
    assert_eq!(sent(&mut helm), []);
}

/// R-9W3V3: "A leftover that has a host row is removed through the ordinary confirmed whole-host Delete, with its actor
/// hold and provisioning lock"; the container-orphans route refuses them. Specified: a confirmed Delete of a leftover
/// that has host row 12 sends `DELETE /api/hosts/12` with no body.
#[gpui::test]
fn a_leftover_with_a_host_row_is_deleted_through_host_removal(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    show_containers_with(
        &mut helm,
        cx,
        &[],
        listed(json!([leftover("farhelm-sess-recorded", Some(12))]), &[]),
    );
    click(cx, LEFTOVER_DELETE);
    click(cx, "prompt-confirm");
    let deletes = sent(&mut helm);
    assert_eq!(deletes.len(), 1, "{deletes:?}");
    assert_eq!(
        (
            deletes[0].method,
            deletes[0].path.as_str(),
            deletes[0].body.clone()
        ),
        (Method::Delete, "/api/hosts/12", None)
    );
}

// ---- Refresh rounds ------------------------------------------------------------------------------------------------

/// A Refresh pressed while the previous round's checks are still out must not let that round's later answers undo it: a
/// stale refusal would replace the rows. Specified: with the first round's two checks unanswered, Refresh sends a new
/// round; the old checks then answering (one 202, one refused) show nothing and send nothing; the new round's answers
/// leave the rows showing, and send nothing more.
#[gpui::test]
fn a_refresh_drops_the_older_rounds_check_answers(cx: &mut TestAppContext) {
    let ready = |id, name| container_host(id, name, false, Some((100, None)));
    let (mut helm, cx, _gear) =
        open_rail_with_hosts(cx, &[ready(7, "build-box"), ready(8, "gpu-1")]);
    let first = show_containers(&mut helm, cx, &[7, 8]);
    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);

    click(cx, "containers-refresh");
    let next = round(&mut helm, &[7, 8]);
    helm.reply(first.checks[0].id, 202, None);
    helm.reply(
        first.checks[1].id,
        503,
        Some(json!("fixture stale check refusal")),
    );
    settle(cx);
    assert!(
        !painted(cx).contains("fixture stale check refusal"),
        "the old round's refusal is dropped"
    );
    assert_eq!(
        sent(&mut helm),
        [],
        "the old round sends nothing after its checks"
    );

    helm.reply(next.leftovers, 200, Some(listed(json!([]), &[])));
    answer_checks(&mut helm, &next.checks, cx);
    assert!(painted_words(cx).contains("build-box Ready gpu-1 Ready"));
    assert_eq!(sent(&mut helm), [], "nothing more from either round");
}

/// A listing waits on every container host, so a second one asked meanwhile would only add to that wait. Refresh
/// therefore does nothing while a listing is out, and it stays a control that keeps the focus of whoever pressed it by
/// keyboard (R-7P3DR). Specified: with the first listing out, Refresh pressed with Space sends nothing, keeps focus and
/// takes no press; once the listing answers, Refresh sends a new round.
#[gpui::test]
fn refresh_does_nothing_while_a_listing_is_out(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail(cx, &Preferences::default());
    let first = show_containers(&mut helm, cx, &[]);
    press(cx, "containers-refresh");
    assert_eq!(sent(&mut helm), [], "a listing is out already");
    assert_eq!(focused_id(cx).as_deref(), Some("containers-refresh"));
    assert_eq!(pressable(cx, "containers-refresh"), Some(false));

    helm.reply(first.leftovers, 200, Some(listed(json!([]), &[])));
    settle(cx);
    assert!(painted(cx).contains("None found"));
    assert_eq!(focused_id(cx).as_deref(), Some("containers-refresh"));
    keys(cx, "space");
    round(&mut helm, &[]);
}

/// Listings run beside each other and can answer in either order, and only the newest knows what a Delete did. An older
/// one applied after it would bring a deleted container back, with a Delete that can only fail.
///
/// Specified: with a listing out that Refresh asked for, a leftover's Delete is confirmed and done, which asks for a
/// newer listing. The newer one answers that nothing is left, and the older one, still naming the container, then
/// changes nothing. Answered the other way round, the older one shows nothing and leaves the section checking.
#[gpui::test]
fn an_older_container_list_never_replaces_a_newer_one(cx: &mut TestAppContext) {
    let stale = || listed(json!([leftover("Interrupted launch", None)]), &[]);
    for older_first in [false, true] {
        let mut app = cx.new_app();
        let (mut helm, cx, _gear) = open_rail(&mut app, &Preferences::default());
        show_containers_with(&mut helm, cx, &[], stale());
        click(cx, "containers-refresh");
        let older = round(&mut helm, &[]);
        let delete = confirm_the_leftover_delete(&mut helm, cx);
        helm.reply(delete.id, 200, None);
        settle(cx);
        let newer = round(&mut helm, &[]);
        if older_first {
            helm.reply(older.leftovers, 200, Some(stale()));
            settle(cx);
            assert!(!drawn(cx, LEFTOVER_DELETE), "the older listing is dropped");
            assert_eq!(pressable(cx, "containers-refresh"), Some(false));
        }
        helm.reply(newer.leftovers, 200, Some(listed(json!([]), &[])));
        settle(cx);
        assert!(painted(cx).contains("None found"));
        if !older_first {
            helm.reply(older.leftovers, 200, Some(stale()));
            settle(cx);
            assert!(!drawn(cx, LEFTOVER_DELETE), "the older listing is dropped");
            assert!(painted(cx).contains("None found"));
        }
    }
}

/// A done Delete asks for a new listing but not for new checks, so a check still out belongs to the round on screen, and
/// its refusal is the only sign that the host could not be checked. Dropping it with the older listing would leave the
/// host showing its last result as if it were fresh.
///
/// Specified: a Refresh asks for a listing and a check of build-box; a leftover's Delete is confirmed and done, which
/// asks for a listing and no check. The check then refused shows its reason.
#[gpui::test]
fn a_check_refused_after_a_delete_still_shows(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with_hosts(
        cx,
        &[container_host(7, "build-box", false, Some((100, None)))],
    );
    let left = listed(json!([leftover("Interrupted launch", None)]), &[]);
    show_containers_with(&mut helm, cx, &[7], left);
    click(cx, "containers-refresh");
    let refreshed = round(&mut helm, &[7]);
    let delete = confirm_the_leftover_delete(&mut helm, cx);
    helm.reply(delete.id, 200, None);
    settle(cx);
    round(&mut helm, &[]);

    let reason = "fixture check refusal";
    helm.reply(refreshed.checks[0].id, 503, Some(json!(reason)));
    settle(cx);
    assert!(painted(cx).contains(reason));
}

// ---- Hosts that may end sessions at logout -------------------------------------------------------------------------

/// R-8A4M7: Settings says on a host's row when sessions there may end at logout, with a button that prevents it. Without
/// lingering, closing the app can end every agent on the host, and this is where a user who already runs work there
/// learns of it. The words beside the button are the only question asked, so a screen reader has to get them too
/// (R-R6TZG). Specified: with build-box usable and not lingering, and gpu-1 usable with no command pushed, both rows
/// read Ready; only build-box has the warning, the button, the line saying what it covers and the administrator's
/// command; opening the section and Refresh send only the leftovers read and the checks; and one press sends one `POST
/// /api/hosts/7/enable-lingering` carrying the displayed target.
#[gpui::test]
fn a_host_that_may_end_sessions_at_logout_says_so_and_offers_to_prevent_it(
    cx: &mut TestAppContext,
) {
    let ready = container_host(8, "gpu-1", false, Some((100, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[warning_host(7, "build-box"), ready]);
    show_containers_with(&mut helm, cx, &[7, 8], listed(json!([]), &[]));
    let shown = painted_words(cx);
    assert!(shown.contains("build-box Ready"), "{shown}");
    assert!(shown.contains("gpu-1 Ready"), "{shown}");
    let spoken = label_of(cx, "containers-lingering-7-warning").expect("build-box warns");
    assert!(spoken.contains("may end"), "{spoken}");
    let scope = label_of(cx, "containers-lingering-7-scope").expect("the scope is spoken");
    assert!(scope.contains("everything this account runs"), "{scope}");
    let remedy = label_of(cx, "containers-lingering-7-remedy").expect("the command is spoken");
    assert!(
        remedy.contains("sudo loginctl enable-linger dev"),
        "{remedy}"
    );
    assert!(!drawn(cx, "containers-lingering-8-warning"));
    assert!(!drawn(cx, "containers-lingering-8-enable"));

    // `round` checks that these are the only commands sent.
    click(cx, "containers-refresh");
    let again = round(&mut helm, &[7, 8]);
    helm.reply(again.leftovers, 200, Some(listed(json!([]), &[])));
    answer_checks(&mut helm, &again.checks, cx);

    click(cx, "containers-lingering-7-enable");
    let pressed = sent(&mut helm);
    assert_eq!(
        paths(&pressed),
        [(Method::Post, "/api/hosts/7/enable-lingering".to_string())]
    );
    assert_eq!(pressed[0].body, Some(json!({"target":"shown-account"})));
}

/// The replacement account may need the same button at the same spot. A
/// pointer held across that change must authorize neither account. Only a
/// new press, after presentation, may send the replacement's target.
#[gpui::test]
fn a_held_lingering_press_cannot_authorize_a_replacement_account(cx: &mut TestAppContext) {
    const ENABLE: &str = "containers-lingering-7-enable";
    let mut row = warning_host(7, "build-box");
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&row));
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));
    crate::test_support::show_next_frame(cx);
    assert_eq!(pressable(cx, ENABLE), Some(true));
    let at = center(cx, ENABLE);
    cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    row.container_check.as_mut().unwrap().lingering_target = Some("replacement".into());
    push_hosts(&mut helm, &[row], cx);
    crate::test_support::show_next_frame(cx);
    assert_eq!(
        center(cx, ENABLE),
        at,
        "premise: the replacement is under the pointer"
    );
    let at = crate::test_support::nudge_held_pointer(cx, at);
    cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    click(cx, ENABLE);
    let fresh = sent(&mut helm);
    assert_eq!(fresh.len(), 1);
    assert_eq!(fresh[0].body, Some(json!({"target": "replacement"})));
}

/// Both accounts' buttons were on screen. Removing the first host moves
/// the second button under the pointer. It must not accept a press at
/// that spot until its new position has actually been presented.
#[gpui::test]
fn a_lingering_button_that_moved_under_the_pointer_waits_for_presentation(cx: &mut TestAppContext) {
    const FIRST: &str = "containers-lingering-7-enable";
    const SECOND: &str = "containers-lingering-8-enable";
    let mut rows = [warning_host(7, "build-box"), warning_host(8, "gpu-1")];
    rows[1].container_check.as_mut().unwrap().lingering_target = Some("second-account".into());
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &rows);
    show_containers_with(&mut helm, cx, &[7, 8], listed(json!([]), &[]));
    crate::test_support::show_next_frame(cx);
    let at = center(cx, FIRST);
    assert!(!crate::test_support::bounds(cx, SECOND).contains(&at));

    let only = hosts(&rows[1..]);
    helm.push(CollectionChanges {
        collection: only.collection,
        meta: only.meta,
        upsert: only.entries,
        remove: vec![HostView::key(7)],
    });
    settle(cx);
    assert!(!drawn(cx, FIRST));
    assert!(crate::test_support::bounds(cx, SECOND).contains(&at));
    // The ordinary click helper would present the new layout first.
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    assert_eq!(sent(&mut helm), []);
    crate::test_support::show_next_frame(cx);
    cx.simulate_click(at, gpui::Modifiers::none());
    settle(cx);
    let pressed = sent(&mut helm);
    assert_eq!(pressed.len(), 1);
    assert_eq!(pressed[0].path, "/api/hosts/8/enable-lingering");
    assert_eq!(pressed[0].body, Some(json!({"target": "second-account"})));
}

/// The next Enter must refresh, even with another host's setting and a leftover's Delete nearby.
/// A check refusal replaces every row without a push. Both ways a button goes away must also work
/// under a dialog or an inline question that would give it focus back (R-DNXMR).
#[gpui::test]
fn a_lingering_button_that_goes_returns_focus_to_refresh(cx: &mut TestAppContext) {
    const ENABLE: &str = "containers-lingering-7-enable";
    const OTHER: &str = "containers-lingering-8-enable";
    for in_front in [InFront::Nothing, InFront::Dialog, InFront::AnothersQuestion] {
        for refused in [false, true] {
            let mut app = cx.new_app();
            let other = warning_host(8, "gpu-1");
            let (mut helm, cx, _gear) =
                open_rail_with_hosts(&mut app, &[warning_host(7, "build-box"), other.clone()]);
            let first = show_containers(&mut helm, cx, &[7, 8]);
            helm.reply(
                first.leftovers,
                200,
                Some(listed(json!([leftover("Interrupted", None)]), &[])),
            );
            helm.reply(first.checks[0].id, 202, None);
            settle(cx);
            assert!(drawn(cx, LEFTOVER_DELETE) && drawn(cx, OTHER));
            reach(cx, ENABLE);
            in_front.open(cx, LEFTOVER_DELETE);
            if refused {
                helm.reply(
                    first.checks[1].id,
                    503,
                    Some(json!("fixture check refusal")),
                );
                settle(cx);
                assert!(drawn(cx, "containers-hosts-error"));
            } else {
                answer_checks(&mut helm, &first.checks[1..], cx);
                push_hosts(
                    &mut helm,
                    &[
                        container_host(7, "build-box", false, Some((200, None))),
                        other,
                    ],
                    cx,
                );
                assert!(drawn(cx, OTHER));
            }
            assert!(!drawn(cx, ENABLE));
            in_front.close(cx);
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("containers-refresh"),
                "{in_front:?}, refused={refused}"
            );
            assert_eq!(sent(&mut helm), []);
            keys(cx, "enter");
            round(&mut helm, &[7, 8]);
        }
    }
}

/// Leave the warning on Containers and the sandbox read outstanding on Tensorlake, so either
/// page can receive an answer while hidden. Both share the Settings dialog's return preference.
fn show_both_lists(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> u64 {
    show_containers_with(
        helm,
        cx,
        &[7],
        listed(json!([leftover("Interrupted", None)]), &[]),
    );
    assert!(drawn(cx, "containers-lingering-7-enable"));
    super::tests::click_section(cx, Section::Tensorlake);
    let reads = sent(helm);
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].path, "/api/tensorlake");
    helm.reply(
        reads[0].id,
        200,
        Some(super::tensorlake_tests::account(true, false)),
    );
    settle(cx);
    assert_eq!(pressable(cx, "tensorlake-sandboxes-refresh"), Some(false));
    sandbox_read(helm)
}

/// Hold the one read that can change which sandbox has a Delete.
fn sandbox_read(helm: &mut FakeHelm) -> u64 {
    let reads = sent(helm);
    assert_eq!(reads.len(), 1, "{reads:?}");
    assert_eq!(reads[0].path, "/api/tensorlake/orphans");
    reads[0].id
}

/// A hidden Tensorlake page can still finish a read. Its Refresh mustn't displace the one
/// Containers named when the focused warning went away, leaving a nearby Delete to take Enter.
#[gpui::test]
fn a_hidden_sandbox_read_cannot_replace_containers_refresh(cx: &mut TestAppContext) {
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[warning_host(7, "build-box")]);
    let read = show_both_lists(&mut helm, cx);
    super::tests::click_section(cx, Section::Containers);
    assert!(!drawn(cx, "tensorlake-sandboxes-refresh"));
    assert!(drawn(cx, LEFTOVER_DELETE));
    let enable = "containers-lingering-7-enable";
    reach(cx, enable);
    InFront::Dialog.open(cx, LEFTOVER_DELETE);
    push_hosts(
        &mut helm,
        &[container_host(7, "build-box", false, Some((200, None)))],
        cx,
    );
    assert!(!drawn(cx, enable));
    assert!(drawn(cx, "containers-refresh"));
    helm.reply(
        read,
        200,
        Some(super::tensorlake_sandbox_tests::leftover_list(&[], &[])),
    );
    settle(cx);
    InFront::Dialog.close(cx);
    assert_eq!(focused_id(cx).as_deref(), Some("containers-refresh"));
    // The hidden page did finish the read. Dropping the reply would mask the conflict.
    super::tests::click_section(cx, Section::Tensorlake);
    assert_eq!(pressable(cx, "tensorlake-sandboxes-refresh"), Some(true));
}

/// Once Tensorlake names Refresh for a lost Delete, a host push that clears a hidden Containers
/// warning must leave that preference alone. Another sandbox's Delete is still in reach.
#[gpui::test]
fn a_hidden_warning_cannot_replace_another_pages_refresh(cx: &mut TestAppContext) {
    use super::tensorlake_sandbox_tests::leftover_list;
    let warning = warning_host(7, "build-box");
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, std::slice::from_ref(&warning));
    let read = show_both_lists(&mut helm, cx);
    assert!(!drawn(cx, "containers-refresh"));
    let sandbox = |id: &str| {
        json!({
            "id": id, "name": id, "created_at": null, "state": "running", "from_another_helm": false
        })
    };
    helm.reply(
        read,
        200,
        Some(leftover_list(&[sandbox("sb-1"), sandbox("sb-2")], &[])),
    );
    settle(cx);
    reach(cx, "tensorlake-sandbox-sb-1-delete");
    InFront::Dialog.open(cx, "tensorlake-sandbox-sb-2-delete");

    // Adding a sandbox host prompts a fresh read without a click that would move focus.
    let added = host(20, "tensorlake", connected());
    push_hosts(&mut helm, &[warning, added.clone()], cx);
    let read = sandbox_read(&mut helm);
    helm.reply(read, 200, Some(leftover_list(&[sandbox("sb-2")], &[])));
    settle(cx);
    assert!(!drawn(cx, "tensorlake-sandbox-sb-1-delete"));
    assert!(drawn(cx, "tensorlake-sandbox-sb-2-delete"));
    push_hosts(
        &mut helm,
        &[
            container_host(7, "build-box", false, Some((200, None))),
            added,
        ],
        cx,
    );
    InFront::Dialog.close(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("tensorlake-sandboxes-refresh")
    );
}

/// The two settings are independent. Updating a different row must leave the focused button alone,
/// both when its warning stays and when the person has tabbed away from a warning that goes.
#[gpui::test]
fn lingering_updates_leave_a_surviving_button_focused(cx: &mut TestAppContext) {
    let mut rows = [warning_host(7, "build-box"), warning_host(8, "gpu-1")];
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &rows);
    show_containers_with(&mut helm, cx, &[7, 8], listed(json!([]), &[]));
    reach(cx, "containers-lingering-7-enable");
    rows[1] = warning_host(8, "renamed");
    push_hosts(&mut helm, &rows, cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("containers-lingering-7-enable")
    );
    reach(cx, "containers-lingering-8-enable");
    rows[0] = container_host(7, "build-box", false, Some((200, None)));
    push_hosts(&mut helm, &rows, cx);
    assert!(!drawn(cx, "containers-lingering-7-enable"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("containers-lingering-8-enable")
    );
}

/// The button's whole life from the keyboard. A disabled button would drop focus while it works, a second press must
/// not send a second request, and a refusal by loginctl explains a warning that is still there. A host that warns
/// again later, perhaps at another address, has not refused anything. Specified: Space on the button sends
/// the request and leaves it focused, taking no press, while Space again sends nothing; a refusal shows its reason
/// under the warning and the button takes presses again; the next press takes the reason away; answered 204, the
/// warning stays until the push without the command takes it, its button and its command away, with focus on
/// Refresh (R-DNXMR). Refused once more and then pushed without the command and with it again, the
/// warning is back without the reason.
#[gpui::test]
fn the_lingering_button_is_busy_then_shows_a_refusal_or_goes(cx: &mut TestAppContext) {
    const ENABLE: &str = "containers-lingering-7-enable";
    const REFUSED: &str = "containers-lingering-7-refused";
    let settled = || container_host(7, "build-box", false, Some((200, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[warning_host(7, "build-box")]);
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));

    reach(cx, ENABLE);
    keys(cx, "space");
    let first = sent(&mut helm);
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(pressable(cx, ENABLE), Some(false), "busy while it is out");
    assert_eq!(focused_id(cx).as_deref(), Some(ENABLE), "and still focused");
    keys(cx, "space");
    assert_eq!(sent(&mut helm), [], "a second press sends nothing");

    helm.reply(first[0].id, 500, Some(json!("Lingering was refused.")));
    settle(cx);
    let refused = label_of(cx, REFUSED).expect("the refusal shows");
    assert!(refused.contains("Lingering was refused."), "{refused}");
    assert!(drawn(cx, "containers-lingering-7-remedy"));
    assert_eq!(pressable(cx, ENABLE), Some(true));

    keys(cx, "space");
    let second = sent(&mut helm);
    assert_eq!(second.len(), 1, "{second:?}");
    assert!(
        !drawn(cx, REFUSED),
        "a new try starts without the old reason"
    );
    helm.reply(second[0].id, 204, None);
    settle(cx);
    assert!(
        drawn(cx, "containers-lingering-7-warning"),
        "only the host's next check takes the warning away"
    );
    push_hosts(&mut helm, &[settled()], cx);
    for part in ["warning", "enable", "scope", "remedy", "refused"] {
        assert!(
            !drawn(cx, &format!("containers-lingering-7-{part}")),
            "{part}"
        );
    }
    assert_eq!(focused_id(cx).as_deref(), Some("containers-refresh"));

    push_hosts(&mut helm, &[warning_host(7, "build-box")], cx);
    click(cx, ENABLE);
    let third = sent(&mut helm);
    helm.reply(third[0].id, 500, Some(json!("Lingering was refused.")));
    settle(cx);
    assert!(drawn(cx, REFUSED), "premise: the third try was refused");
    push_hosts(&mut helm, &[settled()], cx);
    push_hosts(&mut helm, &[warning_host(7, "build-box")], cx);
    assert!(drawn(cx, "containers-lingering-7-warning"));
    assert!(!drawn(cx, REFUSED), "the old refusal went with its warning");
}

/// A refusal that arrives after its warning went explains nothing. An administrator can turn lingering on while the
/// user's own request is still out, and the refusal would then wait unseen for the host's next warning. Specified: with
/// a request out, a push takes the warning away; the request is then refused; and a push that warns again shows the
/// warning without the refusal.
#[gpui::test]
fn a_refusal_that_arrives_after_the_warning_went_is_forgotten(cx: &mut TestAppContext) {
    let settled = container_host(7, "build-box", false, Some((200, None)));
    let (mut helm, cx, _gear) = open_rail_with_hosts(cx, &[warning_host(7, "build-box")]);
    show_containers_with(&mut helm, cx, &[7], listed(json!([]), &[]));
    click(cx, "containers-lingering-7-enable");
    let pressed = sent(&mut helm);
    assert_eq!(pressed.len(), 1, "premise: the request is out: {pressed:?}");

    push_hosts(&mut helm, &[settled], cx);
    assert!(!drawn(cx, "containers-lingering-7-warning"), "premise");
    helm.reply(pressed[0].id, 500, Some(json!("Lingering was refused.")));
    settle(cx);

    push_hosts(&mut helm, &[warning_host(7, "build-box")], cx);
    assert!(drawn(cx, "containers-lingering-7-warning"));
    assert!(!drawn(cx, "containers-lingering-7-refused"));
}
