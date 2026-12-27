# A bulk Replace can authorize closing newly opened tabs in a changed row below the fold without any visible change

Reviewed commit: 4270f75cf0b99193a0d559a0186ac66bf901386e

## TLDR

After reviewing the list and returning to its top, a user can confirm the same-looking batch while a session further
down has gained its first shell. That shell can be ended without a visible update.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l19` at `crates/gui/farhelm-gui/src/session_list/bulk.rs:1675`.

In crates/gui/farhelm-gui/src/session_list/bulk.rs:412-430,464-495,678-699,1663-1684, consider a long list of exited
non-resumable sessions, the first with tabs so the question opens. A later row gains its first tab before confirmation.
The new guard is AgentEnded instead of NothingAlive. Only that row's consequence announces the change (:1865-1869),
while :1739-1753,1770-1796 leave count, title, answer and help identical. The body scrolls separately from the footer
(components/dialog.rs:533-562,672-716). prompt.rs:1033-1045,1063-1072,1196-1226 replaces the body and counts a presented
frame without checking visibility of that row or moving to it. A fresh Enter after presentation can therefore accept the
wider guard. Compare the guard assertions in bulk_start_tests.rs:711-714 with a tab update below the viewport. Announce
increased consequences in a persistent summary and identify affected sessions or require reviewing changed rows before
authorizing them.

Suggested bucket: highest, newly authorized shell termination.

Confidence: confirmed by source for an overflowing list with a later row out of view. No execution.

Possible cover: R-16YDR provides manual scrolling, R-G7ACS requires rewording, R-45WFZ gates answers by presentation and
R-9BG71 protects a session shown with no tabs. None states that changed permissions outside the viewport may go
unannounced. Related to keys-1/l17 but a separate dialog and guard update. Unlike f2 the change is before confirmation.

Proposed drop: none Route verification: crates/farhelm-helm/src/sessions.rs:5751-5764 permits a prior timed-out tab open
to complete, and crates/farhelm-supervisor/src/service/core.rs:15847-15866 accepts an Exited agent with its final
screen. bulk.rs:1230-1261,1284-1306,1335-1342 holds only after confirmation. bulk_start_tests.rs:794-825 models the tab
appearing, but also changes the title by making another row resumable. Keep all actions unchanged here. R-7KJS4 permits
another tab after a tab-naming prompt. R-MVW5B (CONTRACT/destructive-consent.md:313-314) defines this per row, and this
particular row previously showed no tabs.
