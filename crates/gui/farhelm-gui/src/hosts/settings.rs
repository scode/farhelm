//! The host settings dialog: one host's connection, identity mark, checkout folder, permissions and, on an ordinary SSH
//! host, its credentials and outbound tunnels. Open it from the host's actions menu, or from the button beside a
//! message about a changed identity ([`settings_button`]).
//!
//! R-G8CKR and R-MQYRV (every host's settings dialog, its destination, alias, identity appearance and Checkouts
//! section), `CONTRACT/checkouts.md` (a host's own checkout folder), `CONTRACT/agent-cli-approvals.md` (the
//! Permissions section) and `CONTRACT/environments-credentials.md` (an ordinary SSH host's Credentials section).
//! Ported from the old app's `hosts/settings_dialog.rs` (`HostSettingsDialog`, `HostDialogHeader`), its
//! `HostDestinationForm` and the settings handlers in `hosts.rs`, at reference commit `24bc0580`, then laid out in
//! Settings' style (R-FDMZZ). Here's the TLDR of its rules:
//!
//! - **The frame.** 720 by 600 pixels, capped by the window, split like Settings: a pinned header (the host's mark in
//!   its tile, its name, its phase and the build it reports, and the "Close host settings" control), a section sidebar
//!   on the left, the shown section's page on the right with its heading pinned above its own scrolling body, and a
//!   pinned footer. The sections are Connection, Appearance (where the host's kind supports it),
//!   Checkouts, Permissions, then Credentials and Tunnels on ordinary SSH hosts. One page shows at a time. The
//!   sidebar and the page body scroll on their own, and Settings' card, tile, page pane and unsaved-dot helpers draw
//!   them, so the two dialogs look alike.
//! - **Switching sections** keeps everything the dialog made at opening (the folder field, Credentials, Tunnels,
//!   every draft, save out and outcome line), so a page shows them again on return. The one exception is an idle open
//!   Connection field: switching away cancels it, so Escape on another page never closes a field nobody can see. An
//!   open field whose save is out stays open, hidden, until that save settles, and so does a Destination field that
//!   waits for its sign-in. The page body starts at its top.
//! - **Connection.** The SSH destination (SSH hosts only) and the alias, each a value with Edit. Edit swaps the value
//!   for a field over a [`DraftInput`] seeded with the stored raw value, with Save and Cancel; Save or Enter sends the
//!   field as typed, except that an alias of nothing but spaces goes as `null` (clearing it), as the old dialog sent
//!   it; nothing else is checked before sending (the helm trims an alias, clears it when empty, and refuses what it
//!   will not store). Success closes the field; a refusal keeps the draft with the helm's words under it, including the
//!   helm's answer that the change waits for a setup or Update running on the host. Escape closes an open field rather
//!   than the dialog, and does nothing while its save is in flight. A container host's new address can first need an
//!   SSH sign-in, whose question shows under the field ([`new_address`]). Saving a field the user has not touched only
//!   closes it (R-G409B).
//!   SSH hosts also have a Tailscale switch, which saves on its own route and reconnects the host on success.
//! - **During a launch.** Destination, Tailscale and tunnel saves wait while a session launch is in flight.
//!   A destination's Save sends nothing while a session launch is in flight
//!   ([`super::launch_in_flight`]), and its row says "Destination: not started, a session launch is in progress;
//!   try again when it finishes", the draft kept as typed. The Tailscale switch keeps the pushed value in that case.
//! - **Appearance.** The sixteen icons and the eight colors, each a pressed-or-not choice ([`appearance`]), a click
//!   saving icon and color together at once, and a preview of the mark as the session list draws it.
//! - **Checkouts.** The host's own checkout folder, on every host kind: the shared explicitly saved folder field
//!   ([`CheckoutField::folder`] over [`FolderScope::Host`]), made once per opening, which reads
//!   `/api/hosts/{id}/checkout-root` as the dialog opens and shows the inherited default as its placeholder. Its Save
//!   is pinned in the dialog's footer, as Settings pins its own ([`CheckoutField::with_pinned_save`]), and Use default
//!   sits on the card's heading while the host has a folder of its own. Its draft, refusal and saved line are the
//!   field's own.
//! - **Permissions.** Five switches in two cards (sessions and commands, then links), each saving its own stored value
//!   at once on its own route, with help that explains the current behavior. They and Connection's Tailscale switch are
//!   [`presented_switch`]es: a refused save, an **Always allow** answered on an approval card or the host's adoption can
//!   change the value under the user's hands, and a press must not then grant a permission or change how the host's key
//!   is checked by flipping a value the user has not seen (R-DT3YT). Only the switch and its short label take that
//!   press. The explanation stays selectable, even while the save is out (R-2743Q).
//! - **Credentials.** On a host whose kind offers it ([`HostKind::offers_credentials`]: an ordinary SSH host), after
//!   Permissions so Checkouts stays between Appearance and Permissions: the host's own GitHub token and Claude Code and
//!   Codex None or API endpoint, saved together with the footer's Save ([`credentials`], whose module docs hold its
//!   rules), a view of its own made with the dialog, which reads the credential catalog as the dialog opens.
//! - **Tunnels.** An ordinary SSH host owns one list of remote ports and destinations. The warning, identity
//!   guard and rules for replacing the list live in [`tunnels`].
//! - **The footer.** On a page with an explicit footer Save, unsaved or saving changes bring up that page's Discard
//!   and Save beside "<page> has unsaved changes", as Settings' does, and the sidebar marks the page with Settings'
//!   unsaved dot. Connection has the dot too while its open field holds unsaved typing or its save is out, but that
//!   field has its own Save, so the footer offers nothing for it. The buttons' ids are the page's own and each press
//!   acts only on the draft its frame showed (R-G9KB0), so a press held across a page switch, or beaten by an edit,
//!   does nothing. Otherwise the footer shows the note that the checkout folder and an SSH host's credentials and
//!   tunnels need Save while everything else saves as you make it.
//! - **Saving.** Everything saves through the operation store under the host's key ([`OpKey::host`]), the checkout
//!   folder included, which admits one request at a time: a press while another save on this host is in flight sends
//!   nothing, whichever control it is on, and a line beside that control says so ([`Refused`]). A switch or a choice
//!   shows the value being saved only while its save is in flight and the stored value otherwise, so a refused save
//!   shows the stored value again, with the helm's words under the control until its next save starts. R-ZAXXN and
//!   R-68T9A have a failed save reported and its attempted change discarded; showing the words beside the control is
//!   this dialog's own choice, which no rule states for host settings. The refusal also shows under the host's
//!   row in the Hosts panel, as every refused work on a host does.
//! - **Opening and closing.** [`open_settings`] is the entry point. It opens on Connection, with focus on the first
//!   Edit (the destination's, or the alias's on a host without one), as the old dialog's did. Escape, the header's
//!   close control and Close close it, and focus returns to where it was before the dialog opened (R-DK175), which is
//!   the control it was opened from (the menu's toggle) only when that control held focus; a press outside does
//!   nothing. It closes by itself when the registry no longer lists the host, and a save in flight then goes on after
//!   it closed. Otherwise every save here holds the dialog open while it is out (R-DBKX9, R-KB711): the close controls
//!   go through the same dismissal hook as Escape ([`dismissed`]). The footer explains the hold on whichever page
//!   the user is looking at. After a field, folder, credentials or tunnel save the
//!   user closes again, since what those report is meant to be read on their page. A close pressed while a switch or an
//!   icon choice is being saved is remembered instead (`waiting_close`) and goes on by itself once that is saved. If
//!   it is refused, the dialog stays and shows the refusal ([`HostSettingsDialog::settle_waiting_close`]). Escape with a
//!   field open on Connection closes only the field, as its Cancel does. Unsaved changes hold every other dismissal:
//!   typing in an open Destination or Alias field that differs from what the host stores, a changed checkout folder,
//!   credential choice or tunnel list. The dialog asks once whether to discard them, naming those sections (Keep editing
//!   or Discard), and its Discard closes the dialog only while that list still covers everything unsaved and no save is
//!   out. A save that starts under the question anyway (a press that reached Save before the question was drawn) closes
//!   the question, as Keep editing would, so its outcome stays readable (R-VJ0D4).
//!
//! NOTE: The old dialog disabled every control while any host write ran and while a field was open, the checkout folder
//! included (its `disabled: busy || editing.is_some()`). That lock is not ported, the folder's included: here only the
//! other Connection field's Edit waits for an open field, and every other control stays live. The operation store's
//! one request per key already keeps two saves on this host from running at once, so a lock would only add a second
//! way of saying the same thing. And the old lock's other reason, that a toggle's outcome would replace an open field's
//! refusal in the one outcome line the dialog had, does not hold here, where every control keeps its own refusal. A
//! press refused for the key says so beside its control instead of the control being drawn unavailable; the parity
//! file's deviations record it.

mod appearance;
mod credentials;
mod new_address;
#[cfg(test)]
mod tests;
mod tunnels;

use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Div, Entity, FocusHandle,
    FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render, ScrollHandle,
    SharedString, StatefulInteractiveElement as _, Styled as _, Subscription, WeakEntity, Window,
    div, point, prelude::FluentBuilder as _, px,
};

use super::identity::{display_name, host_mark, phase};
use super::offers::HostKind;
use super::{phase_dot_and_words, setup_sign_in};
use crate::assets::{Icon, TERMINAL_FONT};
use crate::components::{
    Button, DialogFrame, HoverHelp, Role, TextInput, TextInputState, Tier, scroll_from_controls,
    scroll_handle,
};
use crate::drafts::{self, Draft, DraftInput};
use crate::focus::{self, Mark, ReturnTo};
use crate::host_text::{self, HostSentence, HostText, Line};
use crate::layers::{self, Dialog, DismissHook, Dismissal, LayerId, Subject};
use crate::operations::{Command, OpKey, Outcome, Work};
use crate::prompt::{self, ActionFrame, Answer, Question};
use crate::session;
use crate::settings::editing::{self, EditState};
use crate::settings::{CheckoutField, FolderScope, Refused, card, frame, presented_switch};
use crate::store::HelmStore;
use crate::theme::{self, Palette, metrics};

/// The dialog's size before the window caps it (`DialogFrame`): Settings' width and a fixed height, so switching pages
/// never resizes the dialog under the pointer.
const WIDTH: f32 = 720.;
const HEIGHT: f32 = 600.;
/// The gap between a page's cards, and inside a card group between its heading and its rows.
const SECTION_GAP: f32 = 14.;
/// The settings' labels and values, at the size and line Settings' card rows use for a switch's title.
const LABEL_TEXT: f32 = 13.;
const LABEL_LINE_HEIGHT: f32 = 18.;
/// Help and outcome lines: 12 pixels on the line Settings' card help uses.
const HELP_LINE_HEIGHT: f32 = 17.;
/// `.host-settings-row`'s label column (`6.5rem`) and its gaps.
const ROW_LABEL: f32 = 104.;
const ROW_GAP: f32 = 12.;
/// `.setting-group`'s gap: a description sits this close under its own label.
const GROUP_GAP: f32 = 4.;
const TAILSCALE_SWITCH: &str = "host-settings-tailscale";
/// The host's mark in the header's tile.
const TILE_MARK: f32 = 24.;

/// The footer's note, the old dialog's words: the checkout folder is the one setting here that waits for its Save.
const FOOTER_NOTE: &str =
    "Most changes save immediately. Click Save to apply a new checkout folder.";
/// Ordinary SSH hosts also have two explicit saves for granting access to the host.
const FOOTER_NOTE_WITH_CREDENTIALS: &str =
    "Most changes save immediately. Click Save for the checkout folder, credentials and tunnels.";
/// The note under the checkout folder field, the old dialog's words. The field's own words (its label, hover help, Save
/// and Use default) are the shared field's ([`CheckoutField`]).
const FOLDER_NOTE: &str = "Leave blank to use the default from Settings → Checkouts. ~ expands to this host's home \
                           folder. Changes apply to new checkouts only — existing ones stay where they are.";
/// What Credentials and Tunnels say when the host reported its first ID while they were open. Both bind their draft to
/// the ID they opened with, so they freeze here as they do for a replaced host (R-KRECB, R-1Z8ZE), but nothing about
/// the host changed: Farhelm only learned who it is.
const FIRST_CONTACT: &str = "This host connected for the first time while settings were open.";
/// The close controls' shared hover help, the old dialog's.
const CLOSE_HELP: &str = "Close host settings";
/// The appearance picker's name for [`Refused`], the stem of its line ids (`-error`, `-busy`).
const APPEARANCE: &str = "host-settings-appearance";

