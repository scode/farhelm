# Approval cards cover the open session's header and tabs once it drops off its host's listing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a host with more than 500 sessions, an old session the user has open can stop being listed while its pane and tabs
stay on screen. A request arriving then puts its card at the very top of the main area, over the session's title row and
tabs, instead of below them.

## Details

Bucket: `other`. It needs a host past its 500-session listing cap. The card is misplaced but can still be answered.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-approvals-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: approvals/INTERNALS.md R-FRGHE says "a session is open" means a session is selected and
still listed, which describes this code. It neither mentions the cut-off case nor accepts covering the tabs.

Location: `crates/gui/farhelm-gui/src/approvals/region.rs:623`

session_open (region.rs:623-634) decides whether to read the terminal area's anchor by asking the store for a SessionRow
of the selected key. The helm removes that row and sends CollectionMeta::selected_cut when the open session's own read
was cut at its host's cap (ui_channel/CONTRACT.md R-CTQCG); the window deliberately keeps the session selected and its
pane mounted (session_pane/carried_tests.rs:371, a_carried_session_cut_away_on_its_own_host_stays_open;
session_pane.rs:985-1001 mounts from self.mounted, not from the row) and still draws the terminal-area tracker every
frame (session_pane.rs:1157). So the anchor is live, but area_top is None and place() uses the pane's top
(region.rs:130, :471-479). The region occludes, so the tab strip and header actions under the card cannot be pressed
while the request waits. Contradicts R-PMH0P (the card sits below an open session's tabs) and R-WSGMQ (the rest of the
app stays usable at ordinary sizes).

Verify: with_a_session_open_the_region_starts_below_its_tabs plus a push that removes the open session's row with
selected_cut true. Fix: treat a session as open while the pane has it mounted (or while the metadata says selected_cut),
or have the session pane say so when it hands over the anchor.

Reviewer's bucket suggestion: other. Needs a host past its listing cap; misplacement only, the card stays answerable.
Confidence: confirmed from source (not executed). Possible cover: approvals/INTERNALS.md R-FRGHE says '"a session is
open" means a session is selected and still listed', which describes this code; it does not mention the cut case or
accept covering the tabs, and under R-STXSN the product part (R-PMH0P) governs.
