# An approval card can hide the whole initial prompt below its fold with nothing saying it holds one

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent asks to start a session with a first message, that message is the last box on a card whose middle part
scrolls while Allow stays in view. In a small window, or for a clone, the message can be entirely below the visible
part. The heading says only "Start a new session", so the user can allow a session without knowing that it will be sent
instructions.

## Details

Bucket: `highest`. The user can approve starting an agent with instructions they were never shown, and nothing says that
there are any. The higher of two readings: the prompt can be reached by scrolling and Allow does only what the card
holds, which argues for high. The fold position is estimated, not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-1/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-ZGZWJ and R-J2DEK make the body scroll and R-2Q33Z asks for the prompt in a scrollable
block, but none says that hidden content may go unmarked. The filter "Dialog explanations out of view but reachable by
scrolling" doesn't fit: this happens at ordinary window sizes, and what is hidden is the content being approved.

Location: `crates/gui/farhelm-gui/src/approvals/card.rs:145`

card() puts the facts, then the boxes, then the notes in one overflow_y_scroll body between the pinned header and answer
bar (card.rs:120-190). Neither the body, focus::scroll_region nor the vendored GPUI draws a scrollbar or other mark.
facts() pushes 'initial prompt' last (model.rs), after the command and resume command, or after wrapper, command and
resume command. summary() returns the same heading for Launch and LaunchWithPrompt, so the prompt box is the only sign
of a prompt. The fixed wrapper note comes after the boxes too, but its box is labelled 'Agent-supplied wrapper' and
drawn first. Size, estimated from the source constants and not measured: the region's cap is at most 75% of the pane
(region.rs place()), and the pinned parts take about 140 px. The default window is 1100 by 760 and the smallest 720 by
560 (bootstrap.rs:64-69), which leaves a body of about 430 px and 280 px at most. A plain agent launch has about 165 px
of facts, and each box needs 91.6 px at its least, so the prompt box starts about 373 px down. At 760 px the user sees
its label and about one line. At 560 px it is wholly hidden. At the default size it is also wholly hidden for a clone
(three more rows) or when several other requests wait (their list takes up to 116 px from the card). Region test
long_boxes_give_way_before_the_body_scrolls_and_then_the_answers_stay asserts that at 500 px the body overflows with
Allow and Deny in place; no test asks whether the user can tell. Verify: draw the launch-with-prompt fixture at 720 by
560 and compare the prompt box's bounds with the body's. Fix: mark a body that overflows (the shared scrollbar, or a
line naming what is below), and say in the pinned header that the request carries a prompt. Reviewer's bucket
suggestion: highest if hidden lines inside one of the card's text boxes are rated highest, since here a whole labelled
part of the consent text is unseen; otherwise high, because it is reachable by scrolling or Tab and Allow does only what
the card holds. Confidence: likely; the missing cue, order and headings are confirmed from source, the exact fold is
estimated. Nothing was run. Possible cover: R-ZGZWJ and R-J2DEK make the body scroll with the answers pinned, and
R-2Q33Z asks for the full prompt in a scrollable block. None says the overflow may go unmarked. Related and separate:
lines hidden inside one of the card's text boxes, and a refusal's reason drawn below the fold of the same body.
