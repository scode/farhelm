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
use crate::voice::InputDevice;
use crate::{actions, layers};

/// The preamble's Discard.
const DISCARD: &str = "settings-footer-discard-voice";

/// Use the real main window for the competing approval binding. Push the card only after the
/// test has clicked its field or button, since it can cover either one.
fn voice_page(cx: &mut TestAppContext) -> crate::test_support::MainWindow<'_> {
    let main = crate::test_support::open_main(
        cx,
        vec![
            super::tests::preferences_state(&Preferences {
                welcome_seen: Some(true),
                ..Default::default()
            }),
            crate::approvals::region_tests::waiting(&[]),
        ],
    );
    main.cx
        .simulate_resize(gpui::size(gpui::px(1600.), gpui::px(1000.)));
    settle(main.cx);
    let opener = crate::test_support::focused_handle(main.cx);
    main.cx.update(|window, cx| {
        super::open_at(
            Section::Voice,
            &opener,
            &crate::focus::Mark::take(cx),
            window,
            cx,
        )
        .unwrap();
    });
    settle(main.cx);
    assert!(drawn(main.cx, voice::SHORTCUT));
    main
}

/// Someone looking up the limit before dictating should find it in the
/// shortcut's help, including by searching for the duration itself.
#[gpui::test]
fn voice_recording_limit_is_searchable(cx: &mut TestAppContext) {
    let main = voice_page(cx);
    assert!(painted(main.cx).contains("Recordings stop after 10 minutes."));
    click(main.cx, "settings-search-field");
    assert!(crate::test_support::focus_in(
        main.cx,
        "settings-search-field"
    ));
    main.cx.simulate_input("10 minutes");
    settle(main.cx);
    assert!(drawn(
        main.cx,
        "settings-result-voice-settings-voice-shortcut"
    ));
}

/// Settings owns every key while capturing. Rejecting the reserved chord leaves the old
/// binding intact and keeps focus in Settings even with a waiting card.
#[gpui::test]
fn voice_capture_rejects_the_approval_shortcut(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{push, stop};
    let mut main = voice_page(cx);
    click(main.cx, voice::SHORTCUT);
    push(&mut main.helm, &[stop("r", "box")], &[]);
    settle(main.cx);
    assert!(drawn(main.cx, "approval-r-from-copy"));
    assert!(main.cx.update(|_, cx| actions::key_capture_armed(cx)));
    let before = crate::test_support::focused_handle(main.cx);
    main.helm.commands();
    keys(main.cx, actions::FOCUS_APPROVAL_CHORD);
    assert!(drawn(main.cx, "settings-voice-shortcut-invalid"));
    assert!(crate::test_support::focused(main.cx, &before));
    assert!(sent(&mut main.helm).is_empty());
}