/// Open host `host`'s settings dialog on top of everything else in `window`: the entry point that the host menu's Settings
/// and [`settings_button`] call. `opener` is the control the user opened it from (the menu's toggle, for the button in a
/// Hosts row too, or the button itself on a session's card), which the dialog names
/// ([`ReturnTo::Control`]); closing returns focus to it only when it held focus as the dialog opened, and otherwise to
/// what did (R-DK175), so after a macOS click on the toggle focus goes back to whatever held it before the menu opened.
/// `mark` is the [`Mark`] taken in the handler of the user's action.
///
/// Returns the dialog's layer, or `None` when nothing opened: the window is inert, the registry does not list the
/// host, or the user moved on since `mark`.
pub fn open_settings(
    host: i64,
    opener: &FocusHandle,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let store = session::current_store(cx)?;
    let key = HostView::key(host);
    let view = store.read(cx).collections().get::<HostView>(&key)?.clone();
    let dialog = cx.new(|cx| HostSettingsDialog::new(&view, &store, window, cx));
    let start = {
        let dialog = dialog.read(cx);
        let first = if HostKind::of(&view).edits_destination() {
            Field::Destination
        } else {
            Field::Alias
        };
        dialog.edit_focus[first.index()].clone()
    };
    let weak = dialog.downgrade();
    let on_dismiss: DismissHook = Rc::new(move |window, cx| dismissed(&weak, window, cx));
    let layer = layers::open_dialog_with_shortcuts(
        Dialog {
            view: dialog.clone().into(),
            container: cx.focus_handle(),
            start,
            subject: Some(Subject::when(store, move |store, _| gone(store, &key))),
            // None: Enter on the dialog itself does nothing, as no one action is the dialog's.
            main_action: None,
            // R-K8WN2 lists the dialogs that share the host and Settings installer among those
            // that keep focus on the control in use.
            keeps_focus_on_empty_click: true,
            returns_to: ReturnTo::Control(opener.clone()),
            on_dismiss: Some(on_dismiss),
            placement: layers::DialogPlacement::Centered,
            dismiss_on_outside_press: false,
        },
        // Selecting help leaves focus where it was. Handle Edit > Copy on the dialog's dispatch path so it works
        // from any control or the container itself. The copy key already reaches the window's root.
        "HostSettings",
        vec![layers::DialogShortcut::new(
            crate::actions::CopyTerminalSelection,
            Rc::new(crate::components::copy_selected_text),
        )],
        mark,
        window,
        cx,
    )?;
    dialog.update(cx, |dialog, _| dialog.layer = Some(layer));
    #[cfg(test)]
    layers::record_opened(&dialog, cx);
    Some(layer)
}

/// A button that opens host `host`'s settings, to put beside a message whose remedy is there (R-9BKQW,
/// [`phase::fixed_in_settings`]). The dialog opens on the SSH destination's Edit, which is what such a message asks for.
/// `opener` is as in [`open_settings`].
///
/// Its help shows at the sidebar's edge, as for a Hosts row's Update and menu buttons (R-WN3S5). The card over a session
/// asks for it below instead (R-RKT1Z).
///
/// `busy` says that the host has work in flight or a run going on ([`busy`]). The button is greyed then, as the host
/// menu's Settings is, so that a host's settings never change under its own setup or Update.
pub(crate) fn settings_button(
    id: impl Into<SharedString>,
    host: i64,
    opener: &FocusHandle,
    busy: bool,
) -> Button {
    let opener = opener.clone();
    let help = if busy {
        super::HOST_WORK_PENDING
    } else {
        "Fix this host's SSH destination"
    };
    Button::new(
        id,
        "Open Host settings",
        HoverHelp::tooltip(help).ring_radius(metrics::RADIUS_SM - px(1.)),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .compact()
    .disabled(busy)
    .on_click(move |_, window, cx| {
        let mark = Mark::take(cx);
        let _ = open_settings(host, &opener, &mark, window, cx);
    })
}

/// Whether host `host`'s menu greys its Settings now, for a [`settings_button`] outside the Hosts panel. `false` for a
/// host the registry does not list: nothing is known to run on it, and a press finds that out and opens nothing.
pub(crate) fn busy(host: i64, cx: &App) -> bool {
    super::menu::current(host, cx).is_some_and(|(_, offered)| !offered.settings_enabled)
}

/// Start the same route edit the host settings switch sends so the golden can show a server refusal.
#[cfg(test)]
pub(crate) fn enable_tailscale_for_golden(window: &mut Window, cx: &mut App) {
    let dialog = layers::last_opened::<HostSettingsDialog>(cx).expect("host settings opened");
    dialog.update(cx, |dialog, cx| dialog.toggle_tailscale(true, window, cx));
}

/// Show the last opened host settings dialog's Credentials page, for the golden of that page: like
/// [`enable_tailscale_for_golden`], the scene drives the dialog directly rather than clicking a spot that depends on
/// the sidebar's layout.
#[cfg(test)]
pub(crate) fn show_credentials_for_golden(cx: &mut App) {
    let dialog = layers::last_opened::<HostSettingsDialog>(cx).expect("host settings opened");
    dialog.update(cx, |dialog, cx| dialog.show(Page::Credentials, cx));
}

/// The golden shows the remaining mapping and the footer after removing a second one.
#[cfg(test)]
pub(crate) fn show_tunnels_for_golden(cx: &mut App) {
    let dialog = layers::last_opened::<HostSettingsDialog>(cx).expect("host settings opened");
    dialog.update(cx, |dialog, cx| {
        dialog.show(Page::Tunnels, cx);
        dialog
            .tunnels
            .as_ref()
            .expect("SSH host")
            .update(cx, |section, cx| section.remove(2, cx));
    });
}

/// Whether the registry proves host `key` gone: a hosts list read whole that no longer lists it. A failed refresh keeps
/// the hosts it had and proves nothing.
pub(super) fn gone(store: &HelmStore, key: &str) -> bool {
    let collections = store.collections();
    collections
        .meta(Collection::Hosts)
        .is_some_and(|meta| meta.availability == Availability::Available)
        && collections.get::<HostView>(key).is_none()
}

/// The dialog's dismissal hook, for Escape and, through [`HostSettingsDialog::close`], its two close controls
/// (R-KB711). R-DBKX9 decides, in this order:
///
/// 1. While a field, folder, credentials or tunnel save is out the dialog stays, whichever was pressed (an editor whose
///    save is in flight stays, shown or not).
/// 2. Escape with a field open on the shown Connection page closes the field rather than the dialog (the old dialog's
///    Escape followed its field's Cancel), dropping what was typed there as Cancel does. A close control goes on past
///    an open field to the next step, as does Escape on another page past a field left open there (its save was
///    refused after the user switched away): that field is not Escape's to close where nobody can see it. Escape with
///    focus in the SSH question under the Destination field never gets here: it is that question's Cancel
///    ([`new_address`]).
/// 3. While a switch or an icon choice is being saved the dialog stays too, but this press is remembered and the close
///    goes on once the save is done (`waiting_close`). These save at once and have no page the user would otherwise
///    stay on to read the result, and a Tailscale change can take several seconds, during which a close that did
///    nothing and said nothing would look stuck. A repeated press replaces the remembered one.
/// 4. With unsaved changes in Connection (an open field's typing, [`HostSettingsDialog::connection_unsaved`]),
///    Checkouts, Credentials or Tunnels, the dialog stays and asks once whether to discard them, naming those sections
///    ([`HostSettingsDialog::ask_discard`]).
/// 5. Otherwise the dialog closes.
fn dismissed(
    dialog: &WeakEntity<HostSettingsDialog>,
    window: &mut Window,
    cx: &mut App,
) -> Dismissal {
    let Some(dialog) = dialog.upgrade() else {
        return Dismissal::Close;
    };
    let (editing, saving, choosing, by_close, unsaved) = {
        let dialog = dialog.read(cx);
        let (saving, unsaved) = dialog.close_state(cx);
        (
            dialog.editing.filter(|_| dialog.page == Page::Connection),
            saving,
            dialog.choice_saving(),
            dialog.closing.get(),
            unsaved,
        )
    };
    dialog.read(cx).closing.set(false);
    // One host has one operation at a time, so with a choice being saved no other save here is out.
    if saving && !choosing {
        dialog.update(cx, |dialog, cx| {
            dialog.close_held = true;
            cx.notify();
        });
        return Dismissal::Stay;
    }
    if editing.is_some() && !by_close {
        let mark = Mark::take(cx);
        dialog.update(cx, |dialog, cx| dialog.leave_editor(&mark, window, cx));
        return Dismissal::Stay;
    }
    if choosing {
        let mark = Mark::take(cx);
        dialog.update(cx, |dialog, cx| {
            dialog.waiting_close = Some(mark);
            cx.notify();
        });
        return Dismissal::Stay;
    }
    if unsaved.any() {
        dialog.update(cx, |dialog, cx| dialog.ask_discard(unsaved, window, cx));
        return Dismissal::Stay;
    }
    Dismissal::Close
}

/// A switch, or the icon picker, as [`HostSettingsDialog::save_now`] needs it: a control that saves its new value at
/// once. After a refusal it shows the stored value again, so the helm's words under it are all that is left of the
/// attempt, and this says where they are.
struct ImmediateControl {
    /// Its element id, which the line under it that says why a press sent nothing goes by ([`Refused`]).
    id: SharedString,
    /// The page that draws it and the helm's words after a refusal.
    page: Page,
    /// What to bring into view for those words. `None` for the icon picker, whose refusal is the last line of its page.
    focus: Option<FocusHandle>,
}

/// Which sections hold unsaved changes a dismissal would drop: what [`HostSettingsDialog::ask_discard`] names, and the
/// question's frozen value, which its Discard checks the dialog against (R-CYFE7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Unsaved {
    /// The open Destination or Alias field holds typing that differs from what the host stores
    /// ([`HostSettingsDialog::connection_unsaved`]).
    connection: bool,
    /// The checkout folder field holds a typed folder that is not saved.
    checkouts: bool,
    /// The Credentials section holds changed choices that are not saved.
    credentials: bool,
    /// A changed list includes an incomplete row and clearing the last mapping.
    tunnels: bool,
}

impl Unsaved {
    /// Whether a dismissal has a draft to ask about at all.
    fn any(self) -> bool {
        self.connection || self.checkouts || self.credentials || self.tunnels
    }

    /// Whether every section `now` names, this one named too: whether a Discard that answered a question about this one
    /// may drop what `now` holds. A section that became unsaved since the question opened was never put to the user.
    fn covers(self, now: Unsaved) -> bool {
        (self.connection || !now.connection)
            && (self.checkouts || !now.checkouts)
            && (self.credentials || !now.credentials)
            && (self.tunnels || !now.tunnels)
    }

    /// The unsaved sections by their sidebar names, in the sidebar's order, as English lists them: "Connection",
    /// "Checkouts and Credentials", "Connection, Checkouts and Credentials". One wording for every combination, so a
    /// section the dialog later learns to protect needs a field here, not three more sentences.
    fn names(self) -> String {
        let names: Vec<&str> = [
            (self.connection, Page::Connection),
            (self.checkouts, Page::Checkouts),
            (self.credentials, Page::Credentials),
            (self.tunnels, Page::Tunnels),
        ]
        .into_iter()
        .filter(|(unsaved, _)| *unsaved)
        .map(|(_, page)| page.label())
        .collect();
        match names.split_last() {
            None => String::new(),
            Some((last, [])) => (*last).to_owned(),
            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        }
    }

    /// The question's title, naming the sections a Discard drops changes in.
    fn title(self) -> String {
        format!("Discard unsaved changes in {}?", self.names())
    }

    /// The question's line: which sections hold unsaved changes and what Discard does to them. It promises nothing
    /// about what the host keeps: a save the helm answered with a timeout may still be applied there after a Discard
    /// (R-MBSGY), so the line says only that Discard drops what was not saved and cancels nothing already sent.
    /// Addressed to the user rather than opening with the section names, because "Checkouts has" and "Credentials has"
    /// read as broken agreement.
    fn line(self) -> String {
        format!(
            "You have unsaved changes in {}. Discarding closes Host settings and drops these changes. It does not \
             cancel a save already sent.",
            self.names()
        )
    }

