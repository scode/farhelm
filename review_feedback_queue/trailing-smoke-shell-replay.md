# The smoke test can send its shell readiness command before replay completes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The host-add smoke test can time out because it types its first command while the terminal is still connecting.

## Details

Review report terminal-1/l1 on 7a67af7c89c0aee9056dfb9dd89d315a51b71557

Synthesis confirms the missing readiness check and narrows the attribution. scripts/gui-e2e-smoke.py:1764-1769 calls the
new helper at 260-271 immediately after the row click. Its only gate is a focused textbox.
vendor/gpui-agent/crates/cli/src/snapshot.rs:159-164,263-267 uses driver text input registration from
vendor/gpui-agent/gpui/gpui-agent/src/lib.rs:446-447 and vendor/gpui/src/window.rs:6596-6612.
crates/gui/farhelm-gui/src/terminal/attached.rs:2891-2911 registers it even in the frame that first measures the pane.
Fitting opens the stream afterward (1121-1150). Only the accessibility role waits for live at 3202. The single-argument
type command at vendor/gpui-agent/crates/cli/src/main.rs:409-438 reads a tree and sends text, with no wait for replay.
vendor/gpui/src/window.rs:4872-4880 reports successful insertion when a handler exists, even if
attached.rs:5306-5313,1662 discards the command before replay_complete commits the screen and sets live at 1362-1365.
Trace the interval from first paint to replay to verify. Require an identity-specific live observation for the newly
selected shell before typing, then retain the response assertion. Include focus and terminal state on timeout, since
scripts/gui-e2e-smoke.py:234-239 reports only the expired wait. Earlier targeted typing also lacked a live guarantee.
The defect is in the new readiness helper's use as the sole gate here, not a new product regression. The spawner has a
separate fresh screen wait at 1826-1835.

Suggested bucket: other, intermittent test-only failure. Confidence: confirmed by source. No execution or evidence of
frequency.

Possible cover: none

Proposed drop: none
