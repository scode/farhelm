//! Bulk marking: Shift-click, Shift-drag and Cmd-click (Ctrl-click on Linux) mark sessions without opening them, and
//! the heading's bar acts on the marked sessions that are shown.
//!
//! CONTRACT/session-list.md (its "Marking rows" and marked-bar rules). Ported from the old app's `list/marking.rs`
//! (`Gesture`, `mark`, `effective`, `MetadataAction`, `admitted_targets`, `MarkedBar`) at reference commit `24bc0580`.
//! Here's the TLDR of its rules:
//!
//! - **Gestures.** Shift-click marks the range from the open session to the clicked row in the order the list shows
//!   (pins first, as the order hold keeps it) and replaces every earlier mark; with the open session not shown, it
//!   marks only the clicked row. Cmd-click or Ctrl-click toggles one row, the open one included;
//!   [`Gesture::from_modifiers`] takes either key on every platform, but on macOS the platform layer turns a Ctrl-click
//!   into a secondary click before it reaches the row, so there Cmd-click is the toggle, as R-XMZWD now says.
//!   Shift wins when both are held, and Alt changes nothing. Shift-drag takes the start row as the range anchor and
//!   reuses the grip's drag owner ([`super::pin_drag`]). A plain click opens the session and clears every mark.
//!   Marking never changes which session is open. Only the row's open control reads a gesture: its menu button, its
//!   status dot and its bell keep their own actions and neither mark nor clear.
//! - **Stored and effective marks.** The window keeps the marked keys, never saved, per UI session, so a reset forgets
//!   them as the old app's reload did. Every count, offer and target is projected from the rows shown now
//!   ([`effective`], [`project`]): a filter or the Hosts panel hides a mark without forgetting it, a hidden mark is
//!   never counted or acted on, and a listing that is not available shows none. Only a listing that proves a session
//!   gone (`session::listing_proves_gone`) forgets its mark.
//! - **A held click belongs to the offer at mouse-down.** The bar and menu reuse element IDs across redraws.
//!   Mouse-up can therefore reach a new handler, even one that would close a terminal opened during the press.
//!   Lifecycle and environment actions require the same offer since before the press, even before closing the menu.
//! - **Targets never grow.** An action takes the targets as they were drawn, keeps only those still shown and marked
//!   when it runs, and never adds one ([`admitted`]).
//! - **The marked bar.** While any mark is effective, the heading's band holds "N marked", the applicable lifecycle
//!   actions ([`Projection`]), the marked menu's ⋯ (only while a metadata action applies to a marked row) and Clear,
//!   in place of the order's title, the count, Trash, Templates and New. The cut listing's warning and the failure line
//!   stay under it. Trash's view and any dialog it opened stay alive; only its button is not drawn. New's shortcut
//!   still opens the launcher. During a Shift sweep the heading keeps its height and only the count changes
//!   ([`PreDragHeader`]).
//! - **The metadata actions** ([`MetadataAction`]) follow the row menus. Pin and Unpin split marked rows by pin state,
//!   Mute and Unmute by mute state, and Mark read and Mark unread by the row's seen toggle. The Mute child menu
//!   supplies one deadline for the eligible rows it opened with. Retired containerized sessions support Delete only
//!   (`super::retired`). Each action sends the row's ordinary request, so its refusal shows on the
//!   row as the row menu's would. A row whose own commands are refused at that moment (`menu::refused`: a request in
//!   flight or held for bulk work, its YOLO question or its interrupted card's Replace question open) is
//!   skipped and shows its work's "not started" line ([`super::bulk`]). The marks are cleared once the writes are sent,
//!   not when they are answered.
//! - **Escape** in the list's column clears the marks and lets the key go on, so the window's own Escape (a tooltip
//!   put away) still happens. A menu, a dialog, an inline question or the terminal that holds focus takes Escape before
//!   it reaches the list, and keeps the marks.
//! - **Focus.** When Clear, Escape or a listing change removes the bar, the focus coordinator recovers focus if its
//!   control disappeared. A metadata action from the marked menu hands focus to the order's title only when closing
//!   the menu returned it to the bar's ⋯; otherwise focus stays where it was before the menu opened.
//!
//! An interaction counter ([`Marks::revision`]) moves with every marking choice, so a bulk action accepted
//! earlier can tell whether the user has made a newer one since, and clears its own targets only if not.
//!
//! The bar and the marked menu share Stop and Delete availability. Environment actions appear only
//! for eligible hosts and can be disabled during activity checks. Each skip is explained on its row.
//!
//! NOTE: GPUI cannot report `aria-haspopup`.
//!
//! A change of the Hosts attention list above the heading closes the marked menu, as it closes the rows' menus
//! ([`super::attention`]).

use std::collections::HashSet;
use std::rc::Rc;

use farhelm_helm_client::Collections;
use farhelm_proto::SessionMuteRequest;
use farhelm_proto::ui_channel::SessionRow;
use gpui::{
    AnyElement, App, AppContext as _, Context, FocusHandle, FontWeight, InteractiveElement,
    IntoElement, Modifiers, ParentElement, Pixels, Render, Role, ScrollHandle,
    StatefulInteractiveElement as _, Styled, WeakEntity, Window, div, prelude::FluentBuilder as _,
    px,
};

use super::bulk_environment::DrawnEnvAction;
use super::environment::{StopDisposition, Verb, stop_disposition};
use super::seen::{self, Toggle};
use super::selection::Listed;
use super::{HEADING_ICON_SIDE, SessionList, bulk, menu, mute, pins, retired, status};
use crate::assets::Icon;
use crate::components::{
    Button, HoverHelp, IconButton, MenuHeader, MenuItem, MenuStart, TOOLBAR_ACTION_GAP, Tier,
    menu_separator, submenu, toggle_arrow_keys,
};
use crate::environment_ui::{
    BULK_RESUME_HELP, BULK_STOP_AND_SUSPEND_HELP, BULK_SUSPEND_HELP, CHECKING,
};
use crate::focus::{self, Mark};
use crate::layers::{self, Anchor, LayerId, Popover};
use crate::local_state;
use crate::operations::Work;
use crate::prompt::ActionFrame;
use crate::session;
use crate::theme::{self, metrics};

/// What a click on a row's open button asks for, read from the modifiers held at its press (the old
/// `Gesture::from_modifiers`, which read them at the release).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Gesture {
    /// A plain click: open the session and clear every mark.
    Open,
    /// Shift: mark the range from the open session to this row.
    Range,
    /// Cmd or Ctrl: toggle this row's mark.
    Toggle,
}

impl Gesture {
    /// The gesture for a click with `modifiers`: Shift wins over Cmd and Ctrl, and Alt and Fn change nothing. A
    /// keyboard activation reports no modifiers, so it always opens.
    ///
    /// NOTE: Ctrl counts on every platform, as the old app's did, but on macOS GPUI's platform layer turns a Ctrl+left
    /// press into a right press and drops the Ctrl before any element sees it
    /// (`vendor/gpui_platform_macos/src/window.rs`), so a Ctrl-click never reaches a row there: Cmd-click is the Mac's
    /// toggle.
    pub(crate) fn from_modifiers(modifiers: &Modifiers) -> Gesture {
        if modifiers.shift {
            Gesture::Range
        } else if modifiers.platform || modifiers.control {
            Gesture::Toggle
        } else {
            Gesture::Open
        }
    }
}

/// The marks a window keeps for one UI session.
#[derive(Debug, Default)]
pub(super) struct Marks {
    /// The marked sessions' keys, shown or hidden.
    stored: HashSet<String>,
    /// Each gesture, Clear, opening a marked menu or bulk question, starting a bulk activity check and dispatching
    /// metadata count as choices. A finishing batch compares this with the value at acceptance before clearing marks.
    revision: u64,
}

impl Marks {
    /// Capture the selection before a sweep, including marks outside the current filter. The revision stays live.
    pub(super) fn snapshot(&self) -> HashSet<String> {
        self.stored.clone()
    }

    /// Restore a canceled sweep while respecting sessions the listing proved gone during it. Count a new choice so
    /// an earlier bulk action can never mistake the restored marks for the targets it started with.
    pub(super) fn restore(&mut self, mut keys: HashSet<String>, gone: impl Fn(&str) -> bool) {
        keys.retain(|key| !gone(key));
        self.stored = keys;
        self.revision += 1;
    }

