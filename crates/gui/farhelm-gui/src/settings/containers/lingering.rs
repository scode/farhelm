//! The warning that sessions on a container host may end at logout, with the button that prevents it (R-8A4M7).
//!
//! It shows in two places: on the host's row in Settings → Containers, and in the launcher under the chosen container
//! host. Both draw it from this module, so they cannot come to say different things. Here's the TLDR of its rules:
//!
//! - **The push decides.** Draw the warning from the pushed command and target (R-PD32Z, R-8A4M7). A press never
//!   clears it locally.
//! - **One operation per host.** The button runs [`Work::EnableLingering`] on [`OpKey::lingering`], so a press in one
//!   place makes the other's button busy, and a refusal shows in both, also after the dialog it was pressed in closed.
//!   The key is not the host's own, so nothing else about the host waits for it.
//! - **A press is the user's answer.** There is no second question, because the words beside the button already say what
//!   it covers. Nothing but a press sends the request.
//! - **An identity refusal can outlive the warning.** The press's own check might fail or find a new account that
//!   already lingers. Keep the answer through that check ([`settle_refusals`]) so the press doesn't look successful.

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::{
    Availability, Collection, ContainerCheckView, EnableLingeringRequest, HostView,
};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::components::{Button, HoverHelp, Tier};
use crate::environment_ui::LINGERING;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, OpKey, Outcome, Work};
use crate::prompt::ActionFrame;
use crate::session;
use crate::theme::{self, metrics};

/// The gap between the warning's lines.
const LINE_GAP: f32 = 4.;
/// The gap between the button and the words saying what it covers.
const BUTTON_GAP: f32 = 8.;

/// Where the warning is drawn. Settings can open over the launcher, so both can be on screen at once, and each needs
/// element ids of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    /// The host's row in Settings → Containers.
    Settings,
    /// Under the launcher's Container host.
    Launcher,
}

impl Surface {
    /// The id of the warning's `part` for host `host` on this surface.
    fn id(self, host: i64, part: &str) -> SharedString {
        match self {
            Surface::Settings => format!("containers-lingering-{host}-{part}").into(),
            Surface::Launcher => format!("launcher-lingering-{host}-{part}").into(),
        }
    }

    /// The ink of a refused press. The launcher keeps red for permission danger (R-QXVGM).
    fn refusal_ink(self, palette: &theme::Palette) -> theme::Token {
        match self {
            Surface::Settings => palette.danger,
            Surface::Launcher => palette.warn_bright,
        }
    }
}

/// Both surfaces use this to tell when the button goes away. The warning's
/// element alone can't tell them that, since a refusal can stay behind.
pub(crate) fn button(check: &ContainerCheckView) -> Option<(&str, &str)> {
    check
        .lingering_command
        .as_deref()
        .zip(check.lingering_target.as_deref())
}

