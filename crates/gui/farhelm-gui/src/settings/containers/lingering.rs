//! The warning that sessions on a container host may end at logout, with the button that prevents it (R-8A4M7).
//!
//! It shows in two places: on the host's row in Settings → Containers, and in the launcher under the chosen container
//! host. Both draw it from this module, so they cannot come to say different things. Here's the TLDR of its rules:
//!
//! - **The push decides.** The warning shows exactly while the host's pushed check carries the administrator's command
//!   (`ContainerCheckView::lingering_command`). A press changes nothing here: the helm checks the host again after a
//!   success, and that push takes the warning away.
//! - **One operation per host.** The button runs [`Work::EnableLingering`] on [`OpKey::lingering`], so a press in one
//!   place makes the other's button busy, and a refusal shows in both, also after the dialog it was pressed in closed.
//!   The key is not the host's own, so nothing else about the host waits for it.
//! - **A press is the user's answer.** There is no second question, because the words beside the button already say what
//!   it covers. Nothing but a press sends the request.
//! - **A refusal goes with its warning** ([`settle_refusals`]). A host that later warns again, perhaps at another
//!   address, must not show why an earlier try failed. While neither place is on screen nobody notices a warning going,
//!   so a host that stopped and started warning meanwhile keeps its old refusal until the next press.

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::ui_channel::{Availability, Collection, HostView};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    SharedString, StatefulInteractiveElement as _, Styled as _, div, px,
};

use crate::components::{Button, HoverHelp, Tier};
use crate::environment_ui::LINGERING;
use crate::host_text::{HostSentence, HostText};
use crate::operations::{Command, OpKey, Work};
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

/// The warning for `host`, or `None` while its pushed check gives no reason for one.
///
/// It never says that sessions will end, only that they may: that depends on the host's login settings and on whether
/// the account is logged in some other way.
pub(crate) fn warning(host: &HostView, surface: Surface, cx: &App) -> Option<AnyElement> {
    let command = host.container_check.as_ref()?.lingering_command.as_ref()?;
    let palette = theme::palette(cx);
    let id = host.id;
    let key = OpKey::lingering(&HostView::key(id));
    let (busy, refusal) = session::current_operations(cx)
        .map(|operations| {
            let operations = operations.read(cx);
            (
                operations.in_flight(&key).is_some(),
                operations
                    .failure(&key)
                    .map(|failure| failure.message.clone()),
            )
        })
        .unwrap_or_default();

    // The helm builds the command from a checked account name, but the name is still the host's own, so it is drawn as
    // host text.
    let remedy = HostSentence::new(ElementId::Name(surface.id(id, "remedy")))
        .text(LINGERING.remedy)
        .mono(&HostText::from_host(command.as_str()));
    let refusal = refusal.map(|reason| {
        let line = surface.id(id, "refused");
        let sentence =
            HostSentence::new(ElementId::Name(format!("{line}-words").into())).host(&reason);
        div()
            .id(ElementId::Name(line))
            .role(Role::Alert)
            .aria_label(sentence.accessible_name())
            .text_color(theme::color(surface.refusal_ink(palette)))
            .child(sentence.named_by_parent())
    });
    let button = Button::new(
        surface.id(id, "enable"),
        LINGERING.enable,
        HoverHelp::tooltip(LINGERING.enable_help),
        Role::Button,
    )
    .tier(Tier::Neutral)
    .busy(busy)
    .on_click(move |_, _, cx| enable(id, cx));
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
                    .aria_label(LINGERING.warning)
                    .text_color(theme::color(palette.warn_bright))
                    .child(LINGERING.warning),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(BUTTON_GAP))
                    .child(div().flex_none().child(button))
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

/// The user pressed the button for `host`: ask the helm to turn lingering on there. The store keeps a refusal on the
/// key, where both places show it, and a press while a request is out sends nothing.
///
/// The host may have stopped warning before the answer comes, so the end of the request settles refusals too: no later
/// push need arrive to do it.
fn enable(host: i64, cx: &mut App) {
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
        None,
        "POST /api/hosts/[host]/enable-lingering",
    );
    let started = operations.update(cx, |operations, cx| {
        operations.start(&OpKey::lingering(&host), command, cx, |_, cx| {
            settle_refusals(cx)
        })
    });
    if let Err(not_started) = started {
        tracing::debug!(host, ?not_started, "lingering not asked for");
    }
}

/// Forget the refusals of hosts that no longer warn. Each surface calls it whenever the pushed state changes and once
/// as it is made ([`session::observe_current`]), and so does the end of a request ([`enable`]).
///
/// The refusal explains why the warning is still there, so it has nothing left to explain once the warning goes: someone
/// ran the command on the host, or the host moved to another address. Work in flight is left alone. A hosts list that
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
    let settled: Vec<OpKey> = collections
        .ordered::<HostView>()
        .into_iter()
        .filter(|host| {
            host.container_check
                .as_ref()
                .is_none_or(|check| check.lingering_command.is_none())
        })
        .map(|host| OpKey::lingering(&HostView::key(host.id)))
        .collect();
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
