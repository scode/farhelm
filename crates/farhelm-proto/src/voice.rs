//! Voice preferences have the same grammar in Settings, at the helm and on
//! configuration import. Neither validating a shortcut nor keeping a device
//! pinned depends on the OS or hardware present when the value is read.

/// The other Option key stays available for ordinary typing.
pub const DEFAULT_VOICE_SHORTCUT: &str = "right-option";

/// The preamble omits the path. Each surface supplies the attachment separately.
pub const DEFAULT_VOICE_PREAMBLE: &str = "Here is my next prompt. Please consume it multimodally, without external transcription, if possible. Echo back your interpretation of what was said, and then act upon it:";

/// Fixed shortcuts on either platform, including the terminal's own bindings.
/// Spell physical keys by their US positions, even when Shift changes the character.
#[rustfmt::skip]
pub const RESERVED_VOICE_SHORTCUTS: &[&str] = &[
    // The composer handles paste and submission even when the toolkit
    // supplies the binding. Include those on both platforms.
    "ctrl-v", "cmd-enter", "ctrl-enter",
    "ctrl-b", "ctrl-n", "ctrl-p", "ctrl-a", "ctrl-e", "ctrl-d", "ctrl-h", "ctrl-k", "ctrl-shift-c",
    "alt-1", "alt-2", "alt-3", "alt-4", "alt-5", "alt-6", "alt-7", "alt-8", "alt-9",
    "alt-cmd-i", "ctrl-shift-i",
    "cmd-k", "cmd-j", "cmd-p", "cmd-x", "cmd-n", "cmd-w", "cmd-t", "cmd-l",
    "ctrl-shift-k", "ctrl-shift-j", "ctrl-shift-p", "ctrl-shift-x",
    "ctrl-shift-backspace", "ctrl-shift-t", "ctrl-shift-w", "ctrl-shift-l",
    "cmd-shift-a", "ctrl-shift-a",
    "cmd-b", "ctrl-shift-b", "cmd-,",
    "cmd-q", "cmd-h", "alt-cmd-h", "cmd-m", "ctrl-cmd-f",
    "cmd-z", "cmd-shift-z", "ctrl-z", "ctrl-y",
    "cmd-a", "cmd-c", "cmd-v", "cmd-shift-v", "ctrl-shift-v", "shift-insert", "ctrl-alt-v",
    "shift-pageup", "shift-pagedown", "shift-tab", "alt-tab", "alt-shift-tab",
    "cmd-f", "ctrl-f", "ctrl-c", "shift-enter", "shift-f10",
    "cmd-0", "cmd-1", "cmd-2", "cmd-3", "cmd-4", "cmd-5", "cmd-6", "cmd-7", "cmd-8", "cmd-9",
    "ctrl-shift-0", "ctrl-shift-1", "ctrl-shift-2", "ctrl-shift-3", "ctrl-shift-4",
    "ctrl-shift-5", "ctrl-shift-6", "ctrl-shift-7", "ctrl-shift-8", "ctrl-shift-9",
    "cmd-/", "cmd-shift-=", "cmd-shift--", "cmd-shift-[", "cmd-shift-]",
    "ctrl-shift-/", "ctrl-shift-=", "ctrl-shift--", "ctrl-shift-[", "ctrl-shift-]",
];

/// A single press. Only a modifier pressed on its own has a side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceShortcut(String);

impl VoiceShortcut {
    /// Require a single spelling so a repeated or reordered modifier cannot
    /// bypass the collision check. For example, Shift+Cmd+V is `cmd-shift-v`.
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        // The terminal pages with Shift held even when another modifier
        // is down. Shift comes last in a canonical chord.
        if RESERVED_VOICE_SHORTCUTS.contains(&raw)
            || raw.ends_with("shift-pageup")
            || raw.ends_with("shift-pagedown")
        {
            return Err("Farhelm already uses this shortcut. Choose another.");
        }
        if matches!(
            raw,
            "left-option"
                | "right-option"
                | "left-command"
                | "right-command"
                | "left-control"
                | "right-control"
                | "left-shift"
                | "right-shift"
        ) {
            return Ok(Self(raw.to_owned()));
        }

        // Strip each prefix at most once. That leaves the minus key intact
        // in a chord like ctrl--.
        let mut key = raw;
        for prefix in ["ctrl-", "alt-", "cmd-", "shift-"] {
            key = key.strip_prefix(prefix).unwrap_or(key);
        }
        let function = matches!(
            key,
            "f5" | "f6" | "f7" | "f8" | "f9" | "f10" | "f11" | "f12"
        );
        let printable = matches!(key.as_bytes(), [b'a'..=b'z' | b'0'..=b'9'])
            || (key.len() == 1 && "`-=[]\\;',./".contains(key))
            || key == "space";
        let named = matches!(
            key,
            "backspace"
                | "delete"
                | "insert"
                | "tab"
                | "enter"
                | "home"
                | "end"
                | "pageup"
                | "pagedown"
                | "left"
                | "right"
                | "up"
                | "down"
        );
        // Shift alone with a printable key is ordinary typing.
        let shift_only = raw.strip_prefix("shift-") == Some(key);
        if function || (raw != key && (named || (printable && !shift_only))) {
            Ok(Self(raw.to_owned()))
        } else {
            Err(
                "Press a left or right modifier alone, F5 through F12, or a key with Control, Option or Command. Shift also works with keys like Left Arrow or Delete.",
            )
        }
    }

    /// The canonical preference value, suitable for comparing with a captured press.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Prose sent as part of a prompt. This is not shell quoting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoicePreamble(String);