/// The warning for `host` and any outstanding refusals, even if only an identity refusal remains.
///
/// It never says that sessions will end, only that they may: that depends on the host's login settings and on whether
/// the account is logged in some other way.
pub(crate) fn warning(host: &HostView, surface: Surface, cx: &App) -> Option<AnyElement> {
    let check = host.container_check.as_ref()?;
    let palette = theme::palette(cx);
    let id = host.id;
    let host_key = HostView::key(id);
    let key = OpKey::lingering(&host_key);
    let (busy, mismatch, refusal) = session::current_operations(cx)
        .map(|operations| {
            let operations = operations.read(cx);
            (
                operations.in_flight(&key).is_some(),
                operations
                    .failure(&OpKey::lingering_mismatch(&host_key))
                    .map(|failure| failure.message.clone()),
                operations
                    .failure(&key)
                    .map(|failure| failure.message.clone()),
            )
        })
        .unwrap_or_default();

    // The replacement account can refuse a retry before the next check.
    // Keep both explanations in the alert, each as its own host text.
    let mut reasons = mismatch.into_iter().chain(refusal);
    let refusal = reasons.next().map(|reason| {
        let line = surface.id(id, "refused");
        let mut sentence =
            HostSentence::new(ElementId::Name(format!("{line}-words").into())).host(&reason);
        if let Some(retry) = reasons.next() {
            sentence = sentence.text(" ").host(&retry);
        }
        div()
            .id(ElementId::Name(line))
            .role(Role::Alert)
            .aria_label(sentence.accessible_name())
            .text_color(theme::color(surface.refusal_ink(palette)))
            .child(sentence.named_by_parent())
    });
    let Some((command, target)) = button(check) else {
        return refusal.map(|line| line.text_size(metrics::TEXT_SM).into_any_element());
    };
    // A checked account name is still host text.
    let remedy = HostSentence::new(ElementId::Name(surface.id(id, "remedy")))
        .text(LINGERING.remedy)
        .mono(&HostText::from_host(command));
    let warning: SharedString = if check.lingering_unverified {
        format!("{} {}", LINGERING.warning, LINGERING.unverified).into()
    } else {
        LINGERING.warning.into()
    };
    let button = Enable {
        id: surface.id(id, "enable"),
        host: id,
        target: target.to_owned(),
        busy,
    };
    Some(
        div()
            .flex()
            .flex_col()
            .gap(px(LINE_GAP))
            .min_w_0()
            .text_size(metrics::TEXT_SM)
            .text_color(theme::color(palette.fg_2))
            .child(
                div()
                    .id(ElementId::Name(surface.id(id, "warning")))
                    .role(Role::Status)
                    .aria_label(warning.clone())
                    .text_color(theme::color(palette.warn_bright))
                    .child(warning),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(BUTTON_GAP))
                    .child(button)
                    .child(
                        div()
                            .id(ElementId::Name(surface.id(id, "scope")))
                            .role(Role::Label)
                            .aria_value(LINGERING.scope)
                            .flex_1()
                            .min_w_0()
                            .child(LINGERING.scope),
                    ),
            )
            .child(remedy)
            .children(refusal)
            .into_any_element(),
    )
}

/// GPUI can redraw for a key before presenting the replacement account, or
/// between mouse down and mouse up. Neither press authorizes that account.
/// A button already shown elsewhere can also move under the pointer.
/// Capture its visible bounds at prepaint so a disappearing host above
/// it or a line wrapping in the launcher also requires a new frame.
#[derive(IntoElement)]
struct Enable {
    id: SharedString,
    host: i64,
    target: String,
    busy: bool,
}

impl RenderOnce for Enable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let frame = window.use_keyed_state(
            (ElementId::from(self.id.clone()), "lingering"),
            cx,
            |_, _| ActionFrame::<String, (bool, gpui::Bounds<gpui::Pixels>)>::default(),
        );
        let drawn = frame.clone();
        let button = Button::new(
            self.id,
            LINGERING.enable,
            HoverHelp::tooltip(LINGERING.enable_help),
            Role::Button,
        )
        .tier(Tier::Neutral)
        .busy(self.busy)
        .on_click(move |_, _, cx| {
            if let Some(action) = frame.read(cx).current()
                && let Some(target) = action.shown_before_press(cx)
            {
                enable(self.host, target.clone(), cx);
            }
        });
        div()
            .flex_none()
            .child(button)
            .on_children_prepainted(move |bounds, window, cx| {
                let clip = window.content_mask().bounds;
                drawn.update(cx, |frame, _| {
                    if let Some(button) = bounds.first().filter(|button| button.intersects(&clip)) {
                        frame.capture(
                            self.target.clone(),
                            (self.busy, button.intersect(&clip)),
                            window,
                        );
                    } else {
                        frame.clear();
                    }
                });
            })
    }
}

