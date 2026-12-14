# run_until_answered leaves same-group descendants running when the probe exits without answering

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b

## TLDR

If a Codex configuration-folder probe exits without answering after starting a background child (such as Codex's own
`git ls-remote` or a wrapper helper whose stdout is redirected), that child is left running after the launch fails
instead of being cleaned up with the probe.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### run_until_answered leaves same-group descendants running when the probe exits without answering

Reviewer record `codex-profile-launch-compile/f2` (finding, log line 4); location:
`crates/farhelm-supervisor/src/bounded_command.rs:349`.

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: If a Codex configuration-folder probe exits without answering after starting a
background child (such as Codex's own `git ls-remote` or a wrapper helper whose stdout is redirected), that child is
left running after the launch fails instead of being cleaned up with the probe. Details: In
`crates/farhelm-supervisor/src/bounded_command.rs:342-369`, `run_until_answered` kills the child's process group before
reaping in the `TimedOut`, `OutputOverCap`, and `Reading::Answered` branches (`child.kill_and_reap().await?` at lines
329, 333, and 346), specifically so background descendants that are not holding stdout open cannot outlive the probe (as
the docstring on `ask_profile_home` in `crates/farhelm-supervisor/src/launch.rs:1896-1898` also claims: "which is killed
and reaped however the probe ends, so nothing it started outlives the probe"). However, in the `Reading::Ended(output)`
branch (`bounded_command.rs:349-368`) — reached when stdout hits EOF without an answer — the code awaits
`child.child.wait()` to reap the leader and immediately sets `child.reaped = true` without ever calling
`child.kill_group()`. Because `GroupChild::drop` (`bounded_command.rs:212-217`) skips `kill_group()` when `self.reaped`
is true, any same-group descendant whose stdout was redirected (for example to `/dev/null` or a pipe, as with
`codex app-server`'s `git ls-remote` noted in `CONTRACT/harness-codex.md` `R-T7RS3`, or a wrapper helper) survives the
failed launch. Note that `R-JNRYZ` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`) only describes killing the group
on deadline, cap, or answered probe, whereas `ask_profile_home`'s doc comment promises it "however the probe ends". How
to verify: Run `run_until_answered` on a script like `sleep 300 >/dev/null 2>&1 & echo $! > pidfile; exit 1`;
`run_until_answered` returns `Ok(Asked::Unanswered(Ended::Exited(_)))` while the `sleep 300` descendant remains alive in
the probe's process group. Fix: In `Reading::Ended`, kill the process group before returning. To preserve the leader's
exit status without a PID-reuse window, wait for the leader to become a zombie (e.g. `waitid` with `WNOWAIT`, or simply
`kill_group` before reaping when the caller does not inspect the exit status — `ask_profile_home` ignores
`Ended::Exited`'s status — or `kill_group` immediately after `child.wait()` under `R-AZJV7`'s accepted short window if
`GroupChild` keeps the pgid).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-launch-compile/f2` (finding), group `codex-profile-launch-compile`, findings log line 4
