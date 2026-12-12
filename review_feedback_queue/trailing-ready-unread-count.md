# A shorter Ready snapshot can reduce the existing new-lines count

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A shorter snapshot on reconnect can reduce the unread line count even though you have not read those lines. After
Restart it can miss subsequent messages too.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

### A shorter Ready snapshot can reduce the existing new-lines count

Reviewer `ready/r19`, log line 54, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1074-1090,3197-3211`

TLDR When an agent finishes setup during a reconnect, the number of new lines a scrolled-up reader was already told
about can shrink.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:1074-1090 rebases seen_end with saturating_sub(pending) and
:3197-3211 reports appended minus that unsigned baseline. crates/gui/farhelm-gui/src/direct_agent/transcript.rs:257-287
rebuilds using the snapshot phase, so when it is the first Ready, startup notices hide without the live fold adjustment
at :353-375. A reader above the bottom on a short initial set of notices can accrue more startup lines and a long load
replay before disconnecting. If the initial visible count was smaller than all notices hidden, pending exceeds the
rebuilt count even with every replay row retained. The subtraction clips the baseline at zero and undercounts.

R-Q76YA INTERNALS.md:175-180 says “the rows counted as new just before the snapshot are still counted after it”. The
exceptions at :169-174,179-180 concern scroll position and lines received while detached, not already counted lines. Tip
view.rs:1113-1136,3338-3355 unchanged. Preserve pending independently or allow a signed baseline.

Check a first Ready on reattach with the reader still scrolled up, no new output while away.

Bucket other, confirmed by source arithmetic only.

possible_cover no express acceptance of losing existing counts. No actual transcript loss. proposed_drop false.

### A Ready snapshot can stop the new-lines counter counting later live output

Reviewer `ready/r39`, log line 105, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:3197-3211`

TLDR After a Restart replaces history, a scrolled-up reader can get no new-lines indicator for later messages, even when
the count was zero before reconnecting. Reviewed
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:257-287,713-724,824-845 retains the old net rows added by opening
drawers across a rebuild but omits checkout lines when the snapshot first says Ready. view.rs:3206-3211 clamps the
resulting negative total to zero on every later draw. At pinned f677bd92fbe8e8a2e05117c293808c31e9ce5f61 GUI
transcript.rs:257-287,720-730,831-853,901-916. A reader can expand multiple multiline thoughts in the carried transcript
while starting. A load replaces that history, retaining the checkout notices (supervisor
direct_agent/acp.rs:801-816,873-875,1749-1751 and runtime.rs:1002-1025, R-TK73X CONTRACT/sessions-restart.md:251-254).
On a first Ready by snapshot let the replacement still fill a pane, with more old expansion rows than retained visible
rows but fewer than would be present with the checkout notices. No GUI trim is required. Even starting at bottom, then
scrolling up, GUI view.rs:3338-3355 returns zero both before and after a new live row until the shortfall is made up.

R-Q76YA GUI INTERNALS.md:182-188,205-210 requires the pill to count new output, apart from folds and arrivals while
detached. Rebase the retained fold adjustment itself at snapshot time or keep the running total signed through
subtraction.

Check new live messages after an initially zero count.

Bucket other. Confirmed by source arithmetic given these dimensions and replacement history, no runtime or particular
vendor behavior assumed. The clamp and carry predate this patch (002ce5d86db1965e902ad4f68eaa96cd4bb50438
view.rs:2926-2931 and transcript.rs:199-225), the new trigger is hiding the checkout rows at first Ready.

possible_cover r19 related but only concerns an existing pending count clipped by the separate saturating_sub at tip
view.rs:1133-1136. A fix just preserving pending will not fix this. proposed_drop false. Narrow attribution to checkout
notices arriving DURING session/load, after Rehydrate::Begin. Parent 002ce5d86db1965e902ad4f68eaa96cd4bb50438 supervisor
runtime.rs:910-918 discarded pre-load notices already, but retained ones arriving during replay on success. Tip
runtime.rs:593-615,1103-1115 and runtime/tests.rs:814 onward cover receipt during replay. The new Ready snapshot hides
those late notices too. The fold accounting issue is observable with 36 added drawer rows, 30 replacement rows, 10 late
notices, no trim, a pane fitting fewer than 30 rows and no pending count. A Ready snapshot leaves 30 minus 36 clamped to
zero, and the first new live row still gives zero. With late notices visible as before, 40 minus 36 increases on that
first new row. These are illustrative arithmetic bounds, not execution evidence.