    /// Apply `gesture` on the row `target` to the marks, with `displayed` the keys the list shows in their order and
    /// `anchor` the open session: a plain click clears every mark wherever it landed, and a range or a toggle on a row
    /// the list does not show changes nothing. Every call counts as a choice.
    pub(super) fn mark(
        &mut self,
        displayed: &[impl AsRef<str>],
        anchor: Option<&str>,
        target: &str,
        gesture: Gesture,
    ) {
        self.revision += 1;
        let position = |key: &str| displayed.iter().position(|shown| shown.as_ref() == key);
        match gesture {
            Gesture::Open => self.stored.clear(),
            Gesture::Toggle => {
                if position(target).is_some() && !self.stored.remove(target) {
                    self.stored.insert(target.to_owned());
                }
            }
            Gesture::Range => {
                let Some(at) = position(target) else {
                    return;
                };
                let from = anchor.and_then(position).unwrap_or(at);
                let (low, high) = (from.min(at), from.max(at));
                self.stored = displayed[low..=high]
                    .iter()
                    .map(|key| key.as_ref().to_owned())
                    .collect();
            }
        }
    }

    /// Whether no session is marked, shown or not.
    pub(super) fn is_empty(&self) -> bool {
        self.stored.is_empty()
    }

    /// Forget every mark (Clear, Escape in the list, a metadata action), as a choice.
    pub(super) fn clear(&mut self) {
        self.revision += 1;
        self.stored.clear();
    }

    /// Count a choice that changes no mark, including starting the activity read before a question.
    pub(super) fn touch(&mut self) {
        self.revision += 1;
    }

    /// Forget the marks `gone` names: sessions a listing proves gone, or a finished batch's own targets. Not a choice:
    /// work waiting on the revision is not disturbed.
    pub(super) fn prune(&mut self, gone: impl Fn(&str) -> bool) {
        self.stored.retain(|key| !gone(key));
    }

    /// Whether `key` is marked, shown or not.
    pub(super) fn contains(&self, key: &str) -> bool {
        self.stored.contains(key)
    }

    /// The current choice's number (see the field).
    pub(super) fn revision(&self) -> u64 {
        self.revision
    }
}

/// The marked keys among `displayed`, in its order: the marks that count, are drawn and are acted on.
pub(super) fn effective<'a>(displayed: &'a [impl AsRef<str>], marks: &Marks) -> Vec<&'a str> {
    displayed
        .iter()
        .map(AsRef::as_ref)
        .filter(|key| marks.contains(key))
        .collect()
}

/// One target as an action drew it: its key, and the row's own request the action sends it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Target {
    pub(super) key: String,
    pub(super) write: Write,
}

/// The ordinary row request a metadata action sends one target ([`MetadataAction::target`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Write {
    /// Pin to top (`true`) or Unpin.
    Pin(bool),
    /// The target is eligible for the duration the user chooses from the submenu.
    Mute,
    /// End an existing mute and mark its current work seen in the helm.
    Unmute,
    /// The destination is chosen in the shared group submenu.
    Group,
    /// Mark read or Mark unread, as the row's own menu would send it: Mark read carries the activity stamp the drawn
    /// row showed, so that output arriving after the draw stays unseen.
    Seen(Toggle),
}

/// A submenu supplies the value missing from its offered action. The
/// same dispatcher applies direct and submenu choices to marked rows.
#[derive(Clone, Copy)]
enum Choice {
    Direct,
    Mute(SessionMuteRequest),
    Group(super::groups::Destination),
}

/// Whether a bulk action may still act on the session `key`: it is among the ones shown (`displayed`) and still marked.
/// Every bulk action checks this for its drawn targets when it runs, since an unmark can be handled in the same moment
/// as the press after it, before the bar is drawn without that session (R-PTEYX, R-G7ACS).
///
/// The actions that end or start something pass what the list shows now ([`SessionList::shown_now`]). Pin, Mute, Mark
/// read and Move to group pass what the last frame showed: a push that has just hidden a session does not stop them, and
/// what they did is easy to undo.
pub(super) fn still_marked(key: &str, displayed: &[impl AsRef<str>], marks: &Marks) -> bool {
    marks.contains(key) && displayed.iter().any(|shown| shown.as_ref() == key)
}

/// Whether a bulk action skips the session `key` only because the list doesn't show it (`shown`): it is still marked
/// and may still exist. A session proven gone or unmarked is left out for a reason the user can see or gave.
pub(super) fn hidden(
    key: &str,
    shown: &[String],
    marks: &Marks,
    collections: &Collections,
) -> bool {
    marks.contains(key)
        && !shown.iter().any(|shown| shown == key)
        && !session::listing_proves_gone(collections, key)
}

/// The targets of `drawn` still shown (`displayed`) and still marked when the action runs ([`still_marked`]), with
/// their drawn values: a session marked or shown since the draw is never added.
pub(super) fn admitted(
    drawn: &[Target],
    displayed: &[impl AsRef<str>],
    marks: &Marks,
) -> Vec<Target> {
    drawn
        .iter()
        .filter(|target| still_marked(&target.key, displayed, marks))
        .cloned()
        .collect()
}

/// The marked menu's actions, in the menu's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MetadataAction {
    Pin,
    Unpin,
    Mute,
    Unmute,
    MoveGroup,
    Read,
    Unread,
}

impl MetadataAction {
    /// Every action, in the menu's order.
    pub(super) const ALL: [MetadataAction; 7] = [
        MetadataAction::Pin,
        MetadataAction::Unpin,
        MetadataAction::MoveGroup,
        MetadataAction::Mute,
        MetadataAction::Unmute,
        MetadataAction::Read,
        MetadataAction::Unread,
    ];

    /// The target `row` (under `key`) gives this action, or `None` when the action does not apply to it: Pin to a row
    /// not pinned, Unpin to a pinned one, Mute or Unmute by its current mute, and Mark read or Mark unread to a row
    /// whose own menu offers that toggle. A
    /// retired containerized session is no target of any of them, since it supports Delete only
    /// ([`super::retired`]); answering here keeps the bar's offers, its ⋯ and the targets in agreement, as the old
    /// `applies` did by refusing such a row first.
    pub(super) fn target(
        self,
        key: &str,
        row: &SessionRow,
        pending: Option<i64>,
    ) -> Option<Target> {
        if super::retired::is(row) {
            return None;
        }
        let write = match self {
            MetadataAction::Pin => (!row.pinned).then_some(Write::Pin(true)),
            MetadataAction::Unpin => row.pinned.then_some(Write::Pin(false)),
            MetadataAction::Mute => (!status::muted(row)).then_some(Write::Mute),
            MetadataAction::Unmute => status::muted(row).then_some(Write::Unmute),
            MetadataAction::MoveGroup => Some(Write::Group),
            MetadataAction::Read => seen::offered(row, pending)
                .filter(|toggle| matches!(toggle, Toggle::Read(_)))
                .map(Write::Seen),
            MetadataAction::Unread => seen::offered(row, pending)
                .filter(|toggle| matches!(toggle, Toggle::Unread))
                .map(Write::Seen),
        }?;
        Some(Target {
            key: key.to_owned(),
            write,
        })
    }

    /// The item's label, the old app's words.
    pub(super) fn label(self) -> &'static str {
        match self {
            MetadataAction::Pin => "Pin",
            MetadataAction::Unpin => "Unpin",
            MetadataAction::Mute => "Mute",
            MetadataAction::Unmute => "Unmute",
            MetadataAction::MoveGroup => "Move to group",
            MetadataAction::Read => "Mark read",
            MetadataAction::Unread => "Mark unread",
        }
    }

    /// The item's description doubles as its hover help. The open session may be outside the marked set.
    pub(super) fn description(self) -> &'static str {
        match self {
            MetadataAction::Pin => "Pin marked sessions",
            MetadataAction::Unpin => "Unpin marked sessions",
            MetadataAction::Mute => "Mute marked sessions",
            MetadataAction::Unmute => "Unmute marked sessions",
            MetadataAction::MoveGroup => "Move marked sessions into or out of a group",
            MetadataAction::Read => "Clear unread indicators on marked sessions",
            MetadataAction::Unread => "Show marked sessions as unread",
        }
    }

    /// The item's element id in the marked menu.
    fn item_id(self) -> &'static str {
        match self {
            MetadataAction::Pin => "session-marked-menu-pin",
            MetadataAction::Unpin => "session-marked-menu-unpin",
            MetadataAction::Mute => "session-marked-menu-mute",
            MetadataAction::Unmute => "session-marked-menu-unmute",
            MetadataAction::MoveGroup => "session-marked-menu-group",
            MetadataAction::Read => "session-marked-menu-read",
            MetadataAction::Unread => "session-marked-menu-unread",
        }
    }

    /// The item's glyph, the one the row menu's same action shows.
    pub(super) fn icon(self) -> Icon {
        match self {
            MetadataAction::Pin | MetadataAction::Unpin => Icon::Pin,
            MetadataAction::Mute | MetadataAction::Unmute => Icon::BellOff,
            MetadataAction::MoveGroup => Icon::Folder,
            MetadataAction::Read | MetadataAction::Unread => Icon::MarkSeen,
        }
    }
}

// ---- What a frame shows ----------------------------------------------------------------------------------------------

