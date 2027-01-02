//! A plain Replace that the helm refused because the source's host asks before YOLO launches: the launcher's YOLO
//! question, drawn on the source's row or at the open session (its header or interrupted card), then the saved launch
//! with consent or a newly composed guarded replacement.
//!
//! R-1QBY8: the GUI answers that refusal with a prominent confirmation, "shown with the control or surface that started
//! the launch, scrolled into view", and R-V6G9Y: "a plain Replace's question, which arrives after its reply, takes
//! focus only if the user has not moved on" since answering Replace. The question itself (its words, its answers, the
//! permanent answer's host write) is the launcher's, asked through [`entry::ask_yolo_for_replace`]; what is kept here
//! is where it shows and what its answer sends. Here's the TLDR of the rules:
//!
//! - **When.** Only a refusal carrying [`HelmMarker::YoloConfirmation`] asks, never one read from its words, which the
//!   helm writes for the command line (`super::replace::settle_sent`). The store's record of that refusal is forgotten once
//!   the question is asked, since the question says it instead; any other refusal shows on the row as before
//!   ([`super::outcome`]). A refusal whose source the store no longer holds asks nothing and keeps the record.
//! - **Where.** The question has one place at a time, derived on every frame from where the Replace was asked
//!   ([`Surface`]) and what is on screen ([`shown`]). A question asked at the open session (its header or its recovery
//!   card) shows there, and on the source's row while the source is not the open session. One asked on the row shows
//!   under the row's lines, and at the open session instead while the source is open and the sidebar does not draw its
//!   row: a filter leaves the row out, its group is collapsed, or Hosts stands in the list's place. Otherwise it would
//!   refuse the open session's other actions with nothing on screen to answer. A row that is only scrolled away keeps
//!   its question, since scrolling brings it back. At the open session it is in the recovery card while that is drawn,
//!   and below the header's top row otherwise.
//!   One question per session, since a session has one Replace in flight at most; a later plain Replace of the session
//!   replaces it. The question is kept here rather than by the row or the header, because the reply settles from the
//!   operation store, with neither view at hand, and the virtualized row is rebuilt on every frame.
//! - **Focus and scrolling.** The question takes focus (on Cancel) only if the user has not moved on since answering
//!   Replace, and only then does the list scroll the row into view ([`take_reveal`]): the old app's arrival test had
//!   the question leave a user who went on to type into another terminal, and their sidebar's scroll position, alone.
//!   Answering returns focus to what held it when the question arrived, which is where the Replace question left it, or
//!   to the terminal when that control is no longer drawn, such as the menu button of a row a filter left out.
//! - **Moving.** A question that moves takes focus from no other control. An answer that holds focus keeps it, because
//!   every place draws the same prompt with the same focus handles. Back on its row, the row may be outside the list's
//!   view, where the list draws nothing and focus would be lost to the terminal, so that an Enter meant for Cancel
//!   reached the agent. So the list then scrolls the row into view first ([`reveal_again`]), and only when an answer
//!   holds focus (R-ZQ9X6).
//! - **The answer.** The one-off answer, or the permanent answer once its host write has succeeded, sends the same
//!   Replace again with `confirm_yolo` set: the source and the Delete guard the user's Replace question froze, on the
//!   session's own key, at most once per question. The guarded answer carries the same guard and source key with a
//!   guarded launch in the Replace-with body. All three answers keep a batch's eligibility check, even after
//!   the batch has cleared its marks.
//! - **It covers what the question showed, no more** (R-WCVME). If the source has left the listing, has another host
//!   or launch, or would lose local text without warning, nothing is sent and the session says so. The permanent answer
//!   checks before it writes the host's setting and again after, and the note then adds that the host no longer asks.
//!   A host change already in flight does not stop that write. It holds back only the Replace, and the session's line
//!   says both.
//!   Because the listing can lag behind the host, the first two answers also name the launch they approve, and the helm
//!   compares it with the host's own. Cancel starts nothing, so it is not checked.
//! - **After the answer.** Success opens the replacement under Replace's own rule, counting
//!   "moved on" from that answer's press rather than from the original Replace (`super::replace`).
//! - **While it is open** ([`open`]), the session's other lifecycle actions (Stop, Restart, Replace, Delete and Rename)
//!   and New terminal
//!   are refused and drawn unavailable, as for any open lifecycle confirmation (R-DEXZZ: an open lifecycle confirmation
//!   or a pending request refuses another lifecycle action; `super::menu::refused`). That also keeps the permanent
//!   answer's host write from meeting a second Replace of the session, and the answer's Replace from meeting a Stop or
//!   Delete on the session's key. Open is the prompt's own `Inline::is_open`, never whether an entry is kept here: a
//!   question dropped unanswered stays open for any clone.
//! - **One UI session, and pruned once closed.** The questions are kept with the UI session they were asked under and
//!   are neither drawn nor open under another; the next question asked after a reset, or the list's next frame, starts
//!   the map over. A reset drops the host write's reply, so a question in flight then would otherwise stay open,
//!   refusing its session's actions, for good. The prompt notifies the question store when an answer starts or
//!   settles. The store drops closed questions and wakes the chat and voice notice even when the row is offscreen.
//!
//! NOTE: A question about a session that is not open waits unseen while the sidebar does not draw its row, as any refusal
//! on that row would. Opening the session shows it.
//!
//! [`HelmMarker::YoloConfirmation`]: crate::operations::HelmMarker::YoloConfirmation

