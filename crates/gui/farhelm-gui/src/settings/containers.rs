//! Settings → Containers: whether each container host can run containers, as the helm's Podman checks say, and
//! **Containers not on this helm**, the containers this helm owns that no completed session on it holds, each with a
//! confirmed Delete.
//!
//! R-DNXMR ("Settings → Containers shows probe status per host and a refreshable **Containers not on this helm** list
//! with confirmed Delete and retryable failure"); `crates/farhelm-helm/src/environment/INTERNALS.md` (Podman places,
//! creation and images). Ported from the old app's `ContainersSettings` (`containers_settings.rs`, with the routes in
//! `api/environments.rs`) and its look from the `.host-settings-section` and `.recipe-row` rules in `app.css`, all at
//! reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **The hosts are the pushed hosts with a Podman check.** The hosts collection carries each container host's check
//!   (`HostView::container_check`), and carries one for exactly the hosts that can hold containers (the helm's
//!   `can_host_environments`). A host is listed when it can hold containers by the GUI's own rule
//!   (`HostKind::holds_containers`, which the launcher picks container hosts by too) and carries a check, as Settings →
//!   Recipes' places use them too. Each row is named by the helm's name for the host, in the registry's order, and
//!   reads Ready, the check's reason, or "this host needs a Podman check" before any check of the host's current
//!   address has passed or failed, with "· Refreshing…" while one runs: the words the helm's `GET /api/environment-places` (since removed) gave the old
//!   section for the same check. Everything here is drawn from the push, so a check's result, a host added or removed,
//!   a rename or a retarget shows the moment it is pushed, with nothing read again.
//! - **Checked when first shown, on Refresh, and when a host needs it.** As the old section did on opening and on
//!   Refresh, a round asks the helm to check every container host again in the background ([`check_container_hosts`]);
//!   the results arrive through the push. The helm checks a host on its own only when a container launch or reconnect
//!   needs it, and the old section's re-read on every fleet notice is what checked a host added or retargeted while it
//!   was open, so the section follows the store and asks, once per round, for a check of each container host whose
//!   current address has no result and no check running (`Containers::asked`). A host moved back to an address asked
//!   about earlier in the round is asked again: only the current addresses are remembered. A round that starts before the hosts list arrives checks every host once it does.
//!   Nothing is asked while the hosts list is unavailable: what it still lists may be stale.
//! - **A refused check shows until the host's next result.** A check the helm refuses replaces the hosts with its
//!   reason, as the old places read's refusal did until its next read; here that lasts until the push brings a newer
//!   result for that host, the host leaves the pushed list, or the next Refresh. The usual refusal is of a host removed
//!   between the push and the request, so its "not found" must go with the host rather than wait for Refresh.
//! - **The leftovers are read when first shown, on Refresh and after a Delete.** They are not pushed, so the section
//!   reads them (the pattern Agent trust follows), and a reply reaches only the section it was sent for. A listing asks
//!   every container host, so it goes out beside the ordered commands and holds none of them up. Listings can then
//!   answer in any order, so each has a number and only the newest one's answer is used (`Containers::listing`): one
//!   sent before a Delete finished would bring the deleted container back. Refresh does nothing while a listing is out.
//!   The hosts' checks keep their own numbering, by round (`Containers::round`). A failed read keeps the earlier rows
//!   beside its reason. Only a successful listing can report that no leftovers were found, and only if the helm asked
//!   every container host. It names the hosts it did not ask, and they show as "Not checked", as does a host added or
//!   given a new address since that listing (`Containers::listed_hosts`). A check that finishes later does not reread
//!   the list. Either Refresh starts a new round. While the list reads, Checking… replaces an empty result but
//!   leaves any previous rows and error in view. The time on an empty result belongs to that read, not the draw.
//! - **Delete always asks.** The inline question repeats the container name, host, purpose, recipe, creation time
//!   and last known state where known. Only a temporary image helper identified by both name and role and without
//!   a host row can omit the warning about unpushed work. Focus starts on Cancel since removal cannot be undone.
//!   The answer acts on the row as it was asked about. A leftover with a host row goes through
//!   ordinary host removal (`DELETE /api/hosts/{id}`), whose connection hold and provisioning lock it needs; one without
//!   goes to `DELETE /api/container-orphans` with its place and canonical id, which the helm checks for ownership again
//!   before removing anything. While a Delete is out, Refresh and every Delete are busy: they take no press, and the
//!   confirmed button alone reads Deleting… and keeps focus when the question returns it (R-7P3DR). A done Delete drops its row,
//!   which sends that focus to Refresh, and reads the leftovers again; a refusal, or the helm's answer that the host did
//!   not answer within its bound, shows under the section with the helm's words and leaves the list as it was, so Delete
//!   can be tried again.
//! - **A Delete's reason goes with its container.** It stays while the container may still be there, and ends once a
//!   listing sent after the helm's answer proves it gone (R-DNXMR, [`Failure::settled_by`]).
//! - **Focus follows the container.** A leftover's ids come from its place and container id, so its Delete keeps focus
//!   when a read moves the row (R-SAMRN, R-ZQ9X6). When a read drops the row, focus goes to the hosts' Refresh instead of the
//!   closest control, which can be another container's Delete ([`choices::RefreshFocus`]).
//! - **A host that may end sessions at logout says so on its row**, with a button that prevents it ([`lingering`],
//!   R-8A4M7). The launcher shows the same warning and shares the button's state, so that one request goes through the
//!   operation store. When the button goes, Refresh is the safe place for focus as it is for a vanished Delete.
//! - **Plain commands otherwise.** Nothing else here saves a choice the dialog shows or is offered elsewhere, so it
//!   skips the operation store: the checks go out with [`crate::operations::send`], and the listings and Deletes, which
//!   wait on a host, with its unordered variants, their answers handled here. Every name, reason and refusal is the
//!   helm's or a host's, drawn as host text.
//!
//! NOTE: The rows show as soon as the section does, before the checks it asks for, where the old section showed nothing
//! new until its checks were asked for and its second read answered.

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::environment::{ContainerLeftoverView, ContainerLeftoversView, Place};
use farhelm_proto::ui_channel::{Availability, Collection, ContainerCheckView, HostView};
use gpui::{
    AnyWindowHandle, App, Context, Div, ElementId, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub(crate) mod lingering;

use super::{card, choices};
use crate::components::{Button, HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{self, HostSentence, HostText};
use crate::hosts::offers::HostKind;
use crate::layers::LayerId;
use crate::local_time::{self, Zone};
use crate::prompt::{self, Answer, Inline, Question};
use crate::session::{self, ObservingCurrent};
use crate::session_list::age;
use crate::theme::{self, metrics};
use crate::ticker;

/// `.host-settings-section`'s gap between the section's parts.
const PART_GAP: f32 = 14.;
/// `.recipe-row`'s gap between the host's name and its state.
const ROW_GAP: f32 = 10.;
/// The gap between a host's row and the warning under it.
const WARNING_GAP: f32 = 4.;
pub(super) const LEFTOVERS_LABEL: &str = "Containers not on this helm";

/// The section's help, the old words.
pub(super) const HELP: &str = "Containers run on your Linux hosts with rootless Podman, cgroup v2 and the systemd cgroup manager. \
                    Suspend keeps their memory in use.";
/// The leftovers' help, the old words.
pub(super) const LEFTOVERS_HELP: &str = "Containers on your hosts that aren't tied to any session here (for example, \
                              left behind by an interrupted launch). Farhelm never deletes them automatically — remove \
                              them here when you're done with them.";
/// A container host's state before any check of its current address has passed or failed: the helm's own words for it
/// (`places` in `crates/farhelm-helm/src/environment/podman.rs`), which the old section showed.
const NEEDS_CHECK: &str = "Needs a Podman check";

/// A host at an address, as a round remembers the checks it asked for: a retarget is a different address, which the
/// helm checks afresh, so it is asked about again.
type Address = (i64, Option<String>);

/// The row and its Delete question share one account of what was found.
/// Keep the rendered facts with the button so a later host rename, refresh
/// or time zone change can't rewrite the question (R-CYFE7).
#[derive(Clone)]
struct Description {
    details: HostSentence,
    warning: &'static str,
    delete_help: &'static str,
}

/// A container started by hand can inherit a build or preparation label
/// from its image. Keep the full warning unless the reserved helper name
/// agrees too, and never drop it for a host deletion (R-6CG5G, R-MSEN9).
fn describe(row: &ContainerLeftoverView, zone: Zone, cx: &App) -> Description {
    let (purpose, helper) = match (row.host, row.role.as_str()) {
        (None, "build") if row.name.starts_with("farhelm-build-") => ("Image build helper", true),
        (None, "prepare") if row.name.starts_with("farhelm-prepare-") => {
            ("Image preparation helper", true)
        }
        (_, "session") => ("Session container", false),
        _ => ("Container", false),
    };
    let mut details = HostSentence::new("containers-delete-details").text(purpose);
    if let Some(recipe) = &row.recipe {
        details = details
            .text(" for ")
            .host(&HostText::from_host(recipe.clone()));
    }
    if let Some(host) = row.place.container_host() {
        details = details
            .text(" on ")
            .host(&crate::hosts::identity::place_name(
                host,
                "a removed host",
                cx,
            ));
    }
    if let Some(created) = row.created_at {
        details = details.text(format!(" · Created {}", local_time::stamp(created, zone)));
    }
    if let Some(state) = row.status.as_deref() {
        details = details.text(" · Last known state: ");
        details = match state {
            "running" => details.text("Running"),
            "paused" => details.text("Paused"),
            "exited" | "stopped" => details.text("Stopped"),
            "created" => details.text("Created"),
            other => details.host(&HostText::from_host(other)),
        };
    }
    let (warning, delete_help) = if helper {
        (
            "Farhelm used this temporary container to build or prepare a recipe image. It holds none of your sessions or checkouts. Deleting it stops its processes and removes its files permanently.",
            "Delete this temporary image helper and its files",
        )
    } else {
        (
            "Every session, process, file and unpushed change in it will be permanently removed.",
            "Delete this container and all its processes and files",
        )
    };
    Description {
        details,
        warning,
        delete_help,
    }
}

/// A check the helm refused, shown in place of the hosts until a newer result for its host is pushed or the host
/// leaves the pushed list ([`superseded`]).
struct Refused {
    host: i64,
    /// When the host's latest result was taken as the check was asked for (`ContainerCheckView::checked_at`); a pushed
    /// result with any other time is newer, and ends the refusal.
    checked_at: Option<u64>,
    reason: HostText,
}

/// Why the last Delete did not finish, with what it takes to tell when that is over. A refused container has no other
/// sign in the list, so the reason has to stay for as long as the container does.
struct Failure {
    /// The helm's words.
    reason: HostText,
    /// The container it is about, as its row names it.
    container: (Place, String),
    /// The newest listing sent by the time the Delete was answered. That one, or an older one, may have looked while
    /// the Delete was still running, so its answer settles nothing.
    listing: u64,
}

impl Failure {
    /// Whether the successful listing number `number` shows that the container is gone: it was sent later, does not
    /// have the container, and does not name the container's host as one it did not ask. A host that was removed from
    /// Farhelm is not named, so its container's reason ends too.
    fn settled_by(&self, number: u64, listed: &ContainerLeftoversView) -> bool {
        let (place, id) = &self.container;
        number > self.listing
            && !listed
                .containers
                .iter()
                .any(|row| row.place == *place && row.id == *id)
            && !listed
                .not_asked
                .iter()
                .any(|host| Some(host.id) == place.container_host())
    }
}

/// The Containers section, a view of its own that Settings makes the first time Containers shows in an opening and
/// keeps until the dialog closes (see the module docs).
pub(super) struct Containers {
    /// The last completed listing, minus containers this section has since deleted.
    leftovers: Option<ContainerLeftoversView>,
    /// When that listing succeeded, if the viewer's clock could say. A later failed read keeps both.
    checked_at: Option<i64>,
    /// The container hosts in the store as that listing arrived. It says nothing about one that joined, or got another
    /// address, since then. `None` if the store had no hosts list to go by.
    listed_hosts: Option<HashSet<Address>>,
    /// The last failed listing's reason, kept beside the earlier rows until a listing succeeds.
    leftover_error: Option<HostText>,
    /// The first refusal among the current round's checks still not superseded by a pushed result ([`Refused`]).
    refused: Option<Refused>,
    /// The addresses this round has asked the helm to check, so following the store asks for each at most once per
    /// round: a host whose check never stores a result would otherwise be asked again on every push. `None` until the
    /// round has asked for its check of every host, which waits for the hosts list.
    asked: Option<HashSet<Address>>,
    /// The current refresh round: 1 for the checks on first showing, and one more for each Refresh. Every check carries
    /// the round it belongs to, and a refusal from an older round is dropped, so a Refresh pressed while the previous
    /// round's checks are still out does not show that round's refusal.
    round: u64,
    /// The newest listing's number: one more for every listing sent. Only its answer is applied (the module docs).
    listing: u64,
    /// Whether the newest listing is out, which makes Refresh do nothing.
    checking: bool,
    /// The open Delete question, drawn under the lists until it is answered.
    question: Option<Inline<ContainerLeftoverView>>,
    /// The row to show as deleting. Both Refresh buttons and every Delete stay busy even if a read drops it.
    deleting: Option<(Place, String)>,
    /// Why the last Delete did not finish, until a later listing settles it ([`Failure::settled_by`]) or the next
    /// Delete is asked.
    failure: Option<Failure>,
    /// Hosts whose Keep sessions running button this page last drew and no update has taken away since.
    lingering_drawn: HashSet<i64>,
    /// Measured even when the list is empty so search can reveal its status.
    leftovers_bounds: super::transfer::LineMeasurement,
    /// Only the Refresh beside Container hosts takes over when a focused control disappears.
    refresh_focus: choices::RefreshFocus,
    /// Follows the store, to check the hosts that need it and end a superseded refusal ([`Containers::follow`]).
    _following: ObservingCurrent,
}

impl Containers {
    /// Refresh stays drawn even for an empty list, so it can identify the scroll container.
    pub(super) fn leftovers_region(&self) -> super::editing::CloseScroll {
        super::editing::CloseScroll::region(
            self.refresh_focus.refresh.clone(),
            self.leftovers_bounds.clone(),
        )
    }

    /// Let the golden wait for a real leftover read before asking the same question as Delete.
    #[cfg(test)]
    pub(super) fn first_leftover_for_golden(&self) -> Option<ContainerLeftoverView> {
        self.leftovers.as_ref()?.containers.first().cloned()
    }

    /// Show a discovery refusal and the Delete question for an earlier row. The interaction tests exercise Refresh.
    #[cfg(test)]
    pub(super) fn ask_for_golden(
        &mut self,
        row: ContainerLeftoverView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.leftover_error = Some(HostText::from_host(
            "The container host could not be reached.",
        ));
        let description = describe(&row, local_time::zone(cx), cx);
        self.ask(row, description, &Mark::take(cx), window, cx);
    }
    /// The section in the dialog `surface`, reading the leftovers and checking every container host now.
    pub(super) fn new(surface: Option<(AnyWindowHandle, LayerId)>, cx: &mut Context<Self>) -> Self {
        let mut section = Containers {
            leftovers: None,
            checked_at: None,
            listed_hosts: None,
            leftover_error: None,
            refused: None,
            asked: None,
            round: 0,
            listing: 0,
            checking: false,
            question: None,
            deleting: None,
            failure: None,
            lingering_drawn: HashSet::new(),
            leftovers_bounds: Default::default(),
            refresh_focus: choices::RefreshFocus::new(surface, cx),
            _following: session::observe_current(cx, |section: &mut Self, cx| section.follow(cx)),
        };
        section.start_round(cx);
        section
    }

    /// Whether a Delete here still needs the person: its question is open (drawn or kept while another page is shown)
    /// or a confirmed Delete is out. A closing Save that finishes meanwhile leaves Settings open (R-56SP9), so the
    /// question is not dismissed unanswered and a Delete still out is not closed over. An ordinary close does not wait
    /// for this (R-NR1D5).
    pub(super) fn delete_active(&self, cx: &App) -> bool {
        self.deleting.is_some()
            || self
                .question
                .as_ref()
                .is_some_and(|question| question.is_open(cx))
    }

    /// Refresh: read the leftovers again and check every container host again (the module docs). Does nothing while a
    /// listing or a Delete is out, when Refresh is drawn busy.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.deleting.is_some() || self.checking {
            return;
        }
        self.start_round(cx);
    }

    /// Start a new refresh round: forget the last round's refusal and checks, read the leftovers, and check every
    /// container host (once the hosts list is there).
    fn start_round(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        self.refused = None;
        self.asked = None;
        self.read_leftovers(cx);
        self.check(cx);
    }

    /// A push can retire a refusal, including a lingering mismatch that
    /// outlasted its warning, or bring a host that needs its first check. Losing a warning's button
    /// must also keep the next Enter from reaching another host or a leftover's Delete (R-DNXMR).
    fn follow(&mut self, cx: &mut Context<Self>) {
        lingering::settle_refusals(cx);
        // A second push before the redraw must leave any newer focus preference alone (R-RW94D).
        let before = self.lingering_drawn.len();
        if before != 0 {
            match container_hosts(cx) {
                Hosts::Listed(listed) => {
                    let still_drawn: HashSet<_> = listed
                        .into_iter()
                        .filter(|(_, check)| lingering::button(check).is_some())
                        .map(|(host, _)| host.id)
                        .collect();
                    self.lingering_drawn.retain(|id| still_drawn.contains(id));
                }
                Hosts::Reading | Hosts::Unreadable(_) => self.lingering_drawn.clear(),
            }
            if self.lingering_drawn.len() < before {
                self.refresh_focus.take_over(cx);
            }
        }
        if self
            .refused
            .as_ref()
            .is_some_and(|refused| superseded(refused, cx))
        {
            self.refused = None;
            cx.notify();
        }
        self.check(cx);
    }

    /// Ask the helm to check the container hosts this round still owes a check: every one the first time the hosts
    /// list is there, then each whose current address has no result and no check running and was not asked about yet.
    /// A refusal is kept as the first refusal of the current round still not superseded by a pushed result
    /// ([`Refused`]).
    fn check(&mut self, cx: &mut Context<Self>) {
        let Hosts::Listed(listed) = container_hosts(cx) else {
            return;
        };
        let every = self.asked.is_none();
        let asked = self.asked.get_or_insert_with(HashSet::new);
        // Remember only current addresses: the helm keeps one result per host, for its current address, so a host
        // moved away and back needs asking again, while one whose check never stores a result stays asked.
        let current: HashSet<Address> = listed.iter().map(|(host, _)| address(host)).collect();
        asked.retain(|address| current.contains(address));
        let wanted: Vec<(Address, Option<u64>)> = listed
            .into_iter()
            .filter(|(_, check)| every || (check.checked_at.is_none() && !check.refreshing))
            .map(|(host, check)| (address(host), check.checked_at))
            .filter(|(address, _)| !asked.contains(address))
            .collect();
        let hosts: Vec<i64> = wanted.iter().map(|((host, _), _)| *host).collect();
        // Each host's result when its check was asked for, which tells a newer pushed result from the one it had.
        let asked_at: HashMap<i64, Option<u64>> = wanted
            .into_iter()
            .map(|(address, checked_at)| {
                let host = address.0;
                asked.insert(address);
                (host, checked_at)
            })
            .collect();
        let round = self.round;
        let section = cx.weak_entity();
        check_container_hosts(hosts, cx, move |host, reason, cx| {
            let _ = section.update(cx, |section, cx| {
                let refused = Refused {
                    host,
                    checked_at: asked_at.get(&host).copied().flatten(),
                    reason,
                };
                if section.round == round && section.refused.is_none() && !superseded(&refused, cx)
                {
                    section.refused = Some(refused);
                    // A refusal replaces every host row without a store push.
                    if !section.lingering_drawn.is_empty() {
                        section.lingering_drawn.clear();
                        section.refresh_focus.take_over(cx);
                    }
                    cx.notify();
                }
            });
        });
    }

    /// Read the leftovers, the answer going to this section if it is still open and no newer listing was sent, under
    /// [`choices::read_route_unordered`]'s contract (once, on its own, after the calling update has returned).
    fn read_leftovers(&mut self, cx: &mut Context<Self>) {
        self.listing += 1;
        self.checking = true;
        // Refresh is drawn busy from now on, and a keyboard press, unlike a click, redraws nothing by itself.
        cx.notify();
        let listing = self.listing;
        let section = cx.weak_entity();
        choices::read_route_unordered(
            ApiPath::api(&["container-orphans"]),
            "GET /api/container-orphans",
            cx,
            move |answer: Result<ContainerLeftoversView, HostText>, cx| {
                let _ = section.update(cx, |section, cx| {
                    if section.listing == listing {
                        section.checking = false;
                        match answer {
                            Ok(listed) => {
                                if section
                                    .failure
                                    .as_ref()
                                    .is_some_and(|failure| failure.settled_by(listing, &listed))
                                {
                                    section.failure = None;
                                }
                                section.leftovers = Some(listed);
                                section.checked_at = age::seconds(ticker::wall_now(cx));
                                section.listed_hosts = match container_hosts(cx) {
                                    Hosts::Listed(hosts) => {
                                        Some(hosts.iter().map(|(host, _)| address(host)).collect())
                                    }
                                    Hosts::Reading | Hosts::Unreadable(_) => None,
                                };
                                section.leftover_error = None;
                                section.refresh_focus.take_over(cx);
                            }
                            Err(reason) => section.leftover_error = Some(reason),
                        }
                        cx.notify();
                    }
                });
            },
        );
    }

    /// The names of the container hosts the last listing says nothing about: the ones the helm did not ask, then the
    /// ones that joined or moved since ([`Containers::listed_hosts`]).
    fn not_checked(&self, cx: &App) -> Vec<String> {
        let Some(listed) = &self.leftovers else {
            return Vec::new();
        };
        let mut names: Vec<String> = listed
            .not_asked
            .iter()
            .map(|host| host.name.clone())
            .collect();
        if let (Some(known), Hosts::Listed(hosts)) = (&self.listed_hosts, container_hosts(cx)) {
            for (host, _) in hosts {
                if !known.contains(&address(host))
                    && !listed.not_asked.iter().any(|skipped| skipped.id == host.id)
                {
                    names.push(host.name.clone());
                }
            }
        }
        names
    }

    /// Ask about the row the user saw when pressing Delete. Refresh stays
    /// usable while the question is open, so the answer carries its own target.
    fn ask(
        &mut self,
        row: ContainerLeftoverView,
        description: Description,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.deleting.is_some() {
            return;
        }
        self.failure = None;
        let section = cx.weak_entity();
        let name = HostText::from_host(row.name.clone());
        let question = Question::new(
            HostSentence::new("containers-delete-name")
                .text("Delete container ")
                .host(&name)
                .text("?"),
            Answer::new(
                "Delete container",
                HoverHelp::tooltip("Delete the whole container and its files"),
                Tier::Danger,
            ),
            row,
        )
        .line(description.details)
        .line(HostSentence::new("containers-delete-consequence").text(description.warning))
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep this container"),
            Tier::Neutral,
        ))
        .loud()
        // Deleting a container cannot be undone, so focus starts on Cancel (R-DNXMR, R-4PAGG).
        .starts_on_cancel();
        let question = prompt::ask_inline(
            question,
            mark,
            move |row, _, cx| {
                let _ = section.update(cx, |section, cx| section.delete(row, cx));
            },
            window,
            cx,
        );
        // While the question was open focus was on its answers, so a read that dropped a row moved nothing then. The
        // answer gives focus back to where it was, which on macOS need not be this row's Delete.
        question.on_answered(cx, |section, cx| section.refresh_focus.take_over(cx));
        self.question = Some(question);
        cx.notify();
    }

    /// The user confirmed deleting `row`: send its Delete (the module docs).
    fn delete(&mut self, row: ContainerLeftoverView, cx: &mut Context<Self>) {
        if self.deleting.is_some() {
            return;
        }
        let request = match delete_request(&row) {
            Ok(request) => request,
            Err(error) => {
                self.failed(&row, HostText::from_host(error.to_string()));
                cx.notify();
                return;
            }
        };
        let section = cx.weak_entity();
        let target = (row.place, row.id.clone());
        let sent = crate::operations::send_unordered(
            Method::Delete,
            request.path,
            request.body,
            request.shown,
            cx,
            move |answer, cx| {
                let _ = section.update(cx, |section, cx| {
                    section.deleting = None;
                    match answer {
                        Ok(_) => {
                            // The follow-up read can fail. A container this section just deleted must stay gone.
                            if let Some(listed) = &mut section.leftovers {
                                listed
                                    .containers
                                    .retain(|entry| entry.place != row.place || entry.id != row.id);
                                // An empty cache after Delete says nothing about the next complete listing.
                                if listed.containers.is_empty() {
                                    section.leftovers = None;
                                    section.checked_at = None;
                                }
                            }
                            section.refresh_focus.take_over(cx);
                            section.read_leftovers(cx);
                        }
                        Err(reason) => section.failed(&row, reason),
                    }
                    cx.notify();
                });
            },
        );
        self.deleting = sent.then_some(target);
        cx.notify();
    }

    /// Keep `reason` as why the Delete of `row` did not finish ([`Failure`]).
    fn failed(&mut self, row: &ContainerLeftoverView, reason: HostText) {
        self.failure = Some(Failure {
            reason,
            container: (row.place, row.id.clone()),
            listing: self.listing,
        });
    }

    /// One container host's row: its name, its state as its pushed check says ([`state`]), and "· Refreshing…" while
    /// a check of it runs (`.recipe-row`). Under them, the warning that sessions there may end at logout, if the check
    /// found that ([`lingering::warning`]).
    /// Use the raw fields for a duplicate ID. The plain check reason already
    /// spells out spaces and would escape a second time as host text.
    fn host_row(host: &HostView, check: &ContainerCheckView, cx: &App) -> Div {
        let palette = theme::palette(cx);
        let id = format!("containers-host-{}-state", host.id);
        let reason_id = ElementId::Name(format!("{id}-reason").into());
        let state = match (&check.duplicate_identity, state(check)) {
            (Some(duplicate), _) => host_text::duplicate_identity_sentence(reason_id, duplicate),
            (None, Some(reason)) => {
                HostSentence::new(reason_id).host(&HostText::from_host(reason.to_owned()))
            }
            (None, None) => {
                HostSentence::new(ElementId::Name(format!("{id}-ready").into())).text("Ready")
            }
        };
        let row = div()
            .flex()
            .items_center()
            .gap(px(ROW_GAP))
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .child(
                div()
                    .flex_none()
                    .size(px(8.))
                    .rounded_full()
                    .bg(theme::color(crate::hosts::identity::tint(
                        host.color, palette,
                    ))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(host_text::element(&HostText::from_host(host.name.clone()))),
            )
            .child(
                div()
                    .id(ElementId::Name(id.into()))
                    .role(Role::Status)
                    .aria_label(state.accessible_name())
                    .max_w(gpui::relative(0.60))
                    .min_w_0()
                    .text_color(theme::color(if check.usable {
                        palette.ok
                    } else {
                        palette.warn
                    }))
                    .child(state),
            )
            // No leading space: the old span's " · " lost its space at the start of its flex item, and the row's gap
            // already separates it, as it did there.
            .children(check.refreshing.then(|| div().child("· Refreshing…")));
        div()
            .flex()
            .flex_col()
            .gap(px(WARNING_GAP))
            .min_w_0()
            .child(row)
            .children(lingering::warning(host, lingering::Surface::Settings, cx))
    }

    /// Put the facts that distinguish similar generated names next to Delete.
    fn leftover_row(&self, row: &ContainerLeftoverView, zone: Zone, cx: &Context<Self>) -> Div {
        let weak = cx.weak_entity();
        let asked = row.clone();
        let id = format!("containers-leftover-{}-{}", row.place.key(), row.id);
        let delete = format!("{id}-delete");
        let description = describe(row, zone, cx);
        let details = description.details.clone().with_id(format!("{id}-details"));
        let palette = theme::palette(cx);
        let deleting = self
            .deleting
            .as_ref()
            .is_some_and(|(place, id)| *place == row.place && *id == row.id);
        // Reserve the neutral button and gap, then return that space
        // to the row as margin. Both lines wrap at a known width without repeated
        // sizing probes across the whole list (R-44AXK).
        let button_width = if deleting { 88. } else { 60. };
        let reserved = px(button_width + ROW_GAP);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(ROW_GAP))
            .text_size(metrics::TEXT_MD)
            .debug_selector(move || id)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .flex_none()
                    .pr(reserved)
                    .mr(-reserved)
                    .min_w_0()
                    .gap(px(WARNING_GAP))
                    .child(
                        div()
                            .text_color(theme::color(palette.fg_0))
                            .child(host_text::element(&HostText::from_host(row.name.clone()))),
                    )
                    .child(
                        div()
                            .text_size(metrics::TEXT_SM)
                            .text_color(theme::color(palette.fg_1))
                            .child(details),
                    ),
            )
            .child(
                Button::new(
                    delete,
                    if deleting { "Deleting…" } else { "Delete" },
                    HoverHelp::tooltip(if deleting {
                        "Deleting this container and its files"
                    } else {
                        description.delete_help
                    }),
                    Role::Button,
                )
                .tier(Tier::Neutral)
                // Busy, not disabled, so the Delete that was confirmed gets focus back from the question and keeps it
                // (R-7P3DR).
                .busy(self.deleting.is_some())
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    let asked = asked.clone();
                    let _ = weak.update(cx, |section, cx| {
                        section.ask(asked, description.clone(), &mark, window, cx)
                    });
                }),
            )
    }

    /// A card's empty or loading row, with its words exposed as a status.
    fn status(id: &'static str, text: impl Into<SharedString>, cx: &App) -> gpui::Stateful<Div> {
        let text = text.into();
        let palette = theme::palette(cx);
        div()
            .id(id)
            .debug_selector(move || id.to_owned())
            .role(Role::Status)
            .aria_label(text.clone())
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .child(text)
    }

    /// A failure in the helm's words under `id`, drawn as Settings draws the helm's refusals
    /// ([`choices::host_failure_line`]): the old `.checkout-root-error` line's danger ink at the help's size.
    fn failure_line(id: &'static str, reason: &HostText, cx: &App) -> gpui::Stateful<Div> {
        choices::host_failure_line(id, HostSentence::new(id).host_lines(reason), cx)
    }

    /// Both headings start the same round, including checks of the hosts.
    fn refresh_button(&self, id: &'static str, cx: &Context<Self>) -> Button {
        let weak = cx.weak_entity();
        Button::new(
            id,
            "Refresh",
            HoverHelp::tooltip("Refresh Podman status and containers not on this helm"),
            Role::Button,
        )
        .tier(Tier::Neutral)
        // Busy, not disabled, so a Refresh pressed by keyboard keeps focus while its listing is out (R-7P3DR).
        .busy(self.deleting.is_some() || self.checking)
        .on_click(move |_, _, cx| {
            let _ = weak.update(cx, |section, cx| section.refresh(cx));
        })
    }
}