/// What one frame shows of the marks while they count ([`project`]).
#[derive(Clone, Debug)]
pub(super) struct Projection {
    /// The marked keys among the rows the list shows, in their order: what the frame counts and draws marked.
    pub(super) shown: Rc<[String]>,
    /// The metadata actions at least one of them offers, in the menu's order, each with its targets as this frame
    /// draws them: what the bar's ⋯ and the marked menu offer, and what a chosen item acts on.
    pub(super) offers: Vec<Offer>,
    /// Plain Stop has a place even when disabled on an unresolved host. Only retired and billed rows omit it.
    pub(super) stop: bool,
    /// Both surfaces draw the same host actions. Each still waits for its own presentation before acting.
    environment: Vec<Rc<DrawnEnvAction>>,
    /// Whether the bar offers Restart/Replace ([`super::bulk`]): some mark shown is not a retired session, and every
    /// such mark is a session whose program has ended or whose terminal is gone ([`bulk::startable`]), as after a host
    /// reboot. A live session among them hides it, so one press never mixes restarting what ended with replacing what
    /// runs; retired marks neither offer nor withhold it, as they neither offer nor withhold Stop.
    pub(super) start: bool,
}

/// One metadata action the marks shown offer, and its targets as drawn.
#[derive(Clone, Debug)]
pub(super) struct Offer {
    pub(super) action: MetadataAction,
    pub(super) targets: Vec<Target>,
}

/// What one frame shows of `marks` over `listed`, the rows the list shows in their order ([`Projection`]). The list
/// projects nothing while marks do not count (the Hosts panel shows, or its listing is not available: R-PTEYX, "a
/// failed listing exposes no targets"); the stored marks are kept either way. The pending mark matters here too,
/// since a bulk action can only target rows that offer the same toggle. Call [`Projection::project_hosts`] before
/// using Stop or the environment actions.
pub(super) fn project(
    listed: &[Listed],
    marks: &Marks,
    pending: impl Fn(&SessionRow) -> Option<i64>,
) -> Projection {
    let displayed: Vec<&str> = listed.iter().map(|session| session.key).collect();
    let shown = effective(&displayed, marks);
    let offers = MetadataAction::ALL
        .into_iter()
        .filter_map(|action| {
            let targets: Vec<Target> = listed
                .iter()
                .filter(|session| marks.contains(session.key))
                .filter_map(|session| action.target(session.key, session.row, pending(session.row)))
                .collect();
            (!targets.is_empty()).then_some(Offer { action, targets })
        })
        .collect();
    let nonretired = listed
        .iter()
        .any(|session| marks.contains(session.key) && !retired::is(session.row));
    let start = nonretired
        && listed
            .iter()
            .filter(|session| marks.contains(session.key) && !retired::is(session.row))
            .all(|session| bulk::startable(session.row));
    Projection {
        shown: shown.into_iter().map(str::to_owned).collect(),
        offers,
        stop: false,
        environment: Vec::new(),
        start,
    }
}

impl Projection {
    /// Complete the row projection with the host registry and pending operations before comparing menu offers.
    /// A billed host still omits plain Stop when suspended or deleting, even though Stop and suspend can't run.
    fn project_hosts(&mut self, cx: &App) {
        if self.shown.is_empty() {
            return;
        }
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let collections = store.read(cx).collections();
        self.stop = self
            .shown
            .iter()
            .filter_map(|key| collections.get::<SessionRow>(key))
            .any(|row| {
                !retired::is(row)
                    && !matches!(
                        stop_disposition(row.host, collections),
                        StopDisposition::StopAndSuspend(_)
                    )
            });
        // Ordinary sessions can form a large selection. Avoid building three sets of consent
        // text on each frame when none of those sessions owns an environment.
        if !self
            .shown
            .iter()
            .filter_map(|key| collections.get::<SessionRow>(key))
            .any(|row| super::environment::Environment::of(row, collections).is_some())
        {
            return;
        }
        self.environment = ENV_VERBS
            .into_iter()
            .map(|verb| {
                DrawnEnvAction::capture(verb, &self.shown, store.entity_id(), collections, cx)
            })
            .filter(DrawnEnvAction::offered)
            .map(Rc::new)
            .collect();
    }

    /// Changing targets alone keeps the menu open. Adding or losing an item changes its keyboard order.
    fn same_actions(&self, other: &Self) -> bool {
        self.stop == other.stop
            && self.start == other.start
            && self
                .environment
                .iter()
                .map(|a| a.verb)
                .eq(other.environment.iter().map(|a| a.verb))
    }

    /// The action the bar projected for this verb, shared with the overlay drawn after the list.
    fn env_action(&self, verb: Verb) -> Option<&Rc<DrawnEnvAction>> {
        self.environment.iter().find(|action| action.verb == verb)
    }
}

/// Both surfaces use this order, including the menu's choice of initial focus.
const ENV_VERBS: [Verb; 3] = [Verb::StopAndSuspend, Verb::Suspend, Verb::Resume];

/// Menu descriptions and bar tooltips disclose the same consequences.
enum Surface {
    Bar,
    HeldBar,
    Menu,
}

/// Keep focus and presentation tied to the verb. A pushed phase can replace Suspend with Resume between presses.
struct EnvControl {
    verb: Verb,
    focus: FocusHandle,
    frame: ActionFrame<Rc<DrawnEnvAction>, bool>,
}

impl EnvControl {
    /// The bar and each opening of the combined menu get independent controls.
    fn all(cx: &mut App) -> [Self; 3] {
        ENV_VERBS.map(|verb| Self {
            verb,
            focus: cx.focus_handle().tab_stop(true),
            frame: ActionFrame::default(),
        })
    }

    /// Both sites carry the same guards and warning. Close the menu before taking the press's focus snapshot so
    /// Cancel can return where the user was before opening the menu.
    fn draw(
        &mut self,
        projection: &Projection,
        surface: Surface,
        list: WeakEntity<SessionList>,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let action = projection.env_action(self.verb)?;
        let (bar_id, menu_id, icon, label, help) = match self.verb {
            Verb::StopAndSuspend => (
                "session-marked-stop-and-suspend",
                "session-marked-menu-stop-and-suspend",
                Icon::Stop,
                "Stop and suspend",
                BULK_STOP_AND_SUSPEND_HELP,
            ),
            Verb::Suspend => (
                "session-marked-suspend",
                "session-marked-menu-suspend",
                Icon::Pause,
                "Suspend",
                BULK_SUSPEND_HELP,
            ),
            Verb::Resume => (
                "session-marked-resume",
                "session-marked-menu-resume",
                Icon::Play,
                "Resume",
                BULK_RESUME_HELP,
            ),
        };
        let unavailable = action.unavailable();
        let help = action.help(help);
        let words = match unavailable {
            Some(why) => format!("{why} {help}"),
            None => help,
        };
        let disabled = unavailable.is_some();
        // The bar's button waits for its own check as busy, which keeps focus on it. A disabled one would drop focus
        // while the user waits, and what they typed next could reach the open session's terminal. Every other reason
        // disables it, and the menu's item closes with its menu, so it has no focus to keep.
        let checking = unavailable == Some(CHECKING);
        let drawn = (!matches!(surface, Surface::HeldBar))
            .then(|| self.frame.capture(action.clone(), disabled, window));
        let click = move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            if let Some(action) = drawn
                .as_ref()
                .and_then(|drawn| drawn.shown_before_press(cx))
            {
                let _ = list.update(cx, |list, cx| {
                    list.close_marked_menu(window, cx);
                    list.bulk_environment(action, window, cx);
                });
            }
        };
        let hover = if !disabled && self.verb == Verb::StopAndSuspend {
            super::stop::stop_warnings(words.clone())
        } else {
            HoverHelp::tooltip(words.clone())
        };
        Some(match surface {
            Surface::Bar | Surface::HeldBar => Button::new(bar_id, label, hover, Role::Button)
                .tier(Tier::Neutral)
                .discards(
                    !disabled && matches!(surface, Surface::Bar) && action.discards_answers(cx),
                )
                .toolbar()
                .busy(checking)
                .disabled(disabled && !checking)
                .focus(&self.focus)
                .on_click(click)
                .into_any_element(),
            Surface::Menu => {
                let item = MenuItem::new(menu_id, icon, label, hover, Role::MenuItem)
                    .description(words)
                    .disabled(disabled)
                    .focus(&self.focus)
                    .on_click(click);
                let item = if self.verb == Verb::StopAndSuspend {
                    item.danger()
                } else {
                    item
                };
                item.into_any_element()
            }
        })
    }
}

/// Wrapping in response to marking would move the rows and could undo the very selection that made the bar wrap.
/// Keep the last ordinary layout until release. The projection here only decides what to draw, never what to run.
pub(super) enum PreDragHeader {
    CountOnly {
        height: Pixels,
    },
    KeepBar {
        height: Pixels,
        count_width: Pixels,
        projection: Box<Projection>,
    },
}

