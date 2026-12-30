//! Tests of the Trash dialog over the helm client's fake: opening and its measured reads, focus and Tab order, what
//! each host's card shows, an entry's Delete and Retry questions and their answers, the settle pause after rows move,
//! the refusals the dialog keeps (and when it lets them go), and the face an archive time is drawn in.
//!
//! The archive time's font face and the wrapping of checkout names and refusal text depend on glyph widths.
//! Those tests use the real text system with the bundled fonts.
//!
//! The dialog opens from the button's own press, as the user opens it, and the tests read what it drew from GPUI's
//! driver record of the frame by element id (`trash-entry-delete-<host>-<id>`, `trash-host-totals-<host>`,
//! `trash-notice-<host>-<n>-message` and so on). The fixtures are the button tests'.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use farhelm_helm_client::fake::{FakeCommand, FakeHelm};
use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::{Collection, CollectionChanges, HostView};
use farhelm_proto::{CheckoutTrashIssue, CheckoutTrashListing};
use gpui::{
    AppContext as _, DriverNode, DriverText, HeadlessAppContext, Pixels, TestAppContext, TextStyle,
    VisualTestContext, WindowTextSystem, px, size,
};
use gpui_component::Root;
use serde_json::{Value, json};

use super::{SETTLE, SMALL, layout};
use crate::focus::{self, Mark};
use crate::host_text::HostText;
use crate::host_text::tests::painted_words;
use crate::local_time;
use crate::operations::{Command, OpKey, Work};
use crate::session;
use crate::test_support::{self, focused_id, frame, meta};
use crate::trash::listing::{self as rules, HostSnapshot, Notice, Snapshot};
use crate::trash::tests::{
    Harness, answer, answer_reads, checkout, down, epoch, listing, local, open_button, push_hosts,
    push_registry_failure, reads, remote, snapshot, take,
};
use crate::trash::{BUTTON_ID, Refused};
use crate::{assets, bootstrap};

/// The node drawn under `id`, if any.
fn node<'a>(nodes: &'a [DriverNode], id: &str) -> Option<&'a DriverNode> {
    nodes
        .iter()
        .find(|node| node.element_id.as_deref() == Some(id))
}

/// What a screen reader gets for what was drawn under `id` ([`crate::test_support::spoken`]); fails if that is nothing.
fn label(nodes: &[DriverNode], id: &str) -> String {
    match node(nodes, id).and_then(crate::test_support::spoken) {
        Some(label) => label.to_owned(),
        None => panic!("{id} was not drawn with text a screen reader reads"),
    }
}

/// Whether the control under `id` was drawn and can be pressed: an unavailable button tracks no focus.
fn enabled(nodes: &[DriverNode], id: &str) -> bool {
    match node(nodes, id) {
        Some(node) => node.flags.focusable,
        None => panic!("{id} was not drawn"),
    }
}

/// Whether the control under `id` was drawn and acts when pressed. Unlike [`enabled`], this tells a busy button, which
/// stays focusable but does nothing, from an available one: the asking buttons are drawn busy while unavailable.
fn pressable(nodes: &[DriverNode], id: &str) -> bool {
    match node(nodes, id) {
        Some(node) => node.flags.click,
        None => panic!("{id} was not drawn"),
    }
}

/// Whether some element painted exactly `text`.
fn painted(nodes: &[DriverNode], text: &str) -> bool {
    nodes
        .iter()
        .any(|node| node.texts.iter().any(|line| line.text.as_ref() == text))
}

/// The local host's two checkouts (`a` measured, `b` not) and `build-box`'s one, measured.
fn archives(host: i64) -> Value {
    match host {
        1 => listing(&[checkout("a", Some(4096)), checkout("b", None)], false),
        _ => listing(&[checkout("c", Some(48_234_496))], false),
    }
}

/// The three fixture hosts with their archives read, and the dialog opened from the button with its measured reads
/// answered and the settle pause over: where most tests start.
fn opened(
    cx: &mut TestAppContext,
) -> (
    FakeHelm,
    gpui::Entity<crate::trash::TrashButton>,
    &mut VisualTestContext,
) {
    let (mut helm, button, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, archives);
    test_support::advance(cx, SETTLE);
    (helm, button, cx)
}

/// The one command sent since the last were taken, which must be a trash delete: its id and body.
fn one_delete(helm: &mut FakeHelm) -> (u64, Value) {
    test_support::one_command(helm, Method::Post, "/api/checkout-trash/delete")
}

/// Push the hosts collection without host `gone`, keeping `kept`, as a readable registry that dropped it.
pub(crate) fn drop_host(helm: &mut FakeHelm, kept: &[HostView], gone: i64) {
    let keys: Vec<String> = kept.iter().map(|host| HostView::key(host.id)).collect();
    let order: Vec<&str> = keys.iter().map(String::as_str).collect();
    helm.push(CollectionChanges {
        collection: Collection::Hosts,
        meta: meta(&order),
        upsert: Vec::new(),
        remove: vec![HostView::key(gone)],
    });
}

/// Why this matters: R-921RW and R-D9SQ8 have the dialog measure sizes when it opens, start on footer Close and Tab
/// through header close, the archive list, then the footer, and an entry's Delete is unavailable while its host's
/// listing is not settled. Specified: pressing the button opens the dialog with focus on Close and one sized read per
/// connected host (none for the unreachable one); while those reads are out every entry's Delete is unavailable, past
/// the settle pause too, and once answered (and the rows have settled) they are available; Tab from Close goes to the
/// footer's Delete all, then round to the header's close, the first host's "Delete all on", and its first entry's
/// Delete.
#[gpui::test]
fn opening_measures_each_reachable_host_and_starts_on_footer_close(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    let measured = take(&mut helm);
    assert_eq!(
        reads(&measured)
            .iter()
            .map(|read| (read.1, read.2))
            .collect::<Vec<_>>(),
        [(1, true), (2, true)]
    );
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
    // Past the settle pause, so only the reads still out hold the Deletes.
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(
        !enabled(&nodes, "trash-entry-delete-1-a"),
        "unavailable while measuring"
    );
    assert_eq!(
        label(&nodes, "trash-host-totals-1"),
        "2 checkouts · Measuring…"
    );

    answer(
        &mut helm,
        &measured,
        |host| (200, archives(host)),
        |_| (500, Value::Null),
    );
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(enabled(&nodes, "trash-entry-delete-1-a"));
    assert!(enabled(&nodes, "trash-entry-delete-2-c"));
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));
    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-close")
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-host-delete-1"));
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-entry-delete-1-a"));
}

/// A remote alias can match the usual local label. The cards and the permanent deletion
/// question must still tell the user which machine will lose the checkout.
#[gpui::test]
fn a_remote_alias_matching_the_local_label_keeps_delete_targets_distinct(cx: &mut TestAppContext) {
    let (mut helm, _button, cx) = opened(cx);
    let alias = "Local (this machine)";
    let renamed = crate::hosts::tests::aliased(remote(), alias, "dev@build-box.invalid");
    push_hosts(&mut helm, &[local(), renamed, down()]);
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "trash-host-name-2"), alias);
    assert_eq!(label(&nodes, "trash-host-name-1"), "this machine");
    assert_eq!(
        label(&nodes, "trash-host-delete-1"),
        "Delete all on this machine"
    );
    test_support::click(cx, "trash-entry-delete-1-a");
    assert_eq!(
        label(&frame(cx), "trash-confirm-entry"),
        "Permanently delete a-20261113T174055Z on this machine?"
    );
}

/// Why this matters: the dialog is where the user decides what to copy out before cleanup, so each archive must name
/// its repository, archive time, size and folder, mixed measurements must say they are partial, and an unreachable
/// host must stay visible without offering anything (R-QVWQ1, R-DNR1S). Specified: the local host's card names it as
/// the registry does, counts two checkouts with a partial size, and shows checkout `a`'s name, repository, archive time
/// (to the minute in the viewer's local time, the app's zone pinned eight hours west of UTC here) and the folder it is
/// in; the header's total covers the reachable hosts and says partial; `gpu-1`'s card says it is not reachable and has
/// no Delete, its "Delete all on" unavailable; the local host's is named for it.
#[gpui::test]
fn each_host_card_shows_its_archives_and_an_unreachable_host_offers_nothing(
    cx: &mut TestAppContext,
) {
    let (_helm, _, cx) = opened(cx);
    cx.update(|_, cx| local_time::pin(-8 * 3_600, cx));
    test_support::redraw(cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "trash-host-name-1"), "Local (this machine)");
    assert_eq!(
        label(&nodes, "trash-host-totals-1"),
        "2 checkouts · 4.0 KiB measured · partial"
    );
    assert_eq!(
        label(&nodes, "trash-host-totals-2"),
        "1 checkout · 46.0 MiB"
    );
    assert_eq!(label(&nodes, "trash-entry-name-1-a"), "a-20261113T174055Z");
    assert_eq!(label(&nodes, "trash-entry-size-1-a"), "4.0 KiB");
    assert_eq!(label(&nodes, "trash-entry-size-1-b"), "Size unknown");
    assert_eq!(label(&nodes, "trash-entry-repository-1-a"), "acme/web");
    assert_eq!(
        label(&nodes, "trash-entry-archived-1-a"),
        "Trashed 2026-11-13 09:40"
    );
    assert_eq!(
        label(&nodes, "trash-folder-1-0"),
        "On disk: /work/.farhelm-trash"
    );
    assert!(painted(
        &nodes,
        "3 checkouts · 46.0 MiB measured · partial on reachable hosts"
    ));
    assert_eq!(
        label(&nodes, "trash-unreachable-3"),
        "This host isn't reachable, so its trashed checkouts can't be checked or deleted."
    );
    assert!(
        !nodes.iter().any(|node| node
            .element_id
            .as_deref()
            .is_some_and(|id| id.starts_with("trash-entry-delete-3-"))),
        "no Delete for an unreachable host"
    );
    assert!(!pressable(&nodes, "trash-host-delete-3"));
    assert_eq!(
        label(&nodes, "trash-host-delete-1"),
        "Delete all on Local (this machine)"
    );
    assert!(node(&nodes, "trash-empty").is_none());
}

/// Why this matters: an empty trash must say so rather than show nothing. Specified: with every reachable host's
/// listing empty, the dialog says "The trash is empty on reachable hosts." and draws no card for them.
#[gpui::test]
fn an_empty_trash_says_so(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(cx, vec![crate::hosts::tests::hosts(&[local()])]);
    answer_reads(&mut helm, |_| listing(&[], false));
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, |_| listing(&[], false));
    test_support::settle(cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-empty"),
        "The trash is empty on reachable hosts."
    );
    assert!(node(&nodes, "trash-host-1").is_none());
}

/// Start one deletion through the row's question. Tests of the reply need the request in flight, which takes a
/// separate press now that a row's action starts on Cancel.
fn delete_entry(cx: &mut VisualTestContext, entry: &'static str) {
    test_support::click(cx, entry);
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    test_support::click(cx, "prompt-confirm");
}

/// Permanent deletion needs consent for the named checkout. Delete names `a` and its host, warns of lost work and
/// starts on Cancel. Confirming sends one delete naming `a` on its host's connection and keeps the dialog open.
/// Trash allows one delete at a time without blocking the host's other actions (R-1BFZ9). Even past the settle
/// pause, every entry's Delete is unavailable, both Close controls work and only the host's trash key is busy.
///
/// Acceptance alone doesn't mean the folder is gone (R-548ED). The helm pushes the advanced trash epoch before
/// replying. That push reads the host once, the reply reads nothing more, and `a`'s row reads "Removing…" until
/// a listing without it removes the row and updates the count. Focus returns to `a`'s button (the default click
/// rule) until the row goes, then moves to a control outside the rows.
#[gpui::test]
fn an_entrys_delete_asks_and_keeps_its_row_until_a_listing_confirms_it_gone(
    cx: &mut TestAppContext,
) {
    let (mut helm, button, cx) = opened(cx);
    test_support::click(cx, "trash-entry-delete-1-a");
    assert!(take(&mut helm).is_empty(), "nothing until confirmation");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-confirm-entry"),
        "Permanently delete a-20261113T174055Z on Local (this machine)?"
    );
    assert_eq!(
        label(&nodes, "trash-confirm-warning"),
        "Uncommitted or unpushed work in this checkout will be permanently lost."
    );
    test_support::click(cx, "prompt-confirm");
    assert!(!test_support::drawn(cx, "prompt-confirm"));
    let (id, body) = one_delete(&mut helm);
    assert_eq!(
        body,
        json!({ "host": 1, "expected_incarnation": 1, "ids": ["a"] })
    );
    assert!(test_support::any_open(cx), "the dialog stays open");
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    for control in ["trash-entry-delete-1-b", "trash-entry-delete-2-c"] {
        assert!(!enabled(&nodes, control), "{control} waits for the delete");
    }
    assert!(!pressable(&nodes, "trash-entry-delete-1-a"));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-entry-delete-1-a"),
        "the pressed button gets focus back"
    );
    assert!(enabled(&nodes, "trash-close") && enabled(&nodes, "checkout-trash-dialog-close"));
    let (trash_key, host_key) = cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        let operations = operations.read(cx);
        (
            operations.in_flight(&OpKey::trash("1")),
            operations.in_flight(&OpKey::host("1")),
        )
    });
    assert_eq!((trash_key, host_key), (Some(Work::TrashDelete), None));
    assert!(snapshot(&button, cx).emptying());

    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    let reread = take(&mut helm);
    assert_eq!(
        reads(&reread)
            .iter()
            .map(|read| (read.1, read.2))
            .collect::<Vec<_>>(),
        [(1, true)],
        "the pushed epoch reads the host"
    );
    helm.reply(id, 200, Some(json!({ "removed": ["a"], "issues": [] })));
    test_support::settle(cx);
    assert!(take(&mut helm).is_empty(), "the reply reads nothing more");
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-entry-delete-1-a"),
        "Removing a-20261113T174055Z"
    );
    assert!(!pressable(&nodes, "trash-entry-delete-1-a"));
    assert!(node(&nodes, "trash-entry-removing-1-a").is_some());
    assert_eq!(focused_id(cx).as_deref(), Some("trash-entry-delete-1-a"));

    answer(
        &mut helm,
        &reread,
        |_| (200, listing(&[checkout("b", None)], true)),
        |_| (500, Value::Null),
    );
    test_support::settle(cx);
    let moved = focused_id(cx);
    assert!(
        moved
            .as_deref()
            .is_some_and(|id| !id.starts_with("trash-entry-delete-")),
        "focus moved to a control outside the rows: {moved:?}"
    );
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(
        node(&nodes, "trash-entry-delete-1-a").is_none(),
        "the listing confirmed it gone"
    );
    assert!(enabled(&nodes, "trash-entry-delete-1-b"));
    assert_eq!(snapshot(&button, cx).count(), (2, false));
}

/// A second Enter on a row must keep the checkout, including when the user already authorized a failed attempt.
/// Escape likewise closes only the question. Either way the keyboard stays in Trash on the original row.
#[gpui::test]
fn an_entrys_delete_and_retry_cancel_on_enter_or_escape(cx: &mut TestAppContext) {
    let entry = "trash-entry-delete-1-a";
    for listings in [archives as fn(i64) -> Value, one_stuck] {
        let (mut helm, cx) = opened_on(cx, listings, entry);
        for key in ["enter", "escape"] {
            assert_eq!(focused_id(cx).as_deref(), Some(entry));
            assert!(pressable(&frame(cx), entry));
            test_support::keys(cx, "enter");
            assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
            test_support::keys(cx, key);
            assert!(!test_support::drawn(cx, "prompt-confirm"));
            assert_eq!(focused_id(cx).as_deref(), Some(entry));
            test_support::advance(cx, SETTLE);
            assert!(take(&mut helm).is_empty(), "{key} sends nothing");
        }
    }
}

