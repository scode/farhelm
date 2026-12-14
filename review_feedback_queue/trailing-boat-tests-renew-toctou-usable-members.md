# boat-tests.ts runRenew does not re-check usable members under the second pool lock

Reviewed commit: aecccdd81aa5f66ca844eb8b55d11219e4fbb343

## TLDR

Renewing a boat sandbox lease can report success and extend a lease that has no usable sandboxes left if its last member
is deleted or marked dirty while the TTL extension is in flight.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### boat-tests.ts runRenew does not re-check usable members under the second pool lock

Reviewer record `maintainer-tooling-and-spec-for/f2` (finding, log line 2); location:
`scripts/boat/boat-tests.ts:628-636`.

Reviewed commit: aecccdd81aa5f66ca844eb8b55d11219e4fbb343 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: Renewing a boat sandbox lease can report success and extend a lease that has no usable
sandboxes left if its last member is deleted or marked dirty while the TTL extension is in flight. Details: In
`scripts/boat/boat-tests.ts` at `eb65f30ac97ace103892d916d4adaabb1ef9858b` (`runRenew`, lines 618-638), commit
`aecccdd81aa5f66ca844eb8b55d11219e4fbb343` split renewal into two `withPoolLock` critical sections around `ensureTtl`
(line 627) and added `renewMembers` (lines 607-612) to refuse renewing a lease whose members are all gone or dirty.
Under the first lock (lines 620-625), `runRenew` validates that the lease exists, is live, and has at least one
non-dirty member in `pool.json`. After releasing the lock to run `ensureTtl`, the second lock (lines 628-636) re-checks
that the lease still exists (`readLease`) and has not expired (`renewedLease`), but does NOT re-call
`renewMembers(current, readPool())`. If the lease's only remaining usable member is removed from `pool.json` or marked
`dirty: true` while `ensureTtl` runs — for instance by `markDirty` when a concurrent `exec` on that lease ends without
an exit frame (`scripts/boat/boat-tests.ts:802`, `scripts/boat/pool.ts:555-559`), or by `prune` during a concurrent
`claim`/`status` discovering the sandbox entered an end state (`scripts/boat/pool.ts:573-594`) — `runRenew` writes the
extended expiry and prints `lease <id> expires ...` for a lease with zero usable members.

How to verify: Inspect `runRenew` at `scripts/boat/boat-tests.ts:618-638` alongside `markDirty`
(`scripts/boat/pool.ts:555-559`) and `prune` (`scripts/boat/pool.ts:573-594`).

Fix: Call `renewMembers(current, readPool())` inside the second `withPoolLock` callback at
`scripts/boat/boat-tests.ts:628-636` before `writeLease(held, lease)`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-tooling-and-spec-for/f2` (finding), group `maintainer-tooling-and-spec-for`, findings log line 2
