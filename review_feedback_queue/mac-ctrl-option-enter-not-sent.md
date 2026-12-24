# On a Mac, Ctrl+Option+Enter and Ctrl+Option+Tab do not reach the terminal program as keys

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, pressing Ctrl+Option+Enter or Ctrl+Option+Tab in a terminal does not reach the program as that key. The same
chords work on Linux and worked in the old app.

## Details

Bucket: `other`. The chords are rare and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:175`

`vendor/gpui_platform_macos/src/events.rs:385-391` gives Tab a `key_char` of tab and Enter a `key_char` of newline
whatever modifiers are held. In `map_key`, the Ctrl+Alt text rule at `keys.rs:175-179` compares `key_char` with the key
name. "\n" differs from "Enter" and "ENTER", and Control and Alt are both held, so it returns Text { cancel: false }
before `client_action` runs. Unlike the neighbouring rules it has no kc guard for printable keys. The test
`appkit_named_key_character_does_not_bypass_key_mapping` (`src/tests.rs:777`) states the intended rule, that the
text-difference filter applies only to printable keys, but checks only plain and Shift Enter.

The expected result is Send: `client_action` sends keyCodes 9 and 13 for every modifier set, and the supervisor's table
gives Ctrl+Alt+Enter ESC CR (`crates/farhelm-supervisor/tests/fixtures/grid-keys.jsonl:90`) and Tab a tab byte (line
66). `native_projection` sets `key_char` to None for named keys (`src/tests.rs:205-287`), so the fixture replays cannot
reach this path.

The key instead propagates to AppKit's input context (`vendor/gpui_platform_macos/src/window.rs:3134-3148`). What AppKit
does with it was not established, so whether anything is typed is unknown.

Linux is unaffected: control characters are excluded from `key_char`
(`vendor/gpui_platform_linux/src/linux/platform.rs:1613-1615`).

Verify: `map_key` on `Platform::Mac` with key "enter", `key_char` Some("\n"), control and alt set returns Text instead
of Send.

Fix: limit the rule at `keys.rs:175-179` to printable keys (kc >= 48, or `key_char` without control characters), and
extend the AppKit test to these modifiers.

Confidence: likely; the mapping result follows from source, but the behavior on a Mac was not observed.
