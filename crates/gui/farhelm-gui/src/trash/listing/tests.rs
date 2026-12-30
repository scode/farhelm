//! Tests of the trash rules that need no window: totals and their wording, which checkout an entry's Delete may clean,
//! what a delete's answer does to the kept listing and refusals, and the button's summary and help.

use std::rc::Rc;

use farhelm_proto::{
    ArchivedCheckout, CheckoutTrashDeleted, CheckoutTrashIssue, CheckoutTrashStuck,
};

use super::*;

/// A checkout `id` taking `bytes`, in `/work/.farhelm-trash`.
fn archive(id: &str, bytes: Option<u64>) -> ArchivedCheckout {
    ArchivedCheckout {
        id: id.into(),
        name: id.into(),
        repository: "acme/web".into(),
        path: format!("/work/.farhelm-trash/{id}"),
        archived_at: None,
        bytes,
        removing: false,
        stuck: None,
    }
}

/// A diagnostic the host could not check, for record `id`.
fn unchecked(id: &str) -> CheckoutTrashIssue {
    CheckoutTrashIssue {
        id: id.into(),
        path: "/work/.farhelm-trash/unreadable".into(),
        message: "could not check ownership".into(),
    }
}

/// A connected host `id`, named `name`, whose settled listing is `listing`.
fn shown(id: i64, name: &str, listing: CheckoutTrashListing) -> HostSnapshot {
    HostSnapshot {
        id,
        name: HostText::from_host(name),
        incarnation: 1,
        connected: true,
        listing: Some(Ok(Rc::new(listing))),
        pending: false,
        removing: false,
        deleting: false,
        in_flight_ids: HashSet::new(),
        notice_error: None,
        notices: Vec::new(),
        busy: false,
    }
}

/// Only a measured checkout can contribute to a partial sum, even if the
/// measurement was zero. Repeated diagnostics describe one unchecked entry
/// and make the total incomplete even when there are no checkouts to count.
#[test]
fn totals_qualify_unchecked_entries_and_partial_sizes() {
    let cases = [
        (vec![], vec![], "0 checkouts", "0 B"),
        (vec![archive("a", Some(0))], vec![], "1 checkout", "0 B"),
        (
            vec![],
            vec![unchecked("u"), unchecked("u")],
            "0 checkouts · 1 unchecked entry",
            "Size unknown",
        ),
        (
            vec![archive("a", Some(4096))],
            vec![unchecked("u"), unchecked("v")],
            "1 checkout · 2 unchecked entries",
            "4.0 KiB measured · partial",
        ),
        (
            vec![archive("a", None)],
            vec![],
            "1 checkout",
            "Size unknown",
        ),
        (
            vec![archive("a", Some(0)), archive("b", None)],
            vec![],
            "2 checkouts",
            "0 B measured · partial",
        ),
        (
            vec![archive("a", Some(4096)), archive("b", Some(48_234_496))],
            vec![],
            "2 checkouts",
            "46.0 MiB",
        ),
    ];
    for (checkouts, issues, count, size) in cases {
        let found = totals(&CheckoutTrashListing {
            checkouts,
            issues,
            ..CheckoutTrashListing::default()
        });
        assert_eq!(found.count_label(), count);
        assert_eq!(space(found.bytes, found.partial), size);
    }
    assert_eq!(space(Some(512), false), "512 B");
}

/// An empty host beside an unread one contributes no measurement. A checkout
/// measured at zero, though, counts toward the total even if another host fails.
#[test]
fn reachable_totals_distinguish_empty_hosts_from_measured_zero() {
    let mut snapshot = Snapshot {
        hosts_known: true,
        hosts: vec![shown(1, "empty", CheckoutTrashListing::default())],
        ..Snapshot::default()
    };
    assert_eq!(snapshot.total(), (None, false));
    let mut other = shown(2, "remote", CheckoutTrashListing::default());
    other.pending = true;
    other.listing = None;
    snapshot.hosts.push(other);
    assert_eq!(snapshot.total(), (None, true));

    snapshot.hosts[1].pending = false;
    snapshot.hosts[1].listing = Some(Err(HostText::from_host("read failed")));
    snapshot.hosts.push(shown(
        3,
        "measured",
        CheckoutTrashListing {
            checkouts: vec![archive("a", Some(0))],
            ..CheckoutTrashListing::default()
        },
    ));
    assert_eq!(snapshot.total(), (Some(0), true));
}

/// Why this matters: the folders to copy work out of must each be named once. Specified: the folders are the distinct
/// parents of every checkout's and diagnostic's path, sorted. (The archive and failure times are the dialog's, in the
/// viewer's zone: `trash/dialog/tests.rs` and `rail_notices/tests.rs` pin them.)
#[test]
fn folders_are_each_parent_once() {
    let listing = CheckoutTrashListing {
        checkouts: vec![archive("a", None), archive("b", None)],
        issues: vec![unchecked("u")],
        ..CheckoutTrashListing::default()
    };
    assert_eq!(folders(&listing), ["/work/.farhelm-trash"]);
}

