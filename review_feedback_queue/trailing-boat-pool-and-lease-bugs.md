# Boat sandbox pool and lease scripts have six lease, locking, budget, and exec-framing bugs

Reviewed commit: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35

## TLDR

Maintainer tooling only (no user-facing impact). Six correctness and reliability bugs in `scripts/boat/`: lease renewal
persists the extended expiry before pushing TTLs and extends dirty sandboxes; `pool down()` reads `pool.json` before
taking its flock; `lease release` misreports failed deletions and unexpired members; `bexecOk`/`runExec` can report exit
0 after a missing exit frame; non-numeric `--budget` becomes `NaN` and bypasses the budget guard; and unguarded
`JSON.parse` in `pool create()` can orphan a newly created sandbox.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer records below are copied from the run's findings logs.

### boat lease renew persists the extended expiry before pushing member TTLs and extends dirty sandboxes

Reviewer record `g01/f1` (finding); location: scripts/boat/boat-tests.ts:601-614 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling; does not
affect the user-facing product, though a failed renew or extended dirty sandbox can waste sandbox runtime or lose a warm
build disk) **Confidence**: confirmed (verified directly from source) **TLDR**: Renewing a boat lease writes the new
expiry to disk before extending the sandboxes' hard deadlines on boat, so a failed deadline push leaves the lease
appearing renewed while the sandbox can still hit its old deadline and lose its disk mid-work. In addition, both `renew`
and `extend` push out the deadlines of `dirty` sandboxes whose deletion failed, keeping broken sandboxes billing longer.
**Details**:

- In `scripts/boat/boat-tests.ts:601-614` (`runRenew`), `withPoolLock` writes the renewed `Lease`
  (`writeLease(held, lease)` at line 607) and releases the pool lock _before_ `ensureTtl` runs at line 612
  (`await Promise.all(readPool().filter((m) => ids.has(m.id)).map((m) => ensureTtl(m, ttl)))`). By contrast, `runLease`
  (`scripts/boat/boat-tests.ts:544-579`) intentionally runs `ensureTtl` before `writeLease` so a failed deadline push
  leaves no lease behind. If `ensureTtl` fails in `runRenew` (transient boat API error or gone sandbox), `runRenew`
  throws, yet `leases/<id>.json` already carries the extended expiry, blocking `claim` and `down` while the sandbox
  retains its shorter hard deadline.
- In `scripts/boat/boat-tests.ts:612` (`runRenew`) and `scripts/boat/boat-tests.ts:835` (`extend`), the member filter
  (`readPool().filter((m) => ids.has(m.id))` and `for (const m of readPool())`) does not exclude `m.dirty` members
  (whereas `claim` at `scripts/boat/pool.ts:592`, `lockNamed` at `scripts/boat/pool.ts:642`, and `execTarget` at
  `scripts/boat/boat-tests.ts:688` all skip `m.dirty`). Extending a `dirty` member (one whose `boat delete` failed and
  that can never be claimed again) delays its automatic deadline expiry and keeps it billing.
- Also, `runRenew` succeeds even when none of the lease's members remain usable in `pool.json` (all deleted/pruned or
  dirty), writing an extended lease that `execTarget` will refuse.
- **How to verify**: Inspect `scripts/boat/boat-tests.ts:601-614` and `834-836`; unit-test `runRenew` with a failing
  `ensureTtl` or a `dirty` member.
- **Fix**: In `runRenew`, compute the candidate expiry and usable (`!m.dirty`) members first, fail if none are usable,
  call `ensureTtl` for those usable members _before_ committing `writeLease` (re-checking under `withPoolLock` that the
  lease still exists and is unexpired before writing), and skip `m.dirty` in `extend` as well. **possible_cover**: none
  **proposed_drop**: none

### boat pool down() reads pool.json before acquiring pool.flock, omitting concurrent additions from post-delete verification

Reviewer record `g01/f2` (finding); location: scripts/boat/pool.ts:688-720 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling)
**Confidence**: confirmed (verified directly from source) **TLDR**: When `boat-tests.ts down` waits on the pool lock
while another command creates new sandboxes, `down` deletes the newly added sandboxes inside the lock but verifies
surviving sandboxes and prints the deleted count using a stale pre-lock snapshot of `pool.json`, silently missing newly
added sandboxes from the `STILL PRESENT` check. **Details**:

