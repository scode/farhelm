//! **Forget this host**: the question that can follow a refused Remove of a container host (R-S6JK2).
//!
//! The helm refuses to remove a host that containers or recipe images still need, because removing it would lose the
//! only way to clean them up. When the machine is gone, that cleanup can never happen, so the refusal carries
//! [`HelmMarker::CheckForgetHost`](farhelm_proto::ui_channel::HelmMarker::CheckForgetHost) and this module asks the
//! helm to check the machine. Here's the TLDR of what the user can rely on:
//!
//! - **Remove is refused at once.** The check is a request of its own ([`check_after_refusal`]) because a machine that
//!   is gone takes seconds to not answer. It has no key in the operation store: the refusal stays where it shows, and
//!   the host is not busy meanwhile. Nothing shows while it runs, since the refusal already says that Farhelm is
//!   checking and what to do if no question comes.
//! - **The question opens only for a user who is still waiting for it.** Any key or click since they pressed Remove
//!   means they are doing something else (R-V4P1S, R-8E0C9), and the check's answer is then dropped.
//! - **It never skips the question.** "Remove hosts without asking" is about hosts that adding again brings back. This
//!   loses sessions for good, so it always asks and starts on Cancel (R-4PAGG). The machine may only be switched off.
//! - **Keep the original offer for every retry** ([`ForgetHostOffer::request`], R-S6JK2). A timely refusal stays
//!   in the question. To see a new list the user cancels and chooses Remove again.
//! - **It lies over what shows the refusal**, the Remove question or, for a Remove that asked nothing, the host refusal
//!   dialog. Cancel goes back there. A host that was forgotten takes both with it. A marked reply that the helm
//!   is still working also retires both layers. The host row then follows this confirmation's request tag.
//!
//! Both requests travel on the unordered lane: either can wait for a machine that never answers, and a command for
//! another host must not wait with it (R-AHFM9).

#[cfg(test)]
mod tests;

use farhelm_helm_client::{ApiPath, Method};
use farhelm_proto::environment::{
    ForgetHostCheck, ForgetHostOffer, ForgetHostRequest, GoneHostFinding,
};
use farhelm_proto::ui_channel::{HelmMarker, HostView};
use gpui::{
    AnyWindowHandle, App, AppContext as _, Context, Div, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, Stateful, StatefulInteractiveElement as _,
    Styled as _, Window, div, px,
};

use super::identity::{display_name, host_mark};
use super::remove::phase_summary;
use crate::assets;
use crate::components::{HoverHelp, Role, Tier};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::layers::{self, LayerId, Subject};
use crate::operations::{self, Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Attempt, Question};
use crate::session;
use crate::theme::{self, Palette};

/// The host's mark in the header, as the Remove question under this one draws it.
const TILE_MARK: f32 = 24.;

/// The body's text and line height. Larger than the dialog frame's 12, as in the Remove question, but smaller than that
/// question's 16 because there is far more to read here.
const BODY_TEXT: f32 = 14.;
const BODY_LINE: f32 = 20.;

/// The gap between the body's paragraphs, and the smaller one inside a list.
const PARAGRAPH_GAP: f32 = 12.;
const LIST_GAP: f32 = 4.;

/// Where an answer that arrives later may open its question: the window the user pressed Remove in, and their input as
/// of that press.
#[derive(Clone, Copy)]
pub(super) struct Origin {
    pub(super) window: AnyWindowHandle,
    pub(super) mark: Mark,
}

impl Origin {
    /// For a press handled in `window` with `mark` taken in its handler.
    pub(super) fn new(mark: Mark, window: &Window) -> Self {
        Origin {
            window: window.window_handle(),
            mark,
        }
    }
}

