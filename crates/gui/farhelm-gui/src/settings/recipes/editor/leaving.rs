//! Leaving the recipe editor, and deleting its recipe: the question "Save these changes before leaving?" that Back and
//! Cancel ask while the draft has unsaved changes (and that closing Add host asks for its embedded editor), and Delete
//! with its confirmation.
//!
//! R-H6N07 and R-TCEW9 (the recipe editor: "Leaving it with unsaved changes by its own Back or Cancel asks whether
//! to save, discard or keep editing. Closing Settings includes the recipe draft in the dialog's unsaved-changes
//! question. Delete asks for confirmation in the pinned footer"). Closing Settings is therefore not this module's
//! question: the Settings dialog asks one question about every unsaved draft and saves the recipe through the editor's
//! ordinary Save (`settings/editing.rs`). Ported from the old editor's leave and delete questions and its
//! `DialogCloseGuard` (`tensorlake/recipe_editor.rs` at reference commit `24bc0580`), with their words. Here's the TLDR
//! of its rules:
//!
//! - **The editor owns its leaving.** Back and Cancel call [`Editor::leave`] for a return to the list. Add host's
//!   dismissal hook calls [`Editor::dismissal`] for a close; Settings no longer does. Where a departure goes is the
//!   host's ([`super::Host`]): the section's ([`super::super::Recipes::depart`]), or Add host's.
//! - **Leaving opens over the host dialog.** Keep editing, Discard and Save stay visible even during a long edit. An
//!   unanswered inline Delete confirmation stays in the footer behind the question, and Keep editing returns to it.
//!   Only Save takes it away, once the save starts ([`Editor::started`]), because the newer answer wins (R-2805S).
//!   Settings' own close question and a custom agent's Delete follow the same rule. Discard leaves the editor, and the
//!   confirmation goes with it.
//! - **Save finishes the leave.** Save in the question saves as Save does, and the done answer completes the departure
//!   it was asked for; a refused save keeps the editor open with the helm's words, as any refused save does. Discard
//!   leaves at once. The question closes before its Save runs, so a local tunnel refusal can focus the input in
//!   the editor just as a press of the editor's own Save does.
//! - **Nothing leaves during the recipe's own save.** Back and Cancel are unavailable while a save or a delete is out, as in the
//!   old editor, and a close of Add host during a save stays and asks nothing (R-32JTB: waiting for the helm's round
//!   trip is accepted), as Add host's own dismissal does while it is busy. A closing Settings save can reach this
//!   recipe after Back asked. Discard then waits too, since the write can no longer be withdrawn. The question
//!   goes away with the editor on success (R-2805S). A close while a delete is out closes at once: the
//!   recipe is going, and the delete goes on as a save does. Both are recorded in
//!   `docs/gpui/parity/settings-and-hosts.md`, "Deviations".
//! - **Delete is the recipe's own work.** `DELETE /api/tensorlake/recipes/<name>` takes the recipe's key as
//!   [`Work::DeleteRecipe`]. A done answer closes the editor without a new read (R-6XCCZ). An immediate refusal
//!   stays in the editor and leaves the key, as a refused save does. The 504 that says cleanup carries on
//!   (R-4PAYJ) closes the editor too, and its words stay on the
//!   recipe's key, so the row says the deletion carries on until the push takes the recipe away, or, if the cleanup
//!   fails, says to delete it again to see why; the old app had no such bound and waited (decided by this area on
//!   2026-11-15, recorded in `docs/gpui/parity/settings-and-hosts.md`, "Deviations"). The status alone tells the two
//!   apart: the helm answers any cleanup failure of the timeout kind with a 504 too, so such a failure inside the
//!   bound also closes the editor, and the row then shows the helm's own words for it while the recipe stays listed.
//!   A recipe that hosts use is refused with the list of them, which the editor shows in place of words. The question
//!   already says how many hosts the app knows of, but leaves Delete available: that count can lag, and the helm's own
//!   check decides ([`super::users`]). If the editor closed before that answer came, the recipe's row names the hosts.
//!   An absent image from an unanswered capture has its own refusal marker. The editor asks again in the footer before
//!   letting the helm forget the capture, because the image may still appear afterwards. Tensorlake entries that no
//!   saved key can confirm as deleted have another marker, whose body lists them. That question names them all, and its
//!   answer sends the list back as the consent, which covers nothing else: if something new can't be confirmed, the
//!   question comes again (R-MSEN9, R-G6YCY). If both questions come up, the last request carries both answers. If the
//!   editor closed meanwhile, the recipe's row says in words what could not be confirmed and names Delete.
//! - **The words outlive the recipe on its key.** Once the recipe leaves the list its key keeps the 504's
//!   words, drawn under no row. Creating a recipe in the editor starts a Save on that key and clears the refusal.
//!   Import can bring the name back without that Save, so a possible configuration replacement clears settled
//!   recipe messages even for names that left the list while Settings was closed.