/// Revealing just Cancel can leave the name and warning above the view if the question
/// opens at the top of a long host card. Both ways to ask must reveal the words as well.
#[gpui::test]
fn a_scrolled_rows_question_shows_what_will_be_lost(cx: &mut TestAppContext) {
    let entry = "trash-entry-delete-1-8";
    for keyboard in [false, true] {
        let (mut helm, cx) = opened_on(
            cx,
            |_| {
                let rows = (0..9)
                    .map(|n| checkout(&n.to_string(), None))
                    .collect::<Vec<_>>();
                listing(&rows, false)
            },
            "trash-close",
        );
        cx.simulate_resize(size(px(800.), px(560.)));
        test_support::settle(cx);
        tab_to(cx, entry);
        let nodes = frame(cx);
        assert!(
            node(&nodes, "trash-entry-delete-1-0")
                .unwrap()
                .visible_bounds
                .is_empty()
        );
        if keyboard {
            test_support::keys(cx, "enter");
        } else {
            test_support::click(cx, entry);
        }
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
        let nodes = frame(cx);
        for id in [
            "trash-confirm-entry",
            "trash-confirm-warning",
            "prompt-cancel",
        ] {
            let drawn = node(&nodes, id).unwrap();
            assert!(!drawn.bounds.is_empty());
            assert_eq!(drawn.visible_bounds, drawn.bounds, "{id} must be visible");
        }
        assert!(take(&mut helm).is_empty());
    }
}

/// A routine recheck of another removal must not interrupt consent. A completed
/// recheck that marks this checkout as removing must prevent a second attempt.
#[gpui::test]
fn a_rows_answer_uses_the_latest_completed_listing(cx: &mut TestAppContext) {
    for removing in [false, true] {
        let (mut helm, cx) = opened_on(cx, one_going, "trash-entry-delete-1-a");
        test_support::keys(cx, "enter");
        let out = recheck_out(&mut helm, cx);
        if removing {
            answer(
                &mut helm,
                &out,
                |_| (200, listing(&[being_removed("a", None)], true)),
                |command| panic!("unexpected command {command:?}"),
            );
            test_support::settle(cx);
            confirm_refused(&mut helm, cx, Refused::Entry);
        } else {
            test_support::click(cx, "prompt-confirm");
            let (_, body) = one_delete(&mut helm);
            assert_eq!(body["ids"], json!(["a"]));
        }
    }
}

/// A listing can change while the user reads the warning. Even a new checkout with the old name and position
/// cannot inherit consent. Confirming still sends the original ID if present. Otherwise the question goes away.
#[gpui::test]
fn an_entrys_question_follows_only_its_checkout(cx: &mut TestAppContext) {
    for keep_original in [true, false] {
        let (mut helm, _, cx) = opened(cx);
        test_support::click(cx, "trash-entry-delete-2-c");
        let asked = "Permanently delete c-20261113T174055Z on build-box?";
        assert_eq!(label(&frame(cx), "trash-confirm-entry"), asked);
        assert!(take(&mut helm).is_empty());
        push_hosts(&mut helm, &[local(), epoch(remote(), 1), down()]);
        test_support::settle(cx);
        let mut replacement = checkout("c", None);
        replacement["id"] = json!("new");
        let mut entries = vec![replacement];
        if keep_original {
            let mut original = checkout("renamed", None);
            original["id"] = json!("c");
            entries.push(original);
        }
        answer_reads(&mut helm, |_| listing(&entries, false));
        test_support::settle(cx);
        let nodes = frame(cx);
        assert!(node(&nodes, "trash-entry-delete-2-new").is_some());
        assert_eq!(
            node(&nodes, "trash-entry-delete-2-c").is_some(),
            keep_original
        );
        if keep_original {
            assert_eq!(label(&nodes, "trash-confirm-entry"), asked);
            test_support::click(cx, "prompt-confirm");
            let (_, body) = one_delete(&mut helm);
            assert_eq!(
                body,
                json!({ "host": 2, "expected_incarnation": 1, "ids": ["c"] })
            );
        } else {
            assert!(!test_support::drawn(cx, "prompt-confirm"));
            test_support::advance(cx, SETTLE);
            assert!(pressable(&frame(cx), "trash-entry-delete-2-new"));
            assert!(take(&mut helm).is_empty());
        }
    }
}

/// The same checkout ID on a fresh connection is outside the user's consent. The original question must refuse
/// the press visibly even after a successful read on the new connection.
#[gpui::test]
fn an_entrys_confirmation_refuses_a_new_connection(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-entry-delete-2-c");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    let mut reconnected = remote();
    reconnected.incarnation = 2;
    push_hosts(&mut helm, &[local(), reconnected, down()]);
    test_support::settle(cx);
    let reread = take(&mut helm);
    assert_eq!(reread.len(), 1);
    let request = reread[0].body.as_ref().unwrap();
    assert_eq!(request["host"], json!(2));
    assert_eq!(request["expected_incarnation"], json!(2));
    answer(
        &mut helm,
        &reread,
        |host| (200, archives(host)),
        |command| panic!("unexpected command {command:?}"),
    );
    test_support::settle(cx);
    assert!(node(&frame(cx), "trash-confirm-entry").is_some());
    confirm_refused(&mut helm, cx, Refused::Connection);
}

/// A refresh triggered by the delete's epoch can report that cleanup has already finished before the delete replies.
/// That reply must leave the fresh listing and the host's idle removal state intact.
#[gpui::test]
fn a_late_delete_reply_keeps_the_newer_trash_listing(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    assert!(
        enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the checkout can be deleted"
    );
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, body) = one_delete(&mut helm);
    assert_eq!(body["ids"], json!(["a"]));
    assert!(snapshot(&button, cx).emptying(), "the delete is held");

    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    let reread = take(&mut helm);
    assert_eq!(
        reads(&reread)
            .iter()
            .map(|read| (read.1, read.2))
            .collect::<Vec<_>>(),
        [(1, true)]
    );
    answer(
        &mut helm,
        &reread,
        |_| (200, listing(&[checkout("b", None)], false)),
        |command| panic!("unexpected command {command:?}"),
    );
    test_support::advance(cx, SETTLE);
    assert!(
        node(&frame(cx), "trash-entry-delete-1-a").is_none(),
        "the newer read confirmed the checkout gone"
    );
    assert!(
        snapshot(&button, cx).emptying(),
        "the delete reply is still pending"
    );

    helm.reply(id, 200, Some(json!({ "removed": ["a"], "issues": [] })));
    test_support::settle(cx);
    assert!(node(&frame(cx), "trash-entry-delete-1-a").is_none());
    assert!(
        !snapshot(&button, cx).emptying(),
        "the old reply cannot put the can back into removal"
    );
    // Ending the pending Delete starts the dialog's click guard again.
    test_support::advance(cx, SETTLE);
    assert!(enabled(&frame(cx), "trash-entry-delete-1-b"));
    assert!(
        take(&mut helm).is_empty(),
        "the newer listing already covers the delete"
    );
}

/// Why this matters: R-RDTK2: "Close, header close and Escape stay available during a trash delete request", and a
/// delete the helm took is work of the window's operation store, not of the dialog, so closing must not cancel it (the
/// old "one trash entry deletes immediately and preserves neighbours", which dismissed the dialog with its request
/// held). Specified: Escape closes the dialog while `a`'s delete is out, the can stays over while it runs, and its
/// answer still reads the host again, without sizes now that the dialog is closed, and rights the can once that read
/// says no removal is active.
#[gpui::test]
fn closing_the_dialog_leaves_a_running_delete_to_finish(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    test_support::keys(cx, "escape");
    assert!(
        !test_support::any_open(cx),
        "Escape closed the dialog during the delete"
    );
    assert!(snapshot(&button, cx).emptying(), "the delete still runs");
    helm.reply(id, 200, Some(json!({ "removed": ["a"], "issues": [] })));
    test_support::settle(cx);
    let reread = take(&mut helm);
    assert_eq!(
        reads(&reread)
            .iter()
            .map(|read| (read.1, read.2))
            .collect::<Vec<_>>(),
        [(1, false)],
        "the host is read again, without sizes"
    );
    answer(
        &mut helm,
        &reread,
        |_| (200, listing(&[checkout("b", None)], false)),
        |_| (500, Value::Null),
    );
    test_support::settle(cx);
    assert!(!snapshot(&button, cx).emptying());
    assert_eq!(snapshot(&button, cx).count(), (2, false));
}

/// Why this matters: a delete that answers 504 can still hold the host's trash gate, and a read on that host can spend
/// the same 20-second bound waiting for the gate (the other-dialogs area's coordinator's decision of 2026-11-15). The
/// read that comes in the end is then the only thing that can end the delete's warning (R-77RVK), since nothing can
/// delete an unlisted checkout again. Specified: a delete of `a` answered 504 keeps its notice but sends no read, also
/// once its settle pause and a recheck's interval have passed; when the helm pushes the host's moved trash epoch, as it
/// does once the late cleanup lands, the host is read once; that read failing keeps the notice and the button's
/// sentence; the next one, without `a`, drops both. The same goes for `b` with Trash closed before the read.
#[gpui::test]
fn a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    helm.reply(
        id,
        504,
        Some(json!(
            "the host did not answer in time; its cleanup goes on"
        )),
    );
    test_support::advance(cx, crate::trash::RECHECK * 2);
    assert!(
        take(&mut helm).is_empty(),
        "no read after a timed-out delete"
    );
    assert!(
        snapshot(&button, cx).has_refusals(),
        "the premise: its notice is kept"
    );

    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    let read = take(&mut helm);
    assert_eq!(
        reads(&read).iter().map(|read| read.1).collect::<Vec<_>>(),
        [1],
        "the moved epoch reads the host"
    );
    let warned = |cx: &mut VisualTestContext| {
        let help = snapshot(&button, cx).help().accessible_name();
        help.starts_with("Some checkouts could not be deleted.")
    };
    answer(
        &mut helm,
        &read,
        |_| (502, json!("the host went away")),
        |command| panic!("unexpected command {command:?}"),
    );
    test_support::settle(cx);
    assert!(warned(cx), "a failed read settles nothing");
    assert!(node(&frame(cx), "trash-notice-1-0").is_some());

    push_hosts(&mut helm, &[epoch(local(), 2), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |_| listing(&[checkout("b", None)], false));
    test_support::advance(cx, SETTLE);
    assert!(!warned(cx), "the listing without the checkout settles it");
    assert!(node(&frame(cx), "trash-notice-1-0").is_none());

    delete_entry(cx, "trash-entry-delete-1-b");
    let (id, _) = one_delete(&mut helm);
    helm.reply(id, 504, Some(json!("the host did not answer in time")));
    test_support::settle(cx);
    test_support::keys(cx, "escape");
    assert!(!test_support::any_open(cx), "the premise: Trash is closed");
    assert!(warned(cx), "the premise: the warning outlives the dialog");
    push_hosts(&mut helm, &[epoch(local(), 3), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |_| listing(&[], false));
    test_support::settle(cx);
    assert!(!warned(cx), "also with Trash closed");
}

/// Why this matters: a delete's answer can be lost after a listing has already shown its checkouts gone, and then no
/// further read comes, so the warning would stay until the app restarts (R-77RVK, R-Y8BEK). Specified, for a listing
/// without the deleted checkouts that arrives while the delete's answer is still awaited: no notice is left once the
/// answer is a timeout, whether the listing came from a read sent after the delete, from the first read after the host
/// reconnected, or, for a confirmed Delete all on the host, from a read that was already out when the delete was sent.
#[gpui::test]
fn a_lost_answer_after_a_newer_listing_leaves_no_warning(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    let without = |ids: &[&str]| {
        let left: Vec<Value> = ids.iter().map(|id| checkout(id, None)).collect();
        listing(&left, false)
    };
    let lose = |case: &str, helm: &mut FakeHelm, id: u64, cx: &mut VisualTestContext| {
        assert!(
            !snapshot(&button, cx).has_refusals(),
            "{case}, the premise: no notice yet"
        );
        assert!(
            snapshot(&button, cx).delete_in_flight,
            "{case}, the premise: the answer is still awaited"
        );
        helm.reply(id, 504, Some(json!("the host did not answer in time")));
        test_support::settle(cx);
        assert!(!snapshot(&button, cx).delete_in_flight, "{case}");
        assert!(!snapshot(&button, cx).has_refusals(), "{case}");
        assert!(take(helm).is_empty(), "{case}: nothing left to read for");
    };

    // A read the delete's own trash epoch sent.
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |_| without(&["b", "d"]));
    test_support::settle(cx);
    lose("a read after the delete", &mut helm, id, cx);

    // A read that was out already: the question opened on a settled listing, and the read started under it.
    test_support::advance(cx, SETTLE);
    test_support::click(cx, "trash-host-delete-1");
    push_hosts(&mut helm, &[epoch(local(), 2), remote(), down()]);
    test_support::settle(cx);
    let out = take(&mut helm);
    assert_eq!(reads(&out).len(), 1, "the premise: a read is out");
    test_support::click(cx, "prompt-confirm");
    let (id, body) = one_delete(&mut helm);
    assert_eq!(body["ids"], json!(["b", "d"]));
    answer(
        &mut helm,
        &out,
        |_| (200, without(&["e"])),
        |command| panic!("unexpected command {command:?}"),
    );
    test_support::settle(cx);
    lose("a read already out", &mut helm, id, cx);

    // The first read of a new connection.
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, |host| match host {
        1 => without(&["e"]),
        _ => archives(host),
    });
    test_support::advance(cx, SETTLE);
    delete_entry(cx, "trash-entry-delete-1-e");
    let (id, _) = one_delete(&mut helm);
    let mut reconnected = epoch(local(), 2);
    reconnected.incarnation = 2;
    push_hosts(&mut helm, &[reconnected, remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |_| without(&[]));
    test_support::settle(cx);
    lose("a new connection", &mut helm, id, cx);
}

/// Why this matters: a question's frozen IDs can include a checkout that left the host's trash while the user was
/// reading it, so its absence from a listing held since before the delete says nothing about that delete (R-77RVK).
/// Specified: with this host's question open over `a` and `b`, a re-read lists only `b`; the confirmed delete still
/// sends both, and its lost answer leaves a warning naming both; the next listing, which has only `b`, leaves it naming
/// `b`.
#[gpui::test]
fn a_listing_from_before_the_delete_settles_nothing(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    let named = |cx: &mut VisualTestContext| -> Vec<Vec<String>> {
        let shown = snapshot(&button, cx);
        let notices = shown.hosts[0].notices.iter();
        notices.map(|notice| notice.ids.clone()).collect()
    };
    let only_b = |_| listing(&[checkout("b", None)], false);
    test_support::click(cx, "trash-host-delete-1");
    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, only_b);
    test_support::settle(cx);
    assert_eq!(
        snapshot(&button, cx).count(),
        (2, false),
        "the premise: `b` and build-box's `c`, so the listing held no longer has `a`"
    );
    test_support::click(cx, "prompt-confirm");
    let (id, body) = one_delete(&mut helm);
    assert_eq!(
        body["ids"],
        json!(["a", "b"]),
        "the premise: the frozen batch"
    );
    helm.reply(id, 504, Some(json!("the host did not answer in time")));
    test_support::settle(cx);
    assert_eq!(named(cx), [["a", "b"]]);

    push_hosts(&mut helm, &[epoch(local(), 2), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, only_b);
    test_support::settle(cx);
    assert_eq!(named(cx), [["b"]]);
}

/// Why this matters: the helm can refuse a delete itself, with a 503 while the host is unavailable, and that answer
/// says no more about the checkouts than a timeout does, so a listing settles it the same way (R-77RVK). Specified: a
/// delete of `a` answered 503 leaves a notice and reads the host again at once; the listing without `a` drops the
/// notice.
#[gpui::test]
fn a_delete_the_helm_refuses_settles_from_the_read_that_follows(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    helm.reply(id, 503, Some(json!("host unavailable")));
    test_support::settle(cx);
    assert!(
        snapshot(&button, cx).has_refusals(),
        "the premise: its notice is kept while the host is read"
    );
    answer_reads(&mut helm, |_| listing(&[checkout("b", None)], false));
    test_support::settle(cx);
    assert!(!snapshot(&button, cx).has_refusals());
}

