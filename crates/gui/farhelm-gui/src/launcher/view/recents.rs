//! Choose and restore the recent setups shown in the launcher's command pane and search results.
//!
//! The command pane asks for up to three matches against the draft as it was before a series of clicks.
//! Both lists restore a setup through the
//! draft's ordinary edit methods, including the recorded folder or environment. Taking a row rechecks the current host
//! and history, since a store update can retire the setup between drawing and taking it.

use farhelm_proto::session_requests::LaunchHistoryEntry;
use farhelm_proto::{GithubRepo, LaunchTarget};
use gpui::{App, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px};

use super::{Launcher, host_name_with_phase, search::SetupSource};
use crate::components::HoverHelp;
use crate::host_text::HostSentence;
use crate::launcher::draft::{DestinationKind, Field};
use crate::launcher::recents::{DraftDestination, RecentFilter, placement, retired_setup, strip};

/// Why a recent setup was not taken; the strip and the search each say it in their own place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RecentRefusal {
    /// It carries a container choice: containers are retired, and the setup cannot be launched again as it was.
    Retired,
    /// It is no longer in the chosen host's history as read now: the host or its history changed after the row was
    /// drawn.
    Stale,
    /// This launcher holds a field the setup would change: the destination, which every setup sets, in Replace with
    /// and Restart with, and the agent type too in Restart with. The row is shown and refused rather than left out
    /// (decided by the launcher area on 2026-11-16 for a new environment's setup in Replace with).
    Held,
}

/// Only the empty command pane can use a verified checkout setup retained across suspension.
#[derive(Clone, Copy)]
pub(super) enum RecentSurface {
    CommandPane,
    Search,
}

