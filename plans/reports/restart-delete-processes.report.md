## What this was about

A replacement agent can start before Farhelm records that it is running. If the session disappeared in that gap, the
supervisor could lose track of a running program. The request was to find out whether Delete can do that, independently
of cleanup after failed starts.

I found no supported way to remove the session in that gap on healthy storage. I recommend closing the investigation.
The only change is to remove the TODO.

## Things you should know

Requests can overlap. The desktop normally keeps competing actions on the same session unavailable, but another agent
can act, or the helm can time out while the supervisor keeps working. A lost reply leaves the outcome unknown. A later
Delete can even finish before you see the Restart result.

Only the supervisor holding the state directory claim can serve requests. Restart can refuse when busy. Once it takes
the session lock, it holds it through confirmation and handling the previous host, even after releasing the directory
lock. The lock stays with the work if the connection goes away. For a terminal it moves into the task that starts the
replacement. For an integrated agent it stays with the caller awaiting that work. Restart targets the main program and
leaves shell tabs alone.

- Ordinary Delete needs that lock before looking up the session. It can wait, then recheck consent and any conditions on
  the current run and tabs. It sweeps the session's processes and ends recorded hosts before removing the row. Failure
  can leave the session for another attempt. Agent Delete can also refuse a busy target, and an agent cannot delete
  itself. The separate lock on agent requests doesn't release the session lock.
- Replace creates a separate session first. Removing the original still goes through guarded Delete. Bulk actions use
  the same operations.
- Connected environment Delete needs the same session lock and can time out waiting for it. Another session being
  restarted still counts when checking for the last session. Sealing prevents new starts and leaves the row in place
  until teardown. An agent deleting a neighbor keeps the environment. Destroying a whole machine doesn't remove an
  individual row from a running supervisor.
- A failed create can undo its own new session under directory admission. Taking over an unfinished create requires the
  session lock and an untouched first run, and replaces the row in one transaction. Even the retry rollback that skips
  the session lock checks the pending reservation and run number in the transaction that removes the row. Restart
  advances that number before starting the replacement. If rollback wins first, the replacement cannot start. Removing a
  reservation by itself leaves the session alone.

Only a missing database row reaches the branch in question. A temporary gap in the supervisor’s in-memory session map
leaves the row intact. A stale run number returns the stored outcome. On a write error the supervisor keeps the run
available as launching, still attempts to end the previous host and reports failure.

The terminal concurrency test sends Delete during the earlier sweep and checks for surviving marked processes. The test
that reaches the later branch removes the row directly through a test hook. It checks both terminal hosts. That tells us
neither whether a user can get there nor whether every program died.

If forced into that branch, terminal Restart tries to sweep the replacement tree and end both hosts. Integrated Restart
already swept the old program but can leave its host alive. It closes the new connection and tries to end the new host,
skipping the new tree sweep and the usual shutdown of the old host. A program that ignores hangup and pipe closure or a
detached descendant could survive. I didn't observe a survivor or test this artificial case.

## Open questions and possible follow-ups

No cleanup fix warranted for this sequence. If a future operation can remove a running session outside these guards,
exercise that operation between start and confirmation and check both hosts, the agent and a child separately.

Don't count on a later supervisor start to fix a forced deletion. The integrated branch records no retry. A terminal
sweep failure here with a recorded Linux scope can schedule a retry for that run. Failed starts have separate rules. A
host shutdown failure alone after a successful sweep isn't enough. Startup deliberately preserves live hosts known only
from records outside specific recovery cases. Without a pinned process or usable scope, finding descendants depends on
readable markers, particularly on macOS and Linux without a user service manager.

## PRs

- [#5744](https://github.com/scode/farhelm/pull/5744/changes) records the investigation and removes the TODO.

## Checks run, reused and skipped

I traced the production callers, all session removal sites and the two terminal tests. The Markdown formatting check
(`dprint check TODO.md`), assignment check (`python3 -B scripts/todo-picker.py check`) and whitespace check
(`git diff --check HEAD^ HEAD`) passed. No earlier runs reused. I skipped runtime tests because the only edit removes a
TODO and the trace found no supported sequence to reproduce.

## Review gate

Opus 5.5 at high effort found no correctness issues. I clarified the locks, the single serving supervisor and what could
survive a forced deletion in the PR rationale. The whole PR passed spec review at 423a247f. The checker reported
unrelated warnings. I skipped the wording review because no in-app text changed.

### Landing

#### What else landed

This was the only plan in its round. Since its PR was based, main gained three plans from the previous round: a desktop
fix that keeps a hidden command pick when browsing a directly integrated agent's prompt history (hidden-clear-history,
#5742), and two supervisor test additions: recovery after taking back two queued prompts (two-prompt-retractions, #5741)
and checks for late hosts after a failed Restart (restart-helper-checks, #5743).

restart-helper-checks added its tests inside the supervisor's Restart code for terminal sessions and for directly
integrated agents, which is the code this investigation traced. The additions only build into tests. The Restart, Delete
and session-storage code the report's conclusions rest on is unchanged, and the landing's cross-plan review found no
interaction and nothing in the report made untrue. The only rebase conflict was in TODO.md, where this plan and main
each removed different entries; all removals were kept.

#### The landing's spec review

It ran, because main had gained code since the PR's base, and was clean. The only change removes this plan's TODO entry,
so no rule is affected, and the reviewer found the report's conclusions consistent with the specs: for example, the
specs already say Restart keeps Delete out while it holds the session.

The reviewer noted one gap. The specs say what a terminal Restart does if its session was deleted by the time it
confirms the replacement: it sweeps the replacement's processes, ends both hosts and reports that cleanup is
unconfirmed. They say nothing about the same case for a directly integrated agent. There, Restart only tries to end the
new host, so the previous host, or a program that ignores shutdown, could keep running with nothing recorded to clean it
up later. The report describes the same difference. The investigation found no supported way to reach this case, so the
landing changed nothing. Recording it in the specs as an accepted gap is your call. I recommend leaving it until work on
cleanup after Restart reopens it; if you want it recorded now, ask for a follow-up.

#### Fixes the landing made

None.

#### Checks

Checks run now, on the plan's PR rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `dprint check TODO.md` and `python3 -B scripts/todo-picker.py check`.

Reused: the executor's `git diff --check` run, since the rebase left the plan's own diff unchanged.

Skipped: all runtime tests, since the only change removes a TODO entry; the investigation itself traced code rather than
running a reproduction, because it found no supported way to reach the case it was looking for.
