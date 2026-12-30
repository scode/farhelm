//! Voice has two instant choices and one explicit Save. Only the preamble
//! participates in the close question. A rebind holds the app-wide key slot
//! only while the page is visible and the window active.

use super::{Refused, Section, SettingsDialog, Target, card, choices, editing};
use crate::components::{Button, HoverHelp, Select, SelectOption, TextInput, TextInputState};
use crate::drafts::{Draft, DraftInput};
use crate::host_text::HostSentence;
use crate::operations::OpKey;
use crate::voice::{ModifierEdge, ModifierTracker, overlay};
use crate::{actions, session, theme};
use farhelm_proto::ui_channel::Preferences;
use farhelm_proto::voice::{
    DEFAULT_VOICE_PREAMBLE, DEFAULT_VOICE_SHORTCUT, VoicePreamble, VoiceShortcut,
};
use gpui::{
    AnyElement, App, Context, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, Styled as _, Subscription, Window, div, px,
};

pub(super) const SHORTCUT: &str = "settings-voice-shortcut";
pub(super) const SHORTCUT_LABEL: &str = "Voice shortcut";
pub(super) const SHORTCUT_HELP: &str = "Hold to talk or tap to start and stop. Wait for Listening before you speak. Escape cancels a recording. Recordings stop after 10 minutes.";
pub(super) const DEVICE: &str = "settings-voice-device";
pub(super) const DEVICE_LABEL: &str = "Microphone";
pub(super) const DEVICE_HELP: &str = "System Default follows your Mac's input setting. If you choose a microphone while recording, Farhelm switches to it right away.";
pub(super) const PREAMBLE: &str = "settings-voice-preamble";
pub(super) const PREAMBLE_LABEL: &str = "Voice preamble";
pub(super) const PREAMBLE_HELP: &str =
    "Farhelm sends this text with the recording. Use a single line of up to 2,000 characters.";

/// Device names are escaped by the same code as the in-session picker.
/// Keep that snapshot only until the next opening of the page or list.
pub(super) struct Controls {
    shortcut: Draft<String>,
    pub(super) device: Draft<Option<String>>,
    pub(super) shortcut_focus: FocusHandle,
    pub(super) device_focus: FocusHandle,
    devices: Result<Vec<overlay::ListedDevice>, String>,
    capture: Option<ModifierTracker>,
    invalid: Option<&'static str>,
    _activation: Subscription,
    _blur: Subscription,
}

impl Controls {
    /// Losing activation may lose a modifier release too. Start the next rebind with a fresh tracker.
    pub(super) fn new(window: &mut Window, cx: &mut Context<SettingsDialog>) -> Self {
        let shortcut_focus = cx.focus_handle().tab_stop(true);
        let blur = cx.on_blur(&shortcut_focus, window, |dialog, _, cx| {
            if dialog.voice.capture.is_some() {
                dialog.voice.disarm(cx);
                cx.notify();
            }
        });
        Self {
            shortcut: Draft::load(String::new()),
            device: Draft::load(None),
            shortcut_focus,
            _blur: blur,
            device_focus: cx.focus_handle().tab_stop(true),
            devices: Ok(Vec::new()),
            capture: None,
            invalid: None,
            _activation: cx.observe_window_activation(window, |dialog, window, cx| {
                if !window.is_window_active() {
                    dialog.voice.disarm(cx);
                    cx.notify();
                }
            }),
        }
    }

    /// A missing device stays pinned. Only an explicit pick may change where we record.
    pub(super) fn refresh(&mut self, cx: &mut Context<SettingsDialog>) {
        self.devices = overlay::devices(cx);
        cx.notify();
    }

    /// The opening keystroke and the next draw both use the last query. System Default
    /// stays available even when the query failed.
    fn device_options(&self) -> Vec<SelectOption> {
        let devices = self.devices.as_deref().unwrap_or_default();
        let default = devices.iter().find(|d| d.default).map(|d| &d.name);
        let mut options = vec![SelectOption::sentence(
            "",
            overlay::system_default_sentence("voice-default", default),
            HoverHelp::tooltip("Follow your Mac's current microphone"),
        )];
        options.extend(devices.iter().map(|device| {
            SelectOption::sentence(
                device.uid.clone(),
                HostSentence::new("voice-device").host(&device.name),
                HoverHelp::tooltip("Use this microphone"),
            )
        }));
        options
    }

