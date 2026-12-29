//! Settings → App shows the running version, the on-demand check and the app's automatic-updates switch. The switch
//! belongs to this app installation. The check shares the sidebar's updater. Its result stays here as long as
//! the updater reports it, even after the short status beside the sidebar version disappears.
//!
//! R-WJQWR (the version row and the app's own setting) and `CONTRACT/app-updates.md` (the shared on-demand check and
//! its progress). The switch keeps the old app's label and hover help from its `settings-app`
//! section at reference commit `24bc0580`.
//!
//! The section exists only while the desktop app's updater runs (`desktop::updates::runs`): the dialog lists App only
//! then, as R-AP3N5 has it ("App appears only in a desktop app whose updater is active"). The switch reads and
//! writes through the updater ([`crate::desktop::updates::automatic_updates`] and
//! [`crate::desktop::updates::set_automatic_updates`]), which keeps the choice in the app's own state file, never the
//! helm, so nothing here goes through the operation store or holds the preference row's key: it is neither refused
//! while a helm save is in flight nor able to refuse one.
//!
//! The write is synchronous and its answer is final, so there is no draft: the switch always shows the setting in force
//! as the updater last read or saved it. A failed write leaves the setting as it was and shows the updater's short
//! reason under the switch until the next press, as the old switch did ("Only a saved choice is shown as the choice").