impl Render for Containers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refresh = self
            .refresh_button("containers-refresh", cx)
            .focus(&self.refresh_focus.refresh);

        self.lingering_drawn.clear();
        let hosts: Vec<_> = match (&self.refused, container_hosts(cx)) {
            (Some(refused), _) => vec![
                Self::failure_line("containers-hosts-error", &refused.reason, cx)
                    .into_any_element(),
            ],
            (None, Hosts::Reading) => vec![
                Self::status("containers-hosts-reading", "Loading container hosts…", cx)
                    .into_any_element(),
            ],
            (None, Hosts::Unreadable(reason)) => {
                vec![Self::failure_line("containers-hosts-error", &reason, cx).into_any_element()]
            }
            (None, Hosts::Listed(listed)) => listed
                .iter()
                .map(|(host, check)| {
                    if lingering::button(check).is_some() {
                        self.lingering_drawn.insert(host.id);
                    }
                    Self::host_row(host, check, cx).into_any_element()
                })
                .collect(),
        };

        let local_refresh = self
            .refresh_button("containers-leftovers-refresh", cx)
            .compact();
        let heading = card::heading(
            LEFTOVERS_LABEL,
            None,
            Some(local_refresh.into_any_element()),
            cx,
        )
        .id("containers-leftovers-heading")
        .role(Role::Heading)
        .aria_label(LEFTOVERS_LABEL);
        let not_asked = self.not_checked(cx);
        let zone = local_time::zone(cx);
        // A refresh keeps the previous rows and error visible, but replaces an empty result with progress.
        let status = if self.checking {
            Some(Self::status(
                "containers-leftovers-reading",
                "Checking…",
                cx,
            ))
        } else if self
            .leftovers
            .as_ref()
            .is_some_and(|listed| listed.containers.is_empty())
            && not_asked.is_empty()
            && self.leftover_error.is_none()
        {
            let words = match self.checked_at {
                Some(at) => format!("None found · checked {}", local_time::clock(at, zone)),
                None => "None found".to_owned(),
            };
            Some(Self::status("containers-leftovers-none", words, cx))
        } else {
            None
        };
        let rows = self
            .leftovers
            .iter()
            .flat_map(|listed| &listed.containers)
            .map(|row| self.leftover_row(row, zone, cx).into_any_element());
        let leftovers = super::editing::measured_group(&self.leftovers_bounds)
            .id("containers-leftovers")
            .role(Role::Region)
            .aria_label("Containers not on this helm")
            .flex()
            .flex_col()
            .min_w_0()
            .gap(px(8.))
            .child(heading)
            .child(card::rows(
                status
                    .into_iter()
                    .map(IntoElement::into_any_element)
                    .chain(rows)
                    .chain(not_checked_line(&not_asked, cx).map(IntoElement::into_any_element))
                    .chain(self.leftover_error.as_ref().map(|reason| {
                        Self::failure_line("containers-leftovers-error", reason, cx)
                            .into_any_element()
                    }))
                    .chain(
                        self.question
                            .as_ref()
                            .filter(|question| question.is_open(cx))
                            .cloned()
                            .map(IntoElement::into_any_element),
                    )
                    .chain(self.failure.as_ref().map(|failure| {
                        Self::failure_line("containers-delete-error", &failure.reason, cx)
                            .into_any_element()
                    })),
                cx,
            ))
            .child(choices::help(LEFTOVERS_HELP, cx));

        div()
            .id("containers")
            .role(Role::Region)
            .aria_label("Containers")
            .flex()
            .flex_col()
            .gap(px(PART_GAP))
            .w_full()
            .min_w_0()
            .child(choices::help(HELP, cx))
            .child(
                div()
                    .id("containers-hosts")
                    .role(Role::Region)
                    .aria_label("Container hosts")
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(card::heading(
                        "Container hosts",
                        None,
                        Some(refresh.into_any_element()),
                        cx,
                    ))
                    .children((!hosts.is_empty()).then(|| card::rows(hosts, cx))),
            )
            .child(leftovers)
    }
}