use farhelm_helm_client::Method;
use farhelm_proto::tensorlake::{ForgetEntries, RecordedEntry, UnconfirmedCleanup};
use gpui::{App, AppContext as _, Context, Window};

use super::{Editor, Problem, path, users};
use crate::components::{HoverHelp, Tier};
use crate::environment_ui::tensorlake_unconfirmed;
use crate::focus::Mark;
use crate::host_text::{HostText, Line};
use crate::layers::{Dismissal, Subject};
use crate::operations::{Command, HelmMarker, NotStarted, OpKey, Outcome, Refusal, Work};
use crate::prompt::{self, Answer, Question};
use crate::session;

/// The lead-in for a Delete confirmed while the recipe's key has other work in flight, before the store's shared reason,
/// which every area gives after a lead-in of its own (host removal's is "Not started: ").
const BUSY_LEAD_IN: &str = "Not deleted: ";

/// The helm's status for a delete whose cleanup did not finish within its reply bound and carries on.
const CARRIES_ON: u16 = 504;

/// Where leaving the editor goes: back to the list, or out of the hosting dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Departure {
    Back,
    Close,
}

/// What the user agreed to lose with a recipe, collected over the questions its Delete asked. A repeated Delete carries
/// all of it, since the helm keeps nothing between two requests.
#[derive(Clone, Default)]
pub(super) struct DeleteConsent {
    /// Container images whose capture got no answer.
    missing_captures: bool,
    /// The Tensorlake entries the last question named. They cover nothing else (R-MSEN9).
    tensorlake: Vec<RecordedEntry>,
}

/// Which of a recipe Delete's questions to ask.
pub(super) enum DeleteQuestion {
    /// Whether to delete the recipe at all.
    First,
    /// A container image may still finish saving.
    Captures,
    /// No saved key can confirm the deletion of these Tensorlake entries.
    Tensorlake(UnconfirmedCleanup),
}

impl DeleteQuestion {
    /// The question a refusal of the Delete leads to, or `None` for one that only has words to show.
    fn after(refusal: &Refusal, given: &DeleteConsent) -> Option<Self> {
        if let Some(cleanup) = unconfirmed(refusal) {
            Some(Self::Tensorlake(cleanup))
        } else if refusal.has(HelmMarker::RecipeCaptureConfirmation) && !given.missing_captures {
            Some(Self::Captures)
        } else {
            None
        }
    }
}

/// The entries a marked refusal lists. The marker decides, not the words, which could quote anything. A marked body
/// this build can't read is `None`, and nobody shows it: it is data, not words.
fn unconfirmed(refusal: &Refusal) -> Option<UnconfirmedCleanup> {
    if !refusal.has(HelmMarker::TensorlakeForget) {
        return None;
    }
    serde_json::from_str(refusal.words.raw())
        .inspect_err(|error| tracing::debug!(?error, "an unconfirmed cleanup could not be read"))
        .ok()
}

/// One answer's button.
fn answer(label: &'static str, help: &'static str, tier: Tier) -> Answer {
    Answer::new(label, HoverHelp::tooltip(help), tier)
}

impl Editor {
    /// Whether a save or a delete is out, when nothing may change the form or leave it.
    pub(super) fn busy(&self) -> bool {
        self.saving || self.deleting
    }

