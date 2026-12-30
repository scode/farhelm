//! What the Trash button and dialog know about each host's trash, and the plain rules over it: totals, wording, which
//! checkout may be deleted now, and what a delete's answer changes. No GPUI here, so every rule is tested without a
//! window.
//!
//! Ported from the old app's `list/trash.rs` at reference commit `24bc0580` (`HostTrash`, `listing_totals`, `space`,
//! `sidebar_summary`, `target`, `entry_target`, `accepted_cleanup`, the confirmation's and the tooltip's wording). One
//! of its parts is not here, on purpose, and another is here in a smaller form:
//!
//! - **Read generations.** Trash reads and deletes use the unordered lane. [`HostTrash::serial`] keeps the newest
//!   read per host, so a late answer to an older read cannot put its rows back. Read numbers come from one counter per
//!   UI session, so an answer from a host's earlier connection cannot match a new read. A settled delete triggers a
//!   refresh unless one was already sent after it. A completed refresh can therefore show the host's current state
//!   even before the delete reply arrives. A delete that times out waits for the host's next Trash epoch instead.
//! - **Uncertain-outcome bookkeeping.** The old page kept a lost reply's whole frozen selection privately and resolved
//!   it ID by ID. Here an answer that was not a cleanup report is one [`Notice`] naming the IDs its delete sent (one
//!   for an entry's Delete, a host's whole frozen set for a confirmed delete). It shrinks, until none is left, by the
//!   IDs a later report answers ([`record_outcome`]) and by those a later listing no longer has
//!   ([`settle_unconfirmed`]), which matters because no Delete can name a checkout that isn't listed any more, so no
//!   report would ever answer for it. There is no private copy: the notice the dialog shows is the record.

#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;

use farhelm_proto::ui_channel::{HostStateView, HostView};
use farhelm_proto::{
    ArchivedCheckout, CheckoutTrashDeleted, CheckoutTrashIssue, CheckoutTrashListing,
};
use serde::Deserialize;

use crate::host_text::{HostSentence, HostText};
use crate::ticker;

/// The most IDs one cleanup request may name: the supervisor refuses larger batches. A host whose listing holds more is
/// shown but offers no cleanup at all, rather than one that silently leaves some out (the old app's `MAX_SELECTION`).
pub(crate) const MAX_SELECTION: usize = 10_000;

/// The body of `POST /api/checkout-trash/list`: the host's listing, and the helm's own failure to save shared notices
/// from it, which must stay visible without hiding the listing (the helm's `CheckoutTrashBody`).
#[derive(Debug, Deserialize)]
pub(crate) struct ListReply {
    #[serde(flatten)]
    pub listing: CheckoutTrashListing,
    #[serde(default)]
    pub notice_error: Option<String>,
}

/// One connected host's trash as this window last read it, for the connection (`incarnation`) the read was made on.
///
/// Read results are this window's own state, not pushed state: the helm keeps no trash cache and pushes only the
/// host's `trash_epoch`, which says when to read again.
#[derive(Default)]
pub(crate) struct HostTrash {
    /// The connection the listing belongs to. A listing never outlives its connection: a new incarnation starts over.
    pub incarnation: u64,
    /// The host's `trash_epoch` when the last read was sent: a pushed epoch that differs means the host's trash changed
    /// (a trash delete here, or a session Delete that archived a checkout, from this window, the command line or an
    /// agent) and is read again.
    pub epoch: u64,
    /// The last answer: the listing, or why there is none. `None` before the first answer. Shared, because every frame
    /// of the button and the dialog takes a [`Snapshot`] of it.
    pub listing: Option<Result<Rc<CheckoutTrashListing>, HostText>>,
    /// The helm could not save shared notices from the listing (the reply's `notice_error`).
    pub notice_error: Option<HostText>,
    /// The host's last report of active removal: the last successful listing's `removing`, or a delete this window
    /// had accepted since. A failed read keeps it, so a passing outage never looks like removal finished.
    pub removing: bool,
    /// A read is out. The listing shown meanwhile is the previous one, but it grants no cleanup until the read answers
    /// (the old app's "settled listings").
    pub loading: bool,
    /// The number of the newest read sent, from the button's one counter for the UI session, or 0 before the first. A
    /// reply to any other read is dropped (the module docs).
    pub serial: u64,
    /// The next recheck of a host that reported active removal; dropping it cancels it.
    pub recheck: Option<ticker::Deadline>,
    /// Whether the last read was answered from a staged run's pins file rather than the host (agent builds only;
    /// `crate::agent_startup`, "Staged host values"). A host becomes staged when the harness gives it its alias, which
    /// can be after the window first read it, so a change either way reads it again.
    pub staged: bool,
}

