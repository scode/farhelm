//! Removing an SSH host from the registry: the host menu's Remove, its confirmation, and the request.
//!
//! R-NJ35R: "Removing a host from the registry merely forgets it, leaving its supervisor and sessions untouched", and
//! "The supervisor and its sessions reappear on re-registration." Ported from the old app's `HostRemoveDialog` and
//! `RemoveCopy` (`hosts/settings_dialog.rs`) and the Hosts panel's `on_remove_start` and `on_remove_confirm`
//! (`hosts.rs`), at reference commit `24bc0580`. Here's the TLDR of its rules:
//!
//! - **Asked or not.** The menu's Remove ([`start`]) asks the confirmation unless "Remove hosts without asking" is on
//!   ([`asks_first`]); then the removal goes out at once, as the old remembered answer did.
//! - **The confirmation** ([`ask_shown`]) is a question of the prompt, frozen on the host's id ([`Removal`]): "Remove host ·
//!   <name>", the host's phase and build, then a body drawn at the old dialog's sizes ([`RemoveBody`]: the destination
//!   and what the app forgets), and the footer note naming the gear as the way to undo the permanent answer. Three
//!   answers in the old order: Cancel, "Remove, don't ask again" and Remove, where focus starts. When the host turned
//!   busy between the menu and the question, Remove is unavailable and focus starts on Cancel (R-YNKQ8), and the
//!   permanent answer is left out, with the footer note that names it, since it would be a second way to remove; the
//!   old dialog disabled both. Cancel returns focus to what held it when the question opened: the
//!   row's menu toggle, which the menu gave focus back to as it closed.
//! - **Delete** opens immediately. A fresh read holds only Delete until the same question can show the names
//!   once or drop the checking line. Cancel works throughout. The warning covers every session even if the list
//!   is incomplete, and the names stay frozen on a refused attempt.
//! - **The request** ([`submit`]) is `DELETE /api/hosts/{id}?request={uuid}` for SSH. Each retry gets a fresh tag
//!   under the same host key, so a push about the first attempt can't answer the second. Remove
//!   and the permanent answer keep the question up while it runs ([`prompt::ask_fallible_rewordable`]), every answer drawn busy,
//!   as the old dialog stayed up through its request. A success needs nothing here: the pushed host list drops the row
//!   before the helm's reply arrives, the question closes with its subject, and focus recovers as from any control that
//!   goes (R-S0XCJ). A refusal stays inside the question: "Farhelm refused this action:" and the helm's words pinned
//!   above the answers, in the prompt's amber, with focus moved to Cancel unless the user has moved on since pressing
//!   the answer (R-HJR7J), where the old dialog's refusal moved it after every one (the parity file's deviation), and
//!   Remove pressed again retries. The question shows it, so it is dropped from the store's record under the host's
//!   key, and the row neither shows it again nor opens for it. One refusal does not stay: when no saved Tensorlake key
//!   can confirm the deletion of a sandbox, a second question takes the first one's place and offers to forget it
//!   ([`ask_forget`], R-ZSN74), unless the user has moved on, when nothing may open and the first question keeps the
//!   reason (R-TRBNN). A removal without asking has no question, so its refusal opens the short host refusal dialog,
//!   "Remove host · <name>" ([`super::refusal`]), through the press's mark. Once the user has moved on it stays under the
//!   host's row, opening it, with a window notice while Hosts is closed.
//! - **A removal that carries on.** The helm's continuing reply closes the question (R-TRBNN). Deleting a machine
//!   has its own pushed phase and failure reporting (R-3575J). An SSH host's row follows the request tag instead,
//!   whether or not Remove asked. The helm's marked 504 gives the progress line. The matching failure can already
//!   be in the hosts list by then, in which case the row and window notice go straight to the failure.
//! - **A container host in use.** The helm refuses to remove a host that containers or recipe images need, and marks
//!   that refusal. It shows like any other, and [`super::forget`] then asks the helm whether the host can be forgotten
//!   with them, which can open **Forget this host** over this question (R-S6JK2).
//! - **Not started.** A Remove refused before anything is sent says why, naming the host: the host's key already has
//!   work in flight (the store's refusal, "Not started:" and the store's shared reason), or a session launch is in
//!   flight ([`super::launch_in_flight`], shared with Add host, setup and Re-run). An answer on the question says it
//!   inside the question, which stays up as for a refusal; the menu's Remove and a removal without asking say it on the
//!   Hosts panel's line until the next Remove or a reset ([`panel_lines`]), and while Hosts is closed a window notice
//!   leads there. The launch rule is the migration's, decided
//!   by its orchestrator on 2026-11-14 after the old app refused a host change during a launch and the reverse: each
//!   side refuses its own action while the other's work is in flight in the operation store, with a reason, and no
//!   shared lock.
//! - **The permanent answer's preference.** "Remove, don't ask again" also turns the preference on, under the
//!   preference row's key, but only once its removal has been sent: a removal not started changes no preference. A
//!   removal the helm then refuses leaves the preference on: the user chose not to be asked again, the old app stored
//!   it before sending anything, and the question that stays up still offers both answers. The next Remove from the
//!   host menu then goes without asking, until Settings' switch turns the preference off. A second press of the
//!   permanent answer after such a refusal saves nothing once the helm lists the preference on. The removal goes ahead
//!   whether or not that save succeeds, so a refusal of the save shows on the panel's line, "Remove hosts without
//!   asking:" and the helm's words, or Settings' words for a press refused that way ([`Refused::WORDS`], "Not saved:"
//!   and the store's shared reason) when the operation store refused it because another preference save was in flight,
//!   until the next permanent answer, a reset, or the preference turning on. While Hosts is closed a window notice says
//!   so as well and opens the setting ([`super::save_permanent_answer`]).
//!
//! NOTE: Two of the recorded deviations (`docs/gpui/parity/settings-and-hosts.md`). The old dialog turned its summary
//! into a red "Farhelm refused this action" and drew the reason below the explanation in the body's ink; the prompt's
//! summary is frozen, so those words lead the reason, which the prompt draws in its amber at the frame's text size.
//! And the old header drew the phase with its colored dot; the prompt's summary is a line of text, so the phase words
//! and build are drawn in the summary's ink.
//!
//! Delete sandbox and Delete container take the same path with the provider's words. The question names the machine
//! where an SSH host's destination would be and explains what deleting it destroys. For Tensorlake it also explains
//! when only the host entry goes away. Either way the question always opens, even with "Remove hosts without asking"
//! on, and offers no permanent answer. The risk of losing files and sessions means focus starts on Cancel (R-4PAGG).
//! Only ordinary host removal starts on its confirming button (R-YNKQ8). Both send `DELETE /api/hosts/{id}`, and only
//! an SSH host's carries a request tag.