/// Ask the helm whether `host`, whose removal it just refused for its containers or recipe images, can be forgotten
/// with them, and open the question if so.
///
/// A check that fails, or that finds nothing to offer, shows nothing: the refusal on screen already says to choose
/// Remove again.
pub(super) fn check_after_refusal(
    host: i64,
    origin: Origin,
    refusal: Option<LayerId>,
    cx: &mut App,
) {
    const SHOWN: &str = "POST /api/hosts/[host]/forget-check";
    let Ok(path) = ApiPath::api(&["hosts", &HostView::key(host), "forget-check"]) else {
        return;
    };
    operations::send_unordered(Method::Post, path, None, SHOWN, cx, move |answer, cx| {
        match operations::decode::<ForgetHostCheck>(answer, SHOWN) {
            Ok(ForgetHostCheck { offer: Some(offer) }) => {
                let _ = origin.window.update(cx, |_, window, cx| {
                    if let Some(layer) = refusal.filter(|id| layers::is_open(*id, window, cx)) {
                        let _ = ask(host, offer, layer, &origin.mark, window, cx);
                    }
                });
            }
            Ok(ForgetHostCheck { offer: None }) => {}
            Err(reason) => {
                tracing::debug!(
                    host,
                    reason = reason.raw(),
                    "no answer about forgetting the host"
                );
            }
        }
    });
}

/// What the question acts on, frozen when it opens: the registry entry, the name it was asked under, and exactly what
/// the user is shown, as the helm wants it back.
#[derive(Clone)]
struct Forget {
    host: i64,
    name: HostText,
    request: ForgetHostRequest,
}

/// Open the question for the helm's `offer`, unless the user has moved on since `mark` or the host is no longer
/// listed. Keep the exact refusal that led here so a continuing answer can close the pair.
fn ask(
    host: i64,
    offer: ForgetHostOffer,
    refusal: LayerId,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let view = super::listed(host, cx)?;
    let store = session::current_store(cx)?;
    let key = HostView::key(host);
    let forget = Forget {
        host,
        name: display_name(&view),
        request: offer.request(),
    };
    let title = HostSentence::new("host-forget-title")
        .text("Forget this host · ")
        .host(&forget.name);
    let (icon, color) = (view.icon, view.color);
    let answer = Answer::new(
        "Forget host",
        HoverHelp::tooltip("Drop this host and everything listed here from Farhelm"),
        Tier::Danger,
    );
    let question = Question::new(title, answer, forget)
        .summary(phase_summary("host-forget-summary", &view))
        .body(move |_: &Forget, _, cx| cx.new(|_| ForgetBody::new(&offer)))
        .cancel_answer(Answer::new(
            "Cancel",
            HoverHelp::tooltip("Keep this host"),
            Tier::Neutral,
        ))
        .starts_on_cancel()
        .tile(move |_, cx| host_mark(icon, color, px(TILE_MARK), theme::palette(cx)))
        // R-A06TZ: the lists can run past the dialog, and nothing in them takes focus.
        .scroll_stop("What Farhelm would forget")
        .keeps_focus_on_empty_click();
    // A host that was forgotten leaves the pushed list before the helm's reply, which is what closes this question and
    // the Remove question or refusal dialog under it.
    let subject = Subject::when(store, move |store, _| super::settings::gone(store, &key));
    prompt::ask_fallible(
        question,
        Some(subject),
        mark,
        move |forget, attempt, window, cx| {
            submit(&forget, attempt, refusal, window.window_handle(), cx)
        },
        window,
        cx,
    )
}

