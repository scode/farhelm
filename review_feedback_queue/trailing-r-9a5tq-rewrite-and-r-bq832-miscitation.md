# `R-9A5TQ` rewrite weakens direct-agent deleted-row cleanup without a decision and mis-cites `R-BQ832`

Reviewed commit: 78cc816569965d84b47ed1fdfed33c734bc17cec

## TLDR

A test-only PR (`#5732`) rewrote the Restart deleted-row cleanup contract (`R-9A5TQ`) to match asymmetries and gaps in
direct-agent Restart code without a recorded decision, and cited `R-BQ832` for an exemption that `R-BQ832` does not
state. If a direct-agent session row were deleted while a Restart is unwinding or confirming, the code can skip
recording startup scope cleanup when a launcher or host is still unfenced, resurrect the deleted session in memory, or
leave the replacement process tree and old host running without reporting cleanup failure.

## Details

Bucket: `other` (spec disagreement/mis-citation and latent direct-agent deleted-row cleanup gaps; all production
`DELETE FROM sessions` sites in `crates/farhelm-supervisor/src/store.rs` hold `lifecycle_locks`, so concurrent row
deletion during Restart is not currently reachable via normal Delete. Would move to `high` or `highest` if any shipped
path can delete a session row while a direct Restart holds `lifecycle_locks`, since an orphaned live agent could keep
running after Delete). From the trailing review of
`9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `R-9A5TQ` narrowed direct-agent deleted-row obligations and mis-attributed an exemption to `R-BQ832`

Reviewer record `supervisor-restart-and-terminal-tests/f1` (finding, log line 2); location:
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:148-152,516-528`.

- Reviewed commit: `78cc816569965d84b47ed1fdfed33c734bc17cec` (`#5732`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

Commit `78cc816569965d84b47ed1fdfed33c734bc17cec`
(`test: check failed restart cleanup after session lookup errors (#5732)`) moved `R-9A5TQ` from
`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md` to
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (lines 148-152 and 516-528) and changed its meaning
in two ways with no code change and no entry in
`spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`:

1. **Carved out direct-agent Restarts deleted at confirmation**: Before `78cc81656`, `R-9A5TQ` applied to "A Restart
   that finds its row deleted at confirmation" (sweep the new agent's tree, end both hosts, report unconfirmed cleanup,
   record pending scope cleanup if the scope cannot be confirmed gone). Commit `78cc81656` narrowed this to "A terminal
   Restart that finds its row deleted at confirmation", matching
   `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3598-3614`, where `confirmed == Ok(None)` closes the new
   handle and calls `end_agent_host_adopted`, but does not sweep the replacement's process tree, does not end the old
   host, does not record pending scope cleanup on failure, and returns a plain
   `"the session was deleted while it was being restarted"` error even when `end_agent_host_adopted` fails (contrary to
   `R-0GZCQ` and `R-A2RY0`).
2. **Carved out direct-agent failed starts with an unfenced launcher/host and falsely cited `R-BQ832`**: Before
   `78cc81656`, `R-9A5TQ` required recording a pending scope cleanup whenever Restart cannot confirm the replacement's
   recorded Linux scope is gone after losing its session row. Commit `78cc81656` narrowed this to "record it if the
   process-tree sweep fails or, for terminals only, if uncertainty about the host or launcher prevents the sweep",
   adding in detail (lines 523-525): "A directly integrated agent's failed start still gets a sweep even if the launcher
   could still start a host. A successful sweep in that case leaves the outcome ambiguous without adding an obligation
   (R-BQ832)."
   - `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832`) does not state this exemption: `R-BQ832` says
     only "A failed Restart records no pending cleanup while the session exists; its launch record stays for the next
     Restart or Delete (R-SQ6T4)", and requires fencing the launch record's start "so no second stage binds after the
     sweep has looked".
   - In `crates/farhelm-supervisor/src/service/core/direct_agents.rs:3551-3571`, when `remaining.is_some()` (host or
     starter not confirmed ended/fenced) and the immediate `reap_process_tree` returns `Ok(_)` (for example, because the
     unfenced starter has not yet spawned the agent into the scope), `if let Err(why) = swept` is false, so
     `leave_failed_direct_restart_scope(&id, generation)` is skipped even if the row was deleted. In the same branch
     (line 3565), `publish_ambiguous_direct_restart` is also called unconditionally without checking whether the row
     still exists, resurrecting a deleted session in `self.sessions` (unlike terminal Restart at
     `crates/farhelm-supervisor/src/service/core.rs:14074-14137`).

Per `.agents/spec-compliance-review.md` ("Disagreements"), rewriting a rule to match existing code without a settled
decision should be surfaced rather than ratified silently.

How to verify: compare `git show 78cc816569965d84b47ed1fdfed33c734bc17cec` against
`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-BQ832`) and
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:3546-3615`.

Fix: decide explicitly whether direct-agent Restarts should match terminal Restarts on deleted-row unwind and
confirmation (call `leave_failed_direct_restart_scope` whenever
`scope.is_some() && (remaining.is_some() || swept.is_err())`, avoid publishing into `self.sessions` when the row is
deleted, and align confirmation `Ok(None)` teardown with `tear_down_relaunch_deleted_meanwhile`), or if the asymmetry is
intentional, record the decision in `HISTORY.md` and remove the inaccurate `(R-BQ832)` attribution.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `supervisor-restart-and-terminal-tests/f1` (finding), group `supervisor-restart-and-terminal-tests`, findings log line
  2
