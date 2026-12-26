## What this was about

A host could keep a ready checkout that a launch declined until the supervisor restarted. A failed attempt to prepare
one could also skip maintenance of the shared cache that ordinary clones use. Settings mentioned only the ready
checkout, and neither copy had a way to free the disk space on demand.

Farhelm now sets declined copies aside for background deletion, normally just after the launch, even if the ordinary
clone fails. Failed preparation or building still gets a cache maintenance pass within the original time budget unless
cancelled. Each host checks for copies unused for over 30 days at startup and about every day it spends awake.

## Things you should know

- Settings → Checkouts has the agreed **Cached repositories** card below the switch. **Clear cache** removes both copies
  on one connected host without asking again, even with the switch on. It cancels outstanding ready builds. Busy
  repositories are skipped. A later checkout can take longer and prepare a new copy. Session-owned hosts are omitted. No
  host is woken up.
- Working checkouts and Trash are outside cleanup. One old exception matters. A working checkout made by an older build
  inside a ready checkout can be deleted with it. New checkouts there are already refused (R-B9MTB). A launch that might
  have moved files keeps its claim for startup cleanup, as does a copy that couldn't be opened or renamed. Runtime
  cleanup leaves those alone.
- Turning the switch off asks connected hosts to discard ready checkouts without waiting. A busy repository or offline
  host can keep one until that repository's next checkout or expiry. Reconnecting sends no reminder. Importing an off
  setting sends no request. A quick switch back on can race a discard already sent. Ordinary clones still use the shared
  cache.
- A clear reports counts and the first error. One repository can count as both cleared and failed when only part was
  removed. If the host disappears, the result stays in Settings without a button. After 20 seconds without a reply,
  Settings reports uncertainty. The clear can still finish. Closing Settings drops the result and does not cancel the
  clear. Late failures go to logs, without a notification. A closing save leaves Settings open during a clear, and
  import waits for the user to retry.
- Hosts need an update for the new protocol. The stack took version 121 and main has already reached 122. Renumber at
  landing per the careful rebase instructions.

## Open questions and possible follow-ups

No decision needed. The next docs refresh should explain both copies, timing and the new button on the session and
Settings pages. A note records this because code plans leave those pages to the docs flow. The original feedback about
the hidden cache moved to the user experience effort before execution. Its entry there is now removed along with the
other feedback item and all three covered TODOs.

## PRs

- [#6860](https://github.com/scode/farhelm/pull/6860/changes) Delete declined copies after launch.
- [#6862](https://github.com/scode/farhelm/pull/6862/changes) Maintain the cache after preparation fails.
- [#6878](https://github.com/scode/farhelm/pull/6878/changes) Clean up daily, on switch-off and on request.
- [#6900](https://github.com/scode/farhelm/pull/6900/changes) Clear both copies per host from Settings.

## Checks run, reused and skipped

Recorded Linux x86-64 runs used `cargo nextest run --locked` with four slots and no retries.

- Reused 46 launch, take and cleanup tests at a407dffd (a8cbb465-d898-45c7-be7d-a2f61c9f8c3b) and 33 builder and
  consolidation tests at 2fd12431 (0688d028-e9d8-4742-9c9b-870d8c0ce7fa) for the first two PRs. Only comments and specs
  changed before submission. Later worker changes got their own runs below.
- The first route test build lacked a qualified name (52c485b1-0e06-4c40-a885-52360b2da841). After repair, 121 passed
  across the wire, supervisor, helm and checkout end-to-end tests at a7994dc1. One dispatch test failed after the new
  assertions (3410d975-9f46-42ac-9a1c-723420e2402a), matching the known host disappearance race. An interrupted retry
  gave no evidence. The isolated case passed at 812fd4d3 (8a213226-215b-4ae8-87e4-20c6e17b045f). Reused those
  observations because later edits left dispatch and the wire unchanged.
- Four Settings failures (6931f72a-d392-4c5b-b609-53dd2c8adbd6) included a clipped error and clicks outside the visible
  area. Two reproduced before the new card (0639936b-cbd8-41b2-869e-a7b2bdb77bce). Shortened the help and scrolled
  before test clicks. With the final wording, 642 Settings and supervisor cache tests passed at c842ea3d
  (bc707476-6652-4121-9eb7-eb976e8eb8e3) and 588 Settings tests passed with the card at 0ed81d7a
  (975e8fb8-82da-4c27-8203-1d5e51efb58d), including lost-host focus and failures.
- Full `check-gui-goldens.py --update` renders at those revisions passed (9bebd3c6-08fa-4c84-aa62-5c52e3b460f8,
  7357c657-07db-46a3-9591-6ab49013caad). Inspected and published the changed Checkouts pictures. Only picture IDs
  changed afterwards. One interrupted capture produced no evidence.
- Formatting, sleep, instruction, spec, TODO and changelog checks passed with existing warnings. All-target Clippy
  passed at 5d4b3139 before the final focus assertion, comments, wording and pictures. No full workspace or platform
  matrix run. The focused runs cover the affected launch, host and GUI paths.

## Review gate

Opus High reviewed each PR and the later test and host-row fixes. The spec reviews included independent delta
verification on the last two PRs. The four-part stack review at 5a0bcb48 was followed by local corrections to comments
on late replies and old nested checkouts. Gemini 4 Neon High reviewed the whole stack. Addressed six wording findings,
including a timeout that sounded like a definite failure. Verified the copy locally against the rules and reran affected
tests. No new routing or unresolved review findings.