    /// The hover help of the question's Discard and Keep editing.
    fn answers_help(self) -> (String, &'static str) {
        (
            format!(
                "Close Host settings without saving changes in {}",
                self.names()
            ),
            "Stay in Host settings with these changes",
        )
    }
}

// ---- Connection: the destination and the alias ----------------------------------------------------------------------

/// One of the Connection section's text settings, each edited the same way (see the module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Destination,
    Alias,
}

impl Field {
    /// Its slot in the dialog's per-field state: its place in the declaration.
    fn index(self) -> usize {
        self as usize
    }

    /// Its stable key, which its controls' element ids are built from.
    fn key(self) -> &'static str {
        match self {
            Field::Destination => "destination",
            Field::Alias => "alias",
        }
    }

    /// Whether a save of it waits for a session launch in flight ([`super::launch_in_flight`]), and so the words
    /// its refusal starts with. Only the destination does: it is where a launch on the host dials, so changing it under
    /// a launch is the race the old app's one page-wide token kept out. The migration's orchestrator decided on
    /// 2026-11-14 that the alias and the rest of the dialog's saves go ahead during a launch, where the old app made
    /// all of them wait.
    fn waits_for_launches(self) -> Option<&'static str> {
        match self {
            Field::Destination => Some("Destination: "),
            Field::Alias => None,
        }
    }

    /// Its name for [`Refused`], `host-settings-<key>`, the stem of its row's line ids (`-error`, `-busy`).
    fn control(self) -> &'static str {
        match self {
            Field::Destination => "host-settings-destination",
            Field::Alias => "host-settings-alias",
        }
    }

    /// The stored raw value the field starts from. An unset value opens as empty.
    fn stored(self, view: &HostView) -> Option<&str> {
        match self {
            Field::Destination => view.destination.as_deref(),
            Field::Alias => view.alias.as_deref(),
        }
    }

    /// `POST /api/hosts/{id}/destination` with `{"ssh": value}`, or `POST /api/hosts/{id}/alias` with `{"alias":
    /// value}`, the value as typed. An alias with nothing but spaces is sent as `null`, which clears it, as the old
    /// dialog sent it; the helm would clear it either way.
    fn command(self, host: i64, value: &str) -> Result<Command, PathError> {
        let key = HostView::key(host);
        let (route, body) = match self {
            Field::Destination => ("destination", serde_json::json!({ "ssh": value })),
            Field::Alias if value.trim().is_empty() => {
                ("alias", serde_json::json!({ "alias": null }))
            }
            Field::Alias => ("alias", serde_json::json!({ "alias": value })),
        };
        Ok(Command::new(
            Work::Save,
            Method::Post,
            ApiPath::api(&["hosts", &key, route])?,
            Some(body),
            format!("POST /api/hosts/[host]/{route}"),
        ))
    }
}

// ---- Permissions -----------------------------------------------------------------------------------------------------

/// The two browser permissions' help, which is also their hover help and does not change with the switch.
const LINKS_HELP: &str = "Allow agents on this host to open public web links in your browser without asking. \
                          Local-network links are controlled separately below.";
const LOCAL_LINKS_HELP: &str = "Allow agents on this host to open localhost and private-network links in your browser without asking.";

/// The command that sets host `host` to start YOLO sessions without asking: exactly what this dialog's "Start YOLO
/// sessions without asking" switch sends when turned on. The launcher's YOLO question sends it for its "don't ask
/// again" answer (R-W3WBW: it "sets the host exactly as its settings would"), so the two can never send different
/// requests. It is [`Work::Save`] on the host's own key, as the switch's is.
pub(crate) fn start_yolo_without_asking_command(host: i64) -> Result<Command, PathError> {
    Permission::Yolo.command(host, true)
}

/// One of the Permissions section's switches, each its own stored value on its own route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Permission {
    Yolo,
    OwnSessions,
    Commands,
    Links,
    LocalLinks,
}

impl Permission {
    /// Every switch, in the order the section draws them.
    const ALL: [Permission; 5] = [
        Permission::Yolo,
        Permission::OwnSessions,
        Permission::Commands,
        Permission::Links,
        Permission::LocalLinks,
    ];

    /// Its slot in the dialog's switches: its place in the declaration, which is [`Permission::ALL`]'s order.
    fn index(self) -> usize {
        self as usize
    }

    /// The route's last segment, which is also the switch's element id after `host-`.
    fn route(self) -> &'static str {
        match self {
            Permission::Yolo => "yolo-without-asking",
            Permission::OwnSessions => "own-sessions-without-asking",
            Permission::Commands => "commands-without-asking",
            Permission::Links => "links-without-asking",
            Permission::LocalLinks => "local-links-without-asking",
        }
    }

    /// The switch's element id (`host-<route>`), which tests and the test bridge find it by; its failure line's is this
    /// with `-error`.
    fn id(self) -> String {
        format!("host-{}", self.route())
    }

    /// The value the host stores for it.
    fn stored(self, view: &HostView) -> bool {
        match self {
            Permission::Yolo => view.yolo_without_asking,
            Permission::OwnSessions => view.own_sessions_without_asking,
            Permission::Commands => view.commands_without_asking,
            Permission::Links => view.links_without_asking,
            Permission::LocalLinks => view.local_links_without_asking,
        }
    }

    /// `POST /api/hosts/{id}/<route>` with the new value, required, under the field its route reads: the setting's own
    /// name for the three agent grants, `allowed` for the two browser permissions.
    fn command(self, host: i64, on: bool) -> Result<Command, PathError> {
        let field = match self {
            Permission::Yolo => "yolo_without_asking",
            Permission::OwnSessions => "own_sessions_without_asking",
            Permission::Commands => "commands_without_asking",
            Permission::Links | Permission::LocalLinks => "allowed",
        };
        let mut body = serde_json::Map::new();
        body.insert(field.to_owned(), serde_json::Value::Bool(on));
        Ok(Command::new(
            Work::Save,
            Method::Post,
            ApiPath::api(&["hosts", &HostView::key(host), self.route()])?,
            Some(serde_json::Value::Object(body)),
            format!("POST /api/hosts/[host]/{}", self.route()),
        ))
    }

    fn label(self) -> &'static str {
        match self {
            Permission::Yolo => "Start YOLO sessions without asking",
            Permission::OwnSessions => "Manage sessions on this host without asking",
            Permission::Commands => "Run farhelm commands without asking",
            Permission::Links => "Open links without asking",
            Permission::LocalLinks => "Open local-network links without asking",
        }
    }

    /// The hover help, the old row's `data-tooltip`.
    fn tooltip(self) -> &'static str {
        match self {
            Permission::Yolo => "Start YOLO sessions on this host without asking first",
            Permission::OwnSessions => {
                "Let agents in this host's sessions manage sessions on this same host without asking first"
            }
            Permission::Commands => {
                "Let agents on this host manage sessions on any host and change launch templates \
                 without asking (some actions still need approval)"
            }
            Permission::Links => LINKS_HELP,
            Permission::LocalLinks => LOCAL_LINKS_HELP,
        }
    }

    /// Explain what the switches together allow, including while a save is pending. Turning off the narrower
    /// switch can't restore a question the broader permission waives. Both switches need to explain that overlap
    /// because each paragraph also serves as its switch's accessible description.
    fn help(self, shown: impl Fn(Permission) -> bool) -> String {
        let on = shown(self);
        let mut help = match self {
            Permission::Yolo => {
                let tail = if on {
                    "YOLO sessions on this host start without asking."
                } else {
                    "Farhelm asks you to confirm each YOLO launch on this host."
                };
                format!(
                    "YOLO skips an agent's safety prompts (custom flags are treated the same way). {tail}"
                )
            }
            Permission::OwnSessions => {
                let choice = if shown(Permission::Commands) {
                    "“Run farhelm commands without asking” already lets agents on this host manage sessions on \
                     any host and change launch templates. This setting takes effect if you turn that switch off."
                } else if on {
                    "Agents on this host can manage sessions here without asking."
                } else {
                    "Agents on this host need your approval to manage sessions here."
                };
                let mut scope = format!(
                    "{choice} This switch covers creating, starting, cloning, renaming, stopping, restarting, replacing and \
                     deleting sessions. Both sessions must be on this host for cloning."
                );
                if !shown(Permission::Commands) {
                    scope.push_str(
                        " “Run farhelm commands without asking” would cover these actions too. Actions on other \
                         hosts and changes to launch templates still need your approval.",
                    );
                }
                scope
            }
            Permission::Commands if on => {
                "Agents on this host can manage sessions on any host and \
                 create, edit or delete launch templates without asking."
                    .to_owned()
            }
            Permission::Commands if shown(Permission::OwnSessions) => {
                "“Manage sessions on this host without asking” lets agents here manage sessions on this host. \
                 They need your approval to manage sessions on other hosts or change launch templates."
                    .to_owned()
            }
            Permission::Commands => {
                "Agents on this host need your approval to manage sessions on any host or change launch templates."
                    .to_owned()
            }
            Permission::Links => LINKS_HELP.to_owned(),
            Permission::LocalLinks => LOCAL_LINKS_HELP.to_owned(),
        };
        if matches!(self, Permission::Commands | Permission::OwnSessions) {
            help.push_str(
                " Host changes and new sandboxes or containers always need your approval. So does resuming Codex (Farhelm) \
                 if a goal is active or Farhelm can't tell whether it is. On hosts that ask before YOLO launches, \
                 Farhelm refuses agents' YOLO and command launches and asks before using an agent-supplied wrapper prefix. \
                 Agents can't replace or delete their own session. Only agents inside a session's own sandbox or container can create, replace or delete sessions there. \
                 Agents in a session's own sandbox or container can only manage sessions there and can't clone sessions or change templates.",
            );
        }
        if matches!(self, Permission::Commands) {
            help.push_str(
                " Saving a template with a wrapper prefix \
                 always needs your approval. \
                 Opening links has separate permissions.",
            );
        }
        help
    }
}

/// One switch's state in the open dialog: its draft, which holds the value being saved and the last refusal, and its
/// focus handle.
struct Switch {
    draft: Draft<bool>,
    focus: FocusHandle,
}

/// `POST /api/hosts/{id}/appearance` with both words, as the helm requires them together.
fn appearance_command(host: i64, choice: (HostIcon, HostColor)) -> Result<Command, PathError> {
    Ok(Command::new(
        Work::Save,
        Method::Post,
        ApiPath::api(&["hosts", &HostView::key(host), "appearance"])?,
        Some(serde_json::json!({ "icon": choice.0, "color": choice.1 })),
        "POST /api/hosts/[host]/appearance",
    ))
}

// ---- Pages ---------------------------------------------------------------------------------------------------------

/// One of the dialog's sections, shown one at a time as a page beside the sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Connection,
    Appearance,
    Checkouts,
    Permissions,
    Credentials,
    Tunnels,
}

impl Page {
    /// Every page, in the old dialog's section order, which the sidebar keeps (R-MQYRV puts Checkouts between
    /// Appearance and Permissions; R-G8CKR puts Credentials and Tunnels after Permissions).
    const ALL: [Page; 6] = [
        Page::Connection,
        Page::Appearance,
        Page::Checkouts,
        Page::Permissions,
        Page::Credentials,
        Page::Tunnels,
    ];

    /// Its stable key, which its sidebar button's and its content's element ids are built from.
    fn key(self) -> &'static str {
        match self {
            Page::Connection => "connection",
            Page::Appearance => "appearance",
            Page::Checkouts => "checkouts",
            Page::Permissions => "permissions",
            Page::Credentials => "credentials",
            Page::Tunnels => "tunnels",
        }
    }

    /// The section's name, on its sidebar button and its page heading: the old section titles.
    fn label(self) -> &'static str {
        match self {
            Page::Connection => "Connection",
            Page::Appearance => "Appearance",
            Page::Checkouts => "Checkouts",
            Page::Permissions => "Permissions",
            Page::Credentials => "Credentials",
            Page::Tunnels => "Tunnels",
        }
    }

    /// The tile's glyph, Settings' own glyph where Settings has the same kind of page.
    fn icon(self) -> Icon {
        match self {
            Page::Connection => Icon::Hosts,
            Page::Appearance => Icon::Appearance,
            Page::Checkouts => Icon::Branch,
            Page::Permissions => Icon::AgentTrust,
            Page::Credentials => Icon::Lock,
            Page::Tunnels => Icon::Tunnel,
        }
    }

    /// The tile's hue, from Settings' group for the same kind of page: where sessions run for the host and its
    /// checkouts, agents for what agents may do, general for the rest.
    fn hue(self, palette: &Palette) -> theme::Token {
        match self {
            Page::Connection | Page::Checkouts | Page::Tunnels => palette.settings_placement(),
            Page::Permissions => palette.settings_agents(),
            Page::Appearance | Page::Credentials => palette.settings_general(),
        }
    }

    /// Appearance needs a known host kind (R-G6A1Q). Credentials and Tunnels need an ordinary SSH host.
    fn offered(self, kind: HostKind) -> bool {
        match self {
            Page::Appearance => kind.supports_appearance(),
            Page::Credentials => kind.offers_credentials(),
            Page::Tunnels => kind.offers_tunnels(),
            Page::Connection | Page::Checkouts | Page::Permissions => true,
        }
    }
}