/// Why this matters: R-WC0GZ keeps refusals visible on the next dialog opening ("the trash button's tooltip says to
/// open the trash to see why"), also for a delete that got no report while the checkout is still listed, and a later
/// delete of another checkout must not settle that refusal. Specified: a delete the helm answers with a timeout leaves
/// a notice under the host saying the reply could not be confirmed, with the helm's words, and the button's help begins
/// by pointing into the dialog; Escape closes the dialog and returns focus to the button; reopened, the notice is still
/// there; a successful delete of `b` keeps it.
#[gpui::test]
fn a_refused_delete_stays_visible_on_the_next_opening(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    helm.reply(
        id,
        504,
        Some(json!("the host timed out; its cleanup goes on")),
    );
    test_support::settle(cx);
    answer_reads(&mut helm, archives);
    test_support::advance(cx, SETTLE);
    let notice = "Couldn't confirm whether deletion finished — some folders may already be gone. Rechecking Trash: \
                  the host timed out; its cleanup goes on";
    assert_eq!(label(&frame(cx), "trash-notice-1-0-message"), notice);
    assert!(
        snapshot(&button, cx)
            .help()
            .accessible_name()
            .starts_with("Some checkouts could not be deleted. Open the trash to see why. ")
    );

    test_support::keys(cx, "escape");
    assert!(!test_support::any_open(cx), "the premise: Escape closed it");
    assert_eq!(focused_id(cx).as_deref(), Some(BUTTON_ID));
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, archives);
    test_support::advance(cx, SETTLE);
    assert_eq!(label(&frame(cx), "trash-notice-1-0-message"), notice);

    delete_entry(cx, "trash-entry-delete-1-b");
    let (id, _) = one_delete(&mut helm);
    helm.reply(id, 200, Some(json!({ "removed": ["b"], "issues": [] })));
    test_support::settle(cx);
    answer_reads(&mut helm, |_| listing(&[checkout("a", Some(4096))], false));
    test_support::advance(cx, SETTLE);
    assert_eq!(
        label(&frame(cx), "trash-notice-1-0-message"),
        notice,
        "another delete keeps it"
    );
}

/// Why this matters: R-M3446 lists a failed removal with its reason and time and a Retry, which "asks for one more
/// attempt through the same cleanup checks". Specified: a stuck row says "Could not free space" with its failure time
/// (the viewer's local time, the app's zone pinned ten hours east of UTC here, which moves it into the next day) and the
/// host's reason, its button reads Retry and is named for its checkout, and confirming it sends the same
/// one-checkout delete.
#[gpui::test]
fn a_failed_removal_offers_retry_through_the_same_delete(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(cx, vec![crate::hosts::tests::hosts(&[local()])]);
    cx.update(|_, cx| local_time::pin(10 * 3_600, cx));
    let mut stuck = checkout("a", Some(4096));
    stuck["stuck"] =
        json!({ "reason": "Permission denied in the retained folder", "at": 1_794_591_715_i64 });
    let stuck_listing = listing(&[stuck], false);
    answer_reads(&mut helm, |_| stuck_listing.clone());
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, |_| stuck_listing.clone());
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-entry-stuck-1-a"),
        "Could not free space · 2026-11-14 03:41"
    );
    assert_eq!(
        label(&nodes, "trash-entry-stuck-reason-1-a"),
        "Permission denied in the retained folder"
    );
    assert_eq!(
        label(&nodes, "trash-entry-delete-1-a"),
        "Retry cleanup of a-20261113T174055Z"
    );
    test_support::click(cx, "trash-entry-delete-1-a");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-cancel"));
    assert!(take(&mut helm).is_empty(), "Retry must ask too");
    assert_eq!(
        label(&frame(cx), "trash-confirm-entry"),
        "Permanently delete a-20261113T174055Z on Local (this machine)?"
    );
    test_support::click(cx, "prompt-confirm");
    let (_, body) = one_delete(&mut helm);
    assert_eq!(body["ids"], json!(["a"]));
}

/// Both buttons have to wait, but only the checkout sent to the host is retrying.
/// Keep its failure visible until the host answers. A refusal restores Retry even
/// though the listing still reports the same failure.
#[gpui::test]
fn only_the_stuck_checkout_being_retried_shows_progress(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(cx, vec![crate::hosts::tests::hosts(&[local()])]);
    let stuck = ["a", "b"].map(|id| {
        let mut row = checkout(id, None);
        row["stuck"] = json!({ "reason": "Permission denied", "at": 1_794_591_715_i64 });
        row
    });
    answer_reads(&mut helm, |_| listing(&stuck, false));
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, |_| listing(&stuck, false));
    test_support::advance(cx, SETTLE);
    let retry = "trash-entry-delete-1-a";
    let other = "trash-entry-delete-1-b";
    let nodes = frame(cx);
    assert!(pressable(&nodes, retry) && pressable(&nodes, other));
    test_support::click(cx, retry);
    test_support::click(cx, "prompt-confirm");
    let (id, body) = one_delete(&mut helm);
    assert_eq!(body["ids"], json!(["a"]));

    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(!pressable(&nodes, retry) && !pressable(&nodes, other));
    assert!(painted(&nodes, "Retrying…"));
    assert_eq!(
        label(&nodes, retry),
        "Retrying cleanup of a-20261113T174055Z"
    );
    assert_eq!(label(&nodes, other), "Retry cleanup of b-20261113T174055Z");
    assert_eq!(
        label(&nodes, "trash-entry-stuck-reason-1-a"),
        "Permission denied"
    );
    let at = test_support::center(cx, retry);
    cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    test_support::click(cx, retry);
    let help = cx.update(|window, cx| crate::layers::shown_tooltip(window, cx));
    assert_eq!(help.unwrap().text.as_ref(), rules::RETRYING_HELP);
    assert!(take(&mut helm).is_empty());

    helm.reply(id, 503, Some(json!("host unavailable")));
    test_support::settle(cx);
    answer_reads(&mut helm, |_| listing(&stuck, false));
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(pressable(&nodes, retry));
    assert_eq!(label(&nodes, retry), "Retry cleanup of a-20261113T174055Z");
    assert!(painted(&nodes, "Retry") && !painted(&nodes, "Retrying…"));
}

/// A failed removal can leave a hidden folder whose name differs from the row's. Show the
/// escaped path but copy its original spelling. Copying leaves focus in place and must neither
/// shift the next row nor start the pause that protects its Delete when rows move.
#[gpui::test]
fn copying_a_stuck_folders_path_neither_moves_rows_nor_pauses_deletes(cx: &mut TestAppContext) {
    let copy = "trash-entry-1-a-copy-path";
    let next = "trash-entry-delete-1-b";
    let path = "/work/.farhelm-trash/.rm:a\u{202e}b";
    let (mut helm, _, cx) = open_button(cx, vec![crate::hosts::tests::hosts(&[local()])]);
    let mut stuck = checkout("a", None);
    stuck["path"] = json!(path);
    stuck["stuck"] = json!({ "reason": "Permission denied", "at": 1_794_591_715_i64 });
    let listed = listing(&[stuck, checkout("b", None)], false);
    answer_reads(&mut helm, |_| listed.clone());
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, |_| listed.clone());
    test_support::advance(cx, SETTLE);
    tab_to(cx, copy);
    let before = frame(cx);
    assert_eq!(
        label(&before, "trash-entry-1-a-path"),
        "/work/.farhelm-trash/.rm:a<U+202E>b"
    );
    assert_eq!(label(&before, copy), "Copy path");
    assert!(node(&before, "trash-entry-1-b-copy-path").is_none());
    assert!(pressable(&before, next));
    assert_eq!(cx.read_from_clipboard(), None);
    test_support::keys(cx, "enter");
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some(path)
    );
    assert_eq!(focused_id(cx).as_deref(), Some(copy));
    let after = frame(cx);
    assert_eq!(
        node(&before, next).unwrap().bounds,
        node(&after, next).unwrap().bounds
    );
    assert!(pressable(&after, next));
    assert!(take(&mut helm).is_empty());
}

/// Why this matters: a click aimed at one row must not open a question about a row a re-read
/// moved under the pointer (the old "trash entry deletes pause after rows move under the pointer"). Specified: when a
/// re-read inserts a row, every entry's Delete is unavailable until the pause ends, still just before it, and
/// available once it has.
#[gpui::test]
fn rows_moving_pause_every_entrys_delete(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    assert!(
        enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the premise: settled"
    );
    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |_| {
        listing(
            &[
                checkout("new", Some(1)),
                checkout("a", Some(4096)),
                checkout("b", None),
            ],
            false,
        )
    });
    test_support::settle(cx);
    assert!(!enabled(&frame(cx), "trash-entry-delete-1-new"));
    test_support::advance(cx, SETTLE - std::time::Duration::from_millis(1));
    assert!(
        !enabled(&frame(cx), "trash-entry-delete-1-a"),
        "still pausing"
    );
    test_support::advance(cx, std::time::Duration::from_millis(1));
    let nodes = frame(cx);
    assert!(
        enabled(&nodes, "trash-entry-delete-1-new") && enabled(&nodes, "trash-entry-delete-1-a")
    );
    assert!(take(&mut helm).is_empty(), "nothing was deleted");
}

/// The local host's checkout `a`, measured, and `b`, which that host is removing, with removal active, so the host is
/// rechecked; and `build-box`'s archives.
fn one_going(host: i64) -> Value {
    match host {
        1 => listing(
            &[checkout("a", Some(4096)), being_removed("b", Some(1024))],
            true,
        ),
        _ => archives(host),
    }
}

/// Let the local host's recheck come due and take its read, which must be the only command; the caller answers it.
fn recheck_out(helm: &mut FakeHelm, cx: &mut VisualTestContext) -> Vec<FakeCommand> {
    test_support::advance(cx, crate::trash::RECHECK);
    let out = take(helm);
    assert_eq!(
        reads(&out).iter().map(|read| read.1).collect::<Vec<_>>(),
        [1],
        "the premise: only the host freeing space is read again"
    );
    assert_eq!(out.len(), 1);
    out
}

/// Why this matters: a host removing a large folder is read again every few seconds, and if each read paused the
/// deletes, the ones on every other host would be off about as often as on (R-3N7MJ: a read that moves no row starts no
/// pause). Specified, with the local host removing `b`: while its recheck is out, build-box's Delete can be pressed;
/// the local host's own `a` and Delete all wait for the answer (R-HVZFM, R-61PDF), and its sizes stay on screen; an
/// answer that lists the same rows makes `a` and Delete all available at once, without a settle pause; pressing
/// build-box's Delete and confirming during the next recheck deletes there.
#[gpui::test]
fn a_recheck_leaves_other_hosts_deletes_usable(cx: &mut TestAppContext) {
    let (mut helm, cx) = opened_on(cx, one_going, "trash-close");
    let out = recheck_out(&mut helm, cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-host-totals-1"),
        "2 checkouts · Measuring…",
        "the premise: the dialog shows the read"
    );
    assert!(pressable(&nodes, "trash-entry-delete-2-c"));
    assert!(!pressable(&nodes, "trash-entry-delete-1-a"));
    assert!(!pressable(&nodes, "trash-delete-all"));
    for size in ["4.0 KiB", "1.0 KiB"] {
        assert!(painted(&nodes, size), "{size} stays during the read");
    }

    answer(
        &mut helm,
        &out,
        |host| (200, one_going(host)),
        |command| panic!("unexpected command {command:?}"),
    );
    test_support::settle(cx);
    let nodes = frame(cx);
    for control in [
        "trash-entry-delete-1-a",
        "trash-entry-delete-2-c",
        "trash-delete-all",
    ] {
        assert!(pressable(&nodes, control), "{control}: no pause");
    }

    recheck_out(&mut helm, cx);
    delete_entry(cx, "trash-entry-delete-2-c");
    let (_, body) = one_delete(&mut helm);
    assert_eq!(body["ids"], json!(["c"]));
}

/// Why this matters: the button a keyboard user has reached must not lose focus because its host is read again
/// (R-1AA63), and a press must still not act on a button that is unavailable. An unchanged answer starts no pause, so
/// both controls must ignore an Enter pressed before the user was shown the button
/// available again (R-G9KB0).
///
/// Specified, with the local host removing `b` and focus on `a`'s Delete, then on that host's "Delete all on": during
/// the recheck focus stays on the button, which cannot be pressed, and Enter does nothing. Once the same rows come back
/// focus is still there. An Enter before the frame showing it available was presented opens nothing,
/// then or later. The next Enter opens the right question with the right default.
#[gpui::test]
fn a_focused_button_keeps_focus_through_its_hosts_recheck(cx: &mut TestAppContext) {
    for (control, default) in [
        ("trash-entry-delete-1-a", "prompt-cancel"),
        ("trash-host-delete-1", "prompt-confirm"),
    ] {
        let (mut helm, cx) = opened_on(cx, one_going, control);
        let out = recheck_out(&mut helm, cx);
        assert_eq!(focused_id(cx).as_deref(), Some(control), "during the read");
        assert!(!pressable(&frame(cx), control), "{control} waits");
        test_support::keys(cx, "enter");
        assert!(take(&mut helm).is_empty(), "{control}: nothing is sent");
        assert!(!test_support::drawn(cx, "prompt-confirm"), "{control}");

        answer(
            &mut helm,
            &out,
            |host| (200, one_going(host)),
            |command| panic!("unexpected command {command:?}"),
        );
        test_support::settle(cx);
        assert_eq!(focused_id(cx).as_deref(), Some(control), "after the read");
        assert!(pressable(&frame(cx), control), "{control} is back");
        // Raw input: the shared helper would present the frame first.
        cx.simulate_keystrokes("enter");
        test_support::show_next_frame(cx);
        assert!(take(&mut helm).is_empty(), "not presented yet");
        assert!(!test_support::drawn(cx, "prompt-confirm"));
        test_support::keys(cx, "enter");
        assert_eq!(focused_id(cx).as_deref(), Some(default));
        assert!(take(&mut helm).is_empty());
    }
}

