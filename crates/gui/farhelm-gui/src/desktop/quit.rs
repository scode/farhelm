//! User exits have to be intercepted while the main window still owns its drafts. A platform close can be
//! vetoed only synchronously, whereas the answer comes in a later frame. Veto it and finish through Quit after
//! consent. The host's unattended shutdown and the cleanup after an actual close stay independent of this check.

use farhelm_proto::ui_channel::SessionRow;
use gpui::{App, Window};

use super::{QuitWhenClosed, updates};
use crate::components::{HoverHelp, Tier};
use crate::focus::Mark;
use crate::host_text::{HostSentence, HostText};
use crate::launcher::launch;
use crate::prompt::{self, Answer, Question};
use crate::{drafts, layers, session};

/// The main window owns the question even when Quit came from the notices window. As with other menu
/// commands, the caller defers this until after GPUI releases the window dispatching the action.
pub(super) fn from_menu(cx: &mut App) {
    let Some(main) = cx.try_global::<QuitWhenClosed>().map(|state| state.main) else {
        // Startup has no main window yet and no drafts.
        cx.quit();
        return;
    };
    let _ = main.update(cx, |_, window, cx| {
        if should_close(window, cx) {
            finish(cx);
        } else if !window.is_window_active() {
            window.activate_window();
        }
    });
}

/// Both native and client-drawn close buttons need the same synchronous answer. A secondary window
/// holds no draft and closing it never quits the app.
pub(super) fn should_close(window: &mut Window, cx: &mut App) -> bool {
    if !cx
        .try_global::<QuitWhenClosed>()
        .is_some_and(|state| state.main.window_id() == window.window_handle().window_id())
    {
        return true;
    }
    may_leave(Exit::Quit, window, cx)
}

/// An update that disappeared while the menu or confirmation was open must never become an ordinary quit.
pub(super) fn restart(window: &mut Window, cx: &mut App) {
    if ready(cx) && may_leave(Exit::Restart, window, cx) {
        updates::restart_with(finish, cx);
    }
}

/// A withdrawal warning can be about the running release. The menu's readiness flag
/// already excludes a withdrawn replacement.
fn ready(cx: &App) -> bool {
    updates::readout(cx).is_some_and(|status| status.update_ready)
}

