//! One SSH question's form, shared by the attention popover, Add host and the Destination field in Host settings. It also
//! shows the two notices that take no answer: a security-key touch and Tailscale's browser check.

use std::cell::Cell;
use std::rc::Rc;

use farhelm_proto::ui_channel::{ApiPath, Method, SshQuestion};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    App, Context, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role, StatefulInteractiveElement as _, Styled as _, Subscription, Window, div, px,
};
use serde_json::json;

use crate::components::{Button, HoverHelp, TextInput, TextInputEvent, TextInputState, Tier};
use crate::focus::{self, Mark};
use crate::host_text::{self, HostSentence, HostText};
use crate::theme::{self, metrics};

/// Capture a possible focus handoff while the answer still owns its field. The receipt can arrive after the
/// collection removes the form, so the callback belongs to the command.
pub(crate) type PrepareHandoff = Rc<dyn Fn(Mark, &Window, &App) -> Handoff>;

pub(crate) type Handoff = Box<dyn FnOnce(bool, &mut App)>;

/// A pending question owns one editor. When the helm expires it, only the local notice and its focus stop
/// survive. A late receipt cannot restore the editor or transfer focus to the next question.
pub(crate) struct SignInForm {
    question: SshQuestion,
    field: Option<TextInputState>,
    answer_row: FocusHandle,
    cancel: FocusHandle,
    show: bool,
    sending: bool,
    problem: Option<HostText>,
    prepare_handoff: PrepareHandoff,
    _input: Option<Subscription>,
    timed_out: Rc<Cell<bool>>,
    _removal: Option<Subscription>,
    expired: Option<FocusHandle>,
    dismiss: Dismiss,
    session: Option<gpui::EntityId>,
}

type Dismiss = Box<dyn Fn(&mut Window, &mut App)>;

impl SignInForm {
    /// Both inline owners can already be updating when Escape reaches the form. Wait for that update to finish
    /// and identify the exact form so a queued dismissal cannot cancel a newer attempt.
    pub(crate) fn inline<T: 'static>(
        question: SshQuestion,
        handoff: PrepareHandoff,
        owner: gpui::WeakEntity<T>,
        dismiss: fn(&mut T, gpui::EntityId, &mut Context<T>),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let id = cx.entity_id();