use std::collections::HashMap;
use std::rc::Rc;

use farhelm_proto::session_requests::CreateSessionBody;
use farhelm_proto::ui_channel::{HostView, SessionRow};
use farhelm_proto::{LaunchPermission, SessionLaunch};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Entity, Global, InteractiveElement as _,
    IntoElement, ParentElement as _, Styled as _, Window, div, px,
};

use crate::focus;
use crate::host_text::{HostSentence, HostText};
use crate::hosts::identity;
use crate::launcher::entry::{self, ReplaceActions, YoloAsk};
use crate::local_state;
use crate::operations::{OpKey, Work};
use crate::prompt::Inline;
use crate::session::{self, PerSession};

use super::replace::{self, YoloAnswer};
use crate::theme::{self, metrics};

/// How many frames the list keeps scrolling a row whose question took focus into view: the first frame draws the row
/// (it may have been scrolled away, and focus on a control not drawn in the next frame is lost), and the second
/// measures it with the question under it and scrolls again if the question's foot is out of view.
const REVEAL_FRAMES: u8 = 2;

/// Where a plain Replace was asked, which decides where its YOLO question shows ([`shown`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    /// The source's row, from its menu's Replace or a bulk Restart/Replace. The question moves to the open session's
    /// pane while the source is open and the sidebar does not draw its row.
    Row,
    /// The open session's header, from its Replace button.
    Header,
    /// The open session's interrupted card (`session_pane/card.rs`), from its Replace button. The card stands in the
    /// open session's pane as the header does, so its question shows where the header's would ([`shown`]): in the card
    /// while the card is drawn, below the top row once it is not (the session recovered meanwhile, or a shell tab is
    /// shown in the card's stead, R-S4T8H), and at the row while the session is not open.
    Card,
}

/// One session's YOLO question: where it shows, the question, and how many more frames the list scrolls its row into
/// view.
struct Asked {
    agent_instance: Option<String>,
    surface: Surface,
    question: Inline<YoloAsk>,
    /// Even a row scrolled offscreen must release the editor on cancellation.
    _changes: gpui::Subscription,
    reveal: u8,
}

/// The YOLO questions of one UI session, by the source session's key. An entity rather than plain state, so that the
/// row and the header, which read it while they draw, redraw when a question is asked (as the wait clocks in
/// [`super::outcome`] do).
pub(crate) struct Questions {
    _listing: session::ObservingCurrent,
    /// The questions by the source session's key, kept with the UI session they were asked under: reads under any
    /// other find nothing, and the next change under another starts the map over.
    asked: PerSession<HashMap<String, Asked>>,
}