/// The line naming `hosts`, the container hosts the last listing says nothing about, if any: one of them may still
/// hold a leftover. It stands where "None found" would, so it is a status as that is.
fn not_checked_line(hosts: &[String], cx: &App) -> Option<impl IntoElement> {
    const ID: &str = "containers-leftovers-not-checked";
    if hosts.is_empty() {
        return None;
    }
    let mut line =
        HostSentence::new("containers-leftovers-not-checked-words").text("Not checked: ");
    for (index, host) in hosts.iter().enumerate() {
        if index > 0 {
            line = line.text(", ");
        }
        line = line.host(&HostText::from_host(host.clone()));
    }
    let palette = theme::palette(cx);
    Some(
        div()
            .id(ID)
            .debug_selector(|| ID.to_owned())
            .role(Role::Status)
            .aria_label(line.accessible_name())
            .text_size(metrics::TEXT_MD)
            .text_color(theme::color(palette.fg_0))
            .child(line),
    )
}

/// `host` at its current address ([`Address`]).
fn address(host: &HostView) -> Address {
    (host.id, host.destination.clone())
}

/// The container hosts as the section lists them ([`container_hosts`]), borrowed from the store.
enum Hosts<'a> {
    /// The hosts collection has not arrived yet.
    Reading,
    /// The helm could not read its hosts, in its words.
    Unreadable(HostText),
    /// Each container host, in the registry's order, with its pushed check.
    Listed(Vec<(&'a HostView, &'a ContainerCheckView)>),
}