/// What the list keeps for the marked bar across frames, for the window's life: the bar's focus handles, owned here so
/// the marked menu can name its toggle as where closing returns focus whichever frame drew it, the anchor the menu
/// opens beside, and what the last frame projected ([`project`]), which the row callback, the bar, the menu and a
/// chosen action read.
pub(super) struct Kept {
    /// Height of the title row or marked bar at its last prepaint outside a sweep.
    pub(super) heading_height: Pixels,
    /// Reserve this much space while sweeping so a longer count can paint past its box
    /// without wrapping the buttons onto another line.
    count_width: Pixels,
    /// Unlike the environment actions, Stop, Delete and Restart/Replace get their availability at draw time.
    /// Keep just their appearance while sweeping so a push can't disable a focused button and drop focus.
    stop_unavailable: Option<gpui::SharedString>,
    delete_unavailable: Option<gpui::SharedString>,
    start_unavailable: Option<&'static str>,
    start_busy: bool,
    /// "N marked"'s handle. Not a tab stop: Tab skips the count, as the old `tabindex="-1"` did, but the app moves
    /// focus there when the bulk question is confirmed.
    count_focus: FocusHandle,
    /// Stop's and Delete's tab stops. A question they ask returns focus where it was before it opened (R-0Q647): the
    /// pressed button when it held focus by then (a keyboard press, or a click that focused it under Linux's click
    /// rule), and otherwise wherever focus already was.
    stop_focus: FocusHandle,
    delete_focus: FocusHandle,
    /// Restart/Replace's tab stop, which the question it may ask returns focus to as Stop's and Delete's does.
    start_focus: FocusHandle,
    /// Each destructive control admits presses only after its own targets and availability have been presented.
    stop_frame: ActionFrame<bulk::DrawnAction, bool>,
    delete_frame: ActionFrame<bulk::DrawnAction, bool>,
    /// Restart/Replace's offer records whether a host change or the absence of eligible rows held it back.
    start_frame: ActionFrame<bulk::DrawnStart, bool>,
    environment: [EnvControl; 3],
    /// Clear and ⋯ act on the live marks. They share only the wait for the ordinary bar
    /// to appear again after a sweep, independent of any lifecycle action's availability.
    local_frame: ActionFrame<()>,
    /// The ⋯ toggle's handle, a tab stop.
    menu_focus: FocusHandle,
    /// Clear's handle, a tab stop.
    clear_focus: FocusHandle,
    /// Where the ⋯ was last drawn. It refers to the element weakly, so a toggle no longer drawn opens nothing.
    anchor: Option<Anchor>,
    /// What the last frame projected, or `None` when marks did not count in it: the Hosts panel showed, or the listing
    /// was not available. A failed read keeps its rows on screen (the list's module docs), but R-PTEYX has it expose
    /// no targets, so no gesture marks over it.
    projection: Option<Projection>,
    /// Whether the marked menu last opened was a right press's, which offers the lifecycle actions too: the list then
    /// closes it when those change ([`SessionList::marks_projected`]), and New group… chosen from it returns focus to
    /// its opener rather than the bar's ⋯ ([`SessionList::apply_metadata`]). Never reset on close, so it still names
    /// the menu an item was chosen from after that item has closed it.
    menu_lifecycle: bool,
    /// Once the list has asked for the menu to close, keep it empty until the next opening. Another draw
    /// before the deferred close would compare the new offers with themselves and find no change.
    menu_closing: bool,
}

impl Kept {
    /// Invalidate the buttons here, even if the release comes before another draw. A later press needs a frame
    /// showing the final selection, including when that selection happens to match the old one.
    pub(super) fn begin_sweep(&mut self) -> PreDragHeader {
        self.local_frame.clear();
        self.stop_frame.clear();
        self.delete_frame.clear();
        self.start_frame.clear();
        for control in &mut self.environment {
            control.frame.clear();
        }
        let height = self.heading_height;
        match &self.projection {
            Some(projection) if !projection.shown.is_empty() => PreDragHeader::KeepBar {
                height,
                count_width: self.count_width,
                projection: Box::new(projection.clone()),
            },
            _ => PreDragHeader::CountOnly { height },
        }
    }

    /// Read the current frame at the press. A handler drawn before a sweep can still hold
    /// an old, already presented snapshot when the sweep invalidates it.
    fn local_controls_shown(&self) -> bool {
        self.local_frame
            .current()
            .is_some_and(|frame| frame.shown().is_some())
    }

    /// The sidebar is showing an available listing, even if it has no marks right now.
    pub(super) fn can_mark(&self) -> bool {
        self.projection.is_some()
    }

    /// The bar's state before anything is marked.
    pub(super) fn new(cx: &mut App) -> Kept {
        Kept {
            heading_height: px(0.),
            count_width: px(0.),
            local_frame: ActionFrame::default(),
            stop_unavailable: None,
            delete_unavailable: None,
            start_unavailable: None,
            start_busy: false,
            count_focus: cx.focus_handle(),
            stop_focus: cx.focus_handle().tab_stop(true),
            delete_focus: cx.focus_handle().tab_stop(true),
            start_focus: cx.focus_handle().tab_stop(true),
            stop_frame: ActionFrame::default(),
            delete_frame: ActionFrame::default(),
            start_frame: ActionFrame::default(),
            environment: EnvControl::all(cx),
            menu_focus: cx.focus_handle().tab_stop(true),
            clear_focus: cx.focus_handle().tab_stop(true),
            anchor: None,
            projection: None,
            menu_lifecycle: false,
            menu_closing: false,
        }
    }

    /// Start focus on the first lifecycle item the last frame offered, in menu order.
    fn lifecycle_first<'a>(&self, items: &'a LifecycleItems) -> &'a FocusHandle {
        if self.offers_start() {
            &items.start
        } else if self.offers_stop() {
            &items.stop
        } else if let Some(projection) = &self.projection
            && let Some(first) = items
                .environment
                .iter()
                .find(|item| projection.env_action(item.verb).is_some())
        {
            &first.focus
        } else {
            &items.delete
        }
    }

    /// Whether the last frame offered plain Stop, including a disabled control with an explanation.
    fn offers_stop(&self) -> bool {
        self.projection
            .as_ref()
            .is_some_and(|projection| projection.stop)
    }

    /// Whether the last frame offered Restart/Replace ([`Projection::start`]).
    fn offers_start(&self) -> bool {
        self.projection
            .as_ref()
            .is_some_and(|projection| projection.start)
    }

    /// The marks the last frame showed, in the order shown.
    pub(super) fn shown(&self) -> Rc<[String]> {
        self.projection
            .as_ref()
            .map_or_else(|| Rc::from([]), |projection| projection.shown.clone())
    }

    /// The metadata actions the last frame offered, with their targets as drawn.
    fn offers(&self) -> &[Offer] {
        self.projection
            .as_ref()
            .map_or(&[], |projection| &projection.offers)
    }

    /// A quiet action transfers keyboard focus off its own bar button before the bar goes away.
    /// A menu press may already have returned focus to a terminal.
    pub(super) fn environment_focused(&self, verb: Verb, window: &Window) -> bool {
        self.environment
            .iter()
            .any(|control| control.verb == verb && control.focus.is_focused(window))
    }

    /// "N marked"'s focus handle, where a confirmed bulk question sends focus.
    pub(super) fn count_focus(&self) -> &FocusHandle {
        &self.count_focus
    }

    /// Restart/Replace's focus handle, which a press from the keyboard leaves focus on ([`super::bulk`]).
    pub(super) fn start_focus(&self) -> &FocusHandle {
        &self.start_focus
    }

    /// The ⋯ toggle's focus handle, for a test that starts from it.
    #[cfg(test)]
    pub(super) fn menu_focus(&self) -> &FocusHandle {
        &self.menu_focus
    }
}

// ---- The gestures, Clear and Escape ----------------------------------------------------------------------------------

impl SessionList {
    /// Take in what the frame just projected ([`project`]; `None` while marks do not count): keep it for the rows, the
    /// bar and the menu. When the actions change or too few marks remain for a context menu, drop the menu's
    /// items in this very frame (R-2805S). Only the close waits, since a layer is not closed while the window draws.
    /// Targets that only change their drawn values (a new activity stamp) leave the menu open.
    pub(super) fn marks_projected(
        &mut self,
        mut projection: Option<Projection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(projection) = &mut projection {
            projection.project_hosts(cx);
        }
        let actions =
            |offers: &[Offer]| offers.iter().map(|offer| offer.action).collect::<Vec<_>>();
        let changed = actions(self.marking.offers())
            != projection
                .as_ref()
                .map_or_else(Vec::new, |projection| actions(&projection.offers));
        // A menu opened by a right press also offers the lifecycle actions, which it drew from the same projection:
        // it closes when those change too, or when fewer than two marks are shown, the least it opens for.
        let lifecycle_changed = self.marking.menu_lifecycle
            && projection.as_ref().is_none_or(|frame| {
                frame.shown.len() < 2
                    || !self
                        .marking
                        .projection
                        .as_ref()
                        .is_some_and(|last| frame.same_actions(last))
            });
        if (changed || lifecycle_changed)
            && let Some(menu) = self.marked_menu_open(window, cx)
        {
            self.marking.menu_closing = true;
            window.defer(cx, move |window, cx| layers::close_auto(menu, window, cx));
        }
        // A button that disappears has to present its action again when it returns.
        for item in &mut self.marking.environment {
            if !projection
                .as_ref()
                .is_some_and(|frame| frame.env_action(item.verb).is_some())
            {
                item.frame.clear();
            }
        }
        if !projection.as_ref().is_some_and(|frame| frame.stop) {
            self.marking.stop_frame.clear();
        }
        if !projection.as_ref().is_some_and(|frame| frame.start) {
            self.marking.start_frame.clear();
        }
        if projection
            .as_ref()
            .is_none_or(|frame| frame.shown.is_empty())
        {
            self.marking.delete_frame.clear();
            self.marking.local_frame.clear();
        }
        self.marking.projection = projection;
    }