#[cfg(test)]
pub(super) mod tests;

use std::cell::Cell;
use std::rc::Rc;

use farhelm_helm_client::{ApiPath, Method, PathError};
use farhelm_proto::ProviderKind;
use farhelm_proto::ui_channel::{HelmMarker, HostView, PREFERENCES_KEY, Preferences};
use gpui::{
    App, AppContext as _, Context, EntityId, Global, IntoElement, ParentElement as _, Render,
    SharedString, Styled as _, Subscription, Window, div, px,
};

use super::forget::{self, Origin};
use super::identity::{display_name, host_mark, phase};
use super::listed;
use super::offers;
use super::refusal;
use super::setup::UNDO_NOTE;
use super::status::{self, About, LineEvent, RefusalLine};
use crate::assets;
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::{ProviderUi, tensorlake_unconfirmed};
use crate::focus::{self, Mark};
use crate::host_text::{HostSentence, HostText};
use crate::layers::{LayerId, Subject};
use crate::operations::{Command, NotStarted, OpKey, Outcome, Work};
use crate::prompt::{self, Answer, Attempt, Question};
use crate::session;
use crate::session_list::environment::CARRIES_ON;
use crate::settings::Refused;
use crate::theme;

/// The host's mark in the confirmation's header tile, as the host settings dialog draws it.
const TILE_MARK: f32 = 24.;

/// The body's text size: the old dialog's body inherited the page's 16 pixels, larger than the dialog frame's 12.
const BODY_TEXT: f32 = 16.;

/// `.host-remove-explanation`'s `line-height: 1.45`, at [`BODY_TEXT`].
const EXPLANATION_LINE: f32 = 23.2;

/// The destination line's own margin above and below: the old `<p>`'s browser default of `1em`, which the stylesheet
/// left in place for `.host-dialog-destination` (the explanation's was zeroed).
const DESTINATION_MARGIN: f32 = 16.;

/// `.host-settings-body`'s `gap: 20px` between the destination and the explanation.
const BODY_GAP: f32 = 20.;

/// What removing a host does, in the app's words. An agent's Remove card says exactly this too (R-H5QRN), so the
/// approvals module uses this constant, and a rewording here changes the question and the card together.
pub(crate) const EXPLANATION: &str = "Farhelm will remove this host from your list. You lose its settings (including \
    name, icon, permissions, credential choices, tunnels and checkout folder), recent folders and recent setups. \
    Its sessions lose their pins, groups, mutes and read marks. Adding the host again brings back the \
    sessions without restoring those settings or marks. For container templates that use this host, pick a host again.\n\n\
    The supervisor and sessions keep running. Files on the host stay there, including any credentials Farhelm sent. \
    To clear those copies first, set each choice to None in Host settings → Credentials while connected, \
    save and look for “Credentials saved and sent to this host”. \
    Your saved credentials stay in Settings → Credentials.";