/// The pushed hosts that can hold containers ([`HostKind::holds_containers`], the rule the launcher picks container
/// hosts by too), each with the Podman check the helm pushes for exactly those hosts (the module docs), or why there
/// are none to show: the hosts collection not read yet, or read and unavailable, in which case what it lists proves
/// nothing and the helm's reason shows instead, as the old places read's failure did. A host pushed without a check,
/// which the helm never sends, is left out rather than drawn with a made-up state.
fn container_hosts(cx: &App) -> Hosts<'_> {
    let Some(store) = session::current_store(cx) else {
        return Hosts::Reading;
    };
    let collections = store.read(cx).collections();
    let Some(meta) = collections.meta(Collection::Hosts) else {
        return Hosts::Reading;
    };
    if let Availability::Unavailable { error } = &meta.availability {
        return Hosts::Unreadable(HostText::from_host(error.as_str()));
    }
    Hosts::Listed(
        collections
            .ordered::<HostView>()
            .into_iter()
            .filter(|host| HostKind::of(host).holds_containers())
            .filter_map(|host| Some((host, host.container_check.as_ref()?)))
            .collect(),
    )
}

/// The ids of the container hosts Containers lists ([`container_hosts`]), for a caller that asks for all their checks:
/// none while the hosts collection is missing, or unavailable and so possibly listing hosts that are gone.
pub(super) fn container_host_ids(cx: &App) -> Vec<i64> {
    match container_hosts(cx) {
        Hosts::Listed(listed) => listed.into_iter().map(|(host, _)| host.id).collect(),
        Hosts::Reading | Hosts::Unreadable(_) => Vec::new(),
    }
}