    /// A click with `gesture` on the open control of `key`'s row, after the caller opened the session for a plain
    /// click (the selection rules never refuse one): a plain click clears every mark; Shift and Cmd or Ctrl mark over
    /// the rows as the last frame drew them (`entries`, the order the user clicked on), anchored on the open session,
    /// and open nothing. A marking gesture does nothing while the last frame let no mark count (a listing that is not
    /// available). Visible to the crate for the screenshot goldens, which mark rows without a click.
    pub(crate) fn row_clicked(&mut self, key: &str, gesture: Gesture, cx: &mut Context<Self>) {
        if gesture != Gesture::Open && !self.marking.can_mark() {
            return;
        }
        let anchor = local_state::selected(cx);
        self.mark_rows(anchor.as_deref(), key, gesture, cx);
        cx.notify();
    }

    /// Use the same range operation for a click or sweep. The caller chooses the anchor; both use displayed sessions
    /// in list order, including entries above and below the viewport.
    pub(super) fn mark_rows(
        &mut self,
        anchor: Option<&str>,
        key: &str,
        gesture: Gesture,
        cx: &mut Context<Self>,
    ) {
        // A clone of the shared slice, so the marks can be borrowed mutably beside it.
        let entries = self.entries.clone();
        let displayed: Vec<&str> = entries
            .iter()
            .map(|(key, _)| key.as_str())
            .filter(|key| {
                super::groups::header_id(key).is_none() && *key != super::pin_drag::UNGROUP_STRIP
            })
            .collect();
        self.current
            .current(cx)
            .marks
            .mark(&displayed, anchor, key, gesture);
    }

    /// Cancel from an input event between renders, keeping the same vanished-session rule as the frame path.
    pub(super) fn restore_sweep(&mut self, before: HashSet<String>, cx: &mut Context<Self>) {
        let store = session::current_store(cx);
        let marks = &mut self.current.current(cx).marks;
        marks.restore(before, |key| {
            store.as_ref().is_some_and(|store| {
                session::listing_proves_gone(store.read(cx).collections(), key)
            })
        });
    }

    /// Forget every mark, shown or hidden (Escape in the list, Clear, a metadata action).
    pub(super) fn clear_marks(&mut self, cx: &mut Context<Self>) {
        let marks = &mut self.current.current(cx).marks;
        let had = !marks.is_empty();
        marks.clear();
        if had {
            cx.notify();
        }
    }

    /// Escape reached the list's column: clear the marks as Clear does, focus handback included, and let the key go on
    /// to the window's own Escape (R-14JB5: Escape clears marks "without preventing default handling"). Anything that
    /// owns Escape inside the column (an inline question) takes it before it gets here, and layers and the terminal are
    /// outside the column.
    pub(super) fn escape_in_list(&mut self, cx: &mut Context<Self>) {
        self.clear_marks(cx);
        cx.propagate();
    }
}

// ---- The marked bar --------------------------------------------------------------------------------------------------

/// "N marked"'s element id.
pub(super) const COUNT_ID: &str = "session-marked-count";

/// The ⋯ toggle's element id.
pub(super) const MENU_TOGGLE_ID: &str = "session-marked-menu-toggle";

/// Clear's element id.
pub(super) const CLEAR_ID: &str = "session-marked-clear";

/// The marked menu's element id.
pub(super) const MENU_ID: &str = "session-marked-menu";

/// The ⋯ toggle's and the menu's accessible name, the old `aria-label`.
const MENU_NAME: &str = "Marked session actions";

/// The marked menu's width: the row menu's (`.session-row-menu-panel`), which the old flyout shared.
const PANEL_WIDTH: f32 = 246.;