// ---- The dialog ------------------------------------------------------------------------------------------------------

/// The open dialog: which host it edits, the page shown, each setting's draft and focus handle, and its layer.
pub(crate) struct HostSettingsDialog {
    /// The host's registry id. Fixed for the dialog's life.
    host: i64,
    /// The page shown beside the sidebar. Connection at opening; not kept between openings.
    page: Page,
    /// The shown page's body, which starts at its top on every switch.
    page_scroll: ScrollHandle,
    /// What the Checkouts footer's Discard and Save were last drawn offering: the folder's edit revision (its typed
    /// value and the load it is compared against), and whether Discard was drawn and Save busy. A press acts only on
    /// that revision once the window presented it (R-G9KB0), so an edit since, or a press held across a page switch,
    /// does nothing.
    checkout_frame: ActionFrame<(u64, u64), (bool, bool)>,
    /// The field whose editor is open, if any.
    editing: Option<Field>,
    /// The destination's and the alias's fields, each made afresh from the stored value when its Edit opens it.
    destination: DraftInput,
    alias: DraftInput,
    /// Each field's Edit button, by [`Field::index`]: where focus starts, and where it goes back when the field closes.
    edit_focus: [FocusHandle; 2],
    /// The open field's Save and Cancel.
    save_focus: FocusHandle,
    cancel_focus: FocusHandle,
    /// The icon and color the last appearance click chose, while its save is in flight.
    appearance: Draft<(HostIcon, HostColor)>,
    /// The route switch saves on its own verb and follows the pushed value after the save settles.
    tailscale: Switch,
    /// Route edits wait until a launch has finished using the current connection.
    tailscale_launch_refused: bool,
    /// One per [`Permission`], by [`Permission::index`].
    switches: Vec<Switch>,
    /// The Checkouts section's folder field, a view of its own made with the dialog, so its read of the host's folder
    /// is sent as the dialog opens and its answer reaches only this opening. It lives as long as the dialog, whichever
    /// page is shown, so its draft, save and outcome line are there again on return to Checkouts.
    checkout: Entity<CheckoutField>,
    /// The control here whose press sent nothing last because another save held the host's key (a field's Save, the
    /// picker, a permission). The folder field, a view of its own, keeps its own.
    refused: Refused,
    /// The field whose last Save sent nothing because a session launch was in flight ([`Field::waits_for_launches`]):
    /// its row says so where its save errors show, until its next press gets past the launch check or it closes, and it
    /// replaces the busy line of an earlier press. The draft stays as typed.
    launch_refused: Option<Field>,
    /// The SSH sign-in a Destination save waits for. The field is open and unsaved meanwhile, with no save out.
    sign_in: Option<new_address::SignIn>,
    /// Set right after the layer opens; what the close controls close.
    layer: Option<LayerId>,
    /// The Credentials section, made with the dialog on a host whose kind offers it ([`HostKind::offers_credentials`]);
    /// a host's kind never changes, so it is there for the dialog's whole life or never, whichever page is shown.
    credentials: Option<Entity<credentials::HostCredentialsSection>>,
    /// Kept across page switches so the opened identity, draft and save stay together.
    tunnels: Option<Entity<tunnels::HostTunnelsSection>>,
    /// Set by a close control just before it asks the layer manager to dismiss the dialog, so the dismissal hook can
    /// tell it from Escape ([`dismissed`]); the hook clears it. The control must dismiss outside a dialog update
    /// because the hook may itself update the dialog.
    closing: std::cell::Cell<bool>,
    /// A close pressed during an ordinary save. Only a switch or icon save can carry out
    /// the close later, so this flag belongs to the footer alone.
    close_held: bool,
    /// The press that asked to close while a switch or an icon choice was being saved ([`dismissed`]). That save's
    /// completion settles it ([`Self::settle_waiting_close`]): any later input means that the user went on with
    /// something else, and the close is dropped (R-NR1D5, R-8E0C9). One host has one operation at a time, so there is
    /// at most one save to wait for, and unlike Settings' own waiting close this one counts nothing.
    waiting_close: Option<Mark>,
    /// A press anywhere can cancel a remembered close without changing the current page.
    _input: Subscription,
    /// The refused control whose words the page drawn next scrolls to, because its refusal stopped a waiting close.
    refusal_to_show: Option<ImmediateControl>,
    /// The question asking whether to discard unsaved changes, while it may be open
    /// ([`HostSettingsDialog::ask_discard`]): what a save starting under it closes
    /// ([`HostSettingsDialog::retire_question_under_a_save`]), and a defensive guard against asking twice, which no
    /// input is expected to reach (see there).
    discard_question: Option<LayerId>,
    /// Sends a save the question held back once the question closes ([`HostSettingsDialog::question_closed`]).
    _discard_closed: Option<Subscription>,
    /// The store's pushes, which an open field follows while untouched.
    _pushes: Subscription,
    /// Observe the folder, credentials and tunnels for the sidebar dots and footer. Each has its own view, so
    /// its redraws alone would not redraw the dialog. A change that starts a save
    /// also takes an open discard question away ([`HostSettingsDialog::retire_question_under_a_save`]).
    _children: Vec<Subscription>,
    /// The dialog's own changes and its end, both of which can leave a sign-in with no address to save
    /// ([`HostSettingsDialog::end_superseded_sign_in`]).
    /// The change observer also retires the close message when a save settles.
    _dialog_watches: [Subscription; 2],
}

impl HostSettingsDialog {
    /// A dialog over `view`, following `store` while it lives, and sending the checkout folder's read now. The store is
    /// the current UI session's, which the folder field's read needs too ([`CheckoutField`]: without a session it sends
    /// nothing and stays read-only); a reset closes every dialog, so the dialog never outlives it.
    fn new(
        view: &HostView,
        store: &Entity<HelmStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let pushes = cx.observe_in(store, window, |dialog, store, window, cx| {
            dialog.pushed(&store, window, cx)
        });
        let checkout = cx.new(|cx| {
            CheckoutField::folder(
                FolderScope::Host(HostView::key(view.id)),
                FOLDER_NOTE,
                window,
                cx,
            )
            .with_pinned_save()
        });
        let credentials = HostKind::of(view).offers_credentials().then(|| {
            cx.new(|cx| credentials::HostCredentialsSection::new(view, store, window, cx))
        });
        let tunnels = HostKind::of(view)
            .offers_tunnels()
            .then(|| cx.new(|cx| tunnels::HostTunnelsSection::new(view, store, window, cx)));
        let mut children = vec![cx.observe_in(&checkout, window, |dialog, _, window, cx| {
            dialog.retire_question_under_a_save(window, cx);
            cx.notify();
        })];
        children.extend(credentials.iter().map(|section| {
            cx.observe_in(section, window, |dialog, _, window, cx| {
                dialog.retire_question_under_a_save(window, cx);
                cx.notify();
            })
        }));
        children.extend(tunnels.iter().map(|section| {
            cx.observe_in(section, window, |dialog, _, window, cx| {
                dialog.retire_question_under_a_save(window, cx);
                cx.notify();
            })
        }));
        HostSettingsDialog {
            host: view.id,
            page: Page::Connection,
            page_scroll: ScrollHandle::new(),
            checkout_frame: ActionFrame::default(),
            editing: None,
            destination: Self::field_input(Field::Destination, view, window, cx),
            alias: Self::field_input(Field::Alias, view, window, cx),
            edit_focus: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            save_focus: cx.focus_handle().tab_stop(true),
            cancel_focus: cx.focus_handle().tab_stop(true),
            appearance: Draft::load((view.icon, view.color)),
            tailscale: Switch {
                draft: Draft::load(view.tailscale),
                focus: cx.focus_handle().tab_stop(true),
            },
            tailscale_launch_refused: false,
            switches: Permission::ALL
                .iter()
                .map(|_| Switch {
                    // Shown only while being saved, and set by the click that saves it (`shown`).
                    draft: Draft::load(false),
                    focus: cx.focus_handle().tab_stop(true),
                })
                .collect(),
            checkout,
            layer: None,
            credentials,
            tunnels,
            closing: std::cell::Cell::new(false),
            close_held: false,
            waiting_close: None,
            // Even selecting help text cancels the close. Nothing else in the dialog needs
            // to redraw for that, and the answer from the helm may still be a while coming.
            _input: focus::observe_input(cx, |dialog: &mut Self, cx| {
                if dialog
                    .waiting_close
                    .as_ref()
                    .is_some_and(|mark| focus::has_moved_on(mark, cx))
                {
                    dialog.waiting_close = None;
                    cx.notify();
                }
            }),
            refusal_to_show: None,
            discard_question: None,
            _discard_closed: None,
            refused: Refused::default(),
            launch_refused: None,
            sign_in: None,
            _pushes: pushes,
            _children: children,
            _dialog_watches: [
                cx.observe_self(|dialog, cx| {
                    dialog.end_superseded_sign_in(cx);
                    // A second save can start before the next frame. Clear the first save's
                    // message on notification, including those forwarded by the child pages.
                    if dialog.close_held && !dialog.close_state(cx).0 {
                        dialog.close_held = false;
                    }
                }),
                cx.on_release(|dialog, cx| dialog.end_sign_in(cx)),
            ],
        }
    }

    /// `field`'s text field over a fresh draft of its stored value in `view`, Enter saving it. Enter saves whichever
    /// field is open, which is this one: only the open field is drawn as a text input.
    fn field_input(
        field: Field,
        view: &HostView,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> DraftInput {
        DraftInput::new(
            field.stored(view).unwrap_or_default(),
            TextInputState::new(window, cx),
            Self::input_of(field),
            |dialog, window, cx| {
                if let Some(open) = dialog.editing {
                    dialog.save_field(open, window, cx);
                }
            },
            window,
            cx,
        )
    }

    /// `field`'s text field.
    fn input(&self, field: Field) -> &DraftInput {
        match field {
            Field::Destination => &self.destination,
            Field::Alias => &self.alias,
        }
    }

    /// How a save reaches `field`'s text field inside the dialog.
    fn input_of(field: Field) -> fn(&mut Self) -> &mut DraftInput {
        match field {
            Field::Destination => |dialog| &mut dialog.destination,
            Field::Alias => |dialog| &mut dialog.alias,
        }
    }

    /// The host as the store holds it now; `None` once the registry stopped listing it, or with the window inert.
    fn view(&self, cx: &App) -> Option<HostView> {
        let store = session::current_store(cx)?;
        store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(self.host))
            .cloned()
    }

    /// The store changed: an open field follows its stored value while the user has not touched it, and a Destination
    /// save waiting for its sign-in shows the question the helm asks now.
    fn pushed(&mut self, store: &Entity<HelmStore>, window: &mut Window, cx: &mut Context<Self>) {
        self.show_question(window, cx);
        let Some(field) = self.editing else {
            return;
        };
        let stored = store
            .read(cx)
            .collections()
            .get::<HostView>(&HostView::key(self.host))
            .map(|view| field.stored(view).unwrap_or_default().to_owned());
        if let Some(stored) = stored {
            Self::input_of(field)(self).follow(&stored, window, cx);
            // Following notifies nobody, so the dialog's watch on itself would not see it.
            self.end_superseded_sign_in(cx);
        }
    }

    /// Edit `field`: put its field, seeded with the stored value, in the value's place, and move focus into it, as the
    /// old field's autofocus took it, on every platform. Does nothing while a field is open. Called from Edit's click
    /// (or Enter or Space on it), whose action the [`Mark`] taken here stands for.
    fn edit(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing.is_some() {
            return;
        }
        let Some(view) = self.view(cx) else {
            return;
        };
        *Self::input_of(field)(self) = Self::field_input(field, &view, window, cx);
        self.editing = Some(field);
        // The field is drawn only from the next frame on; the coordinator makes the move once it is, unless the user
        // moved on first.
        let mark = Mark::take(cx);
        let input = self.input(field).input().focus_handle(cx);
        focus::focus_in_layer(&input, &mark, window, cx);
        cx.notify();
    }

