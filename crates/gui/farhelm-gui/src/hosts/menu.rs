//! A host's actions menu: the muted ⋯ toggle at the end of a Hosts panel row, and the menu it opens beside itself.
//!
//! Ported from the old app's `hosts.rs` (the row's `host-row-menu` toggle, `host_menu_label`,
//! `host_menu_summary_parts` and the menu's items) and the stylesheet's `.host-row-menu` and `.host-row-menu-panel`
//! rules at reference commit `24bc0580`. It follows the session row's menu (`session_list::menu`): a popover of the
//! layer manager anchored beside its toggle, the shared header ([`MenuHeader`]) naming the host, then the commands in a
//! [`Role::Menu`] of their own, each an icon, a label and a description line, walked with Up and Down.
//!
//! [`offers::current_menu_offers`] reads the pushed host, its retained run, and the operation store while this menu
//! draws, so whether each command can act follows the host while the menu is open. Which commands it holds does not:
//! a draw that would show others closes the menu instead ([`HostMenu::unchanged`]; R-2805S), as a session row's menu
//! does, since a setup that ends under the user's pointer would otherwise put Uninstall where Settings was. The header
//! keeps the words it opened with for the same reason, as they wrap and could push every command down. A host whose
//! address changes meanwhile is therefore still named by the old one, so Update and Re-run, which would go to the new
//! address without a question, then start nothing and say so in Hosts ([`HostMenu::address`]).
//!
//! The menu draws Retry first, which tries the host's connection again now (or retries a failed deletion), then Adopt
//! for a mismatched identity, which asks about the identity the menu opened with ([`super::remedies`]), then Re-run on an SSH
//! host or a Tensorlake sandbox whose setup failed, which runs it again ([`super::setup::rerun`]), and on a host whose
//! Update failed, which sends that Update again ([`super::update::rerun`]); Update on a remote host, which updates it
//! without asking (the same request); Settings, which opens the host settings dialog ([`super::settings`]); on the
//! helm's own machine the greyed Update with the reason it is greyed, this platform's way to update it
//! ([`Update::description`]), which sends nothing (R-TSR6T), as is a failed Update's Re-run there; in
//! the installed desktop app, where the app's updater runs, that machine's Update is live instead, "Check for a newer
//! Farhelm and install it", and asks the updater to check now ([`crate::desktop::updates::check_now`]), whose progress
//! and outcome show beside the version readout, so the menu just closes, as the old one did; and on an SSH host, behind
//! a separator in the danger red, Uninstall, which removes Farhelm from the host ([`super::uninstall`]), and Remove,
//! which forgets the host ([`super::remove`]); on a Tensorlake sandbox or a container, Delete sandbox or Delete
//! container in Remove's place, which deletes the machine after a question that always asks (the same module).
//! Commands waiting for host work explain why under the label and on hover. Remove can still act
//! during a pending setup sign-in. A change to the visible explanation closes the menu (R-2805S).
//! While a session launch is in flight anywhere, every command that waits for launches is unavailable too and says so
//! ([`LaunchHold`]; R-X9EF2): all but Settings, the app's own update check, and Suspend and Resume, which wait only for a
//! launch on this host.
//!
//! [`open_menu`] is the entry point. The Hosts panel's row toggle calls it, and so does the host rail's avatar menu,
//! with its own anchor and focus handle. The menu and the settings dialog opened from it both name that control
//! ([`focus::ReturnTo::Control`]), and closing either returns focus to where it was before the menu opened (R-DK175):
//! the control when it held focus then (reached with Tab, or clicked on Linux), and otherwise whatever held focus
//! before the click, as on macOS, where a click leaves a button unfocused. Nothing focuses the control before the menu
//! opens. When the control held focus but is no longer drawn, focus goes home.
//!
//! On a sandbox or container, Suspend or Resume shows after Retry, at its place in the old order
//! ([`super::lifecycle`]). Down and Up on the closed row toggle open the menu on its first or last command, as the old
//! toggle did ([`MenuStart`]). Not ported: the flyout's pointer notch.

use std::rc::Rc;

use farhelm_proto::ui_channel::{HostStateView, HostView};
use gpui::{
    AnyElement, App, AppContext as _, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _,
    WeakEntity, Window, div, prelude::FluentBuilder as _, px,
};

use super::identity::{display_name, phase, row_name};
use super::offers::{self, HostKind, Lifecycle, Offers, Rerun, Update};
use crate::actions::THIS_PLATFORM;
use crate::assets::Icon;
use crate::components::{
    HoverHelp, IconButton, MenuFace, MenuHeader, MenuItem, MenuStart, Role, Tier, menu_separator,
    toggle_arrow_keys,
};
use crate::environment_ui::ProviderUi;
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::session;
use crate::session_list::menu::{LAUNCH_PENDING, waiting_for_launch};

#[cfg(test)]
pub(super) mod tests;

/// Only SSH hosts offer Credentials and Tunnels or let the user change the
/// destination. An unfamiliar host kind has no appearance controls.
fn settings_words(kind: HostKind) -> (&'static str, &'static str) {
    match kind {
        HostKind::Ssh => (
            "Connection, appearance, and permissions",
            "Edit this host's connection, appearance, checkouts, permissions, credentials, and tunnels",
        ),
        HostKind::Local | HostKind::Tensorlake | HostKind::Podman => (
            "Alias, appearance, checkouts, and permissions",
            "Edit this host's alias, appearance, checkouts, and permissions",
        ),
        HostKind::Unrecognized => (
            "Alias, checkouts, and permissions",
            "Edit this host's alias, checkouts, and permissions",
        ),
    }
}

/// `.host-row-menu-panel`'s width, the session row menu's.
const PANEL_WIDTH: f32 = 246.;