/// Send the confirmation under the host's key, or fail `attempt` with why it was not sent. Every outcome settles the
/// attempt. A timely refusal stays in the question. Once the helm says the request is still running,
/// the row takes over, including any failure already pushed before the answer.
fn submit(
    forget: &Forget,
    attempt: Attempt,
    parent: LayerId,
    window: AnyWindowHandle,
    cx: &mut App,
) {
    let not_started = |why: String| {
        HostSentence::new("host-forget-not-started")
            .text("Forget ")
            .host(&forget.name)
            .text(format!(": {why}"))
    };
    if super::launch_in_flight(cx) {
        attempt.failed(not_started(super::LAUNCH_IN_FLIGHT.to_owned()), cx);
        return;
    }
    // Without a UI session the reset that ended it closed every layer, this question included.
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    // A retry of the same frozen offer is a new attempt. Only this tag changes.
    let host = forget.host;
    let request = uuid::Uuid::new_v4().to_string();
    let command = ApiPath::api(&["hosts", &HostView::key(host), "forget"])
        .and_then(|path| path.with_query(&[("request", &request)]))
        .ok()
        .zip(serde_json::to_value(&forget.request).ok())
        .map(|(path, body)| {
            Command::new(
                Work::ForgetHost,
                Method::Post,
                path,
                Some(body),
                "POST /api/hosts/[host]/forget",
            )
        });
    let Some(command) = command else {
        // An id always makes a path and strings always make JSON. Fail rather than freeze the question.
        attempt.failed(not_started("the request could not be built".to_owned()), cx);
        return;
    };
    let key = OpKey::host(&HostView::key(forget.host));
    // Shared with the completion, which never runs when the store does not take the command.
    let attempt = std::rc::Rc::new(std::cell::Cell::new(Some(attempt)));
    let settling = std::rc::Rc::clone(&attempt);
    let refused_key = key.clone();
    let started = operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |settled, cx| {
            let Some(attempt) = settling.take() else {
                return;
            };
            match &settled.outcome {
                Outcome::Refused(refusal)
                    if refusal.status == crate::session_list::environment::CARRIES_ON
                        && refusal.has(HelmMarker::RemovalContinues) =>
                {
                    // Closing the original refusal takes its descendant with it and returns
                    // focus once. The prompt's deferred settlement tolerates a closed layer.
                    let _ = window.update(cx, |_, window, cx| layers::close(parent, window, cx));
                    attempt.succeeded(cx);
                    super::status::removal_continues(
                        host,
                        request,
                        Work::ForgetHost,
                        refusal.words.clone(),
                        cx,
                    );
                }
                Outcome::Refused(refusal) => {
                    let line = HostSentence::new("host-forget-refused")
                        .text("Couldn't forget this host: ")
                        .host(&refusal.words);
                    attempt.failed(line, cx);
                    // The question shows it, so the host's row must not report it a second time.
                    if let Some(operations) = session::current_operations(cx) {
                        operations.update(cx, |operations, cx| operations.forget(&refused_key, cx));
                    }
                }
                Outcome::Done(_) | Outcome::Accepted(_) => attempt.succeeded(cx),
            }
        })
    });
    if let Err(reason) = started
        && let Some(attempt) = attempt.take()
    {
        tracing::debug!(?reason, "forgetting the host was not sent");
        attempt.failed(
            not_started(format!("Not started: {}", NotStarted::BUSY_REASON)),
            cx,
        );
    }
}

/// The question's text, built once from the offer: where the host was reached, what the check found, what would be
/// forgotten, and what stays on the machine.
///
/// Names and SSH's reasons come from hosts, so they are drawn as host text and can never pass for Farhelm's own words.
struct ForgetBody {
    destination: HostText,
    finding: HostSentence,
    containers: Vec<HostSentence>,
    recipes: Vec<HostSentence>,
    consequences: Vec<HostSentence>,
}

impl ForgetBody {
    fn new(offer: &ForgetHostOffer) -> Self {
        let containers = offer
            .containers
            .iter()
            .enumerate()
            .map(|(index, container)| {
                // The exact resource name finds the container on the machine later. The hosts list may call it something
                // else, which is how the user knows it.
                let line = HostSentence::new(("host-forget-container", index))
                    .mono(&HostText::from_host(container.name.as_str()));
                if container.label == container.name {
                    line
                } else {
                    line.text(" (")
                        .host(&HostText::from_host(container.label.as_str()))
                        .text(")")
                }
            });
        let recipes = offer.recipes.iter().enumerate().map(|(index, recipe)| {
            HostSentence::new(("host-forget-recipe", index))
                .host(&HostText::from_host(recipe.as_str()))
        });
        ForgetBody {
            destination: HostText::from_host(offer.destination.as_str()),
            finding: finding(offer),
            containers: containers.collect(),
            recipes: recipes.collect(),
            consequences: consequences(!offer.containers.is_empty())
                .iter()
                .enumerate()
                .map(|(index, words)| {
                    HostSentence::new(("host-forget-consequence", index)).text(*words)
                })
                .collect(),
        }
    }
}