/// A dialog field lies outside the session pane. Keep its composition, then allow the
/// shortcut after commit. Return to the field if it had focus, but skip Reset when Enter
/// there would replace the same unsaved text.
#[gpui::test]
fn approval_shortcut_from_dialog(cx: &mut TestAppContext) {
    use crate::approvals::region_tests::{push, stop};
    let mut main = voice_page(cx);
    fill(main.cx, voice::PREAMBLE, "Draft");
    let field = main.cx.update(|_, cx| {
        let dialog = layers::last_opened::<SettingsDialog>(cx).unwrap();
        let form = dialog.read(cx).preamble.as_ref().unwrap();
        form.read(cx).input.input().clone()
    });
    push(&mut main.helm, &[stop("r", "box")], &[]);
    settle(main.cx);
    assert!(drawn(main.cx, "approval-r-from-copy"));
    main.cx.update(|window, cx| {
        assert!(field.focus_handle(cx).is_focused(window));
        field.compose_for_test(Some("s"), window, cx);
        assert!(field.is_composing(window, cx));
    });
    keys(main.cx, actions::FOCUS_APPROVAL_CHORD);
    main.cx.update(|window, cx| {
        assert!(field.is_composing(window, cx));
        field.compose_for_test(None, window, cx);
        assert_eq!(field.text(cx).as_ref(), "Drafts");
    });
    keys(main.cx, actions::FOCUS_APPROVAL_CHORD);
    assert!(crate::test_support::focus_in(
        main.cx,
        "approval-r-from-copy"
    ));
    assert!(drawn(main.cx, voice::PREAMBLE));
    keys(main.cx, "escape");
    main.cx.update(|window, cx| {
        assert!(field.focus_handle(cx).is_focused(window));
        assert_eq!(field.text(cx).as_ref(), "Drafts");
    });

    main.helm.commands();
    super::tests::reach(main.cx, "settings-voice-reset");
    keys(main.cx, actions::FOCUS_APPROVAL_CHORD);
    assert!(crate::test_support::focus_in(
        main.cx,
        "approval-r-from-copy"
    ));
    push(&mut main.helm, &[], &["r"]);
    settle(main.cx);
    assert!(crate::test_support::focus_in(
        main.cx,
        "settings-search-field"
    ));
    keys(main.cx, "enter");
    main.cx
        .update(|_, cx| assert_eq!(field.text(cx).as_ref(), "Drafts"));
    assert!(sent(&mut main.helm).is_empty());
}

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

/// A card must skip Reset only while it would overwrite unsaved text. Once
/// reset, Save clears the override instead of pinning today's default wording.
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
    super::tests::assert_card_discard(cx, "settings-voice-reset", false);
    fill(cx, voice::PREAMBLE, "Still writing.");
    super::tests::assert_card_discard(cx, "settings-voice-reset", true);
    super::tests::into_view(cx, "settings-voice-reset");
    click(cx, "settings-voice-reset");
    super::tests::assert_card_discard(cx, "settings-voice-reset", false);
    assert!(sent(&mut helm).is_empty());
    click(cx, "settings-footer-save-voice");
    assert_eq!(one_save(&mut helm).1, json!({"voice_preamble":null}));
}

/// Change the Mac's answer independently of Settings. Only an explicit
/// query should reveal the change, and it must never open an audio stream.
struct Inputs {
    queries: std::cell::Cell<u32>,
    list: std::cell::RefCell<Result<Vec<InputDevice>, String>>,
}

impl Inputs {
    /// Start with no inputs so a later hot-plug needs a fresh query.
    fn install(cx: &mut gpui::VisualTestContext) -> std::rc::Rc<Self> {
        let inputs = std::rc::Rc::new(Self {
            queries: Default::default(),
            list: std::cell::RefCell::new(Ok(Vec::new())),
        });
        cx.update(|_, cx| crate::voice::install(inputs.clone(), cx));
        inputs
    }
}

