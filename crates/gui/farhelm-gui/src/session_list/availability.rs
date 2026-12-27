//! The first press on a session action has two gates. The frame must have shown that offer, and the same action
//! must still be available now. Both use [`SessionAvailability::get`]. A surface chooses which controls to draw
//! (the row menu has no Restart, for instance), never which checks a visible control needs.
//!
//! An answer to an open question is past that first press. It acts on the frozen question and keeps the command's
//! own visible refusals. In particular, silently dropping a confirmed Stop on a failed host lookup would lose the
//! explanation the user needs.

#![warn(clippy::wildcard_enum_match_arm)]

use farhelm_helm_client::Collections;
use farhelm_proto::ui_channel::SessionRow;
use gpui::App;

use super::environment::{self, Environment, StopDisposition};
use super::status::HostLookup;
use super::{menu, replace, restart, retired};
use crate::launcher::{entry, launch::host_lifecycle_refusal};
use crate::session;

/// Name the actual verb the user saw. In particular, a later phase change cannot turn Suspend into Resume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SessionAction {
    Stop,
    StopAndSuspend,
    Restart,
    RestartWith,
    Replace,
    ReplaceWith,
    Clone,
    Delete,
    Suspend,
    Resume,
}

/// A single control can use this alone as its frame's offer. Changes to unrelated actions don't invalidate it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Availability {
    Available,
    Unavailable(Blocker),
}

impl Availability {
    pub(crate) fn is_available(self) -> bool {
        self == Self::Available
    }

    pub(crate) fn blocker(self) -> Option<Blocker> {
        match self {
            Self::Available => None,
            Self::Unavailable(reason) => Some(reason),
        }
    }

    /// A busy toolbar button can still take focus to explain a launch restriction. It cannot dispatch.
    pub(crate) fn is_focusable_wait(self) -> bool {
        self.blocker().is_some_and(Blocker::is_focusable_wait)
    }

    pub(crate) fn reason(self) -> Option<&'static str> {
        self.blocker().map(Blocker::reason)
    }

    /// The row menu gives the full deletion explanation on Clone and Delete. Other items can use the same phase
    /// label as the row, without repeating the full warning down the menu.
    pub(crate) fn menu_reason(self, action: SessionAction) -> Option<&'static str> {
        use SessionAction::*;
        if let Self::Unavailable(Blocker::Deleting(deleting)) = self {
            return Some(match action {
                Clone | Delete => deleting.help,
                Stop | StopAndSuspend | Restart | RestartWith | Replace | ReplaceWith | Suspend
                | Resume => deleting.label,
            });
        }
        self.reason()
    }
}

