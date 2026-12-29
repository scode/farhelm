# A retry answered 404 erases a recent local close and makes the next tab shortcut ask unnecessarily

Reviewed commit: e286c6ef44a1152bf739445720ebee887ea00691

## TLDR

With confirmations skipped, closing tabs in succession can still ask if the first close times out and a retry finds the
tab already gone.

## Details

Review lifecycle-8/l3 at e286c6ef44a1152bf739445720ebee887ea00691

CONTRACT/terminal-tabs.md:532-544 R-453WA keeps a recently timed-out local close attributable to this window.
crates/gui/farhelm-gui/src/terminal/set.rs:3504-3524 allows retry after the request settles while the roster still lists
the tab. The original close can finish on the supervisor before the listing updates.
crates/farhelm-supervisor/src/service/core.rs:16986,17094-17109 serializes the retry and returns NotFound for a removed
tab. crates/farhelm-helm/src/sessions.rs:6775-6782,6803-6835 maps that to 404. set.rs:3561-3566 passes None and
operations.rs:1262-1267 deletes even the earlier deadline. When the roster arrives within 3.5s, set.rs:2094-2100,1833
consequently arms the exit question. A retry proves nothing about the first attempt. Leave its unexpired deadline alone
on 404 without adding a new one. Check the order timeout, retry 404, roster, shortcut. The opposite order with a pending
close intentionally counts as local per closing_tabs_in_a_row_stays_unasked_when_the_push_wins. Ordering clarification
from synthesis: crates/farhelm-helm/src/ui_channel.rs:1232-1251 flushes visible changes before each reply. A delayed
push alone therefore isn't enough. The earlier operation must still be updating the cache or have failed to record the
removal at the retry's read. sessions.rs:4648-4698 leaves that first task independent, :1817-1832 explicitly allows a
missed cache update to await refresh, and the retry error branch at :6815-6836 does not fix it. GUI
operations.rs:1383-1414 releases admission even on the marked timeout. terminal/set/tests.rs:7778-7805 checks timeout
then push with no retry. This case needs a surviving session and sibling tab, unlike a late completion after Delete.

Suggested bucket: other, additional confirmation only. Confidence: likely, independent listing and retry ordering
inferred from source, no runtime checks.

Possible coverage: R-453WA accepts later disappearance outside the grace period only.

### Related report from misc-5/l8

With confirmations skipped, a quick retry while a terminal still appears can cause an extra question on the next
terminal.

Review misc-5/l8 at e286c6ef44a1152bf739445720ebee887ea00691

Static cross-check for lifecycle-8. CONTRACT/terminal-tabs.md:542-544 counts a recent timed-out close as this window’s.
The original can complete after the deadline. A retry of the still listed tab waits for the lifecycle claim at
crates/farhelm-supervisor/src/service/core.rs:16986 and can see NotFound at 17098-17108. The helm updates its recorded
list on success (crates/farhelm-helm/src/sessions.rs:6803-6810), separate from the retry refusal. If 404 reaches the app
first, crates/gui/farhelm-gui/src/terminal/set.rs:3561-3566 and operations.rs:1261-1267 remove even the earlier
deadline. The later roster at set.rs:2089-2098 treats the disappearance as spontaneous. If the push arrives during retry
it counts as ours. Compare both orderings with set/tests.rs:7778, which has no intervening retry. Leave a previous
unexpired deadline unchanged on 404, without creating one. Synthesis qualification:
crates/farhelm-helm/src/ui_channel.rs:1241-1249 sends all already recorded changes before the retry reply. A queued push
cannot simply be overtaken. The exposure requires the list still to be stale at that read. The earlier request continues
independently after the bound (sessions.rs:4648-4677), the supervisor releases its claim before the helm records the
result, and recording is fallible (sessions.rs:1817-1831). If the first update is recorded before that read the push
wins and there is no extra question. This narrows the original timing premise.

Suggested bucket: other, additional confirmation only. Confidence: likely, depends on late close success and retry
refusal arriving before the tab list refresh.

Possible coverage: R-453WA accepts an extra question later, beyond the short retention interval.