/// Ask the helm to check each of `hosts` again in the background (`POST /api/hosts/{id}/podman-probe`), as the old
/// Settings did when it opened and on Containers' Refresh. The one way the GUI starts a Podman check: the helm checks a
/// host on its own only when a container launch or reconnect needs it, so the GUI asks for the rest.
///
/// The contract, for every caller:
///
/// - **The caller picks the hosts**, from the pushed hosts that can hold containers: every one, or only those whose
///   current address has no result, as Containers does for a host added while it is open. Nothing is filtered here.
///   A caller must send nothing while the hosts collection is unavailable, since the entries it still lists may be
///   gone.
/// - **The result arrives through the push, not here.** The helm answers each request at once and runs the check in
///   the background; its outcome reaches the host's `container_check` in the hosts collection. So an answer only says
///   whether the check was asked for.
/// - **Each refusal goes to `on_refused`, with its host**, once per refused request, after the calling update has
///   returned; an accepted request calls nothing. What a refusal does is the caller's: Containers shows it in place of
///   its hosts until a newer result for that host is pushed, the host leaves the pushed list, or the next Refresh;
///   Recipes only logs it, since each place keeps the reason of its host's last check.
/// - **Without a UI session nothing is sent**, and nothing is called: a reset is about to close whatever asked.
pub(crate) fn check_container_hosts(
    hosts: impl IntoIterator<Item = i64>,
    cx: &mut App,
    on_refused: impl Fn(i64, HostText, &mut App) + 'static,
) {
    let on_refused = Rc::new(on_refused);
    for host in hosts {
        // A numeric segment always makes a path; the check is the type's, not a case that can happen here.
        let Ok(path) = ApiPath::api(&["hosts", &host.to_string(), "podman-probe"]) else {
            continue;
        };
        let on_refused = on_refused.clone();
        let shown = "POST /api/hosts/[host]/podman-probe";
        let sent =
            crate::operations::send(Method::Post, path, None, shown, cx, move |answer, cx| {
                if let Err(reason) = answer {
                    on_refused(host, reason, cx);
                }
            });
        if !sent {
            return;
        }
    }
}