/// A reason can change how the toolbar handles focus even when two reasons would disable the same action.
/// The two Restart cases leave agent-specific, escaped text with the owners of that text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blocker {
    /// The provider is removing the environment or needs a retry to finish.
    Deleting(environment::Deleting),
    /// The operation needs a running environment or one the launcher can wake.
    EnvFrozen(&'static str),
    /// The registry cannot tell us which Stop is safe.
    StopUnresolved(&'static str),
    /// A stale session listing cannot authorize Stop.
    HostOffline(&'static str),
    /// Another request or question owns this session.
    Busy,
    /// Only Delete survives retirement.
    Retired,
    /// The environment no longer offers this verb, for instance after Suspend.
    WrongVerb,
    /// A pending launch holds this particular host.
    HostLaunch(&'static str),
    /// Direct launches wait for host changes.
    LaunchWait(&'static str),
    /// Opening the launcher also waits for the previous launch to finish.
    LauncherWait(&'static str),
    /// The saved command needs editing before it can replace the session.
    CannotCopy(&'static str),
    /// The session has no usable resume path.
    RestartUnavailable,
    /// The launcher cannot prepare an edited restart for this session.
    RestartWithUnavailable,
}

impl Blocker {
    /// Keep these explanations reachable by keyboard on a busy toolbar button. A menu item still reads as disabled.
    fn is_focusable_wait(self) -> bool {
        use Blocker::*;
        match self {
            LaunchWait(_)
            | LauncherWait(_)
            | CannotCopy(_)
            | RestartUnavailable
            | RestartWithUnavailable => true,
            Deleting(_) | EnvFrozen(_) | StopUnresolved(_) | HostOffline(_) | Busy | Retired
            | WrongVerb | HostLaunch(_) => false,
        }
    }

    /// Plain help for controls without rich text. Restart surfaces use `restart` and `entry` for the two permanent
    /// refusals so that a host-supplied agent name keeps its escaping and element identity.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Self::Deleting(deleting) => deleting.help,
            Self::EnvFrozen(reason)
            | Self::StopUnresolved(reason)
            | Self::HostLaunch(reason)
            | Self::LaunchWait(reason)
            | Self::LauncherWait(reason)
            | Self::CannotCopy(reason) => reason,
            Self::HostOffline(reason) => reason,
            Self::Busy => "Wait for the current action on this session to finish.",
            Self::Retired => "You can only delete this retired session",
            Self::WrongVerb => "This action is unavailable in the host's current state",
            Self::RestartUnavailable => "This session can't resume its conversation",
            Self::RestartWithUnavailable => "This session can't restart with different settings",
        }
    }
}

/// The drawn session, Stop verb, environment toggle and Delete lane travel in [`menu::Actionable`]. The frame
/// also compares these facts that can change independently of it, including the header's open question.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct OfferSnapshot {
    availability: SessionAvailability,
    asking: Option<SessionAction>,
}

impl OfferSnapshot {
    /// Even with every action held, switching which button owns the question changes the shown control.
    pub(crate) fn with_question(self, asking: Option<SessionAction>) -> Self {
        Self { asking, ..self }
    }
}

/// Read the store and launcher once per set of controls. All choices, including the ones made on a live recheck,
/// are pure functions of these inputs. No handle here keeps a store or a window alive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct SessionAvailability {
    /// The session-wide hold also applies to metadata controls like Rename.
    pub(crate) busy: bool,
    /// Determines which Stop the surface may draw, even when disabled.
    pub(crate) stop: StopDisposition<environment::Shown>,
    /// Captures the environment and its current Suspend or Resume choice.
    pub(crate) environment: Option<environment::Shown>,
    /// The narrow header can give back the width reserved for Stop progress while the environment is frozen.
    pub(crate) frozen: bool,
    /// Keep the explanation in the snapshot. A provider answer can change
    /// while the same stale row and connection phase remain on screen.
    offline_stop: Option<&'static str>,
    retired: bool,
    restart: bool,
    restart_with: bool,
    cannot_copy: Option<&'static str>,
    launch_wait: Option<&'static str>,
    launcher_wait: Option<&'static str>,
    host_launch: Option<&'static str>,
    deleting: Option<environment::Deleting>,
    frozen_reason: Option<&'static str>,
    permits_preparation: bool,
    resume: bool,
}

const OFFLINE_STOP: &str = "Wait for this session to reconnect to its host";

/// The recovery card has room for one Replace control. A launch that can't be copied needs the editor.
pub(crate) fn offers_replace_with(row: &SessionRow) -> bool {
    replace::unavailable(row).is_some()
}

impl SessionAvailability {
    /// `launcher_wait` is [`menu::launcher_wait`] from the same draw. It needs mutable access to the app before
    /// the caller borrows the row and collections.
    pub(crate) fn of(
        key: &str,
        row: &SessionRow,
        collections: &Collections,
        launcher_wait: Option<&'static str>,
        cx: &App,
    ) -> Self {
        let env = Environment::of(row, collections);
        let pending = env.and_then(|e| environment::pending(key, e, cx));
        let cannot_copy = replace::unavailable(row);
        let deleting = env.and_then(Environment::deleting);
        let frozen_reason = env.filter(|e| e.frozen()).map(|e| {
            if let Some(deleting) = deleting {
                deleting.help
            } else if e.stopped() {
                e.ui.stopped_evidence()
            } else if e.suspended() {
                e.ui.session_suspended_help()
            } else {
                pending.map_or(
                    "Wait for the host to finish changing state",
                    environment::Pending::label,
                )
            }
        });
        Self {
            busy: menu::refused(key, cx),
            stop: environment::stop_disposition(row.host, collections).shown(),
            environment: env.map(Environment::shown),
            frozen: frozen_reason.is_some(),
            offline_stop: row.stale.then(|| {
                // Standalone sandboxes also have a Stop button, even though
                // Environment::of only describes session-owned environments.
                if let HostLookup::Known(host) = HostLookup::of(collections, row.host)
                    && let Some(ui) = crate::hosts::identity::phase::missing_environment(host)
                {
                    return ui.missing_stop_help();
                }
                OFFLINE_STOP
            }),
            retired: retired::is(row),
            restart: restart::offered(row),
            restart_with: entry::restart_with_unavailable(key, cx).is_none(),
            cannot_copy,
            launch_wait: menu::launch_wait(cx),
            launcher_wait,
            host_launch: env.and_then(|e| host_lifecycle_refusal(e.host.id, cx)),
            deleting,
            frozen_reason,
            permits_preparation: env.is_none_or(Environment::permits_launch_preparation),
            resume: env.is_some_and(Environment::resumable),
        }
    }

    /// A missing store or row vetoes the press. The caller still uses the drawn row for the request and its guards.
    pub(crate) fn for_live_dispatch(key: &str, cx: &mut App) -> Option<Self> {
        let wait = menu::launcher_wait(cx);
        let collections = session::current_store(cx)?.read(cx).collections();
        Some(Self::of(
            key,
            collections.get::<SessionRow>(key)?,
            collections,
            wait,
            cx,
        ))
    }

    /// Pair with the drawn `Actionable` on a multi-action frame. A single-action site uses just `get`.
    pub(crate) fn snapshot(self) -> OfferSnapshot {
        OfferSnapshot {
            availability: self,
            asking: None,
        }
    }

    /// A disabled main choice can have a usable edited choice. Even when neither works, the menu explains why.
    pub(crate) fn caret_reason(self) -> Option<&'static str> {
        self.deleting
            .map(|d| d.help)
            .or(self.frozen_reason.filter(|_| !self.permits_preparation))
            .or_else(|| self.retired.then_some(Blocker::Retired.reason()))
            .or_else(|| self.busy.then_some(Blocker::Busy.reason()))
    }

    /// The first applicable blocker supplies both the explanation and the focus policy.
    pub(crate) fn get(self, action: SessionAction) -> Availability {
        self.blocker(action)
            .map_or(Availability::Available, Availability::Unavailable)
    }

    /// Deletion owns every control. Otherwise distinguish immediate supervisor operations from launchers that
    /// can wake the host, and from provider operations that can still run with a stale session listing.
    fn blocker(self, action: SessionAction) -> Option<Blocker> {
        use SessionAction::*;
        if let Some(deleting) = self.deleting {
            return Some(Blocker::Deleting(deleting));
        }
        let survives_retirement = match action {
            Delete => true,
            Stop | StopAndSuspend | Restart | RestartWith | Replace | ReplaceWith | Clone
            | Suspend | Resume => false,
        };
        if self.retired && !survives_retirement {
            return Some(Blocker::Retired);
        }
        // A wait ending won't make an incompatible launch resumable. Preserve its specific remedy.
        let blocked_when_frozen = match action {
            Restart if !self.restart => return Some(Blocker::RestartUnavailable),
            RestartWith if !self.restart_with => return Some(Blocker::RestartWithUnavailable),
            Stop | StopAndSuspend | Restart | Replace | Suspend => true,
            RestartWith | ReplaceWith | Resume => !self.permits_preparation,
            Clone | Delete => false,
        };
        if let Some(reason) = self.frozen_reason.filter(|_| blocked_when_frozen) {
            return Some(Blocker::EnvFrozen(reason));
        }
        // The host's registry entry decides which Stop is safe. Reachability alone never authorizes plain Stop.
        let needs_stop = match action {
            Stop | StopAndSuspend => true,
            Restart | RestartWith | Replace | ReplaceWith | Clone | Delete | Suspend | Resume => {
                false
            }
        };
        if needs_stop {
            if let StopDisposition::Unresolved(reason) = self.stop {
                return Some(Blocker::StopUnresolved(reason));
            }
            if let Some(reason) = self.offline_stop {
                return Some(Blocker::HostOffline(reason));
            }
        }
        if self.busy {
            return Some(Blocker::Busy);
        }
        match action {
            Stop => (!matches!(self.stop, StopDisposition::Plain)).then_some(Blocker::WrongVerb),
            StopAndSuspend | Suspend | Resume => {
                if self.environment.is_none() || self.resume != (action == Resume) {
                    return Some(Blocker::WrongVerb);
                }
                self.host_launch.map(Blocker::HostLaunch)
            }
            Restart => self.launch_wait.map(Blocker::LaunchWait),
            Replace => self
                .launch_wait
                .map(Blocker::LaunchWait)
                .or_else(|| self.cannot_copy.map(Blocker::CannotCopy)),
            RestartWith | ReplaceWith | Clone => self.launcher_wait.map(Blocker::LauncherWait),
            Delete => None,
        }
    }
}

/// A standalone host can offer Resume on the unavailable card without giving its sessions environment controls.
/// A failed registry refresh cannot vouch for ownership or for the stale host's phase.
pub(crate) fn standalone_resume(
    key: &str,
    row: &SessionRow,
    collections: &Collections,
    cx: &App,
) -> Option<Availability> {
    let HostLookup::Known(host) = HostLookup::of(collections, row.host) else {
        return None;
    };
    if host.is_session_owned || retired::is(row) || !crate::hosts::offers::resumable(&host.state) {
        return None;
    }
    Some(if menu::refused(key, cx) {
        Availability::Unavailable(Blocker::Busy)
    } else if let Some(reason) = host_lifecycle_refusal(host.id, cx) {
        Availability::Unavailable(Blocker::HostLaunch(reason))
    } else {
        Availability::Available
    })
}

/// A standalone Resume must still name the same session on the same host after presentation.
pub(crate) fn allows_standalone_resume(target: &menu::Actionable, cx: &App) -> bool {
    target.same_session(cx)
        && session::current_store(cx).is_some_and(|store| {
            let collections = store.read(cx).collections();
            collections
                .get::<SessionRow>(&target.key)
                .and_then(|row| standalone_resume(&target.key, row, collections, cx))
                .is_some_and(Availability::is_available)
        })
}

#[cfg(test)]
mod tests {
    use super::super::environment_tests::{Provider, connected, environment_host};
    use super::*;

    /// A container offers both Stop verbs, so the same fixture can expose a check missing from either path.
    /// Keep the two launch waits independent to distinguish opening an editor from sending a plain launch.
    fn running() -> SessionAvailability {
        let host = environment_host(Provider::Container, connected());
        let environment = Environment::of_host(&host).unwrap();
        SessionAvailability {
            busy: false,
            stop: StopDisposition::Plain,
            environment: Some(environment.shown()),
            frozen: false,
            offline_stop: None,
            retired: false,
            restart: true,
            restart_with: true,
            cannot_copy: None,
            launch_wait: None,
            launcher_wait: None,
            host_launch: None,
            deleting: None,
            frozen_reason: None,
            permits_preparation: true,
            resume: false,
        }
    }

    /// Pin both eligibility and the winning reason. A stale listing disables both Stops alone. A frozen host can
    /// still allow launch preparation, a permanent Restart refusal survives either wait, and deletion holds even
    /// Clone and Delete. An enabled action on an earlier frame must not admit a changed offer.
    #[test]
    fn session_action_matrix() {
        use Availability::{Available, Unavailable};
        use Blocker::*;
        use SessionAction::*;
        let actions = [
            Stop,
            StopAndSuspend,
            Restart,
            RestartWith,
            Replace,
            ReplaceWith,
            Clone,
            Delete,
            Suspend,
            Resume,
        ];
        let running = running();
        let offline = SessionAvailability {
            offline_stop: Some(OFFLINE_STOP),
            ..running
        };
        assert!(running.snapshot() != offline.snapshot());
        let unresolved = SessionAvailability {
            stop: StopDisposition::Unresolved("unknown"),
            ..offline
        };
        let paused = SessionAvailability {
            frozen: true,
            frozen_reason: Some("paused"),
            resume: true,
            ..offline
        };
        let changing = SessionAvailability {
            busy: true,
            permits_preparation: false,
            frozen_reason: Some("changing"),
            resume: false,
            ..paused
        };
        let held = SessionAvailability {
            launcher_wait: Some("pending"),
            host_launch: Some("starting"),
            ..running
        };
        let registry_change = SessionAvailability {
            launch_wait: Some("registry"),
            launcher_wait: Some("registry"),
            ..running
        };
        let retired = SessionAvailability {
            retired: true,
            environment: None,
            ..running
        };
        let busy = SessionAvailability {
            busy: true,
            ..running
        };
        for action in actions {
            assert_eq!(
                running.get(action),
                if action == Resume {
                    Unavailable(WrongVerb)
                } else {
                    Available
                },
                "{action:?}"
            );
            assert_eq!(busy.get(action), Unavailable(Busy), "{action:?}");
            assert_eq!(
                retired.get(action),
                if action == Delete {
                    Available
                } else {
                    Unavailable(Retired)
                },
                "{action:?}"
            );
            match action {
                Stop | StopAndSuspend => {
                    assert_eq!(offline.get(action), Unavailable(HostOffline(OFFLINE_STOP)));
                    assert_eq!(
                        unresolved.get(action),
                        Unavailable(StopUnresolved("unknown"))
                    );
                }
                Restart | RestartWith | Replace | ReplaceWith | Clone | Delete | Suspend
                | Resume => assert_eq!(offline.get(action), running.get(action), "{action:?}"),
            }
            let paused_offer = match action {
                Stop | StopAndSuspend | Restart | Replace | Suspend => {
                    Unavailable(EnvFrozen("paused"))
                }
                RestartWith | ReplaceWith | Clone | Delete | Resume => Available,
            };
            assert_eq!(paused.get(action), paused_offer, "{action:?}");
            let changing_reason = match action {
                Clone | Delete => Busy,
                Stop | StopAndSuspend | Restart | RestartWith | Replace | ReplaceWith | Suspend
                | Resume => EnvFrozen("changing"),
            };
            assert_eq!(
                changing.get(action),
                Unavailable(changing_reason),
                "{action:?}"
            );
            let pending_offer = match action {
                StopAndSuspend | Suspend => Unavailable(HostLaunch("starting")),
                Clone | RestartWith | ReplaceWith => Unavailable(LauncherWait("pending")),
                Stop | Restart | Replace | Delete | Resume => running.get(action),
            };
            assert_eq!(held.get(action), pending_offer, "{action:?}");
            let registry_offer = match action {
                Restart | Replace => Unavailable(LaunchWait("registry")),
                Clone | RestartWith | ReplaceWith => Unavailable(LauncherWait("registry")),
                Stop | StopAndSuspend | Delete | Suspend | Resume => running.get(action),
            };
            assert_eq!(registry_change.get(action), registry_offer, "{action:?}");
        }
        assert!(paused.caret_reason().is_none());
        assert_eq!(changing.caret_reason(), Some("changing"));
        assert_eq!(
            SessionAvailability {
                host_launch: Some("starting"),
                ..paused
            }
            .get(Resume),
            Unavailable(HostLaunch("starting"))
        );

        let incompatible = SessionAvailability {
            restart: false,
            restart_with: false,
            cannot_copy: Some("edit"),
            ..running
        };
        assert_eq!(incompatible.get(Replace), Unavailable(CannotCopy("edit")));
        for base in [paused, changing, registry_change] {
            let session = SessionAvailability {
                restart: false,
                restart_with: false,
                ..base
            };
            assert_eq!(session.get(Restart), Unavailable(RestartUnavailable));
            assert_eq!(
                session.get(RestartWith),
                Unavailable(RestartWithUnavailable)
            );
            assert!(session.get(Restart).is_focusable_wait());
            let deleting = environment::Deleting {
                ui: running.environment.unwrap().ui,
                failed: false,
                label: "Deleting",
                help: "deleting",
            };
            let sealed = SessionAvailability {
                deleting: Some(deleting),
                ..session
            };
            for action in actions {
                assert_eq!(
                    sealed.get(action),
                    Unavailable(Deleting(deleting)),
                    "{action:?}"
                );
            }
        }
    }
}