/// Where the [`Questions`] are kept: a global, because the list and the header read the same ones.
#[derive(Default)]
struct Kept(Option<Entity<Questions>>);

impl Global for Kept {}

/// `key`'s question under the current UI session, if one was asked. Read through [`PerSession::read`], never
/// `current`, because the row and the header read this while they draw, with only `&App`.
fn asked<'a>(key: &str, cx: &'a App) -> Option<&'a Asked> {
    let questions = cx.try_global::<Kept>()?.0.as_ref()?.read(cx);
    questions.asked.read(cx)?.get(key)
}

/// A chat or a recording notice can start observing before the first Replace.
fn questions(cx: &mut App) -> Entity<Questions> {
    match cx.try_global::<Kept>().and_then(|kept| kept.0.clone()) {
        Some(questions) => questions,
        None => {
            let questions = cx.new(|cx| Questions {
                // A filtered row has no view to retire its question. Follow the
                // listing here so replacing the agent also releases its editor.
                _listing: session::observe_current(cx, |questions: &mut Questions, cx| {
                    let asked = questions.asked.current(cx);
                    let before = asked.len();
                    asked.retain(|key, old| {
                        !session::agent_changed(key, old.agent_instance.as_deref(), cx)
                    });
                    if asked.len() != before {
                        cx.notify();
                    }
                }),
                asked: PerSession::default(),
            });
            cx.set_global(Kept(Some(questions.clone())));
            questions
        }
    }
}

/// Controls that depend on a question without drawing it need both busy and closure notifications.
pub(crate) fn observe<V: 'static>(
    cx: &mut gpui::Context<V>,
    changed: impl Fn(&mut V, &mut gpui::Context<V>) + 'static,
) -> gpui::Subscription {
    let questions = questions(cx);
    cx.observe(&questions, move |view, _, cx| changed(view, cx))
}

/// The chat can show the question's Cancel even when the row is offscreen.
pub(crate) fn open_question<'a>(key: &str, cx: &'a App) -> Option<&'a Inline<YoloAsk>> {
    let question = &asked(key, cx)?.question;
    question.is_open(cx).then_some(question)
}

/// `key`'s question for drawing on `surface`, if it shows there (R-1QBY8). `row_listed` says whether the sidebar draws
/// `key`'s row, scrolled away or not: the pane asks the list ([`super::draws_row`]), and a row that is being drawn
/// passes `true`.
///
/// A question asked at the header or the card shows on the source's row while the source is not the open session, since
/// both are drawn only for the open session. One asked on the row shows in the open session's pane while the source is
/// open and its row is not listed. The header and the card are one place, that pane, which draws the question in the
/// card while it shows the card and below the top row otherwise, never both. So an open question shows in at most one
/// place, and in exactly one while its session is open. Only an open one shows, so a surface's spacing around it goes
/// with it.
pub(crate) fn shown(
    key: &str,
    surface: Surface,
    row_listed: bool,
    cx: &App,
) -> Option<Inline<YoloAsk>> {
    let asked = asked(key, cx)?;
    let open = local_state::selected(cx).as_deref() == Some(key);
    let here = match (asked.surface, surface) {
        (Surface::Row, Surface::Row) => true,
        (Surface::Row, Surface::Header | Surface::Card) => open && !row_listed,
        (Surface::Header | Surface::Card, Surface::Row) => !open,
        (Surface::Header | Surface::Card, Surface::Header | Surface::Card) => true,
    };
    (here && asked.question.is_open(cx)).then(|| asked.question.clone())
}

/// Whether `key`'s YOLO question is open under the current UI session: no answer has run (Cancel included), and the
/// permanent answer has not succeeded. While it is, the session's other lifecycle actions are refused (see the module
/// docs). Read from the prompt's own `Inline::is_open`, not from whether an entry is kept: entries go only once closed.
pub(crate) fn open(key: &str, cx: &App) -> bool {
    open_question(key, cx).is_some()
}