/// Whether the push has ended `refused`: its host is no longer listed, or has a result other than the one it had when
/// the check was asked for. While the hosts list is missing or unavailable nothing is known, so the refusal stands.
fn superseded(refused: &Refused, cx: &App) -> bool {
    match container_hosts(cx) {
        Hosts::Listed(listed) => !listed
            .iter()
            .any(|(host, check)| host.id == refused.host && check.checked_at == refused.checked_at),
        Hosts::Reading | Hosts::Unreadable(_) => false,
    }
}

/// Why a host whose pushed check is `check` cannot run containers, in the helm's words, or `None` when it can (Ready):
/// the rule the helm's places read applied to the same check, its reason or, before any check of the host's current
/// address has passed or failed, [`NEEDS_CHECK`].
fn state(check: &ContainerCheckView) -> Option<&str> {
    if check.usable {
        None
    } else {
        Some(check.reason.as_deref().unwrap_or(NEEDS_CHECK))
    }
}

/// The request that deletes one leftover, as [`delete_request`] builds it.
struct DeleteRequest {
    path: ApiPath,
    body: Option<serde_json::Value>,
    /// How a refusal without words names the request.
    shown: &'static str,
}

/// The request that deletes `row`: ordinary host removal for a leftover with a host row, `DELETE
/// /api/container-orphans` with its place and canonical id for one without (the module docs).
fn delete_request(row: &ContainerLeftoverView) -> Result<DeleteRequest, PathError> {
    Ok(match row.host {
        Some(host) => DeleteRequest {
            path: ApiPath::api(&["hosts", &host.to_string()])?,
            body: None,
            shown: "DELETE /api/hosts/[host]",
        },
        None => DeleteRequest {
            path: ApiPath::api(&["container-orphans"])?,
            body: Some(serde_json::json!({ "place": row.place, "id": row.id })),
            shown: "DELETE /api/container-orphans",
        },
    })
}