    /// Back or Cancel: return to the list, at once when nothing is unsaved, or else after the leave question. Nothing
    /// while a save or delete is out.
    pub(super) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        if self.dirty(cx) {
            self.ask_leave(Departure::Back, window, cx);
        } else {
            let mark = Mark::take(cx);
            self.depart(Departure::Back, &mark, Some(window), cx);
        }
    }

    /// Whether closing the hosting dialog now asks the leave question rather than closing: the form has unsaved
    /// changes and no delete is out (the module docs). The host asks before [`Editor::dismissal`], to show the editor
    /// first when it is hidden.
    pub(in crate::settings) fn asks_before_leaving(&self, cx: &App) -> bool {
        !self.deleting && self.dirty(cx)
    }

    /// Add host's header can discard the host draft behind a clean recipe. A pending save or
    /// a leave question keeps both drafts open on that same press.
    pub(crate) fn holds_dismissal(&self, cx: &App) -> bool {
        self.saving || self.asks_before_leaving(cx)
    }

    /// What the hosting dialog's dismissal hook answers for the editor (Escape and its close controls): stay, asking
    /// nothing, while a save is out; stay and ask the leave question when [`Editor::asks_before_leaving`]; and
    /// otherwise let the dialog close.
    pub(crate) fn dismissal(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Dismissal {
        if !self.holds_dismissal(cx) {
            return Dismissal::Close;
        }
        if !self.saving {
            self.ask_leave(Departure::Close, window, cx);
        }
        Dismissal::Stay
    }

    /// Go where `departure` leads, for the user's action at `mark`.
    fn depart(
        &mut self,
        departure: Departure,
        mark: &Mark,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        let id = cx.entity_id();
        match &self.host {
            super::Host::Recipes(parent) => {
                // A closing Save can reach Recipes after the user has moved on. Judge that from
                // the latest press asking to close, even if another form saved first.
                let press = self.save_receipt.close_press().unwrap_or(*mark);
                let _ = parent.update(cx, |parent, cx| {
                    parent.depart(id, departure, &press, window, cx)
                });
            }
            super::Host::AddHost(departed) => {
                departed(id, departure, self.saved.clone(), mark, window, cx)
            }
        }
    }

    /// A save the editor sent answered done: leave as the leave question's Save asked (`leaving`), or else back to the
    /// list, for the press at `mark` that sent it.
    pub(super) fn saved(&mut self, mark: &Mark, cx: &mut Context<Self>) {
        let (departure, mark) = self.leaving.take().unwrap_or((Departure::Back, *mark));
        self.depart(departure, &mark, None, cx);
    }

    /// A pending recipe save prevents leaving. A save on another Settings page only rules out answering Save
    /// until that page finishes, so the question can stay open across the reply.
    fn ask_leave(&mut self, departure: Departure, window: &mut Window, cx: &mut Context<Self>) {
        let mark = Mark::take(cx);
        let editor = cx.weak_entity();
        let confirm = answer("Save", "Save these changes, then go back", Tier::Primary)
            .disabled_while(move |cx| {
                editor
                    .upgrade()
                    .is_none_or(|editor| editor.read(cx).host.save_blocked(cx))
                    .then_some("Wait for Settings to finish saving.")
            });
        let mut question = Question::new("Save these changes before leaving?", confirm, departure)
            .cancel_answer(answer(
                "Keep editing",
                "Stay here with the unsaved changes",
                Tier::Neutral,
            ));
        // Freeze only the initial focus. The same question can outlive the page save.
        if self.host.save_blocked(cx) {
            question = question.starts_on_cancel();
        }
        let discard = cx.weak_entity();
        let saving = discard.clone();
        question = question.alternative(
            answer(
                "Discard",
                "Discard these changes and go back",
                Tier::Neutral,
            )
            .discard()
            .disabled_while(move |cx| {
                saving
                    .upgrade()
                    .is_some_and(|editor| editor.read(cx).saving)
                    .then_some("This recipe is being saved.")
            }),
            move |departure, window, cx| {
                let _ = discard.update(cx, |editor, cx| {
                    let mark = Mark::take(cx);
                    editor.depart(departure, &mark, Some(window), cx)
                });
            },
        );
        let save = cx.weak_entity();
        // An open inline Delete confirmation stays in the footer behind the question: Keep editing returns to it, and
        // only a Save that starts takes it away, in `Editor::started` (the module docs).
        prompt::ask(
            question,
            Some(Subject::of(&cx.entity())),
            &mark,
            move |departure, window, cx| {
                let _ = save.update(cx, |editor, cx| {
                    let mark = Mark::take(cx);
                    if editor.save_visible(&mark, window, cx) {
                        editor.leaving = Some((departure, mark));
                    }
                });
            },
            window,
            cx,
        );
    }

    /// Delete: ask the inline confirmation in the answers' place. Nothing for a recipe not
    /// saved yet, or while a save or delete is out.
    pub(super) fn ask_delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.saved.clone() else {
            return;
        };
        if self.busy() {
            return;
        }
        let mark = Mark::take(cx);
        self.ask_recipe_delete(
            name,
            DeleteQuestion::First,
            DeleteConsent::default(),
            &mark,
            window,
            cx,
        );
    }

    /// Every Delete question starts on Cancel. Only an answer to the second kind can authorize forgetting something
    /// that may still exist: a capture whose image is absent, or Tensorlake entries no saved key can confirm. `given`
    /// is what earlier questions of this Delete already settled, and goes out again with this answer's.
    pub(super) fn ask_recipe_delete(
        &mut self,
        name: String,
        asked: DeleteQuestion,
        mut given: DeleteConsent,
        mark: &Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A build may finish while the editor stays open, so the words warn about every place's cleanup whatever the
        // row showed: only Farhelm-built artifacts belong to the recipe, and containers can still keep its images in
        // use.
        let (words, confirm): (Line, Answer) = match asked {
            DeleteQuestion::Captures => {
                given.missing_captures = true;
                (
                    format!(
                        "Delete recipe {name} anyway? Farhelm couldn't confirm whether a container image finished \
                         saving, so an extra image may be left behind on a container host and need manual cleanup."
                    )
                    .into(),
                    answer(
                        "Delete anyway",
                        "Delete this recipe without waiting for the unfinished container image",
                        Tier::Danger,
                    ),
                )
            }
            DeleteQuestion::Tensorlake(cleanup) => {
                let words =
                    tensorlake_unconfirmed::forget_with_recipe("recipe-forget", &name, &cleanup);
                given.tensorlake = cleanup.entries;
                (
                    words.into(),
                    answer(
                        tensorlake_unconfirmed::FORGET_RECIPE,
                        tensorlake_unconfirmed::FORGET_RECIPE_HELP,
                        Tier::Danger,
                    ),
                )
            }
            DeleteQuestion::First => (
                format!(
                    "Delete recipe {name}? {}Any running builds will be cancelled, and snapshots and images built for \
                     this recipe will be deleted. If a container is still using an image, delete that container first.",
                    users::warning(&name, cx).map_or_else(String::new, |hosts| format!("{hosts} ")),
                )
                .into(),
                answer("Delete", "Delete this recipe", Tier::Danger),
            ),
        };
        // Starts on Cancel: deleting cancels the recipe's builds and deletes its snapshots and images, which only a
        // billed rebuild brings back. R-4PAGG names the Tensorlake question's start. No rule names the other two's;
        // they follow its start for deleting a disposable sandbox or container host, the nearest irreversible deletion
        // the spec names.
        let question = Question::new(words, confirm, name).starts_on_cancel();
        let editor = cx.weak_entity();
        let inline = prompt::ask_inline(
            question,
            mark,
            move |name, _, cx| {
                let _ = editor.update(cx, |editor, cx| editor.delete(name, given, cx));
            },
            window,
            cx,
        );
        self.delete_question = Some(inline);
        cx.notify();
    }

    /// The confirmed delete of the recipe `name` (the module docs), with everything its questions agreed to lose.
    fn delete(&mut self, name: String, given: DeleteConsent, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let path = path(Some(&name)).and_then(|path| {
            if given.missing_captures {
                path.with_query(&[("forget_missing_captures", "true")])
            } else {
                Ok(path)
            }
        });
        let path = match path {
            Ok(path) => path,
            Err(error) => {
                tracing::debug!(?error, "recipe delete not built");
                return;
            }
        };
        let Some(operations) = session::current_operations(cx) else {
            return;
        };
        let shown = format!("DELETE {}", path.as_str());
        // No body is a Delete without consent. The entries cannot fail to encode; if they ever did, the request would
        // go without the consent, and the helm would ask again.
        let body = (!given.tensorlake.is_empty())
            .then(|| ForgetEntries {
                forget: given.tensorlake.clone(),
            })
            .and_then(|consent| serde_json::to_value(consent).ok());
        let command = Command::new(Work::DeleteRecipe, Method::Delete, path, body, shown);
        let key = OpKey::recipe(&name);
        let settling = key.clone();
        let recipe = name.clone();
        let mark = Mark::take(cx);
        let editor = cx.weak_entity();
        let window = self.window;
        let started = operations.update(cx, |operations, cx| {
            operations.start(&key, command, cx, move |settled, cx| {
                let refusal = match &settled.outcome {
                    Outcome::Refused(refusal) if refusal.status != CARRIES_ON => refusal,
                    // Gone, or going: either way the editor has nothing left to edit. A deletion that carries on keeps
                    // its words on the key, where the row shows them until the recipe leaves the list.
                    Outcome::Done(_) | Outcome::Accepted(_) | Outcome::Refused(_) => {
                        let _ = editor.update(cx, |editor, cx| {
                            editor.set_deleting(false, cx);
                            editor.depart(Departure::Back, &mark, None, cx);
                        });
                        return;
                    }
                };
                let shown = if let Some(asked) = DeleteQuestion::after(refusal, &given) {
                    cx.update_window(window, |_, window, cx| {
                        editor
                            .update(cx, |editor, cx| {
                                editor.set_deleting(false, cx);
                                editor.ask_recipe_delete(name, asked, given, &mark, window, cx);
                            })
                            .is_ok()
                    })
                    .unwrap_or(false)
                } else {
                    editor
                        .update(cx, |editor, cx| {
                            editor.set_deleting(false, cx);
                            let draft = editor.draft(cx);
                            let problem = if refusal.has(HelmMarker::TensorlakeForget) {
                                Problem::Words(HostText::from_host(
                                    tensorlake_unconfirmed::recipe_kept_in_editor(&recipe),
                                ))
                            } else {
                                Problem::of(refusal)
                            };
                            editor.error = Some((problem, draft));
                            cx.notify();
                        })
                        .is_ok()
                };
                let Some(operations) = session::current_operations(cx) else {
                    return;
                };
                operations.update(cx, |operations, cx| {
                    if shown {
                        // Shown here, so it leaves the key the row's build shares, as a refused save does.
                        operations.forget(&settling, cx);
                    } else if let Some(hosts) = users::InUse::of(refusal) {
                        // The editor closed while the delete was out, so the row shows the refusal instead. The key
                        // holds the reply's body, which is data here rather than words.
                        let words = HostText::from_host(hosts.reason(&recipe));
                        operations.note_recipe_users(&settling, words, hosts.into_hosts(), cx);
                    } else if refusal.has(HelmMarker::TensorlakeForget) {
                        // The same for entries no key can confirm. Nothing may ask here, so the words lead to the
                        // recipe's Delete, which checks again and can.
                        let words = tensorlake_unconfirmed::recipe_kept_on_row(
                            &recipe,
                            unconfirmed(refusal).as_ref(),
                        );
                        operations.note(
                            &settling,
                            Work::DeleteRecipe,
                            HostText::from_host(words),
                            cx,
                        );
                    }
                });
            })
        });
        match started {
            Ok(()) => {
                self.error = None;
                self.set_deleting(true, cx);
            }
            // The key's other work is the row's build or rebuild, sent from the list before the editor opened. Said in
            // the error's place rather than on the busy line, whose words are Save's ("Not saved: …").
            Err(NotStarted::Busy(_)) => {
                let draft = self.draft(cx);
                self.fail(
                    format!("{BUSY_LEAD_IN}{}", NotStarted::BUSY_REASON),
                    draft,
                    cx,
                );
            }
            Err(not_started) => tracing::debug!(?not_started, "recipe not deleted"),
        }
        cx.notify();
    }

    /// Mark the delete out or settled, locking the form as a save does.
    fn set_deleting(&mut self, deleting: bool, cx: &mut App) {
        self.deleting = deleting;
        self.lock(cx);
    }
}