/// A cleanup outcome the dialog keeps showing for a host until something settles it: a refusal the host gave for one
/// checkout, or a delete whose answer was not a cleanup report at all (the helm refused it, timed out on the host, or
/// sent something unreadable). Closing the dialog settles nothing (R-WC0GZ). Which later answers do depends on
/// [`Notice::unconfirmed`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Notice {
    /// The checkouts the outcome is about: the one a refusal names, or the ones an unconfirmed delete sent that nothing
    /// has settled yet. Never empty: a notice whose last ID is settled goes.
    pub ids: Vec<String>,
    /// The folder the host named, when it named one.
    pub path: Option<HostText>,
    /// The host's or the helm's words.
    pub message: HostText,
    /// The answer was not a cleanup report, so some files may already be gone; the dialog says so before the words.
    /// Only such a notice can be settled by a listing ([`settle_unconfirmed`]).
    pub unconfirmed: bool,
}

/// Whether `host` can be read and cleaned now: connected, on a known connection.
pub(crate) fn connected(host: &HostView) -> bool {
    matches!(host.state, HostStateView::Connected { .. }) && host.incarnation != 0
}

/// "checkout" or "checkouts" for `count`.
pub(crate) fn checkouts(count: usize) -> &'static str {
    if count == 1 { "checkout" } else { "checkouts" }
}

/// How many distinct IDs `listing` holds: checkouts, those being removed included, and diagnostic-only records, each
/// once. This is what [`MAX_SELECTION`] bounds: a checkout counts until it is no longer listed, so a host that accepts a
/// removal doesn't come under the limit by that alone.
pub(crate) fn selection_size(listing: &CheckoutTrashListing) -> usize {
    listing
        .checkouts
        .iter()
        .map(|entry| &entry.id)
        .chain(listing.issues.iter().map(|issue| &issue.id))
        .collect::<HashSet<_>>()
        .len()
}

/// The checkouts of `listing` that a bulk delete takes: all but those the host is already removing (R-ADFJ2). One whose
/// removal failed isn't being removed, so it is taken too.
fn deletable(listing: &CheckoutTrashListing) -> impl Iterator<Item = &ArchivedCheckout> + Clone {
    listing.checkouts.iter().filter(|entry| !entry.removing)
}

/// The counts and known size of a listing, or of the part of one that a bulk delete takes. Unchecked entries
/// (diagnostics the host could not inspect) count apart from checkouts, and any unknown size makes the byte sum
/// partial, so an archive the host could not measure never reads as zero bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Totals {
    pub count: usize,
    pub unchecked: usize,
    /// `None` if no checkout was measured. An empty host contributes
    /// no measurement to a combined total, even though its own total reads "0 B".
    pub bytes: Option<u64>,
    pub partial: bool,
}

impl Totals {
    /// The host header's count: "2 checkouts", or "1 checkout · 2 unchecked entries".
    pub(crate) fn count_label(&self) -> String {
        let checked = format!("{} {}", self.count, checkouts(self.count));
        match self.unchecked {
            0 => checked,
            1 => format!("{checked} · 1 unchecked entry"),
            more => format!("{checked} · {more} unchecked entries"),
        }
    }
}

/// The totals of everything `listing` holds (see [`Totals`]).
pub(crate) fn totals(listing: &CheckoutTrashListing) -> Totals {
    totals_of(listing.checkouts.iter(), &listing.issues)
}

/// The totals of `checkouts` and `issues`, which the caller has picked from one listing.
fn totals_of<'a>(
    checkouts: impl Iterator<Item = &'a ArchivedCheckout> + Clone,
    issues: &[CheckoutTrashIssue],
) -> Totals {
    Totals {
        count: checkouts.clone().count(),
        unchecked: issues
            .iter()
            .map(|issue| &issue.id)
            .collect::<HashSet<_>>()
            .len(),
        bytes: checkouts
            .clone()
            .filter_map(|entry| entry.bytes)
            .reduce(u64::saturating_add),
        partial: !issues.is_empty() || checkouts.clone().any(|entry| entry.bytes.is_none()),
    }
}