/// Swap the measured checkout without changing totals. Neither the old listener nor
/// an unpresented redraw may ask to delete its replacement. A second swap during
/// a click must defeat even the new, presented listener. A fresh press must work.
#[gpui::test]
fn bulk_delete_waits_for_the_replacement_to_be_shown(cx: &mut TestAppContext) {
    for control in ["trash-delete-all", "trash-host-delete-1"] {
        let (mut helm, button, cx) = opened(cx);
        tab_to(cx, control);
        test_support::show_next_frame(cx);
        let at = test_support::center(cx, control);
        let swap = |id: &str, cx: &mut gpui::App| {
            button.update(cx, |button, cx| {
                let host = button.current.current(cx).hosts.get_mut(&1).unwrap();
                let listing = host.listing.as_mut().unwrap().as_mut().unwrap();
                Rc::make_mut(listing).checkouts[0].id = id.into();
                cx.notify();
            });
        };
        cx.update(|window, cx| {
            swap("new", cx);
            test_support::click_before_redraw(at, window, cx);
        });
        test_support::settle(cx);
        assert!(!test_support::drawn(cx, "prompt-confirm"), "{control}");
        assert_eq!(focused_id(cx).as_deref(), Some(control));
        assert!(pressable(&frame(cx), control));
        cx.simulate_keystrokes("enter");
        test_support::show_next_frame(cx);
        assert!(!test_support::drawn(cx, "prompt-confirm"), "{control}");
        let at = test_support::center(cx, control);
        cx.simulate_mouse_down(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        cx.update(|_, cx| swap("next", cx));
        test_support::show_next_frame(cx);
        assert!(pressable(&frame(cx), control));
        assert_eq!(at, test_support::center(cx, control));
        cx.simulate_mouse_up(at, gpui::MouseButton::Left, gpui::Modifiers::none());
        test_support::settle(cx);
        assert!(!test_support::drawn(cx, "prompt-confirm"), "{control}");
        test_support::click(cx, control);
        test_support::click(cx, "prompt-confirm");
        assert_eq!(deletes(&take(&mut helm))[0].1["ids"], json!(["next", "b"]));
    }
}

/// Even identical IDs cannot authorize a different connection. Keep its listing ready
/// to distinguish that refusal from the one while a read is still pending.
#[gpui::test]
fn bulk_delete_rechecks_the_host_before_redraw(cx: &mut TestAppContext) {
    for control in ["trash-delete-all", "trash-host-delete-1"] {
        for (pending, incarnation) in [(false, 1), (true, 1), (false, 2)] {
            let (_helm, button, cx) = opened(cx);
            tab_to(cx, control);
            test_support::show_next_frame(cx);
            assert!(pressable(&frame(cx), control));
            let at = test_support::center(cx, control);
            cx.update(|window, cx| {
                if incarnation != 1 {
                    use farhelm_helm_client::collections::decode_changes;
                    let mut host = local();
                    host.incarnation = incarnation;
                    let state = crate::hosts::tests::hosts(&[host, remote(), down()]);
                    let change = decode_changes(CollectionChanges {
                        collection: Collection::Hosts,
                        meta: state.meta,
                        upsert: state.entries,
                        remove: vec![],
                    })
                    .unwrap();
                    let store = session::current_store(cx).unwrap();
                    store.update(cx, |store, cx| store.apply(&change, cx));
                }
                button.update(cx, |button, cx| {
                    let host = button.current.current(cx).hosts.get_mut(&1).unwrap();
                    host.incarnation = incarnation;
                    host.loading = pending;
                    let live = button.snapshot(cx);
                    assert_eq!(live.hosts[0].pending, pending);
                    assert_eq!(live.hosts[0].batch().is_some(), !pending);
                });
                test_support::click_before_redraw(at, window, cx);
            });
            test_support::settle(cx);
            let asked = test_support::drawn(cx, "prompt-confirm");
            let unchanged = !pending && incarnation == 1;
            assert_eq!(asked, unchanged, "{control} {pending} {incarnation}");
        }
    }
}

/// Why this matters: a re-read that moves rows must pause the deletes on every host,
/// also when the rows themselves are the same and only words between them changed (R-3N7MJ). The read itself no longer
/// does that, so each kind of change has to. Specified, for build-box's listing changing under the local host's `a`:
/// `a`'s Delete is available while the read is out, and unavailable from the answer until the settle pause ends, when
/// the answer changes a failed read's words, an issue's message, a removal's failure text, or the folders on disk; and
/// also when the registry renames build-box, with no read at all. An empty build-box's card appears for the time it is
/// read, so there the read's start and its end each pause.
#[gpui::test]
fn a_reread_that_moves_rows_pauses_the_deletes(cx: &mut TestAppContext) {
    let entry = "trash-entry-delete-1-a";
    let failed = |words: &str| (502, json!(words));
    let issue = |words: &str| {
        let mut answer = listing(&[], false);
        answer["issues"] =
            json!([{ "id": "u", "path": "/work/.farhelm-trash/u", "message": words }]);
        (200, answer)
    };
    let stuck = |words: &str| {
        let mut left = checkout("c", None);
        left["stuck"] = json!({ "reason": words, "at": 1_794_591_715_i64 });
        (200, listing(&[left], false))
    };
    let folder = |path: &str| {
        let mut moved = checkout("c", None);
        moved["path"] = json!(format!("{path}/c"));
        (200, listing(&[moved, checkout("d", None)], false))
    };
    let changes = [
        ("a failed read's words", failed("one"), failed("two")),
        ("an issue's message", issue("one"), issue("two")),
        ("a removal's failure", stuck("one"), stuck("two")),
        (
            "a folder on disk",
            folder("/work/.farhelm-trash"),
            folder("/mnt/.farhelm-trash"),
        ),
    ];
    let (mut helm, _, cx) = opened(cx);
    let mut at = 0;
    let mut reread = |helm: &mut FakeHelm, cx: &mut VisualTestContext| {
        at += 1;
        push_hosts(helm, &[local(), epoch(remote(), at), down()]);
        test_support::settle(cx);
        let out = take(helm);
        assert_eq!(reads(&out).len(), 1, "the premise: build-box is read");
        out
    };
    let send = |helm: &mut FakeHelm, out: &[FakeCommand], body: &(u16, Value), cx: &mut _| {
        answer(
            helm,
            out,
            |_| body.clone(),
            |command| panic!("unexpected command {command:?}"),
        );
        test_support::settle(cx);
    };
    let paused = |what: &str, cx: &mut VisualTestContext| {
        assert!(!pressable(&frame(cx), entry), "{what} pauses the deletes");
        test_support::advance(cx, SETTLE);
        assert!(pressable(&frame(cx), entry), "{what}: the pause ends");
    };
    for (what, before, after) in &changes {
        let out = reread(&mut helm, cx);
        send(&mut helm, &out, before, cx);
        test_support::advance(cx, SETTLE);
        let out = reread(&mut helm, cx);
        assert!(
            pressable(&frame(cx), entry),
            "{what}: the read alone pauses nothing"
        );
        send(&mut helm, &out, after, cx);
        paused(what, cx);
    }

    let mut renamed = epoch(remote(), changes.len() as u64 * 2);
    renamed.name = "build-box, renamed".into();
    push_hosts(&mut helm, &[local(), renamed, down()]);
    test_support::settle(cx);
    assert!(take(&mut helm).is_empty(), "the premise: no read");
    paused("a renamed host", cx);

    let empty = (200, listing(&[], false));
    let out = reread(&mut helm, cx);
    send(&mut helm, &out, &empty, cx);
    test_support::advance(cx, SETTLE);
    assert!(
        node(&frame(cx), "trash-host-2").is_none(),
        "the premise: an empty host has no card"
    );
    let out = reread(&mut helm, cx);
    assert!(
        node(&frame(cx), "trash-host-2").is_some(),
        "the premise: its card is there while it is read"
    );
    paused("a card that appears", cx);
    send(&mut helm, &out, &empty, cx);
    paused("a card that goes", cx);
}

/// An empty second host must not turn the one checkout's missing measurement
/// into a zero in either the dialog summary or the permanent deletion question.
#[gpui::test]
fn an_unmeasured_checkout_keeps_its_unknown_size_through_confirmation(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    push_hosts(&mut helm, &[epoch(local(), 1), epoch(remote(), 1), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |host| match host {
        1 => listing(&[checkout("a", None)], false),
        _ => listing(&[], false),
    });
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "trash-entry-size-1-a"), "Size unknown");
    assert_eq!(
        label(&nodes, "trash-host-totals-1"),
        "1 checkout · Size unknown"
    );
    assert!(painted(
        &nodes,
        "1 checkout · Size unknown on reachable hosts"
    ));
    assert!(pressable(&nodes, "trash-delete-all"));
    test_support::click(cx, "trash-delete-all");
    assert_eq!(
        label(&frame(cx), "trash-confirm-checkouts"),
        "Delete 1 trashed checkout (size unknown) on Local (this machine)?"
    );
}

/// Why this matters: sizes and totals change with almost every re-read of a host freeing space, and the settle pause
/// leaves them out, so they must not move a row whatever they say (R-3N7MJ), or a click could delete the wrong folder.
/// A name beside its size, or beside the totals, wraps where the room left for it ends, so names of many lengths are
/// drawn: a size that took room from the name would give some of them one more line. With the local host's name
/// wrapping and one checkout for each name length, "Size unknown" fits the size slot on one line. Every entry and
/// the host below keep their position when the host is read again and when the answer has other sizes, long, short
/// and missing. That answer starts no pause.
///
/// Where a name wraps depends on real glyph widths, so this runs on the real text system (R-VE9DD).
#[test]
fn sizes_and_totals_move_no_row_beside_names_that_wrap() {
    crate::launcher::view_tests::with_real_text_system(|cx| {
        let lengths = 20..60;
        let sized = |sizes: [Option<u64>; 3]| {
            let checkouts: Vec<Value> = lengths
                .clone()
                .map(|length| {
                    let mut entry = checkout(&length.to_string(), sizes[length % 3]);
                    entry["name"] = json!("ab ".repeat(length));
                    entry
                })
                .collect();
            listing(&checkouts, false)
        };
        let tops = |cx: &mut VisualTestContext| -> Vec<Pixels> {
            let nodes = frame(cx);
            let entries = lengths
                .clone()
                .map(|length| format!("trash-entry-delete-1-{length}"));
            entries
                .chain(["trash-host-delete-2".to_owned()])
                .map(|id| match node(&nodes, &id) {
                    Some(node) => node.bounds.top(),
                    None => panic!("{id} was not drawn"),
                })
                .collect()
        };
        let named = |at| {
            let mut host = epoch(local(), at);
            host.name = "a machine with quite a long name ".repeat(6);
            host
        };
        let (mut helm, _, cx) = opened(cx);
        push_hosts(&mut helm, &[named(1), remote(), down()]);
        test_support::settle(cx);
        answer_reads(&mut helm, |_| sized([Some(4096), None, Some(512)]));
        test_support::advance(cx, SETTLE);
        let nodes = frame(cx);
        let height = |id: &str| match node(&nodes, id) {
            Some(node) => node.bounds.size.height,
            None => panic!("{id} was not drawn"),
        };
        let one_line = height("trash-host-name-2");
        let unknown = nodes
            .iter()
            .flat_map(|node| &node.texts)
            .find(|line| line.text.as_ref() == "Size unknown")
            .expect("an unmeasured checkout shows its size on one line");
        assert!(
            unknown.bounds.size.width <= px(super::SIZE_WIDTH),
            "Size unknown needs {:?} in the {} px slot",
            unknown.bounds.size.width,
            super::SIZE_WIDTH
        );
        assert!(
            height("trash-host-name-1") > one_line,
            "the premise: the host's name wraps"
        );
        assert!(
            height("trash-entry-name-1-20") < height("trash-entry-name-1-59"),
            "the premise: the names take different numbers of lines"
        );
        let before = tops(cx);

        push_hosts(&mut helm, &[named(2), remote(), down()]);
        test_support::settle(cx);
        let out = take(&mut helm);
        assert_eq!(
            label(&frame(cx), "trash-host-totals-1"),
            "40 checkouts · Measuring…",
            "the premise: the host is being read"
        );
        assert_eq!(tops(cx), before, "as the read starts");
        answer(
            &mut helm,
            &out,
            |_| (200, sized([None, Some(1_099_000_000_000), Some(1)])),
            |command| panic!("unexpected command {command:?}"),
        );
        test_support::settle(cx);
        let nodes = frame(cx);
        assert!(painted(&nodes, "1023.5 GiB"), "the premise: other sizes");
        assert_eq!(tops(cx), before, "as it answers");
        assert!(pressable(&nodes, "trash-entry-delete-1-20"), "no pause");
    });
}

/// Why this matters: the settle pause is only as good as what its fingerprint covers (R-3N7MJ): anything drawn above or
/// between the rows that is left out lets a press land on the wrong row. This covers what no re-read can show alone
/// in the dialog (a kept notice changes only with a delete, which pauses by itself) and every other word there is.
/// The fingerprint covers the registry's error, a host's name, an entry's name, repository or archive time,
/// its removal starting, a stuck folder's path and retry progress, an issue's path, a kept notice's path, words or
/// doubt, the note about the notices panel and the paragraph of a host over the bulk limit. It ignores pending reads, sizes,
/// whether the host reports removal and an unread host turning out to hold nothing beside a kept notice.
#[test]
fn the_fingerprint_covers_everything_drawn_but_sizes_and_reads() {
    let notice = Notice {
        ids: vec!["a".into()],
        path: None,
        message: HostText::from_host("timed out"),
        unconfirmed: true,
    };
    let host = HostSnapshot {
        id: 1,
        name: HostText::from_host("build-box"),
        incarnation: 1,
        connected: true,
        listing: Some(Ok(Rc::new(CheckoutTrashListing {
            checkouts: vec![serde_json::from_value(checkout("a", Some(4096))).unwrap()],
            issues: vec![CheckoutTrashIssue {
                id: "u".into(),
                path: "/work/.farhelm-trash/u".into(),
                message: "could not check ownership".into(),
            }],
            ..CheckoutTrashListing::default()
        }))),
        pending: false,
        removing: false,
        deleting: false,
        in_flight_ids: Default::default(),
        notice_error: None,
        notices: vec![notice],
        busy: false,
    };
    fn listed(host: &mut HostSnapshot) -> &mut CheckoutTrashListing {
        match &mut host.listing {
            Some(Ok(listing)) => Rc::make_mut(listing),
            _ => panic!("the fixture has a listing"),
        }
    }
    let of = |host: &HostSnapshot, error: Option<&str>| {
        let snapshot = Snapshot {
            hosts_known: true,
            hosts_error: error.map(HostText::from_host),
            hosts: vec![host.clone()],
            delete_in_flight: host.deleting,
        };
        layout(&snapshot, None)
    };
    let base = of(&host, None);
    assert_ne!(of(&host, Some("registry locked")), base, "registry error");

    type Change = fn(&mut HostSnapshot);
    let moves: [(&str, Change); 10] = [
        ("host name", |host| host.name = HostText::from_host("other")),
        ("name", |host| listed(host).checkouts[0].name.push('x')),
        ("repository", |host| {
            listed(host).checkouts[0].repository.push('x')
        }),
        ("archive time", |host| {
            listed(host).checkouts[0].archived_at = None
        }),
        ("removing", |host| listed(host).checkouts[0].removing = true),
        ("issue path", |host| listed(host).issues[0].path.push('x')),
        ("notice path", |host| {
            host.notices[0].path = Some(HostText::from_host("/work"))
        }),
        ("notice words", |host| {
            host.notices[0].message = HostText::from_host("timed out, and more")
        }),
        ("notice doubt", |host| host.notices[0].unconfirmed = false),
        ("notices panel", |host| {
            host.notice_error = Some(HostText::from_host("not updated"))
        }),
    ];
    for (what, change) in moves {
        let mut changed = host.clone();
        change(&mut changed);
        assert_ne!(of(&changed, None), base, "{what}");
    }

    // Only the last component changes. A change of parent would also change the host's folder list.
    let mut stuck = host.clone();
    listed(&mut stuck).checkouts[0].stuck = Some(farhelm_proto::CheckoutTrashStuck {
        reason: "Permission denied".into(),
        at: 1_794_591_715,
    });
    let previous = of(&stuck, None);
    listed(&mut stuck).checkouts[0].path.push('x');
    assert_ne!(of(&stuck, None), previous, "stuck folder path");

    // Only a listed checkout can change a button's width. A delete of the diagnostic
    // ID alone leaves the layout unchanged even though it holds the same operation key.
    stuck.deleting = true;
    let idle_label = of(&stuck, None);
    stuck.in_flight_ids.insert("u".into());
    assert_eq!(of(&stuck, None), idle_label, "no button for a diagnostic");
    stuck.in_flight_ids.clear();
    stuck.in_flight_ids.insert("a".into());
    assert_ne!(of(&stuck, None), idle_label, "Retry changes to Retrying…");

    // The same number of issues, drawn alike: only the paragraph that a host over the bulk limit gets is new.
    let mut full = host.clone();
    let issue = listed(&mut full).issues[0].clone();
    let one_too_many = 0..=rules::MAX_SELECTION;
    listed(&mut full).issues = one_too_many
        .map(|at| CheckoutTrashIssue {
            id: at.to_string(),
            ..issue.clone()
        })
        .collect();
    let mut within = full.clone();
    for issue in &mut listed(&mut within).issues {
        issue.id = "u".into();
    }
    assert_ne!(of(&full, None), of(&within, None), "over the limit");

    let still: [(&str, Change); 3] = [
        ("a read out", |host| host.pending = true),
        ("a size", |host| listed(host).checkouts[0].bytes = None),
        ("removal reported", |host| {
            host.removing = true;
            listed(host).removing = true;
        }),
    ];
    for (what, change) in still {
        let mut changed = host.clone();
        change(&mut changed);
        assert_eq!(of(&changed, None), base, "{what}");
    }
    let (mut unread, mut empty) = (host.clone(), host);
    (unread.listing, unread.pending) = (None, true);
    *listed(&mut empty) = CheckoutTrashListing::default();
    assert_eq!(of(&unread, None), of(&empty, None), "an empty first answer");
}

/// Why this matters: cleanup must not act on a registry the helm could not read (the old "single trash delete requires
/// settled listings and a healthy host refresh"), and the user must be told why the deletes are unavailable.
/// Specified: when the registry fails, the dialog says host reachability could not be refreshed, with the helm's
/// words, and every entry's Delete is unavailable, also once the settle pause the failure started has ended.
#[gpui::test]
fn deletes_wait_for_a_readable_registry_and_say_why(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    push_registry_failure(&mut helm, &["1", "2", "3"]);
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-hosts-error"),
        "Couldn't check which hosts are reachable. Deletion is disabled until hosts can be checked: registry locked"
    );
    for control in ["trash-entry-delete-1-a", "trash-entry-delete-2-c"] {
        assert!(!enabled(&nodes, control), "{control}");
    }
}