        Self::new(
            question,
            handoff,
            move |_, cx| {
                let owner = owner.clone();

                cx.defer(move |cx| {
                    let _ = owner.update(cx, |owner, cx| dismiss(owner, id, cx));
                });
            },
            window,
            cx,
        )
    }

    pub(crate) fn new(
        question: SshQuestion,
        prepare_handoff: PrepareHandoff,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = (!question.notice).then(|| TextInputState::new_masked(window, cx));
        let input = field.as_ref().map(|field| {
            field.subscribe(window, cx, |this, event, window, cx| {
                match event {
                    // The inline owner's header can cancel the answer too. Both need to
                    // redraw when typing or erasing changes what Cancel would lose.
                    TextInputEvent::Changed => cx.notify(),
                    TextInputEvent::Submitted { held: false } => this.submit(false, window, cx),
                    TextInputEvent::Submitted { held: true } => {}
                }
            })
        });
        // A clock adjustment can put the display timestamp on either side of a successful answer. Only
        // the helm knows which event retired the ID. Observe the store even when the editor is off screen.
        let store = crate::session::current_store(cx).filter(|_| field.is_some());
        let timed_out = store
            .as_ref()
            .map(|store| store.update(cx, |store, _| store.ssh_expiry(&question.id)))
            .unwrap_or_default();
        let removal = store.map(|store| {
            let handle = window.window_handle();
            cx.observe(&store, move |form: &mut Self, _, cx| {
                if form.field.is_some() && form.expired(cx) {
                    let _ = handle.update(cx, |_, window, app| form.expire(window, app));
                    cx.notify();
                }
            })
        });
        Self {
            question,
            field,
            answer_row: cx.focus_handle(),
            cancel: cx.focus_handle().tab_stop(true),
            show: false,
            sending: false,
            problem: None,
            prepare_handoff,
            _input: input,
            timed_out,
            _removal: removal,
            expired: None,
            dismiss: Box::new(dismiss),
            session: crate::session::current_ui_session(cx),
        }
    }

    /// The local notice survives later collection changes, but never a reset of the UI session.
    pub(crate) fn expired(&self, cx: &App) -> bool {
        self.timed_out.get() && self.session == crate::session::current_ui_session(cx)
    }

    /// Transfer only the keyboard stop to the message. In particular, a final Enter typed with the password must
    /// neither press Dismiss nor reach a terminal. Clear the old editor even if the previous frame still holds it.
    fn expire(&mut self, window: &mut Window, cx: &mut App) {
        let Some(field) = self.field.take() else {
            return;
        };
        self._input = None;
        let stop = field.focus_handle(cx).tab_stop(true);
        focus::recover_in_layer_to(&stop, &Mark::take(cx), window, cx);
        self.expired = Some(stop);
        field.set_text("", window, cx);
        field.set_read_only(true, cx);
        self.problem = None;
    }

    /// A question starts in its answer field. A notice starts on Cancel, also when it has a link to open: opening one a
    /// host sent is never the key press that happens to come next (R-DJG9G).
    pub(crate) fn first_stop(&self, cx: &App) -> FocusHandle {
        if let Some(stop) = &self.expired {
            return stop.clone();
        }
        self.field
            .as_ref()
            .map_or_else(|| self.cancel.clone(), |field| field.focus_handle(cx))
    }

    /// Whether cancelling this question would erase typing. Even spaces can be part of the answer.
    pub(crate) fn has_answer(&self, cx: &App) -> bool {
        self.field
            .as_ref()
            .is_some_and(|field| !field.text(cx).is_empty())
    }

    /// Escape and the button cancel a pending question by ID. Dismissing a timeout changes only the local view.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.expired.is_some() {
            (self.dismiss)(window, cx);
            return;
        }
        self.submit(true, window, cx);
    }

    fn reveal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = &self.field else {
            return;
        };
        self.show = !self.show;
        field.set_masked(!self.show, window, cx);
        cx.notify();
    }

    /// Use the exact reply id, even if the host asked something else before the click reached the helm.
    fn submit(&mut self, cancel: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.expired(cx) {
            return;
        }
        if self.sending
            || self.session.is_none()
            || self.session != crate::session::current_ui_session(cx)
        {
            return;
        }
        let Ok(path) = ApiPath::api(&["ssh-questions", &self.question.id]) else {
            self.problem = Some(HostText::from_host(
                "Couldn't send a reply for this SSH prompt.",
            ));
            cx.notify();
            return;
        };
        let mut carry_focus = false;
        let body = if cancel {
            json!({ "action": "cancel" })
        } else {
            let Some(field) = &self.field else {
                return;
            };
            let value = field.text(cx);
            if value.len() > 1023 || value.contains('\0') {
                self.problem = Some(HostText::from_host(
                    "Response must be at most 1,023 bytes with no null characters.",
                ));
                cx.notify();
                return;
            }
            carry_focus = field.focus_handle(cx).is_focused(window);
            json!({ "action": "send", "answer": value.as_ref() })
        };
        let mark = Mark::take(cx);
        let handoff = carry_focus.then(|| (self.prepare_handoff)(mark, window, cx));
        let weak = cx.weak_entity();
        let sent = crate::operations::send(
            Method::Post,
            path,
            Some(body),
            "SSH sign-in",
            cx,
            move |result, cx| {
                if let Some(handoff) = handoff {
                    handoff(result.is_ok(), cx);
                }
                let _ = weak.update(cx, |this, cx| {
                    if this.expired(cx) {
                        return;
                    }
                    this.sending = false;
                    if let Some(field) = &this.field {
                        field.set_read_only(false, cx);
                    }
                    if let Err(problem) = result {
                        this.problem = Some(problem);
                    }
                    cx.notify();
                });
            },
        );
        if sent {
            self.sending = true;
            self.problem = None;
            if let Some(field) = &self.field {
                field.set_masked(true, window, cx);
                field.set_text("", window, cx);
                field.set_read_only(true, cx);
                self.show = false;
            }
            cx.notify();
        }
    }
}