/// Why this matters: an entry's Delete removes a checkout permanently once its question is confirmed, so that question
/// must be about only the row pressed, and only while the host's guards hold (R-HVZFM: "unavailable under the same host-listing and operation
/// guards as bulk cleanup"), with the connection frozen so a reconnected host refuses it. Specified: a settled listing
/// selects the one checkout on its connection; a diagnostic-only record, an absent ID and a removing row select
/// nothing; a host being read, disconnected, busy with its own work or over the batch limit selects nothing.
#[test]
fn an_entry_delete_selects_one_listed_checkout_only_under_the_hosts_guards() {
    let mut removing = archive("removing", None);
    removing.removing = true;
    let host = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            checkouts: vec![archive("a", None), archive("b", None), removing],
            issues: vec![unchecked("u")],
            ..CheckoutTrashListing::default()
        },
    );
    assert_eq!(
        host.entry_target("a"),
        Some(Target {
            host: 2,
            incarnation: 1,
            ids: vec!["a".into()]
        })
    );
    for id in ["u", "absent", "removing"] {
        assert_eq!(host.entry_target(id), None, "{id}");
    }
    let refused: [fn(&mut HostSnapshot); 3] = [
        |host| host.pending = true,
        |host| host.connected = false,
        |host| host.busy = true,
    ];
    for refuse in refused {
        let mut guarded = host.clone();
        refuse(&mut guarded);
        assert_eq!(guarded.entry_target("a"), None);
    }
    let mut over = host.clone();
    if let Some(Ok(listing)) = over.listing.as_mut() {
        Rc::make_mut(listing)
            .checkouts
            .extend((0..MAX_SELECTION).map(|at| archive(&format!("extra-{at}"), None)));
    }
    assert_eq!(over.entry_target("a"), None, "over the batch limit");
}

/// A notice can outlive a failure, and a recheck can overlap removal. Retry now must
/// explain which guard applies and show progress only for the checkout being retried.
/// Only a current, capable listing showing it stuck can supply the row's own target.
#[test]
fn retry_needs_a_capable_listing_showing_the_checkout_stuck() {
    let mut stuck = archive("a", None);
    stuck.stuck = Some(CheckoutTrashStuck {
        reason: "Permission denied".into(),
        at: 1_794_591_900,
    });
    let host = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            checkouts: vec![stuck, archive("b", None)],
            reports_retired: true,
            ..Default::default()
        },
    );
    let Some(target) = host.entry_target("a") else {
        panic!("the stuck checkout must be eligible in Trash");
    };
    let ready = Snapshot {
        hosts_known: true,
        hosts: vec![host],
        ..Default::default()
    };
    // Each case starts with the same eligible row, so unrelated guards cannot
    // account for a refusal. Some cases deliberately exercise two guards at once.
    type Case = (&'static str, fn(&mut Snapshot), RetryState);
    let cases: &[Case] = &[
        ("ready", |_| {}, RetryState::Ready(target.clone())),
        (
            "host removing another checkout",
            |s| {
                s.hosts[0].removing = true;
                let listing = retry_listing(s);
                listing.removing = true;
                listing.checkouts[1].removing = true;
            },
            RetryState::Ready(target),
        ),
        (
            "unread registry",
            |s| s.hosts_known = false,
            RetryState::Checking,
        ),
        (
            "failed registry",
            |s| {
                s.hosts_known = false;
                s.hosts_error = Some(HostText::from_host("registry unavailable"));
            },
            RetryState::ReadFailed,
        ),
        (
            "removed host",
            |s| s.hosts.clear(),
            RetryState::Disconnected,
        ),
        (
            "disconnected",
            |s| {
                let host = &mut s.hosts[0];
                host.connected = false;
                host.pending = true;
                host.listing = None;
            },
            RetryState::Disconnected,
        ),
        (
            "awaiting delete reply",
            |s| {
                s.delete_in_flight = true;
                let host = &mut s.hosts[0];
                host.deleting = true;
                host.pending = true;
                host.in_flight_ids.insert("a".into());
            },
            RetryState::Retrying,
        ),
        (
            "rechecking removal",
            |s| {
                let host = &mut s.hosts[0];
                host.pending = true;
                host.removing = true;
                let listing = retry_listing(s);
                listing.removing = true;
                listing.checkouts[0].stuck = None;
                listing.checkouts[0].removing = true;
            },
            RetryState::Retrying,
        ),
        (
            "reading host",
            |s| s.hosts[0].pending = true,
            RetryState::Checking,
        ),
        (
            "no answer",
            |s| s.hosts[0].listing = None,
            RetryState::ReadFailed,
        ),
        (
            "failed host read",
            |s| {
                s.hosts[0].listing = Some(Err(HostText::from_host("read failed")));
            },
            RetryState::ReadFailed,
        ),
        (
            "older host",
            |s| {
                retry_listing(s).reports_retired = false;
            },
            RetryState::HostNeedsUpdate,
        ),
        (
            "over limit",
            |s| {
                retry_listing(s).issues = (0..MAX_SELECTION)
                    .map(|i| unchecked(&i.to_string()))
                    .collect();
            },
            RetryState::TooManyCheckouts,
        ),
        (
            "gone",
            |s| retry_listing(s).checkouts.clear(),
            RetryState::Unavailable,
        ),
        (
            "no longer stuck",
            |s| retry_listing(s).checkouts[0].stuck = None,
            RetryState::Unavailable,
        ),
        (
            "another checkout",
            |s| {
                s.delete_in_flight = true;
                s.hosts[0].deleting = true;
                s.hosts[0].in_flight_ids.insert("b".into());
            },
            RetryState::BusyOtherCleanup,
        ),
        (
            "host operation",
            |s| s.hosts[0].busy = true,
            RetryState::HostBusy,
        ),
    ];
    for (case, change, expected) in cases {
        let mut snapshot = ready.clone();
        change(&mut snapshot);
        assert_eq!(&snapshot.retry_state(2, "a"), expected, "{case}");
        let target = match expected {
            RetryState::Ready(target) => Some(target.clone()),
            _ => None,
        };
        assert_eq!(snapshot.retry_target(2, "a"), target, "{case}");
    }
}