/// With confirmation off, the menu or refusal dialog can be the only warning before removal.
pub(super) const REMOVE_HELP: &str = "Remove this host from your list and permanently forget its settings, session \
    pins, groups, mutes and read marks. Sessions keep running and saved credentials stay in Settings.";

/// What the confirmation acts on, frozen when it opens: the host by registry id, its name as the question showed it,
/// which a line about a removal that was not started names it by, its destination, which the body shows (for a machine
/// Farhelm deletes, the machine's own name, which is what the user can look up), and the provider whose machine the
/// removal deletes, if it deletes one.
#[derive(Clone)]
struct Removal {
    /// Set when the question opens. A continuing Forget closes this exact layer, even if
    /// another dialog has since opened from an approval card.
    layer: Rc<Cell<Option<LayerId>>>,
    host: i64,
    name: HostText,
    destination: HostText,
    deletes: Option<ProviderKind>,
    /// The answer to the second question ([`ask_forget`]): forget the entry if the deletion still can't be confirmed.
    forget: bool,
}

/// The host menu's Remove (or Delete sandbox, Delete container) for `host`, pressed with `mark` taken in its handler:
/// ask the confirmation, or with "Remove hosts without asking" on and a removal that only forgets the host, send it at
/// once. Refused with the panel line's reason while a session launch is in flight; nothing happens when the window is
/// inert or the registry no longer lists the host.
pub(super) fn start(host: i64, mark: &Mark, window: &mut Window, cx: &mut App) {
    let Some(view) = listed(host, cx) else {
        return;
    };
    start_shown(&view, asks_first(cx), mark, window, cx);
}

/// The menu supplies the presented host and confirmation choice. Live state can refuse a missing or changed entry.
pub(super) fn start_shown(
    view: &HostView,
    asks: bool,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) {
    let removal = Removal::of(view);
    let Some((live, offered)) = super::menu::current(view.id, cx) else {
        return;
    };
    if offers::HostKind::of(&live).provider() != removal.deletes {
        return;
    }
    // A line from an earlier Remove belongs to that attempt; this one says its own.
    show(cx, |lines| lines.not_started = None);
    status::command_chosen(view.id, cx);
    if super::launch_in_flight(cx) {
        not_started(&removal, Refusal::LaunchInFlight, None, cx);
    } else if removal.deletes.is_some() || asks {
        let _ = ask_shown(view, mark, window, cx);
    } else if offered.remove == Some(true) {
        submit(&removal, None, Origin::new(*mark, window), cx);
    } else if offered.remove == Some(false) {
        not_started(&removal, Refusal::Busy, None, cx);
    }
}

/// The press check and the question must agree on the full destination (R-E05H7).
/// A recipe can name several machines, so use the machine's own name when deleting one.
pub(super) fn destination(view: &HostView) -> &str {
    view.environment
        .as_ref()
        .map(|environment| environment.name.as_str())
        .or(view.destination.as_deref())
        .unwrap_or(&view.name)
}

impl Removal {
    /// The target and consequence of removing `view`. The caller chooses between the host the
    /// menu showed and the one the registry lists now.
    fn of(view: &HostView) -> Removal {
        Removal {
            layer: Rc::default(),
            host: view.id,
            name: display_name(view),
            destination: HostText::from_host(destination(view)),
            deletes: offers::HostKind::of(view).provider(),
            forget: false,
        }
    }

    /// The command's label: "Remove", or the provider's Delete ("Delete sandbox").
    fn label(&self) -> &'static str {
        match self.deletes {
            Some(provider) => ProviderUi(provider).host_delete_label(),
            None => "Remove",
        }
    }
}

/// Whether a Remove asks first: the shared "Remove hosts without asking" preference is off or the helm stored no
/// choice.
pub(super) fn asks_first(cx: &App) -> bool {
    let skips = session::current_store(cx).is_some_and(|store| {
        store
            .read(cx)
            .collections()
            .get::<Preferences>(PREFERENCES_KEY)
            .and_then(|preferences| preferences.skip_host_remove_confirmation)
            == Some(true)
    });
    !skips
}

/// Ask the removal confirmation for `host` over everything else in `window` (see the module docs), unless the user has
/// moved on since `mark`, the window is inert, or the registry does not list the host. Returns the question's layer.
/// Visible to the crate for the screenshot golden.
#[cfg(test)]
pub(crate) fn ask(host: i64, mark: &Mark, window: &mut Window, cx: &mut App) -> Option<LayerId> {
    ask_shown(&listed(host, cx)?, mark, window, cx)
}

