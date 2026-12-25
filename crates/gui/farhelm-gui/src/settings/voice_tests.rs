//! Exercise capture and the footer through Settings so the interceptor,
//! the shared preference key and the current page all participate.

use farhelm_proto::ui_channel::Preferences;
use gpui::TestAppContext;
use serde_json::json;

use super::tests::{
    drawn, fill, one_save, open_rail, open_settings, painted, section_button, sent,
};
use super::{Choice, Section, SettingsDialog, voice};
use crate::test_support::{click, keys, settle};
use crate::{actions, layers};

/// The preamble's Discard.
const DISCARD: &str = "settings-footer-discard-voice";

/// A rebind takes Escape ahead of the dialog and frees the app-wide
/// slot, so the next key can reach its usual recipient.
#[gpui::test]
fn escape_cancels_rebinding_without_closing_settings(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    click(cx, voice::SHORTCUT);
    assert!(cx.update(|_, cx| actions::key_capture_armed(cx)));
    keys(cx, "escape");
    assert!(!cx.update(|_, cx| actions::key_capture_armed(cx)));
    assert!(drawn(cx, voice::SHORTCUT));
    assert!(sent(&mut helm).is_empty());
}

/// An invalid choice or a refusal must leave the old shortcut usable.
/// A valid key saves immediately without touching the preamble.
#[gpui::test]
fn rebind_refuses_typing_and_reserved_keys_and_reverts_on_failure(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    for key in ["a", "cmd-k"] {
        click(cx, voice::SHORTCUT);
        assert!(cx.update(|_, cx| actions::key_capture_armed(cx)));
        keys(cx, key);
        assert!(drawn(cx, "settings-voice-shortcut-invalid"));
        assert!(sent(&mut helm).is_empty());
    }
    click(cx, voice::SHORTCUT);
    keys(cx, "f8");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"voice_shortcut":"f8"}));
    helm.reply(id, 400, Some(json!("fixture refusal")));
    settle(cx);
    assert!(drawn(cx, "settings-voice-shortcut-error"));
    assert_eq!(
        crate::test_support::label(cx, voice::SHORTCUT).as_deref(),
        Some("Change shortcut · Right Option")
    );
}

/// Invalid text stays local. A refusal from the helm keeps the corrected
/// text too, so another attempt does not require retyping the prompt. Discarding
/// that text takes the refusal away, and likewise the line of a Save that met
/// another Settings save, since both were about the discarded text.
#[gpui::test]
fn a_failed_preamble_save_keeps_the_draft(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    fill(cx, voice::PREAMBLE, "Read & reply");
    click(cx, "settings-footer-save-voice");
    assert!(sent(&mut helm).is_empty());
    assert!(drawn(cx, "settings-voice-preamble-invalid"));
    fill(cx, voice::PREAMBLE, "Read and reply");
    click(cx, "settings-footer-save-voice");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"voice_preamble":"Read and reply"}));
    helm.reply(id, 400, Some(json!("fixture refusal")));
    settle(cx);
    assert!(drawn(cx, "settings-voice-preamble-error"));
    cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).unwrap();
        let form = dialog.read(cx).preamble.as_ref().unwrap();
        assert_eq!(
            form.read(cx).input.input().text(cx).as_ref(),
            "Read and reply"
        );
    });
    click(cx, DISCARD);
    assert!(!drawn(cx, "settings-voice-preamble-error"));

    click(cx, section_button(Section::Sessions));
    click(cx, Choice::ColorTerminalFrames.id());
    one_save(&mut helm);
    click(cx, section_button(Section::Voice));
    fill(cx, voice::PREAMBLE, "Read and reply");
    click(cx, "settings-footer-save-voice");
    assert!(sent(&mut helm).is_empty());
    assert!(drawn(cx, "settings-voice-preamble-busy"));
    click(cx, DISCARD);
    assert!(!drawn(cx, "settings-voice-preamble-busy"));
}