    /// Never clear another mode's slot, including one armed after a UI reset.
    pub(super) fn disarm(&mut self, cx: &mut App) {
        if self.capture.take().is_some() {
            actions::disarm_key_capture(cx);
        }
    }

    /// Configuration import invalidates even failure lines about the old preferences.
    pub(super) fn clear(&mut self, cx: &mut App) {
        self.disarm(cx);
        self.shortcut = Draft::load(String::new());
        self.device = Draft::load(None);
        self.invalid = None;
    }
}

impl SettingsDialog {
    /// Stage the armed button's longer label for a screenshot. The interaction
    /// tests exercise the actual capture slot and its release on blur.
    #[cfg(test)]
    pub(crate) fn show_rebinding_for_golden(&mut self, cx: &mut Context<Self>) {
        self.voice.capture = Some(ModifierTracker::default());
        cx.notify();
    }

    /// Escape belongs to this capture ahead of Settings' dismissal binding.
    /// The ordinary key path also rules out physical shortcuts whose logical
    /// spelling differs on this keyboard layout.
    fn rebind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.voice.invalid = None;
        if self.voice.capture.is_some() {
            self.voice.disarm(cx);
            cx.notify();
            return;
        }
        let weak = cx.weak_entity();
        let reset = weak.clone();
        let armed = actions::arm_key_capture(
            move |down, _, cx| {
                let _ = weak.update(cx, |dialog, cx| {
                    let Some(tracker) = dialog.voice.capture.as_mut() else {
                        return;
                    };
                    tracker.key_down();
                    if down.is_held {
                        return;
                    }
                    if down.keystroke.key == "escape" {
                        dialog.voice.disarm(cx);
                        cx.notify();
                        return;
                    }
                    if actions::physical_on(actions::THIS_PLATFORM, down).is_some() {
                        dialog.voice.disarm(cx);
                        dialog.voice.invalid =
                            Some("Farhelm already uses this shortcut. Choose another.");
                        cx.notify();
                    } else {
                        dialog.bind_voice(&actions::voice_chord(down), cx);
                    }
                });
                actions::Captured::Consumed
            },
            move |cx| {
                let _ = reset.update(cx, |dialog, cx| {
                    dialog.voice.capture = None;
                    cx.notify();
                });
            },
            cx,
        );
        if armed {
            self.voice.capture = Some(ModifierTracker::default());
            // A Mac click can leave focus in an input. Move it to the button so the IME
            // notification and the blur that ends a rebind both reach this control.
            crate::focus::focus_in_layer(
                &self.voice.shortcut_focus,
                &crate::focus::Mark::take(cx),
                window,
                cx,
            );
        } else {
            self.voice.invalid =
                Some("Finish or cancel the active shortcut sequence and try again.");
        }
        cx.notify();
    }

    /// Chords and clean side-specific modifier releases use the helm's grammar.
    fn bind_voice(&mut self, raw: &str, cx: &mut Context<Self>) {
        self.voice.disarm(cx);
        if let Err(reason) = VoiceShortcut::parse(raw) {
            self.voice.invalid = Some(reason);
            cx.notify();
            return;
        }
        self.save_choice(
            SHORTCUT,
            Some(Target::VoiceShortcut.into()),
            Section::Voice,
            |d| &mut d.voice.shortcut,
            raw.to_owned(),
            |key| choices::patch("voice_shortcut", serde_json::json!(key)),
            cx,
        );
    }

    /// Both instant controls show their pending choice only while saving. A refusal
    /// restores the latest pushed value and leaves the reason under the control.
    pub(super) fn voice_page(
        &self,
        prefs: Option<&Preferences>,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let controls = &self.voice;
        let key = if controls.shortcut.is_saving() {
            controls.shortcut.value().as_str()
        } else {
            prefs
                .and_then(|p| p.voice_shortcut.as_deref())
                .unwrap_or(DEFAULT_VOICE_SHORTCUT)
        };
        let label = if controls.capture.is_some() {
            "Press a shortcut or Escape to cancel".to_owned()
        } else {
            format!("Change shortcut · {}", crate::shortcuts::voice_label(key))
        };
        let rebind = cx.weak_entity();
        let listener = cx.weak_entity();
        let ime = cx.weak_entity();
        let button = Button::new(
            SHORTCUT,
            label,
            HoverHelp::tooltip(if controls.capture.is_some() {
                "Cancel changing the voice shortcut"
            } else {
                "Change the voice shortcut"
            }),
            Role::Button,
        )
        .focus(&controls.shortcut_focus)
        .on_click(move |_, window, cx| {
            let _ = rebind.update(cx, |d, cx| d.rebind(window, cx));
        });
        let column = || {
            div()
                .flex()
                .flex_col()
                .items_start()
                .w_full()
                .min_w_0()
                .gap(px(8.))
        };
        let shortcut =
            column()
                // A key the input method consumed never reaches the capture slot. It
                // still disqualifies the modifier, or Option plus a dead key binds Option.
                .capture_ime_consumed_key(move |_, _, cx| {
                    let _ = ime.update(cx, |d, _| {
                        if let Some(tracker) = d.voice.capture.as_mut() {
                            tracker.key_down();
                        }
                    });
                })
                .on_modifiers_changed(move |event, _, cx| {
                    let _ = listener.update(cx, |d, cx| {
                        if let Some(tracker) = d.voice.capture.as_mut()
                            && let ModifierEdge::Released(side) = tracker.changed(event)
                        {
                            d.bind_voice(side, cx);
                        }
                    });
                })
                .child(card::caption(SHORTCUT_LABEL, false, theme::palette(cx)))
                .child(button)
                .children(
                    controls.invalid.map(|reason| {
                        choices::failure_line(format!("{SHORTCUT}-invalid"), reason, cx)
                    }),
                )
                .children(controls.shortcut.refusal().map(|reason| {
                    choices::failure_outcome(format!("{SHORTCUT}-error"), reason, cx)
                }))
                .children(choices::busy_line(&self.refused, SHORTCUT, cx))
                .child(choices::help(SHORTCUT_HELP, cx));

        // Empty is outside the UID grammar, so it unambiguously means System Default.
        let uid = if controls.device.is_saving() {
            controls.device.value().as_deref()
        } else {
            prefs.and_then(|p| p.voice_input_device_uid.as_deref())
        };
        let refresh = cx.weak_entity();
        let choose = cx.weak_entity();
        let picker = Select::new(
            DEVICE,
            DEVICE_LABEL,
            HoverHelp::tooltip(DEVICE_HELP),
            Role::ComboBox,
        )
        .focus(&controls.device_focus)
        .options(controls.device_options())
        .chosen(uid.unwrap_or_default().to_owned())
        .retained(
            "Saved microphone unavailable",
            HoverHelp::tooltip("Reconnect it or choose another microphone"),
        )
        .before_open(move |cx| {
            refresh
                .update(cx, |d, cx| {
                    d.voice.disarm(cx);
                    d.voice.refresh(cx);
                    d.voice.device_options()
                })
                .unwrap_or_default()
        })
        .on_pick(move |value, _, cx| {
            let uid = (!value.is_empty()).then(|| value.to_string());
            let _ = choose.update(cx, |d, cx| {
                d.save_choice(
                    DEVICE,
                    Some(Target::VoiceDevice.into()),
                    Section::Voice,
                    |d| &mut d.voice.device,
                    uid,
                    |uid| choices::patch("voice_input_device_uid", serde_json::json!(uid)),
                    cx,
                )
            });
        });
        let device = column()
            .child(card::caption(DEVICE_LABEL, false, theme::palette(cx)))
            .child(picker)
            .children(
                controls
                    .device
                    .refusal()
                    .map(|reason| choices::failure_outcome(format!("{DEVICE}-error"), reason, cx)),
            )
            .children(choices::busy_line(&self.refused, DEVICE, cx))
            .children(controls.devices.as_ref().err().map(|reason| {
                choices::failure_line(format!("{DEVICE}-unavailable"), reason.clone(), cx)
            }))
            .child(choices::help(DEVICE_HELP, cx));
        let mut rows = vec![shortcut.into_any_element(), device.into_any_element()];
        rows.extend(
            self.preamble
                .iter()
                .map(|field| field.clone().into_any_element()),
        );
        vec![card::rows(rows, cx).into_any_element()]
    }
}