/// Only an empty, fully checked listing can report zero without a measurement.
/// A measured zero is useful even when other checkouts still have no size.
pub(crate) fn space(bytes: Option<u64>, partial: bool) -> String {
    let Some(bytes) = bytes else {
        return if partial { "Size unknown" } else { "0 B" }.to_owned();
    };
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    let size = if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    };
    if partial {
        format!("{size} measured · partial")
    } else {
        size
    }
}

/// The folders to copy work out of, under one host: the parent of every listed checkout's and diagnostic's path, each
/// once, sorted. Computed on the raw paths; the dialog draws each as host text.
pub(crate) fn folders(listing: &CheckoutTrashListing) -> Vec<String> {
    listing
        .checkouts
        .iter()
        .map(|entry| entry.path.as_str())
        .chain(listing.issues.iter().map(|issue| issue.path.as_str()))
        .filter_map(|path| {
            std::path::Path::new(path)
                .parent()
                .map(|parent| parent.display().to_string())
        })
        .filter(|parent| !parent.is_empty())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// What one delete request cleans on one host: the one checkout an entry's Delete or Retry names, or what the host's
/// bulk delete took when its confirmation opened ([`HostSnapshot::batch`]). Frozen then, with the connection it was
/// listed on, so the helm refuses it if the host reconnected since (R-TJJMT: a single-entry delete "freezes only that
/// ID and host incarnation"; R-HYK37: confirmations "freeze the deduplicated IDs and observed host incarnations").
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Target {
    pub host: i64,
    pub incarnation: u64,
    pub ids: Vec<String>,
}

/// Only Ready can open a Retry question. The notice also needs to distinguish work on
/// this checkout from another cleanup that happens to keep its button disabled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RetryState {
    Checking,
    ReadFailed,
    Disconnected,
    Retrying,
    HostNeedsUpdate,
    TooManyCheckouts,
    Unavailable,
    BusyOtherCleanup,
    HostBusy,
    Ready(Target),
}

/// Both the notice and the Trash row can show the same outstanding request.
pub(crate) const RETRYING_HELP: &str = "Retrying cleanup for this checkout.";

/// One host's share of a confirmed delete, frozen when its question opens: what is sent ([`Target`]), and what the
/// question says about it (the host's name and the totals of what is sent). A listing that changes while the question
/// is up changes neither.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Batch {
    pub target: Target,
    pub name: HostText,
    pub totals: Totals,
}

/// Both surfaces can be visible together, so the button help needs its own paragraph IDs even where
/// it repeats a warning from the question.
pub(crate) struct ConfirmationText {
    pub lines: Vec<HostSentence>,
    pub help: Vec<HostSentence>,
}

/// Build the question and button help from the same frozen batches. A later listing may have
/// different counts, or no longer show the unchecked entries whose folders might stay on disk.
pub(crate) fn confirmation_text(batches: &[Batch]) -> ConfirmationText {
    const VERIFY: &str = "Farhelm deletes only folders it can verify. An unchecked entry may disappear from Trash \
                          while its folder stays on disk.";
    const LOSS: &str = "Uncommitted or unpushed work in deleted folders is permanently lost.";
    let count: usize = batches.iter().map(|batch| batch.totals.count).sum();
    let unchecked: usize = batches.iter().map(|batch| batch.totals.unchecked).sum();
    let bytes = batches
        .iter()
        .filter_map(|batch| batch.totals.bytes)
        .reduce(u64::saturating_add);
    let partial = unchecked > 0 || batches.iter().any(|batch| batch.totals.partial);
    // The hosts in their registry order, each once, joined as the old band joined them.
    let names = |which: fn(&Totals) -> usize, mut sentence: HostSentence| {
        let named = batches.iter().filter(|batch| which(&batch.totals) > 0);
        for (at, batch) in named.enumerate() {
            if at > 0 {
                sentence = sentence.text(", ");
            }
            sentence = sentence.host(&batch.name);
        }
        sentence
    };
    let mut lines = Vec::new();
    let mut help = Vec::new();
    if count > 0 {
        // The question includes at least one checkout, so missing measurements
        // always mean an unknown size here.
        let size = match bytes {
            Some(_) => space(bytes, partial),
            None => "size unknown".to_owned(),
        };
        lines.push(
            names(
                |totals| totals.count,
                HostSentence::new("trash-confirm-checkouts").text(format!(
                    "Delete {count} trashed {} ({size}) on ",
                    checkouts(count)
                )),
            )
            .text("?"),
        );
        help.push(
            HostSentence::new("trash-help-checkouts")
                .text(format!("Delete {count} {}.", checkouts(count))),
        );
    }
    if unchecked > 0 {
        let noun = if unchecked == 1 { "entry" } else { "entries" };
        // "Also" needs the checkouts' sentence before it.
        let attempt = if count > 0 { "Also try" } else { "Try" };
        lines.push(
            names(
                |totals| totals.unchecked,
                HostSentence::new("trash-confirm-unchecked").text(format!(
                    "{attempt} to delete {unchecked} unchecked {noun} on "
                )),
            )
            .text("?"),
        );
        lines.push(HostSentence::new("trash-confirm-unchecked-rest").text(VERIFY));
        help.push(HostSentence::new("trash-help-unchecked").text(format!(
            "Try to delete {unchecked} unchecked {noun}. {VERIFY}"
        )));
    }
    lines.push(HostSentence::new("trash-confirm-warning").text(LOSS));
    help.push(HostSentence::new("trash-help-warning").text(LOSS));
    ConfirmationText { lines, help }
}