/// The ordinary quit path, also injectable on the simulated platform where a real quit has no effect.
pub(super) fn finish(cx: &mut App) {
    if let Some(state) = cx.try_global::<QuitWhenClosed>() {
        (state.quit.clone())(cx);
    } else {
        cx.quit();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Exit {
    Quit,
    Restart,
}

/// Count first messages separately from sessions. A launch can finish while the question is open and
/// hand its message to a session. Keep identities and status for that comparison, never the user's input.
#[derive(Clone, PartialEq, Eq)]
struct Loss {
    sessions: Vec<Affected>,
    launcher: launch::LauncherLoss,
}

#[derive(Clone, PartialEq, Eq)]
struct Affected {
    key: String,
    title: Option<HostText>,
    host: Option<HostText>,
}

impl Loss {
    /// Freeze the names with the question. Even a rename while it is open has to
    /// reword it and wait for the new frame. Only the full key identifies the input.
    fn current(cx: &App) -> Self {
        let store = session::current_store(cx);
        let collections = store.as_ref().map(|store| store.read(cx).collections());
        let sessions = drafts::unfinished(cx)
            .into_iter()
            .filter_map(|key| {
                let row = collections.and_then(|rows| rows.get::<SessionRow>(&key));
                if row.is_none()
                    && (crate::session_list::delete::recorded_gone(&key, cx)
                        || crate::session_list::delete::named_omission(cx) == Some(&key))
                {
                    return None;
                }
                let label = row
                    .zip(collections)
                    .map(|(row, rows)| drafts::ExitLabel::from_row(row, rows))
                    .or_else(|| drafts::hidden_label(&key, cx));
                let host = label
                    .as_ref()
                    .zip(collections)
                    .and_then(|(label, rows)| label.host_name(rows));
                Some(Affected {
                    key,
                    title: label
                        .map(|label| label.title)
                        .filter(|title| !title.raw().is_empty()),
                    host: host.filter(|host| !host.raw().is_empty()),
                })
            })
            .collect();
        Self {
            sessions,
            launcher: launch::exit_loss(cx),
        }
    }

    fn empty(&self) -> bool {
        self.sessions.is_empty() && self.launcher.is_empty()
    }

    /// Recheck at the press as well as on notifications. Even a change from pending to returned with the
    /// same count needs a fresh press once the new words are on screen.
    fn question(self, exit: Exit) -> Question<Self> {
        let (title, label, help) = match (exit, self.empty()) {
            (Exit::Quit, true) => (
                "Quit Farhelm?",
                "Quit",
                "Quit Farhelm. Sessions keep running.",
            ),
            (Exit::Restart, true) => (
                "Restart Farhelm?",
                "Restart to update",
                "Reopen Farhelm on the new version",
            ),
            (Exit::Quit, false) => (
                "Discard unfinished messages and quit?",
                "Discard and quit",
                "Quit Farhelm and discard these unfinished messages",
            ),
            (Exit::Restart, false) => (
                "Discard unfinished messages and restart?",
                "Discard and restart",
                "Restart Farhelm to update and discard these unfinished messages",
            ),
        };
        let tier = if self.empty() {
            Tier::Primary
        } else {
            Tier::Danger
        };
        let answer = Answer::new(label, HoverHelp::tooltip(help), tier).disabled_while(move |cx| {
            (exit == Exit::Restart && !ready(cx))
                .then_some("This update is no longer ready. Cancel and check the version at the top of the sidebar for details.")
        });
        let mut question = Question::new(title, answer, self.clone())
            .starts_on_cancel()
            .keeps_focus_on_empty_click()
            .scroll_stop("Unfinished messages")
            .refresh_on_change(move |shown, cx| {
                let now = Self::current(cx);
                (now != *shown).then(|| now.question(exit))
            });
        if self.empty() {
            return question.line("There are no longer any unfinished messages.");
        }
        if !self.launcher.is_empty() {
            question = self.launcher_warning(question);
        }
        if !self.sessions.is_empty() {
            question = question.line("Sessions keep running. You'll lose drafts, partial answers to agent questions, and the only copies of failed or unconfirmed messages in these sessions. Cancel to copy or finish them first.");
        }
        for target in &self.sessions {
            let mut line = HostSentence::new(format!("unfinished-session-{}", target.key));
            if let Some(title) = &target.title {
                line = line.host(title).text(" · ");
            }
            if let Some(host) = &target.host {
                line = line.host(host).text(" · ");
            }
            question = question.line(line.host(&HostText::identity(target.key.as_str())));
        }
        question
    }

    /// Give each location its own recovery instructions (R-WP6AH). Keep the wait separate
    /// so the Copy advice only refers to earlier launches.
    fn launcher_warning(&self, mut question: Question<Self>) -> Question<Self> {
        let messages = &self.launcher;
        let total =
            messages.open() + messages.pending() + messages.returned() + messages.unidentified();
        question = question.line(if total == 1 {
            "The session launcher holds 1 first message.".to_owned()
        } else {
            format!("The session launcher holds {total} first messages.")
        });
        if messages.pending() != 0 {
            let waiting = if total == 1 {
                "Farhelm is still waiting for the launch result."
            } else {
                "Farhelm is still waiting for the launch result for 1 of these messages."
            };
            question = question.line(format!("{waiting} Cancel to wait for it."));
        }
        if messages.open() != 0 {
            question = question.line("Cancel and check Initial prompt in the open session launcher. If the field is hidden, switch to the Agent tab and choose an agent that supports it.");
        }
        if messages.returned() != 0 {
            question = question.line("Cancel and choose Open launcher on the launch notice. If you dismissed it, wait for any pending launch to finish. Reopen New session or choose Clone or Replace with… on the original session.");
        }
        if messages.unidentified() != 0 {
            question = question
                .line("Cancel and open New session once any pending launch finishes. Use Copy first message there to recover a message from an earlier launch.");
        }
        question
    }
}

/// Repeated close gestures cannot stack questions, bypass one already open or change the requested action.
fn may_leave(exit: Exit, window: &mut Window, cx: &mut App) -> bool {
    if cx
        .try_global::<QuitWhenClosed>()
        .and_then(|state| state.question)
        .is_some_and(|id| layers::is_open(id, window, cx))
    {
        return false;
    }
    let loss = Loss::current(cx);
    if loss.empty() {
        return true;
    }
    if exit == Exit::Quit {
        crate::focus::note_exit_request(cx);
    }
    let ui = session::current_ui_session(cx);
    // A launch reply can return a draft or move its recovery copy to a session without a store push.
    let question = prompt::ask_fallible(
        loss.question(exit).refresh_also_on(launch::slot(cx)),
        None,
        &Mark::take(cx),
        move |_, attempt, _, cx| {
            if session::current_ui_session(cx) != ui {
                // This question belonged to an earlier connection. Dismiss it without acting.
                attempt.succeeded(cx);
                return;
            }
            match exit {
                Exit::Quit => {
                    attempt.succeeded(cx);
                    finish(cx);
                }
                Exit::Restart => {
                    if ready(cx) && updates::restart_with(finish, cx) {
                        attempt.succeeded(cx);
                    } else {
                        attempt.failed(
                            "Farhelm couldn't restart to update. Cancel and check the version at the top of the sidebar for details.",
                            cx,
                        );
                    }
                }
            }
        },
        window,
        cx,
    );
    // The dialog under the question can close when its own work ends, such as a finished export.
    if let Some(id) = question {
        layers::outlives_parent(id, window, cx);
    }
    if cx.has_global::<QuitWhenClosed>() {
        cx.global_mut::<QuitWhenClosed>().question = question;
    }
    false
}