/// Why this matters: R-4D4AN: "A host's trash notices disappear when a successful host registry refresh confirms the
/// host was removed", while "disconnection or a failed refresh does not acknowledge them", and a late answer for a host
/// removed meanwhile must not bring one back (the old "a late failed trash reply cannot restore notices for a removed
/// host"). Specified: a refusal kept for `build-box` survives a failed registry read and the host's disconnection, and
/// goes once a readable registry drops the host; a delete on the local host answered after a readable registry dropped
/// it leaves no notice.
#[gpui::test]
fn a_readable_registry_that_drops_a_host_drops_its_notices(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    delete_entry(cx, "trash-entry-delete-2-c");
    let (id, _) = one_delete(&mut helm);
    helm.reply(id, 503, Some(json!("host unavailable")));
    test_support::settle(cx);
    answer_reads(&mut helm, archives);
    test_support::advance(cx, SETTLE);
    assert!(
        snapshot(&button, cx).has_refusals(),
        "the premise: a refusal is kept"
    );

    push_registry_failure(&mut helm, &["1", "2", "3"]);
    test_support::settle(cx);
    assert!(
        snapshot(&button, cx).has_refusals(),
        "a failed registry read keeps it"
    );
    let mut gone = remote();
    gone.state = crate::hosts::tests::connecting(1, None);
    push_hosts(&mut helm, &[local(), gone, down()]);
    test_support::settle(cx);
    assert!(
        snapshot(&button, cx).has_refusals(),
        "disconnection keeps it"
    );
    assert!(
        node(&frame(cx), "trash-notice-2-0").is_some(),
        "and the dialog still shows it"
    );
    drop_host(&mut helm, &[local(), down()], 2);
    test_support::settle(cx);
    assert!(
        !snapshot(&button, cx).has_refusals(),
        "a readable registry without the host drops it"
    );

    test_support::advance(cx, SETTLE);
    delete_entry(cx, "trash-entry-delete-1-a");
    let (id, _) = one_delete(&mut helm);
    drop_host(&mut helm, &[down()], 1);
    test_support::settle(cx);
    helm.reply(id, 503, Some(json!("host unavailable")));
    test_support::settle(cx);
    assert!(
        take(&mut helm).is_empty(),
        "a host the registry dropped is not read"
    );
    assert!(
        !snapshot(&button, cx).has_refusals(),
        "the late answer left nothing"
    );
}

/// R-A06TZ: "A scrollable region whose content holds nothing focusable gets its own tab stop with an accessible name",
/// and the old app's "trash list stays keyboard-scrollable while every list action is disabled". While a host's
/// measured read is out every entry's Delete is unavailable, so nothing in the list can take focus. The list provides a
/// stop named "Trashed checkouts" for keyboard scrolling.
///
/// Once the reads make Delete available again, someone scrolling from the stop keeps focus there. Focus must not land
/// on an entry's Delete by itself, where Space would open a question instead of scrolling (R-1AA63). Tab
/// goes on to the list's first control, and then the stop is gone.
#[gpui::test]
fn the_archive_list_has_its_own_stop_while_every_action_is_unavailable(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    let measured = take(&mut helm);
    test_support::advance(cx, SETTLE);
    assert!(
        !enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the premise: the Deletes are unavailable while measuring"
    );
    test_support::settle(cx);
    assert_eq!(
        test_support::label(cx, "checkout-trash-dialog-body-stop").as_deref(),
        Some("Trashed checkouts")
    );
    test_support::keys(cx, "shift-tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-body-stop")
    );

    answer(
        &mut helm,
        &measured,
        |host| (200, archives(host)),
        |_| (500, Value::Null),
    );
    test_support::advance(cx, SETTLE);
    assert!(
        enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the premise: the Deletes are back"
    );
    test_support::settle(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-body-stop"),
        "the answers move no focus"
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-host-delete-1"));
    test_support::settle(cx);
    assert_eq!(
        test_support::label(cx, "checkout-trash-dialog-body-stop"),
        None
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-entry-delete-1-a"));
}

// ---- Confirmed deletes ---------------------------------------------------------------------------------------------

/// The delete commands among `commands`, as (host, body), in the order sent.
fn deletes(commands: &[FakeCommand]) -> Vec<(i64, Value)> {
    commands
        .iter()
        .filter(|command| command.path == "/api/checkout-trash/delete")
        .map(|command| {
            let body = command.body.clone().unwrap_or_default();
            (body["host"].as_i64().unwrap_or_default(), body)
        })
        .collect()
}

/// Read the confirm button's actual hover help. GPUI's driver doesn't expose the accessible description,
/// but the tooltip reports the same paragraphs, including the final warning about lost work.
fn deletion_help(cx: &mut VisualTestContext) -> String {
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let confirm = test_support::center(cx, "prompt-confirm");
    cx.simulate_mouse_move(confirm, None, gpui::Modifiers::none());
    test_support::advance(cx, crate::layers::HOVER_DELAY);
    cx.update(|window, cx| crate::layers::shown_tooltip(window, cx))
        .expect("Delete permanently should explain the frozen selection")
        .text
        .to_string()
}

/// A single unchecked entry is easy to mistake for another checkout. Per-host help must describe just
/// that entry, while the global question must keep it separate from the other host's one checkout.
#[gpui::test]
fn unchecked_folders_can_stay_on_disk_in_both_delete_scopes(cx: &mut TestAppContext) {
    let (mut helm, _button, cx) =
        open_button(cx, vec![crate::hosts::tests::hosts(&[local(), remote()])]);
    let listed = |host| {
        if host == 1 {
            let mut reply = listing(&[], false);
            reply["issues"] =
                json!([{ "id": "u", "path": "/work/.farhelm-trash/u", "message": "unreadable" }]);
            reply
        } else {
            archives(host)
        }
    };
    answer_reads(&mut helm, listed);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, listed);
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(pressable(&nodes, "trash-host-delete-1"));
    assert!(pressable(&nodes, "trash-delete-all"));
    let caveat = "Farhelm deletes only folders it can verify. An unchecked entry may disappear from Trash \
                  while its folder stays on disk.";
    let loss = "Uncommitted or unpushed work in deleted folders is permanently lost.";
    let unchecked = format!("Try to delete 1 unchecked entry. {caveat}\n\n{loss}");
    test_support::click(cx, "trash-host-delete-1");
    let nodes = frame(cx);
    assert!(node(&nodes, "trash-confirm-checkouts").is_none());
    assert_eq!(
        label(&nodes, "trash-confirm-unchecked"),
        "Try to delete 1 unchecked entry on Local (this machine)?"
    );
    assert_eq!(label(&nodes, "trash-confirm-unchecked-rest"), caveat);
    assert_eq!(deletion_help(cx), unchecked);
    test_support::click(cx, "prompt-cancel");

    test_support::click(cx, "trash-delete-all");
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-confirm-checkouts"),
        "Delete 1 trashed checkout (46.0 MiB measured · partial) on build-box?"
    );
    assert_eq!(
        label(&nodes, "trash-confirm-unchecked"),
        "Also try to delete 1 unchecked entry on Local (this machine)?"
    );
    assert_eq!(label(&nodes, "trash-confirm-warning"), loss);
    assert_eq!(
        deletion_help(cx),
        format!("Delete 1 checkout.\n\n{unchecked}")
    );
}

/// Why this matters: Delete all removes work for good on several hosts at once, so it must delete exactly what its
/// question named, even when a listing changes while the user reads it (R-3Q9K1: "Confirming a bulk trash delete closes
/// the dialog and sends one request per host with frozen IDs"; "The hosts progress independently"), and its words must
/// name the hosts, the count and the size with the warning. Specified: Delete all opens its question in the region
/// above the footer, focus on Delete permanently, naming three checkouts on this machine and build-box with their
/// partial size, then the warning; a new checkout `d` listed on the local host meanwhile changes neither the question
/// nor what is sent: confirming closes the dialog at once and sends one delete for the local host naming `a` and `b`
/// and one for build-box naming `c`, each on its host's connection, and none for the unreachable `gpu-1`; while both
/// answers are out, both hosts count as freeing space; the local host's answer settles its own trash key while
/// build-box's delete is still out.
#[gpui::test]
fn delete_all_sends_one_frozen_delete_per_reachable_host(cx: &mut TestAppContext) {
    let (mut helm, button, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let asked = "Delete 3 trashed checkouts (46.0 MiB measured · partial) on Local (this machine), build-box?";
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "trash-confirm-checkouts"), asked);
    assert_eq!(
        label(&nodes, "trash-confirm-warning"),
        "Uncommitted or unpushed work in deleted folders is permanently lost."
    );

    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    answer_reads(&mut helm, |host| match host {
        1 => listing(
            &[
                checkout("a", Some(4096)),
                checkout("b", None),
                checkout("d", Some(1)),
            ],
            false,
        ),
        _ => archives(host),
    });
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-host-totals-1"),
        "3 checkouts · 4.0 KiB measured · partial",
        "the premise: the listing moved under the question"
    );
    assert_eq!(label(&nodes, "trash-confirm-checkouts"), asked);
    assert_eq!(
        deletion_help(cx),
        "Delete 3 checkouts.\n\nUncommitted or unpushed work in deleted folders is permanently lost."
    );
    let freeing = |cx: &mut VisualTestContext| -> Vec<i64> {
        let shown = snapshot(&button, cx);
        shown.freeing().iter().map(|host| host.id).collect()
    };
    assert!(
        freeing(cx).is_empty(),
        "the premise: no listing reports a removal, so only a delete can name a host"
    );

    test_support::click(cx, "prompt-confirm");
    assert!(!test_support::any_open(cx), "confirming closed the dialog");
    let sent = take(&mut helm);
    assert_eq!(
        deletes(&sent),
        [
            (
                1,
                json!({ "host": 1, "expected_incarnation": 1, "ids": ["a", "b"] })
            ),
            (
                2,
                json!({ "host": 2, "expected_incarnation": 1, "ids": ["c"] })
            ),
        ]
    );
    assert_eq!(freeing(cx), [1, 2], "both replies are held");
    // Answer the local host while the remote host's cleanup still holds its own key.
    let local_delete = sent.iter().find(|command| {
        command
            .body
            .as_ref()
            .is_some_and(|body| body["host"] == json!(1))
    });
    let Some(local_delete) = local_delete else {
        panic!("the local host's delete was sent");
    };
    helm.reply(
        local_delete.id,
        200,
        Some(json!({ "removed": ["a", "b"], "issues": [] })),
    );
    test_support::settle(cx);
    let in_flight = |key: &str, cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let operations = session::current_operations(cx).unwrap();
            operations.read(cx).in_flight(&OpKey::trash(key))
        })
    };
    assert_eq!(in_flight("1", cx), None);
    assert_eq!(in_flight("2", cx), Some(Work::TrashDelete));
}

/// Why this matters: a host's own Delete all must ask inside that host's card, not elsewhere in the dialog (R-SD38R:
/// "per-host ones stay in their section"), and must delete only that host's archives. Specified: build-box's "Delete
/// all on" asks in place, in a band within build-box's card, naming one checkout of 46.0 MiB on build-box; confirming
/// closes the dialog and sends one delete, for build-box only, naming `c`.
#[gpui::test]
fn a_hosts_delete_all_asks_inside_its_card_and_deletes_only_there(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-host-delete-2");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-confirm-checkouts"),
        "Delete 1 trashed checkout (46.0 MiB) on build-box?"
    );
    assert_eq!(
        deletion_help(cx),
        "Delete 1 checkout.\n\nUncommitted or unpushed work in deleted folders is permanently lost."
    );
    let bounds = |id: &str| match node(&nodes, id) {
        Some(node) => node.bounds,
        None => panic!("{id} was not drawn"),
    };
    let (card, words) = (bounds("trash-host-2"), bounds("trash-confirm-checkouts"));
    assert!(
        words.top() >= card.top() && words.bottom() <= card.bottom(),
        "the question is inside build-box's card"
    );
    assert!(
        cx.debug_bounds("trash-host-confirmation-2").is_some(),
        "drawn in its band"
    );
    test_support::click(cx, "prompt-confirm");
    assert!(!test_support::any_open(cx));
    assert_eq!(
        deletes(&take(&mut helm)),
        [(
            2,
            json!({ "host": 2, "expected_incarnation": 1, "ids": ["c"] })
        )]
    );
}

/// A host confirmation must release the remaining controls after its targets disappear, including when a notice keeps
/// the host's card visible. A stale question would hold Deletes and consume the first attempt to close the dialog.
#[gpui::test]
fn a_host_question_releases_trash_when_its_targets_are_gone(cx: &mut TestAppContext) {
    for (remove_host, keep_notice) in [(false, false), (false, true), (true, false)] {
        let (mut helm, _, cx) = opened(cx);
        test_support::click(cx, "trash-host-delete-2");
        assert!(cx.debug_bounds("trash-host-confirmation-2").is_some());
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        assert!(!enabled(&frame(cx), "trash-entry-delete-1-a"));

        if remove_host {
            drop_host(&mut helm, &[local(), down()], 2);
        } else {
            push_hosts(&mut helm, &[local(), epoch(remote(), 1), down()]);
            test_support::settle(cx);
            assert!(
                cx.debug_bounds("trash-host-confirmation-2").is_some(),
                "a pending refresh keeps the question"
            );
            let mut empty = listing(&[], false);
            if keep_notice {
                empty["notice_error"] = json!("The notification bell could not be updated");
            }
            answer_reads(&mut helm, |_| empty.clone());
        }
        test_support::settle(cx);
        test_support::advance(cx, SETTLE);
        let nodes = frame(cx);
        assert_eq!(node(&nodes, "trash-host-2").is_some(), keep_notice);
        assert!(cx.debug_bounds("trash-host-confirmation-2").is_none());
        assert!(enabled(&nodes, "trash-entry-delete-1-a"));
        assert!(deletes(&take(&mut helm)).is_empty());
        if remove_host {
            test_support::keys(cx, "escape");
        } else {
            test_support::click(cx, "trash-close");
        }
        assert!(!test_support::any_open(cx), "one action closes Trash");
    }
}

/// The footer's question must go too once another client has removed everything it named (R-2805S), but not while that
/// is unknown. Specified: with both reachable hosts read again, Delete all's question stays while the reads are out and
/// after the local host alone answers without its checkouts; it goes when build-box lists only a checkout the question
/// never named. Nothing is deleted.
#[gpui::test]
fn the_delete_all_question_goes_once_every_host_has_lost_its_targets(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    push_hosts(&mut helm, &[epoch(local(), 1), epoch(remote(), 1), down()]);
    test_support::settle(cx);
    let asking = |cx: &mut VisualTestContext| test_support::drawn(cx, "prompt-confirm");
    assert!(asking(cx), "both reads are out");
    let out = reads(&take(&mut helm));
    assert_eq!(out.iter().map(|read| read.1).collect::<Vec<_>>(), [1, 2]);
    helm.reply(out[0].0, 200, Some(listing(&[], false)));
    test_support::settle(cx);
    assert!(asking(cx), "build-box has not answered");
    helm.reply(out[1].0, 200, Some(listing(&[checkout("d", None)], false)));
    test_support::settle(cx);
    assert!(!asking(cx), "nothing it named is left");
    assert!(deletes(&take(&mut helm)).is_empty());
}

/// Read `build-box` again, as after a change to its trash (`at` is its new epoch), and answer with `checkouts`, which
/// include one being removed.
fn relist_removing(helm: &mut FakeHelm, at: u64, checkouts: &[Value], cx: &mut VisualTestContext) {
    push_hosts(helm, &[local(), epoch(remote(), at), down()]);
    test_support::settle(cx);
    answer_reads(helm, |_| listing(checkouts, true));
    test_support::settle(cx);
}

/// A checkout as [`checkout`] has it, which the host is already removing.
fn being_removed(id: &str, bytes: Option<u64>) -> Value {
    let mut entry = checkout(id, bytes);
    entry["removing"] = json!(true);
    entry
}