/// Give one case its own copy of the listing shared with the eligible snapshot.
fn retry_listing(snapshot: &mut Snapshot) -> &mut CheckoutTrashListing {
    let Some(Ok(listing)) = &mut snapshot.hosts[0].listing else {
        panic!("expected a successful Trash listing");
    };
    Rc::make_mut(listing)
}

/// Why this matters: the bulk deletes freeze exactly what the user is shown, and Delete all must neither wait on a
/// host it cannot reach nor quietly leave out one it can (R-ADFJ2: "The global action skips unreachable hosts and
/// waits until every reachable host can be read"). Specified: a host's batch holds its checkouts' and its diagnostics'
/// IDs once each, on its connection, with its totals; Delete all takes one batch per reachable host holding something,
/// in registry order, skipping an unreachable host and an empty one; it offers nothing while the registry is unread,
/// while a reachable host is being read or is busy with its own work, or while one is over the batch limit.
#[test]
fn delete_all_batches_every_reachable_host_and_waits_on_any_unsettled_one() {
    let first = shown(
        1,
        "this machine",
        CheckoutTrashListing {
            checkouts: vec![archive("a", Some(1)), archive("u", None)],
            issues: vec![unchecked("u"), unchecked("v")],
            ..CheckoutTrashListing::default()
        },
    );
    let second = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            checkouts: vec![archive("c", Some(2))],
            ..CheckoutTrashListing::default()
        },
    );
    let mut gone = second.clone();
    gone.id = 3;
    gone.connected = false;
    let empty = shown(4, "spare", CheckoutTrashListing::default());
    let snapshot = Snapshot {
        hosts_known: true,
        hosts: vec![first, second, gone, empty],
        ..Snapshot::default()
    };
    let Some(batches) = snapshot.global_batches() else {
        panic!("every reachable host is settled");
    };
    let targets: Vec<(i64, Vec<String>)> = batches
        .iter()
        .map(|batch| (batch.target.host, batch.target.ids.clone()))
        .collect();
    assert_eq!(
        targets,
        [
            (1, vec!["a".into(), "u".into(), "v".into()]),
            (2, vec!["c".into()]),
        ]
    );
    assert_eq!(batches[0].totals.unchecked, 2);

    let waits: [fn(&mut Snapshot); 4] = [
        |snapshot| snapshot.hosts_known = false,
        |snapshot| snapshot.hosts[1].pending = true,
        |snapshot| snapshot.hosts[1].busy = true,
        |snapshot| {
            if let Some(Ok(listing)) = snapshot.hosts[1].listing.as_mut() {
                Rc::make_mut(listing)
                    .checkouts
                    .extend((0..MAX_SELECTION).map(|at| archive(&format!("extra-{at}"), None)));
            }
        },
    ];
    for (at, wait) in waits.into_iter().enumerate() {
        let mut waiting = snapshot.clone();
        wait(&mut waiting);
        assert!(waiting.global_batches().is_none(), "case {at}");
    }
}

