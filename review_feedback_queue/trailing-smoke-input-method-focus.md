# The input-method smoke check can pass with focus still on Fixture 2

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

On Linux the smoke test can type into an earlier session and count its reply as success even if the new session never
took focus.

## Details

Review report terminal-1/l3 on 7a67af7c89c0aee9056dfb9dd89d315a51b71557

Revision adds the explicit focus premise. scripts/gui-e2e-smoke.py:54-59 states that the preceding steps leave Fixture 2
open with terminal focus and forbids touching that area's sessions. CONTRACT/keyboard-focus.md:662-666 R-CAC7H requires
the chosen session's terminal to take focus. scripts/gui-e2e-smoke.py:54-57,456-457 requires the step's own session.
Check the ordered run at 36,242-252,339-351,353-393,402-405. Fixture 2 already echoes, menu steps need no new terminal
and Linux skips the paste receiver. The new helper at 260-271 checks any focused terminal textbox. At 458-470 the title
identifies the row only. scripts/gui-agent.py:974-984,999-1003,2367-2374 gives both sessions the same basic program.
crates/gui/farhelm-gui/src/terminal/attached.rs:5500-5531 reads whichever terminal has focus. If the row fails to switch
panes, all three observations (ready, textbox, echo) still match. This pre-existing ambiguity survives the changed focus
check, which still exercises text input but cannot establish its claimed handoff. Require a receiver-specific screen
marker before typing and report the focused screen on timeout. See scripts/gui-e2e-smoke.py:497-506,1826-1834 for
related distinctions.

Suggested bucket: other, test coverage only. Confidence: confirmed from source. No execution or claim that the product
fails to switch.

Possible cover: none

Proposed drop: none