/// What a delete's answer was, as the button applies it: the host's cleanup report, or the words of an answer that
/// was not one.
pub(crate) type Outcome = Result<CheckoutTrashDeleted, HostText>;

/// Mark what a capable host accepted as removing, with any old failure cleared, so the row, the count and the size
/// stay until a later listing confirms the folder gone; an older host, which hides accepted rows itself, loses them at
/// once. Diagnostics for the accepted IDs go either way. This provisional mark also covers an ID with no row,
/// so an immediate read failure can retain the accepted report. The next successful listing controls rechecks.
pub(crate) fn accepted_cleanup(state: &mut HostTrash, ids: &[String]) {
    let Some(Ok(listing)) = state.listing.as_mut() else {
        return;
    };
    let listing = Rc::make_mut(listing);
    if listing.reports_retired {
        let accepted = !ids.is_empty();
        listing.removing |= accepted;
        state.removing |= accepted;
        for checkout in &mut listing.checkouts {
            if ids.contains(&checkout.id) {
                checkout.removing = true;
                checkout.stuck = None;
            }
        }
    } else {
        listing.checkouts.retain(|entry| !ids.contains(&entry.id));
    }
    listing.issues.retain(|issue| !ids.contains(&issue.id));
}

/// Apply the `outcome` of a delete that sent `sent` to the host's kept notices (the old `TrashNotice::resolve` and
/// `replace_uncertainty`). A cleanup report answers the sent IDs it names, removed or refused anew: each notice loses
/// those IDs, a notice left with none goes, and the report's refusals are added. Any other answer leaves every notice
/// but the earlier unconfirmed ones alone, takes the sent IDs out of those (going when none is left), and adds one
/// unconfirmed notice for all of them. An answer never settles a notice about checkouts it did not send.
pub(crate) fn record_outcome(notices: &mut Vec<Notice>, sent: &[String], outcome: &Outcome) {
    match outcome {
        Ok(deleted) => {
            let answered: HashSet<&str> = deleted
                .removed
                .iter()
                .map(String::as_str)
                .chain(deleted.issues.iter().map(|issue| issue.id.as_str()))
                .filter(|answered| sent.iter().any(|id| id == answered))
                .collect();
            for notice in notices.iter_mut() {
                notice.ids.retain(|id| !answered.contains(id.as_str()));
            }
            notices.extend(deleted.issues.iter().map(issue_notice));
        }
        Err(words) => {
            for notice in notices.iter_mut().filter(|notice| notice.unconfirmed) {
                notice.ids.retain(|id| !sent.contains(id));
            }
            notices.push(Notice {
                ids: sent.to_vec(),
                path: None,
                message: words.clone(),
                unconfirmed: true,
            });
        }
    }
    notices.retain(|notice| !notice.ids.is_empty());
}

