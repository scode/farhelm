//! The Agent tab's disclosure. Folding only removes editors from view. Values remain in the draft and in the
//! folded summary, and a required or refused value keeps its editor and explanation reachable.

use farhelm_proto::{LaunchHarness, NamedConversationCapture, StreamKind};
use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, Context, Div, FontWeight, InteractiveElement as _, IntoElement as _,
    ParentElement as _, Styled as _, Transformation, Window, div, px, radians, relative, svg,
};

use super::changed::Changed;
use super::{
    App, Input, Launcher, Mode, SessionRow, choices, help_line, label_with_note, labelled_note,
    on_launcher, row,
};
use crate::assets::Icon;
use crate::components::{Button, HoverHelp, Role, Tier};
use crate::host_text::{HostSentence, HostText};
use crate::launcher::custom_registration::CustomRegistration;
use crate::launcher::draft::harness_label;
use crate::launcher::request::capitalized;
use crate::session_list::restart;
use crate::theme::{self, metrics};

const WRAPPER_LABEL: &str = "Wrapper prefix";

impl Launcher {
    /// Show the disclosure after the ordinary Agent settings. Keep expansion after a correction so typing a valid
    /// value cannot remove the focused editor. The draft, which owns both values, survives folding and tab switches.
    pub(super) fn more_options(
        &mut self,
        harness: Option<LaunchHarness>,
        palette: &theme::Palette,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let blocker = self.custom_restart_refusal(cx);
        let waiting_for_registration = blocker.is_some()
            && self.draft.requires_conversation()
            && self.draft.agent.custom_registration.is_unread();
        let offered = harness.filter(|harness| {
            waiting_for_registration
                || (blocker.is_none()
                    && (self.draft.offers_conversation()
                        || (harness.uses_custom_catalog() && !self.draft.conversation.is_empty())))
        });
        let label = offered.map(conversation_label);
        let (required, conversation_error) = self.conversation_attention(blocker.is_some());
        let wrapper_error = self.draft.wrapper_error();
        let must_open = required || conversation_error.is_some() || wrapper_error.is_some();
        self.more_options_open |= must_open;
        let mut fields = Vec::new();
        if let Some(reason) = blocker
            && !waiting_for_registration
        {
            fields.push(
                choices::status_line("launcher-custom-restart-blocked", reason, palette)
                    .into_any_element(),
            );
        }
        fields.push(self.more_options_toggle(label.as_deref(), must_open, palette, cx));
        if !self.more_options_open {
            return fields;
        }
        if let Some((harness, label)) = offered.zip(label) {
            let skip_help = if required {
                self.tracking_skip_help(harness, cx)
            } else {
                None
            };
            fields.push(
                row(
                    "launcher-conversation-row",
                    label.clone(),
                    self.launcher_input(
                        "launcher-conversation",
                        &self.conversation,
                        label.clone(),
                        HoverHelp::tooltip(if let Some(help) = &skip_help {
                            help.clone()
                        } else if waiting_for_registration {
                            format!(
                                "The {label} to resume once this custom agent finishes loading."
                            )
                        } else {
                            format!(
                                "Resume {} using this {label} (this launch only).",
                                harness_label(harness)
                            )
                        }),
                    ),
                    palette,
                )
                .into_any_element(),
            );
            if waiting_for_registration
                && let Some(words) =
                    choices::custom_registration_words(&self.draft.agent.custom_registration, "")
            {
                fields.push(
                    choices::status_line("launcher-custom-restart-blocked", words, palette)
                        .when(
                            self.draft.agent.custom_registration == CustomRegistration::Loading,
                            |line| line.text_color(theme::color(palette.fg_1)),
                        )
                        .into_any_element(),
                );
            }
            if let Some(error) = conversation_error {
                fields.push(
                    choices::status_line("launcher-conversation-error", error, palette)
                        .into_any_element(),
                );
            }
            // A newly created sandbox or container can't have a saved conversation yet.
            if harness.requires_goal_inspection() {
                fields.push(
                    help_line(
                        if required {
                            "Farhelm can't resume this session automatically. A failed restart may show the ID it tried. \
                             Enter an ID Farhelm saved for Codex (Farhelm) on this host in this folder. Stop any other session using it first."
                        } else if self.draft.target.is_some() {
                            "To resume a Codex (Farhelm) conversation, use the host and folder where Farhelm saved its ID. \
                             Stop any other session using it first."
                        } else {
                            "To resume, use a conversation ID Farhelm saved for Codex (Farhelm) on this host in this folder. \
                             Stop any other session using it first."
                        },
                        palette,
                    ).into_any_element(),
                );
            } else if let Some(help) = skip_help {
                fields.push(help_line(help, palette).into_any_element());
            } else if required && !waiting_for_registration {
                fields.push(
                    help_line(required_conversation_help(harness), palette).into_any_element(),
                );
            }
            if required && !waiting_for_registration {
                fields.push(
                    help_line(
                        "If you don't have one, close Restart with… and choose Replace or Replace with… \
                         to start a new conversation in the same folder. Both delete the current session.",
                        palette,
                    )
                    .into_any_element(),
                );
            }
            let warn_about_capture = match harness.named_conversation_capture() {
                NamedConversationCapture::Always | NamedConversationCapture::ExistingReporter => {
                    false
                }
                NamedConversationCapture::Never => true,
            };
            if !waiting_for_registration
                && (warn_about_capture
                    || (harness.uses_custom_catalog()
                        && matches!(
                            self.draft.agent.custom_registration,
                            super::CustomRegistration::Present {
                                supports_reporting: false,
                                ..
                            }
                        )))
            {
                fields.push(
                    help_line(
                        "Farhelm won't be able to track this conversation when you enter an ID manually, so Restart \
                         won't be available later.",
                        palette,
                    )
                    .into_any_element(),
                );
            }
        }
        fields.push(
            row(
                "launcher-wrapper-row",
                label_with_note(
                    WRAPPER_LABEL,
                    labelled_note("runs through Bash before the launch command"),
                    palette,
                ),
                self.launcher_input(
                    "launcher-wrapper",
                    &self.wrapper,
                    WRAPPER_LABEL,
                    HoverHelp::paragraphs([
                        HostSentence::new("launcher-wrapper-help-run").text(
                            "Command or prefix run in non-interactive Bash before the launch command. \
                             Leave blank for none. Quotes and shell expansions work normally, and no \
                             placeholders are expanded.",
                        ),
                        HostSentence::new("launcher-wrapper-help-aliases").text(
                            "Login-shell aliases and unexported shell functions aren't available — \
                             put programs on PATH or load functions in the prefix.",
                        ),
                    ]),
                )
                .monospace(),
                palette,
            )
            .into_any_element(),
        );
        fields.extend(self.changed_marker(Changed::Wrapper, palette));
        if Input::Wrapper.present(&self.draft, &self.opened).read_only {
            fields.push(self.clear_button(
                "launcher-clear-wrapper",
                "Clear wrapper prefix",
                "Clear wrapper prefix: remove this value before editing",
                Launcher::clear_wrapper,
                cx,
            ));
        }
        if let Some(error) = wrapper_error {
            fields.push(
                choices::status_line("launcher-wrapper-error", capitalized(&error), palette)
                    .into_any_element(),
            );
        }
        fields
    }