/// Keep criteria, never rows. History can lose a setup while the user compares choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PinnedRecentFilter {
    before: Criteria,
    filled: Snapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Criteria {
    filter: RecentFilter,
    destination: Destination,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    criteria: Criteria,
    host: Option<i64>,
    target: Option<LaunchTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Destination {
    Folder(String),
    Checkout(Option<GithubRepo>),
}

impl Launcher {
    /// Include the placement even though it selects history upstream of the filter.
    /// A host switch must never carry a comparison into another host's history.
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            criteria: Criteria {
                filter: self.recent_filter(),
                destination: match &self.draft.checkout {
                    None => Destination::Folder(self.draft.folder.value().to_owned()),
                    Some(checkout) => Destination::Checkout(checkout.repo.clone()),
                },
            },
            host: self.draft.host,
            target: self.draft.target.clone(),
        }
    }

    /// Only a change that affects matching ends a comparison. Editing a prompt or
    /// session name should leave the other choices where the user saw them.
    pub(super) fn invalidate_recent_filter(&mut self) {
        if self
            .recent_pin
            .as_ref()
            .is_some_and(|pin| pin.filled != self.snapshot())
        {
            self.recent_pin = None;
        }
    }

    /// Recheck the snapshot on read too, since store updates can change the draft.
    fn visible_criteria(&self) -> Criteria {
        let current = self.snapshot();
        match &self.recent_pin {
            Some(pin) if pin.filled == current => pin.before.clone(),
            _ => current.criteria,
        }
    }

    /// The draft's filter for the recent setups: its agent type, model and effort, and its permission only when the
    /// user chose it (`recents`' module docs).
    fn recent_filter(&self) -> RecentFilter {
        let agent = &self.draft.agent;
        RecentFilter {
            harness: agent.harness,
            custom_agent: agent.custom_agent.clone(),
            model: agent.model.clone(),
            effort: agent.effort_value(),
            permissions: agent.permissions.filter(|_| agent.permissions_explicit),
        }
    }

    /// Recheck on dispatch as a catalog push can arrive after the row was drawn.
    pub(super) fn missing_setup(&self, entry: &LaunchHistoryEntry, cx: &App) -> Option<String> {
        super::super::request::missing_target(
            entry.target.as_ref()?,
            self.store.read(cx).collections(),
        )
    }

    /// Up to three setups matching the draft, each named by the place where it ran. The command pane can still
    /// show those choices in Restart with, where it draws them disabled.
    pub(super) fn recent_rows(&self, cx: &App) -> Vec<(LaunchHistoryEntry, super::HostLabel)> {
        let Some(history) = self.command_pane_history(cx) else {
            return Vec::new();
        };
        let criteria = self.visible_criteria();
        let destination = match &criteria.destination {
            Destination::Folder(folder) => DraftDestination::Folder(folder),
            Destination::Checkout(Some(repo)) => DraftDestination::Repository(repo),
            Destination::Checkout(None) => DraftDestination::RepositoryInput,
        };
        let host = self.chosen_host(cx).map(host_name_with_phase);
        let hosts = self.hosts(cx);
        strip(&history, &criteria.filter, destination, |entry| {
            self.missing_setup(entry, cx).is_some()
        })
        .into_iter()
        .filter_map(|entry| Some((entry.clone(), placement(entry, host.as_ref(), &hosts)?)))
        .collect()
    }

    /// Why `entry` cannot be taken now, if it cannot. Both lists use the same reason when disabling a row and when validating a pick.
    pub(super) fn recent_refusal(
        &self,
        entry: &LaunchHistoryEntry,
        surface: RecentSurface,
        cx: &App,
    ) -> Option<RecentRefusal> {
        if retired_setup(&entry.selection) {
            return Some(RecentRefusal::Retired);
        }
        // The row was drawn from the history as it was; a host change since has dropped that history, and with it the
        // row's claim to this host's folders.
        if !self.recent_offered(entry, surface, cx) {
            return Some(RecentRefusal::Stale);
        }
        // Both lists show the reason before taking a held row and still check it again at dispatch. Every setup
        // carries a destination, so a held one refuses it rather than dropping the setup's folder or repository.
        (self.draft.holds(Field::AgentType) || self.draft.holds(Field::Destination))
            .then_some(RecentRefusal::Held)
    }

    /// Take `entry`: fill the draft with its setup (see the module docs), or change nothing and say why
    /// ([`Self::recent_refusal`]). Enter on a recent setup in the empty command pane presses Launch only after the setup fills successfully.
    pub(super) fn take_recent(
        &mut self,
        entry: &LaunchHistoryEntry,
        surface: RecentSurface,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), RecentRefusal> {
        if let Some(refusal) = self.recent_refusal(entry, surface, cx) {
            return Err(refusal);
        }
        // A recent setup carries its place (R-RHA5A: recipe and place together): a new environment's
        // restores that recipe and place, and any other goes back to Existing host on the host whose history it came
        // from, as the old launcher's did, rather than filling a host's folder into an environment that cannot use it.
        let before = matches!(surface, RecentSurface::CommandPane).then(|| self.visible_criteria());
        let previous_tab = self.draft.tab;
        // Even a same-tab fill can change the destination. Only the Enter that took
        // the highlighted row can launch without seeing the filled form (R-Q6GC6).
        self.launch_revision += 1;
        self.draft.choose_placement(entry.target.clone());
        self.draft
            .restore_recent(&entry.selection, self.catalog.as_deref());
        // A setup taken replaces the agent choices, so the escalation banner goes, as the old strip took it away: its
        // Undo would throw this setup away.
        self.follow_escalation(true, None, None, cx);
        match (&entry.github_repo, &entry.target) {
            (Some(repo), _) => self.draft.choose_repository(repo.clone()),
            // The placement just made the folder the new environment's home, which binds no installation; only a
            // managed checkout chosen before gives way to it.
            (None, Some(_)) => self.draft.choose_destination(DestinationKind::Folder),
            (None, None) => {
                self.take_history_folder(entry.cwd.clone(), cx);
                self.folder_picked();
            }
        }
        self.recent_pin = before.map(|before| PinnedRecentFilter {
            before,
            filled: self.snapshot(),
        });
        self.search_box.source = Some(SetupSource::recent(entry, self.chosen_host(cx)));
        self.notice = None;
        self.drop_typed_model(window, cx);
        self.sync_fields(window, cx);
        self.changed(cx);
        // A different wrapper in the same folder can leave the tracking offer open.
        if let Some(state) = &self.hook_question {
            state.wait_for_frame(cx);
        }
        // Taking a setup can reveal an unanswered offer just before the
        // same Enter launches. Only a surviving choice gets that check.
        if self.draft.tab != previous_tab {
            self.recheck_hook_on_return(crate::focus::Mark::take(cx), window, cx);
        }
        Ok(())
    }
}

/// Keep a short wrapper at the end of the line even when the earlier choices have to shrink. The accessible name
/// and hover help carry the complete text when this display reaches its cap, and the highlighted row's detail footer
/// shows it in full for a keyboard user (R-BW6CV).
pub(super) fn wrapper_tail(wrapper: HostSentence) -> impl IntoElement {
    div()
        .flex_none()
        .max_w(px(144.))
        .truncate()
        .text_ellipsis_middle()
        .child(wrapper)
}

/// Read why a row is disabled first, with the full setup beneath it. Wrapper details can run past the compact
/// tooltip's line limit even on an enabled row, so give those the same unclamped form.
///
/// A setup that ran an experimental integration (`experimental`) explains its badge in a paragraph of its own, after
/// any refusal and before the setup (R-X7A0R, R-4J7VJ): the setup's folder and wrapper are the user's and can be long
/// enough to fill the tooltip before a sentence placed after them.
pub(super) fn recent_hover(
    summary: HostSentence,
    has_wrapper: bool,
    experimental: bool,
    refusal: Option<HostSentence>,
) -> HoverHelp {
    if experimental {
        let hint = HostSentence::new("launcher-recent-hint")
            .text(crate::launcher::words::EXPERIMENTAL_HINT);
        HoverHelp::paragraphs(refusal.into_iter().chain([hint, summary]))
    } else if let Some(reason) = refusal {
        HoverHelp::paragraphs([reason, summary])
    } else if has_wrapper {
        HoverHelp::paragraphs([summary])
    } else {
        HoverHelp::sentence(summary)
    }
}
