# Approval buttons can move under the pointer without a pause, so Allow can become Always allow

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An approval card sits just below the bands and lines above the terminal. When one of those appears or goes away, the
card moves and its buttons stay live. In a pane narrow enough to stack the buttons, a click aimed at Allow can land on
Always allow, which gives that host's agents a lasting permission instead of approving one request.

## Details

Bucket: `highest`. A slipped click can store a standing permission for a host's agents that the user did not mean to
give. Uncertain: the button positions were worked out from source and not measured in a running window, so if the wrong
button never lands under the pointer this is other. The permission can be turned off in the host's settings.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/c7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-5NHH8 (CONTRACT/helm-connection.md) accepts 'An action taken in the sub-second window
before the screen updates'. Here the click comes just after the screen has changed, so its trigger doesn't match.
R-YT23K says that the approval cards' 700 ms pause still holds against early input. R-6DGH0
(CONTRACT/agent-cli-approvals.md) says only when that pause runs, not that a moved button is acceptable. FILTER.md's
sub-second race filter excludes security consequences.

Location: `crates/gui/farhelm-gui/src/approvals/region.rs:281` (what the pause is told),
`crates/gui/farhelm-gui/src/approvals/answers.rs:73-103` (when it restarts)

The answer buttons pause for 700 ms so that a click already on its way can't answer something else. `Arming::observe`
restarts that pause only when the waiting IDs or the expanded ID change. A card that stays the same but moves does not
restart it.

The card does move:

- `place` (`region.rs:118`) puts the region's top at the top of the tracked terminal area plus a margin.
- The session pane draws its lines, the trust band, the hook band and the stale-session band above that area
  (`crates/gui/farhelm-gui/src/session_pane.rs:1138-1157`). Any of them appearing or going away moves the area, and the
  card with it.
- A refusal line also adds height to the card's body, and dismissing the late-answer notice above the card moves it.

Why the distance matters: the answer bar wraps (`flex_wrap` with an 8 px gap, `answer_bar` in
`crates/gui/farhelm-gui/src/approvals/card.rs:738`). Allow comes first, then 'Always allow on \<host> only' where it
applies, then 'Always allow from \<host>' (`answers`, `approvals/model.rs:1288`). In a narrow pane an Always allow
button can start a row below Allow, at the same left edge. The smallest trust band is two times 10 px of padding plus an
18 px line (`session_pane/trust_band.rs:70-71`), which is about 38 px. That is close to one button row plus its gap (12
px text and 6 px vertical padding, `theme.rs:609`). So when such a band goes away, the card moves up by about one row,
and a click aimed at Allow can land on the button below it.

An Always allow turns on the host's setting before it approves the request (R-J5RH7), so the slip outlasts the card.
Card kinds that need a direct Allow don't offer it.

Rules: R-6DGH0 says 'The answer buttons pause for 700 ms whenever the waiting list or the expanded request changes', 'so
a click already aimed at the previous request cannot answer the next one'. A moved card is outside that text. R-G9KB0
says that an action uses 'the target, consent and preconditions of the frame the user was shown', which speaks against
it.

Caveats: the click still answers the request on screen, with the button drawn under the pointer at that moment. When the
card's height is limited by the space below it, the answer bar may stay where it is. No sequence was measured that puts
Always allow exactly under a pointer that was over Allow.

How to verify: in a GUI test, show a card in a pane narrow enough to stack the answers, note the bounds of Allow, remove
a band above the terminal, and look at which button now covers those bounds and whether the pause restarted.

Fix: restart the pause when the answer bar's drawn position or size changes, or ignore a press whose button has moved
since it was last shown for the full pause. Then extend R-6DGH0 to say so.

Confidence: confirmed from source that the card moves without a pause; the exact button positions are likely, not
measured. Nothing was executed.