use farhelm_proto::BUILD_VERSION;
use gpui::{
    App, Div, FocusHandle, ParentElement as _, Role, SharedString, Stateful,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{card, choices, configured};
use crate::components::{Button, HoverHelp, StatusMark, Tier};
use crate::desktop::updates;
use crate::host_text::{HostSentence, HostText};
use crate::theme;
use crate::update_readout::{Activity, InlineStatus, Readout, inline_status};

/// The switch's element id, which tests and the test bridge find it by.
pub(super) const ID: &str = "settings-app-automatic-updates";

/// The failure line's element id.
pub(super) const ERROR_ID: &str = "settings-app-automatic-updates-error";

/// The version mark's id, distinct from the one in the sidebar.
pub(super) const VERSION_ID: &str = "settings-app-version";
/// The Settings check button's id, distinct from the other update controls.
pub(super) const CHECK_ID: &str = "settings-app-check-for-updates";
pub(super) const CHECK_LABEL: &str = "Check for updates";
pub(super) const CHECK_HELP: &str = "Check for and install a newer Farhelm release.";
pub(super) const OUTCOME_ID: &str = "settings-app-update-outcome";

pub(super) const LABEL: &str = "Install updates automatically";

/// The hover help, the old row's `data-tooltip`.
pub(super) const TOOLTIP: &str = "Check for new Farhelm releases at startup and about once a day, and install \
                       them in the background";

/// The help under the switch while it is on.
pub(super) const HELP_ON: &str = "Farhelm checks for a new release when it starts and about once a day, and installs it in the \
                       background. Restarting Farhelm finishes the update.";

/// The help under the switch while it is off: the on-demand routes that still install a release.
pub(super) const HELP_OFF: &str =
    "Farhelm only installs updates when you check manually or run the installer yourself.";

/// What the open dialog keeps for the section: the switch's focus handle, so it stays the same control while the
/// section is hidden and shown again, and the reason the last press was not saved, until the next press.
pub(super) struct AppUpdates {
    pub(super) focus: FocusHandle,
    pub(super) check_focus: FocusHandle,
    failure: Option<SharedString>,
}

impl AppUpdates {
    pub(super) fn new(cx: &mut App) -> Self {
        AppUpdates {
            focus: cx.focus_handle().tab_stop(true),
            check_focus: cx.focus_handle().tab_stop(true),
            failure: None,
        }
    }

    /// The user turned the switch to `on`: write it through the updater. A saved choice clears the last failure; a
    /// failed one keeps the setting as it was and keeps the updater's reason for the line under the switch.
    pub(super) fn set(&mut self, on: bool, cx: &mut App) {
        self.failure = crate::desktop::updates::set_automatic_updates(on, cx)
            .err()
            .map(SharedString::from);
    }
}

/// Only progress replaces the button label. Outcomes have their own line below the button.
fn busy_status(readout: &Readout) -> Option<InlineStatus> {
    inline_status(&readout.activity, readout.update_ready, None).filter(|status| status.spinning())
}

/// Settings has no restart control. A waiting update replaces a successful check here too,
/// but a failed check still needs its reason. Put recovery advice last so any command ends
/// the line. The sidebar owns the live announcement even while Settings is open.
fn outcome(readout: &Readout, cx: &App) -> Option<Stateful<Div>> {
    const READY: &str = "An update is installed and waiting for a restart. Close Settings and select the version \
        at the top of the sidebar to restart, or quit and reopen Farhelm.";
    let line = || HostSentence::new("settings-app-update-words");
    let outcome = match &readout.activity {
        Activity::Checking | Activity::Installing(_) => None,
        Activity::Failed(reason) => {
            let failed = if readout.warning_covers_failure {
                line().text("The update check failed.")
            } else {
                line()
                    .text("The update check failed: ")
                    .host(&HostText::from_host(reason.trim_end_matches('.')))
                    .text(".")
            };
            Some(if readout.update_ready {
                failed.text(" ").text(READY)
            } else {
                failed
            })
        }
        _ if readout.update_ready => Some(line().text(READY)),
        Activity::UpToDate(latest) => Some(
            line()
                .text("Up to date at the last check (Farhelm ")
                .host(&HostText::from_host(latest.as_str()))
                .text(")."),
        ),
        Activity::Idle | Activity::RestartFailed => None,
    };
    let sentence = match &readout.warning {
        Some(warning) => outcome
            .map_or_else(line, |words| words.text(" "))
            .host(&HostText::from_host(warning.as_str())),
        None => outcome?,
    };
    let palette = theme::palette(cx);
    let (role, ink) =
        if matches!(readout.activity, Activity::Failed(_)) || readout.warning.is_some() {
            (Role::Alert, palette.warn_bright)
        } else {
            (Role::Status, palette.fg_1)
        };
    Some(
        choices::outcome_line(OUTCOME_ID, role, theme::color(ink))
            .aria_label(sentence.accessible_name())
            .child(sentence.named_by_parent()),
    )
}

/// Match the geometry of a Settings switch row. Keep the check button's focus through progress so a second keypress
/// cannot land on the automatic-updates switch.
fn version_group(focus: &FocusHandle, cx: &App) -> Div {
    let readout = updates::readout(cx);
    let busy = readout.as_ref().and_then(busy_status);
    let help = "The Farhelm release this app is running.";
    let version = StatusMark::new(
        VERSION_ID,
        BUILD_VERSION,
        HoverHelp::tooltip(help),
        Role::Label,
        BUILD_VERSION,
    )
    .monospace();
    let check = Button::new(
        CHECK_ID,
        busy.map_or(CHECK_LABEL, InlineStatus::text),
        HoverHelp::tooltip(CHECK_HELP),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .focus(focus)
    .busy(busy.is_some())
    .on_click(|_, _, cx| {
        // An update started elsewhere can reach the updater before Settings draws the disabled button.
        if updates::readout(cx)
            .as_ref()
            .and_then(busy_status)
            .is_none()
        {
            updates::check_now(cx);
        }
    });
    let row = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.))
        .min_w_0()
        .child(card::switch_copy("Version", help, cx))
        .child(
            div()
                .flex()
                .items_center()
                .flex_none()
                .gap(px(8.))
                .child(version)
                .child(check),
        );
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .min_w_0()
        .child(row)
        .children(readout.as_ref().and_then(|readout| outcome(readout, cx)))
}

/// Version and automatic updates are rows of the same card. The switch owns the updater's refusal line.
/// The App section only exists while the updater runs.
pub(super) fn section(
    state: &AppUpdates,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Option<[Div; 2]> {
    let on = updates::automatic_updates(cx)?;
    // Space can change the value during a mouse press even though the local save is synchronous.
    let switch = configured::presented_switch(ID, LABEL, TOOLTIP, Some(on), on_toggle, window, cx)
        .focus(&state.focus);
    // The off paragraph explains manual updates. Keep the automatic check schedule audible too.
    let switch = if on {
        switch
    } else {
        switch.accessible_description(format!("{HELP_OFF} When this switch is on, {HELP_ON}"))
    };
    let group = div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .min_w_0()
        .child(card::switch_group(
            ID,
            switch,
            if on { HELP_ON } else { HELP_OFF },
            cx,
        ))
        .children(
            state
                .failure
                .clone()
                .map(|reason| choices::failure_line(ERROR_ID.to_owned(), reason, cx)),
        );
    Some([version_group(&state.check_focus, cx), group])
}