- In `scripts/boat/pool.ts:688-720`, line 689 reads `const pool = readPool();` _before_ `withPoolLock` at line 690.
- Inside `withPoolLock`, line 693 and line 703 re-read `readPool()` and call `deleteMembers(held, readPool())`.
- Because `claim` -> `create` holds `pool.flock` for ~30 seconds while creating new sandboxes, a concurrent `down` will
  read the pre-creation `pool.json` at line 689, wait for `pool.flock`, delete all members including the newly created
  ones at line 703, and then at lines 713-719 check `listing.sandboxes` only against
  `ids = new Set(pool.map((m) => m.id))` (the stale pre-lock list) and print `deleted ${pool.length}` (the stale count).
- If `boat delete` returned exit 0 yet left one of those newly created sandboxes in a non-deleted state, `left` at line
  714 omits it and `down` reports a clean deletion with the wrong count.
- **How to verify**: Inspect `scripts/boat/pool.ts:688-720`.
- **Fix**: Capture `const current = readPool()` _inside_ `withPoolLock` (right before `deleteMembers(held, current)`)
  and return `{ pool: current, stuck }` from `withPoolLock` so lines 713-719 verify and count the exact set passed to
  `deleteMembers`. **possible_cover**: none **proposed_drop**: none

### boat lease release logs failed-to-delete members as deleted and misreports gone/shared unexpired members as expired

Reviewer record `g01/f3` (finding); location: scripts/boat/boat-tests.ts:618-634 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling)
**Confidence**: confirmed (verified directly from source) **TLDR**: `boat-tests.ts release` prints that it deleted every
candidate member even when boat failed to confirm deleting some or all of them, and when `--delete` finds no deletable
members on a live lease (for example because they were already deleted after a broken exec or pruned), it falsely prints
that the lease had expired. **Details**:

- In `scripts/boat/boat-tests.ts:622-630`:
  - Line 623 calls `deleteForRelease(held, doomed)`, returning `stuck` (names boat did not confirm deleted).
  - Line 625 logs `released <id>; deleted <doomed names>` using the full `doomed` list rather than `doomed` minus
    `stuck`, falsely reporting stuck sandboxes as deleted right before line 633 throws.
  - Lines 626-630 check `if (a.delete && !doomed.length && !lease.disposable)` and unconditionally print
    `nothing deleted: the lease had expired, so its members may be another run's by now`. However, `releaseDeletions`
    (`scripts/boat/pool.ts:361-366`) also returns `[]` for an _unexpired_ lease whose members were already removed from
    `pool.json` (e.g. via `markDirty` or `prune`) or are listed by another unexpired lease.
- **How to verify**: Inspect `scripts/boat/boat-tests.ts:618-634` and `scripts/boat/pool.ts:361-366`.
- **Fix**: Filter `stuck` out of the `deleted` names printed on line 625, and gate the "lease had expired" message on
  `!leaseLive(lease, now)` (using the same `now` timestamp passed to `releaseDeletions`). **possible_cover**: none
  **proposed_drop**: none

### bexecOk and runExec can report exit 0 success even when boat exec ended without an exit frame and deleted the sandbox

Reviewer record `g01/f4` (finding); location: scripts/boat/pool.ts:109-124 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling)
**Confidence**: likely (depends on whether `boat exec` can exit locally with status 0 when a stream ends without an
`exit` frame; the source logic does not enforce a nonzero exit when `!res.sawExit`) **TLDR**: If `boat exec` ends
without emitting a remote `exit` frame while its local process returns 0, `bexecOk` deletes the sandbox as dirty and
then returns success, and `boat-tests.ts exec` exits 0 as if the remote command passed. **Details**:

- In `scripts/boat/pool.ts:109-116`, `bexec` calls `readFrames(r.stdout, r.code)`. When no `{"type":"exit"}` frame was
  received (`!res.sawExit`), `res.code` stays equal to `r.code` (the local `boat` CLI exit code), without forcing a
  nonzero code.
- In `scripts/boat/pool.ts:119-124` (`bexecOk`), line 121 calls `if (!r.sawExit) await markDirty(m);` (deleting the
  sandbox), and line 122 only throws `if (r.code !== 0)`. If `!r.sawExit && r.code === 0`, `bexecOk` silently succeeds
  after deleting the sandbox, so subsequent commands in the caller target a deleted sandbox.
- In `scripts/boat/boat-tests.ts:769-773` (`runExec`), line 769 calls `if (!r.sawExit) await markDirty(m);` and line 773
  sets `Deno.exitCode = r.code`, exiting 0 if `r.code === 0` despite never seeing the remote command's exit status.
- Similarly, in `scripts/boat/boat-tests.ts:366` (`runRust`), `results.every((r) => r.code === 0)` does not check
  `r.staged` (`r.sawExit`) before printing `ALL SHARDS PASSED`.