impl VoicePreamble {
    /// Check the whole string before any trimming. A trailing newline could
    /// submit the prompt on a terminal even when Farhelm withholds Enter.
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        if raw.len() > 2_000 || raw.trim().is_empty() {
            return Err("The voice preamble can’t be blank or longer than 2,000 characters.");
        }
        if !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" .,:;!?'\"-_()/".contains(&b))
        {
            return Err(
                "Use one line of English letters, digits and spaces. Allowed punctuation includes only . , : ; ! ? ' \" - _ ( ) /",
            );
        }
        Ok(Self(raw.to_owned()))
    }

    /// Preserve spacing, including any spaces the user put at either end.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A CoreAudio device UID is opaque. Only the desktop can check availability.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceInputDeviceUid(String);

impl VoiceInputDeviceUid {
    /// Bound the encoded value without changing the identity used at capture time.
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        if raw.is_empty() || raw.len() > 512 || raw.chars().any(char::is_control) {
            return Err(
                "That microphone selection isn’t valid. Choose another microphone or System Default.",
            );
        }
        Ok(Self(raw.to_owned()))
    }

    /// Compare this exact value with the device list, including case and spaces.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui_channel::Preferences;
    use serde_json::json;

    /// A snapshot can omit all three choices. They travel independently as
    /// nullable strings so resetting one leaves the other two alone.
    #[test]
    fn voice_preferences_are_optional_strings() {
        for value in [
            json!({}),
            json!({"voice_shortcut": null, "voice_preamble": null, "voice_input_device_uid": null}),
        ] {
            let prefs: Preferences = serde_json::from_value(value).unwrap();
            assert_eq!(prefs, Preferences::default());
            assert_eq!(serde_json::to_value(prefs).unwrap(), json!({}));
        }
        let value = json!({"voice_shortcut": "f8", "voice_preamble": "Listen.", "voice_input_device_uid": "usb:123"});
        let prefs: Preferences = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(serde_json::to_value(prefs).unwrap(), value);
    }

    /// Import must reject a collision even if the importing machine's
    /// keyboard would never produce the other platform's chord.
    #[test]
    fn shortcuts_preserve_typing_and_fixed_bindings() {
        for key in [
            DEFAULT_VOICE_SHORTCUT,
            "left-option",
            "left-command",
            "right-command",
            "left-control",
            "right-control",
            "left-shift",
            "right-shift",
            "ctrl-alt-k",
            "ctrl--",
            "shift-f7",
            "f5",
            "f12",
            "alt-space",
            "ctrl-alt-cmd-shift-left",
        ] {
            assert_eq!(VoiceShortcut::parse(key).unwrap().as_str(), key);
        }
        for key in [
            "",
            "k",
            "space",
            "shift-k",
            "shift-space",
            "f4",
            "f13",
            "alt",
            "right-alt",
            "escape",
            "cmd-k",
            "ctrl-shift-k",
            "cmd-shift-a",
            "ctrl-shift-a",
            "cmd-b",
            "ctrl-shift-b",
            "cmd-,",
            "cmd-shift--",
            "cmd-shift-v",
            "ctrl-ctrl-k",
            "ctrl-b",
            "ctrl-shift-c",
            "ctrl-v",
            "cmd-enter",
            "ctrl-enter",
            "alt-shift-pageup",
            "ctrl-cmd-shift-pagedown",
            "shift-cmd-left",
            "alt-unknown",
            "alt-x y",
            "alt-x\n",
        ] {
            assert!(VoiceShortcut::parse(key).is_err(), "{key:?}");
        }
        for key in RESERVED_VOICE_SHORTCUTS {
            assert_eq!(
                VoiceShortcut::parse(key).unwrap_err(),
                "Farhelm already uses this shortcut. Choose another."
            );
        }
    }

    /// Check every ASCII byte, including trailing controls which would
    /// disappear if a caller trimmed the raw paste before checking it.
    #[test]
    fn preamble_is_one_bounded_line_of_prose() {
        for text in [DEFAULT_VOICE_PREAMBLE, " /clear ", &"a".repeat(2_000)] {
            assert_eq!(VoicePreamble::parse(text).unwrap().as_str(), text);
        }
        for byte in 0u8..=127 {
            let allowed = matches!(byte, b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' |
                b' ' | b'.' | b',' | b':' | b';' | b'!' | b'?' | b'\'' | b'"' | b'-' | b'_' | b'(' | b')' | b'/');
            assert_eq!(
                VoicePreamble::parse(&format!("a{}", char::from(byte))).is_ok(),
                allowed,
                "{byte}"
            );
        }
        for text in ["", "  ", "aé", "a\u{200b}", &"a".repeat(2_001)] {
            assert!(VoicePreamble::parse(text).is_err());
        }
    }

    /// Device names and hardware availability can change. The saved UID
    /// keeps its exact UTF-8 bytes, with the limit measured in those bytes.
    #[test]
    fn device_uids_are_bounded_and_opaque() {
        for uid in [" USB:Input ", &"é".repeat(256)] {
            assert_eq!(VoiceInputDeviceUid::parse(uid).unwrap().as_str(), uid);
        }
        for uid in [
            "",
            "x\0",
            "x\n",
            "x\u{85}",
            &format!("{}a", "é".repeat(256)),
        ] {
            assert!(VoiceInputDeviceUid::parse(uid).is_err());
        }
    }
}