/// Ask the helm to turn lingering on for the account shown. Both surfaces read refusals from the operation
/// store and a press while a request is out sends nothing.
///
/// The host may have stopped warning before the answer comes, so the end of the request settles refusals too: no later
/// push need arrive to do it.
fn enable(host: i64, target: String, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    let host = HostView::key(host);
    // A numeric segment always makes a path; the check is the type's, not a case that can happen here.
    let Ok(path) = ApiPath::api(&["hosts", &host, "enable-lingering"]) else {
        return;
    };
    let command = Command::new(
        Work::EnableLingering,
        Method::Post,
        path,
        Some(serde_json::json!(EnableLingeringRequest { target })),
        "POST /api/hosts/[host]/enable-lingering",
    );
    let started = operations.update(cx, |operations, cx| {
        let pressed = host.clone();
        operations.start(&OpKey::lingering(&host), command, cx, move |settled, cx| {
            // For the identity refusals in R-1PB86, remember the check
            // already pushed (R-6XCCZ) so it can't retire its own refusal.
            if let Outcome::Refused(refusal) = &settled.outcome
                && refusal.status == 409
                && let Some(store) = session::current_store(cx)
                && let Some(operations) = session::current_operations(cx)
            {
                let check_id = store
                    .read(cx)
                    .collections()
                    .get::<HostView>(&pressed)
                    .and_then(|host| host.container_check.as_ref()?.check_id)
                    .unwrap_or_default();
                operations.update(cx, |ops, cx| {
                    ops.note_lingering_mismatch(&pressed, check_id, cx)
                });
            }
            settle_refusals(cx)
        })
    });
    if let Err(not_started) = started {
        tracing::debug!(host, ?not_started, "lingering not asked for");
    }
}

/// Retire an identity refusal on the next completed check, other refusals when the warning goes. Each surface calls
/// this on opening and on every push ([`session::observe_current`]), and so does the end of a request ([`enable`]).
///
/// A check starting or a route edit alone says nothing about the new account. A hosts list that
/// is missing or unavailable says nothing about any host, so it forgets nothing.
pub(crate) fn settle_refusals(cx: &mut App) {
    let (Some(store), Some(operations)) =
        (session::current_store(cx), session::current_operations(cx))
    else {
        return;
    };
    let collections = store.read(cx).collections();
    if !matches!(
        collections
            .meta(Collection::Hosts)
            .map(|meta| &meta.availability),
        Some(Availability::Available)
    ) {
        return;
    }
    let mut settled = Vec::new();
    let ops = operations.read(cx);
    for host in collections.ordered::<HostView>() {
        let id = HostView::key(host.id);
        let check = host.container_check.as_ref();
        let mismatch = OpKey::lingering_mismatch(&id);
        if let Some(previous) = ops
            .failure(&mismatch)
            .and_then(|failure| failure.lingering_mismatch_at)
            && let Some(current) = check.and_then(|check| check.check_id)
            && current != previous
        {
            settled.push(mismatch);
        }
        let key = OpKey::lingering(&id);
        if ops.failure(&key).is_some()
            && check.is_none_or(|check| check.lingering_command.is_none())
        {
            settled.push(key);
        }
    }
    operations.update(cx, |operations, cx| {
        for key in &settled {
            operations.forget(key, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Why this matters: the operation store's two cross-area sets decide what a launch and a host registry change wait
    /// for, and `operations.rs` asks the PR that adds a kind of work to pin its answers in its own tests. Turning
    /// lingering on starts no session and changes no registry entry, so Launch stays available while it runs, on this
    /// host too (R-RY5HT). Specified: [`Work::EnableLingering`] is in neither set.
    #[test]
    fn turning_lingering_on_never_blocks_a_launch_or_a_host_change() {
        assert!(!Work::EnableLingering.creates_a_session());
        assert!(!Work::EnableLingering.changes_host_registry());
    }

    /// Red in the launcher means permission danger, such as YOLO, so a refused press there must not borrow it
    /// (R-QXVGM). Settings has no such meaning to protect. Specified: the launcher's refusal takes the warning ink and
    /// Settings' takes the danger ink.
    #[test]
    fn a_refused_press_is_never_red_in_the_launcher() {
        let palette = &theme::DARK;
        assert_eq!(Surface::Launcher.refusal_ink(palette), palette.warn_bright);
        assert_eq!(Surface::Settings.refusal_ink(palette), palette.danger);
    }
}