    /// The whole row is one focusable disclosure. Its accessible name and hover help give the full escaped
    /// spelling even when the viewport has room for only the beginning of a pill.
    fn more_options_toggle(
        &self,
        label: Option<&str>,
        must_open: bool,
        palette: &theme::Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let labels = label.map_or_else(
            || WRAPPER_LABEL.to_owned(),
            |label| format!("{label} · {WRAPPER_LABEL}"),
        );
        let mut name = HostSentence::new("launcher-more-options-help")
            .text(format!("More options. {labels}."));
        let open = self.more_options_open;
        let mut summary = div()
            .ml_auto()
            .flex()
            .min_w_0()
            .max_w(relative(0.48))
            .items_center()
            .gap(px(4.));
        if !open {
            let conversation = label
                .zip(self.draft.active_conversation())
                .map(|(label, value)| ("launcher-more-options-conversation", label, value, false));
            let wrapper = self.draft.agent.wrapper.as_str();
            let wrapper = (!wrapper.is_empty()).then_some((
                "launcher-more-options-wrapper",
                WRAPPER_LABEL,
                wrapper,
                true,
            ));
            if conversation.is_none() && wrapper.is_none() {
                name = name.text(" None set.");
                summary = summary.child(
                    div()
                        .id("launcher-more-options-none")
                        .text_color(theme::color(palette.fg_2))
                        .child("none set"),
                );
            }
            for (id, label, value, mono) in conversation.into_iter().chain(wrapper) {
                let value = HostText::from_host(value);
                name = name.text(format!(" {label}: ")).host(&value).text(".");
                summary = summary.child(value_pill(id, &value, mono, palette));
            }
        }
        if must_open {
            name = name.text(" A setting here is required or needs attention.");
        }

        let caret = svg()
            .path(Icon::ChevronDown.path())
            .size(px(12.))
            .flex_none()
            .text_color(theme::color(palette.fg_1))
            .with_transformation(Transformation::rotate(radians(if open {
                0.
            } else {
                -std::f32::consts::FRAC_PI_2
            })));
        let content = div()
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .flex_wrap()
            .gap_x(px(8.))
            .gap_y(px(4.))
            .child(
                div().flex().items_center().gap(px(6.)).child(caret).child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme::color(palette.fg_0))
                        .child("More options"),
                ),
            )
            .child(div().text_color(theme::color(palette.fg_2)).child(labels))
            .when(!open, |content| content.child(summary));
        div()
            .border_1()
            .border_dashed()
            .border_color(theme::color(palette.border_dim))
            .rounded(metrics::RADIUS_SM)
            .child(
                Button::new(
                    "launcher-more-options",
                    "More options",
                    HoverHelp::sentence(name.clone()),
                    Role::Button,
                )
                .tier(Tier::Ghost)
                .focus(&self.more_options_focus)
                .accessible_name(name.accessible_name())
                .discloses(open)
                .busy(must_open || self.hook_save_holds_form(cx))
                .content(content)
                .on_click(on_launcher(cx.weak_entity(), Self::toggle_more_options)),
            )
            .into_any_element()
    }

    /// The requirement belongs to the opening draft. Its explanation can change on a push
    /// even while the offer stays the same. Never borrow a different launch's explanation
    /// for this draft, or keep the old one when the source or its evidence disappears.
    fn tracking_skip_help(&self, harness: LaunchHarness, cx: &App) -> Option<String> {
        let Mode::RestartWith(restart) = &self.draft.mode else {
            return None;
        };
        let row = self
            .store
            .read(cx)
            .collections()
            .get::<SessionRow>(&restart.source)?;
        if row.info.launch != restart.opened {
            return None;
        }
        let reason = restart::tracking_skip_reason(&row.info)?;
        let field = harness.conversation_field_name();
        Some(format!(
            "{reason}. Enter the {field} to restart this session."
        ))
    }

    /// Keep the required selector open while the catalog is unread. Validation of the entered name waits for an
    /// actual registration to declare what it supports.
    fn conversation_attention(&self, blocked: bool) -> (bool, Option<String>) {
        if blocked {
            return (
                self.draft.requires_conversation()
                    && self.draft.agent.custom_registration.is_unread(),
                None,
            );
        }
        (
            self.draft.requires_conversation(),
            self.draft.conversation_error(),
        )
    }

    /// A press can arrive before a redraw following a draft edit. Recheck whether folding would hide a field
    /// that needs attention, and leave the draft's values and any launch refusal alone.
    fn toggle_more_options(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        let (required, error) =
            self.conversation_attention(self.custom_restart_refusal(cx).is_some());
        if required || error.is_some() || self.draft.wrapper_error().is_some() {
            return;
        }
        self.more_options_open = !self.more_options_open;
        cx.notify();
    }
}

