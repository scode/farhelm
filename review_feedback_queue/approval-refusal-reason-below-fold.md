# On a tall approval card, the reason an answer was refused appears below the visible part

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an answer fails (for example Always allow, because the host now runs a different install), the card stays up and is
supposed to say why. On a long card in a modest window the message is drawn at the end of the scrolling part, out of
sight. The user sees the buttons go busy and come back, with no explanation.

## Details

Bucket: `other`. These answers fail rarely, and scrolling reaches the message.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-ZGZWJ lets the body scroll but says nothing of the refusal. The filter "Dialog
explanations out of view but reachable by scrolling" was considered and not used: the window need not be unusually small
(under about 850 px high), and the lost text is a failure's reason that R-J5RH7 requires.

Location: `crates/gui/farhelm-gui/src/approvals/card.rs:158`

card() appends the refusal to the scrolling body after the facts, every long-text box and the lead note
(card.rs:144-171); only the header, From line and answer bar are pinned (R-ZGZWJ). Region keeps the body's ScrollHandle
while the card stays expanded (region.rs:347-352) and nothing moves it when a refusal appears; focus::scroll_region
(focus.rs:1371) scrolls only for focus moves, and the refusal is not focusable. Estimate from the source constants: a
launch card with command, resume command and prompt needs about 275 px of boxes at their minimum (card.rs long_text
min_h 91.6 each), about 170-200 px of facts and about 150 px of pinned parts, over 600 px in all; the cap is 75% of the
pane (region.rs CAP_SHARE), so it overflows in windows under roughly 850 px high, sooner for a clone or wrapper card or
with a waiting list below. Route: such a card, press Always allow, helm answers 409
(crates/farhelm-helm/src/approvals.rs, 'the requesting host now reports a different install') or a store/transport
failure. R-J5RH7: the card stays up with the reason; R-0GZCQ: failures surface. For screen readers the reason is marked
as an alert, but R-R42A3 lists "the reason an answer was refused" among the approval text that reaches no assistive
technology yet. Tests: a_refused_answer_shows_its_reason_as_an_alert (card_tests.rs:670) draws one launch card alone,
unmeasured and without a height cap, so it cannot see this; the region tests never show a refusal.

Verify: region test with the launch-with-prompt fixture at 960x500, reply 409 to an answer, check the refusal's bounds
against the body's. Fix: pin the refusal next to the answer bar, or scroll the body to it when it first appears.

Reviewer's bucket suggestion: other (rare failures, message reachable by scrolling). Confidence: likely; the layout sums
are estimated, not measured. Possible cover: R-ZGZWJ lets the body scroll but does not mention the refusal; the old app
may have placed it the same way.