/// Drop from the unconfirmed notices the checkouts a host's successful `listing` no longer has, and the notices left
/// with none (R-77RVK). The caller passes only a listing that arrived after the notices' deletes were sent.
///
/// The listing must come from a host that reports accepted removals (`reports_retired`): an older host hides a checkout
/// as soon as it accepts it, so its absence there says nothing about the files. A diagnostic without an ID is about the
/// whole host, which then may have listed only part of its trash, so nothing is settled either (R-N9SX3 has the helm
/// treat its own notices the same way). A checkout listed as being removed, or only in a diagnostic, stays. Refusals
/// stay whatever the listing says: a host can drop a record and leave its folder in place, and the refusal is then all
/// that says so.
pub(crate) fn settle_unconfirmed(notices: &mut Vec<Notice>, listing: &CheckoutTrashListing) {
    if !listing.reports_retired || listing.issues.iter().any(|issue| issue.id.is_empty()) {
        return;
    }
    let named: HashSet<&str> = listing
        .checkouts
        .iter()
        .map(|entry| entry.id.as_str())
        .chain(listing.issues.iter().map(|issue| issue.id.as_str()))
        .collect();
    for notice in notices.iter_mut().filter(|notice| notice.unconfirmed) {
        notice.ids.retain(|id| named.contains(id.as_str()));
    }
    notices.retain(|notice| !notice.ids.is_empty());
}

/// A host's refusal for one checkout as a [`Notice`].
fn issue_notice(issue: &CheckoutTrashIssue) -> Notice {
    Notice {
        ids: vec![issue.id.clone()],
        path: (!issue.path.is_empty()).then(|| HostText::from_host(issue.path.as_str())),
        message: HostText::from_host(issue.message.as_str()),
        unconfirmed: false,
    }
}

/// Everything the button and the dialog draw, taken from the button's state and the store at one moment, so the two
/// agree and the rules over it are tested without a window.
#[derive(Clone, Debug, Default)]
pub(crate) struct Snapshot {
    /// The hosts collection is read and available. While it is not, nothing may be cleaned (the dialog says why), and
    /// the count's words say that hosts are still being checked, or, once the helm gave an error for it
    /// ([`Snapshot::hosts_error`]), that they couldn't be ([`Known`]).
    pub hosts_known: bool,
    /// Why the hosts collection is unavailable, when the helm said.
    pub hosts_error: Option<HostText>,
    /// Every registered host, in the registry's order.
    pub hosts: Vec<HostSnapshot>,
    /// Whether a trash delete of this window's is in flight. One at a time: the trash control prevents overlapping
    /// deletes of its own (R-1BFZ9), so every entry's Delete waits for it.
    pub delete_in_flight: bool,
}

impl Snapshot {
    /// A cleanup notice can outlive both the failure and the host connection. Show a path only
    /// from this connection's listing. A read in progress disables Retry but leaves the path available.
    pub(crate) fn checkout_path(&self, host: i64, id: &str) -> Option<HostText> {
        if !self.hosts_known {
            return None;
        }
        self.hosts
            .iter()
            .find(|shown| shown.id == host && shown.connected)?
            .listed()?
            .checkouts
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| HostText::from_host(entry.path.as_str()))
    }

    /// What Retry now can do for this notice, using the same listing as the Trash row.
    /// A notice can stay unresolved long after a checkout stops being eligible for Retry.
    pub(crate) fn retry_state(&self, host: i64, id: &str) -> RetryState {
        if !self.hosts_known {
            return if self.hosts_error.is_some() {
                RetryState::ReadFailed
            } else {
                RetryState::Checking
            };
        }
        // A disconnected host has no listing, so it too can have pending set.
        let Some(host) = self.reachable().find(|shown| shown.id == host) else {
            return RetryState::Disconnected;
        };
        let listing = host.listed();
        let checkout = listing.and_then(|list| list.checkouts.iter().find(|entry| entry.id == id));
        // Keep showing progress through the periodic rechecks (R-63DS4). Before the host
        // accepts the request the last listing can still show the original failure.
        if host.in_flight_ids.contains(id) || checkout.is_some_and(|entry| entry.removing) {
            return RetryState::Retrying;
        }
        if host.pending {
            return RetryState::Checking;
        }
        let Some(listing) = listing else {
            return RetryState::ReadFailed;
        };
        if !listing.reports_retired {
            return RetryState::HostNeedsUpdate;
        }
        // The row decides eligibility. A target already proves the listing fits, so
        // count distinct IDs here only when explaining a refusal.
        let target = host.entry_target(id);
        if target.is_none() && selection_size(listing) > MAX_SELECTION {
            return RetryState::TooManyCheckouts;
        }
        if checkout.is_none_or(|entry| entry.stuck.is_none()) {
            return RetryState::Unavailable;
        }
        if self.delete_in_flight {
            return RetryState::BusyOtherCleanup;
        }
        if host.busy {
            return RetryState::HostBusy;
        }
        target.map_or(RetryState::Unavailable, RetryState::Ready)
    }

    /// Recheck the same guards at the press that determined the notice's button and help.
    pub(crate) fn retry_target(&self, host: i64, id: &str) -> Option<Target> {
        match self.retry_state(host, id) {
            RetryState::Ready(target) => Some(target),
            _ => None,
        }
    }

    /// Whether nothing `targets` name is left in any trash, so a question about them has lost its subject (R-2805S).
    /// Only a settled listing without the IDs proves that, or a registry that no longer has the host: a host being
    /// read, unreadable or disconnected may still hold them, and so may one whose listing has a diagnostic without an
    /// ID, which is about the whole host ([`settle_unconfirmed`] says why). An ID counts while it is listed in any form,
    /// including a checkout being removed and an unchecked entry.
    pub(crate) fn all_gone(&self, targets: &[Target]) -> bool {
        let gone = |target: &Target| {
            // A set, because this runs on every frame and both sides can hold MAX_SELECTION IDs.
            let ids: HashSet<&str> = target.ids.iter().map(String::as_str).collect();
            let clear = |listing: &CheckoutTrashListing| {
                let checkouts = listing.checkouts.iter().map(|entry| &entry.id);
                let mut listed = checkouts.chain(listing.issues.iter().map(|issue| &issue.id));
                !listed.any(|id| id.is_empty() || ids.contains(id.as_str()))
            };
            let host = self.hosts.iter().find(|host| host.id == target.host);
            host.is_none_or(|host| !host.pending && host.listed().is_some_and(clear))
        };
        self.hosts_known && targets.iter().all(gone)
    }
}

