# A returning menu can accept a misplaced click

Reviewed commit: 4ff332644007c5a6aae2bce3a8c7a25a91097394

## TLDR

If the command menu moves and returns quickly, a click intended for Model can run Clear while the agent is idle. The
exact timing has not been observed.

## Details

Later fix for queue loss only. R-QHC43 refuses /clear during work or while messages wait. bare-slash-enter-runs-clear
concerns Enter on a prefix. Clicking a returned menu too soon after a rejected frame can still run an unintended idle
command. R-51AQN expressly requires the delay even on return. See `CONTRACT/direct-agents.md` (R-QHC43: The
slash-command menu), `review_feedback_queue/bare-slash-enter-runs-clear.md` (Details),
`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (R-51AQN: The slash-command menu's lifecycle).

### Evidence at the reviewed revision

Later fix for queue loss only. R-QHC43 refuses /clear during work or while messages wait. bare-slash-enter-runs-clear
concerns Enter on a prefix. Clicking a returned menu too soon after a rejected frame can still run an unintended idle
command. R-51AQN expressly requires the delay even on return. See `CONTRACT/direct-agents.md` (R-QHC43: The
slash-command menu), `review_feedback_queue/bare-slash-enter-runs-clear.md` (Details),
`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (R-51AQN: The slash-command menu's lifecycle).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `composer-1/l8` at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:2189`.

crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:681-695 requires 400 ms after the lower edge moves. Trace an
already settled open menu over an active conversation. The strip gets taller, raising the menu, then shrinks back with a
command list change before the raised frame's callback. The raised frame can have been visible (slash.rs:1950-1960), but
lines 2143-2152 skip it because the command rows changed. The returned frame compares its bottom to the original bottom
at 1915-1918,2189-2195 and sets no timestamp. Its placement now matches the latest draw, so 1727-1755 permits an
immediate fresh press. The older placement guard protects only until admission. Track lower-edge changes across
intervening draws separately from row admission and start the wait on admission even when the edge moved back. Check a
skipped intermediate frame against the timing assertions at tests.rs:26968-26977. CONTRACT/direct-agents.md:902 and
view.rs:113 describe the queue loss. Additional source validation: a pane height change of one row and back also
suffices, with the same number of short commands and one renamed. Use a tall pane, bare slash, stable attachment and
ready agent with work queued behind an active turn. acp.rs:4619-4627 publishes a command update and transcript.rs:1425
replaces metadata. view.rs:5148-5164 and slash.rs:1814-1824,2294-2306 include the changed name in the comparison. The
callback can reject the raised frame even if it was presented. The menu can return with /clear where /model stood
(slash.rs:226) without another raised draw. A new press after admission and release on /clear passes
view.rs:5248-5249,5287-5305,5394-5448. crates/farhelm-supervisor/src/direct_agent/runtime.rs:1595-1598 and
acp.rs:5557,3132-3153 remove queued work even when a turn precludes starting a new conversation. This is a gap in the
newly promised guard, not a claim that the older menu had that protection.

Suggested bucket: highest, queued prompts are user work.

Confidence: confirmed by source for this event ordering, no execution. The timing window is narrow.

Possible cover: R-51AQN and R-TS3VJ describe the callback limitation but do not waive the movement wait.

Proposed drop: none

### composer-2/l2 — A rejected presentation callback can skip the moved-menu delay and let a misplaced Clear discard queued work

`crates/gui/farhelm-gui/src/direct_agent/slash.rs:2150`

Commit `4ff332644007c5a6aae2bce3a8c7a25a91097394`

A brief activity line can shift Clear under a click intended for Model without the promised pause.

Source only. In crates/gui/farhelm-gui/src/direct_agent/slash.rs:2143–2152 a changed command list rejects a presentation
callback even if its frame reached the screen (tests.rs:27079–27085 explicitly acknowledges this). Consider a settled
idle menu over /, a shown working frame with the menu raised, and a command list change of unchanged length before that
callback, with the turn ending before the next draw. The callback rejects the raised frame because Rows includes IDs
(1816–1822). The next admitted frame is back at the idle bottom, so 2178–2184 never starts the timer. Its placement now
matches and 1727–1755 admits a click at once. tests.rs:27053–27076 checks each direction alone.
view.rs:5237–5249,5296–5306,5394 maps the clicked row to NewConversation. R-51AQN requires 400 ms after movement. Track
possible bottom changes independently of row admission, including rejected presentations. Verify by tracing the two
callbacks with a same-size row replacement. Synthesis with l10 changes severity. Keep a ready turn running with
substantial queued prompts throughout. tests.rs:27021–27042 establishes that a permission request raises an open / menu.
Use a tall pane with enough advertised commands for a lower command to occupy the original Clear position. If another
viewer answers the request and a command changes before admission, the raised frame can be rejected and the next frame
return to the old bottom. See view.rs:5148–5164,8516–8519,10221–10268. The changed placement at slash.rs:2104–2117 only
blocks presses until that next admission, whereas the movement timer must last 400 ms. view.rs:5416–5437 dispatches
Clear even during work. crates/farhelm-supervisor/src/direct_agent/acp.rs:3132–3172 explicitly discards a nonempty queue
even if the active turn prevents a new conversation. CONTRACT/direct-agents.md:902–916 specifies that discard. Track
changes in bottom across draws separately from row placement, including rejected frames, and arm the timer on the next
admission.

Suggested bucket: highest, possible loss of queued user work.

Confidence: likely from source. Actual intermediate presentation, overlapping row bounds and event timing are
unobserved. Loss depends on a user pressing Clear in the interval while aiming at a previously visible command and the
queue still containing work.

Possible cover: R-TS3VJ and R-51AQN do not waive this delay. l10 merged here.

Proposed drop: none

### Related checks

composer-2/l10 (crates/farhelm-supervisor/src/direct_agent/acp.rs:3132-3172). Merged into l2. The premise that the turn
must end for the menu to return is refuted by GUI direct_agent/tests.rs:27021–27042 and view.rs:8516–8519. Discard
during active work is explicit in acp.rs:3132–3172. Not a separate defect.