impl SessionList {
    /// The marked bar replaces the title while marks are effective. Normally each lifecycle button captures its
    /// targets and consent at draw time, so even a press before the next redraw uses the guards the user saw.
    /// During a sweep only the count follows the new projection. Buttons still drawn keep their focus handles,
    /// with no action to run until the user sees the bar for the final selection.
    pub(super) fn marked_bar(
        &mut self,
        held: Option<&PreDragHeader>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let Some(live) = self.marking.projection.as_ref() else {
            self.marking.anchor = None;
            return None;
        };
        let count = live.shown.len();
        if count == 0 && held.is_none() {
            self.marking.anchor = None;
            return None;
        }
        let palette = theme::palette(cx);
        let words = format!("{count} marked");
        let mut bar = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(TOOLBAR_ACTION_GAP)
            .min_w_0()
            .py(metrics::LIST_HEADING_PAD.0)
            .px(metrics::LIST_HEADING_PAD.1)
            .bg(theme::color(palette.bg_2));
        // `.marked-count`: 13 pixels, semibold, on one line, pushing the controls after it to the band's end.
        let mut count = focus::track(
            div().id(COUNT_ID).debug_selector(|| COUNT_ID.into()),
            &self.marking.count_focus,
            focus::OnPress::Keep,
        )
        .role(Role::Label)
        .aria_label(words.clone())
        .mr_auto()
        .whitespace_nowrap()
        .text_size(metrics::TEXT_MD)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::color(palette.fg_0))
        .child(words);
        let projection = match held {
            Some(PreDragHeader::CountOnly { height }) => {
                self.marking.anchor = None;
                return Some(
                    bar.h(*height)
                        .overflow_hidden()
                        .child(count)
                        .into_any_element(),
                );
            }
            Some(PreDragHeader::KeepBar {
                height,
                count_width,
                projection,
            }) => {
                // Reserve the original count's place in the flex line, leaving the text free to paint a wider number.
                count = count.w(*count_width).min_w_0().flex_none();
                bar = bar.h(*height).overflow_hidden();
                projection.as_ref()
            }
            None => {
                // The count is always the first child. Its auto margin belongs to the space before the buttons.
                let list = cx.weak_entity();
                bar = bar.on_children_prepainted(move |bounds, _, cx| {
                    if let Some(count) = bounds.first() {
                        let _ =
                            list.update(cx, |list, _| list.marking.count_width = count.size.width);
                    }
                });
                live
            }
        };
        let active = held.is_none();
        let offers_menu = !projection.offers.is_empty();
        // Stop and Delete can be unavailable even when offered. Keep the reason on the control.
        let offers_stop = projection.stop;
        let shown = &projection.shown;
        let store = session::current_store(cx)?;
        let collections = store.read(cx).collections();
        let lifecycle = [
            (
                bulk::Lifecycle::Stop,
                bulk::STOP_ID,
                bulk::STOP_HELP,
                Tier::Neutral,
                &self.marking.stop_focus,
                &mut self.marking.stop_frame,
                &mut self.marking.stop_unavailable,
            ),
            (
                bulk::Lifecycle::Delete,
                bulk::DELETE_ID,
                bulk::DELETE_HELP,
                Tier::Danger,
                &self.marking.delete_focus,
                &mut self.marking.delete_frame,
                &mut self.marking.delete_unavailable,
            ),
        ]
        .into_iter()
        .filter(|(action, ..)| offers_stop || *action != bulk::Lifecycle::Stop)
        .map(|(action, id, help, tier, focus, frame, unavailable)| {
            let mut discards = false;
            let drawn = active.then(|| {
                let drawn =
                    bulk::DrawnAction::capture(action, shown, store.entity_id(), collections, cx);
                *unavailable = drawn.unavailable().map(Into::into);
                discards = drawn.discards_work(cx);
                frame.capture(drawn, unavailable.is_some(), window)
            });
            let disabled = unavailable.is_some();
            let list = cx.weak_entity();
            let help = unavailable
                .clone()
                .map_or_else(|| lifecycle_help(action, help), HoverHelp::tooltip);
            Button::new(id, action.label(), help, Role::Button)
                .tier(tier)
                .discards(discards)
                .toolbar()
                .disabled(disabled)
                .focus(focus)
                .on_click(move |_, window, cx| {
                    if let Some(drawn) = drawn
                        .as_ref()
                        .and_then(|drawn| drawn.shown_before_press(cx))
                    {
                        let _ = list.update(cx, |list, cx| {
                            list.bulk_lifecycle(action, drawn, window, cx)
                        });
                    }
                })
        })
        .map(IntoElement::into_any_element)
        .collect::<Vec<_>>();
        // Restart/Replace sits beside Stop, before Delete (`SessionList::bulk_start`). While a
        // host change is in flight it is busy, still focusable, with the reason as its help, as the open session's
        // header's Restart and Replace wait for one; a press that beats that frame leaves each row the same reason.
        // While no marked session could start from here, it is drawn unavailable and says why, as Stop and Delete do
        // while every environment they would act on is being deleted.
        let start = projection.start.then(|| {
            let mut discards = false;
            let mut resumes_claude = false;
            let drawn = active.then(|| {
                let drawn = bulk::DrawnStart::capture(shown, store.entity_id(), collections, cx);
                resumes_claude = drawn.resumes_claude;
                let wait = menu::launch_wait(cx);
                self.marking.start_busy = wait.is_some();
                self.marking.start_unavailable = wait.or_else(|| drawn.unavailable());
                discards = self.marking.start_unavailable.is_none() && drawn.discards_work(cx);
                self.marking.start_frame.capture(
                    drawn,
                    self.marking.start_unavailable.is_some(),
                    window,
                )
            });
            let unavailable = self.marking.start_unavailable;
            let list = cx.weak_entity();
            Button::new(
                bulk::START_ID,
                bulk::START_LABEL,
                bulk::start_help(unavailable, resumes_claude),
                Role::Button,
            )
            .tier(Tier::Neutral)
            .discards(discards)
            .toolbar()
            .busy(self.marking.start_busy)
            .disabled(!self.marking.start_busy && unavailable.is_some())
            .focus(&self.marking.start_focus)
            .on_click(move |_, window, cx| {
                // A hidden mark can reappear during a held click and add a
                // billable Restart. Keep the same guard in the marked menu.
                if let Some(drawn) = drawn
                    .as_ref()
                    .and_then(|drawn| drawn.shown_before_press(cx))
                {
                    let _ = list.update(cx, |list, cx| list.bulk_start(drawn, window, cx));
                }
            })
            .into_any_element()
        });
        let mut environment = Vec::new();
        for control in &mut self.marking.environment {
            let surface = if active {
                Surface::Bar
            } else {
                Surface::HeldBar
            };
            if let Some(button) = control.draw(projection, surface, cx.weak_entity(), window, cx) {
                environment.push(button);
            }
        }
        // Restart/Replace stays beside Stop. Delete always comes last.
        let mut lifecycle = lifecycle.into_iter();
        let delete = lifecycle.next_back();
        let lifecycle: Vec<AnyElement> = lifecycle
            .chain(start)
            .chain(environment)
            .chain(delete)
            .collect();
        if active {
            self.marking.local_frame.capture((), (), window);
        }
        let toggle = offers_menu.then(|| {
            // Beside the toggle, as the row menu opens and as the old flyout stood out past the sidebar's edge, so the
            // menu covers the session pane rather than the rows it acts on.
            let anchor = Anchor::for_element("session-marked-menu-anchor", window, cx).beside();
            self.marking.anchor = Some(anchor.clone());
            // Only for its own menu: a right press's marked menu belongs to the row it opened from, whose ⋯ shows it.
            let open = self.marked_menu_open(window, cx).is_some() && !self.marking.menu_lifecycle;
            let (clicked, keyed) = (cx.weak_entity(), cx.weak_entity());
            let toggle = IconButton::new(
                MENU_TOGGLE_ID,
                Icon::More,
                MENU_NAME,
                HoverHelp::tooltip("Actions for marked sessions").below(),
                Role::Button,
            )
            .tier(Tier::Ghost)
            .square(px(HEADING_ICON_SIDE))
            .expanded(open)
            .focus(&self.marking.menu_focus)
            .when(active, |toggle| {
                toggle
                    // Down and Up open the closed menu on its first or last item, as the old toggle did.
                    .on_key_down(toggle_arrow_keys(move |start, window, cx| {
                        let _ = keyed.update(cx, |list, cx| {
                            if list.marking.local_controls_shown() {
                                list.open_marked_menu(start, window, cx);
                            }
                        });
                    }))
            })
            // Both this toggle and Clear need a click listener even while inert. Otherwise
            // GPUI skips mouse-up cleanup and a lost press can fire after the sweep.
            .on_click(move |_, window, cx| {
                let _ = clicked.update(cx, |list, cx| {
                    if list.marking.local_controls_shown() {
                        list.toggle_marked_menu(window, cx);
                    }
                });
            });
            div().relative().child(toggle).child(anchor.track())
        });
        if toggle.is_none() {
            self.marking.anchor = None;
        }
        let cleared = cx.weak_entity();
        let clear = IconButton::new(
            CLEAR_ID,
            Icon::Close,
            "Clear marked sessions",
            HoverHelp::tooltip("Clear marked sessions (Escape in the list)").below(),
            Role::Button,
        )
        .tier(Tier::Ghost)
        .square(px(HEADING_ICON_SIDE))
        .focus(&self.marking.clear_focus)
        .on_click(move |_, _, cx| {
            let _ = cleared.update(cx, |list, cx| {
                if list.marking.local_controls_shown() {
                    list.clear_marks(cx);
                }
            });
        });
        Some(
            bar.id("session-marked-bar")
                .debug_selector(|| "session-marked-bar".into())
                .child(count)
                .children(lifecycle)
                .children(toggle)
                .child(clear)
                .into_any_element(),
        )
    }
}

// ---- The marked menu -------------------------------------------------------------------------------------------------

impl SessionList {
    /// Both an update and a command may need to close the marked menu. Only the update guards the handoff
    /// (R-7W585), so give each caller the open layer and let it choose the close.
    pub(super) fn marked_menu_open(&mut self, window: &Window, cx: &App) -> Option<LayerId> {
        self.current
            .current(cx)
            .marked_menu
            .filter(|menu| layers::is_open(*menu, window, cx))
    }

