# Quick switcher header (and footer) hint labels omit aria_value, leaving Role::Label silent in AccessKit on Linux and macOS

Reviewed commit: 0e89d2dcc215922b230cf4089e411be0bf6ef339

## TLDR

Screen readers on Linux (AT-SPI) and macOS (VoiceOver) do not receive the quick switcher's new header hint text (or its
footer key hint text), because the hint strips set only an accessible label without an accessible value on a Label node.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Quick switcher header (and footer) hint labels omit aria_value, leaving Role::Label silent in AccessKit on Linux and macOS

Reviewer record `dialogs-focus-and-rename/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1339`.

Reviewed commit: 0e89d2dcc215922b230cf4089e411be0bf6ef339 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Screen readers on Linux (AT-SPI) and macOS (VoiceOver) do not receive the quick
switcher's new header hint text (or its footer key hint text), because the hint strips set only an accessible label
without an accessible value on a Label node. Details: In
crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1339-1342 (and pre-existing footer_hints at lines 1369-1372),
`header_hints` attaches `.role(Role::Label).aria_label(label)` without `.aria_value(label)`. In pinned
`gpui-pre-0.3.12/src/elements/div.rs:3595-3627`, `.aria_label(...)` sets only `node.set_label(...)` and leaves
`node.value` as `None` (by contrast, GPUI's own `Text` element in `elements/text.rs:197-199` calls
`node.set_value(...)`). In pinned `accesskit_consumer-0.38.0/src/node.rs:727-729`, `label_comes_from_value()` returns
`true` for `Role::Label`. Consequently: (1) on Linux, `accesskit_atspi_common-0.19.1/src/node.rs:38-44`
(`NodeWrapper::name`) checks `if self.0.label_comes_from_value() { self.0.value() } else { self.0.label() }`, returning
`None` and ignoring `node.label()` completely; (2) on macOS, `accesskit_macos-0.26.3/src/node.rs:44, 323-339, 536-553`
maps `Role::Label` to `NSAccessibilityStaticTextRole` (`AXStaticText`), whose `accessibilityValue` (`AXValue`, what
VoiceOver reads for static text) returns `None`. This is the exact issue documented elsewhere in the codebase
(`crates/gui/farhelm-gui/src/host_text.rs:479-481`, `crates/gui/farhelm-gui/src/terminal/tunnels.rs:998-1001`,
`crates/gui/farhelm-gui/src/approvals/card.rs:468-492`, `crates/gui/farhelm-gui/src/settings/card.rs:112-123`). The new
test `each_hint_strip_reads_as_one_sentence` in
`crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:2032-2075` only asserts `strip.role` and `strip.label`,
never `strip.value` (unlike `tunnels.rs::assert_accessible_warning`, which asserts `node.value` for every
`Role::Label`). Verify by inspecting `node.value` on `quick-switcher-hints` and `quick-switcher-footer-keys` in
`each_hint_strip_reads_as_one_sentence` (it is `None`). Fix by setting `.aria_value(label.clone())` alongside
`.aria_label(label)` in both `header_hints` and `footer_hints`, and asserting `strip.value` in
`each_hint_strip_reads_as_one_sentence`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `dialogs-focus-and-rename/f2` (finding), group `dialogs-focus-and-rename`, findings log line 2