/// The draft follows pushes until touched. Refused saves retain the text so
/// the user can correct it, including during a save requested by Close.
pub(super) struct Preamble {
    pub(super) input: DraftInput,
    pub(super) save_receipt: editing::SaveReceipt,
    invalid: Option<(u64, &'static str)>,
    refused: Refused,
    _pushes: Option<Subscription>,
}

/// Unset follows the product default, including on a later import.
fn stored(cx: &App) -> String {
    session::current_store(cx)
        .and_then(|store| {
            super::preferences(store.read(cx).collections())?
                .voice_preamble
                .clone()
        })
        .unwrap_or_else(|| DEFAULT_VOICE_PREAMBLE.into())
}

impl Preamble {
    /// Keep pasted line breaks for validation. Dropping one could make an
    /// invalid draft appear to have been accepted.
    pub(super) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = DraftInput::new(
            &stored(cx),
            TextInputState::new_growing(3, window, cx),
            |form: &mut Self| &mut form.input,
            |_, _, _| {},
            window,
            cx,
        );
        let pushes = session::current_store(cx).map(|store| {
            cx.observe_in(&store, window, |form, _, window, cx| {
                form.input.follow(&stored(cx), window, cx);
                cx.notify();
            })
        });
        Self {
            input,
            save_receipt: editing::SaveReceipt::default(),
            invalid: None,
            refused: Refused::default(),
            _pushes: pushes,
        }
    }