/// How complete the count of reachable hosts' trash is, which picks its words ([`Snapshot::summary`]). Not to be
/// confused with whether the listings are settled enough to delete from, which is [`Snapshot::all_ready`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known {
    /// Something could not be checked: the hosts themselves, a host's last read, or an entry a host listed as
    /// unchecked. It wins over a read that is out, because it is already true whatever that read answers, and because
    /// words that gave way to every recheck of a failing host would flip back and forth.
    Failed,
    /// Nothing failed, but a first answer is still awaited: the hosts collection's, or a reachable host's.
    Checking,
    /// Every reachable host has answered. A later read of one changes nothing until it answers, since the listing held
    /// from the last answer still stands.
    Complete,
}

/// One host in a [`Snapshot`].
#[derive(Clone, Debug)]
pub(crate) struct HostSnapshot {
    pub id: i64,
    /// The heading and deletion question share this label. Keep the familiar local name or the user's alias.
    pub name: HostText,
    pub incarnation: u64,
    pub connected: bool,
    /// The last answer for this connection, if any, shared with the button's state.
    pub listing: Option<Result<Rc<CheckoutTrashListing>, HostText>>,
    /// No answer yet, or a read is out.
    pub pending: bool,
    pub removing: bool,
    /// Whether a trash delete of this window's is in flight on this host. Kept per host because one Delete all runs on
    /// several hosts at once and its replies arrive one by one, so a single "the host being deleted on" would leave out
    /// all but one of them.
    pub deleting: bool,
    /// The IDs sent to this host until its own reply arrives. Other hosts from the same
    /// Delete all can still be outstanding when this set is empty.
    pub in_flight_ids: HashSet<String>,
    pub notice_error: Option<HostText>,
    pub notices: Vec<Notice>,
    /// Other work holds the host's own key (its removal, say): the operation guard bulk cleanup shares.
    pub busy: bool,
}

impl HostSnapshot {
    /// The successful listing, if the last answer was one.
    pub(crate) fn listed(&self) -> Option<&CheckoutTrashListing> {
        self.listing.as_ref()?.as_ref().ok().map(Rc::as_ref)
    }

    /// The checkout `id` as an entry's Delete or Retry would clean it now, or `None` while this host's guards refuse:
    /// not connected, a read out, no successful listing, the listing over the batch limit, the checkout not listed or
    /// already removing, or the host's own key busy. Diagnostic-only records are never selected here; the bulk deletes
    /// clean them (the old `entry_target`).
    pub(crate) fn entry_target(&self, id: &str) -> Option<Target> {
        if self.pending {
            return None;
        }
        self.listed_target(id)
    }

