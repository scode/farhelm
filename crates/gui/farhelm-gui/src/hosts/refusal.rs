//! The host refusal dialog: the helm's reason for refusing an action on a host, in a dialog keyed to that host, with
//! Close, Copy, and Remove when the helm says removing the host is the remedy.
//!
//! Ported from the old app's `HostRefusalDialog` (`hosts.rs`, reference commit `24bc0580`): "<action> · <name>" with
//! the host's mark, "Couldn't complete this action" in red under it, then the host's full destination in the monospace
//! face and the reason, both at the old dialog's 16 pixels, and Close, where focus starts and which Enter on the
//! dialog presses. When the helm marked the refusal "remove instead" ([`HelmMarker::RemoveHostInstead`]), Remove
//! follows Copy: it closes the dialog and starts Remove host's flow ([`super::remove`]), its confirmation or, with
//! "Remove hosts without asking" on, the removal itself. The helm sets that marker only on an uninstall plan's
//! refusals, so an Update's refusal offers Close and Copy.
//!
//! An Update's refused plan ([`super::update`]), an uninstall's refused plan or confirmation ([`super::uninstall`],
//! "Uninstall Farhelm"), a refused Retry ([`super::remedies`]), a refused Suspend or Resume
//! ([`super::lifecycle`]) and, with "Remove hosts without asking" on, a refused Remove ([`super::remove`]) open it, all
//! but the uninstall's through [`show_and_forget`]. The old app also opened it for a refused setup, which here reopens
//! Add host or shows in Hosts ([`super::setup`]).
//!
//! It opens only for a user who is still waiting for the result. Otherwise the refusal stays under the host's row, and
//! while Hosts is closed the command's module posts the window notice that leads there ([`super::status::announce`]).
//! An Update's raises the host's warning mark instead.
//!
//! Close in the footer and the header's × dismiss the refusal. Remove takes its confirmation choice from the
//! presented footer, and waits for a session launch in flight as the host menu's does (R-X9EF2), while Close stays
//! available. The refusal keeps the host snapshot from when it opened, so it stays readable if the registry stops
//! listing the host meanwhile. One kind closes with its host: a Remove refused for the host's containers, over which
//! **Forget this host** can open ([`super::forget`]). Forgetting the host there settles what it says.

use farhelm_proto::host_appearance::{HostColor, HostIcon};
use farhelm_proto::ui_channel::{DuplicateIdentityRefusal, HelmMarker, HostView};
use gpui::{
    AnyWindowHandle, App, AppContext as _, ClickEvent, Context, ElementId, FocusHandle, FontWeight,
    IntoElement, ParentElement as _, Render, Styled as _, WeakEntity, Window, div,
    prelude::FluentBuilder as _, px,
};

use super::identity::{display_name, host_mark};
use super::remove::REMOVE_HELP;
use crate::assets;
use crate::components::{Button, DialogFrame, HoverHelp, Role, Tier};
use crate::focus::{Mark, ReturnTo};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, Dialog, LayerId, Subject};
use crate::operations::OpKey;
use crate::prompt::ActionFrame;
use crate::session_list::menu::{LAUNCH_PENDING, waiting_for_launch};
use crate::theme::{self, metrics};

/// The host's mark in the header's tile, as the other host dialogs draw it.
const TILE_MARK: f32 = 24.;

/// The body's text size: the old dialog's body inherited the page's 16 pixels, larger than the dialog frame's 12.
const BODY_TEXT: f32 = 16.;

/// The reason's line height: the old `normal` at 16 pixels, 20 pixels from line to line in the reference screens.
const REASON_LINE: f32 = 20.;

/// The destination line's margin above and below: the old `<p>`'s browser default of `1em`.
const DESTINATION_MARGIN: f32 = 16.;

/// `.host-settings-body`'s `gap: 20px` between the destination and the reason.
const BODY_GAP: f32 = 20.;

/// The help of both Close controls, the old dialog's.
const CLOSE_HELP: &str = "Close this dialog";

/// What the dialog shows, frozen when it opens.
#[derive(Clone)]
pub(crate) struct Refusal {
    /// The refused action, as the title names it ("Update host").
    action: &'static str,
    /// The registry entry whose identity the dialog shows and whose removal it offers.
    host: HostView,
    /// The host's name as its row shows it.
    name: HostText,
    /// The host's full destination (its name for a host without one), which the body shows whole however the title is
    /// cut (R-E05H7: a shortened heading keeps the full destination in the body).
    destination: HostText,
    icon: HostIcon,
    color: HostColor,
    /// The helm's words for refusals without a structured reason.
    reason: HostText,
    /// Keep the holder the helm confirmed even if the registry changes while the dialog is open.
    duplicate_identity: Option<DuplicateIdentityRefusal>,
    /// Whether the helm marked the refusal "remove instead", which draws Remove.
    remove_instead: bool,
    /// Whether the helm marked the refusal as one that forgetting the host can settle (the module docs).
    forgettable: bool,
}