    /// The footer ignores an edit that restores the last pushed text.
    pub(super) fn edit_state(&self) -> editing::EditState {
        let draft = self.input.draft();
        editing::EditState::of(
            draft.is_saving(),
            draft.is_touched() && draft.value() != self.input.stored().unwrap_or_default(),
        )
    }

    /// A closing Save can only spend the draft revision it asked about.
    pub(super) fn edit_revision(&self) -> u64 {
        self.input.edit_revision()
    }

    /// Discard also retires any diagnosis of the abandoned text: the form's own, the helm's refusal, and the line
    /// saying that its Save met another save.
    pub(super) fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.discard(window.window_handle(), cx);
        self.input.forget_refusal();
        self.refused = Refused::default();
        self.invalid = None;
        cx.notify();
    }

    /// Saving the default clears the override. The next default can then
    /// take effect without having to rewrite existing preferences.
    pub(super) fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.input.draft().is_saving() {
            return false;
        }
        if let Err(reason) = VoicePreamble::parse(self.input.draft().value()) {
            self.invalid = Some((self.edit_revision(), reason));
            cx.notify();
            return false;
        }
        self.invalid = None;
        let started = DraftInput::save(
            self,
            |form| &mut form.input,
            &OpKey::preferences(),
            |text| {
                choices::patch(
                    "voice_preamble",
                    serde_json::json!((text != DEFAULT_VOICE_PREAMBLE).then_some(text)),
                )
            },
            window,
            cx,
            |form, settled, cx| {
                form.save_receipt.settle(&settled.outcome, cx);
            },
        );
        self.refused.record(PREAMBLE, &started);
        cx.notify();
        started.is_ok()
    }
}

impl Render for Preamble {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let draft = self.input.draft();
        let input = TextInput::new(
            PREAMBLE,
            self.input.input(),
            PREAMBLE_LABEL,
            HoverHelp::tooltip(PREAMBLE_HELP),
        );
        let weak = cx.weak_entity();
        let reset = Button::new(
            "settings-voice-reset",
            "Reset to default",
            HoverHelp::tooltip("Restore Farhelm's default preamble"),
            Role::Button,
        )
        // Reset itself can be the unsaved edit. Pressing it again loses nothing.
        .discards(
            self.edit_state() == editing::EditState::Dirty
                && draft.value() != DEFAULT_VOICE_PREAMBLE,
        )
        .disabled(draft.is_saving())
        .on_click(move |_, window, cx| {
            let _ = weak.update(cx, |form, cx| {
                form.input.replace(DEFAULT_VOICE_PREAMBLE, window, cx)
            });
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(8.))
            .w_full()
            .min_w_0()
            .child(choices::field_with_caption(
                PREAMBLE,
                input,
                card::caption(
                    PREAMBLE_LABEL,
                    self.edit_state() != editing::EditState::Clean,
                    theme::palette(cx),
                ),
            ))
            .children(
                self.invalid
                    .filter(|(revision, _)| *revision == self.edit_revision())
                    .map(|(_, reason)| {
                        choices::failure_line(format!("{PREAMBLE}-invalid"), reason, cx)
                    }),
            )
            .children(
                draft.refusal().map(|reason| {
                    choices::failure_outcome(format!("{PREAMBLE}-error"), reason, cx)
                }),
            )
            .children(choices::busy_line(&self.refused, PREAMBLE, cx))
            .child(choices::help(PREAMBLE_HELP, cx))
            .child(reset)
    }
}