/// An IME-consumed key can bypass ordinary key-down dispatch. Its modifier
/// release must leave capture armed for the next clean press and release.
#[gpui::test]
fn only_a_clean_modifier_release_binds_its_side(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    click(cx, voice::SHORTCUT);
    assert!(cx.update(|_, cx| actions::key_capture_armed(cx)));
    let option = |down| gpui::ModifiersChangedEvent {
        native_key: Some(gpui::NativeKeyIdentity::Mac(58)),
        modifiers: if down {
            gpui::Modifiers::alt()
        } else {
            gpui::Modifiers::none()
        },
        ..Default::default()
    };
    cx.simulate_event(option(true));
    cx.simulate_event(gpui::ImeConsumedKeyEvent { is_held: false });
    cx.simulate_event(option(false));
    settle(cx);
    assert!(sent(&mut helm).is_empty());
    assert!(cx.update(|_, cx| actions::key_capture_armed(cx)));
    cx.simulate_event(option(true));
    assert!(sent(&mut helm).is_empty());
    cx.simulate_event(option(false));
    settle(cx);
    assert_eq!(
        one_save(&mut helm).1,
        json!({"voice_shortcut":"left-option"})
    );
    assert!(!cx.update(|_, cx| actions::key_capture_armed(cx)));
}

/// Reset is a draft edit, so Discard can undo it. Save clears the
/// override instead of pinning today's default wording.
#[gpui::test]
fn reset_waits_for_save_before_clearing_the_override(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(
        cx,
        &Preferences {
            voice_preamble: Some("Listen.".into()),
            ..Default::default()
        },
    );
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    super::tests::into_view(cx, "settings-voice-reset");
    click(cx, "settings-voice-reset");
    assert!(sent(&mut helm).is_empty());
    click(cx, "settings-footer-save-voice");
    assert_eq!(one_save(&mut helm).1, json!({"voice_preamble":null}));
}

/// A device appears between showing the page and opening its list.
/// No audio stream may be needed to enumerate or select it.
struct Inputs(std::cell::Cell<u32>);
impl crate::voice::VoiceRecorder for Inputs {
    fn devices(&self) -> Result<Vec<crate::voice::InputDevice>, String> {
        self.0.set(self.0.get() + 1);
        Ok(if self.0.get() == 1 {
            vec![]
        } else {
            vec![crate::voice::InputDevice {
                uid: "usb".into(),
                name: "Desk".into(),
            }]
        })
    }
    fn start(
        &self,
        _: Option<String>,
        _: usize,
        _: crate::voice::Level,
        _: crate::voice::VoiceEvents,
    ) -> Result<Box<dyn crate::voice::Recording>, String> {
        panic!("choosing a microphone must not start a recording")
    }
    fn quit(&self) {}
}

/// An unplugged microphone remains pinned until an explicit change.
/// Reopening the picker after hot-plug must offer the new device at once.
#[gpui::test]
fn opening_the_list_refreshes_inputs_and_a_refusal_restores_the_pin(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(
        cx,
        &Preferences {
            voice_input_device_uid: Some("missing".into()),
            ..Default::default()
        },
    );
    let inputs = std::rc::Rc::new(Inputs(Default::default()));
    cx.update(|_, cx| crate::voice::install(inputs.clone(), cx));
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    assert!(painted(cx).contains("Saved microphone unavailable"));
    assert_eq!(inputs.0.get(), 1, "the page saw only the empty device list");
    click(cx, voice::DEVICE);
    assert_eq!(inputs.0.get(), 2, "opening the picker queried inputs again");
    assert!(drawn(cx, "settings-voice-device-option-usb"));
    click(cx, "settings-voice-device-option-usb");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"voice_input_device_uid":"usb"}));
    helm.reply(id, 400, Some(json!("fixture refusal")));
    settle(cx);
    assert!(drawn(cx, "settings-voice-device-error"));
    assert!(painted(cx).contains("Saved microphone unavailable"));
}