/// Freeze the target and consequences the action showed. Connection updates don't invalidate
/// the press, so take the informational phase and build as the question opens (R-2TZ5M).
/// Live offers can still disable confirmation.
fn ask_shown(view: &HostView, mark: &Mark, window: &mut Window, cx: &mut App) -> Option<LayerId> {
    let store = session::current_store(cx)?;
    let key = HostView::key(view.id);
    let (enabled, summary) = {
        let collections = store.read(cx).collections();
        let live = collections.get::<HostView>(&key)?;
        let offered = offers::current_menu_offers(live, collections.get(&key), cx);
        // Each removal is enabled by its own offer: the menu offers Remove or the provider's Delete, never both.
        let enabled = match offers::HostKind::of(view).provider() {
            Some(_) => offered.delete.is_some_and(|(_, enabled)| enabled),
            None => offered.remove == Some(true),
        };
        (enabled, phase_summary("host-remove-summary", live))
    };
    let removal = Removal::of(view);
    let layer = removal.layer.clone();
    let host = removal.host;
    let deletes = removal.deletes.is_some();
    let (icon, color) = (view.icon, view.color);
    // Both wordings authorize the same operation. In particular, a listing
    // cannot make a busy host deletable or replace the layer Forget closes.
    let question = move |checking: bool, sessions: Option<HostSentence>| {
        let removal = removal.clone();
        let name = removal.name.clone();
        let (title, help) = match removal.deletes {
            Some(provider) => {
                let words = ProviderUi(provider);
                (words.host_delete_label(), words.host_delete_help())
            }
            None => ("Remove host", REMOVE_HELP),
        };
        let title = HostSentence::new("host-remove-title")
            .text(format!("{title} · "))
            .host(&name);
        let mut remove = Answer::new(removal.label(), HoverHelp::tooltip(help), Tier::Danger);
        if checking {
            remove = remove.disabled_while(|_| Some("Checking for known sessions."));
        }
        let mut question = Question::new(title, remove, removal)
            .summary(summary.clone())
            .body(move |removal: &Removal, _, cx| {
                let explanation = match removal.deletes {
                    // The machine's name, then what deleting it takes with it.
                    Some(provider) => HostSentence::new("host-remove-explanation")
                        .host(&removal.destination)
                        .text(format!(" {}", ProviderUi(provider).delete_consequence())),
                    None => HostSentence::new("host-remove-explanation").text(EXPLANATION),
                };
                let body = RemoveBody {
                    destination: removal.destination.clone(),
                    explanation,
                    sessions: sessions.clone(),
                };
                cx.new(|_| body)
            })
            .confirm_enabled(enabled)
            .cancel_answer(Answer::new(
                "Cancel",
                HoverHelp::tooltip("Keep this host"),
                Tier::Neutral,
            ));
        // Focus follows whether the machine itself goes away (R-4PAGG, R-YNKQ8). Starting on Remove
        // for an SSH host doesn't mean adding it back undoes the loss of local settings.
        if deletes {
            question = question.starts_on_cancel();
        }
        // Only beside an available Remove: with Remove unavailable it would be the one way left to remove the host. The
        // footer note names this answer, so it goes with it. Never for a machine's deletion, which always asks.
        if enabled && !deletes {
            question = question.note(UNDO_NOTE).fallible_alternative(
                Answer::new(
                    "Remove, don't ask again",
                    HoverHelp::tooltip("Remove it, and remove hosts without asking from now on"),
                    Tier::DangerOutline,
                ),
                |removal, attempt, window, cx| {
                    // The preference follows the removal it answers once that is sent: a removal refused before it was
                    // sent changes nothing, and one the helm then refuses leaves the preference on (the module docs). A
                    // retry after that refusal saves nothing once the helm lists the preference on, since a second save
                    // would only repeat the first. Before then it still sends one, which the store may refuse as busy
                    // while the first is out.
                    let origin = Origin::new(Mark::take(cx), window);
                    if submit(&removal, Some(attempt), origin, cx) && asks_first(cx) {
                        stop_asking(cx);
                    }
                },
            );
        }
        question
            .tile(move |_, cx| host_mark(icon, color, px(TILE_MARK), theme::palette(cx)))
            // R-A06TZ: the body (the destination or machine, and what removing or deleting
            // does) is text only for every kind of host, so it always gets a stop of its own, which
            // keyboard users can scroll before they answer. The name is the old dialog's for that region.
            .scroll_stop("Host removal details")
            // R-K8WN2: the dialogs that share the host and Settings installer keep focus on the
            // control in use when their empty space is clicked.
            .keeps_focus_on_empty_click()
    };
    // The subject going is also how a successful removal closes the question: the helm's reply follows the pushed host
    // list that no longer names the host.
    let subject = Subject::when(store, move |store, _| super::settings::gone(store, &key));
    let checking = deletes
        .then(|| HostSentence::new("host-checking-sessions").text("Checking for known sessions…"));
    let opened = Rc::new(ask_removal(
        question(deletes, checking),
        subject,
        mark,
        window,
        cx,
    )?);
    layer.set(Some(opened.layer()));
    if deletes {
        let handle = window.window_handle();
        let pending = opened.clone();
        let build = Rc::new(question);
        let settled = build.clone();
        // Losing the listing doesn't make deletion safe. Keep the unconditional
        // warning even if the request fails or the server knows of no sessions.
        if !crate::session_list::environment::read_host_activity(host, cx, move |activity, cx| {
            let names = super::identity::known_sessions(&activity.sessions, activity.truncated);
            let _ = handle.update(cx, |_, window, cx| {
                pending.reword(settled(false, names), window, cx)
            });
        }) {
            opened.reword(build(false, None), window, cx);
        }
    }
    Some(opened.layer())
}