    /// Close the marked menu if it is open, which returns focus where it was as the menu opened (R-DK175): the bar's ⋯
    /// toggle when that held focus (a keyboard opening, or a click under Linux's rule), and otherwise what did, as
    /// after a right press or a macOS click. A right press or a chosen lifecycle item closes it before what comes
    /// next. The Hosts attention list uses [`layers::close_auto`] when it moves the bar.
    pub(super) fn close_marked_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = self.marked_menu_open(window, cx) {
            layers::close(menu, window, cx);
        }
    }

    /// The ⋯ toggle was activated: open the marked menu on its first item, or close it if it is open.
    fn toggle_marked_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(menu) = self.marked_menu_open(window, cx) {
            layers::close(menu, window, cx);
            return;
        }
        self.open_marked_menu(MenuStart::First, window, cx);
    }

    /// Open the marked menu beside the ⋯ toggle with focus on the item `start` names, unless it is open already, the
    /// toggle is not drawn or no action applies. Opening counts as a marking choice ([`Marks::touch`]), as the old one
    /// did.
    fn open_marked_menu(&mut self, start: MenuStart, window: &mut Window, cx: &mut Context<Self>) {
        let Some(anchor) = self.marking.anchor.clone() else {
            return;
        };
        // Named as the menu's opening toggle: closing returns focus to it only if it held focus as the menu opened
        // (R-DK175), and otherwise to what did, as after a macOS click.
        let returns_to = focus::ReturnTo::Control(self.marking.menu_focus.clone());
        self.open_marked_menu_on(anchor, returns_to, start, false, window, cx);
    }

    /// The marked menu for a right press or Shift+F10 on `key`, a marked session's row (R-3VDST), at `at` (`None` for
    /// Shift+F10, beside the row's ⋯ button), with the bar's lifecycle actions above the metadata ones
    /// ([`MarkedMenu`]).
    ///
    /// It is anchored to the row's ⋯ button, so it closes with that row, and it is recorded as that row's open menu,
    /// so the button shows it open, a click on the button closes it rather than stacking the row's own menu on it, and
    /// the next right press closes it as it closes any row menu. Closing it returns focus where it was before the press
    /// or the key (R-WRNKE: a right press moves no focus, so that is usually the terminal). So do the
    /// dialogs its items open, the bulk Stop or Delete question and Move to group's New group…, however they close
    /// without going ahead: the menu closes before they open, which puts focus back there, and they return to it, as
    /// the same dialogs opened from the bar return to where focus was before the bar's press ([`super::bulk`]). Nothing
    /// opens for a row the last frame did not draw.
    pub(super) fn open_marked_context_menu(
        &mut self,
        key: &str,
        at: Option<gpui::Point<gpui::Pixels>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(anchor) = self.current.current(cx).rows.borrow().anchor(key) else {
            return;
        };
        let anchor = match at {
            Some(at) => anchor.at_point(at),
            None => anchor,
        };
        let opened = self.open_marked_menu_on(
            anchor,
            focus::ReturnTo::Opener,
            MenuStart::First,
            true,
            window,
            cx,
        );
        if let Some(layer) = opened {
            self.current
                .current(cx)
                .rows
                .borrow_mut()
                .opened(key, layer, menu::Opened::Menu);
        }
    }

    /// Open the marked menu on `anchor`, returning focus as `returns_to` says when it closes, with focus on the item
    /// `start` names, offering the lifecycle actions too when `lifecycle` says so, unless it is open already or it would
    /// hold no item. Returns the menu's layer when it opened.
    fn open_marked_menu_on(
        &mut self,
        anchor: Anchor,
        returns_to: focus::ReturnTo,
        start: MenuStart,
        lifecycle: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<LayerId> {
        if self.marked_menu_open(window, cx).is_some() {
            return None;
        }
        let lifecycle_items = lifecycle.then(|| LifecycleItems {
            environment: EnvControl::all(cx),
            start: cx.focus_handle().tab_stop(true),
            stop: cx.focus_handle().tab_stop(true),
            delete: cx.focus_handle().tab_stop(true),
            start_frame: ActionFrame::default(),
            stop_frame: ActionFrame::default(),
            delete_frame: ActionFrame::default(),
        });
        let offers = self.marking.offers();
        let items: Vec<_> = offers
            .iter()
            .map(|offer| (offer.action, cx.focus_handle().tab_stop(true)))
            .collect();
        // The lifecycle items come first; Delete is offered for every mark, so a lifecycle menu always has one.
        let first = lifecycle_items
            .as_ref()
            .map(|lifecycle| self.marking.lifecycle_first(lifecycle))
            .or_else(|| items.first().map(|(_, focus)| focus));
        let last = items
            .last()
            .map(|(_, focus)| focus)
            .or(lifecycle_items.as_ref().map(|lifecycle| &lifecycle.delete));
        let start = (match start {
            MenuStart::First => first,
            MenuStart::Last => last,
        })?
        .clone();
        let mark = Mark::take(cx);
        let list = cx.weak_entity();
        let view = cx.new(|_| MarkedMenu {
            list,
            items,
            lifecycle: lifecycle_items,
            scroll: ScrollHandle::new(),
        });
        let opened = layers::open_popover(
            Popover::menu(view, cx.focus_handle(), anchor, start.clone())
                .guards_auto_close()
                .returns_to(returns_to),
            &mark,
            window,
            cx,
        );
        self.marking.menu_lifecycle = lifecycle && opened.is_some();
        let current = self.current.current(cx);
        if opened.is_some() {
            self.marking.menu_closing = false;
            current.marks.touch();
        }
        current.marked_menu = opened;
        if opened.is_some() {
            // The first place the layer focuses can be clipped until its
            // scroll region draws, particularly the last item on Up.
            focus::focus_in_layer(&start, &mark, window, cx);
        }
        cx.notify();
        opened
    }

    /// A marked menu action was chosen, whose targets the menu drew as `drawn`: close the menu, send each admitted
    /// target's own request ([`admitted`]: still shown and still marked, with the values drawn), give a row whose
    /// commands are refused now its not-started line instead, and clear the marks. Replies are not waited for: a
    /// refusal shows on its row as the row menu's would. The duration choice supplies one absolute mute deadline for
    /// the whole batch.
    ///
    /// Focus stays where closing the menu returned it, where it was before the menu opened (R-DK175): usually the
    /// terminal for a right press's menu or a macOS click on the bar's ⋯, which moved no focus. Only when that is the
    /// bar's ⋯ itself (a keyboard opening, or a click under Linux's rule, which focused it) does focus move on, to the
    /// order's title, since the toggle goes with the bar once the marks are cleared. Another bar control that focus
    /// returned to (Clear, say, after tabbing to it and then right-pressing a marked row) goes with the bar too and is
    /// left to the focus coordinator's recovery, which sends focus home, as it does when Clear removes the bar.
    fn apply_metadata(
        &mut self,
        drawn: &[Target],
        choice: Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use super::groups::{self, Destination};
        self.close_marked_menu(window, cx);
        // Read right after the close, which restores focus synchronously: whether focus landed on the toggle that
        // is about to vanish with the bar.
        let on_toggle = self.marking.menu_focus.is_focused(window);
        let mark = Mark::take(cx);
        let shown = self.marking.shown();
        let mut targets = admitted(drawn, &shown, &self.current.current(cx).marks);
        if let Choice::Group(destination) = choice {
            let keys = targets.iter().filter_map(|target| {
                matches!(target.write, Write::Group).then_some(target.key.as_str())
            });
            let naming = groups::move_marked(
                keys,
                destination,
                groups::MoveOrigin::Menu(cx.weak_entity()),
                cx,
            );
            if matches!(destination, Destination::New) {
                // Backing out returns focus where the menu that offered New group… sent it, which is where it was
                // before that menu opened, so the editor returns to its opener. From the bar's menu it also names the
                // bar's ⋯, which is that opener when the ⋯ held focus as the menu opened: a save clears the marks and
                // the ⋯ goes with the bar, and a named control the frame no longer draws falls straight to recovery,
                // where an opener that went is only noticed a frame later.
                let returns_to = if self.marking.menu_lifecycle {
                    focus::ReturnTo::Opener
                } else {
                    focus::ReturnTo::Control(self.marking.menu_focus.clone())
                };
                if !naming.is_empty()
                    && let Some(layer) = super::rename::group(
                        None,
                        naming,
                        Some(super::rename::GroupMenu {
                            list: cx.weak_entity(),
                            clear_marks: true,
                        }),
                        returns_to,
                        &mark,
                        window,
                        cx,
                    )
                {
                    self.current.current(cx).rows.borrow_mut().opened(
                        "marked/group",
                        layer,
                        menu::Opened::Question,
                    );
                }
                return;
            }
            self.clear_marks(cx);
            if on_toggle {
                focus::focus_control(&self.order_focus, &mark, window, cx);
            }
            return;
        }
        // A child menu can stay open while the helm changes individual
        // mutes. Drop rows that no longer qualify without gaining rows.
        targets.retain(|target| {
            let action = match target.write {
                Write::Mute => MetadataAction::Mute,
                Write::Unmute => MetadataAction::Unmute,
                Write::Group => return false,
                Write::Pin(_) | Write::Seen(_) => return true,
            };
            self.marking.offers().iter().any(|offer| {
                offer.action == action && offer.targets.iter().any(|row| row.key == target.key)
            })
        });
        for target in targets {
            // The row menu draws these items unavailable then (`menu::refused`); the bulk action says so on the row.
            if menu::refused(&target.key, cx) {
                let (work, label) = match target.write {
                    Write::Pin(_) => (Work::Pin, "Pin"),
                    Write::Mute => (Work::Mute, "Mute"),
                    Write::Unmute => (Work::Mute, "Unmute"),
                    Write::Group => continue,
                    Write::Seen(toggle) => (toggle.work(), toggle.label()),
                };
                bulk::not_started(&target.key, work, label, cx);
                continue;
            }
            match target.write {
                Write::Pin(pinned) => pins::send_pin(&target.key, pinned, cx),
                Write::Mute => {
                    if let Choice::Mute(request) = choice {
                        mute::send(&target.key, request, cx);
                    }
                }
                Write::Unmute => mute::send(&target.key, SessionMuteRequest::Unmute, cx),
                Write::Group => continue,
                Write::Seen(toggle) => seen::send(&target.key, toggle, cx),
            }
        }
        self.clear_marks(cx);
        if on_toggle {
            focus::focus_control(&self.order_focus, &mark, window, cx);
        }
    }
}

/// The open marked menu: the shared header ("N marked", "Session actions"), then the actions that apply to a marked
/// row shown, each with its description. Drawn from the list's projection of the same frame: the list draws before
/// the overlay the menu sits in on every frame (the row menu reads the list's Move neighbors the same way), and no view
/// in the window is cached, so a listing that changes under the open menu redraws both. When
/// [`SessionList::marks_projected`] calls for a close, draw no items. At the bottom of the window a shorter menu
/// moves down, and its Delete could otherwise take the click meant for Pin (R-2805S).
///
/// Opened by a right press or Shift+F10 on a marked row ([`SessionList::open_marked_context_menu`]; R-3VDST), it also
/// offers the marked bar's lifecycle actions, above the metadata ones and a separator, in the order Restart/Replace,
/// Stop, environment actions, Delete. Each item captures its targets and
/// availability when drawn ([`ActionFrame`]), so a press acts on what the menu showed. It closes the menu before
/// the batch or its question starts.
pub(super) struct MarkedMenu {
    list: WeakEntity<SessionList>,
    /// Focus follows the offered item for this opening. The list closes the
    /// menu when the choices change, and new openings can have any item count.
    items: Vec<(MetadataAction, FocusHandle)>,
    /// The lifecycle items' state, for a menu a right press opened; `None` for the bar's ⋯.
    lifecycle: Option<LifecycleItems>,
    /// The metadata actions stay reachable if the window is short.
    scroll: ScrollHandle,
}