/// Why this matters: the question must name exactly what confirming it deletes, and a checkout already being removed
/// needs no second delete (R-ADFJ2), while one whose removal starts under the question was confirmed as asked and stays
/// (R-3Q9K1). Specified, with one of build-box's two checkouts being removed: its card still counts two; its question
/// names one; a listing that shows that one being removed as well leaves the question and its words alone, though the
/// button that asked is unavailable by then; confirming sends the one ID.
#[gpui::test]
fn a_hosts_question_covers_only_what_is_not_already_being_removed(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    let going = being_removed("c", Some(1024));
    let left = checkout("d", Some(4096));
    relist_removing(&mut helm, 1, &[going.clone(), left], cx);
    let nodes = frame(cx);
    assert_eq!(
        label(&nodes, "trash-host-totals-2"),
        "2 checkouts · 5.0 KiB"
    );
    assert!(pressable(&nodes, "trash-host-delete-2"));

    test_support::click(cx, "trash-host-delete-2");
    let asked = "Delete 1 trashed checkout (4.0 KiB) on build-box?";
    assert_eq!(label(&frame(cx), "trash-confirm-checkouts"), asked);
    let also_going = being_removed("d", Some(4096));
    relist_removing(&mut helm, 2, &[going, also_going], cx);
    let nodes = frame(cx);
    assert_eq!(label(&nodes, "trash-confirm-checkouts"), asked);
    assert!(!pressable(&nodes, "trash-host-delete-2"), "nothing to ask");

    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        deletes(&take(&mut helm)),
        [(
            2,
            json!({ "host": 2, "expected_incarnation": 1, "ids": ["d"] })
        )]
    );
}

/// Why this matters: a checkout that the question left out can outlast the ones it named, so an empty listing is not
/// what tells that the question has lost its subject (R-2805S), and a stale question would hold the other hosts'
/// Deletes. Specified, with one of build-box's two checkouts being removed and its question open: the question goes
/// when a listing holds only the one being removed; build-box's card stays, the local host's Delete can be pressed
/// again after the settle pause, and nothing was deleted.
#[gpui::test]
fn a_hosts_question_goes_once_only_checkouts_it_left_out_remain(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    let going = being_removed("c", Some(1024));
    relist_removing(&mut helm, 1, &[going.clone(), checkout("d", None)], cx);
    test_support::click(cx, "trash-host-delete-2");
    assert!(test_support::drawn(cx, "prompt-confirm"), "the premise");

    relist_removing(&mut helm, 2, &[going], cx);
    assert!(!test_support::drawn(cx, "prompt-confirm"));
    test_support::advance(cx, SETTLE);
    let nodes = frame(cx);
    assert!(node(&nodes, "trash-entry-delete-2-c").is_some());
    assert!(pressable(&nodes, "trash-entry-delete-1-a"));
    assert!(deletes(&take(&mut helm)).is_empty());
}

/// Why this matters: a host's question can go away by itself, when another client empties that host's trash or removes
/// the host. An Enter meant for that question must not open a new one on a nearby row (R-1AA63).
/// Specified, under the macOS click rule with focus
/// on the Delete of the entry just above build-box's card: when build-box's question vanishes either way, focus stays
/// in the dialog but is not on that Delete, neither at once nor after the settle pause.
#[gpui::test]
fn a_question_that_vanishes_does_not_leave_focus_on_an_entrys_delete(cx: &mut TestAppContext) {
    for remove_host in [false, true] {
        let entry = "trash-entry-delete-1-b";
        let (mut helm, cx) = opened_on(cx, archives, entry);
        test_support::click(cx, "trash-host-delete-2");
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        if remove_host {
            drop_host(&mut helm, &[local(), down()], 2);
        } else {
            push_hosts(&mut helm, &[local(), epoch(remote(), 1), down()]);
            test_support::settle(cx);
            answer_reads(&mut helm, |_| listing(&[], false));
        }
        test_support::settle(cx);
        assert!(!test_support::drawn(cx, "prompt-confirm"), "the premise");
        for when in ["at once", "after the pause"] {
            let focused = focused_id(cx);
            assert!(
                focused.as_deref().is_some_and(|id| id != entry),
                "{when}, host removed {remove_host}: focus is on {focused:?}"
            );
            test_support::advance(cx, SETTLE);
        }
        assert!(deletes(&take(&mut helm)).is_empty());
    }
}

/// Why this matters: Delete all must not offer a partial cleanup as if it were everything (R-ADFJ2: "The global action
/// skips unreachable hosts and waits until every reachable host can be read"). Specified: with the opening's sized
/// reads out, Delete all and each host's "Delete all on" are unavailable; with the local host answered and build-box
/// still out, Delete all is still unavailable while the local host's own is available; once every reachable host has
/// answered, Delete all is available although `gpu-1` was never read.
#[gpui::test]
fn delete_all_waits_for_every_reachable_host(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    let measured = take(&mut helm);
    let nodes = frame(cx);
    for control in [
        "trash-delete-all",
        "trash-host-delete-1",
        "trash-host-delete-2",
    ] {
        assert!(!pressable(&nodes, control), "{control} waits for the reads");
    }
    let (local_read, remote_read): (Vec<_>, Vec<_>) = measured
        .into_iter()
        .partition(|command| reads(std::slice::from_ref(command))[0].1 == 1);
    // Answer only the local host so the global action still has a reachable host to wait for.
    answer(
        &mut helm,
        &local_read,
        |host| (200, archives(host)),
        |_| (500, Value::Null),
    );
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(
        !pressable(&nodes, "trash-delete-all"),
        "build-box is still being read"
    );
    assert!(pressable(&nodes, "trash-host-delete-1"));
    answer(
        &mut helm,
        &remote_read,
        |host| (200, archives(host)),
        |_| (500, Value::Null),
    );
    test_support::settle(cx);
    assert!(pressable(&frame(cx), "trash-delete-all"));
}

/// Why this matters: cancelling must leave the user where they were before the question opened (R-DK175, R-SD38R), also
/// on macOS, where a click does not focus the button it presses: the old code pushed focus onto the asking button
/// instead, so a user whose focus sat on Close ended up on Delete all after cancelling. The question's band must go
/// with it. Specified, under the macOS click rule with focus on the footer's Close: Escape on the global question
/// cancels it, keeps the dialog open and returns focus to Close, and the question and the footer's notices region are
/// gone; a pointer click on Cancel in build-box's question, which under that rule focuses no button and leaves the
/// press on the dialog, also returns focus to Close, and its band is gone.
#[gpui::test]
fn under_the_macos_click_rule_cancelling_returns_focus_where_it_was_before_the_press(
    cx: &mut TestAppContext,
) {
    let (_helm, _, cx) = opened(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise"
    );
    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the band is drawn"
    );
    test_support::keys(cx, "escape");
    assert!(
        test_support::any_open(cx),
        "Escape answered only the question"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
    assert!(node(&frame(cx), "trash-confirm-checkouts").is_none());
    assert!(
        cx.debug_bounds("checkout-trash-dialog-notices").is_none(),
        "no notices region is left behind"
    );

    test_support::click(cx, "trash-host-delete-2");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(
        cx.debug_bounds("trash-host-confirmation-2").is_some(),
        "the premise: build-box's band is drawn"
    );
    // A macOS click focuses no button: the press lands on the dialog, which takes focus, so the answer must still
    // return focus to where it was before the question's own click.
    test_support::click(cx, "prompt-cancel");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_none());
}

/// Why this matters: the list's own stop keeps focus after the buttons come back, so a question can be asked while focus
/// is there. The stop is not drawn while the question has focus, and cancelling must still return focus to it (R-DK175,
/// R-SD38R). On the closest control instead, often a Delete all, the next Space of someone scrolling the list would ask
/// again, with focus on the confirming button.
///
/// Specified, under the macOS click rule with focus on the list's stop and the buttons available: Escape on the local
/// host's question, and on the footer's global one, returns focus to the stop, named as before.
#[gpui::test]
fn under_the_macos_click_rule_cancelling_returns_focus_to_the_lists_own_stop(
    cx: &mut TestAppContext,
) {
    let stop = "checkout-trash-dialog-body-stop";
    let (mut helm, _, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    test_support::keys(cx, "shift-tab");
    answer_reads(&mut helm, archives);
    test_support::settle(cx);
    for ask in ["trash-host-delete-1", "trash-delete-all"] {
        assert_eq!(focused_id(cx).as_deref(), Some(stop), "{ask}: the premise");
        assert!(pressable(&frame(cx), ask), "{ask}: the premise");
        test_support::click(cx, ask);
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"), "{ask}");
        assert_eq!(test_support::label(cx, stop), None, "{ask}: the premise");
        test_support::keys(cx, "escape");
        assert!(!test_support::drawn(cx, "prompt-confirm"), "{ask}");
        assert_eq!(focused_id(cx).as_deref(), Some(stop), "{ask}");
        assert_eq!(
            test_support::label(cx, stop).as_deref(),
            Some("Trashed checkouts"),
            "{ask}"
        );
    }
}

/// Why this matters: dismissing an open question without answering it (the footer's Close, the header's close, or
/// Escape outside the question, each of which the dialog spends on the question first) is closing it too, so it must
/// return focus where it was before the question opened (R-DK175, R-SD38R) and not to the asking button the macOS click
/// never focused. Specified, under the macOS click rule: with focus on the footer's Close, the global question
/// dismissed by the header's close and build-box's dismissed by the footer's Close each keep the dialog open, take the
/// band away and leave focus on the footer's Close; with focus on the header's close, the global question dismissed by
/// Escape after Tab took focus out of it to the footer's Close returns focus to the header's close.
#[gpui::test]
fn under_the_macos_click_rule_dismissing_a_question_returns_focus_where_it_was_before_the_press(
    cx: &mut TestAppContext,
) {
    let (_helm, _, cx) = opened(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise"
    );

    test_support::click(cx, "trash-delete-all");
    assert!(cx.debug_bounds("trash-global-confirmation").is_some());
    test_support::click(cx, "checkout-trash-dialog-close");
    assert!(
        test_support::any_open(cx),
        "the header's close dismissed only the question"
    );
    assert!(cx.debug_bounds("trash-global-confirmation").is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));

    test_support::click(cx, "trash-host-delete-2");
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_some());
    test_support::click(cx, "trash-close");
    assert!(
        test_support::any_open(cx),
        "Close dismissed only the question"
    );
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));

    // From the footer's Close, Tab goes to Delete all and then round to the header's close (R-D9SQ8).
    test_support::keys(cx, "tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-close"),
        "the premise: focus is on the header's close"
    );
    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise: focus left the question for the footer's Close"
    );
    test_support::keys(cx, "escape");
    assert!(
        test_support::any_open(cx),
        "Escape dismissed only the question"
    );
    assert!(cx.debug_bounds("trash-global-confirmation").is_none());
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-close")
    );
}

/// Why this matters: the other Delete all buttons stay available while a question is open, and pressing one asks its
/// own question in place of the open one. Under the macOS click rule the press starts with focus on the open
/// question's answer, which goes with the replaced question, so the new question must carry the replaced one's return
/// target forward; a control the user moved to before pressing (Tab) is a new place to return to. Specified, under the
/// macOS click rule with focus on the footer's Close: the global question replaced by build-box's, which then has
/// focus on its Delete permanently, returns focus to Close on Escape; the global question replaced by itself (Delete
/// all pressed again) does the same; and the global question left by Tab for the header's close, then replaced by
/// build-box's, returns focus to the header's close on Escape.
#[gpui::test]
fn under_the_macos_click_rule_a_replacing_question_keeps_where_focus_was_before_the_first(
    cx: &mut TestAppContext,
) {
    let (_helm, _, cx) = opened(cx);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise"
    );

    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::click(cx, "trash-host-delete-2");
    assert!(
        cx.debug_bounds("trash-host-confirmation-2").is_some()
            && cx.debug_bounds("trash-global-confirmation").is_none(),
        "the premise: build-box's question replaced the global one"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));

    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    // The replacing question draws the same element ids, so only the focused handle tells it from the first.
    let first = cx.update(|window, cx| window.focused(cx));
    test_support::click(cx, "trash-delete-all");
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the global question is drawn"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    let second = cx.update(|window, cx| window.focused(cx));
    assert!(
        first.is_some() && second.is_some() && first != second,
        "the premise: a new question replaced the first, and its own answer holds focus"
    );
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));

    test_support::click(cx, "trash-delete-all");
    // From the global question's answer, Tab goes to the footer's Close, Delete all, then round to the header's close.
    test_support::keys(cx, "tab tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-close"),
        "the premise: focus left the question for the header's close"
    );
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the global question is still open"
    );
    test_support::click(cx, "trash-host-delete-2");
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_some());
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx));
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("checkout-trash-dialog-close")
    );
}

/// Why this matters: where the asking button itself held focus (it was reached by keyboard and pressed with Enter),
/// that button is where focus was before the question opened, and closing the question must return there (R-DK175,
/// R-SD38R). Specified: with Delete all focused by Tab and pressed with Enter, the
/// global question opens on Delete permanently and Escape returns focus to Delete all; with the local host's "Delete
/// all on" focused by Tab and pressed with Enter, a click on its question's Cancel returns focus to that button.
#[gpui::test]
fn keyboard_activation_returns_focus_to_the_asking_button(cx: &mut TestAppContext) {
    let (_helm, _, cx) = opened(cx);
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise"
    );
    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-delete-all"),
        "the premise"
    );
    test_support::keys(cx, "enter");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    assert!(cx.debug_bounds("trash-global-confirmation").is_some());
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));

    // From Delete all, Tab goes round to the header's close and then the first host's "Delete all on" (R-D9SQ8).
    test_support::keys(cx, "tab tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-host-delete-1"),
        "the premise"
    );
    test_support::keys(cx, "enter");
    assert!(cx.debug_bounds("trash-host-confirmation-1").is_some());
    test_support::click(cx, "prompt-cancel");
    assert!(cx.debug_bounds("trash-host-confirmation-1").is_none());
    assert_eq!(focused_id(cx).as_deref(), Some("trash-host-delete-1"));
}

/// Why this matters: the control focus is to return to can go while the question is open (its host leaves the
/// registry), and closing the question must then still keep focus inside Trash rather than drop it out of the dialog
/// (R-KR9GC). Specified: build-box's "Delete all on" holds focus (its own question asked with a click and cancelled);
/// under the macOS click rule, Delete all asks the global question, whose return target is build-box's button; the
/// registry then drops build-box, taking its card away while the global question stays open; Escape cancels the
/// question, the dialog stays open, and focus is on a control of the dialog with the invariants holding.
#[gpui::test]
fn cancelling_after_the_earlier_focus_has_gone_keeps_focus_inside_trash(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-host-delete-2");
    test_support::keys(cx, "escape");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-host-delete-2"),
        "the premise: build-box's button holds focus"
    );
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));

    drop_host(&mut helm, &[local(), down()], 2);
    test_support::settle(cx);
    assert!(
        node(&frame(cx), "trash-host-2").is_none(),
        "the premise: build-box's card is gone"
    );
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the global question is still open"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: Escape goes to the question, not to the dialog's dismissal"
    );
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx), "the dialog stays open");
    assert!(cx.debug_bounds("trash-global-confirmation").is_none());
    let focused = focused_id(cx);
    assert!(
        focused
            .as_deref()
            .is_some_and(|id| !id.starts_with("prompt-") && id != "trash-host-delete-2"),
        "focus is on a control still in the dialog, not {focused:?}"
    );
    test_support::check(cx);
}