/// The key of a row whose question took focus and still needs scrolling into view, counting this frame against it.
/// The list calls it at the top of each frame and scrolls that row wholly into view; it asks for one more frame while
/// this returns a key. Nothing redraws for the count itself.
pub(super) fn take_reveal(cx: &mut App) -> Option<String> {
    let questions = cx.try_global::<Kept>()?.0.clone()?;
    questions.update(cx, |questions, cx| {
        // Under another UI session (or none) this starts the map over, which drops only questions no read could find,
        // so it finds nothing to reveal, as it should.
        let (key, asked) = questions
            .asked
            .current(cx)
            .iter_mut()
            // A question from the pane can now be on a row. The caller requesting the reveal knows where it
            // is drawn, whereas the original surface stays fixed for the lifetime of the question.
            .find(|(_, asked)| asked.reveal > 0)?;
        asked.reveal -= 1;
        Some(key.clone())
    })
}

/// Whether one of the answers of the question asked on `key`'s row holds focus now, wherever the question is drawn.
/// Only a question asked there can come back to the row from the open session's pane.
pub(super) fn row_question_holds_focus(key: &str, window: &Window, cx: &App) -> bool {
    asked(key, cx).is_some_and(|asked| asked.surface == Surface::Row)
        && question_holds_focus(key, window, cx)
}

/// Whether one of the answers of `key`'s question holds focus now, wherever it was asked and is drawn.
pub(super) fn question_holds_focus(key: &str, window: &Window, cx: &App) -> bool {
    asked(key, cx).is_some_and(|asked| {
        asked.question.is_open(cx)
            && window
                .focused(cx)
                .is_some_and(|focused| asked.question.owns(&focused, cx))
    })
}

/// Have [`take_reveal`] name `key`'s row again, as when its question first took focus. The list calls it while it
/// draws, when a question comes back from the pane or the list resets its scroll, so nothing is notified here.
pub(super) fn reveal_again(key: &str, cx: &mut App) {
    let Some(questions) = cx.try_global::<Kept>().and_then(|kept| kept.0.clone()) else {
        return;
    };
    questions.update(cx, |questions, cx| {
        if let Some(asked) = questions.asked.current(cx).get_mut(key) {
            asked.reveal = REVEAL_FRAMES;
        }
    });
}