    /// A read that starts after the question opens doesn't invalidate consent. Like Delete all,
    /// confirmation can proceed during a routine recheck, but a row must still be deletable
    /// in the latest answer on this connection.
    pub(super) fn listed_target(&self, id: &str) -> Option<Target> {
        if !self.connected || self.busy {
            return None;
        }
        let listing = self.listed()?;
        if selection_size(listing) > MAX_SELECTION {
            return None;
        }
        let checkout = listing.checkouts.iter().find(|entry| entry.id == id)?;
        (!checkout.removing).then(|| Target {
            host: self.id,
            incarnation: self.incarnation,
            ids: vec![checkout.id.clone()],
        })
    }

    /// This host's share of a confirmed delete now, or `None` while its guards refuse (the old `target`): connected,
    /// its listing settled and within the batch limit, its own key free, and something to take. Each ID goes in once:
    /// the checkouts not already being removed ([`deletable`]), then the diagnostic-only records, which cleanup
    /// rechecks and may delete once verifiable or forget without touching their folders. The totals count the same
    /// selection, so the question names what is sent; the dialog's own counts keep the checkouts being removed.
    pub(crate) fn batch(&self) -> Option<Batch> {
        if !self.connected || self.pending || self.busy {
            return None;
        }
        let listing = self.listed()?;
        if selection_size(listing) > MAX_SELECTION {
            return None;
        }
        let mut seen = HashSet::new();
        let ids: Vec<String> = deletable(listing)
            .map(|entry| &entry.id)
            .chain(listing.issues.iter().map(|issue| &issue.id))
            .filter(|id| seen.insert(id.as_str()))
            .cloned()
            .collect();
        if ids.is_empty() {
            return None;
        }
        Some(Batch {
            target: Target {
                host: self.id,
                incarnation: self.incarnation,
                ids,
            },
            name: self.name.clone(),
            totals: totals_of(deletable(listing), &listing.issues),
        })
    }

    /// Whether this host is freeing space, or a delete of this window's runs on it: what turns the can over and names
    /// the host in the button's help. Only a connected host counts.
    fn freeing(&self) -> bool {
        self.connected && (self.removing || self.deleting)
    }
}

impl Snapshot {
    /// The connected hosts, which alone contribute counts and sizes.
    fn reachable(&self) -> impl Iterator<Item = &HostSnapshot> {
        self.hosts
            .iter()
            .filter(move |host| self.hosts_known && host.connected)
    }

    /// The archived checkouts known on reachable hosts, and whether any of them listed entries it could not check.
    pub(crate) fn count(&self) -> (usize, bool) {
        self.reachable().filter_map(HostSnapshot::listed).fold(
            (0, false),
            |(count, unchecked), listing| {
                (
                    count + listing.checkouts.len(),
                    unchecked || !listing.issues.is_empty(),
                )
            },
        )
    }

    /// Whether every reachable host answered with a settled listing within the batch limit, which the global Delete all
    /// waits for (R-ADFJ2, R-61PDF). A recheck of a host already listed makes this false until it answers, so it does
    /// not say whether the count is complete ([`Snapshot::known`] does).
    pub(crate) fn all_ready(&self) -> bool {
        self.hosts_known
            && self.reachable().all(|host| {
                !host.pending
                    && host
                        .listed()
                        .is_some_and(|listing| selection_size(listing) <= MAX_SELECTION)
            })
    }

    /// What the global Delete all would delete now (R-ADFJ2), one batch per reachable host with something to take, or
    /// `None` while it must wait: the registry unread, a reachable host's listing not settled or over the batch limit,
    /// a reachable host with something to take whose own key is busy, or nothing to take anywhere. An unreachable
    /// host is skipped and never waited for. So is, once its listing has settled, one that is empty or only removing.
    pub(crate) fn global_batches(&self) -> Option<Vec<Batch>> {
        if !self.all_ready() {
            return None;
        }
        let mut batches = Vec::new();
        for host in self.reachable() {
            match host.batch() {
                Some(batch) => batches.push(batch),
                None if host.listed().is_some_and(|listing| {
                    deletable(listing).next().is_some() || !listing.issues.is_empty()
                }) =>
                {
                    return None;
                }
                None => {}
            }
        }
        (!batches.is_empty()).then_some(batches)
    }