/// Why this matters: the old dialog held still while its band asked: no entry could be deleted under the question, and
/// Close or Escape dismissed the band before the dialog, so a stray Escape never closed the dialog over an unanswered
/// question; and a host's question closing moves the rows back, which must pause the entries' Deletes as any move
/// does. Specified, under the default click rule, where a click focuses the button it presses (so that button is where
/// focus was before its question opened): with the global question open, past the settle pause, an entry's Delete is
/// unavailable and a press on it sends nothing; the footer's Close dismisses the question, keeps the dialog open and
/// returns focus to Delete all; the entries' Deletes stay unavailable for the settle pause that the closing started,
/// and then are available; with build-box's question open the header's close does the same, focus going back to its
/// "Delete all on"; with the global question open and focus moved off it to the footer's Close, Escape dismisses the
/// question, not the dialog, and focus goes back to Delete all; with no question open, Escape closes the dialog.
#[gpui::test]
fn an_open_question_holds_the_dialog_and_close_or_escape_dismisses_it_first(
    cx: &mut TestAppContext,
) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    test_support::advance(cx, SETTLE);
    assert!(!enabled(&frame(cx), "trash-entry-delete-1-a"), "held");
    test_support::click(cx, "trash-entry-delete-1-a");
    assert!(take(&mut helm).is_empty(), "the held Delete sent nothing");

    test_support::click(cx, "trash-close");
    assert!(
        test_support::any_open(cx),
        "Close dismissed only the question"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));
    assert!(cx.debug_bounds("trash-global-confirmation").is_none());
    assert!(
        !enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the closing restarted the settle pause"
    );
    test_support::advance(cx, SETTLE);
    assert!(enabled(&frame(cx), "trash-entry-delete-1-a"));

    test_support::click(cx, "trash-host-delete-2");
    test_support::click(cx, "checkout-trash-dialog-close");
    assert!(test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-host-delete-2"));
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_none());

    test_support::click(cx, "trash-delete-all");
    test_support::keys(cx, "tab");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("trash-close"),
        "the premise: focus left the question for the footer's Close"
    );
    test_support::keys(cx, "escape");
    assert!(
        test_support::any_open(cx),
        "Escape dismissed only the question"
    );
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));
    test_support::keys(cx, "escape");
    assert!(
        !test_support::any_open(cx),
        "with no question, Escape closes the dialog"
    );
}

/// Start `work` on `key` in the window's operation store and leave it unanswered, as other work of this window holds
/// the key the trash's guards read; its command is taken from the fake.
fn hold(helm: &mut FakeHelm, cx: &mut VisualTestContext, key: OpKey, work: Work) {
    cx.update(|_, cx| {
        let operations = session::current_operations(cx).unwrap();
        let path = ApiPath::api(&["work"]).unwrap();
        let command = Command::new(work, Method::Post, path, None, "POST /api/work");
        operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, |_, _| {}).unwrap();
        });
    });
    test_support::settle(cx);
    assert_eq!(take(helm).len(), 1, "the premise: the work went out");
}

/// Press the open question's Delete permanently and check what a refusal at the press must do: no delete is sent, the
/// dialog stays open, the question is gone (the prompt closes an inline question as its answer runs), and `reason` is
/// painted and named above the footer's actions.
fn confirm_refused(helm: &mut FakeHelm, cx: &mut VisualTestContext, reason: Refused) {
    let reason = reason.words();
    let reason = reason.as_str();
    test_support::click(cx, "prompt-confirm");
    assert!(deletes(&take(helm)).is_empty(), "nothing was sent");
    assert!(test_support::any_open(cx), "the dialog stays open");
    let nodes = frame(cx);
    assert!(
        node(&nodes, "prompt-confirm").is_none(),
        "the question is gone"
    );
    assert_eq!(label(&nodes, "trash-refusal"), reason);
    assert!(painted(&nodes, reason), "the reason is visible");
}

/// Why this matters: a confirmation authorizes only what its question showed, on the connection the host had then
/// (R-HYK37: confirmations freeze "observed host incarnations"), and a refusal at the press must neither close the
/// dialog over a delete that never went out nor leave the press silent (R-0GZCQ). Specified: with build-box's question
/// open, the helm reports build-box on a new connection; Delete permanently then sends no delete, the dialog stays
/// open, its question and band are gone, and the old dispatch's "The host connection changed" reason shows; once
/// build-box is read again, asking again takes the reason away.
#[gpui::test]
fn a_confirmation_on_a_reconnected_host_sends_nothing_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-host-delete-2");
    assert!(
        cx.debug_bounds("trash-host-confirmation-2").is_some(),
        "the premise: build-box's question is open"
    );
    let mut reconnected = remote();
    reconnected.incarnation = 2;
    push_hosts(&mut helm, &[local(), reconnected, down()]);
    test_support::settle(cx);
    let reread = take(&mut helm);
    confirm_refused(&mut helm, cx, Refused::Connection);
    assert!(cx.debug_bounds("trash-host-confirmation-2").is_none());

    answer(
        &mut helm,
        &reread,
        |host| (200, archives(host)),
        |_| (500, Value::Null),
    );
    test_support::advance(cx, SETTLE);
    test_support::click(cx, "trash-host-delete-2");
    let nodes = frame(cx);
    assert!(
        node(&nodes, "trash-confirm-checkouts").is_some(),
        "the premise: asked again"
    );
    assert!(
        node(&nodes, "trash-refusal").is_none(),
        "the new question took the reason away"
    );
}

/// Why this matters: the trash allows one delete of its own at a time (R-1BFZ9: "the trash control prevents its own
/// overlapping deletes"), and a question already open when one starts must not send a second; the old band's answer was
/// unavailable then, while an answered question here must say why it did nothing. Specified: with the global question
/// open, a trash delete of this window's starts on the local host's trash key; Delete permanently sends nothing, keeps
/// the dialog open, and shows the busy reason ("Not deleted: another operation was in progress").
#[gpui::test]
fn a_confirmation_while_another_trash_delete_runs_sends_nothing_and_says_why(
    cx: &mut TestAppContext,
) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    hold(&mut helm, cx, OpKey::trash("1"), Work::TrashDelete);
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the question outlived the work's start"
    );
    confirm_refused(&mut helm, cx, Refused::Busy);
}

/// Why this matters: R-D4W55 puts bulk cleanup under the hosts' operation guards, so a confirmation must not clean a
/// host whose own key other work holds (its removal, say), and the press must say why. Specified: with build-box's
/// question open, other work starts on build-box's own key; Delete permanently sends nothing, keeps the dialog open,
/// and shows the busy reason. Asking about a row on another host clears that reason before confirmation.
#[gpui::test]
fn a_confirmation_while_its_host_is_busy_sends_nothing_and_says_why(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-host-delete-2");
    hold(&mut helm, cx, OpKey::host("2"), Work::Save);
    assert!(
        cx.debug_bounds("trash-host-confirmation-2").is_some(),
        "the premise: the question outlived the work's start"
    );
    confirm_refused(&mut helm, cx, Refused::Busy);

    test_support::advance(cx, SETTLE);
    assert!(
        enabled(&frame(cx), "trash-entry-delete-1-a"),
        "the premise: the local host's entry can be deleted"
    );
    assert!(
        node(&frame(cx), "trash-refusal").is_some(),
        "the premise: the reason outlived the pause"
    );
    test_support::click(cx, "trash-entry-delete-1-a");
    assert!(
        node(&frame(cx), "trash-refusal").is_none(),
        "asking cleared the refusal"
    );
    test_support::click(cx, "prompt-confirm");
    assert_eq!(
        deletes(&take(&mut helm)).len(),
        1,
        "the entry's delete went out"
    );
}

/// Why this matters: cleanup must not act on a registry the helm could not read (the old "single trash delete requires
/// settled listings and a healthy host refresh"), also from a question asked before the registry failed, and the press
/// must say why. Specified: with the global question open, the registry fails; Delete permanently sends nothing, keeps
/// the dialog open, and shows the old dispatch's "The host connection changed" reason.
#[gpui::test]
fn a_confirmation_while_the_registry_is_unreadable_sends_nothing_and_says_why(
    cx: &mut TestAppContext,
) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    push_registry_failure(&mut helm, &["1", "2", "3"]);
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(
        node(&nodes, "trash-hosts-error").is_some(),
        "the premise: the registry is unreadable"
    );
    assert!(
        cx.debug_bounds("trash-global-confirmation").is_some(),
        "the premise: the question outlived the failure"
    );
    confirm_refused(&mut helm, cx, Refused::Connection);
}

/// A local refusal replaces the global question without leaving either answer to scroll it from. Plain Tab in
/// either direction must reach the message between the archive list and Close, even on a Mac that skips buttons.
/// End must reveal the last line without moving focus, and the next button must still close Trash.
#[test]
fn a_local_refusal_can_be_read_from_the_keyboard() {
    const STOP: &str = "checkout-trash-dialog-notices-stop";
    for (reach, next, activate) in [
        (focus::TabReach::EveryControl, "tab", "enter"),
        (focus::TabReach::TextFieldsAndPopups, "alt-tab", "space"),
    ] {
        crate::launcher::view_tests::with_real_text_system(|cx| {
            let (mut helm, _, cx) = opened(cx);
            test_support::click(cx, "trash-delete-all");
            push_registry_failure(&mut helm, &["1", "2", "3"]);
            test_support::settle(cx);
            assert!(node(&frame(cx), "trash-hosts-error").is_some());
            confirm_refused(&mut helm, cx, Refused::Connection);
            tab_to(cx, "trash-close");
            test_support::follow(cx, &Rc::new(Cell::new(reach)));

            // The refusal has fixed wording. Go below the app's minimum width to make it wrap past the cap.
            cx.simulate_resize(size(px(174.), px(350.)));
            test_support::settle(cx);
            assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
            assert_eq!(
                test_support::label(cx, STOP).as_deref(),
                Some("Dialog messages")
            );
            test_support::keys(cx, "shift-tab");
            assert_eq!(focused_id(cx).as_deref(), Some(STOP));
            test_support::keys(cx, "shift-tab");
            assert_eq!(
                focused_id(cx).as_deref(),
                Some("checkout-trash-dialog-body-stop")
            );
            test_support::keys(cx, "tab");
            assert_eq!(focused_id(cx).as_deref(), Some(STOP));

            test_support::keys(cx, "home");
            let nodes = frame(cx);
            let start = node(&nodes, "trash-refusal").expect("the refusal");
            assert_eq!(start.visible_bounds.top(), start.bounds.top());
            assert!(
                start.visible_bounds.bottom() < start.bounds.bottom(),
                "the last line must start clipped"
            );
            test_support::keys(cx, "end");
            let nodes = frame(cx);
            let end = node(&nodes, "trash-refusal").expect("the refusal");
            assert!(end.bounds.top() < start.bounds.top());
            assert_eq!(end.visible_bounds.bottom(), end.bounds.bottom());
            assert_eq!(focused_id(cx).as_deref(), Some(STOP));

            test_support::keys(cx, next);
            assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
            let nodes = frame(cx);
            let close = node(&nodes, "trash-close").expect("footer Close");
            assert_eq!(close.visible_bounds, close.bounds);
            test_support::keys(cx, activate);
            assert!(!test_support::any_open(cx));
        });
    }
}

/// Why this matters: Delete all can become unavailable while its question is up, and when it was where focus was before
/// the question opened (here the default click rule focused it), a cancelled question returns focus to it; a button
/// that could not take focus then would drop the keyboard user out of the dialog (the old app fell back to Close for
/// this). Specified: with the global question open, a pushed trash epoch sends a read of the local host, which makes
/// Delete all unavailable; Escape then cancels the question and focus is on Delete all, drawn busy, and stays there
/// once the read is answered and Delete all is available again.
#[gpui::test]
fn cancelling_returns_focus_to_delete_all_while_it_is_unavailable(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    test_support::click(cx, "trash-delete-all");
    assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    let nodes = frame(cx);
    assert!(
        enabled(&nodes, "trash-delete-all") && !pressable(&nodes, "trash-delete-all"),
        "the premise: the re-read left Delete all busy"
    );
    test_support::keys(cx, "escape");
    assert!(test_support::any_open(cx));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));
    answer_reads(&mut helm, archives);
    test_support::advance(cx, SETTLE);
    assert!(pressable(&frame(cx), "trash-delete-all"));
    assert_eq!(focused_id(cx).as_deref(), Some("trash-delete-all"));
}

/// The local host with one checkout whose removal failed, so its button reads Retry, and `build-box`'s one.
fn one_stuck(host: i64) -> Value {
    if host != 1 {
        return archives(host);
    }
    let mut stuck = checkout("a", Some(4096));
    stuck["stuck"] = json!({ "reason": "Permission denied", "at": 1_794_591_715_i64 });
    listing(&[stuck], false)
}

/// [`opened`] with `listings` for the hosts, under the macOS click rule, and focus moved by Tab from the footer's Close
/// to `control` in the archive list. The question tests below start with focus on a Trash button that is not the one
/// they click, which only that click rule leaves in place.
fn opened_on<'a>(
    cx: &'a mut TestAppContext,
    listings: fn(i64) -> Value,
    control: &'static str,
) -> (FakeHelm, &'a mut VisualTestContext) {
    let (mut helm, _, cx) = open_button(
        cx,
        vec![crate::hosts::tests::hosts(&[local(), remote(), down()])],
    );
    answer_reads(&mut helm, listings);
    test_support::settle(cx);
    test_support::click(cx, BUTTON_ID);
    answer_reads(&mut helm, listings);
    test_support::advance(cx, SETTLE);
    cx.update(|_, cx| focus::set_click_focuses_controls(false, cx));
    tab_to(cx, control);
    (helm, cx)
}

/// Allow up to twelve Tabs from the footer, enough to reach the ninth row in the scrolling fixture.
fn tab_to(cx: &mut VisualTestContext, control: &str) {
    for _ in 0..12 {
        if focused_id(cx).as_deref() == Some(control) {
            return;
        }
        test_support::keys(cx, "tab");
    }
    assert_eq!(focused_id(cx).as_deref(), Some(control), "after 12 Tabs");
}

/// Why this matters: an entry's Delete is unavailable while a question is open and for the settle pause after it
/// closes. When it was the control in use before the question, focus used to land elsewhere on closing and then jump
/// onto it as the pause ended, so an Enter meant for the other control deleted a folder for good (R-SD38R, R-DK175).
/// Specified, under the macOS click rule, for an entry's Delete and for a failed one's Retry: with focus on it, a
/// question (Delete all's, or another host's) closed by Escape, by a click on Cancel, or by Escape after Tab took focus
/// to the footer's Close returns focus to the entry's button at once, which ignores Enter until the pause ends; the end
/// of the pause moves nothing, and nothing was deleted.
#[gpui::test]
fn closing_a_question_returns_focus_at_once_to_an_entrys_paused_button(cx: &mut TestAppContext) {
    for (listings, words) in [
        (
            archives as fn(i64) -> Value,
            "Delete a-20261113T174055Z permanently",
        ),
        (one_stuck, "Retry cleanup of a-20261113T174055Z"),
    ] {
        let entry = "trash-entry-delete-1-a";
        let (mut helm, cx) = opened_on(cx, listings, entry);
        assert_eq!(label(&frame(cx), entry), words, "the premise");
        for asking in ["trash-delete-all", "trash-host-delete-2"] {
            for close in ["escape", "cancel", "tab escape"] {
                let case = format!("{words}, {asking}, {close}");
                test_support::click(cx, asking);
                assert_eq!(
                    focused_id(cx).as_deref(),
                    Some("prompt-confirm"),
                    "the premise: {case}"
                );
                match close {
                    "cancel" => test_support::click(cx, "prompt-cancel"),
                    "tab escape" => {
                        tab_to(cx, "trash-close");
                        test_support::keys(cx, "escape");
                    }
                    _ => test_support::keys(cx, "escape"),
                }
                assert!(!test_support::drawn(cx, "prompt-confirm"), "{case}");
                assert_eq!(focused_id(cx).as_deref(), Some(entry), "{case}");
                assert!(!pressable(&frame(cx), entry), "{case}: paused");
                test_support::keys(cx, "enter");
                test_support::advance(cx, SETTLE);
                assert!(
                    !test_support::drawn(cx, "prompt-confirm"),
                    "{case}: paused Enter"
                );
                assert_eq!(focused_id(cx).as_deref(), Some(entry), "{case}");
                assert!(pressable(&frame(cx), entry), "{case}: the pause ended");
            }
        }
        assert!(take(&mut helm).is_empty(), "{words}: nothing was deleted");
    }
}