impl crate::voice::VoiceRecorder for Inputs {
    fn devices(&self) -> Result<Vec<InputDevice>, String> {
        self.queries.set(self.queries.get() + 1);
        self.list.borrow().clone()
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
    let inputs = Inputs::install(cx);
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    assert!(painted(cx).contains("Saved microphone unavailable"));
    assert_eq!(
        inputs.queries.get(),
        1,
        "the page saw only the empty device list"
    );
    *inputs.list.borrow_mut() = Ok(vec![InputDevice {
        uid: "usb".into(),
        name: "Desk".into(),
        default: true,
    }]);
    click(cx, voice::DEVICE);
    assert_eq!(
        inputs.queries.get(),
        2,
        "opening the picker queried inputs again"
    );
    assert!(drawn(cx, "settings-voice-device-option-usb"));
    click(cx, "settings-voice-device-option-usb");
    let (id, body) = one_save(&mut helm);
    assert_eq!(body, json!({"voice_input_device_uid":"usb"}));
    helm.reply(id, 400, Some(json!("fixture refusal")));
    settle(cx);
    assert!(drawn(cx, "settings-voice-device-error"));
    assert!(painted(cx).contains("Saved microphone unavailable"));
}

/// A microphone plugged in after opening Voice first appears in the picker's own
/// query. Typing must highlight it without saving. Enter then saves its UID.
#[gpui::test]
fn typing_opens_on_a_newly_connected_microphone(cx: &mut TestAppContext) {
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let inputs = Inputs::install(cx);
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    super::tests::reach(cx, voice::DEVICE);
    assert_eq!(inputs.queries.get(), 1, "Voice saw no microphones");
    *inputs.list.borrow_mut() = Ok(vec![InputDevice {
        uid: "usb".into(),
        name: "Desk".into(),
        default: false,
    }]);

    keys(cx, "d");
    assert_eq!(inputs.queries.get(), 2);
    assert_eq!(
        crate::test_support::focused_id(cx).as_deref(),
        Some("settings-voice-device-option-usb")
    );
    assert!(sent(&mut helm).is_empty());
    keys(cx, "enter");
    let (_, body) = one_save(&mut helm);
    assert_eq!(body, json!({"voice_input_device_uid":"usb"}));
}

/// The closed control names the last default Settings saw. Both ways of
/// refreshing it must drop stale names, even when macOS can still list
/// inputs but can't identify the default or the whole query fails.
#[gpui::test]
fn system_default_follows_the_last_input_query(cx: &mut TestAppContext) {
    use crate::host_text::tests::{painted_words, paints_isolated};
    use crate::session_list::tests::{texts_within, within};
    use crate::test_support::{frame, label};

    const DEFAULT: &str = "settings-voice-device-option-";
    let (mut helm, cx, _) = open_rail(cx, &Preferences::default());
    let inputs = Inputs::install(cx);
    let devices = |default: Option<&str>| {
        *inputs.list.borrow_mut() = Ok([("usb", "Desk"), ("bt", "Air\u{202e}")]
            .into_iter()
            .map(|(uid, name)| InputDevice {
                uid: uid.into(),
                name: name.into(),
                default: default == Some(uid),
            })
            .collect());
    };
    let check = |cx: &mut gpui::VisualTestContext, id: &str, expected: &str| {
        let nodes = frame(cx);
        let node = within(&nodes, id)[0];
        let spoken = if id == voice::DEVICE {
            &node.value
        } else {
            &node.label
        };
        assert_eq!(spoken.as_deref(), Some(expected));
        assert!(
            texts_within(&nodes, id)
                .iter()
                .any(|line| painted_words(&line.text) == expected)
        );
    };
    devices(Some("usb"));
    open_settings(cx);
    click(cx, section_button(Section::Voice));
    check(cx, voice::DEVICE, "System Default (Desk)");

    devices(Some("bt"));
    click(cx, voice::DEVICE);
    check(cx, DEFAULT, "System Default (Air<U+202E>)");
    assert!(
        texts_within(&frame(cx), DEFAULT)
            .iter()
            .any(|line| paints_isolated(&line.text, "Air<U+202E>"))
    );
    assert_eq!(
        label(cx, "settings-voice-device-option-bt").as_deref(),
        Some("Air<U+202E>")
    );
    keys(cx, "escape");
    check(cx, voice::DEVICE, "System Default (Air<U+202E>)");

    devices(None);
    click(cx, section_button(Section::Sessions));
    click(cx, section_button(Section::Voice));
    check(cx, voice::DEVICE, "System Default");
    click(cx, voice::DEVICE);
    check(cx, DEFAULT, "System Default");
    assert!(drawn(cx, "settings-voice-device-option-bt"));
    keys(cx, "escape");

    *inputs.list.borrow_mut() = Err("Can't list microphones.".into());
    click(cx, voice::DEVICE);
    check(cx, DEFAULT, "System Default");
    assert!(!drawn(cx, "settings-voice-device-option-bt"));
    keys(cx, "escape");
    assert!(drawn(cx, "settings-voice-device-unavailable"));
    check(cx, voice::DEVICE, "System Default");
    assert!(sent(&mut helm).is_empty());
}
