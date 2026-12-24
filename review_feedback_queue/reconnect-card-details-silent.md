# The reconnect card tells screen readers only its heading, not that it retries or when

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a session's connection drops, the card over the terminal shows that Farhelm reconnects by itself, which attempt it
is on and how long until the next. A screen reader gets the heading and the Reconnect now button, but none of that. The
'Loading sessions…' line in the main pane, and the session list's own one-line states ('Loading sessions…', 'No
sessions'), are not exposed at all.

## Details

Bucket: `other`. Only screen reader users are affected, and the card's heading and Reconnect now button are exposed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: None of these lines is among R-R42A3's named gaps.

Location: `crates/gui/farhelm-gui/src/terminal/chrome.rs:289`

components/status_card.rs leaves the accessible status to whoever draws the card (its module doc).
terminal/chrome.rs:252-325 (reconnect_card) names only the scrim, with the heading's words
(aria_label(RECONNECTING_TEXT), line 310). The explanation (289, RECONNECT_EXPLANATION) and the phase line (297,
reconnect_line(status): 'Reconnecting in Ns (attempt n of m)…', 'Retrying every Ns…') are plain string children of divs
with no role, which GPUI leaves out of the accessibility tree (vendor/gpui/src/elements/text.rs:183-189;
div.rs:2019-2025). The card serves terminals (terminal/attached.rs:2198) and direct agents (direct_agent/view.rs:9061).
Its sibling, the unreachable-host card, does expose the matching lines: its explanation and detail are HostSentences,
which name themselves (session_pane/unavailable.rs:143-144). The other caller of the status card, the Delete scrim, is
fine: its whole text is its name (session_pane.rs:1206-1213). Same cause, no role at all: session_pane.rs:1233-1238 and
session_list.rs:1525-1532 (status_line, used at 1122). R-R6TZG (CONTRACT/keyboard-focus.md) requires all status text to
be exposed, and none of these is among R-R42A3's known gaps. The card's test,
terminal/attached/tests.rs::a_dropped_stream_shows_the_reconnect_card_over_the_kept_screen, checks painted text only.
How to verify: look in the accessibility record for the explanation's words while the card is up. Fix: give each line
the label role and its words as the name, as the sibling card does. The phase line changes with each attempt and wait,
so decide whether it should be announced or only readable.

Reviewer's bucket suggestion: other; affects screen-reader users only, and the heading and button are exposed.
Confidence: confirmed from source; not observed running.

Possible cover: none known. The quick-launch pill, the loading lines, the confirmation questions and the window notices
have the same cause, and one fix could cover them.