/// Why this matters: a checkout the host is already removing needs no second delete. Sending it again counted it twice
/// in the question, and once its removal finished the host refused it, which Trash then showed as a failure (R-ADFJ2).
/// Specified: of a checkout being removed, one whose removal failed and an ordinary one, a host's batch holds the last
/// two, with their count and their size (complete, although the one left out was never measured). A host that is only
/// removing has no batch and doesn't hold up Delete all for the others, also while its own key is busy; when nothing
/// else is listed anywhere there is no Delete all. The batch limit still counts what is being removed.
#[test]
fn bulk_deletes_leave_out_what_is_already_being_removed() {
    let mut removing = archive("r", None);
    removing.removing = true;
    let mut stuck = archive("s", Some(4));
    stuck.stuck = Some(CheckoutTrashStuck {
        reason: "permission denied".into(),
        at: 1,
    });
    let host = |id, checkouts| {
        let listing = CheckoutTrashListing {
            checkouts,
            reports_retired: true,
            ..CheckoutTrashListing::default()
        };
        shown(id, "build-box", listing)
    };
    let mixed = host(1, vec![removing.clone(), stuck, archive("a", Some(2))]);
    let Some(batch) = mixed.batch() else {
        panic!("two checkouts can be deleted");
    };
    assert_eq!(batch.target.ids, ["s", "a"]);
    assert_eq!(
        batch.totals,
        Totals {
            count: 2,
            unchecked: 0,
            bytes: Some(6),
            partial: false
        }
    );

    let mut only_removing = host(2, vec![removing.clone()]);
    assert_eq!(only_removing.batch(), None);
    let all = |hosts: Vec<HostSnapshot>| {
        let snapshot = Snapshot {
            hosts_known: true,
            hosts,
            ..Snapshot::default()
        };
        snapshot.global_batches()
    };
    assert_eq!(all(vec![only_removing.clone()]), None, "nothing to take");
    for busy in [false, true] {
        only_removing.busy = busy;
        assert_eq!(
            all(vec![mixed.clone(), only_removing.clone()]),
            Some(vec![batch.clone()]),
            "busy: {busy}"
        );
    }

    let mut full = vec![archive("a", None)];
    full.extend((0..MAX_SELECTION).map(|at| ArchivedCheckout {
        id: format!("r-{at}"),
        ..removing.clone()
    }));
    assert_eq!(host(1, full).batch(), None, "over the batch limit");
}

/// Why this matters: a Trash question closes by itself on this answer, so anything short of proof that its targets are
/// gone must keep it open (R-2805S). Specified, for a question about `a` on one host: `a` unchecked or
/// being removed, a diagnostic about the whole host, a failed read, an unread host, a disconnected one and an unreadable
/// registry prove nothing; a settled listing with only another checkout does, and so does a host no longer registered.
#[test]
fn targets_are_gone_only_on_proof() {
    let gone = |hosts_known, hosts| {
        let snapshot = Snapshot {
            hosts_known,
            hosts,
            ..Snapshot::default()
        };
        snapshot.all_gone(&[Target {
            host: 1,
            incarnation: 1,
            ids: vec!["a".into()],
        }])
    };
    let listing = |checkouts, issues| CheckoutTrashListing {
        checkouts,
        issues,
        ..CheckoutTrashListing::default()
    };
    let other = shown(
        1,
        "build-box",
        listing(vec![archive("b", None)], Vec::new()),
    );
    assert!(gone(true, vec![other.clone()]), "only another checkout");
    assert!(gone(true, Vec::new()), "the host left");
    assert!(!gone(false, vec![other.clone()]), "no readable registry");
    let mut removing = archive("a", None);
    removing.removing = true;
    for kept in [
        listing(vec![removing], Vec::new()),
        listing(Vec::new(), vec![unchecked("a")]),
        listing(Vec::new(), vec![unchecked("")]),
    ] {
        assert!(
            !gone(true, vec![shown(1, "build-box", kept.clone())]),
            "{kept:?}"
        );
    }
    let failed = HostSnapshot {
        listing: Some(Err(HostText::from_host("timed out"))),
        ..other.clone()
    };
    let reading = HostSnapshot {
        pending: true,
        ..other.clone()
    };
    let disconnected = HostSnapshot {
        connected: false,
        listing: None,
        pending: true,
        ..other
    };
    for host in [failed, reading, disconnected] {
        assert!(!gone(true, vec![host.clone()]), "{host:?}");
    }
}