    /// Close the open field, discarding its draft, and move focus back to its Edit, which takes the field's place
    /// again, for the action `mark` stands for (Cancel, Escape, or the Save whose success this is). Nothing moves when
    /// the user has moved on since `mark` (a click elsewhere while a save was in flight, say).
    fn leave_editor(&mut self, mark: &Mark, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.editing.take() else {
            return;
        };
        self.launch_refused = None;
        focus::focus_in_layer(&self.edit_focus[field.index()], mark, window, cx);
        cx.notify();
    }

    /// Cancel: close the open field. Refused while its save is in flight.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.field_saving() {
            let mark = Mark::take(cx);
            self.leave_editor(&mark, window, cx);
        }
    }

    /// Save the open `field` as typed. Success closes it and a refusal stays on the row, where Save sends the same
    /// value again, since a refused draft stays touched.
    ///
    /// An untouched field closes like Cancel, before anything else is checked: an earlier change to it (an agent's
    /// rename, or a destination save that timed out) may still be waiting for the host's locks, and sending the value
    /// the field opened with could undo it (R-G409B). A Destination that waits for its sign-in saves by itself after
    /// it, so a press does nothing then.
    fn save_field(&mut self, field: Field, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing != Some(field)
            || self.input(field).draft().is_saving()
            || (field == Field::Destination && self.signing_in())
        {
            return;
        }
        if !self.input(field).draft().is_touched() {
            self.cancel(window, cx);
            return;
        }
        self.send_field(field, Mark::take(cx), window, cx);
    }

    /// Send the open `field` as typed, for the user's action `mark` stands for: their Save, or the last answer of the
    /// SSH sign-in their Save had to wait for ([`new_address`]).
    fn send_field(
        &mut self,
        field: Field,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Each press leaves only its own line: a launch refusal replaces a busy line from an earlier press, and a press
        // that gets past the launch check takes the launch line away, whatever then becomes of its save.
        if field.waits_for_launches().is_some() && super::launch_in_flight(cx) {
            self.launch_refused = Some(field);
            self.refused.record(field.control(), &Ok(()));
            cx.notify();
            return;
        }
        self.launch_refused = None;
        let host = self.host;
        let handle = window.window_handle();
        let started = DraftInput::save(
            self,
            Self::input_of(field),
            &OpKey::host(&HostView::key(host)),
            |value| field.command(host, value),
            window,
            cx,
            move |dialog, settled, cx| {
                if let Outcome::Done(_) = settled.outcome {
                    leave_editor_later(mark, handle, cx);
                } else if let Some(pending) = setup_sign_in::pending(&settled.outcome) {
                    dialog.wait_for_sign_in(pending.attempt, mark, handle, cx);
                }
            },
        );
        // Other work on the host may be in flight, which the row then says; the draft is untouched.
        self.refused.record(field.control(), &started);
        self.retire_question_under_a_save(window, cx);
        if let Err(not_started) = started {
            tracing::debug!(?field, ?not_started, "host setting not saved");
        }
        cx.notify();
    }

    /// Save `value` into the draft `field` reaches at once, with `command`, under the host's key: what a switch or a
    /// picker choice does on a click. A press while that draft's own save is in flight, or while other work on the host
    /// is (the operation store refuses the key), sends nothing: the draft, not saving, goes on showing the stored
    /// value, and `control`, which the press was on, says why ([`Refused`]).
    ///
    /// A close pressed while the save is out waits for it, and the save's completion settles that close
    /// ([`Self::settle_waiting_close`]).
    fn save_now<T: Clone + PartialEq + std::fmt::Debug + 'static>(
        &mut self,
        control: ImmediateControl,
        field: impl Fn(&mut Self) -> &mut Draft<T> + Copy + 'static,
        value: T,
        command: impl FnOnce(&T) -> Result<Command, PathError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = control.id.clone();
        if field(self).edit(value) {
            let key = OpKey::host(&HostView::key(self.host));
            // The completion has no window at hand, and a close needs one.
            let handle = window.window_handle();
            let started = drafts::save(
                self,
                field,
                &key,
                command,
                cx,
                move |dialog, settled, cx| {
                    dialog.settle_waiting_close(control, &settled.outcome, handle, cx)
                },
            );
            self.refused.record(id, &started);
            self.retire_question_under_a_save(window, cx);
            if let Err(not_started) = started {
                tracing::debug!(value = ?field(self).value(), ?not_started, "host setting not saved");
            }
        } else {
            // The draft's own save is in flight: work on the same key.
            self.refused.refuse(id);
        }
        cx.notify();
    }

    /// Go on with the close that waited for `control`'s save, if one did and the user has done nothing since.
    ///
    /// A done save lets it close the dialog as the close control would, which asks first about anything unsaved. A
    /// refused one keeps the dialog and shows `control`'s page, scrolled to the helm's words: after the close they would
    /// have been readable only in Hosts, where the user may not be looking.
    ///
    /// The close is deferred, because this runs inside the dialog's update and the dismissal hook needs the dialog.
    fn settle_waiting_close(
        &mut self,
        control: ImmediateControl,
        outcome: &Outcome,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        let Some(mark) = self.waiting_close.take() else {
            return;
        };
        // The input observer clears the footer, but may not have run yet when this answer arrives.
        if focus::has_moved_on(&mark, cx) {
            return;
        }
        if let Outcome::Refused(_) = outcome {
            self.turn_to(control.page, cx);
            self.refusal_to_show = Some(control);
            return;
        }
        let dialog = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, cx| Self::close(&dialog, window, cx));
        });
    }

    /// The user turned `permission`'s switch to `on`: save it on its route.
    fn toggle(
        &mut self,
        permission: Permission,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (index, host) = (permission.index(), self.host);
        self.save_now(
            ImmediateControl {
                id: permission.id().into(),
                page: Page::Permissions,
                focus: Some(self.switches[index].focus.clone()),
            },
            move |dialog: &mut Self| &mut dialog.switches[index].draft,
            on,
            |on| permission.command(host, *on),
            window,
            cx,
        );
    }

    /// Save a route change through the same host operation key as a destination edit.
    fn toggle_tailscale(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.tailscale_launch_refused = super::launch_in_flight(cx);
        if self.tailscale_launch_refused {
            self.refused.record(TAILSCALE_SWITCH, &Ok(()));
            cx.notify();
            return;
        }
        let host = HostView::key(self.host);
        self.save_now(
            ImmediateControl {
                id: TAILSCALE_SWITCH.into(),
                page: Page::Connection,
                focus: Some(self.tailscale.focus.clone()),
            },
            |dialog: &mut Self| &mut dialog.tailscale.draft,
            on,
            |on| {
                Ok(Command::new(
                    Work::Save,
                    Method::Post,
                    ApiPath::api(&["hosts", &host, "tailscale"])?,
                    Some(serde_json::json!({ "tailscale": on })),
                    "POST /api/hosts/[host]/tailscale",
                ))
            },
            window,
            cx,
        );
    }

    /// The user chose `choice` (a new icon with the shown color, or the shown icon with a new color): save the pair.
    fn choose(
        &mut self,
        choice: (HostIcon, HostColor),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = self.host;
        self.save_now(
            ImmediateControl {
                id: APPEARANCE.into(),
                page: Page::Appearance,
                focus: None,
            },
            |dialog: &mut Self| &mut dialog.appearance,
            choice,
            |choice| appearance_command(host, *choice),
            window,
            cx,
        );
    }

    /// Close the dialog from either close control, or for a close that waited ([`Self::settle_waiting_close`]), through
    /// its dismissal hook (R-KB711), which keeps it open while a save is out and asks first about unsaved changes
    /// ([`dismissed`]). An open field with no save out holds it only when it holds unsaved typing.
    ///
    /// Takes the dialog weakly, outside its own update: the hook reads the dialog, which GPUI refuses during one.
    fn close(dialog: &WeakEntity<Self>, window: &mut Window, cx: &mut App) {
        let Some(layer) = dialog.upgrade().and_then(|dialog| {
            let dialog = dialog.read(cx);
            dialog.closing.set(true);
            dialog.layer
        }) else {
            return;
        };
        layers::dismiss(layer, window, cx);
        // The hook clears the mark; this covers a dismissal that never reached it.
        if let Some(dialog) = dialog.upgrade() {
            dialog.read(cx).closing.set(false);
        }
    }

    /// What a dismissal reads now (R-DBKX9): whether any save of this dialog is out (an open field's, shown or not, a
    /// switch's or the icon's, the checkout folder's, credentials' or tunnels'), and which sections hold unsaved changes.
    fn close_state(&self, cx: &App) -> (bool, Unsaved) {
        let section = self.credentials.as_ref().map(|section| section.read(cx));
        let tunnels = self.tunnels.as_ref().map(|section| section.read(cx));
        let folder = self.checkout.read(cx).edit_state();
        (
            self.field_saving()
                || self.choice_saving()
                || folder == EditState::Saving
                || section.is_some_and(|section| section.saving())
                || tunnels.is_some_and(|section| section.saving()),
            Unsaved {
                connection: self.connection_unsaved(cx),
                checkouts: folder == EditState::Dirty,
                credentials: section.is_some_and(|section| section.unsaved(cx)),
                tunnels: tunnels.is_some_and(|section| section.unsaved(cx)),
            },
        )
    }

    /// Whether the open Destination or Alias field's save is out, whichever page is shown.
    fn field_saving(&self) -> bool {
        self.editing
            .is_some_and(|field| self.input(field).draft().is_saving())
    }

    /// Whether a switch (Tailscale or a permission) or an icon choice is being saved, which a close waits for and then
    /// goes on by itself ([`dismissed`]).
    fn choice_saving(&self) -> bool {
        self.tailscale.draft.is_saving()
            || self.appearance.is_saving()
            || self.switches.iter().any(|switch| switch.draft.is_saving())
    }

    /// Whether the open Destination or Alias field holds typing a close would drop: the user touched it and its text
    /// differs from what the store holds for it now. An open field alone is not enough, which is why this never reads
    /// `editing` by itself: a field opened and left alone, one typed back to the stored value, and one whose save the
    /// helm just accepted hold nothing to lose. The last matters because a done save clears the touched mark at once
    /// while the field itself closes a moment later ([`leave_editor_later`]), and a close in between must not ask. A
    /// field whose save the helm refused keeps its mark and asks, the stored value then being the one the push brought,
    /// so a value the helm applied after all (a timeout's, R-MBSGY) no longer counts once its push arrives. `false`
    /// once the store no longer lists the host, when the dialog closes by itself anyway.
    fn connection_unsaved(&self, cx: &App) -> bool {
        let Some(field) = self.editing else {
            return false;
        };
        let draft = self.input(field).draft();
        draft.is_touched()
            && self
                .view(cx)
                .is_some_and(|view| draft.value() != field.stored(&view).unwrap_or_default())
    }

    /// Ask whether to discard the unsaved changes `unsaved` names, for a dismissal the hook held for them
    /// ([`dismissed`], R-DBKX9). Keep editing (Cancel, and Escape on the question) leaves the dialog, the shown page
    /// and every draft as they were; Discard closes the dialog directly, past the hook, and the drafts go with it.
    ///
    /// The question names what was unsaved when it opened, and its Discard acts on that (R-CYFE7): if by then a save is
    /// out, or a section the question did not name holds unsaved changes (a press that reached the dialog before the
    /// question was drawn, say), Discard closes only the question and the dialog stays for a fresh close to ask again.
    /// A save that starts under the question takes the question away at once ([`Self::retire_question_under_a_save`]),
    /// so the save-out case only guards a Discard that races that. Consent to drop what the question listed is not
    /// consent to drop something else, and a save out must be allowed to report. A section that stopped being unsaved
    /// since (a push brought the typed value, a refused save's timeout having applied it after all, R-MBSGY) is simply
    /// nothing more to drop.
    ///
    /// The question offers no Save, unlike the Settings and template editors' leave questions. What a save says
    /// (whether the host received the credentials, or why not; why a folder or a destination was refused) shows on the
    /// page, which a save-and-close would take away before it could be read; Keep editing leaves the user one press
    /// from the page's Save instead. Focus starts on Keep editing, since a discarded draft cannot be had back.
    fn ask_discard(&mut self, unsaved: Unsaved, window: &mut Window, cx: &mut Context<Self>) {
        // Defensive: never stack a second question over the first. No input is expected to get here while the question
        // is open: it is centered over a veil of its own (R-0WP18), so the veil takes presses on the close controls,
        // and Escape closes only the topmost layer (R-X7RG1), the question, as its Keep editing. Only code that
        // dismissed this dialog's layer by id while the question was up would arrive here, and nothing does today.
        if self
            .discard_question
            .is_some_and(|question| layers::is_open(question, window, cx))
        {
            return;
        }
        let Some(layer) = self.layer else {
            return;
        };
        let (discard_help, keep_help) = unsaved.answers_help();
        let question = Question::new(
            unsaved.title(),
            Answer::new("Discard", HoverHelp::tooltip(discard_help), Tier::Danger),
            unsaved,
        )
        .line(unsaved.line())
        .cancel_answer(Answer::new(
            "Keep editing",
            HoverHelp::tooltip(keep_help),
            Tier::Neutral,
        ))
        .starts_on_cancel()
        // R-K8WN2: the dialogs that share the host and Settings installer keep focus on the
        // control in use when their empty space is clicked.
        .keeps_focus_on_empty_click();
        let mark = Mark::take(cx);
        let dialog = cx.weak_entity();
        // The question is opened from the dialog, so it closes with it if the host goes meanwhile (the layer manager's
        // descendants rule), and needs no subject of its own.
        self.discard_question = prompt::ask(
            question,
            None,
            &mark,
            move |asked: Unsaved, window, cx| {
                let Some(dialog) = dialog.upgrade() else {
                    return;
                };
                // Whatever becomes of the dialog, this answer was not to save the address: a sign-in that finished under
                // the question must not send it.
                dialog.update(cx, |dialog, cx| dialog.end_sign_in(cx));
                let (saving, now) = dialog.read(cx).close_state(cx);
                if !saving && asked.covers(now) {
                    layers::close(layer, window, cx);
                }
            },
            window,
            cx,
        );
        let dialog = cx.weak_entity();
        self._discard_closed = self.discard_question.and_then(|question| {
            layers::when_closed(question, window, cx, move |window, cx| {
                let _ = dialog.update(cx, |dialog, cx| dialog.question_closed(window, cx));
            })
        });
    }

    /// Close the discard question once a save has started under it, as Keep editing would, leaving the dialog, the shown
    /// page and the drafts. The question is modal, but a press that reached a footer Save or a switch before the question
    /// was drawn can still start one (R-CYFE7). Its Discard was consent to drop drafts with nothing sent, and a Discard
    /// pressed after that save settled would close the dialog over its outcome, a refusal included; with the question
    /// gone, the outcome stays on its page and the next close asks afresh. Called wherever a save starts: the inline
    /// field's Save, a switch or an icon choice, and any change on Checkouts, Credentials or Tunnels, which covers their
    /// Save and Use default. Deferred, because the observers run inside updates the layer manager must not re-enter.
    ///
    /// A press on Save before the question draws starts the save but can't take focus from the question (R-XBPQ5).
    /// Focus stays on the question's starting control, so closing it returns focus to its opener. If the press is
    /// refused before a save starts, the question stays open (R-5NHH8).
    fn retire_question_under_a_save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(question) = self.discard_question else {
            return;
        };
        if !layers::is_open(question, window, cx) || !self.close_state(cx).0 {
            return;
        }
        self.discard_question = None;
        window.defer(cx, move |window, cx| layers::close(question, window, cx));
    }

    /// Show `page`. Switching away from Connection cancels an open field whose save is not out, as Cancel would but
    /// without moving focus (the user's press is on the sidebar), so Escape on another page never closes a field
    /// nobody can see; a field whose save is out stays open until the save settles, which closes it on success, and a
    /// Destination field waiting for its sign-in stays open with its question. Only
    /// leaving Connection cancels: a field whose save was refused while another page was shown keeps what was typed
    /// through any further switches until the user is back on Connection to correct it. The new page's body starts at
    /// its top.
    fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        if page == self.page {
            return;
        }
        if self.switch_cancels_field() {
            self.editing = None;
            self.launch_refused = None;
        }
        self.turn_to(page, cx);
    }

    /// Only an idle Connection editor goes away with its page. Use the same test
    /// for the sidebar's buttons so a pending sign-in keeps its ordinary navigation.
    fn switch_cancels_field(&self) -> bool {
        self.page == Page::Connection
            && self.editing.is_some()
            && !self.field_saving()
            && !self.signing_in()
    }

    /// An inline SSH answer belongs to the address edit, even if the address now
    /// matches a push. Cancelling the edit also ends the sign-in.
    fn has_sign_in_answer(&self, cx: &App) -> bool {
        self.destination_question()
            .is_some_and(|form| form.read(cx).has_answer(cx))
    }

    /// Close usually asks first. A masked answer or a URL kept outside the saved
    /// selection can still be lost when there is nothing the question would name.
    fn close_discards(&self, cx: &App) -> bool {
        if !self.has_sign_in_answer(cx)
            && !self
                .credentials
                .as_ref()
                .is_some_and(|section| section.read(cx).has_url_edits())
        {
            return false;
        }
        let (saving, unsaved) = self.close_state(cx);
        !saving && !unsaved.any()
    }

    /// Put `page` beside the sidebar, from its top, and leave everything else as it is. This is how the dialog itself
    /// changes the page ([`Self::settle_waiting_close`]). When the user does ([`Self::show`]), an idle open field on
    /// Connection is cancelled, but here nobody chose to leave it, and its typing must survive (R-48RSY).
    fn turn_to(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.page_scroll.set_offset(gpui::Point::default());
        cx.notify();
    }

    /// Save the folder the Checkouts footer showed: nothing when another page is shown now, or when the field's typed
    /// value or its load changed since that footer was drawn (a fresh footer offers the new one).
    fn save_checkouts(&mut self, shown: (u64, u64), window: &mut Window, cx: &mut Context<Self>) {
        if self.page != Page::Checkouts {
            return;
        }
        self.checkout.update(cx, |field, cx| {
            if field.edit_revision() == shown {
                field.save_from_settings(window, cx);
            }
        });
    }

    /// Discard the folder the Checkouts footer showed, under the same conditions as [`Self::save_checkouts`], and only
    /// while it is unsaved: a save out belongs to the field that sent it.
    fn discard_checkouts(&mut self, shown: (u64, u64), cx: &mut Context<Self>) {
        if self.page != Page::Checkouts {
            return;
        }
        self.checkout.update(cx, |field, cx| {
            if field.edit_revision() == shown && field.edit_state() == EditState::Dirty {
                field.discard(cx);
            }
        });
    }

    /// The footer's offer for the shown page: the page's name and its Discard and Save, while that page
    /// holds unsaved or saving changes and offers a footer Save. `None` otherwise. A page not shown drops its snapshot, so a return
    /// to it never reuses one the window presented before the user left.
    fn page_answers(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<(&'static str, Vec<Button>)> {
        let checkouts = (self.page == Page::Checkouts)
            .then(|| self.checkout_answers(window, cx))
            .flatten();
        if self.page != Page::Checkouts {
            self.checkout_frame.clear();
        }
        let page = self.page;
        let dialog = cx.weak_entity();
        // Asked at press time, as `save_checkouts` asks `self.page`: the section cannot see the dialog's page.
        let still_shown = move |cx: &App| {
            dialog
                .upgrade()
                .is_some_and(|dialog| dialog.read(cx).page == page)
        };
        let credentials = self.credentials.as_ref().and_then(|section| {
            section.update(cx, |section, cx| {
                if page == Page::Credentials {
                    section.footer_answers(still_shown.clone(), window, cx)
                } else {
                    section.clear_footer();
                    None
                }
            })
        });
        let tunnels = self.tunnels.as_ref().and_then(|section| {
            section.update(cx, |section, cx| {
                section.footer_answers(page == Page::Tunnels, still_shown, window, cx)
            })
        });
        checkouts
            .map(|answers| (Page::Checkouts.label(), answers))
            .or(credentials.map(|answers| (Page::Credentials.label(), answers)))
            .or(tunnels.map(|answers| (Page::Tunnels.label(), answers)))
    }

    /// The Checkouts footer's Discard and Save, mirroring Settings' page footer: Discard while the folder is unsaved,
    /// and Save, busy while its save is out or the refusal still needs a reload or a choice at the field.
    /// The button ids belong to this page so a press held across a page switch never lands on Credentials' buttons.
    fn checkout_answers(&mut self, window: &Window, cx: &mut Context<Self>) -> Option<Vec<Button>> {
        let (state, revision, needs_review) = {
            let field = self.checkout.read(cx);
            (
                field.edit_state(),
                field.edit_revision(),
                field.needs_review(),
            )
        };
        if state == EditState::Clean {
            self.checkout_frame.clear();
            return None;
        }
        let saving = state == EditState::Saving;
        // Keep Discard available on refusal. Save must wait for the user to see the enabled button again.
        let busy = saving || needs_review;
        let action = self
            .checkout_frame
            .capture(revision, (!saving, busy), window);
        let mut answers = Vec::new();
        if !saving {
            let (dialog, action) = (cx.weak_entity(), action.clone());
            answers.push(
                Button::new(
                    "checkout-folder-discard",
                    "Discard",
                    HoverHelp::tooltip("Restore this host's saved checkout folder"),
                    Role::Button,
                )
                .discards(true)
                .tier(Tier::Ghost)
                .on_click(move |_, _, cx| {
                    let Some(&shown) = action.shown_before_press(cx) else {
                        return;
                    };
                    let _ = dialog.update(cx, |dialog, cx| dialog.discard_checkouts(shown, cx));
                }),
            );
        }
        let dialog = cx.weak_entity();
        answers.push(
            Button::new(
                "checkout-folder-save",
                if saving { "Saving…" } else { "Save" },
                HoverHelp::tooltip("Save the checkout folder for this host"),
                Role::Button,
            )
            .accessible_name("Save")
            .tier(Tier::Primary)
            // Busy, not disabled, so a clicked Save keeps focus through its save (R-7P3DR).
            .busy(busy)
            .on_click(move |_, window, cx| {
                let Some(&shown) = action.shown_before_press(cx) else {
                    return;
                };
                let _ = dialog.update(cx, |dialog, cx| dialog.save_checkouts(shown, window, cx));
            }),
        );
        Some(answers)
    }

    /// The Credentials section, where the host offers it, for tests that drive or inspect it.
    #[cfg(test)]
    pub(crate) fn credentials(&self) -> Option<&Entity<credentials::HostCredentialsSection>> {
        self.credentials.as_ref()
    }
}