impl Refusal {
    /// The helm's `refusal` of `action` on `view`: its words, and whether it carries the "remove instead" marker.
    pub(crate) fn of(
        action: &'static str,
        view: &HostView,
        refusal: &crate::operations::Refusal,
    ) -> Refusal {
        Refusal {
            action,
            host: view.clone(),
            name: display_name(view),
            destination: HostText::from_host(view.destination.as_deref().unwrap_or(&view.name)),
            icon: view.icon,
            color: view.color,
            reason: refusal.words.clone(),
            duplicate_identity: refusal.duplicate_identity.clone(),
            remove_instead: refusal.has(HelmMarker::RemoveHostInstead),
            forgettable: refusal.has(HelmMarker::CheckForgetHost),
        }
    }
}

/// Open `refusal` over everything else in `window`, unless the user has moved on since `mark`, the press that asked for
/// the refused action. Closing it returns focus to what held it when it opened. Returns the dialog's layer.
pub(crate) fn open(
    refusal: Refusal,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let subject = if refusal.forgettable {
        crate::session::current_store(cx).map(|store| {
            let key = HostView::key(refusal.host.id);
            Subject::when(store, move |store, _| super::settings::gone(store, &key))
        })
    } else {
        None
    };
    let dialog = cx.new(|cx| RefusalDialog {
        refusal,
        close: cx.focus_handle().tab_stop(true),
        layer: None,
        remove_frame: ActionFrame::default(),
    });
    // Close is the dialog's main action, which Enter presses while the dialog itself holds focus (R-JM7S7: Enter on
    // a focused dialog container presses its enabled main action), as the old dialog's Enter closed it. A click
    // on its empty space keeps focus on Close, so in practice that is Close's own Enter.
    let weak = dialog.downgrade();
    let main_action: layers::MainAction = std::rc::Rc::new(move |window, cx| {
        let layer = weak.upgrade().and_then(|dialog| dialog.read(cx).layer);
        if let Some(layer) = layer {
            layers::dismiss(layer, window, cx);
        }
    });
    let container = cx.focus_handle();
    let layer = layers::open_dialog(
        Dialog {
            view: dialog.clone().into(),
            container,
            // Close, as the old dialog's focus started there.
            start: dialog.read(cx).close.clone(),
            subject,
            main_action: Some(main_action),
            // R-K8WN2: the dialogs that share the host and Settings installer keep focus on the
            // control in use when their empty space is clicked.
            keeps_focus_on_empty_click: true,
            returns_to: ReturnTo::Opener,
            on_dismiss: None,
            placement: layers::DialogPlacement::Centered,
            dismiss_on_outside_press: false,
        },
        mark,
        window,
        cx,
    )?;
    dialog.update(cx, |dialog, _| dialog.layer = Some(layer));
    Some(layer)
}

/// Show `refusal`, the helm's refusal of `action` on `host`, in the dialog through `mark` in `window`, with the host as
/// the registry lists it now, then drop the store's record of it under `key`, so the row neither shows it again nor
/// opens for it, as the old app kept a refusal in its dialog alone. Nothing opens once the user has moved on since
/// `mark`, the window is gone, or the registry no longer lists the host, and the record then stays under the row. How
/// the Hosts panel's commands show a refusal (`super::lifecycle`, `super::remedies`, `super::remove`, `super::update`).
///
/// The dialog's layer, so a continuing Forget can take this particular refusal away with its question.
/// When it didn't open and Hosts is closed, nobody sees the row, so the caller announces the
/// message ([`super::status::announce`]) unless the refusal raises the host's warning.
#[must_use]
pub(super) fn show_and_forget(
    host: i64,
    action: &'static str,
    refusal: &crate::operations::Refusal,
    key: &OpKey,
    mark: &Mark,
    window: AnyWindowHandle,
    cx: &mut App,
) -> Option<LayerId> {
    let view = super::listed(host, cx)?;
    let shown = window
        .update(cx, |_, window, cx| {
            open(Refusal::of(action, &view, refusal), mark, window, cx)
        })
        .ok()
        .flatten();
    if shown.is_some()
        && let Some(operations) = crate::session::current_operations(cx)
    {
        operations.update(cx, |operations, cx| operations.forget(key, cx));
    }
    shown
}