/// Why this matters: the settle pause ends by itself, possibly just as the user presses a key.
/// A press may act only on a button its user was shown (R-G9KB0), also now that the button can hold focus
/// through the pause. Specified, for Delete and for Retry: with focus back on the entry's button after a cancelled
/// question, Enter and a click sent after the pause ended but before a frame showing the button available was presented
/// open no question, then or once it is presented. A new click and confirmation send one delete.
#[gpui::test]
fn an_entrys_button_ignores_presses_until_it_was_presented_available(cx: &mut TestAppContext) {
    let entry = "trash-entry-delete-1-a";
    for listings in [archives as fn(i64) -> Value, one_stuck] {
        let (mut helm, cx) = opened_on(cx, listings, entry);
        test_support::click(cx, "trash-delete-all");
        test_support::keys(cx, "escape");
        test_support::advance(cx, SETTLE);
        assert!(
            pressable(&frame(cx), entry) && focused_id(cx).as_deref() == Some(entry),
            "the premise: the button is drawn available and has focus"
        );
        // Raw input: the shared helpers would present the frame first.
        cx.simulate_keystrokes("enter");
        let at = test_support::center(cx, entry);
        cx.simulate_click(at, gpui::Modifiers::none());
        assert!(
            take(&mut helm).is_empty(),
            "the button was not presented yet"
        );
        test_support::show_next_frame(cx);
        assert!(take(&mut helm).is_empty(), "the early presses are dropped");
        assert!(!test_support::drawn(cx, "prompt-confirm"));
        delete_entry(cx, entry);
        let (_, body) = one_delete(&mut helm);
        assert_eq!(body["ids"], json!(["a"]));
    }
}

/// Why this matters: a host's "Delete all on" that did not ask can also be where focus was, and a re-read under the
/// question makes it unavailable. Closing the question must still return focus there at once (R-SD38R, R-DK175), and
/// must not lose it again when the settle pause ends before the read does. Specified, under the macOS click rule with
/// focus on the local host's button: Delete all's question, and build-box's, closed by Escape while the local host is
/// being read again returns focus to that button, which cannot be pressed; it keeps focus past the settle pause, and is
/// available, still focused, once the read is answered.
#[gpui::test]
fn closing_a_question_returns_focus_to_a_host_button_that_did_not_ask(cx: &mut TestAppContext) {
    let button = "trash-host-delete-1";
    let (mut helm, cx) = opened_on(cx, archives, button);
    for (at, asking) in ["trash-delete-all", "trash-host-delete-2"]
        .into_iter()
        .enumerate()
    {
        test_support::click(cx, asking);
        push_hosts(
            &mut helm,
            &[epoch(local(), at as u64 + 1), remote(), down()],
        );
        test_support::settle(cx);
        assert!(
            !pressable(&frame(cx), button),
            "the premise: the re-read makes the button unavailable"
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        test_support::keys(cx, "escape");
        assert_eq!(focused_id(cx).as_deref(), Some(button), "{asking}");
        test_support::advance(cx, SETTLE);
        assert!(!pressable(&frame(cx), button), "{asking}: still being read");
        assert_eq!(focused_id(cx).as_deref(), Some(button), "{asking}");
        answer_reads(&mut helm, archives);
        test_support::advance(cx, SETTLE);
        assert!(pressable(&frame(cx), button), "{asking}");
        assert_eq!(focused_id(cx).as_deref(), Some(button), "{asking}");
    }
}

/// Why this matters: the checkout whose button got focus back can turn out to be gone, and focus must then stay in the
/// dialog rather than drop out of it with the button (R-KR9GC). Specified: with a question cancelled while the local
/// host is being read, focus back on `a`'s button and the pause over, a listing without `a` takes the row away and
/// focus is on another control of the dialog, with nothing deleted.
#[gpui::test]
fn focus_stays_in_trash_when_the_entry_it_returned_to_goes(cx: &mut TestAppContext) {
    let entry = "trash-entry-delete-1-a";
    let (mut helm, cx) = opened_on(cx, archives, entry);
    test_support::click(cx, "trash-delete-all");
    push_hosts(&mut helm, &[epoch(local(), 1), remote(), down()]);
    test_support::settle(cx);
    test_support::keys(cx, "escape");
    test_support::advance(cx, SETTLE);
    assert!(
        focused_id(cx).as_deref() == Some(entry) && !pressable(&frame(cx), entry),
        "the premise: the unavailable button holds focus"
    );
    let reread = take(&mut helm);
    assert!(deletes(&reread).is_empty());
    answer(
        &mut helm,
        &reread,
        |_| (200, listing(&[checkout("b", None)], false)),
        |_| (500, Value::Null),
    );
    test_support::settle(cx);
    assert!(node(&frame(cx), entry).is_none(), "the row is gone");
    let focused = focused_id(cx);
    assert!(
        focused.as_deref().is_some_and(|id| id != entry),
        "focus is on a control still in the dialog, not {focused:?}"
    );
    test_support::advance(cx, SETTLE);
    assert!(take(&mut helm).is_empty(), "nothing was deleted");
}

/// Why this matters: the button kept able to take focus back must not stay that way for good, or the archive list would
/// keep a tab stop that does nothing in place of its own (R-A06TZ). Specified: with a question cancelled while the
/// local host is being read, focus back on that host's button and the pause over, Tab away from it leaves the button
/// out of the Tab order, and with the other host unavailable too the list has its own stop again.
#[gpui::test]
fn the_archive_list_gets_its_own_stop_back_once_focus_leaves_a_button_held_for_a_question(
    cx: &mut TestAppContext,
) {
    let button = "trash-host-delete-1";
    let (mut helm, cx) = opened_on(cx, archives, button);
    test_support::click(cx, "trash-delete-all");
    push_hosts(&mut helm, &[epoch(local(), 1), epoch(remote(), 1), down()]);
    test_support::settle(cx);
    test_support::keys(cx, "escape");
    test_support::advance(cx, SETTLE);
    assert!(
        focused_id(cx).as_deref() == Some(button) && !pressable(&frame(cx), button),
        "the premise: the unavailable button holds focus"
    );
    assert_eq!(
        test_support::label(cx, "checkout-trash-dialog-body-stop"),
        None,
        "the held button is the list's stop"
    );
    test_support::keys(cx, "tab");
    assert_eq!(focused_id(cx).as_deref(), Some("trash-close"));
    test_support::settle(cx);
    assert!(!enabled(&frame(cx), button), "let go");
    assert_eq!(
        test_support::label(cx, "checkout-trash-dialog-body-stop").as_deref(),
        Some("Trashed checkouts")
    );
}

/// The top edge of what was drawn under element id `id` in a fresh frame; fails when nothing was.
fn top(cx: &mut VisualTestContext, id: &str) -> Pixels {
    match node(&frame(cx), id) {
        Some(node) => node.bounds.top(),
        None => panic!("{id} was not drawn"),
    }
}

/// Why this matters: R-SD38R puts the global question in "its own bounded, keyboard-scrollable region directly above
/// the footer". Focus starts on Delete permanently, at the question's end, so once the question outgrows its region
/// the line naming what it deletes sits above view, and without the region's page keys a keyboard user would confirm a
/// deletion whose count and hosts they cannot read. The answer itself must give keyboard access to the warning.
///
/// Specified, in a window 400 pixels tall (shorter than the app's minimum, standing in for host names long enough to
/// make the question outgrow the region at any height), with the global question open: focus is on Delete permanently
/// and the question's first line starts above the region's top, scrolled there to show the answer; Home brings it to
/// the region's top or below; Page Down scrolls it back up, and End at least as far as focus had and on to the end,
/// where the question's band ends at the region's bottom; Page Up scrolls it back down; focus stays on Delete
/// permanently throughout, and the region draws no stop of its own while its answers can take focus.
///
/// Paging can also take the answer that holds focus out of view, and Enter used to delete everything in Trash from
/// there (R-G9KB0). Specified, in a window short enough for that: with Delete permanently scrolled wholly out of view
/// by Home, Enter sends nothing and brings it back whole, and so does Space; the next Space deletes on both hosts.
#[gpui::test]
fn page_keys_scroll_the_global_questions_region_from_its_focused_answer(cx: &mut TestAppContext) {
    let (mut helm, _, cx) = opened(cx);
    cx.simulate_resize(size(px(720.), px(400.)));
    test_support::settle(cx);
    test_support::click(cx, "trash-delete-all");
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "the premise: Delete permanently holds focus"
    );
    let region = top(cx, "checkout-trash-dialog-notices");
    let revealed = top(cx, "trash-confirm-checkouts");
    assert!(
        revealed < region,
        "the premise: the question outgrows its region, scrolled to show its answer: {revealed:?} above {region:?}"
    );

    test_support::keys(cx, "home");
    let start = top(cx, "trash-confirm-checkouts");
    assert!(start >= region, "Home scrolled to the start: {start:?}");
    test_support::keys(cx, "pagedown");
    let paged = top(cx, "trash-confirm-checkouts");
    assert!(paged < start, "Page Down scrolled forward: {paged:?}");
    // The focus coordinator scrolls only far enough to show the answer, short of the band's padding under it, so
    // End's end is the band's bottom meeting the region's, not where focus left the question.
    test_support::keys(cx, "end");
    assert!(
        top(cx, "trash-confirm-checkouts") <= revealed,
        "End scrolled at least as far as focus had"
    );
    // By debug selector, which the band has and the driver record does not carry.
    assert_eq!(
        test_support::bounds(cx, "trash-global-confirmation").bottom(),
        test_support::bounds(cx, "checkout-trash-dialog-notices").bottom(),
        "End scrolled to the end: the band's bottom meets the region's"
    );
    let ended = top(cx, "trash-confirm-checkouts");
    test_support::keys(cx, "pageup");
    let back = top(cx, "trash-confirm-checkouts");
    assert!(
        back > ended,
        "Page Up scrolled back: {back:?} below {ended:?}"
    );
    assert_eq!(
        focused_id(cx).as_deref(),
        Some("prompt-confirm"),
        "focus stayed on the answer"
    );
    assert_eq!(
        test_support::label(cx, "checkout-trash-dialog-notices-stop"),
        None,
        "and the region is no stop while its answers can take focus"
    );

    cx.simulate_resize(size(px(720.), px(260.)));
    test_support::settle(cx);
    take(&mut helm);
    let answer = |cx: &mut VisualTestContext| {
        node(&frame(cx), "prompt-confirm")
            .expect("the answer stays drawn")
            .clone()
    };
    for key in ["enter", "space"] {
        test_support::keys(cx, "home");
        let hidden = answer(cx);
        assert!(
            hidden.visible_bounds.is_empty(),
            "the premise: Home scrolled the answer out of view: {:?}",
            hidden.visible_bounds
        );
        assert_eq!(focused_id(cx).as_deref(), Some("prompt-confirm"));
        test_support::keys(cx, key);
        assert_eq!(
            deletes(&take(&mut helm)),
            [],
            "{key} on an answer out of view deletes nothing"
        );
        let back = answer(cx);
        assert_eq!(
            back.visible_bounds, back.bounds,
            "{key} brought the whole answer back into view"
        );
    }
    test_support::keys(cx, "space");
    let hosts: Vec<_> = deletes(&take(&mut helm))
        .into_iter()
        .map(|(host, _)| host)
        .collect();
    assert_eq!(hosts, [1, 2], "the next press deletes, on each host");
}

// ---- Fonts, with the real text system ------------------------------------------------------------------------------

/// How wide `cx`'s text system lays out `text` on one line at `size` pixels, in the interface face up to byte
/// `mono_from` and in the monospace face from there on.
fn shaped_width(cx: &mut HeadlessAppContext, text: &str, mono_from: usize, size: f32) -> f32 {
    cx.update(|cx| {
        let shaper = WindowTextSystem::new(cx.text_system().clone());
        let run = |family: &'static str, len: usize| {
            TextStyle {
                font_family: family.into(),
                ..TextStyle::default()
            }
            .to_run(len)
        };
        let runs: Vec<_> = [
            (assets::UI_FONT, mono_from),
            (assets::TERMINAL_FONT, text.len() - mono_from),
        ]
        .into_iter()
        .filter(|(_, len)| *len > 0)
        .map(|(family, len)| run(family, len))
        .collect();
        let line = shaper.shape_line(text.to_owned().into(), px(size), &runs, None);
        f32::from(line.width)
    })
}

/// The old `interface-fonts.spec.ts` case "archive metadata keeps labels in Inter and only known timestamps in mono":
/// the old stylesheet drew a known archive time as a technical value, in the monospace face, and every word around it
/// in the interface face, so the time reads apart from its label and its digits line up from entry to entry. The test
/// text system gives every face the same widths, so this lays the dialog out with the real one and the bundled fonts
/// in a headless app. Specified, in UTC, with the local host's archives `a`, archived at 2026-11-13 17:40:55, and `b`,
/// whose archive time is unknown: a's line paints "Archived 2026-11-13 17:40" as wide as "Archived " in the interface
/// face followed by the time in the monospace face, and b's paints "Archive time unknown" as wide as the interface face
/// draws it, each within half a pixel, where drawing a's time, or b's words, in the other face would put the line at
/// least a pixel off (the premise).
#[test]
fn a_known_archive_time_alone_is_drawn_in_the_monospace_face() {
    let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
        assets::UI_FONT,
    ));
    let mut cx = HeadlessAppContext::with_asset_source(text_system, Arc::new(assets::Assets));
    cx.update(bootstrap::install).unwrap();
    cx.update(|cx| local_time::pin(0, cx));
    let (mut helm, handle, events) = FakeHelm::new();
    let _connection = cx.update(|cx| session::start(handle, events, None, cx));
    helm.connect(vec![crate::hosts::tests::hosts(&[local()])]);
    cx.run_until_parked();
    let made = Rc::new(RefCell::new(None));
    let keep = made.clone();
    let window = cx
        .open_window(size(px(1000.), px(800.)), move |window, cx| {
            let harness = cx.new(|cx| Harness::new(window, cx));
            *keep.borrow_mut() = Some(harness.read(cx).button.clone());
            cx.new(|cx| Root::new(harness, window, cx))
        })
        .unwrap();
    let mut unknown = checkout("b", Some(1024));
    unknown["archived_at"] = Value::Null;
    let archives = move |_: i64| listing(&[checkout("a", Some(4096)), unknown.clone()], false);
    answer_reads(&mut helm, &archives);
    cx.run_until_parked();
    let button = made
        .borrow()
        .clone()
        .expect("the premise: the button was made");
    cx.update_window(window.into(), |_, window, cx| {
        let mark = Mark::take(cx);
        button.update(cx, |button, cx| {
            button.open(focus::ReturnTo::Opener, &mark, window, cx);
        });
    })
    .unwrap();
    cx.run_until_parked();
    answer_reads(&mut helm, &archives);
    cx.run_until_parked();
    let nodes = cx
        .update_window(window.into(), |_, window, cx| {
            window.set_driver_enabled(true);
            // Twice, as the sidebar's real-layout tests draw, so the record is of a frame that follows a drawn one.
            window.draw(cx).clear(cx);
            window.draw(cx).clear(cx);
            window.driver_nodes().to_vec()
        })
        .unwrap();

    for (words, mono_at) in [
        ("Trashed 2026-11-13 17:40", Some("2026")),
        ("Trashed time unknown", None),
    ] {
        let lines: Vec<&DriverText> = nodes
            .iter()
            .flat_map(|node| node.texts.iter())
            .filter(|line| painted_words(&line.text) == words)
            .collect();
        let [line] = lines[..] else {
            panic!("{words:?} is painted on one line: {lines:?}");
        };
        let drawn_text = line.text.to_string();
        // The line as drawn, isolates included, shaped as it should be and as it should not: a known time in the
        // monospace face after words in the interface face, or the whole line in one face.
        let mono_from = mono_at.map_or(drawn_text.len(), |at| {
            drawn_text.find(at).expect("the time is in the line")
        });
        let right = shaped_width(&mut cx, &drawn_text, mono_from, SMALL);
        let wrong = match mono_at {
            Some(_) => shaped_width(&mut cx, &drawn_text, drawn_text.len(), SMALL),
            None => shaped_width(&mut cx, &drawn_text, 0, SMALL),
        };
        assert!(
            (right - wrong).abs() >= 1.,
            "premise: the faces draw {words:?} apart ({right} and {wrong})"
        );
        let drawn = f32::from(line.bounds.size.width);
        assert!(
            (drawn - right).abs() < 0.5,
            "{words:?} is {drawn} wide; its faces would draw it {right}, the other face {wrong}"
        );
    }
}