/// Open either removal question: its answer sends the removal frozen in it and keeps the question up until the helm
/// answers.
fn ask_removal(
    question: Question<Removal>,
    subject: Subject,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<prompt::Open<Removal>> {
    prompt::ask_fallible_rewordable(
        question,
        Some(subject),
        mark,
        |removal, attempt, window, cx| {
            let origin = Origin::new(Mark::take(cx), window);
            submit(&removal, Some(attempt), origin, cx);
        },
        window,
        cx,
    )
}

/// The second question, in place of the first: the helm could not confirm the deletion with any saved key, for
/// `reason`, and offers to forget the sandbox (R-ZSN74). It keeps the first question's layout, with the sandbox's
/// exact name in the body, since the user has to find it in their Tensorlake account.
///
/// Call it once the first question has closed. That close gave focus back to where it was before the first opened, so
/// this question's Cancel returns there too (R-DK175). Nothing opens if the user has moved on since `mark` or the
/// host is gone.
pub(crate) fn ask_forget(
    host: i64,
    reason: &HostText,
    mark: &Mark,
    window: &mut Window,
    cx: &mut App,
) -> Option<LayerId> {
    let view = listed(host, cx)?;
    let store = session::current_store(cx)?;
    let removal = Removal {
        forget: true,
        ..Removal::of(&view)
    };
    let title = HostSentence::new("host-remove-title")
        .text(format!("{} · ", tensorlake_unconfirmed::FORGET))
        .host(&removal.name);
    let explanation = tensorlake_unconfirmed::forget_host(
        "host-remove-explanation",
        &removal.destination,
        reason,
    );
    let (icon, color) = (view.icon, view.color);
    let question = Question::new(
        title,
        Answer::new(
            tensorlake_unconfirmed::FORGET,
            HoverHelp::tooltip(tensorlake_unconfirmed::FORGET_HELP),
            Tier::Danger,
        ),
        removal,
    )
    .summary(phase_summary("host-remove-summary", &view))
    .body(move |removal: &Removal, _, cx| {
        let body = RemoveBody {
            destination: removal.destination.clone(),
            explanation: explanation.clone(),
            sessions: None,
        };
        cx.new(|_| body)
    })
    .cancel_answer(Answer::new(
        "Cancel",
        HoverHelp::tooltip(tensorlake_unconfirmed::KEEP_HOST_HELP),
        Tier::Neutral,
    ))
    // A stray Enter as this opens must not forget something that may go on costing money (R-4PAGG).
    .starts_on_cancel()
    .tile(move |_, cx| host_mark(icon, color, px(TILE_MARK), theme::palette(cx)))
    .scroll_stop("Host removal details")
    .keeps_focus_on_empty_click();
    let key = HostView::key(host);
    let subject = Subject::when(store, move |store, _| super::settings::gone(store, &key));
    ask_removal(question, subject, mark, window, cx).map(|open| open.layer())
}

/// The summary line under a host confirmation's title, the old `HostDialogHeader`'s for a host: `view`'s phase words,
/// then the build it reports ("Connected · Farhelm 0.16.0"), the build in the monospace face as host text, under the
/// sentence id `id`. The removal and uninstall confirmations both show it, frozen as they opened.
pub(super) fn phase_summary(id: &'static str, view: &HostView) -> HostSentence {
    let summary = HostSentence::new(id).text(phase::host_words(view));
    match phase::reported_build(&view.state) {
        Some(build) => summary
            .text(" · Farhelm ")
            .mono(&HostText::from_host(build)),
        None => summary,
    }
}

/// `DELETE /api/hosts/{id}` for host `host`: the helm forgets the entry and answers with an empty object, or refuses
/// (the helm's own machine, an unknown id, or a host whose setup, update or uninstall is running).
///
/// `forget` adds the user's consent to forget a sandbox whose deletion no saved key can confirm (R-ZSN74). The helm
/// tries the deletion again first.
fn remove_command(host: i64, forget: bool, request: Option<&str>) -> Result<Command, PathError> {
    let mut path = ApiPath::api(&["hosts", &HostView::key(host)])?;
    if forget {
        path = path.with_query(&[("forget_tensorlake", "true")])?;
    } else if let Some(request) = request {
        path = path.with_query(&[("request", request)])?;
    }
    Ok(Command::new(
        Work::RemoveHost,
        Method::Delete,
        path,
        None,
        "DELETE /api/hosts/[host]",
    ))
}

/// Send `removal` under its host's key as the operation store's work, unless a session launch is in flight or the key
/// is busy (the module docs). Returns whether the removal was sent, which the permanent answer's preference waits on.
///
/// `attempt` is the confirmation's, which stays up until it settles; `None` is a removal without asking. With an
/// attempt, every outcome settles it: a removal not started, or one the helm refused, fails it with the reason, which
/// the question then shows, and the helm's answer otherwise succeeds it, the one that the removal carries on included.
/// Without one, a removal not started says why on the panel's line, and a refusal opens the host refusal dialog, or
/// stays under the host's row and is announced ([`super::status::announce`]) once the user has moved on.
///
/// `origin` is the press that sent the removal, through which that dialog and any further question open. A refusal that
/// offers to forget the sandbox replaces this question with that offer ([`ask_forget`]); if the user has moved on since
/// the press, nothing may open, so this question stays with the reason, and pressing its answer again asks (R-TRBNN). A
/// refusal for the host's containers or recipe images makes the app ask whether the host can be forgotten with them,
/// over the question or the dialog ([`super::forget`]).
fn submit(removal: &Removal, attempt: Option<Attempt>, origin: Origin, cx: &mut App) -> bool {
    if super::launch_in_flight(cx) {
        not_started(removal, Refusal::LaunchInFlight, attempt, cx);
        return false;
    }
    // An inert window has no store, and the reset that made it inert closed every layer, the question included, so an
    // attempt dropped here has nothing left to hold open.
    let Some(operations) = session::current_operations(cx) else {
        return false;
    };
    let request = removal
        .deletes
        .is_none()
        .then(|| uuid::Uuid::new_v4().to_string());
    let command = match remove_command(removal.host, removal.forget, request.as_deref()) {
        Ok(command) => command,
        Err(error) => {
            // A registry id always makes a path segment, so this is a bug report. Closing the question keeps it from
            // staying frozen on an attempt that nothing would settle.
            tracing::debug!(?error, "host removal not built");
            if let Some(attempt) = attempt {
                attempt.succeeded(cx);
            }
            return false;
        }
    };
    let key = OpKey::host(&HostView::key(removal.host));
    // Shared with the completion, which the store keeps only when the removal goes out: a removal it refuses to start
    // takes the attempt back to say why.
    let attempt = Rc::new(Cell::new(attempt));
    let settling = Rc::clone(&attempt);
    let refused_key = key.clone();
    // The second question's own answer never asks again: the helm forgets the sandbox on it or says what else failed.
    let (host, may_offer) = (removal.host, !removal.forget);
    let question = removal.layer.get();
    let started = operations.update(cx, |operations, cx| {
        operations.start(&key, command, cx, move |settled, cx| {
            let attempt = settling.take();
            let reported_elsewhere = match &settled.outcome {
                // Whole-machine deletion has its own 504 contract. For a tagged command a
                // timeout alone doesn't say whether the helm is still working.
                Outcome::Refused(refusal)
                    if refusal.status == CARRIES_ON
                        && (request.is_none() || refusal.has(HelmMarker::RemovalContinues)) =>
                {
                    if let Some(attempt) = attempt {
                        attempt.succeeded(cx);
                    }
                    if let Some(request) = request {
                        status::removal_continues(
                            host,
                            request,
                            Work::RemoveHost,
                            refusal.words.clone(),
                            cx,
                        );
                        return;
                    }
                    true
                }
                // Shown inside the question, which is still up: it closes mid-attempt only when its host is gone, and
                // then no row draws the record either, or on a reset, which runs no completion. Without a question the
                // refusal dialog shows it and drops the record itself, or the record stays as the report.
                Outcome::Refused(refusal) => {
                    let mut layer = question;
                    let reported = match attempt {
                        Some(attempt) => {
                            let offers = may_offer
                                && refusal.has(HelmMarker::TensorlakeForget)
                                && !focus::has_moved_on(&origin.mark, cx);
                            if offers {
                                // Closing gives focus back first, in its own deferred update, and the new question
                                // remembers what holds focus as it opens, so it has to come after that.
                                attempt.succeeded(cx);
                                let reason = refusal.words.clone();
                                cx.defer(move |cx| {
                                    let _ = origin.window.update(cx, |_, window, cx| {
                                        ask_forget(host, &reason, &origin.mark, window, cx);
                                    });
                                });
                            } else {
                                attempt.failed(refused_line(&refusal.words), cx);
                            }
                            true
                        }
                        None => {
                            layer = refusal::show_and_forget(
                                host,
                                "Remove host",
                                refusal,
                                &refused_key,
                                &origin.mark,
                                origin.window,
                                cx,
                            );
                            if layer.is_none() {
                                status::announce(About::Host(host), cx);
                            }
                            false
                        }
                    };
                    if refusal.has(HelmMarker::CheckForgetHost) {
                        forget::check_after_refusal(host, origin, layer, cx);
                    }
                    reported
                }
                Outcome::Done(_) | Outcome::Accepted(_) => {
                    if let Some(attempt) = attempt {
                        attempt.succeeded(cx);
                    }
                    false
                }
            };
            // Dropped from the store's record so the row does not report the same answer a second time.
            if reported_elsewhere && let Some(operations) = session::current_operations(cx) {
                operations.update(cx, |operations, cx| operations.forget(&refused_key, cx));
            }
        })
    });
    match started {
        Ok(()) => {
            show(cx, |lines| lines.not_started = None);
            true
        }
        Err(NotStarted::Busy(_)) => {
            not_started(removal, Refusal::Busy, attempt.take(), cx);
            false
        }
        // A reset retired the store: the generic connection-lost notice is the report, and the reset closes the
        // question.
        Err(not_started) => {
            tracing::debug!(?not_started, "host removal not sent");
            false
        }
    }
}

/// What the confirmation shows under its body when the helm refuses the removal: the old dialog's "Farhelm refused
/// this action", led into the helm's own words, which may quote host values.
fn refused_line(words: &HostText) -> HostSentence {
    HostSentence::new("host-remove-refused")
        .text(REFUSED_LEAD_IN)
        .host_lines(words)
}

/// The old dialog's refusal summary, which here leads the reason since the question's summary is frozen as it opened.
const REFUSED_LEAD_IN: &str = "Couldn't remove this host: ";

/// Turn on "Remove hosts without asking" for the permanent answer: only its field of the preference row, under the
/// row's key, as Settings' switch saves it. Not retried. A refusal shows on the Hosts panel's line, and in a window
/// notice while Hosts is closed (the module docs), and so does the operation store's refusal to start it while another
/// save is in flight under the preference row's key: Settings' switches, the template editor, ntfy's form, the checkout
/// field and the setup confirmation's own permanent answer all save there, and their work outlives the views that
/// started it, so one can still be in flight while this question is open.
fn stop_asking(cx: &mut App) {
    use super::PermanentAnswer;

    super::save_permanent_answer(
        super::HostQuestion::Remove,
        |answer, cx| {
            let line = match answer {
                PermanentAnswer::Admitted => None,
                PermanentAnswer::Busy => Some(stop_asking_line().text(Refused::WORDS)),
                PermanentAnswer::Refused(words) => Some(stop_asking_line().host(&words)),
            };
            let store = super::current_operations_id(cx);
            show(cx, |lines| lines.stop_asking = store.zip(line));
        },
        cx,
    );
}

/// The start of the panel's line about the permanent answer's preference, under its own id.
fn stop_asking_line() -> HostSentence {
    HostSentence::new("hosts-remove-stop-asking-error").text("Remove hosts without asking: ")
}

// ---- The body ------------------------------------------------------------------------------------------------------

/// The confirmation's body (`.host-settings-body` of the old `HostRemoveDialog`): the host's destination in the
/// monospace face, then what removing does, both at the old dialog's 16 pixels, which the prompt's lines (at the dialog
/// frame's 12) cannot give. Built once from the frozen [`Removal`], so it shows the destination the question was asked
/// about.
struct RemoveBody {
    destination: HostText,
    /// What removing does: forgetting the host, or for a machine Farhelm deletes, its name and what goes with it.
    explanation: HostSentence,
    /// Checking, then the names from a single read. Absent for SSH, Forget and unreadable or empty lists.
    sessions: Option<HostSentence>,
}

impl Render for RemoveBody {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        div()
            .flex()
            .flex_col()
            .gap(px(BODY_GAP))
            .text_size(px(BODY_TEXT))
            .child(
                // `.host-settings-value.host-dialog-destination`: the ordinary ink, wrapping anywhere.
                div()
                    .child(HostSentence::new("host-remove-destination").host(&self.destination))
                    .my(px(DESTINATION_MARGIN))
                    .font_family(assets::TERMINAL_FONT)
                    .text_color(theme::color(palette.fg_0)),
            )
            .child(
                // `.host-remove-explanation`: the quiet ink at a line height of 1.45.
                div()
                    .line_height(px(EXPLANATION_LINE))
                    .text_color(theme::color(palette.fg_1))
                    .child(self.explanation.clone()),
            )
            .children(self.sessions.clone().map(|line| {
                div()
                    .line_height(px(EXPLANATION_LINE))
                    .text_color(theme::color(palette.fg_1))
                    .child(line)
            }))
    }
}