/// What a save-at-once control shows: the value being saved while `draft`'s save is in flight, `stored` otherwise. With
/// no optimistic copy, a refused save therefore shows the stored value again with nothing to restore.
fn shown<T: Clone + PartialEq>(draft: &Draft<T>, stored: T) -> T {
    if draft.is_saving() {
        draft.value().clone()
    } else {
        stored
    }
}

/// Close the open field of the dialog `cx` belongs to, from a save's completion, which has no window at hand: once the
/// completion has returned, in `window` if it is still open. Deferred only to leave the dialog's update and reach its
/// window; the move itself waits for no frame. `mark` is the Save's, so focus goes back to Edit only if the user has
/// not moved on since, and any key press counts, an Escape the open field refused while the save ran included: the
/// user did press a key, and focus then stays with the coordinator's recovery.
fn leave_editor_later(mark: Mark, window: AnyWindowHandle, cx: &mut Context<HostSettingsDialog>) {
    let dialog = cx.weak_entity();
    cx.defer(move |cx| {
        let _ = window.update(cx, |_, window, cx| {
            let _ = dialog.update(cx, |dialog, cx| dialog.leave_editor(&mark, window, cx));
        });
    });
}

/// A handler that runs `act` on the dialog, if it is still open.
fn on_dialog<E>(
    dialog: WeakEntity<HostSettingsDialog>,
    act: fn(&mut HostSettingsDialog, &mut Window, &mut Context<HostSettingsDialog>),
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    move |_, window, cx| {
        let _ = dialog.update(cx, |dialog, cx| act(dialog, window, cx));
    }
}

// ---- Drawing ---------------------------------------------------------------------------------------------------------