/// Each value gets its own chip so one long value can shorten without taking the other value out of the summary.
/// The editor and the disclosure's accessible name retain the full value.
fn value_pill(id: &'static str, value: &HostText, mono: bool, palette: &theme::Palette) -> Div {
    let sentence = HostSentence::new(id).named_by_parent();
    let sentence = if mono {
        sentence.mono(value)
    } else {
        sentence.host(value)
    };
    div()
        .min_w(px(24.))
        .max_w_full()
        .truncate()
        .rounded(metrics::RADIUS_SM)
        .border_1()
        .border_color(theme::color(palette.accent_edge))
        .px(px(5.))
        .text_size(metrics::TEXT_SM)
        .text_color(theme::color(palette.accent))
        .child(sentence)
}

/// Why Restart with's conversation field is required (R-0B625: the field "explains why"), for the kind of session the
/// restart relaunches.
///
/// The field requirement depends on the session's offer (R-AVXBQ). The two kinds need different words because the
/// same offer means different things for them.
///
/// - A terminal agent's launch takes a named conversation through its stored resume command, and an offer other than
///   `resume` means Farhelm captured nothing it can resume. Ask for the same thing the field names.
///   A session file and a session ID aren't interchangeable.
/// - A directly integrated agent resumes over its protocol and has no resume command (R-CWSC0). Its offer reads
///   `not_captured` in several states the offer cannot tell apart, among them: nothing is captured yet (the agent never
///   answered its first session request); the current run's agent can continue no conversation, so it captures none;
///   and the session keeps a conversation, captured by an earlier run, that its current run cannot continue (the
///   supervisor's `direct_agent` R-A6JEC). So the words say only that Farhelm has nothing it can resume, which is true
///   in every one of them. They claim neither that a conversation exists nor that none was captured, and name no
///   resume command.
///
///   Don't promise that entering an ID is enough (R-A6JEC, R-8J5JV). Point to the continuation error for
///   the ID that attempt used. A named Restart can have tried a different conversation from the one the session kept.
///
/// Decided by stream kind, the one answer to whether an agent is directly integrated, so no harness is named here.
fn required_conversation_help(harness: LaunchHarness) -> String {
    match harness.agent_kind().stream_kind() {
        StreamKind::Grid => format!(
            "Farhelm doesn't have a saved conversation to resume. Enter the {} to restart this session.",
            harness.conversation_field_name()
        ),
        StreamKind::DirectAgent => {
            "Farhelm can't resume this session automatically. Enter a conversation ID to continue (if an earlier start \
             or restart failed, check its error message for the ID).".into()
        }
    }
}

/// The selector's label uses the harness's own vocabulary, including when it is folded.
fn conversation_label(harness: LaunchHarness) -> String {
    capitalized(harness.conversation_field_name())
}