// ---- Removals not started, and the Hosts panel's line ---------------------------------------------------------------

/// Why a Remove was not started.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    /// The host's key already has work in flight: the operation store refused the request.
    Busy,
    /// A session launch is in flight (the module docs).
    LaunchInFlight,
}

impl Refusal {
    /// What the line says after the host's name and its colon. A busy key gets "Not started: " and the operation
    /// store's shared reason ([`NotStarted::BUSY_REASON`]), which every area gives after a lead-in of its own, so a
    /// Remove the store refused reads like any other press it refused; the migration's orchestrator decided that split
    /// on 2026-11-14. A launch in flight keeps the old app's form for an action refused while another runs ("<action>:
    /// not started, another operation is in progress; try again", `list/lifecycle.rs` at the reference commit), naming
    /// the launch, as every host registry change does.
    fn words(self) -> String {
        match self {
            Refusal::Busy => format!("{BUSY_LEAD_IN}{}", NotStarted::BUSY_REASON),
            Refusal::LaunchInFlight => super::LAUNCH_IN_FLIGHT.to_owned(),
        }
    }
}

/// What a Remove refused for a busy host key did not do, ahead of the store's reason ([`Refusal::words`]).
const BUSY_LEAD_IN: &str = "Not started: ";

/// What the Hosts panel's line shows for removals: a Remove that was not started, and a refused permanent answer's
/// words. Each carries the entity id of the operation store current when it was recorded and shows only while that is
/// the current store: a reset drops everything that came from the helm (R-XC6EG), and a new store has a new id. The
/// panel redraws when it changes ([`observe_panel_lines`]). The Remove that was not started also keeps its host's id,
/// for the window notice that leads to it ([`has_line`]).
#[derive(Default)]
struct PanelLines {
    not_started: Option<RefusalLine>,
    stop_asking: Option<(EntityId, HostSentence)>,
}

