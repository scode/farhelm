# Delete can report success while a background job from a tab that ended during a restart keeps running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux, a server started in the background from a shell tab can survive deleting its session, and the delete reports
success. It takes a session whose agent is contained by systemd, a tab that an earlier release opened while systemd did
not answer, and that tab's shell ending while the supervisor was down.

## Details

Bucket: `other`. A leftover job outlives a Delete that reported success. Nothing of the user's is lost, and the
conditions are uncommon. It could move up if an untracked leftover process counts as losing a process.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-hosts-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-V41AF's accepted gap is limited to sessions moved out of an old tmux terminal. R-XJFA6
accepts an untracked process after "a crash and a failed systemd probe", but an ordinary supervisor restart is not a
crash. TODO.md's "Require a systemd user manager on Linux, with no fallback" would remove the mix of scoped and unscoped
launches this needs and lists a sibling case, but it is under "Maybe later", not Planned.

Plan `require-systemd-linux` has since made that change: a tab on Linux now opens in a scope or not at all. What is left
is a tab an earlier release opened without one, which keeps running across the update.

Paths are under `crates/farhelm-supervisor/src`. The defect spans `adopt_tab_hosts` (`service/core/host_tabs.rs:1604`),
`service/core/host_reclaim.rs` and `delete_scope_selection` in `service/core.rs`.

1. A tab's scope is chosen at each open from a cached verdict (`scope.rs:777`), so a tab can be unscoped beside a scoped
   agent. A negative verdict stays cached, and a probe that timed out counts as negative for a while. R-V4D35
   (`service/sweep/INTERNALS.md`) says so: "the agent and a later tab can see different verdicts about the user
   manager".
2. If the tab's host ends while no supervisor runs, the next start drops the tab (`adopt_tab_hosts`, the None arm) with
   only an info log. No sweep of the tab's marker runs, unlike the ordinary reap, which sweeps before and after.
3. The start-up reclaim then removes the tab's launch record (`host_reclaim.rs`, `reclaim_record`,
   `RecordKind::DroppedTab` with `AtRecordedSocket::Gone`), again without a sweep. That record was the last thing that
   would have made Delete keep the machine-wide sweep (`session_hosts.rs`, `add_tab_scopes`, the `RecordedHost::Gone`
   arm).
4. Delete then builds its selection from the agent's recorded scope and an empty tab list, and `delete_scope_selection`
   (`core.rs:15007`) counts that list as complete because the session has a terminal. The unit globs find nothing for an
   unscoped tab. If the agent's scope is live and then confirmed gone, `reap_process_tree_with_sweep`
   (`service/sweep.rs`) returns before the marker sweep, so a detached job that still carries the session's marker is
   never looked for.

Why it is wrong: R-GVF5A (service/sweep/INTERNALS.md) requires the combined selection 'so a scoped agent cannot hide an
unscoped tab's cleanup requirement', and R-V41AF keeps the sweep when tab discovery is incomplete. R-BV9CM leaves what
remains after a supervisor restart to the session's Delete, which here does not look for it. The test
an_existing_sessions_dead_tabs_are_cleaned_up_after_a_restart (crates/farhelm/tests/e2e/host_reclaim.rs) checks the
records and sockets only, and a_later_host_generation_keeps_tab_discovery_complete
(service/core/tests/host_terminals.rs) asserts the sweep is not needed without considering a dropped tab.

How to verify: follow the four steps above. A fix could sweep the dropped tab's marker before its record is removed, or
have Delete keep the machine-wide sweep for a session that lost a tab this way.

Limits: a scoped tab is not affected (the tab unit glob finds its unit). A session whose agent is unscoped, or whose
agent scope is already gone when Delete runs, keeps the full sweep, so macOS is not affected.

Confidence: confirmed by source for the code path; nothing was run. How often a tab is opened unscoped beside a scoped
agent was not established.

Possible cover: R-V41AF's accepted gap concerns only sessions moved out of an old tmux terminal, so it does not cover
this. R-XJFA6 (CONTRACT/durability-and-upgrades.md) accepts an untracked process after 'a crash and a failed systemd
probe'; an ordinary supervisor restart is not a crash, so it does not appear to cover this, but the maintainer may read
it that way.