/// Why this matters: the question is the user's last look before work is lost for good, so it must name what goes,
/// where, and how much, and warn about unchecked entries (R-ADFJ2: "The question names the
/// confirmed hosts, the checkout count and size, and warns that uncommitted or unpushed work is permanently lost").
/// The checkouts of two hosts are counted together with their partial size and both hosts named, escaped, while
/// the unchecked entries name only the host that listed them. Both groups share one warning about lost work.
/// An unchecked-only batch still needs that warning even though no checkout has been verified yet.
#[test]
fn the_confirmation_names_counts_size_and_hosts_and_warns() {
    let host = |id: i64, name: &str, checkouts: Vec<ArchivedCheckout>, issues| Batch {
        target: Target {
            host: id,
            incarnation: 1,
            ids: Vec::new(),
        },
        name: HostText::from_host(name),
        totals: totals(&CheckoutTrashListing {
            checkouts,
            issues,
            ..CheckoutTrashListing::default()
        }),
    };
    let both = [
        host(
            1,
            "this machine",
            vec![archive("a", Some(1024))],
            vec![unchecked("u")],
        ),
        host(
            2,
            "build\u{202e}box",
            vec![archive("c", Some(1024))],
            Vec::new(),
        ),
    ];
    let words = |sentences: &[HostSentence]| -> Vec<String> {
        sentences
            .iter()
            .map(|line| line.accessible_name().to_string())
            .collect()
    };
    let mixed = confirmation_text(&both);
    let verify = "Farhelm deletes only folders it can verify. An unchecked entry may disappear from Trash \
                  while its folder stays on disk.";
    let loss = "Uncommitted or unpushed work in deleted folders is permanently lost.";
    assert_eq!(
        words(&mixed.lines),
        [
            "Delete 2 trashed checkouts (2.0 KiB measured · partial) on this machine, build<U+202E>box?",
            "Also try to delete 1 unchecked entry on this machine?",
            verify,
            loss,
        ]
    );
    assert_eq!(
        words(&mixed.help),
        [
            "Delete 2 checkouts.",
            &format!("Try to delete 1 unchecked entry. {verify}"),
            loss
        ]
    );
    let only_unchecked = [host(
        1,
        "this machine",
        Vec::new(),
        vec![unchecked("u"), unchecked("v")],
    )];
    let unchecked_only = confirmation_text(&only_unchecked);
    assert_eq!(
        words(&unchecked_only.lines),
        [
            "Try to delete 2 unchecked entries on this machine?",
            verify,
            loss,
        ]
    );
    assert_eq!(
        words(&unchecked_only.help),
        [
            format!("Try to delete 2 unchecked entries. {verify}"),
            loss.to_owned()
        ]
    );
}

/// Why this matters: a cleanup receipt is not proof the space is free (R-548ED: "the row stays marked removing until a
/// later listing confirms it gone"), while an older host hides accepted rows itself and keeps its existing
/// disappearance. Specified: on a capable host the accepted row stays, removing, with its failure cleared, and the host
/// reports removal (which starts the rechecks), its neighbour untouched; on an older host the row goes and nothing is
/// reported; either way the accepted ID's diagnostics go.
#[test]
fn an_accepted_delete_keeps_a_capable_hosts_row_removing_until_a_later_listing() {
    for capable in [true, false] {
        let mut stuck = archive("a", Some(1));
        stuck.stuck = Some(CheckoutTrashStuck {
            reason: "permission denied".into(),
            at: 1,
        });
        let mut state = HostTrash {
            incarnation: 1,
            listing: Some(Ok(Rc::new(CheckoutTrashListing {
                checkouts: vec![stuck, archive("b", Some(1))],
                issues: vec![unchecked("a")],
                reports_retired: capable,
                ..CheckoutTrashListing::default()
            }))),
            ..HostTrash::default()
        };
        accepted_cleanup(&mut state, &["a".into()]);
        let Some(Ok(listing)) = &state.listing else {
            panic!("the listing stays a listing");
        };
        assert!(listing.issues.is_empty(), "capable {capable}");
        if capable {
            assert_eq!(listing.checkouts.len(), 2);
            assert!(listing.checkouts[0].removing && listing.checkouts[0].stuck.is_none());
            assert!(!listing.checkouts[1].removing);
            assert!(state.removing && listing.removing);
        } else {
            assert_eq!(listing.checkouts.len(), 1);
            assert_eq!(listing.checkouts[0].id, "b");
            assert!(!state.removing);
        }
    }
}