/// A YOLO refusal asks the launcher's question where the original Replace was asked. Each answer carries `sent`
/// back to [`replace::send_after_yolo_question`] so even a Guarded answer keeps the original preconditions.
/// Return false to leave the refusal on the session if the window or the row is gone. The question needs the row's
/// host and a confirmed launch. Its Guarded answer would copy the listed agent settings into a new request.
pub(crate) fn ask(
    source: &str,
    sent: replace::Sent,
    window: AnyWindowHandle,
    cx: &mut App,
) -> bool {
    let (surface, mark) = (sent.surface, sent.mark);
    let Some(store) = session::current_store(cx) else {
        return false;
    };
    let collections = store.read(cx).collections();
    let Some(row) = collections.get::<SessionRow>(source) else {
        return false;
    };
    if row.info.agent_instance != sent.agent_instance
        || crate::permission::launch_dispute(&row.info).is_some()
    {
        return false;
    }
    let (host, launch) = (row.host, row.info.launch.clone());
    let host_view = collections.get::<HostView>(&HostView::key(host));
    let host_name = host_name(row, host_view);
    let expected_incarnation = host_view.map(|host| host.incarnation);
    let shown = Rc::new(ShownSource {
        agent_instance: sent.agent_instance.clone(),
        key: source.to_owned(),
        baseline: sent.baseline.clone(),
        host,
        host_name: host_name.clone(),
        launch,
    });
    // The launcher runs this at most once per question (`entry::ReplaceActions`'s contract), and the operation
    // store refuses a second start on the session's key while one is out, so nothing here counts the calls.
    let (sending, checking, telling) = (shown.clone(), shown.clone(), shown.clone());
    let actions = ReplaceActions {
        send: Rc::new(move |choice, mark, window: &mut Window, cx: &mut App| {
            let yolo_allowed_on = matches!(choice, entry::ReplaceAnswer::Permanent)
                .then(|| sending.host_name.clone());
            // A concurrent rename does not count as a change. It carries over to the replacement.
            let Some(row) = as_asked(&sending, cx) else {
                source_changed(&sending.key, yolo_allowed_on, cx);
                return;
            };
            let answer = match choice {
                entry::ReplaceAnswer::Once | entry::ReplaceAnswer::Permanent => {
                    YoloAnswer::AsShown {
                        launch: Box::new(sending.launch.clone()),
                        yolo_allowed_on,
                    }
                }
                entry::ReplaceAnswer::Guarded => {
                    let Some(guarded) = guarded_create(row, expected_incarnation) else {
                        return;
                    };
                    YoloAnswer::Guarded(Box::new(guarded))
                }
            };
            replace::send_after_yolo_question(
                &sending.key,
                sent.clone(),
                mark,
                answer,
                window.window_handle(),
                cx,
            );
        }),
        current: Rc::new(move |cx| as_asked(&checking, cx).is_some()),
        stale: Rc::new(move |setting_saved, cx| {
            let yolo_allowed_on = setting_saved.then(|| telling.host_name.clone());
            source_changed(&telling.key, yolo_allowed_on, cx);
        }),
    };
    let asked = window.update(cx, |_, window, cx| {
        entry::ask_yolo_for_replace(host, host_name, &shown.launch, &mark, actions, window, cx)
    });
    let Ok(question) = asked else {
        return false;
    };
    let reveal = if surface == Surface::Row && !focus::has_moved_on(&mark, cx) {
        REVEAL_FRAMES
    } else {
        0
    };
    questions(cx).update(cx, |questions, cx| {
        let changes = question.observe(cx, |questions, cx| {
            questions
                .asked
                .current(cx)
                .retain(|_, asked| asked.question.is_open(cx));
            cx.notify();
        });
        questions.asked.current(cx).insert(
            source.to_owned(),
            Asked {
                agent_instance: shown.agent_instance.clone(),
                surface,
                question,
                _changes: changes,
                reveal,
            },
        );
        cx.notify();
    });
    true
}

/// The source as its question shows it, which is what an answer covers.
struct ShownSource {
    agent_instance: Option<String>,
    key: String,
    baseline: Rc<crate::drafts::ReplacementLoss>,
    host: i64,
    host_name: HostSentence,
    launch: SessionLaunch,
}

/// The source's row, if the helm still lists the session on the host and with the launch that its question shows. A
/// filter that leaves the open session's row out does not count as a change, since the helm still carries that
/// session's entry (R-4J40Y). The one check behind every answer that starts a session (R-WCVME).
fn as_asked<'a>(shown: &ShownSource, cx: &'a App) -> Option<&'a SessionRow> {
    if crate::drafts::has_unwarned_replacement_loss(&shown.key, &shown.baseline, cx) {
        return None;
    }
    session::current_store(cx)?
        .read(cx)
        .collections()
        .get::<SessionRow>(&shown.key)
        // Even an identical stored launch no longer establishes what the user is agreeing to
        // if a conflicting reply has since arrived.
        .filter(|row| {
            row.host == shown.host
                && row.info.agent_instance == shown.agent_instance
                && row.info.launch == shown.launch
                && crate::permission::launch_dispute(&row.info).is_none()
        })
}

