# An approval card can show only the first lines of an agent's command with no sign that more follow

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to start a session with a long command, prompt or resume command, the card shows only its first
lines, six at most and two in a short window. Nothing drawn on the card says that more lines are hidden. A user can read
what looks like the whole command and allow lines they never saw.

## Details

Bucket: `highest`. The user can approve commands chosen by an agent that they never saw, with no sign that lines are
hidden. The higher of two readings: all the text can be reached by scrolling, which argues for high. That the last
visible strip shows no part of the next line rests on estimated font metrics.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-2/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-NXJE0 (CONTRACT/agent-cli-approvals.md) asks for "a bounded, keyboard-scrollable box
that keeps all of their text". That is met, and it does not say that hidden lines may go unmarked. The filter "Dialog
explanations out of view but reachable by scrolling" doesn't fit: a seven-line command is not unusually large, and what
is hidden is the content being approved.

Location: `crates/gui/farhelm-gui/src/components/scroll_box.rs:145`

The shared scroll box draws a frame around an overflow_y_scroll element and nothing that depends on whether its content
overflows (crates/gui/farhelm-gui/src/components/scroll_box.rs:145-201). It adds no scrollbar, and the vendored GPUI
draws none for a scrolling element; its scrollbar_width only reserves layout room (vendor/gpui/src/style.rs:1200-1203).
The approval card puts commands, resume commands, wrapper words and prompts in this box
(crates/gui/farhelm-gui/src/approvals/card.rs:661-701, model.rs:827-888 and 934-958). The only words about more text are
the hover help 'Full \<label> (scroll to read more)' (card.rs:676), which needs a hover or keyboard focus and is the
same for a text that fits. Both height limits end between lines. By calculation, the most is 9.6*16+14 = 167.6 px
(card.rs:681): 2 px of border, 6 px of top padding, six lines of 25.6 px (card.rs:110), and a last 6 px strip. The least
(card.rs:115) is the same sum with two lines. The strip shows only the top 6 px of the next line, which is about the
blank space above its letters, so the cut looks like bottom padding. A height between the two limits can cut through a
line, which would be a hint. Route: an agent's launch request with a multi-line command, on a host that asks for
commands but not before YOLO launches (R-8C1PK refuses command launches on the others). A command with line breaks
passes validation: card_tests.rs:352-383 asserts that for a two-line command. The answers are gated only by the pause
and by a request in flight (card.rs:757-809), not by whether the text was scrolled. A template write's command goes in
the same box (model.rs:951). Why it is wrong: the card is where the user consents to exactly this text. The same file
keeps carriage returns visible so that a separate command cannot look like a continuation (card.rs:659-660); a separate
command below the cut is not shown at all. Verify: read the box and card code above, or draw a card whose command has
seven short lines at a roomy window size and compare it with a six-line one. Fix: draw a cue whenever the box overflows,
such as the shared scrollbar or a 'N more lines' line, and test that a box that overflows looks different from one that
fits.

Reviewer's bucket suggestion: highest. The missing sign weakens an approval of commands an agent chose. Uncertain: the
text is all reachable by scrolling, and a careful user may try that, so high is arguable.

Confidence: likely. Confirmed from source: no overflow cue, line breaks admitted, answers not gated. Unverified: that
the last 6 px strip shows no recognizable part of the next line, which rests on my estimate of the font's metrics.
Nothing was executed.

Possible cover: R-NXJE0 (CONTRACT/agent-cli-approvals.md:465-469) asks for 'a bounded, keyboard-scrollable box that
keeps all of their text' and R-2Q33Z for the full prompt in a scrollable block. Both are met. Neither says that hidden
lines may go unmarked.
