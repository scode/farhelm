//! The SSH sign-in a container host's new address can need before it is saved (R-S6JK2, R-17698).
//!
//! While containers, leftovers or recipe images refer to a container host, the helm changes its address only after it
//! confirmed that the new one reaches the recorded machine and account. When SSH has to ask something for that (a new
//! host key, a password), the Destination save answers 202 with a pending sign-in and saves nothing. The question then
//! shows under the Destination field, and the save is sent once more after the sign-in succeeded. Here's the TLDR of
//! what the user can rely on:
//!
//! - **The address is unsaved, not being saved.** The field stays open and editable, closing the dialog asks about it
//!   as about any typed address, and switching sections keeps the field and its question (R-VJ0D4, R-48RSY).
//! - **Only the address the sign-in was for is ever saved.** Editing the field, its Cancel, Escape outside the question
//!   and Discard all end the sign-in ([`HostSettingsDialog::end_superseded_sign_in`] is the one place that decides), and
//!   so does the dialog closing. The helm's result is only a cue to send the save again, and the helm checks that
//!   request in full.
//! - **Escape in the question cancels the question alone.** It is the question's own Cancel, so the field stays open
//!   with the typed address (R-6E7NY, R-17698).
//! - **A close question holds the repeated save.** A sign-in that succeeds while the user is being asked whether to
//!   discard their changes waits for the answer: Keep editing sends the save, Discard drops it (R-2805S).
//! - **A launch still comes first.** The repeated save makes the launch check a first Save makes (R-9XYC5), since a
//!   launch may have started while the question waited.
//! - **No popover opens on its own for it.** The question also shows on the host's attention row, whose Answer opens the
//!   popover, and an answer in either place settles both. This dialog never registers the attempt with
//!   [`crate::sign_in`], which is what would let the popover take focus by itself.
//!
//! The wait holds the host's operation key, as every setup sign-in does ([`Waiting`]), so another save on this host
//! says that one is in progress. Only Remove, and the Forget that can follow it, pass the hold.

use std::rc::Rc;

