# Rename's escaped current-title label omits with_live_value(), leaving Role::Label value empty in AccessKit on Linux and macOS

Reviewed commit: 91c6cfc1f5a575b7bd9db7e2edfe6c163a200c3b

## TLDR

Screen readers on Linux (AT-SPI) and macOS (VoiceOver) do not receive the escaped "Current title: ..." / "Current name:
..." line added to the Rename dialog, so screen-reader users inspecting a hidden-character title still only hear the raw
text inside the edit field.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Rename's escaped current-title label omits with_live_value(), leaving Role::Label value empty in AccessKit on Linux and macOS

Reviewer record `dialogs-focus-and-rename/f3` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/session_list/rename.rs:618`.

Reviewed commit: 91c6cfc1f5a575b7bd9db7e2edfe6c163a200c3b Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Screen readers on Linux (AT-SPI) and macOS (VoiceOver) do not receive the escaped
"Current title: ..." / "Current name: ..." line added to the Rename dialog, so screen-reader users inspecting a
hidden-character title still only hear the raw text inside the edit field. Details: In
crates/gui/farhelm-gui/src/session_list/rename.rs:618-621, `RenameEditor::render` builds
`HostSentence::new("rename-current-title").text(words).host(&self.current)` without calling `.with_live_value()`. In
`crates/gui/farhelm-gui/src/host_text.rs:988-995`, `HostSentence::render` emits `Role::Label` + `.aria_label(name)` and
sets `.aria_value(name)` ONLY when `self.live_value` is `true`, even though `host_text.rs:479-481` itself notes that
"AccessKit's macOS adapter reads the value, and its Linux adapter derives the spoken name of a Label from that value.
This applies to static text too, such as the tunnel warning." As verified in pinned
`accesskit_consumer-0.38.0/src/node.rs:727-729` (`label_comes_from_value` is `true` for `Role::Label`),
`accesskit_atspi_common-0.19.1/src/node.rs:38-44` (`NodeWrapper::name` returns `self.0.value()`, i.e. `None`, ignoring
`node.label()`), and `accesskit_macos-0.26.3/src/node.rs:44, 323-339, 536-553` (`NSAccessibilityStaticTextRole` exposes
`self.0.value()` as `AXValue`, i.e. `None`), the `rename-current-title` node (and similarly `rename-refusal` at
line 641) exposes no value text to screen readers. This undercuts R-HT9A2 and R-07RYQ ("accessible names included") for
screen-reader users, and the new tests in `crates/gui/farhelm-gui/src/session_list/rename/tests.rs:640-677` only check
`line.label`, not `line.value`. Note: bucketed as `other` rather than `highest` because Rename only edits a title and
does not execute a destructive action or cross a security boundary, though it affects R-07RYQ (security part)
accessibility. Verify by checking `line.value` on `rename-current-title` in
`a_title_with_hidden_characters_is_also_shown_escaped` (it is `None`). Fix by calling `.with_live_value()` on
`HostSentence` in `rename.rs` (or having `HostSentence::render` always set `.aria_value(name)` on `Role::Label` nodes)
and asserting `line.value` in the test.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f3` (finding), group `dialogs-focus-and-rename`, findings log line 3