- **How to verify**: Inspect `scripts/boat/pool.ts:109-124` and `scripts/boat/boat-tests.ts:366,769-773`.
- **Fix**: In `bexec` (`scripts/boat/pool.ts:112-114`), set `if (res.code === 0) res.code = 1;` inside
  `if (!res.sawExit)` (or require `!r.sawExit` to throw in `bexecOk` and set a nonzero exit code in `runExec` /
  `runRust`). **possible_cover**: none **proposed_drop**: none

### Non-numeric --budget becomes NaN and silently bypasses the sandbox budget guard in claim()

Reviewer record `g01/f5` (finding); location: scripts/boat/boat-tests.ts:811 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling; requires
malformed `--budget` CLI flag, not user-facing) **Confidence**: confirmed (verified directly from source) **TLDR**:
Passing a malformed `--budget` value (such as `--budget four`) to `boat-tests.ts` sets `config.budget` to `NaN`, causing
the budget check in `claim()` (`room < missing`) to evaluate to `false` and create sandboxes without enforcing any
budget cap. **Details**:

- At `scripts/boat/boat-tests.ts:811`, `if (a.budget) config.budget = Number(a.budget);` parses `--budget` without
  checking `Number.isSafeInteger` or positivity (unlike `leaseMinutes` at `scripts/boat/pool.ts:311`, `runLease`'s
  `--count` at `scripts/boat/boat-tests.ts:550`, and `docsMemberLimit` at `scripts/boat/boat-tests.ts:471`).
- In `scripts/boat/pool.ts:601-608`, `claim()` computes `const room = config.budget - readPool().length;` and guards
  creation with `if (room < missing)`. When `config.budget` is `NaN`, `room` is `NaN` and `NaN < missing` is `false`, so
  `claim()` proceeds straight to `create(held, missing, type)`.
- Similarly, `up` at `scripts/boat/boat-tests.ts:823` passes `Number(a.count ?? "1")` without validating it as a
  positive integer.
- **How to verify**: Inspect `scripts/boat/boat-tests.ts:811,823` and `scripts/boat/pool.ts:601-608`.
- **Fix**: Validate `--budget` at CLI parsing time (`!Number.isSafeInteger(budget) || budget < 1`) and use
  `!(room >= missing)` in `claim()` as defense in depth (and validate `up --count` similarly). **possible_cover**: none
  **proposed_drop**: none

### Unguarded JSON.parse in pool create() can orphan a newly created sandbox and hide boat new stderr on malformed stdout

Reviewer record `g01/f6` (finding); location: scripts/boat/pool.ts:489-495 (commit 8db7d9c66).

**Reviewed commit**: 8db7d9c668311a75e2b10e786173bd3aa8bb2c35 **Suggested bucket**: other (maintainer tooling)
**Confidence**: confirmed (verified directly from source) **TLDR**: If `boat new --json` fails mid-stream after emitting
a sandbox ID frame and writes a non-JSON or truncated line to stdout, `create()` crashes in `JSON.parse` before
recording the sandbox in `pool.json`, leaving a billing sandbox orphaned where `down` cannot find or delete it.
**Details**:

- In `scripts/boat/pool.ts:486-495`, `create()` runs `boat new ... --json` with `.noThrow()`, then parses every
  non-empty stdout line with an unguarded `.map((l) => JSON.parse(l))` at line 489.
- Lines 491-494 explicitly intend to (a) report `r.stderr` when no `id` was emitted, and (b) record any created sandbox
  in `pool.json` _before_ checking readiness
  (`// Recorded before checking readiness: a sandbox that exists is the pool's to delete, ready or not.`).
- Unlike `readFrames` (`scripts/boat/pool.ts:91-101`) and `infoOf` (`scripts/boat/pool.ts:141-148`), which wrap
  `JSON.parse` in `try/catch`, any non-JSON or truncated line on `boat new`'s stdout throws `SyntaxError` at line 489,
  bypassing both the `r.stderr` error message and `writePool`.
- **How to verify**: Inspect `scripts/boat/pool.ts:485-498`.
- **Fix**: Parse each stdout line with `try { return JSON.parse(l); } catch { return null; }` and filter out `null`
  before searching for `f.id` and `f.event === "ready"`. **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g01/f1` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 1
- `g01/f2` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 2
- `g01/f3` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 3
- `g01/f4` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 4
- `g01/f5` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 5
- `g01/f6` (finding, verified), group `g01-boat-oauth-and-readers`, findings log line 11