/// The dialog, Copy and the row left after the user moved on all need the same spelling.
/// The plain reply already spells out spaces in the ID. Escaping it again would make a
/// space look like the literal text `<U+0020>`. Only ordinary diagnostics keep line breaks.
pub(super) fn reason(
    id: impl Into<ElementId>,
    words: &HostText,
    duplicate: Option<&DuplicateIdentityRefusal>,
) -> HostSentence {
    match duplicate {
        Some(duplicate) => crate::host_text::duplicate_identity_sentence(id, duplicate),
        None => HostSentence::new(id).host_lines(words),
    }
}

/// The open dialog.
struct RefusalDialog {
    refusal: Refusal,
    /// The footer's Close, where focus starts.
    close: FocusHandle,
    /// Set right after the layer opens; what both Close controls close.
    layer: Option<LayerId>,
    /// Remove, its confirmation policy and whether a session launch holds it back become eligible together when the
    /// footer frame is presented.
    remove_frame: ActionFrame<(HostView, bool), bool>,
}

/// A click handler that closes the dialog through the layer manager, as Escape does.
fn dismiss(dialog: WeakEntity<RefusalDialog>) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
    move |_, window, cx| {
        let layer = dialog.upgrade().and_then(|dialog| dialog.read(cx).layer);
        if let Some(layer) = layer {
            layers::dismiss(layer, window, cx);
        }
    }
}

impl Render for RefusalDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let weak = cx.weak_entity();
        let refusal = &self.refusal;
        let title = HostSentence::new("host-refusal-title")
            .text(format!("{} · ", refusal.action))
            .host(&refusal.name);
        // The title as the frame draws one, and under it the old red summary, which the frame's own summary (in the quiet
        // ink) cannot draw.
        let heading = div()
            .child(
                div()
                    .text_size(metrics::TEXT_TITLE)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::color(palette.fg_0))
                    .child(title.clone()),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_size(metrics::TEXT_SM)
                    .text_color(theme::color(palette.danger))
                    .child("Couldn't complete this action"),
            );
        let reason = reason(
            "host-refusal-reason",
            &refusal.reason,
            refusal.duplicate_identity.as_ref(),
        );
        let copy = crate::components::copy_button(
            "host-refusal-copy",
            "Copy",
            HoverHelp::tooltip("Copy the error message"),
            reason.accessible_name(),
        );
        let body = div()
            .flex()
            .flex_col()
            .gap(px(BODY_GAP))
            .text_size(px(BODY_TEXT))
            .text_color(theme::color(palette.fg_0))
            .child(
                div()
                    .child(HostSentence::new("host-refusal-destination").host(&refusal.destination))
                    .my(px(DESTINATION_MARGIN))
                    .font_family(assets::TERMINAL_FONT),
            )
            .child(div().line_height(px(REASON_LINE)).child(reason));
        let close = Button::new(
            "host-refusal-done",
            "Close",
            HoverHelp::tooltip(CLOSE_HELP),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .focus(&self.close)
        .on_click(dismiss(weak.clone()));
        // `.host-refusal-remove`: after Copy. The mark is this click's, taken before the
        // dialog closes, so Remove host's question opens through it.
        let remove = refusal.remove_instead.then(|| {
            // Whether Remove can act is part of the frame: a press aimed at the greyed Remove must not remove the host
            // because the launch ended just before it (R-YT23K).
            let waits = super::launch_in_flight(cx);
            let frame = self.remove_frame.capture(
                (refusal.host.clone(), super::remove::asks_first(cx)),
                !waits,
                window,
            );
            let close = dismiss(weak.clone());
            Button::new(
                "host-refusal-remove",
                "Remove",
                HoverHelp::tooltip(if waits { LAUNCH_PENDING } else { REMOVE_HELP }),
                Role::Button,
            )
            .tier(Tier::Danger)
            .when(waits, |button| {
                button
                    .busy(true)
                    .accessible_name(waiting_for_launch("Remove"))
            })
            .on_click(move |event, window, cx| {
                let Some((drawn, asks)) = frame.shown() else {
                    return;
                };
                let mark = Mark::take(cx);
                close(event, window, cx);
                super::remove::start_shown(drawn, *asks, &mark, window, cx);
            })
        });
        DialogFrame::new(
            "host-refusal",
            title,
            body,
            [close, copy].into_iter().chain(remove).collect(),
        )
        .heading(heading)
        // The recovery steps can run past the footer. All buttons sit outside
        // the scrolling body, so it needs its own way in from the keyboard.
        .scroll_stop("Host error details")
        .tile(host_mark(
            refusal.icon,
            refusal.color,
            px(TILE_MARK),
            palette,
        ))
        .close(
            "Close host refusal",
            HoverHelp::tooltip(CLOSE_HELP),
            false,
            dismiss(weak),
        )
    }
}