/// No finding proves that the machine is gone. A move has a safer remedy
/// when the helm can check the new address against the recorded machine.
fn finding(offer: &ForgetHostOffer) -> HostSentence {
    let line = HostSentence::new("host-forget-finding");
    // SSH ends its own sentences with a period, which would stand inside the parenthesis beside this sentence's.
    let quoted = |reason: &str| HostText::from_host(reason.trim_end_matches('.'));
    let line = match &offer.finding {
        GoneHostFinding::NoAnswer { reason } => line
            .text("This host did not answer (")
            .host(&quoted(reason))
            .text("). The machine may only be switched off."),
        GoneHostFinding::SignInRefused { reason } => line
            .text("This host refused the sign-in, or its host key was not accepted (")
            .host(&quoted(reason))
            .text(
                "). Farhelm did not ask for a password or code. The machine may still be running, so if you can sign \
                 in to it, cancel and do that first.",
            ),
        GoneHostFinding::Unconfirmed => line.text(
            "Something answered, but Farhelm could not confirm that it is the machine and account recorded for this \
             host. The recorded machine may still be running.",
        ),
    };
    if offer.can_verify_new_address {
        line.text(" If the machine moved, cancel and change its address in Host settings.")
    } else {
        line
    }
}

/// What forgetting does and does not do. The lines about sessions, agents and credentials are only true when
/// containers go too.
fn consequences(containers: bool) -> &'static [&'static str] {
    if containers {
        &[
            "Farhelm will remove this host, these containers and all their sessions from your list. Adding the host \
             again will not bring the containers' sessions back.",
            "Nothing is deleted on the machine, and Farhelm will no longer clean up its containers and images there. \
             Agents in the containers may still be running. The credentials Farhelm gave them stay there too, so \
             revoke those where you got them if someone else may have the machine.",
        ]
    } else {
        &[
            "Farhelm will remove this host from your list. Nothing is deleted on the machine, and Farhelm will no \
             longer clean up its images there.",
        ]
    }
}

impl Render for ForgetBody {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(PARAGRAPH_GAP))
            .text_size(px(BODY_TEXT))
            .line_height(px(BODY_LINE))
            .text_color(theme::color(palette.fg_1))
            .child(
                // The title may shorten the name, so the destination is here in full (R-E05H7).
                div()
                    .child(HostSentence::new("host-forget-destination").host(&self.destination))
                    .font_family(assets::TERMINAL_FONT)
                    .text_color(theme::color(palette.fg_0)),
            )
            .child(self.finding.clone())
            .children(named_list(
                "host-forget-containers",
                "Containers",
                &self.containers,
                palette,
            ))
            .children(named_list(
                "host-forget-recipes",
                "Recipes with images or build containers there",
                &self.recipes,
                palette,
            ))
            .children(self.consequences.iter().cloned())
    }
}

/// `rows` under `heading`, or nothing without any. A screen reader hears it as a list named by the heading.
fn named_list(
    id: &'static str,
    heading: &'static str,
    rows: &[HostSentence],
    palette: &Palette,
) -> Option<Stateful<Div>> {
    (!rows.is_empty()).then(|| {
        div()
            .id(id)
            .role(Role::List)
            .aria_label(heading)
            .flex()
            .flex_col()
            .gap(px(LIST_GAP))
            .child(div().text_color(theme::color(palette.fg_0)).child(heading))
            .children(rows.iter().enumerate().map(|(index, row)| {
                div()
                    .id(SharedString::from(format!("{id}-{index}")))
                    .role(Role::ListItem)
                    .aria_label(row.accessible_name())
                    .child(row.clone().named_by_parent())
            }))
    })
}