/// Why this matters: R-WC0GZ keeps refusals visible on the next opening, and the old dialog never let one checkout's
/// answer settle another's refusal (its test "deleting another trash entry preserves an earlier refusal"). Specified: a
/// host's refusal for `a` is kept with its path; an unconfirmed answer for `b` is kept beside it; a cleanup report
/// removing `c` leaves both; a second unconfirmed answer for `b` replaces the first; a report removing `b` settles
/// `b`'s; a report refusing `a` anew replaces `a`'s with the new words.
#[test]
fn a_delete_answer_settles_only_its_own_checkouts_notices() {
    let mut notices = Vec::new();
    let refusal = |id: &str, words: &str| CheckoutTrashDeleted {
        removed: Vec::new(),
        issues: vec![CheckoutTrashIssue {
            id: id.into(),
            path: format!("/work/.farhelm-trash/{id}"),
            message: words.into(),
        }],
    };
    let removed = |id: &str| CheckoutTrashDeleted {
        removed: vec![id.into()],
        issues: Vec::new(),
    };
    record_outcome(
        &mut notices,
        &["a".into()],
        &Ok(refusal("a", "a session uses this archive")),
    );
    record_outcome(
        &mut notices,
        &["b".into()],
        &Err(HostText::from_host("the host timed out")),
    );
    record_outcome(&mut notices, &["c".into()], &Ok(removed("c")));
    let ids = |notices: &[Notice]| -> Vec<(String, bool)> {
        notices
            .iter()
            .map(|notice| (notice.ids.join(","), notice.unconfirmed))
            .collect()
    };
    assert_eq!(ids(&notices), [("a".into(), false), ("b".into(), true)]);
    assert_eq!(
        notices[0].path.as_ref().map(HostText::raw),
        Some("/work/.farhelm-trash/a")
    );
    record_outcome(
        &mut notices,
        &["b".into()],
        &Err(HostText::from_host("lost again")),
    );
    assert_eq!(ids(&notices), [("a".into(), false), ("b".into(), true)]);
    assert_eq!(notices[1].message.raw(), "lost again");
    record_outcome(&mut notices, &["b".into()], &Ok(removed("b")));
    assert_eq!(ids(&notices), [("a".into(), false)]);
    record_outcome(
        &mut notices,
        &["a".into()],
        &Ok(refusal("a", "still in use")),
    );
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].message.raw(), "still in use");
}

/// Why this matters: a bulk delete whose answer is lost may have freed any of its folders, so the dialog must say so
/// once, for all of them, until a later answer settles each (the old app kept one uncertain record per delete, and its
/// "trash batch issues survive reopening" cases). Specified: an unconfirmed answer to a three-ID delete is one notice
/// naming all three; a report removing one and refusing another leaves the unconfirmed notice naming only the third,
/// beside the refusal; the report also naming `z`, which this delete never sent, leaves the earlier refusal for `z`.
#[test]
fn a_bulk_delete_answer_is_one_notice_that_later_reports_shrink() {
    let sent: Vec<String> = vec!["a".into(), "b".into(), "c".into()];
    let mut notices = vec![Notice {
        ids: vec!["z".into()],
        path: None,
        message: HostText::from_host("a session uses this archive"),
        unconfirmed: false,
    }];
    record_outcome(
        &mut notices,
        &sent,
        &Err(HostText::from_host("the host timed out")),
    );
    assert_eq!(notices.len(), 2);
    assert_eq!(notices[1].ids, sent);
    assert!(notices[1].unconfirmed);
    record_outcome(
        &mut notices,
        &sent,
        &Ok(CheckoutTrashDeleted {
            removed: vec!["a".into(), "z".into()],
            issues: vec![CheckoutTrashIssue {
                id: "b".into(),
                path: String::new(),
                message: "in use".into(),
            }],
        }),
    );
    let kept: Vec<(Vec<String>, bool)> = notices
        .iter()
        .map(|notice| (notice.ids.clone(), notice.unconfirmed))
        .collect();
    assert_eq!(
        kept,
        [
            (vec!["z".into()], false),
            (vec!["c".into()], true),
            (vec!["b".into()], false),
        ]
    );
}