/// The focus handles and drawn captures of a right press's marked menu's lifecycle items ([`MarkedMenu`]): the menu's
/// own, apart from the bar's, since both can be drawn in the same frame and each press must act on what its own control
/// showed.
pub(super) struct LifecycleItems {
    environment: [EnvControl; 3],
    start: FocusHandle,
    stop: FocusHandle,
    delete: FocusHandle,
    start_frame: ActionFrame<bulk::DrawnStart, bool>,
    stop_frame: ActionFrame<bulk::DrawnAction, bool>,
    delete_frame: ActionFrame<bulk::DrawnAction, bool>,
}

/// A right press's marked menu's Restart/Replace item.
pub(super) const MENU_START_ID: &str = "session-marked-menu-start";
/// A right press's marked menu's Stop item.
pub(super) const MENU_STOP_ID: &str = "session-marked-menu-stop";
/// A right press's marked menu's Delete item.
pub(super) const MENU_DELETE_ID: &str = "session-marked-menu-delete";

impl MarkedMenu {
    /// The lifecycle items this frame offers, in menu order. The bar's ⋯ menu omits them
    /// because the bar already has its own lifecycle buttons.
    fn lifecycle_items(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let (Some(items), Some(list)) = (self.lifecycle.as_mut(), self.list.upgrade()) else {
            return Vec::new();
        };
        let Some(store) = session::current_store(cx) else {
            return Vec::new();
        };
        let (shown, offers_stop, offers_start) = {
            let kept = &list.read(cx).marking;
            (kept.shown(), kept.offers_stop(), kept.offers_start())
        };
        let store_id = store.entity_id();
        let mut drawn = Vec::new();
        if offers_start {
            let start =
                bulk::DrawnStart::capture(&shown, store_id, store.read(cx).collections(), cx);
            let wait = menu::launch_wait(cx);
            let unavailable = wait.or_else(|| start.unavailable());
            let help = bulk::start_help(unavailable, start.resumes_claude);
            let discards = unavailable.is_none() && start.discards_work(cx);
            let start = items
                .start_frame
                .capture(start, unavailable.is_some(), window);
            let words = unavailable.unwrap_or(bulk::START_HELP);
            let list = self.list.clone();
            let item = MenuItem::new(
                MENU_START_ID,
                Icon::Restart,
                bulk::START_LABEL,
                help,
                Role::MenuItem,
            )
            .description(words)
            .discards(discards)
            .disabled(unavailable.is_some())
            .focus(&items.start)
            .on_click(move |_, window, cx| {
                if let Some(start) = start.shown_before_press(cx) {
                    let _ = list.update(cx, |list, cx| {
                        list.close_marked_menu(window, cx);
                        list.bulk_start(start, window, cx);
                    });
                }
            });
            drawn.push(item.into_any_element());
        }
        let actions = [
            (
                bulk::Lifecycle::Stop,
                MENU_STOP_ID,
                Icon::Stop,
                bulk::STOP_HELP,
            ),
            (
                bulk::Lifecycle::Delete,
                MENU_DELETE_ID,
                Icon::Trash,
                bulk::DELETE_HELP,
            ),
        ];
        for (action, id, icon, help) in actions {
            if action == bulk::Lifecycle::Stop && !offers_stop {
                continue;
            }
            let (focus, frame) = match action {
                bulk::Lifecycle::Stop => (&items.stop, &mut items.stop_frame),
                bulk::Lifecycle::Delete => (&items.delete, &mut items.delete_frame),
            };
            let captured = bulk::DrawnAction::capture(
                action,
                &shown,
                store_id,
                store.read(cx).collections(),
                cx,
            );
            let unavailable = captured.unavailable();
            let disabled = unavailable.is_some();
            let captured = frame.capture(captured, disabled, window);
            let words = unavailable.map_or_else(|| gpui::SharedString::from(help), Into::into);
            let list = self.list.clone();
            let item = MenuItem::new(
                id,
                icon,
                action.label(),
                if disabled {
                    HoverHelp::tooltip(words.clone())
                } else {
                    lifecycle_help(action, words.clone())
                },
                Role::MenuItem,
            )
            .description(words)
            .danger()
            .disabled(disabled)
            .focus(focus)
            .on_click(move |_, window, cx| {
                if let Some(captured) = captured.shown_before_press(cx) {
                    let _ = list.update(cx, |list, cx| {
                        // Closing the menu first puts focus back where it was before the menu opened, which the
                        // question then returns to when dismissed.
                        list.close_marked_menu(window, cx);
                        list.bulk_lifecycle(action, captured, window, cx);
                    });
                }
            });
            drawn.push(item.into_any_element());
        }
        // As on the bar, Delete is always present and follows the host actions.
        let delete = drawn.pop();
        if let Some(projection) = &list.read(cx).marking.projection {
            for control in &mut items.environment {
                if let Some(item) =
                    control.draw(projection, Surface::Menu, self.list.clone(), window, cx)
                {
                    drawn.push(item);
                }
            }
        }
        drawn.extend(delete);
        drawn
    }
}

impl Render for MarkedMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = layers::panel(cx)
            .id(MENU_ID)
            .debug_selector(|| MENU_ID.into())
            .w(px(PANEL_WIDTH))
            .max_h(crate::notices_bell::window_cap(window))
            .overflow_y_scroll();
        let Some(list) = self.list.upgrade() else {
            return focus::scroll_region(panel, &self.scroll);
        };
        let (count, offers) = {
            let kept = &list.read(cx).marking;
            if kept.menu_closing {
                return focus::scroll_region(panel, &self.scroll);
            }
            (kept.shown().len(), kept.offers().to_vec())
        };
        let lifecycle = self.lifecycle_items(window, cx);
        let items: Vec<_> = offers
            .into_iter()
            .filter_map(|Offer { action, targets }| {
                let (_, focus) = self.items.iter().find(|(item, _)| *item == action)?;
                let list = self.list.clone();
                let id = action.item_id();
                if action == MetadataAction::MoveGroup {
                    let keys = targets.iter().map(|target| target.key.clone()).collect();
                    // This menu compares its offers rather than its drawn items (`marks_projected`).
                    let entry = super::groups::move_menu(
                        id,
                        focus,
                        super::groups::MoveTargets::Marked(keys),
                        None,
                        move |destination, window, cx| {
                            let _ = list.update(cx, |list, cx| {
                                list.apply_metadata(
                                    &targets,
                                    Choice::Group(destination),
                                    window,
                                    cx,
                                )
                            });
                        },
                        window,
                        cx,
                    );
                    return Some(entry.element);
                }
                let item = MenuItem::new(
                    id,
                    action.icon(),
                    action.label(),
                    HoverHelp::tooltip(action.description()),
                    Role::MenuItem,
                )
                .description(action.description())
                .focus(focus);
                let apply = move |choice, window: &mut Window, cx: &mut App| {
                    let _ = list.update(cx, |list, cx| {
                        list.apply_metadata(&targets, choice, window, cx);
                    });
                };
                Some(if action == MetadataAction::Mute {
                    submenu(
                        id.into(),
                        item,
                        focus,
                        move |cx| {
                            let apply = apply.clone();
                            mute::durations(
                                id,
                                move |request, window, cx| apply(Choice::Mute(request), window, cx),
                                cx,
                            )
                        },
                        window,
                        cx,
                    )
                } else {
                    item.on_click(move |_, window, cx| apply(Choice::Direct, window, cx))
                        .into_any_element()
                })
            })
            .collect();
        let separator = (!lifecycle.is_empty() && !items.is_empty()).then(|| menu_separator(cx));
        let panel = panel
            .child(MenuHeader::app(
                format!("{count} marked"),
                "Session actions",
            ))
            .child(
                div()
                    .id("session-marked-menu-items")
                    .role(Role::Menu)
                    .aria_label(MENU_NAME)
                    .flex()
                    .flex_col()
                    .children(lifecycle)
                    .children(separator)
                    .children(items),
            );
        focus::scroll_region(panel, &self.scroll)
    }
}

/// The hover help of the marked sessions' Stop or Delete, on the bar and in the menu. A batch without terminal tabs
/// stops without a question, so the help is where its Stop warns about a shared tmux server (R-XEDC6).
fn lifecycle_help(action: bulk::Lifecycle, words: impl Into<gpui::SharedString>) -> HoverHelp {
    match action {
        bulk::Lifecycle::Stop => super::stop::stop_warnings(words),
        bulk::Lifecycle::Delete => super::stop::cleanup_help(words),
    }
}