use farhelm_proto::ui_channel::{HostView, SshQuestion};
use gpui::{
    AnyElement, AnyWindowHandle, AppContext as _, Context, Entity, InteractiveElement as _,
    IntoElement, ParentElement as _, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use super::{Field, HostSettingsDialog, help};
use crate::actions::Dismiss;
use crate::components::Role;
use crate::focus::{self, Mark};
use crate::host_text::HostText;
use crate::hosts::setup_sign_in::{self, Waiting};
use crate::operations::{OpKey, Work};
use crate::sign_in_form::{PrepareHandoff, SignInForm};
use crate::theme::Palette;
use crate::{layers, session};

/// The sign-in one Destination save waits for, and exactly what that save sent.
pub(super) struct SignIn {
    /// The helm's name for this attempt, which its question, its result and a cancel all carry.
    attempt: String,
    /// The address the sign-in is for and the field's edit revision when it was sent. The revision catches an edit that
    /// ended on the same text, and the text catches a pushed value, which moves no revision.
    address: String,
    revision: u64,
    /// The question shown under the field, by its id. `None` before the first one and between two.
    form: Option<(String, Entity<SignInForm>)>,
    /// Watches for the result and holds the host's operation key; dropping it lets the key go.
    waiting: Entity<Waiting>,
    /// The user's last action towards this save: their Save, then each answer sent from the field. Focus moves for the
    /// question and the save only while they have not moved on since (R-HJR7J).
    mark: Mark,
    /// The sign-in succeeded while the discard question was open; the repeated save waits for its answer.
    ready: bool,
}

impl HostSettingsDialog {
    /// Whether a Destination save waits for its sign-in: its Save then ignores presses, since the save goes out by
    /// itself.
    pub(super) fn signing_in(&self) -> bool {
        self.sign_in.is_some()
    }

    /// The helm answered a Destination save with the pending sign-in `attempt`. Hold the save until it finishes, and
    /// show its question under the field.
    pub(super) fn wait_for_sign_in(
        &mut self,
        attempt: String,
        mark: Mark,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        let dialog = cx.weak_entity();
        let waiting = Waiting::start(
            setup_sign_in::Caller::Dialog,
            attempt.clone(),
            OpKey::host(&HostView::key(self.host)),
            Work::Save,
            mark,
            {
                let attempt = attempt.clone();
                move |result, mark, cx| {
                    let _ = handle.update(cx, |_, window, cx| {
                        let _ = dialog.update(cx, |dialog, cx| {
                            dialog.signed_in(&attempt, result, mark, window, cx);
                        });
                    });
                }
            },
            cx,
        );
        let Some(waiting) = waiting else {
            // Other work took the host's key between the reply and here, or the connection to the helm was reset.
            setup_sign_in::cancel_draft(&attempt, cx);
            self.destination.refuse(HostText::from_host(
                "SSH sign-in could not continue. Save the address again.",
            ));
            cx.notify();
            return;
        };
        self.sign_in = Some(SignIn {
            attempt,
            address: self.destination.draft().value().clone(),
            revision: self.destination.edit_revision(),
            form: None,
            waiting,
            mark,
            ready: false,
        });
        // The question can already be in the store when the 202 arrives.
        let dialog = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = dialog.update(cx, |dialog, cx| dialog.show_question(window, cx));
            });
        });
        cx.notify();
    }

    /// Draw the question the attempt asks now, or none: a sign-in can ask several, one after the other.
    pub(super) fn show_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(store) = session::current_store(cx) else {
            return;
        };
        let Some(sign_in) = self.sign_in.as_mut() else {
            return;
        };
        let question = store
            .read(cx)
            .collections()
            .ordered::<SshQuestion>()
            .into_iter()
            .find(|question| question.attempt == sign_in.attempt)
            .cloned();
        if sign_in
            .form
            .as_ref()
            .is_some_and(|(_, form)| form.read(cx).expired(cx))
            || sign_in.form.as_ref().map(|(id, _)| id)
                == question.as_ref().map(|question| &question.id)
        {
            return;
        }
        let handoff = Self::hand_focus_on(&sign_in.attempt, &sign_in.waiting, cx);
        sign_in.form = question.map(|question| {
            let id = question.id.clone();
            let dialog = cx.weak_entity();
            let form = cx.new(|cx| {
                SignInForm::inline(question, handoff, dialog, Self::dismiss_expired, window, cx)
            });
            focus::focus_in_layer(&form.read(cx).first_stop(cx), &sign_in.mark, window, cx);
            (id, form)
        });
        cx.notify();
    }

    /// A dismissal belongs to the form the user saw, even if the attempt has since been replaced.
    fn dismiss_expired(&mut self, id: gpui::EntityId, cx: &mut Context<Self>) {
        if self
            .sign_in
            .as_ref()
            .and_then(|sign_in| sign_in.form.as_ref())
            .is_some_and(|(_, form)| form.entity_id() == id)
        {
            self.sign_in = None;
            cx.notify();
        }
    }

    /// What an answer sent from the form's field does once the helm took it: its press becomes the save's mark, and
    /// focus follows to the question that replaced it, if one already has. The question's reply and the next question
    /// arrive in either order, so both ends move focus.
    fn hand_focus_on(
        attempt: &str,
        waiting: &Entity<Waiting>,
        cx: &mut Context<Self>,
    ) -> PrepareHandoff {
        let (attempt, waiting, dialog) =
            (attempt.to_owned(), waiting.downgrade(), cx.weak_entity());
        Rc::new(move |mark, window, cx| {
            let (attempt, dialog) = (attempt.clone(), dialog.clone());
            let window = window.window_handle();
            let ready = waiting
                .upgrade()
                .map(|waiting| Waiting::answer_handoff(&waiting, mark, cx));
            Box::new(move |accepted, cx| {
                if let Some(ready) = ready {
                    ready(accepted, cx);
                }
                if !accepted {
                    return;
                }
                let _ = window.update(cx, |_, window, cx| {
                    let _ = dialog.update(cx, |dialog, cx| {
                        let Some(sign_in) = dialog
                            .sign_in
                            .as_mut()
                            .filter(|sign_in| sign_in.attempt == attempt)
                        else {
                            return;
                        };
                        sign_in.mark = mark;
                        if let Some((_, form)) = &sign_in.form {
                            let first = form.read(cx).first_stop(cx);
                            focus::focus_in_layer(&first, &mark, window, cx);
                        }
                    });
                });
            })
        })
    }

    /// The sign-in `attempt` finished. A failure (SSH's own words, or the user's cancel) shows as the field's refusal
    /// and saves nothing. After a success the same save goes out once more, unless the discard question is open: that
    /// question asks about this very address, so its answer decides.
    fn signed_in(
        &mut self,
        attempt: &str,
        result: Result<(), HostText>,
        mark: Mark,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.end_superseded_sign_in(cx);
        let asking = self
            .discard_question
            .is_some_and(|question| layers::is_open(question, window, cx));
        let Some(sign_in) = self
            .sign_in
            .as_mut()
            .filter(|sign_in| sign_in.attempt == attempt)
        else {
            return;
        };
        // Expiry leaves only a local notice. A late completion cannot resume this save.
        if sign_in
            .form
            .as_ref()
            .is_some_and(|(_, form)| form.read(cx).expired(cx))
        {
            return;
        }
        sign_in.mark = mark;
        match result {
            Ok(()) if asking => {
                sign_in.ready = true;
                sign_in.form = None;
            }
            Ok(()) => self.save_after_sign_in(window, cx),
            Err(reason) => {
                self.sign_in = None;
                self.destination.refuse(reason);
            }
        }
        cx.notify();
    }

    /// The discard question closed with the dialog still open. That is Keep editing, or a close that means the same
    /// ([`HostSettingsDialog::retire_question_under_a_save`]): its Discard ends the sign-in first, so nothing is left
    /// here to send.
    pub(super) fn question_closed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.end_superseded_sign_in(cx);
        if self.sign_in.as_ref().is_some_and(|sign_in| sign_in.ready) {
            self.save_after_sign_in(window, cx);
        }
    }

    /// Send the address the finished sign-in was for once more, for the user's own Save or last answer.
    fn save_after_sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sign_in) = self.sign_in.take() {
            self.send_field(Field::Destination, sign_in.mark, window, cx);
        }
    }

    /// End the sign-in once the open field no longer holds the address it was for: it was edited, or the field closed
    /// (Cancel, Escape). Every change to the dialog comes here (it watches itself), so no path has to remember to.
    pub(super) fn end_superseded_sign_in(&mut self, cx: &mut Context<Self>) {
        let current = |sign_in: &SignIn| {
            self.editing == Some(Field::Destination)
                && self.destination.edit_revision() == sign_in.revision
                && *self.destination.draft().value() == sign_in.address
        };
        if self
            .sign_in
            .as_ref()
            .is_some_and(|sign_in| !current(sign_in))
        {
            self.end_sign_in(cx);
            cx.notify();
        }
    }

    /// Drop the sign-in and tell the helm to stop asking if the attempt is live. The expired notice belongs
    /// only to this dialog. Closing the editor must not issue a second cancellation for it.
    ///
    /// NOTE: A 202 that arrives after the dialog closed is not cancelled from here. A close waits for a save that is
    /// out, so the dialog can go then only with its host, whose removal ends the sign-in in the helm, with its window or
    /// with the connection to the helm. In the last two the question runs out by itself and saves nothing.
    pub(super) fn end_sign_in(&mut self, cx: &mut gpui::App) {
        if let Some(sign_in) = self.sign_in.take()
            && !sign_in.ready
            && !sign_in
                .form
                .as_ref()
                .is_some_and(|(_, form)| form.read(cx).expired(cx))
        {
            setup_sign_in::cancel_draft(&sign_in.attempt, cx);
        }
    }

    /// The part under the Destination field while its save waits: the open question, or, before the first one and
    /// between two, a line saying that the address is being checked. Escape with focus in the question is taken here as
    /// its Cancel, so it never reaches the dialog's dismissal hook, which would close the field with the typed address
    /// (R-6E7NY).
    pub(super) fn sign_in_part(&self, palette: &Palette) -> Option<AnyElement> {
        let sign_in = self.sign_in.as_ref()?;
        let part = div()
            .id("host-settings-destination-sign-in")
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(6.));
        Some(match &sign_in.form {
            Some((_, form)) => part
                .on_action({
                    let form = form.clone();
                    move |_: &Dismiss, window, cx| {
                        form.update(cx, |form, cx| form.cancel(window, cx));
                    }
                })
                .role(Role::Group)
                .aria_label("Sign in to check the new address")
                .child("Sign in to check the new address")
                .child(help(
                    "Farhelm saves this address only after checking that it reaches the same machine and account.",
                    palette,
                ))
                .child(form.clone())
                .into_any_element(),
            None => part
                .role(Role::Status)
                .aria_label("Checking the new address…")
                .child(help("Checking the new address…", palette))
                .into_any_element(),
        })
    }

    /// The question drawn under the Destination field, for tests that answer it.
    #[cfg(test)]
    pub(crate) fn destination_question(&self) -> Option<&Entity<SignInForm>> {
        self.sign_in
            .as_ref()
            .and_then(|sign_in| sign_in.form.as_ref())
            .map(|(_, form)| form)
    }
}