/// Why this matters: once an unconfirmed delete's checkouts have left the list, no Delete can name them again, so only
/// a listing can end the warning, and a listing that can't speak for them must not (R-77RVK). Specified, for a notice
/// of an unconfirmed delete of `a` and `b` beside a refusal of `z`: a listing without `a` leaves the notice naming `b`;
/// one with neither drops it; a checkout still listed as being removed, and an ID only a diagnostic names, stay; a
/// listing from a host that doesn't report accepted removals, or with a diagnostic about the whole host (no ID),
/// changes nothing; no listing ever drops the refusal, though none of these names `z`.
#[test]
fn a_later_listing_settles_only_unconfirmed_deletes_it_can_speak_for() {
    let mut removing = archive("a", None);
    removing.removing = true;
    let capable = |checkouts: Vec<ArchivedCheckout>, issues| CheckoutTrashListing {
        checkouts,
        issues,
        reports_retired: true,
        ..CheckoutTrashListing::default()
    };
    let older = CheckoutTrashListing {
        reports_retired: false,
        ..capable(Vec::new(), Vec::new())
    };
    let cases: [(&str, CheckoutTrashListing, &[&str]); 6] = [
        (
            "one left",
            capable(vec![archive("b", None)], vec![]),
            &["b"],
        ),
        ("none left", capable(vec![archive("c", None)], vec![]), &[]),
        ("one being removed", capable(vec![removing], vec![]), &["a"]),
        (
            "one only in a diagnostic",
            capable(vec![], vec![unchecked("b")]),
            &["b"],
        ),
        ("an older host", older, &["a", "b"]),
        (
            "a whole-host diagnostic",
            capable(vec![], vec![unchecked("")]),
            &["a", "b"],
        ),
    ];
    for (case, listing, left) in cases {
        let mut notices = Vec::new();
        let refused = CheckoutTrashDeleted {
            removed: Vec::new(),
            issues: vec![unchecked("z")],
        };
        record_outcome(&mut notices, &["z".into()], &Ok(refused));
        let lost = Err(HostText::from_host("the host timed out"));
        record_outcome(&mut notices, &["a".into(), "b".into()], &lost);
        settle_unconfirmed(&mut notices, &listing);
        let kept: Vec<(&[String], bool)> = notices
            .iter()
            .map(|notice| (notice.ids.as_slice(), notice.unconfirmed))
            .collect();
        let refusal = ["z".to_owned()];
        let mut expected: Vec<(&[String], bool)> = vec![(&refusal, false)];
        let left: Vec<String> = left.iter().map(|id| (*id).to_owned()).collect();
        if !left.is_empty() {
            expected.push((&left, true));
        }
        assert_eq!(kept, expected, "{case}");
    }
}

/// Why this matters: the button's name and help are all a user sees of the trash without opening it: what it holds,
/// whether the count is complete, which hosts free space while the can is over (R-G5X23: "Its tooltip names the hosts
/// freeing space"), and that a refusal waits in the dialog (R-WC0GZ: "the trash button's tooltip says to open the trash
/// to see why"). Specified: an empty settled trash and a full one read as in the old app; with no answer yet the words
/// say that hosts are being checked; a host freeing space is named, escaped, and an unreachable one never; a delete in
/// flight alone says it empties; a kept refusal puts the pointer into the dialog before everything else, so the help's
/// cut (R-AVV1M) never takes it.
#[test]
fn the_summary_and_help_say_what_the_trash_holds_and_who_frees_space() {
    let empty = Snapshot {
        hosts_known: true,
        hosts: vec![shown(1, "this machine", CheckoutTrashListing::default())],
        ..Snapshot::default()
    };
    assert_eq!(empty.summary(), (false, "empty".to_owned()));
    assert_eq!(
        empty.help().accessible_name().as_ref(),
        "Trash: empty. When you delete the last session using a managed checkout, its folder moves here instead of \
         being deleted."
    );

    let full_listing = CheckoutTrashListing {
        checkouts: vec![archive("a", Some(1)), archive("b", Some(1))],
        removing: true,
        ..CheckoutTrashListing::default()
    };
    let mut freeing = shown(2, "build\u{202e}box", full_listing);
    freeing.removing = true;
    let mut gone = shown(3, "gpu-1", CheckoutTrashListing::default());
    gone.connected = false;
    gone.removing = true;
    let mut full = Snapshot {
        hosts_known: true,
        hosts: vec![empty.hosts[0].clone(), freeing, gone],
        ..Snapshot::default()
    };
    assert_eq!(full.summary(), (true, "2 trashed checkouts".to_owned()));
    assert!(full.emptying());
    assert_eq!(
        full.help().accessible_name().as_ref(),
        "Emptying the trash: freeing space on build<U+202E>box. Trash: 2 trashed checkouts. Managed checkouts move \
         here when their last session is deleted. Click to review or permanently delete them."
    );

    full.hosts[1].notices.push(Notice {
        ids: vec!["a".into()],
        path: None,
        message: HostText::from_host("refused"),
        unconfirmed: false,
    });
    assert!(full.help().accessible_name().starts_with(
        "Some checkouts could not be deleted. Open the trash to see why. Emptying the trash: "
    ));

    let mut waiting = empty.clone();
    waiting.hosts[0].pending = true;
    waiting.hosts[0].listing = None;
    waiting.delete_in_flight = true;
    assert_eq!(waiting.summary(), (false, "checking hosts".to_owned()));
    assert_eq!(
        waiting.help().accessible_name().as_ref(),
        "Emptying the trash. Trash: checking hosts. Click to open."
    );
}