impl Render for SignInForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = theme::palette(cx);
        let expired = self.expired.as_ref().map(|stop| {
            let words = "This sign-in prompt expired. Dismiss it and try again.";
            let id = "ssh-sign-in-expired";
            crate::components::focus_stop(
                div().id(id).child(words),
                id,
                stop,
                Role::Status,
                words.into(),
                crate::components::Ring {
                    ink: None,
                    inset_x: px(-3.),
                    inset_y: px(-3.),
                    radius: metrics::RADIUS_SM,
                },
                window,
                cx,
            )
        });
        let weak = cx.weak_entity();
        let (label, help) = if expired.is_some() {
            ("Dismiss", "Dismiss this expired sign-in prompt")
        } else {
            ("Cancel", "Cancel this SSH sign-in")
        };
        let has_answer = self.has_answer(cx);
        let cancel = Button::new(
            "ssh-sign-in-cancel",
            label,
            HoverHelp::tooltip(help),
            Role::Button,
        )
        .focus(&self.cancel)
        .discards(has_answer)
        .disabled(self.sending && expired.is_none())
        .on_click(move |_, window, cx| {
            let _ = weak.update(cx, |this, cx| this.cancel(window, cx));
        });
        let field = self.field.as_ref().map(|field| {
            let weak = cx.weak_entity();
            let visibility = Button::new(
                "ssh-sign-in-visibility",
                if self.show { "Hide" } else { "Show" },
                HoverHelp::tooltip(if self.show {
                    "Hide the answer as you type"
                } else {
                    "Show the answer as you type"
                }),
                Role::Button,
            )
            .compact()
            .keeps_focus_on_press()
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.reveal(window, cx));
            });
            // Enter in the field sends the answer. Enter on Show reveals it. The row
            // itself takes neither action and stays out of ordinary Tab order.
            let id = "ssh-sign-in-answer-row";
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(8.))
                // Send clears the answer without moving pointer users' focus. Keep the
                // row available until they leave it, including while waiting for a reply.
                .when(has_answer || self.answer_row.is_focused(window), |row| {
                    crate::components::return_stop(
                        row,
                        id,
                        &self.answer_row,
                        Role::Group,
                        "SSH sign-in answer".into(),
                        crate::components::Ring {
                            ink: None,
                            inset_x: px(-3.),
                            inset_y: px(-3.),
                            radius: metrics::RADIUS_SM,
                        },
                        window,
                        cx,
                    )
                })
                .child(div().flex_1().min_w_0().child(TextInput::new(
                    "ssh-sign-in-answer",
                    field,
                    "Answer",
                    HoverHelp::tooltip("Enter your response to the SSH prompt"),
                )))
                .child(visibility)
        });
        let send = self.field.as_ref().map(|_| {
            let weak = cx.weak_entity();
            Button::new(
                "ssh-sign-in-send",
                "Send",
                HoverHelp::tooltip("Send the answer and continue signing in"),
                Role::Button,
            )
            .tier(Tier::Primary)
            .disabled(self.sending)
            .keeps_focus_on_press()
            .on_click(move |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.submit(false, window, cx));
            })
        });
        let open = self.question.link.clone().map(|link| {
            Button::new(
                "ssh-sign-in-open-link",
                "Open link",
                HoverHelp::tooltip("Open this link in your browser"),
                Role::Link,
            )
            .tier(Tier::Primary)
            .disabled(self.sending)
            .on_click(move |_, _, cx| cx.open_url(&link))
        });
        // The box holds what the host sent: SSH's prompt, or the whole address of a browser check. With an address, the
        // prompt is Farhelm's own explanation and stands outside the box. A browser check is also a notice,
        // so only a notice without a link calls for a physical touch.
        let (explanation, sent) = match &self.question.link {
            Some(link) => (Some(self.question.prompt.clone()), link),
            None if self.question.notice => (
                Some("Touch your security key to continue.".into()),
                &self.question.prompt,
            ),
            None => (
                crate::sign_in::prompt_notice(&self.question, cx).map(str::to_owned),
                &self.question.prompt,
            ),
        };
        div()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(8.))
            .children(
                explanation.map(|words| HostSentence::new("ssh-sign-in-explanation").text(words)),
            )
            .child(
                div()
                    .id("ssh-sign-in-question")
                    .max_h(px(240.))
                    .overflow_y_scroll()
                    .p(px(8.))
                    .rounded(metrics::RADIUS_SM)
                    .bg(theme::color(palette.bg_1))
                    .children(sent.split('\n').enumerate().map(|(index, line)| {
                        HostSentence::new(format!("ssh-sign-in-question-{index}"))
                            .mono(&HostText::from_host(line))
                    })),
            )
            .children(field)
            .children(expired)
            .children(self.problem.as_ref().map(|problem| {
                host_text::element(problem).text_color(theme::color(palette.danger_strong))
            }))
            .child(
                // Dismiss must not take the place of Send under a pointer already headed there.
                div()
                    .flex()
                    .when(self.expired.is_none(), |row| row.justify_end())
                    .gap(px(8.))
                    .child(cancel)
                    .children(send)
                    .children(open),
            )
    }
}
