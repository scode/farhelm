//! The desktop app's updater as the window sees it: whether one runs, the readout it last published, and the commands
//! the window sends it. The updater itself, with its schedule, its downloads and its installs, is the desktop crate's
//! (`farhelm_desktop::updater`); everything here crosses the bootstrap's `Host` as plain values and callbacks, because
//! the GUI crate runs no threads and reads no clock.
//!
//! Only the desktop decides whether the installed Mac release can update. A moved release gets a passive warning
//! instead of an updater (R-K1TMQ in `crates/farhelm-desktop/src/updater/CONTRACT.md`). Like a development build
//! or the Linux app it has a plain version (R-VA304) and no App section in Settings (R-AP3N5).
//!
//! The entry points other areas call are the plain functions below: [`runs`] for whether to draw a control at all,
//! [`check_now`] for every on-demand route (the version readout, Settings → App, the `?` menu's Check for updates and
//! the local host row's Update), and [`automatic_updates`] with [`set_automatic_updates`] for Settings → App. The
//! version readout (`update_readout::view`) holds the [`entity`], reads its [`Updater::readout`] and redraws when it
//! notifies; what it shows for a while after a result (Up to date's
//! five seconds, a dismissed failure) is its own presentation state, timed by the ticker, never kept here.

use std::future::Future;
use std::pin::Pin;

use gpui::{App, AppContext as _, Entity, Global, Task};

use crate::update_readout::Readout;

pub mod notes;

/// What the desktop found at launch. A moved copy has no feed to follow and no commands to run.
#[allow(
    clippy::large_enum_variant,
    reason = "one value per launch, taken apart as the window opens; boxing would only add an allocation"
)]
pub enum UpdateSource {
    Active(UpdaterHost),
    Moved(MovedApp),
}

/// What was at the usual installation path when this other copy opened (R-T6ZEB).
/// The sidebar can give conditional advice, but the destination may have changed since launch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MovedApp {
    /// No entry at the destination.
    Vacant,
    /// A complete, readable installation with an Installed version.
    Installed,
    /// The destination is occupied by something else or could not be checked.
    Uncertain,
}

impl Global for MovedApp {}

/// The next readout the updater publishes: resolves when its state changes, with the readout for the state it has
/// then (latest wins: changes in between are not reported one by one), or with `None` once the updater has stopped
/// publishing, after which it is not called again. Called again only once the previous call's future has resolved: the
/// desktop's feed keeps one subscription between calls, and a call made while another waits, or after one was dropped
/// unfinished, finds it gone and ends the feed.
pub type NextReadout = Box<dyn FnMut() -> Pin<Box<dyn Future<Output = Option<Readout>>>>>;

/// What the desktop hands the window when it started an updater: its feed and its commands. Each command runs on the
/// main thread and must return at once; slow work belongs to the updater's own worker.
pub struct UpdaterHost {
    /// The readout the updater publishes when the window opens; the window shows it until [`Self::next_readout`]
    /// brings another.
    pub first_readout: Readout,
    /// The feed of later readouts.
    pub next_readout: NextReadout,
    /// Check for a newer release now, and install it when there is one (every on-demand route does both).
    pub check_now: Box<dyn Fn()>,
    /// Start reopening the app once it has quit, for Restart to update. `true` means the app should now quit; `false`
    /// means the restart could not start (the updater's readout then says why), and the app must stay open, since
    /// quitting would leave it closed.
    pub restart_to_update: Box<dyn Fn() -> bool>,
    /// Whether automatic updates are on, from the app's own state. Read once, when the updater is kept: only this
    /// window changes the setting (through [`Self::set_automatic_updates`]), so the kept value follows its changes.
    pub automatic_updates: Box<dyn Fn() -> bool>,
    /// Turn automatic updates on or off; a failure carries a short reason for the setting's control to show, and the
    /// setting then stays as it was.
    pub set_automatic_updates: Box<dyn Fn(bool) -> Result<(), String>>,
    /// Stable installs can request release highlights without performing an update check.
    pub upgrade_notes: Option<notes::UpgradeNotesHost>,
}

/// The running updater's state on the window side: the readout it published last and its commands, with the task that
/// follows its feed. Views observe the entity, which notifies on every new readout.
pub struct Updater {
    readout: Readout,
    /// The automatic-updates setting as last read or saved, so a view drawing the switch reads no file.
    automatic: bool,
    check_now: Box<dyn Fn()>,
    restart_to_update: Box<dyn Fn() -> bool>,
    set_automatic_updates: Box<dyn Fn(bool) -> Result<(), String>>,
    upgrade_notes: Option<notes::UpgradeNotesHost>,
    _feed: Task<()>,
}

impl Updater {
    /// The readout the updater published last.
    pub fn readout(&self) -> &Readout {
        &self.readout
    }
}