/// The toggle's hover help, the old toggle's words.
const TOGGLE_HELP: &str = "Host actions: settings, update, retry, remove and more";

/// Why Update and Re-run start nothing once the host is at another address than the menu names ([`still_at`]), after
/// the command and the host's name.
const ADDRESS_CHANGED: &str = "didn't start because its address changed while the menu was open. \
    Open the menu again to use the new address.";

/// The toggle's right margin (`.host-row-menu`), which with the row's gap before it is the row's trailing gutter.
const TOGGLE_MARGIN: f32 = 2.;

/// The anchor and focus handle of host `id`'s menu toggle, kept in keyed element state for as long as its row is drawn
/// in consecutive frames: made once per frame for each drawn row, before [`toggle`] draws it.
pub(super) fn toggle_parts(id: i64, window: &mut Window, cx: &mut App) -> (Anchor, FocusHandle) {
    let anchor = Anchor::for_element(
        SharedString::from(format!("host-menu-anchor-{id}")),
        window,
        cx,
    )
    .beside();
    let focus = focus::control_handle(
        SharedString::from(format!("host-menu-toggle-{id}-focus-handle")),
        window,
        cx,
    );
    (anchor, focus)
}

/// Host `id`'s menu toggle (named after the host's `name`), as a Hosts panel row draws it: the ghost ⋯ in the quiet
/// ink, always visible (the old `.host-row-menu` had no rule hiding it at rest), drawn pressed while its menu is open
/// (`open`), over `anchor`, the element the menu opens beside, with `focus` as its focus handle ([`toggle_parts`]).
/// A click calls `on_toggle`; Down or Up on the closed toggle calls `on_arrow` with the command the menu starts on.
pub(super) fn toggle(
    id: i64,
    name: &HostSentence,
    open: bool,
    (anchor, focus): &(Anchor, FocusHandle),
    on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    on_arrow: impl Fn(MenuStart, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let button = IconButton::new(
        format!("host-menu-toggle-{id}"),
        Icon::More,
        actions_label(name),
        HoverHelp::tooltip(TOGGLE_HELP).ring_radius(crate::theme::metrics::RADIUS_SM - px(1.)),
        Role::Button,
    )
    .tier(Tier::RowMenu { on_fill: false })
    .expanded(open)
    .focus(focus)
    .on_key_down(toggle_arrow_keys(on_arrow))
    .on_click(move |_, window, cx| on_toggle(window, cx));
    div()
        .relative()
        .flex_none()
        .mr(px(TOGGLE_MARGIN))
        .child(button)
        .child(anchor.track())
        .into_any_element()
}

/// Whether a session launch is in flight anywhere ([`super::launch_in_flight`]), and what that does to the commands of
/// a host's menu that wait for one (R-X9EF2). The menu's start and its drawing both ask this, so focus never starts on a
/// command that is drawn greyed.
///
/// It holds back only a command that could otherwise act: one that is greyed for another reason keeps that reason, such
/// as this machine's Update (R-TSR6T). It is applied to what [`offers`] offers rather than inside it, because the
/// commands' own checks, which read the same offers, refuse a press during a launch with a line of their own.
#[derive(Clone, Copy)]
struct LaunchHold(bool);

/// A busy command gives the same explanation under its label and on hover. The line can
/// wrap, so [`HostMenu::unchanged`] has to compare the descriptions as drawn.
fn explain_busy(item: MenuItem, reason: &'static str) -> MenuItem {
    item.description(reason)
        .help(HoverHelp::tooltip(reason))
        .help_covers_line()
}

impl LaunchHold {
    fn now(cx: &App) -> Self {
        LaunchHold(super::launch_in_flight(cx))
    }

    /// The hold on Update as it is offered: the desktop app's check for its own update touches no host, so no launch
    /// holds it back.
    fn on_update(self, update: Update) -> Self {
        match update {
            Update::Available | Update::Greyed => self,
            Update::CheckForRelease => LaunchHold(false),
        }
    }

    /// Whether a command that is offered `enabled` can act now.
    fn allows(self, enabled: bool) -> bool {
        enabled && !self.0
    }

    /// `item`, a command offered `enabled`, as the menu draws it: greyed when it cannot act now, and with the launch as
    /// its hover help and in its accessible name when only the launch stops it. The label and the description stay, so
    /// a launch that starts or ends under an open menu moves nothing and leaves it open.
    fn draw(self, item: MenuItem, enabled: bool) -> MenuItem {
        let item = item.disabled(!self.allows(enabled));
        if !(enabled && self.0) {
            return item;
        }
        let name = waiting_for_launch(item.label());
        item.help(HoverHelp::tooltip(LAUNCH_PENDING))
            .accessible_name(name)
    }
}

/// Open host `host`'s actions menu beside `anchor`, the control the user acted on, whose focus handle is `opener`:
/// the entry point the Hosts panel's row toggle calls, and the host rail's avatar menu too. `mark` is the [`Mark`]
/// taken in that control's handler.
///
/// Focus starts on the menu's first command that can act, or with [`MenuStart::Last`] (Up on the closed toggle) its
/// last, and the menu names `opener` ([`focus::ReturnTo::Control`]), so closing it returns focus to where it was before
/// the menu opened (R-DK175), to `opener` only if it held focus then, and the settings dialog opened from the menu does
/// the same (see the module docs). Nothing opens, and no focus moves, when the user has moved on since `mark`, the
/// window is inert, the registry does not list the host, or `anchor` is not drawn.
///
/// Why not simply the first command: the old menu started on its first command, which was always Retry, available
/// whenever the host was idle, so it never opened on a greyed command. Here Retry is first too and so is usually where
/// focus starts; when the host is busy, or a session launch is in flight (R-X9EF2), Retry is greyed, and starting on a
/// greyed command would put focus where the menu draws no highlight (a greyed item takes none), so the user could not
/// see where Enter goes. The arrow keys still walk every command, the greyed ones included, as the old menu's did. The
/// same holds from the other end: Up starts on the last command that can act, which is the destructive group's last on
/// an idle host.
///
/// Neither key starts on a destructive command unless a harmless one can act too. When none can, the menu starts on its
/// first command, greyed as it is, whichever key opened it. That is a host that is busy, on which Remove can come to
/// life under the focus: it can act while a check of the host waits for a sign-in answer (R-RKE1Q). A user who opens the
/// menu and presses Enter from habit expects Retry, as on any other host, and with removals set not to ask, that Enter
/// would forget the host.
///
/// Returns the menu's layer, or `None` when nothing opened.
pub fn open_menu(
    host: i64,
    start: MenuStart,
    anchor: Anchor,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let (view, offered) = current(host, cx)?;
    if focus::has_moved_on(mark, cx) {
        return None;
    }
    let retry_focus = cx.focus_handle().tab_stop(true);
    let adopt_focus = cx.focus_handle().tab_stop(true);
    let rerun_focus = cx.focus_handle().tab_stop(true);
    let update_focus = cx.focus_handle().tab_stop(true);
    let settings_focus = cx.focus_handle().tab_stop(true);
    let uninstall_focus = cx.focus_handle().tab_stop(true);
    let remove_focus = cx.focus_handle().tab_stop(true);
    let delete_focus = cx.focus_handle().tab_stop(true);
    let hold = LaunchHold::now(cx);
    // Focus starts on the first command that can act. Retry is offered in every phase but an environment's deletion and
    // can act when the host is idle, no explicit probe runs and no launch is in flight, so that is usually Retry, where the
    // old menu always opened; Adopt, which comes next, can act only when Retry can, so it is never where focus starts.
    // While an environment is being deleted (no Retry), it is the first of Re-run, the live Update and Settings that
    // can act. A greyed command (the local host's Update, or its Re-run of a failed Update) is never where it starts
    // while a harmless one can act (see `open_menu`'s docs). When none can (the host is busy), it starts on the first
    // command drawn: Retry, else a greyed Re-run, Update or Settings. Up walks the same commands from the end, so on an
    // idle host it starts on the destructive group's last (Remove, or the provider's Delete). Adopt and Suspend or
    // Resume are left out: the one never starts (above), and the other sits between Retry and Adopt, so Up reaches it
    // only when nothing after it can act and Down never does. The last three are the destructive ones, marked so in the
    // walk: Remove can act while everything before it waits, and then neither key starts on it (`open_menu`'s docs).
    // During a session launch the held commands count as greyed (`LaunchHold`), so either key starts on Settings, which
    // waits for no launch, unless the app's own update check comes first.
    let mut walk: Vec<(&FocusHandle, bool, bool)> = [
        (
            &retry_focus,
            offered
                .retry
                .map(|_| offered.retry_blocked(&view, cx).is_none()),
            false,
        ),
        (
            &rerun_focus,
            rerun(&view, &offered).map(|(_, enabled)| hold.allows(enabled)),
            false,
        ),
        (
            &update_focus,
            offered
                .update
                .map(|update| hold.on_update(update).allows(update.acts())),
            false,
        ),
        (&settings_focus, Some(offered.settings_enabled), false),
        (
            &uninstall_focus,
            offered.uninstall.map(|enabled| hold.allows(enabled)),
            true,
        ),
        (
            &remove_focus,
            offered.remove.map(|enabled| hold.allows(enabled)),
            true,
        ),
        (
            &delete_focus,
            offered.delete.map(|(_, enabled)| hold.allows(enabled)),
            true,
        ),
    ]
    .into_iter()
    .filter_map(|(focus, acts, destructive)| acts.map(|acts| (focus, acts, destructive)))
    .collect();
    let harmless_acts = walk
        .iter()
        .any(|(_, acts, destructive)| *acts && !destructive);
    if start == MenuStart::Last && harmless_acts {
        walk.reverse();
    }
    // Settings is always drawn, so the walk is never empty.
    let start = walk
        .iter()
        .find(|(_, acts, _)| *acts && harmless_acts)
        .or(walk.first())
        .map_or_else(|| settings_focus.clone(), |(focus, ..)| (*focus).clone());
    let name = row_name(&view);
    let menu = cx.new(|_| HostMenu {
        host,
        header: header(&view, &name),
        address: named_address(&view).map(str::to_owned),
        name,
        drawn: None,
        opener: opener.clone(),
        retry_focus,
        adopt_focus,
        adopt_target: offers::adoptable(&view.state).map(|_| Rc::new(view.clone())),
        takeover_target: super::remedies::TakeoverTarget::of(&view),
        rerun_focus,
        rerun_frame: Default::default(),
        remote_update_description: Update::Available.description(THIS_PLATFORM, &view.state),
        update_focus,
        settings_focus,
        uninstall_focus,
        remove_focus,
        remove_frame: Default::default(),
        delete_focus,
        layer: None,
    });
    let layer = layers::open_popover(
        Popover::menu(menu.clone(), cx.focus_handle(), anchor, start)
            .guards_auto_close()
            // Named as the menu's opening toggle: closing returns focus to it only if it held focus as the menu
            // opened (R-DK175), and otherwise to what did, as after a macOS click.
            .returns_to(focus::ReturnTo::Control(opener.clone())),
        mark,
        window,
        cx,
    )?;
    menu.update(cx, |menu, _| menu.layer = Some(layer));
    Some(layer)
}

/// Host `host` as the store holds it now, with what its menu offers: [`offers::menu_offers`] over its pushed entry, its
/// retained run, whether work on it is in flight and whether the desktop app's updater runs. `None` when the window is
/// inert or the registry does not list it.
pub(super) fn current(host: i64, cx: &App) -> Option<(HostView, Offers)> {
    let store = session::current_store(cx)?;
    let key = HostView::key(host);
    let collections = store.read(cx).collections();
    let view = collections.get::<HostView>(&key)?.clone();
    let offered = offers::current_menu_offers(&view, collections.get(&key), cx);
    Some((view, offered))
}

/// The Re-run the menu draws for `view`, and whether it can be chosen: the rerun of a failed or unfinished setup on a
/// kind whose setup the rerun can run again ([`HostKind::setup_rerun`]), or of a failed Update, greyed where the panel
/// cannot update the host. `None` when it draws none.
fn rerun(view: &HostView, offered: &Offers) -> Option<(Rerun, bool)> {
    offered.rerun.filter(|(rerun, _)| match rerun {
        Rerun::Setup => HostKind::of(view).setup_rerun().is_some(),
        Rerun::Update => true,
    })
}

/// The toggle's and the menu's accessible name for a host named `name`: "Host actions for" and the name escaped as the
/// screen shows it, cut short ([`MenuHeader::clamp_sentence`]). Every row has a toggle, so the name must say whose.
fn actions_label(name: &HostSentence) -> String {
    MenuHeader::clamp_sentence("Host actions for ", name.clone())
}

/// The open menu of one host: drawn from the store while it is open, so whether its commands can act follows the host.
/// It closes once its commands would be others ([`HostMenu::unchanged`]). What it says about the host is frozen from the
/// opening: the header, the remote Update description and the identity Adopt names ([`HostMenu::adopt_target`]).
pub(crate) struct HostMenu {
    host: i64,
    /// The host's name as the menu opened, in the menu's accessible name.
    name: HostSentence,
    /// The header as the menu opened. A new build or a lost connection could otherwise wrap it to another number of
    /// lines and move every command (R-2805S).
    header: MenuHeader,
    /// The address the header names the host by ([`named_address`]). Update and Re-run act on a machine without showing
    /// it first, so once the host is at another address than the one the user was shown they start nothing (R-G9KB0)
    /// and say so ([`still_at`]). An address the user saved can land while the menu is open, because it may have waited
    /// for an install or update on the host (R-F39XV).
    address: Option<String>,
    /// The commands as first drawn, the destructive ones in a group of their own, or `None` before that: what the user
    /// opened the menu on.
    drawn: Option<[Vec<MenuFace>; 2]>,
    /// The control the menu was opened from, which the settings dialog names as its opener: closing it returns focus
    /// there only if it held focus as the menu opened (R-DK175).
    opener: FocusHandle,
    /// Retry's focus handle, where the menu starts whenever Retry can be chosen, and when nothing but a destructive
    /// command can act, if that.
    retry_focus: FocusHandle,
    /// Adopt's focus handle. Never where the menu starts: Adopt can be chosen only when Retry, before it, can.
    adopt_focus: FocusHandle,
    /// The mismatch the menu opened with. Its help and the question use this same host and pair of IDs.
    /// Frozen at the opening rather than read while drawing, because a key press (Enter) is
    /// dispatched after a fresh frame (GPUI draws a dirty window before it dispatches a key), so Enter on an item that
    /// read the store while drawing could send an identity no frame the user saw showed. A host that has since moved on
    /// is refused by the helm. If Adopt first becomes available while the menu is open, the menu closes so reopening
    /// captures the new identity (R-2805S).
    adopt_target: Option<Rc<HostView>>,
    /// Take over names the same owner here and in the question, even if a new report arrives.
    takeover_target: Option<super::remedies::TakeoverTarget>,
    /// Re-run's focus handle, where the menu starts when it offers no Retry (an environment being deleted) and Re-run
    /// can act, or is the first command drawn when nothing can.
    rerun_focus: FocusHandle,
    /// Re-run uses the displayed operation and host. A keyboard redraw may have installed a later handler.
    rerun_frame: crate::prompt::ActionFrame<(HostView, Rerun, bool), bool>,
    /// Like the build in the header, the reason to install this version can change during a reconnect.
    /// Keep Update's line stable so it doesn't close the menu on reconnect (R-2805S). Retry can still
    /// change its description when credentials haven't arrived. The Update offer stays live.
    remote_update_description: &'static str,
    /// Update's focus handle, where the menu starts when it offers no Retry, or Retry waits for a session launch, and
    /// the live Update is its first command that can act. Also where it starts when nothing can act and this is the
    /// first command drawn.
    update_focus: FocusHandle,
    /// Settings' focus handle, where the menu starts when it offers no Retry, or Retry waits for a session launch, and
    /// Settings is its first command that can act. The last fallback too.
    settings_focus: FocusHandle,
    /// The destructive group's focus handles (Uninstall, Remove, the provider's Delete), where Up on the closed toggle
    /// starts while a harmless command can act too: on the last of them that is drawn and can act.
    uninstall_focus: FocusHandle,
    remove_focus: FocusHandle,
    /// A menu redraw cannot give a pending press consent to forget a host without its question.
    remove_frame: crate::prompt::ActionFrame<(HostView, bool), bool>,
    delete_focus: FocusHandle,
    /// Set right after the layer opens. Both the chosen command and a deferred automatic close belong to this
    /// opening, even if the host already has another menu when the deferred close runs.
    layer: Option<LayerId>,
}

/// An SSH setup probe sends the displayed destination and paths. The helm chooses the route
/// from its stored Tailscale setting, so a change to that setting needs a new frame too.
/// An environment probe uses the host id alone. In either case adoption can put another installation behind that id.
fn same_rerun_target(
    (shown, which, asks): &(HostView, Rerun, bool),
    (next, operation, confirm): &(HostView, Rerun, bool),
) -> bool {
    let HostView {
        id,
        identity,
        destination,
        tailscale,
        remote_farhelm,
        remote_state_dir,
        name,
        icon,
        color,
        // HostKind determines the operation. Display name uses the registry name and locality.
        kind: _,
        alias: _,
        is_session_owned: _,
        environment: _,
        // Skipped on the wire.
        entry_uuid: _,
        // Connection activity and diagnostics can change availability (checked by the offer).
        state: _,
        connection_failure: _,
        retry_probe: _,
        incarnation: _,
        trash_epoch: _,
        container_check: _,
        wake_outcome: _,
        removal_outcome: _,
        credential_warning: _,
        provisioning_warning: _,
        // None of these settings is an input to Re-run.
        credentials: _,
        outbound_tunnels: _,
        tunnels: _,
        yolo_without_asking: _,
        commands_without_asking: _,
        own_sessions_without_asking: _,
        links_without_asking: _,
        local_links_without_asking: _,
    } = shown;
    which == operation
        && asks == confirm
        && id == &next.id
        && identity == &next.identity
        && HostKind::of(shown) == HostKind::of(next)
        && destination == &next.destination
        && tailscale == &next.tailscale
        && remote_farhelm == &next.remote_farhelm
        && remote_state_dir == &next.remote_state_dir
        && name == &next.name
        && icon == &next.icon
        && color == &next.color
}

/// Remove needs the installation, its displayed identity and the destination the question names.
/// It doesn't connect to the host, so a route change alone is immaterial.
fn same_remove_target(
    (shown, asks): &(HostView, bool),
    (next, confirm): &(HostView, bool),
) -> bool {
    let HostView {
        id,
        identity,
        name,
        icon,
        color,
        // Compare the resolved destination and kind. The registry name and locality give the display name.
        kind: _,
        alias: _,
        is_session_owned: _,
        environment: _,
        destination: _,
        tailscale: _,
        remote_farhelm: _,
        remote_state_dir: _,
        // Skipped on the wire.
        entry_uuid: _,
        // Availability has its own check. The question reads the phase and build when it opens.
        state: _,
        connection_failure: _,
        retry_probe: _,
        incarnation: _,
        trash_epoch: _,
        container_check: _,
        wake_outcome: _,
        removal_outcome: _,
        credential_warning: _,
        provisioning_warning: _,
        // These settings don't change the question or request.
        credentials: _,
        outbound_tunnels: _,
        tunnels: _,
        yolo_without_asking: _,
        commands_without_asking: _,
        own_sessions_without_asking: _,
        links_without_asking: _,
        local_links_without_asking: _,
    } = shown;
    asks == confirm
        && id == &next.id
        && identity == &next.identity
        && HostKind::of(shown) == HostKind::of(next)
        && super::remove::destination(shown) == super::remove::destination(next)
        && name == &next.name
        && icon == &next.icon
        && color == &next.color
}

impl HostMenu {
    /// Whether `groups`, the commands about to be drawn, are the ones this menu already shows. When they are not, this
    /// closes the menu, and the caller draws nothing, so that a press aimed at a command the user saw never lands on the
    /// one that took its place (R-2805S). It is the host menu's half of what a session row's menu does
    /// (`session_list::menu`'s `RowMenu::unchanged`).
    ///
    /// A newly offered Adopt or Take over has no target from the opening and therefore no item in `groups`.
    /// It counts as a change just the same.
    fn unchanged(
        &mut self,
        groups: &[Vec<MenuItem>; 2],
        new_remedy: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let faces = groups
            .each_ref()
            .map(|group| group.iter().map(MenuItem::face).collect::<Vec<_>>());
        if !new_remedy && *self.drawn.get_or_insert_with(|| faces.clone()) == faces {
            return true;
        }
        // A layer cannot close while the window draws. Until it can, the empty panel has no handlers
        // and the action frames must forget the commands it no longer shows.
        self.rerun_frame.clear();
        self.remove_frame.clear();
        if let Some(layer) = self.layer {
            window.defer(cx, move |window, cx| layers::close_auto(layer, window, cx));
        }
        false
    }
}

impl Render for HostMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = layers::panel(cx)
            .id("host-menu")
            .debug_selector(|| "host-menu".into())
            .w(px(PANEL_WIDTH));
        // A host the registry stopped listing takes its row, and so the menu's anchor, with it; until that frame there
        // is nothing to show.
        let Some((view, offered)) = current(self.host, cx) else {
            self.rerun_frame.clear();
            self.remove_frame.clear();
            return panel;
        };
        let hold = LaunchHold::now(cx);
        let busy = offered.busy_reason(&view, cx);
        // Retry, first in the old order, in every phase but an environment's deletion.
        let retry = offered.retry.map(|enabled| {
            let (menu, host) = (cx.weak_entity(), self.host);
            // On a failed deletion Retry deletes again, and says so in the words the row's details use for it. The press
            // carries which of the two was drawn, so that it never does the other (R-G9KB0).
            let deletes_again = super::remedies::deletes_again(&view.state);
            let (help, description) = if deletes_again {
                ("Try deleting this host again", "Finish the deletion")
            } else if view.credential_warning.is_some()
                && matches!(view.state, HostStateView::Connected { .. })
            {
                (
                    "Reconnect to this host and try sending the credentials again",
                    "Reconnect and retry credential delivery",
                )
            } else {
                ("Reconnect to this host now", "Try the connection again")
            };
            let blocked = offered.retry_blocked(&view, cx);
            MenuItem::new(
                "host-menu-retry",
                Icon::Restart,
                "Retry",
                HoverHelp::tooltip(blocked.unwrap_or(help)),
                Role::MenuItem,
            )
            .disabled(blocked.is_some())
            // Only the launch leaves the visible line alone. In that case the name carries the
            // reason. Otherwise the description already says it and the name mustn't repeat it.
            .when_some(blocked.filter(|_| enabled), |item, reason| {
                item.accessible_name(crate::components::unavailable_name("Retry", reason))
            })
            .description(blocked.filter(|_| !enabled).unwrap_or(description))
            .help_covers_line()
            .focus(&self.retry_focus)
            .on_click(move |_, window, cx| {
                // A press on the old menu still closes it, even if a host
                // push has withdrawn Retry since the last frame. Take the
                // mark first so a late refusal can tell if the user moved on.
                let mark = Mark::take(cx);
                close(&menu, window, cx);
                // Leave racing launches to the remedy so it can explain the refusal.
                if current(host, cx).is_some_and(|(_, offers)| offers.retry == Some(true)) {
                    super::remedies::retry(host, deletes_again, mark, window, cx);
                }
            })
        });
        // Suspend or Resume, on a sandbox or container: after Retry, in the old order. `help` is `Some` wherever the
        // offer is, since both need the host's provider.
        let lifecycle = offered.lifecycle.and_then(|(verb, enabled)| {
            let launch_refusal = crate::launcher::launch::host_lifecycle_refusal(self.host, cx);
            let help = launch_refusal.or_else(|| super::lifecycle::help(&view, verb))?;
            let (menu, host) = (cx.weak_entity(), self.host);
            // The old menu drew Suspend with the stop glyph; here Pause's two bars name it (a recorded deviation).
            let (id, icon, label) = match verb {
                Lifecycle::Suspend => ("host-menu-suspend", Icon::Pause, "Suspend"),
                Lifecycle::Resume => ("host-menu-resume", Icon::Restart, "Resume"),
            };
            let item = MenuItem::new(id, icon, label, HoverHelp::tooltip(help), Role::MenuItem)
                .disabled(!enabled || launch_refusal.is_some())
                .when_some(busy, explain_busy)
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    close(&menu, window, cx);
                    match verb {
                        Lifecycle::Suspend => super::lifecycle::suspend(host, mark, window, cx),
                        Lifecycle::Resume => super::lifecycle::resume(host, mark, window, cx),
                    }
                });
            Some(item)
        });
        // The live offer gates the command. Only the frozen target supplies the identity to confirm.
        let adopt = offered
            .adopt
            .zip(self.adopt_target.clone())
            .and_then(|(enabled, target)| {
                let (menu, opener) = (cx.weak_entity(), self.opener.clone());
                let reported = offers::adoptable(&target.state)?;
                let shown = HostSentence::new("host-menu-adopt-identity")
                    .text("Accept identity ")
                    .mono(&HostText::identity(reported));
                Some(
                    hold.draw(
                        MenuItem::new(
                            "host-menu-adopt",
                            Icon::Adopt,
                            "Adopt",
                            HoverHelp::paragraphs([
                                HostSentence::new("host-menu-adopt-sessions")
                                    .text(phase::ADOPT_SESSIONS),
                                HostSentence::new("host-menu-adopt-settings")
                                    .text(phase::adopting_resets(HostKind::of(&target))),
                            ]),
                            Role::MenuItem,
                        ),
                        enabled,
                    )
                    .description_sentence(shown)
                    .when_some(busy, explain_busy)
                    .focus(&self.adopt_focus)
                    .on_click(move |_, window, cx| {
                        let mark = Mark::take(cx);
                        close(&menu, window, cx);
                        super::remedies::adopt(&target, &opener, mark, window, cx);
                    }),
                )
            });
        let can_take_over = matches!(
            view.state,
            farhelm_proto::ui_channel::HostStateView::OwnedElsewhere { .. }
        );
        let new_remedy = (offered.adopt.is_some() && self.adopt_target.is_none())
            || (can_take_over && self.takeover_target.is_none());
        let take_over = self
            .takeover_target
            .clone()
            .filter(|_| can_take_over)
            .map(|target| {
                let (menu, host) = (cx.weak_entity(), self.host);
                let shown = HostSentence::new("host-menu-owner")
                    .text("Managed by helm ")
                    .mono(&HostText::identity(target.owner.tag.as_str()));
                hold.draw(
                    MenuItem::new(
                        "host-menu-take-over",
                        Icon::Adopt,
                        "Take over",
                        HoverHelp::tooltip("Manage this host and its sessions from this Farhelm. Taking over can replace or remove credentials the other Farhelm delivered."),
                        Role::MenuItem,
                    ),
                    offered.retry == Some(true),
                )
                .description_sentence(shown)
                .when_some(busy, explain_busy)
                .focus(&self.adopt_focus)
                .on_click(move |_, window, cx| {
                    let mark = Mark::take(cx);
                    close(&menu, window, cx);
                    super::remedies::take_over(host, target.clone(), mark, window, cx);
                })
            });
        let rerun = rerun(&view, &offered).map(|(which, enabled)| {
            let (menu, host, address) = (cx.weak_entity(), self.host, self.address.clone());
            // Only ordinary setup uses the general preference. The provider
            // owns both the pre-probe disclosure and the skip decision.
            let (asks, note) = match which {
                Rerun::Setup => match HostKind::of(&view).setup_rerun() {
                    Some(offers::SetupRerun::Ssh) => (super::setup::asks_first(cx), None),
                    Some(offers::SetupRerun::Environment(ui)) => (false, Some(ui.probe_note())),
                    None => (false, None),
                },
                Rerun::Update => (false, None),
            };
            let frame = self.rerun_frame.capture_with(
                (view.clone(), which, asks),
                hold.allows(enabled),
                same_rerun_target,
                window,
            );
            let help = match which {
                Rerun::Setup => "Try setting up this host again",
                Rerun::Update => "Re-run: try this host's failed update again",
            };
            let item = MenuItem::new(
                "host-menu-rerun",
                Icon::Restart,
                "Re-run",
                HoverHelp::tooltip(help),
                Role::MenuItem,
            );
            // A skip bypasses the question and the probe can create the key
            // even when the user cancels that question. Keep this in the
            // visible, accessible description of the action itself.
            let item = match note {
                Some(note) => item.description_sentence(
                    HostSentence::new("rerun-key-note")
                        .text(which.description())
                        .text(". ")
                        .text(note),
                ),
                None => item.description(which.description()).help_covers_line(),
            };
            hold.draw(item, enabled)
                .focus(&self.rerun_focus)
                .on_click(move |_, window, cx| {
                    let Some((drawn, which, asks)) = frame.shown() else {
                        return;
                    };
                    // Live state may refuse a stale press, but cannot substitute another run or setup destination.
                    if !current(host, cx).is_some_and(|(view, offered)| {
                        rerun(&view, &offered) == Some((*which, true))
                    }) {
                        return;
                    }
                    // The mark of this click, taken before the menu closes, which returns focus where it was before; the
                    // setup confirmation and an Update's refusal open only through it.
                    let mark = Mark::take(cx);
                    close(&menu, window, cx);
                    if !still_at(host, address.as_deref(), "Re-run", cx) {
                        return;
                    }
                    match which {
                        Rerun::Setup => super::setup::rerun(drawn, *asks, mark, window, cx),
                        Rerun::Update => super::update::rerun(host, mark, window, cx),
                    }
                })
        });
        if rerun.is_none() {
            self.rerun_frame.clear();
        }
        let update = offered.update.map(|offered| {
            let (menu, host, address) = (cx.weak_entity(), self.host, self.address.clone());
            let item = hold
                .on_update(offered)
                .draw(
                    MenuItem::new(
                        "host-menu-update",
                        Icon::Update,
                        "Update",
                        HoverHelp::tooltip(offered.help(THIS_PLATFORM)),
                        Role::MenuItem,
                    ),
                    offered.acts(),
                )
                .description(match offered {
                    Update::Available => self.remote_update_description,
                    Update::Greyed | Update::CheckForRelease => {
                        offered.description(THIS_PLATFORM, &view.state)
                    }
                });
            // The remote line says whether this is an upgrade or reinstall. Its help adds
            // what happens to the service and sessions, so screen readers need both.
            let item = match offered {
                Update::Available => item,
                Update::Greyed | Update::CheckForRelease => item.help_covers_line(),
            };
            item.focus(&self.update_focus)
                .on_click(move |_, window, cx| {
                    match offered {
                        Update::Available => {
                            // As Re-run's: the mark of this click, before the menu closes. Not checked again here: a
                            // press that meets work on the host's key sends nothing and says so under the row, and the
                            // helm refuses an Update of a host whose run started meanwhile.
                            let mark = Mark::take(cx);
                            close(&menu, window, cx);
                            if still_at(host, address.as_deref(), "Update", cx) {
                                super::update::start(host, mark, window, cx);
                            }
                        }
                        // The app's own check: its progress and outcome show beside the version readout, so the menu
                        // only closes. The updater runs one check at a time, so a press during one joins it.
                        Update::CheckForRelease => {
                            close(&menu, window, cx);
                            crate::desktop::updates::check_now(cx);
                        }
                        // Never reached: the greyed item takes no click. Nothing to do if it were.
                        Update::Greyed => {}
                    }
                })
        });
        let (menu, host, opener) = (cx.weak_entity(), self.host, self.opener.clone());
        let (description, help) = settings_words(HostKind::of(&view));
        let settings = MenuItem::new(
            "host-menu-settings",
            Icon::Settings,
            "Settings",
            HoverHelp::tooltip(help),
            Role::MenuItem,
        )
        .description(description)
        .help_covers_line()
        .disabled(!offered.settings_enabled)
        .when_some(busy, explain_busy)
        .focus(&self.settings_focus)
        .on_click(move |_, window, cx| {
            // The mark of this click, taken before the menu closes; the dialog names the menu's opener, and closing it
            // returns focus where it was before the menu opened (R-DK175).
            let mark = Mark::take(cx);
            close(&menu, window, cx);
            let _ = super::settings::open_settings(host, &opener, &mark, window, cx);
        });
        // Remove where the offers say, unavailable while the host is busy or a launch holds it back; the old menu's
        // last command, in its destructive group behind a separator.
        let remove = offered.remove.map(|enabled| {
            let menu = cx.weak_entity();
            let asks = super::remove::asks_first(cx);
            let frame = self.remove_frame.capture_with(
                (view.clone(), asks),
                hold.allows(enabled),
                same_remove_target,
                window,
            );
            hold.draw(
                MenuItem::new(
                    "host-menu-remove",
                    Icon::Trash,
                    "Remove",
                    HoverHelp::tooltip(super::remove::REMOVE_HELP),
                    Role::MenuItem,
                ),
                enabled,
            )
            .description("Forget this host")
            .when_some(busy.filter(|_| !enabled), explain_busy)
            .help_covers_line()
            .danger()
            .focus(&self.remove_focus)
            .on_click(move |_, window, cx| {
                let Some((drawn, asks)) = frame.shown() else {
                    return;
                };
                // The mark of this click, taken before the menu closes. Closing the menu returns focus to where it
                // was before the menu opened (its toggle only if that held focus), which the confirmation then returns
                // focus to when it closes.
                let mark = Mark::take(cx);
                close(&menu, window, cx);
                super::remove::start_shown(drawn, *asks, &mark, window, cx);
            })
        });
        if remove.is_none() {
            self.remove_frame.clear();
        }
        // The provider's Delete in Remove's place, where removing the host deletes its machine: the old menu's one
        // removal item, labelled for the provider. Its question always asks, whatever "Remove hosts without asking"
        // says (`super::remove`).
        let delete = offered.delete.map(|(provider, enabled)| {
            let (menu, host) = (cx.weak_entity(), self.host);
            let words = ProviderUi(provider);
            hold.draw(
                MenuItem::new(
                    "host-menu-delete",
                    Icon::Trash,
                    words.host_delete_label(),
                    HoverHelp::tooltip(words.host_delete_help()),
                    Role::MenuItem,
                ),
                enabled,
            )
            .description(words.host_delete_help())
            .when_some(busy, explain_busy)
            .danger()
            .focus(&self.delete_focus)
            .on_click(move |_, window, cx| {
                // As Remove's: the mark of this click, before the menu closes and returns focus where it was before.
                let mark = Mark::take(cx);
                close(&menu, window, cx);
                super::remove::start(host, &mark, window, cx);
            })
        });
        // Uninstall where the offers say, before Remove in the destructive group, as the old menu ordered them.
        let uninstall = offered.uninstall.map(|enabled| {
            let (menu, host) = (cx.weak_entity(), self.host);
            hold.draw(
                MenuItem::new(
                    "host-menu-uninstall",
                    Icon::Uninstall,
                    "Uninstall",
                    HoverHelp::tooltip(super::uninstall::UNINSTALL_HELP),
                    Role::MenuItem,
                ),
                enabled,
            )
            .description(super::uninstall::UNINSTALL_HELP)
            .when_some(busy, explain_busy)
            .help_covers_line()
            .danger()
            .focus(&self.uninstall_focus)
            .on_click(move |_, window, cx| {
                // As Update's: the mark of this click, before the menu closes; the confirmation and a refusal open
                // only through it.
                let mark = Mark::take(cx);
                close(&menu, window, cx);
                super::uninstall::start(host, mark, window, cx);
            })
        });
        let groups: [Vec<MenuItem>; 2] = [
            [
                retry,
                lifecycle,
                adopt,
                take_over,
                rerun,
                update,
                Some(settings),
            ]
            .into_iter()
            .flatten()
            .collect(),
            [uninstall, remove, delete].into_iter().flatten().collect(),
        ];
        if !self.unchanged(&groups, new_remedy, window, cx) {
            return panel;
        }
        let [commands, destructive] = groups;
        panel.child(self.header.clone()).child(
            div()
                .id("host-menu-items")
                .role(Role::Menu)
                .aria_label(actions_label(&self.name))
                .flex()
                .flex_col()
                .children(commands)
                .when(!destructive.is_empty(), |items| {
                    items.child(menu_separator(cx)).children(destructive)
                }),
        )
    }
}