/// Say on the session `key` that an answer sent nothing because the session is not as its question showed it, and, if
/// the permanent answer had already saved it, that the host `yolo_allowed_on` now starts YOLO sessions without asking.
/// The line is kept for the session even while the window has no row to show it on, and shows if the row comes back.
pub(super) fn source_changed(key: &str, yolo_allowed_on: Option<HostSentence>, cx: &mut App) {
    let Some(operations) = session::current_operations(cx) else {
        return;
    };
    operations.update(cx, |operations, cx| {
        operations.note(
            &OpKey::session(key),
            Work::Replace,
            HostText::from_host(
                "This session changed, so nothing was replaced. Try Replace again.",
            ),
            cx,
        );
    });
    replace::say_yolo_allowed(key, yolo_allowed_on, cx);
}

/// Carry the source's current title and directory into a guarded replacement. Replace
/// with composes argv using current trust settings and enforces the original
/// host incarnation and Delete guard.
fn guarded_create(
    row: &SessionRow,
    expected_incarnation: Option<u64>,
) -> Option<CreateSessionBody> {
    let mut selection = row.info.launch.agent_selection()?.clone();
    selection.permissions = Some(LaunchPermission::Guarded);
    selection.permission_flags = None;
    selection.workspace_trust = None;
    selection.container = None;
    Some(CreateSessionBody {
        // A plain Replace, even after choosing guarded permissions, always starts a fresh conversation.
        goal_consent: None,
        host: Some(row.host),
        expected_incarnation,
        cwd: row.info.cwd.clone(),
        expected_cwd: None,
        title: Some(row.info.title.clone()),
        launch: Some(selection),
        command: None,
        prompt: None,
        conversation: None,
        confirm_yolo: false,
        github_checkout: None,
    })
}

/// Freeze the registry name with its environment label for both the question and any later notice about the saved
/// setting. If the registry has no entry yet, the row can still name the host.
fn host_name(row: &SessionRow, host: Option<&HostView>) -> HostSentence {
    let id = "replace-yolo-host";
    match host {
        Some(host) => identity::full_name(id, host),
        None if row.host_name.is_empty() => {
            HostSentence::new(id).host(&HostText::from_host("this host"))
        }
        None => HostSentence::new(id).host(&identity::named(&row.host_name, false)),
    }
}

// ---- Drawing ---------------------------------------------------------------------------------------------------------

/// `key`'s question under its row's lines, inset from the row's sides as the row's other lines are and 8 pixels from
/// what is above and below it, as the old `.yolo-confirmation`'s margin was. It sits on the window's ground rather than
/// on the row's fill: on the selected row's accent fill the question's red wash and ordinary ink would lose their
/// contrast. `None` while the row has no open question, so the spacing goes when the question closes.
///
/// The list keeps drawing a scrolled-away row that holds focus, so its answers go on taking keys. Enter or Space on one
/// wholly out of view then only brings it back (R-G9KB0). The prompt can't see to that itself here, because only the
/// list can scroll its rows (R-7XZJY). The list's check is weaker than the prompt's: any part of an answer in view is
/// enough here, a difference the maintainer accepted (R-930QX).
pub(super) fn row_question(key: &str, cx: &App) -> Option<impl IntoElement> {
    // The list is drawing this row, so the row is listed.
    let question = shown(key, Surface::Row, true, cx)?;
    let key = key.to_owned();
    Some(
        div()
            .py(px(8.))
            .px(px(14.))
            .capture_key_down(super::reveal_before_activation(key))
            .child(
                div()
                    .bg(theme::color(theme::palette(cx).bg_0))
                    .rounded(metrics::RADIUS_MD)
                    .child(question),
            ),
    )
}

/// `key`'s question for the open session's header, below its top row, inset from the sides as the header's refusal
/// line is and 8 pixels from what is above and below it (the old `.yolo-confirmation`'s margin). `None` while the
/// session has no open question that shows in its pane ([`shown`], with the same `row_listed`).
pub(crate) fn header_question(key: &str, row_listed: bool, cx: &App) -> Option<AnyElement> {
    let question = shown(key, Surface::Header, row_listed, cx)?;
    Some(
        div()
            .py(px(8.))
            .px(px(10.))
            .child(question)
            .into_any_element(),
    )
}