impl Global for PanelLines {}

/// Change the panel's lines with `change`, the only way they change, so that no window notice outlives the line it
/// leads to ([`super::status::settle_notices`]).
fn show(cx: &mut App, change: impl FnOnce(&mut PanelLines)) {
    change(cx.default_global::<PanelLines>());
    status::settle_notices(cx);
}

/// Say that `removal` was not started, for `why`: inside the confirmation by failing its `attempt`, or, for a Remove
/// that asked nothing, on the panel's line, which is announced while Hosts is closed. Only the
/// panel's line changes when launches finish. The question retains its own refusal.
fn not_started(removal: &Removal, why: Refusal, attempt: Option<Attempt>, cx: &mut App) {
    let action = |id: &'static str| {
        HostSentence::new(SharedString::from(id))
            .text(format!("{} ", removal.label()))
            .host(&removal.name)
    };
    if let Some(attempt) = attempt {
        attempt.failed(
            action("host-remove-not-started").text(format!(": {}", why.words())),
            cx,
        );
        return;
    }
    let action = action("hosts-remove-not-started");
    let (line, during_launch) = match why {
        Refusal::Busy => (action.text(format!(": {}", why.words())), false),
        Refusal::LaunchInFlight => (action, true),
    };
    if let Some(line) = RefusalLine::new(About::Host(removal.host), line, during_launch, cx) {
        show(cx, |lines| lines.not_started = Some(line));
    }
}