/// Close `menu`, as a chosen command does before it acts.
fn close(menu: &WeakEntity<HostMenu>, window: &mut Window, cx: &mut App) {
    let layer = menu.upgrade().and_then(|menu| menu.read(cx).layer);
    if let Some(layer) = layer {
        layers::close(layer, window, cx);
    }
}

/// The address `view`'s header names it by: an SSH host's destination. `None` for a host the header names otherwise,
/// an environment by its own name or the helm's own machine, whose destination the user is never shown there.
fn named_address(view: &HostView) -> Option<&str> {
    let environment = view.environment.is_some() || HostKind::of(view).provider().is_some();
    view.destination.as_deref().filter(|_| !environment)
}

/// Whether host `host` is still at `address`, the one the menu names it by ([`HostMenu::address`]), so that `command`,
/// pressed in that menu, may start. When it is not, the Hosts panel's line says that the command didn't start and why:
/// the menu has closed as it does for one that did, so silence would look like success (R-0GZCQ). A host no longer
/// listed gets no line, since there is nothing left to press again on.
fn still_at(host: i64, address: Option<&str>, command: &str, cx: &mut App) -> bool {
    let Some(view) = super::listed(host, cx) else {
        return false;
    };
    if named_address(&view) == address {
        return true;
    }
    let line = HostSentence::new("hosts-address-changed")
        .text(format!("{command} "))
        .host(&display_name(&view))
        .text(format!(": {ADDRESS_CHANGED}"));
    super::setup::not_started(super::status::About::Host(host), line, cx);
    false
}

