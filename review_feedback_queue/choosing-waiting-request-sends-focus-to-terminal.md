# Opening another waiting request from the keyboard throws focus into the session's terminal

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

With several requests waiting, a keyboard user tabs to a waiting request and presses Enter to read it. The request
opens, but focus leaves the cards and lands in the session's terminal. The Tab or Enter they press next to reach that
card's buttons is typed into the agent instead, and since a terminal keeps Tab, they cannot simply tab back.

## Details

Bucket: `high`. The keys pressed next go to the agent's terminal instead of the card, and an Enter there can submit or
accept something. The reviewer said other. The higher bucket is used because the keyboard route to a waiting card fails
every time here. It could be highest if a stray fresh Enter accepting an agent's prompt is counted.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S0XCJ's accepted gap ("because focus returns home on its own, a key can occasionally
land in a terminal unexpectedly") may be read to cover this, and R-EN4P4 describes the result in general terms. Neither
discusses a request the user just chose to open.

Location: `crates/gui/farhelm-gui/src/approvals/region.rs:287`

the header's click handler calls Region::choose (region.rs:287-291), which sets the choice and re-observes; it takes no
window and moves no focus. The chosen request is then filtered out of the waiting headers (render: others excludes the
expanded id), so the focused header button, whose element id is approval-\<id>-waiting, is no longer drawn. GPUI reports
focus lost and focus::recover (focus.rs:2071) sends it home when no dialog is open; with a session open that is its
terminal. R-Y35VV: a focused terminal keeps Tab, Enter and ordinary keys. The user's own Enter was a press on a card,
not a dismissal, so nothing about it says they are finished with the cards. A held Enter on an answered card takes the
same recovery, but here the request is still waiting and a fresh key, not only a held one, goes astray. Test:
a_header_chosen_from_the_keyboard_opens_its_card_and_pauses_the_answers (region_tests.rs:1077) presses Enter on the
header, then uses mouse clicks for the rest, so it never looks at where focus went although its doc cites keyboard
reach.

Verify: in that test, read the focused control after Enter; it should be the stand-in terminal once that is the window's
home. Fix: when a header held focus as it was chosen, move focus into the opened card (its first control, or a stop on
the card), leaving focus alone for a mouse press that did not take it.

Reviewer's bucket suggestion: other. Needs several waiting requests and keyboard navigation; the stray keys are usually
a Tab or Enter, though Enter in an agent's terminal can submit or accept something. Confidence: confirmed from source
(not executed). Possible cover: layers/CONTRACT.md R-EN4P4, 'a focused card control going away sends focus into the
topmost dialog, or home', describes this result in general terms and does not discuss a header the user just chose.
CONTRACT/keyboard-focus.md R-54J4H's known gap is about shortcuts that reach a waiting item, not about losing focus from
one.