/// The updater entity, present only while an updater runs.
struct Kept(Entity<Updater>);

impl Global for Kept {}

/// Keep the active updater and follow its feed for the app's life. Tests may pass `None` to leave it absent.
pub(crate) fn keep(host: Option<UpdaterHost>, cx: &mut App) {
    let Some(host) = host else {
        return;
    };
    let UpdaterHost {
        first_readout,
        mut next_readout,
        check_now,
        restart_to_update,
        automatic_updates,
        set_automatic_updates,
        upgrade_notes,
    } = host;
    let updater = cx.new(|cx| Updater {
        readout: first_readout,
        automatic: automatic_updates(),
        check_now,
        restart_to_update,
        set_automatic_updates,
        upgrade_notes,
        _feed: cx.spawn(async move |updater, cx| {
            while let Some(readout) = next_readout().await {
                // An updater state change that leaves the readout as it was (a record refresh, say) redraws nothing.
                let shown = updater.update(cx, |updater: &mut Updater, cx| {
                    if updater.readout != readout {
                        updater.readout = readout;
                        cx.notify();
                    }
                });
                if shown.is_err() {
                    break;
                }
            }
        }),
    });
    cx.set_global(Kept(updater));
}

/// Only a running updater enables the controls. A location warning alone leaves them unavailable.
pub fn runs(cx: &App) -> bool {
    cx.has_global::<Kept>()
}

/// The updater entity, for a view that redraws when the readout changes; `None` when no updater runs.
pub fn entity(cx: &App) -> Option<Entity<Updater>> {
    cx.try_global::<Kept>().map(|Kept(updater)| updater.clone())
}

/// The readout the updater published last; `None` when no updater runs, which the version readout shows as its plain
/// build text.
pub fn readout(cx: &App) -> Option<Readout> {
    entity(cx).map(|updater| updater.read(cx).readout.clone())
}

/// Check for a newer release now and install it if there is one. Does nothing when no updater runs (the controls that
/// call this are not drawn then).
pub fn check_now(cx: &App) {
    if let Some(updater) = entity(cx) {
        (updater.read(cx).check_now)();
    }
}

/// Keep the relaunch helper behind the same consent as Quit. Once it starts it expects the app to exit.
pub fn restart_to_update(window: &mut gpui::Window, cx: &mut App) {
    super::quit::restart(window, cx);
}

/// Only a successful handoff permits closing the confirmation. The updater reports
/// failure in its readout too, including when there was no question to keep open.
pub(super) fn restart_with(quit: impl FnOnce(&mut App), cx: &mut App) -> bool {
    let started = entity(cx).is_some_and(|updater| (updater.read(cx).restart_to_update)());
    if started {
        quit(cx);
    }
    started
}

/// Whether automatic updates are on; `None` when no updater runs, so Settings → App shows no switch. Cheap enough to
/// call while drawing: it reads the kept value, not the app's state file.
pub fn automatic_updates(cx: &App) -> Option<bool> {
    entity(cx).map(|updater| updater.read(cx).automatic)
}

/// The notes capability, kept with the installed-app gate so Settings and startup ask the same question.
pub fn upgrade_notes(cx: &App) -> Option<&notes::UpgradeNotesHost> {
    let Kept(updater) = cx.try_global::<Kept>()?;
    updater.read(cx).upgrade_notes.as_ref()
}

/// Turn automatic updates on or off, returning a failure's short reason for the switch to show. A saved change is
/// kept and notifies the entity's observers; a failed one leaves the setting as it was. With no updater there is no
/// switch to change, which is an error rather than a silent success.
pub fn set_automatic_updates(on: bool, cx: &mut App) -> Result<(), String> {
    let Some(updater) = entity(cx) else {
        return Err("Automatic updates aren't available in this build.".to_string());
    };
    updater.update(cx, |updater, cx| {
        (updater.set_automatic_updates)(on)?;
        updater.automatic = on;
        cx.notify();
        Ok(())
    })
}

/// An updater entity that shows `readout` for good, for the screenshot goldens. A version readout scene draws several
/// readout states side by side, each over an updater of its own, while the app keeps at most one updater ([`keep`]
/// sets a global). This one is never kept: it follows no feed and its commands do nothing, so nothing a scene does
/// changes what it shows, and the plain functions above, which go through the kept updater, never reach it.
#[cfg(test)]
pub(crate) fn fixture(readout: Readout, cx: &mut App) -> Entity<Updater> {
    cx.new(|_| Updater {
        readout,
        automatic: false,
        check_now: Box::new(|| {}),
        restart_to_update: Box::new(|| false),
        set_automatic_updates: Box::new(|_| Err("a fixture updater saves nothing".to_string())),
        upgrade_notes: None,
        _feed: Task::ready(()),
    })
}

#[cfg(test)]
pub(crate) mod fake;
#[cfg(test)]
mod tests;