/// The title matches the row. Under it, identify an environment by its exact resource name, even when the row
/// shows a recipe or alias. Its destination can be a private transport coordinate. An ordinary SSH host shows
/// its destination and the helm's own machine reads "Local host".
///
/// NOTE: The old header fell back to the host's `remote_farhelm` when no build was reported, but that field is where
/// Farhelm is installed on the host (a path), not a version, so the line read as "Farhelm ~/.local/bin/farhelm". Only a
/// build the host reports now ([`phase::reported_build`]) is shown as one.
fn header(view: &HostView, name: &HostSentence) -> MenuHeader {
    let mut summary =
        HostSentence::new(SharedString::from(format!("host-menu-summary-{}", view.id)));
    summary = if let Some(environment) = &view.environment {
        summary.mono(&HostText::from_host(environment.name.as_str()))
    } else if HostKind::of(view).provider().is_some() {
        // The manager can still list an environment after its binding has left the registry.
        summary.mono(&HostText::from_host(view.name.as_str()))
    } else if let Some(address) = named_address(view) {
        summary.mono(&HostText::from_host(address))
    } else {
        summary.text("Local host")
    };
    summary = match phase::reported_build(&view.state) {
        Some(build) => summary
            .text(" · Farhelm ")
            .mono(&HostText::from_host(build)),
        None => summary.text(" · Not connected"),
    };
    MenuHeader::sentence(name.clone().with_id("host-menu-title"), summary)
}