impl Render for HostSettingsDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        if let Some(refused) = self.refusal_to_show.take() {
            // The refusal sits under its control, which can be below the fold. From the page's bottom, the reveal puts
            // the control at the top of the view or leaves it where it is, so its line shows either way. The reveal
            // waits for this frame, since only a drawn control has a position. By then focus recovery may have scrolled
            // the page elsewhere (the control that held focus went with the page shown before), so the page goes back
            // to its bottom first.
            self.page_scroll.scroll_to_bottom();
            let scroll = self.page_scroll.clone();
            window.defer(cx, move |window, cx| {
                scroll.set_offset(point(px(0.), -scroll.max_offset().y));
                if let Some(control) = refused.focus {
                    focus::reveal_control(&control, window, cx);
                }
                window.refresh();
            });
        }
        let close_discards = self.close_discards(cx);
        let close = Button::new(
            "host-settings-footer-close",
            "Close",
            HoverHelp::tooltip(CLOSE_HELP),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .discards(close_discards)
        .on_click({
            let weak = weak.clone();
            move |_, window, cx| HostSettingsDialog::close(&weak, window, cx)
        });
        // Gone from the registry: the dialog closes as its subject goes, and until then shows nothing to change.
        let (title, heading, tile, body): (Line, _, _, AnyElement) = match self.view(cx) {
            Some(view) => {
                let kind = HostKind::of(&view);
                let navigation = self.navigation(kind, close_discards, window, cx);
                let content = self.page_content(&view, kind, palette, window, cx);
                let pane = frame::page_pane(
                    "host-settings-body",
                    self.page_heading(palette),
                    content,
                    &self.page_scroll,
                    palette,
                );
                let body = div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .text_color(theme::color(palette.fg_0))
                    .child(navigation)
                    .child(pane)
                    .into_any_element();
                let tile = kind
                    .supports_appearance()
                    .then(|| host_mark(view.icon, view.color, px(TILE_MARK), palette));
                // Named "Host settings · <name>", as the old dialog was, the name escaped; the heading shows the name
                // alone.
                let title = HostSentence::new("host-settings-title")
                    .text("Host settings · ")
                    .host(&display_name(&view));
                (title.into(), Some(heading(&view, palette)), tile, body)
            }
            None => ("Host settings".into(), None, None, div().into_any_element()),
        };
        let (unsaved, mut answers) = self
            .page_answers(window, cx)
            .map_or((None, Vec::new()), |(name, answers)| (Some(name), answers));
        answers.push(close);
        let frame = DialogFrame::new("host-settings", title, body, answers);
        // A page with unsaved changes leads the footer with its name, as Settings' footer does, and its Discard and
        // Save stand apart from Close; otherwise the note says which settings wait for Save.
        let mut frame = match unsaved {
            Some(name) => frame
                .footer_lead(editing::unsaved_lead(
                    "host-settings-unsaved",
                    name,
                    palette,
                ))
                .separate_close(),
            None => frame.note(if self.credentials.is_some() {
                FOOTER_NOTE_WITH_CREDENTIALS
            } else {
                FOOTER_NOTE
            }),
        };
        if (self.close_held && self.close_state(cx).0)
            || self
                .waiting_close
                .as_ref()
                .is_some_and(|mark| !focus::has_moved_on(mark, cx))
        {
            const WORDS: &str = "Waiting for the save to finish…";
            // Keyed state lasts only while the band is drawn. Don't scroll back to it on
            // every redraw once the user has scrolled away.
            let mut reveal = false;
            window.use_keyed_state("host-settings-first-wait", cx, |_, _| reveal = true);
            let status = div()
                .id("host-settings-waiting")
                .role(Role::Status)
                .aria_label(WORDS)
                .aria_value(WORDS)
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(WORDS);
            frame = frame.footer_band(
                host_text::announced(status, gpui::accesskit::Live::Polite),
                reveal,
            );
        }
        // What a credential or tunnel save reported is pinned above the footer's answers
        // while that page is shown, so it is seen beside the Save that caused it however far the page is scrolled.
        let outcome = self
            .credentials
            .as_ref()
            .filter(|_| self.page == Page::Credentials)
            .map(|section| section.read(cx).outcome_lines(cx))
            .or_else(|| {
                self.tunnels
                    .as_ref()
                    .filter(|_| self.page == Page::Tunnels)
                    .map(|section| section.read(cx).outcome_lines(cx))
            })
            .filter(|lines| !lines.is_empty());
        if let Some(lines) = outcome {
            // The lines hold no control, so the frame gives them a stop. Name it for the save that
            // produced the result, even when the delivery warning fills the region (R-W4PPP).
            let (label, id) = if self.page == Page::Tunnels {
                ("Tunnel save result", "host-tunnels-outcome")
            } else {
                ("Credential save result", "host-credentials-outcome")
            };
            frame = frame.notices_stop(label).notices(
                div()
                    .id(id)
                    .flex()
                    .flex_col()
                    .gap(px(GROUP_GAP))
                    .w_full()
                    .min_w_0()
                    .children(lines),
            );
        }
        frame = frame
            .width(px(WIDTH))
            .fixed_height(px(HEIGHT))
            .split_body()
            .close(
                "Close host settings",
                HoverHelp::tooltip(CLOSE_HELP),
                false,
                move |_, window, cx| HostSettingsDialog::close(&weak, window, cx),
            )
            .close_discards(close_discards);
        if let Some(heading) = heading {
            frame = frame.heading(heading);
        }
        if let Some(tile) = tile {
            frame = frame.tile(tile);
        }
        frame
    }
}

// ---- Drawing: the sidebar and the page heading ----------------------------------------------------------------------

impl HostSettingsDialog {
    /// The section sidebar: one button per section the host's kind offers, in [`Page::ALL`]'s order, in a list that
    /// scrolls on its own when the window is too short for it. Unlike Settings' sidebar it has no search field and no
    /// group headings: five sections need neither.
    fn navigation(
        &self,
        kind: HostKind,
        close_discards: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let palette = theme::palette(cx);
        let scroll = scroll_handle("host-settings-navigation-scroll".into(), window, cx);
        // Enter on the selected section does nothing. The address and alias fields
        // themselves save on Enter. A visible SSH answer has its own return target.
        let fallback = (close_discards || self.page_edited(self.page, cx))
            && !(self.page == Page::Connection && self.has_sign_in_answer(cx));
        let leaving_discards = self.switch_cancels_field() && self.connection_unsaved(cx);
        let buttons: Vec<_> = Page::ALL
            .into_iter()
            .filter(|page| page.offered(kind))
            .map(|page| {
                let handle = focus::control_handle(
                    format!("host-settings-section-{}-focus", page.key()),
                    window,
                    cx,
                );
                if fallback && page == self.page {
                    focus::card_fallback(&handle, window, cx);
                }
                self.page_button(page, palette, cx)
                    .focus(&handle)
                    .discards(leaving_discards && page != self.page)
            })
            .collect();
        let list = div()
            .id("host-settings-navigation-region")
            .debug_selector(|| "host-settings-navigation-region".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(3.))
            .pb(px(4.))
            .overflow_y_scroll()
            .children(buttons);
        div()
            .id("host-settings-sections")
            .role(Role::Navigation)
            .aria_label("Host settings sections")
            .flex_none()
            .w(px(frame::SIDEBAR_WIDTH))
            .min_h_0()
            .flex()
            .flex_col()
            .p(px(8.))
            .bg(theme::color(palette.bg_1))
            .border_r_1()
            .border_color(theme::color(palette.border_dim))
            .child(focus::scroll_region(
                scroll_from_controls(list, &scroll),
                &scroll,
            ))
            .into_any_element()
    }

    /// `page`'s sidebar button, as Settings draws its own: the section's tile and name, pressed while shown, and the
    /// unsaved dot while the page holds unsaved or saving changes ([`Self::page_edited`]), which its accessible name
    /// says too.
    fn page_button(&self, page: Page, palette: &Palette, cx: &Context<Self>) -> Button {
        let weak = cx.weak_entity();
        let selected = page == self.page;
        let edited = self.page_edited(page, cx);
        let content = div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(7.))
            .child(frame::tile(
                page.icon(),
                page.hue(palette),
                page.hue(palette),
                false,
                selected,
                palette,
            ))
            .child(div().flex_1().min_w_0().truncate().child(page.label()))
            .children(edited.then(|| editing::dot(selected, palette)));
        Button::new(
            format!("host-settings-section-{}", page.key()),
            page.label(),
            HoverHelp::tooltip(format!("Show {} settings", page.label())),
            Role::Button,
        )
        .tier(Tier::Nav)
        .pressed(selected)
        .content(content)
        .when(edited, |button| {
            button.accessible_name(format!("{} (unsaved changes)", page.label()))
        })
        .on_click(move |_, _, cx| {
            let _ = weak.update(cx, |dialog, cx| dialog.show(page, cx));
        })
    }

    /// Whether `page` holds changes the user has not saved, or a save still out: the folder field's draft on Checkouts,
    /// the selection on Credentials or Tunnels, or the open field on Connection, as the close question judges it
    /// ([`Self::connection_unsaved`]), so the dot and the question never disagree. A switch and an icon choice save as
    /// they are made and get no dot, on any page.
    fn page_edited(&self, page: Page, cx: &App) -> bool {
        match page {
            Page::Checkouts => self.checkout.read(cx).edit_state() != EditState::Clean,
            Page::Credentials => self
                .credentials
                .as_ref()
                .is_some_and(|section| section.read(cx).edited(cx)),
            Page::Tunnels => self
                .tunnels
                .as_ref()
                .is_some_and(|section| section.read(cx).edited(cx)),
            Page::Connection => self.field_saving() || self.connection_unsaved(cx),
            Page::Appearance | Page::Permissions => false,
        }
    }

    /// The shown page's heading, pinned above its body: the section's large tile and its name. It carries no
    /// description and no scope line: every setting here is this host's, which the dialog's own header already says.
    fn page_heading(&self, palette: &Palette) -> AnyElement {
        let page = self.page;
        frame::heading_band(&self.page_scroll, palette)
            .items_center()
            .gap(px(12.))
            .child(frame::tile(
                page.icon(),
                page.hue(palette),
                page.hue(palette),
                true,
                false,
                palette,
            ))
            .child(
                div()
                    .id("host-settings-heading")
                    .debug_selector(|| "host-settings-heading".into())
                    .role(Role::Heading)
                    .aria_label(page.label())
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(16.))
                    .line_height(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(page.label()),
            )
            .into_any_element()
    }
}

// ---- Drawing: the pages ---------------------------------------------------------------------------------------------

impl HostSettingsDialog {
    /// The shown page's body: one section group holding that page's cards.
    fn page_content(
        &self,
        view: &HostView,
        kind: HostKind,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        match self.page {
            Page::Connection => vec![self.connection(view, kind, palette, window, cx)],
            Page::Appearance => vec![self.appearance_section(view, palette, cx)],
            Page::Checkouts => vec![self.checkouts(cx)],
            Page::Permissions => vec![self.permissions(view, palette, window, cx)],
            Page::Tunnels => self
                .tunnels
                .iter()
                .map(|tunnels| section(Page::Tunnels, vec![tunnels.clone().into_any_element()]))
                .collect(),
            // The section draws its own cards and outcome lines (its module docs).
            Page::Credentials => self
                .credentials
                .iter()
                .map(|credentials| {
                    section(
                        Page::Credentials,
                        vec![credentials.clone().into_any_element()],
                    )
                })
                .collect(),
        }
    }

    /// Connection, one card: SSH hosts can edit the address and its trust policy. Every host can change its alias.
    fn connection(
        &self,
        view: &HostView,
        kind: HostKind,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut rows = Vec::new();
        if kind.edits_destination() {
            rows.push(self.field_row(Field::Destination, view, palette, cx));
        }
        rows.push(self.field_row(Field::Alias, view, palette, cx));
        if kind.edits_destination() {
            rows.push(self.tailscale_row(view, palette, window, cx));
        }
        section(
            Page::Connection,
            vec![card::rows(rows, cx).into_any_element()],
        )
    }