/// Why this matters: Delete all runs on several hosts at once, and the button once named only the last of them as
/// freeing space until the others had answered, although R-E07VN has its tooltip name the hosts freeing space.
/// Specified: with this window's delete in flight on two connected hosts, neither yet reporting removal, the help names
/// both in registry order; a third that a delete is also in flight on but that can't be reached is never named.
#[test]
fn the_help_names_every_connected_host_a_delete_runs_on() {
    let deleting = |id: i64, name: &str| HostSnapshot {
        deleting: true,
        ..shown(id, name, CheckoutTrashListing::default())
    };
    let snapshot = Snapshot {
        hosts_known: true,
        hosts: vec![
            deleting(1, "this machine"),
            deleting(2, "build-box"),
            HostSnapshot {
                connected: false,
                ..deleting(3, "gpu-1")
            },
        ],
        delete_in_flight: true,
        ..Snapshot::default()
    };
    let help = snapshot.help().accessible_name();
    assert!(
        help.starts_with("Emptying the trash: freeing space on this machine, build-box. Trash: "),
        "{help}"
    );
}

/// Why this matters: the button once said that hosts "couldn't be checked" whenever any read was out, so it called a
/// start-up check a failure, and flipped every few seconds while a host freed space and was rechecked. Counts and sizes
/// that miss something must still say so (R-DNR1S). Specified, each beside a host that answered with one checkout: a
/// host's first read says that hosts are still being checked; a recheck over a held listing keeps the settled words; a
/// failed read, also while it is being repeated and also beside a host not answered yet, and an unchecked entry say
/// that something couldn't be checked; a listing over the batch limit was checked, so its count stands. Hosts that
/// Farhelm hasn't read yet are still being checked; hosts unavailable with an error couldn't be checked. The help
/// offers to delete only with settled words and every host within the limit.
#[test]
fn the_words_tell_waiting_from_failing() {
    const CHECKING: &str = "found so far (still checking hosts)";
    const FAILED: &str = "found (some entries or hosts couldn't be checked)";
    let answered = shown(
        1,
        "this machine",
        CheckoutTrashListing {
            checkouts: vec![archive("a", Some(1))],
            ..CheckoutTrashListing::default()
        },
    );
    let one = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            checkouts: vec![archive("b", Some(1))],
            ..CheckoutTrashListing::default()
        },
    );
    let unanswered = HostSnapshot {
        listing: None,
        pending: true,
        ..one.clone()
    };
    let failed = HostSnapshot {
        listing: Some(Err(HostText::from_host("the host timed out"))),
        ..one.clone()
    };
    let rereading = |host: &HostSnapshot| HostSnapshot {
        pending: true,
        ..host.clone()
    };
    let unchecked_entry = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            issues: vec![unchecked("u")],
            ..CheckoutTrashListing::default()
        },
    );
    let over = shown(
        2,
        "build-box",
        CheckoutTrashListing {
            checkouts: (0..=MAX_SELECTION)
                .map(|at| archive(&format!("extra-{at}"), None))
                .collect(),
            ..CheckoutTrashListing::default()
        },
    );
    let known = |others: Vec<HostSnapshot>| Snapshot {
        hosts_known: true,
        hosts: [vec![answered.clone()], others].concat(),
        ..Snapshot::default()
    };
    // The words, and whether the help goes on to offer a delete.
    let cases = [
        (
            "a first read",
            known(vec![unanswered.clone()]),
            format!("1 trashed checkout {CHECKING}"),
            false,
        ),
        (
            "a recheck",
            known(vec![rereading(&one)]),
            "2 trashed checkouts".to_owned(),
            true,
        ),
        (
            "a failed read",
            known(vec![failed.clone()]),
            format!("1 trashed checkout {FAILED}"),
            false,
        ),
        (
            "a recheck after a failure",
            known(vec![rereading(&failed)]),
            format!("1 trashed checkout {FAILED}"),
            false,
        ),
        (
            "an unchecked entry",
            known(vec![unchecked_entry]),
            format!("1 trashed checkout {FAILED}"),
            false,
        ),
        (
            "a failure beside a first read",
            known(vec![
                failed,
                HostSnapshot {
                    id: 3,
                    ..unanswered
                },
            ]),
            format!("1 trashed checkout {FAILED}"),
            false,
        ),
        (
            "over the limit",
            known(vec![over]),
            "10002 trashed checkouts".to_owned(),
            false,
        ),
        (
            "hosts not read",
            Snapshot::default(),
            "checking hosts".to_owned(),
            false,
        ),
        (
            "hosts unavailable",
            Snapshot {
                hosts_error: Some(HostText::from_host("database is locked")),
                ..Snapshot::default()
            },
            format!("0 trashed checkouts {FAILED}"),
            false,
        ),
    ];
    for (case, snapshot, words, offers) in cases {
        assert_eq!(snapshot.summary().1, words, "{case}");
        let help = snapshot.help().accessible_name();
        let rest = if offers {
            "Managed checkouts move here when their last session is deleted. Click to review or permanently delete them."
        } else {
            "Click to open."
        };
        assert_eq!(help.as_ref(), format!("Trash: {words}. {rest}"), "{case}");
    }
}