/// The removal slot may name a different host than the one in the setup slot.
pub(super) fn update_line(event: LineEvent, cx: &mut App) {
    if let Some(line) = cx
        .try_global::<PanelLines>()
        .and_then(|lines| lines.not_started.as_ref())
        && let Some(change) = line.change(event, cx)
    {
        show(cx, |lines| change(&mut lines.not_started));
    }
}

/// Redraw the Hosts panel whenever its removal lines change, for as long as it keeps the subscription: the global
/// notifies no view by itself.
pub(super) fn observe_panel_lines(cx: &mut Context<super::HostsPanel>) -> Subscription {
    cx.observe_global::<PanelLines>(|_, cx| cx.notify())
}

/// The Hosts panel's removal lines, as sentences under their own ids: a Remove that was not started, and a refused
/// permanent answer while the preference it tried to turn on is still off. Each only while it came from the current UI
/// session's store. Empty when there is neither.
pub(super) fn panel_lines(cx: &App) -> Vec<HostSentence> {
    let Some(lines) = cx.try_global::<PanelLines>() else {
        return Vec::new();
    };
    let current = super::current_operations_id(cx);
    let not_started = lines
        .not_started
        .as_ref()
        .filter(|line| line.current(cx))
        .map(RefusalLine::sentence);
    let stop_asking = lines
        .stop_asking
        .as_ref()
        .filter(|(store, _)| Some(*store) == current && asks_first(cx))
        .map(|(_, line)| line.clone());
    not_started.into_iter().chain(stop_asking).collect()
}

/// Whether the panel's line says that a Remove of `about` was not started: what a window notice leads to, judged as
/// [`panel_lines`] judges the line.
pub(super) fn has_line(about: About, cx: &App) -> bool {
    cx.try_global::<PanelLines>()
        .and_then(|lines| lines.not_started.as_ref())
        .is_some_and(|line| line.current(cx) && line.about == about)
}