    /// The route warning sits below the switch so selecting it cannot reconnect the host. A refusal restores
    /// the pushed route and shows the reason below. The switch takes no press until that route is on screen
    /// ([`presented_switch`]), since the route decides how the host's SSH key is checked.
    fn tailscale_row(
        &self,
        view: &HostView,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        const LABEL: &str = "Tailscale host";
        const HELP: &str = "Connect through Tailscale and verify the host's advertised SSH key instead of using \
                           ~/.ssh/known_hosts. Changing this setting reconnects the host.";
        let weak = cx.weak_entity();
        let toggle = presented_switch(
            TAILSCALE_SWITCH,
            LABEL,
            HELP,
            Some(shown(&self.tailscale.draft, view.tailscale)),
            move |on, window, cx| {
                let _ = weak.update(cx, |dialog, cx| dialog.toggle_tailscale(on, window, cx));
            },
            window,
            cx,
        )
        .focus(&self.tailscale.focus);
        card::switch_group(TAILSCALE_SWITCH, toggle, HELP, cx)
            .children(self.tailscale.draft.refusal().map(|refusal| {
                failure_line("host-settings-tailscale-error".into(), refusal, palette)
            }))
            .children(self.tailscale_launch_refused.then(|| {
                failure_line(
                    "host-settings-tailscale-launch".into(),
                    &HostText::from_host(super::LAUNCH_IN_FLIGHT),
                    palette,
                )
            }))
            .children(self.refused.line(TAILSCALE_SWITCH, |id, text| {
                failure_line(id.into(), &HostText::from_host(text), palette)
            }))
            .into_any_element()
    }

    /// One Connection row (`.host-settings-row`): its label, then its value with Edit, or its open field with Save and
    /// Cancel under it; then the helm's words for the field's last refused save, until its next save starts.
    /// An SSH question can hold Save before the write starts. Only the write reads "Saving…".
    fn field_row(
        &self,
        field: Field,
        view: &HostView,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        let (label, edit_label, placeholder, edit_help, save_help) = match field {
            Field::Destination => (
                "Destination",
                "Edit destination",
                "SSH destination",
                "Change this host's SSH destination",
                "Save the new SSH destination",
            ),
            Field::Alias => (
                "Alias",
                "Edit alias",
                "Host alias",
                "Change the name this host is shown under",
                "Save the new alias",
            ),
        };
        let key = field.key();
        let content = if self.editing == Some(field) {
            let input = self.input(field);
            let saving = input.draft().is_saving();
            let signing_in = field == Field::Destination && self.signing_in();
            let mut text = TextInput::new(
                format!("host-settings-{key}-input"),
                input.input(),
                placeholder,
                HoverHelp::tooltip(match field {
                    Field::Destination => format!(
                        "{} Press Enter to save.",
                        super::add::destination_help(view.tailscale)
                    ),
                    Field::Alias => format!("{placeholder} (press Enter to save)"),
                }),
            );
            if field == Field::Destination {
                text = text.monospace();
            }
            let save = Button::new(
                format!("host-settings-{key}-save"),
                if saving { "Saving…" } else { "Save" },
                HoverHelp::tooltip(save_help),
                Role::Button,
            )
            .tier(Tier::Primary)
            .compact()
            .accessible_name("Save")
            .busy(saving || signing_in)
            .focus(&self.save_focus)
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |dialog, cx| dialog.save_field(field, window, cx));
            });
            let cancel = Button::new(
                format!("host-settings-{key}-cancel"),
                "Cancel",
                HoverHelp::tooltip("Keep the current value"),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .compact()
            .disabled(saving)
            .discards(!saving && (self.connection_unsaved(cx) || self.has_sign_in_answer(cx)))
            .focus(&self.cancel_focus)
            .on_click(on_dialog(cx.weak_entity(), HostSettingsDialog::cancel));
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .text_size(metrics::TEXT_SM)
                .child(text)
                .when(field == Field::Destination, |open| {
                    open.child(help(super::add::destination_help(view.tailscale), palette))
                })
                .child(div().flex().gap(px(8.)).child(save).child(cancel))
                .when(field == Field::Destination, |open| {
                    open.children(self.sign_in_part(palette))
                })
                .into_any_element()
        } else {
            let value = match field.stored(view).map(HostText::from_host) {
                Some(value) => host_text::element(&value)
                    .when(field == Field::Destination, |value| {
                        value.font_family(TERMINAL_FONT)
                    }),
                None => div().child("none"),
            };
            // Named for what it edits, as the old buttons were, with "Edit" on the button: two buttons named "Edit"
            // would not say which value each changes. Unavailable while the other field is open (one setting at a
            // time, as the old dialog had it); focus is then in that field, which Edit moved it into.
            let edit = Button::new(
                format!("host-settings-edit-{key}"),
                edit_label,
                HoverHelp::tooltip(edit_help),
                Role::Button,
            )
            .content(div().child("Edit"))
            .compact()
            .disabled(self.editing.is_some())
            .focus(&self.edit_focus[field.index()])
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |dialog, cx| dialog.edit(field, window, cx));
            });
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(ROW_GAP))
                .child(
                    value
                        .flex_1()
                        .min_w_0()
                        .text_color(theme::color(palette.fg_0)),
                )
                .child(div().flex_none().child(edit))
                .into_any_element()
        };
        let refusal = self.input(field).draft().refusal().map(|refusal| {
            failure_line(
                SharedString::from(format!("host-settings-{key}-error")),
                refusal,
                palette,
            )
            .ml(px(ROW_LABEL + ROW_GAP))
        });
        let busy = self.refused.line(field.control(), |id, text| {
            failure_line(id.into(), &HostText::from_host(text), palette).ml(px(ROW_LABEL + ROW_GAP))
        });
        let during_launch = field
            .waits_for_launches()
            .filter(|_| self.launch_refused == Some(field))
            .map(|prefix| {
                let words = format!("{prefix}{}", super::LAUNCH_IN_FLIGHT);
                failure_line(
                    SharedString::from(format!("host-settings-{key}-launch")),
                    &HostText::from_host(words),
                    palette,
                )
                .ml(px(ROW_LABEL + ROW_GAP))
            });
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                // The label beside the value's line, or at the top of an open field's block (the old grid's
                // baseline alignment, which put it level with the field's first line).
                div()
                    .flex()
                    .when(self.editing == Some(field), |row| row.items_start())
                    .when(self.editing != Some(field), |row| row.items_center())
                    .gap(px(ROW_GAP))
                    .text_size(px(LABEL_TEXT))
                    .line_height(px(LABEL_LINE_HEIGHT))
                    .child(
                        div()
                            .flex_none()
                            .w(px(ROW_LABEL))
                            .text_color(theme::color(palette.fg_1))
                            .child(label),
                    )
                    .child(content),
            )
            .children(refusal)
            .children(during_launch)
            .children(busy)
            .into_any_element()
    }

    /// Appearance, one card: the picker's rows ([`appearance`]), then its refusal line and the line saying why a press
    /// sent nothing.
    fn appearance_section(
        &self,
        view: &HostView,
        palette: &Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let weak = cx.weak_entity();
        let picker = appearance::picker(
            shown(&self.appearance, (view.icon, view.color)),
            move |choice, window, cx| {
                let _ = weak.update(cx, |dialog, cx| dialog.choose(choice, window, cx));
            },
            palette,
        );
        let mut children = vec![card::rows(picker, cx).into_any_element()];
        children.extend(self.appearance.refusal().map(|refusal| {
            failure_line(format!("{APPEARANCE}-error").into(), refusal, palette).into_any_element()
        }));
        children.extend(self.refused.line(APPEARANCE, |id, text| {
            failure_line(id.into(), &HostText::from_host(text), palette).into_any_element()
        }));
        section(Page::Appearance, children)
    }

    /// Checkouts: Settings' "New checkouts" card over the host's folder field, with Use default on the card's heading
    /// while the host has a folder of its own ([`CheckoutField::use_default_button`]). The field's Save is the
    /// footer's ([`Self::checkout_answers`]).
    fn checkouts(&self, cx: &Context<Self>) -> AnyElement {
        let use_default = self
            .checkout
            .read(cx)
            .use_default_button(self.checkout.downgrade())
            .map(IntoElement::into_any_element);
        let card = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(card::heading("New checkouts", None, use_default, cx))
            .child(card::rows([self.checkout.clone()], cx));
        section(Page::Checkouts, vec![card.into_any_element()])
    }

    /// Permissions, two cards: what agents may start and run on this host, then which links they may open. The
    /// switches keep [`Permission::ALL`]'s order across the two.
    fn permissions(
        &self,
        view: &HostView,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let mut group = |title: &'static str, permissions: &[Permission]| {
            let rows: Vec<_> = permissions
                .iter()
                .map(|&permission| self.permission_row(permission, view, palette, window, cx))
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(card::heading(title, None, None, cx))
                .child(card::rows(rows, cx))
                .into_any_element()
        };
        section(
            Page::Permissions,
            vec![
                group(
                    "Sessions & commands",
                    &[
                        Permission::Yolo,
                        Permission::OwnSessions,
                        Permission::Commands,
                    ],
                ),
                group("Links", &[Permission::Links, Permission::LocalLinks]),
            ],
        )
    }

    /// A permission's scope and any refusal sit below the switch, outside its click target.
    /// The switch takes no press until its value is on screen
    /// ([`presented_switch`]): a refused save puts the stored value back at once, and Space aimed at the refused one
    /// would otherwise ask for the same permission again.
    fn permission_row(
        &self,
        permission: Permission,
        view: &HostView,
        palette: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let switch_on = |permission: Permission| {
            shown(
                &self.switches[permission.index()].draft,
                permission.stored(view),
            )
        };
        let weak = cx.weak_entity();
        let switch = &self.switches[permission.index()];
        let failure = switch.draft.refusal().map(|refusal| {
            failure_line(
                SharedString::from(format!("{}-error", permission.id())),
                refusal,
                palette,
            )
        });
        let toggle = presented_switch(
            permission.id(),
            permission.label(),
            permission.tooltip(),
            Some(switch_on(permission)),
            move |on, window, cx| {
                let _ = weak.update(cx, |dialog, cx| dialog.toggle(permission, on, window, cx));
            },
            window,
            cx,
        )
        .focus(&switch.focus);
        card::switch_group(permission.id(), toggle, permission.help(switch_on), cx)
            .children(failure)
            .children(self.refused.line(&permission.id(), |id, text| {
                failure_line(id.into(), &HostText::from_host(text), palette)
            }))
            .into_any_element()
    }
}

/// The header's heading in the title's place (`HostDialogHeader`): the host's name, then its phase (the dot and words
/// in the phase's tone, as its row shows them) and, for a host that reports one, the build it runs.
fn heading(view: &HostView, palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            host_text::element(&display_name(view))
                .truncate()
                .text_size(metrics::TEXT_TITLE)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::color(palette.fg_0)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(12.))
                .text_size(metrics::TEXT_SM)
                .text_color(theme::color(palette.fg_1))
                .child(
                    div()
                        .id("host-settings-status")
                        .role(Role::Status)
                        .aria_label(phase::host_words(view))
                        .child(phase_dot_and_words(
                            phase::host_words(view),
                            phase::tone(&view.state),
                            1.,
                            palette,
                        )),
                )
                .children(phase::reported_build(&view.state).map(|build| {
                    HostSentence::new("host-settings-version")
                        .text("Farhelm ")
                        .mono(&HostText::from_host(build))
                })),
        )
}

/// A page's section group: `children` (its cards and outcome lines) 14 pixels apart, a group named after the page
/// under `host-settings-<key>`, which tests and the test bridge find. Its title is the pinned page heading, so it
/// draws none of its own.
fn section(page: Page, children: Vec<AnyElement>) -> AnyElement {
    div()
        .id(SharedString::from(format!("host-settings-{}", page.key())))
        .role(Role::Group)
        .aria_label(page.label())
        .flex()
        .flex_col()
        .gap(px(SECTION_GAP))
        .min_w_0()
        .children(children)
        .into_any_element()
}

/// A help paragraph (`.host-settings-help`): 12 pixels in the quieter ink.
fn help(text: impl Into<SharedString>, palette: &Palette) -> Div {
    div()
        .text_size(metrics::TEXT_SM)
        .line_height(px(HELP_LINE_HEIGHT))
        .text_color(theme::color(palette.fg_1))
        .child(text.into())
}

/// The helm's words for a refused save, under the setting that made it (`.host-settings-outcome`), as an alert drawn
/// under `id` so tests and the test bridge find it beside its control. The words may quote host values, so they are
/// host text, one labelled node.
fn failure_line(id: SharedString, refusal: &HostText, palette: &Palette) -> Div {
    div()
        .text_size(metrics::TEXT_SM)
        .line_height(px(HELP_LINE_HEIGHT))
        .text_color(theme::color(palette.danger))
        .child(
            div()
                .id(gpui::ElementId::Name(format!("{id}-alert").into()))
                .role(Role::Alert)
                .child(HostSentence::new(gpui::ElementId::Name(id)).host_lines(refusal)),
        )
}