    /// How complete [`Snapshot::count`] is (see [`Known`]).
    fn known(&self) -> Known {
        let failed = self
            .reachable()
            .any(|host| matches!(host.listing, Some(Err(_))));
        if failed || self.count().1 || (!self.hosts_known && self.hosts_error.is_some()) {
            Known::Failed
        } else if !self.hosts_known || self.reachable().any(|host| host.listing.is_none()) {
            Known::Checking
        } else {
            Known::Complete
        }
    }

    /// Whether the can is drawn open, and the words for what it holds (after the old `sidebar_summary`): "empty", "3
    /// trashed checkouts", or a count qualified as what was found so far, while hosts are still being checked for the
    /// first time or when some entries or hosts couldn't be checked. While nothing is found yet, the words say only
    /// that hosts are being checked.
    pub(crate) fn summary(&self) -> (bool, String) {
        let (count, unchecked) = self.count();
        let full = count > 0 || unchecked;
        let counted = format!("{count} trashed {}", checkouts(count));
        let words = match self.known() {
            Known::Failed => {
                format!("{counted} found (some entries or hosts couldn't be checked)")
            }
            Known::Checking if count == 0 => "checking hosts".to_owned(),
            Known::Checking => format!("{counted} found so far (still checking hosts)"),
            Known::Complete if count == 0 => "empty".to_owned(),
            Known::Complete => counted,
        };
        (full, words)
    }

    /// The hosts freeing space, in registry order.
    pub(crate) fn freeing(&self) -> Vec<&HostSnapshot> {
        self.hosts.iter().filter(|host| host.freeing()).collect()
    }

    /// Whether the can turns upside down: a delete of this window's is in flight, or a host reports freeing space.
    pub(crate) fn emptying(&self) -> bool {
        self.delete_in_flight || !self.freeing().is_empty()
    }

    /// Whether some cleanup outcome waits to be read in the dialog: a refusal or an unconfirmed answer, or the helm's
    /// failure to save shared notices.
    pub(crate) fn has_refusals(&self) -> bool {
        self.hosts
            .iter()
            .any(|host| !host.notices.is_empty() || host.notice_error.is_some())
    }

    /// The button's hover help (the old tooltip's wording): a pointer into the dialog while a refusal waits there, the
    /// hosts freeing space while the can is over, and then what the trash holds and what a click does. Host names are
    /// host values, so the help is a sentence.
    ///
    /// The pointer goes first, not last as in the old tooltip: short help is cut after a few lines (R-AVV1M), and a
    /// long list of hosts in front of the pointer would push it past the cut.
    pub(crate) fn help(&self) -> HostSentence {
        let (_, summary) = self.summary();
        let (count, _) = self.count();
        // A host over the batch limit offers no delete at all, so the help doesn't offer one either.
        let over_limit = self
            .reachable()
            .filter_map(HostSnapshot::listed)
            .any(|listing| selection_size(listing) > MAX_SELECTION);
        let mut help = HostSentence::new("checkout-trash-help");
        if self.has_refusals() {
            help = help.text("Some checkouts could not be deleted. Open the trash to see why. ");
        }
        if self.emptying() {
            let freeing = self.freeing();
            if freeing.is_empty() {
                help = help.text("Emptying the trash. ");
            } else {
                help = help.text("Emptying the trash: freeing space on ");
                for (at, host) in freeing.iter().enumerate() {
                    if at > 0 {
                        help = help.text(", ");
                    }
                    help = help.host(&host.name);
                }
                help = help.text(". ");
            }
        }
        help.text(if self.known() != Known::Complete || over_limit {
            format!("Trash: {summary}. Click to open.")
        } else if count == 0 {
            "Trash: empty. When you delete the last session using a managed checkout, its folder moves here instead \
             of being deleted."
                .to_owned()
        } else {
            format!(
                "Trash: {summary}. Managed checkouts move here when their last session is deleted. Click to review or \
                 permanently delete them."
            )
        })
    }

    /// The sum of measurements on reachable hosts, absent if none reported a size.
    /// A pending or failed read, a missing size or an unknown registry makes it partial.
    pub(crate) fn total(&self) -> (Option<u64>, bool) {
        let bytes = self
            .reachable()
            .filter_map(HostSnapshot::listed)
            .filter_map(|listing| totals(listing).bytes)
            .reduce(u64::saturating_add);
        let partial = !self.hosts_known
            || self.reachable().any(|host| {
                host.pending || host.listed().is_none_or(|listing| totals(listing).partial)
            });
        (bytes, partial)
    }
}
