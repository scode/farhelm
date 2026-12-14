### What this was about

Nine review findings about how the supervisor stops, restarts, deletes and cleans up sessions of directly integrated
agents (Antigravity today); one of them concerns the macOS helper that keeps a session's Farhelm version installed while
the agent starts. Triage accepted all nine as fixes; the one behavior choice you made (a normal Delete keeps refusing a
leftover host that does not answer) is under "Things you should know". One PR each:

- **Delete failed for good on a stopped or stuck agent host.** Deleting such a session needed its agent host to answer;
  a host that was stopped (for example by a signal) or stuck never did, so Delete kept refusing with no way out. Delete
  now ends a host that does not answer the way it ends a stuck terminal host: it checks that the process is still that
  session's host and signals it, and it waits until the host has really exited before removing the session. A host left
  over from an earlier run of the session's agent (one a Restart replaced) that does not answer is ended only by the
  unconditional Delete ("end everything"); a normal Delete still refuses, because Farhelm cannot tell whether that agent
  is still working. A host that identifies itself in a form this Farhelm cannot read (for example, one started by a
  newer Farhelm) is still never touched.
- **Stop lost a finished agent's exit code.** Stopping a session whose agent had already exited could show the exit with
  no code, and a launch whose agent never started as a plain exit, until the next background check (or for good if the
  supervisor restarted first). Stop now keeps the exit code, and shows a launch whose agent never started as a failed
  launch, quoting the agent's last error output.
- **Restart reported success when the database did not record it.** When the new agent started but the restart could not
  be written to the database, Restart still said it worked. It now reports the error, as a terminal agent's Restart
  does; the new agent keeps running and the session shows as unknown until Farhelm next checks on it.
- **A failed Restart could leave an agent running unseen.** When Restart failed to start the new agent and Farhelm could
  not confirm that what the failed start began had ended, the session went back to showing the previous run as current,
  even though an agent from the failed start might still be running. Now the session stays on the new launch, shown as
  launching, and the error says what could not be cleaned up; the next Restart or Delete finishes the cleanup.
- **macOS: the version-keeping helper held the agent's connection open.** The helper that keeps a session's Farhelm
  version installed while a directly integrated agent starts inherited the agent's connection to Farhelm, so an agent
  that closed it without exiting could go unnoticed while the helper ran. It no longer inherits it.
- **Startup cleanup of leftover agents was unsafe and incomplete.** At supervisor start, the cleanup could touch an
  agent whose interrupted Restart cleanup was being finished at the same moment, never cleared the leftover records of
  an agent whose session was gone, and a stuck cleanup could delay or stop the start. All three are fixed. Restart also
  now refuses when a record of an earlier run was written by a newer Farhelm or is damaged, since that run may still be
  going.
- **Supervisor stop and unreachable-agent messages.** On macOS, a supervisor stop while such a session was being created
  or restarted stopped waiting for it at once, so an update could remove its Farhelm version mid-start; it now waits as
  it does for other sessions (up to the existing three seconds). Messages about an agent Farhelm cannot reach now give
  the real cause instead of always saying it sent a malformed answer.
- **A working agent made the app refresh about once a minute per session.** While a directly integrated agent worked,
  each such session made the app refresh its session list and write to the database about once a minute. Its last-active
  time is now batched with every other session's and still updates as soon as the agent stops or asks a question.
- **Tabs, Restart and stop races.** A terminal tab opened right after such a session started (or after a supervisor
  restart) could open beside an agent that had already ended; opening a tab now waits up to five seconds for Farhelm to
  reach the agent and is refused with a message if it cannot. Restart was offered for a saved conversation reference
  this agent cannot resume, and then failed; it is no longer offered then. A supervisor stop that coincided with a
  failed Restart or Delete could leave that session's agent connection open past the stop; that is fixed too.

### Things you should know

- **The new "confirm, then signal" ending of an agent host is used beyond Delete.** It also ends the old agent host at
  the end of a Restart, when a Restart races a Delete, and when a failed create is rolled back. Every target is first
  confirmed to be this session's host. The plan's approved rule text for ending a host covers these, but the plan's own
  list of destructive actions named only Delete, as the whole-stack spec review pointed out.
- **A normal Delete still refuses a leftover host that does not answer.** This is what you decided in triage: only the
  unconditional Delete signals it. Such a session stays undeletable from the app's normal Delete until that host answers
  again; Restart does not help, because Restart refuses that host too.
- **Restart now refuses in two new cases** that used to go ahead: a launch record of an earlier run written by a newer
  Farhelm, or a damaged one. The refusal names the record and says that if a newer Farhelm wrote it, updating Farhelm on
  that machine helps, as Delete's refusal does. A damaged record has no way out inside the app: Delete already refused
  such a record before this plan, and the session stays undeletable and now also unrestartable until someone removes the
  record by hand. This is an existing known gap that Restart now shares, since the run the record describes may still be
  going.
- **Conversations saved by older builds may lose Restart.** If an older build stored a conversation reference this agent
  cannot use, Restart is no longer offered for that session (before, it was offered and then failed). The session is
  then in the same state as one whose agent has not reported a conversation yet: Stop and Delete work as usual, but
  there is no way to restart it in place.
- **The last-active time of a working agent can lag.** While a directly integrated agent keeps working, its shown
  last-active time can lag by up to about two minutes, as it already could for other agents. Each time the agent changes
  status (starts working, asks a question, goes idle), the app still refreshes once right away; going into an error
  state is the exception (see follow-ups).
- **A spec summary-size exception was added.** The whole-stack spec review asked for two summary lines in the
  direct-agent internals spec to spell out limits (which hosts only an unconditional Delete ends, and that pending
  Restart cleanups are left to their retry). That took the file's summary about 100 bytes over its size cap, so an
  exception is recorded in the module's spec rather than dropping those limits.
- **Leftover-agent cleanup rules moved.** Two rules about ending orphaned agent hosts at startup lived in the
  terminal-host handover spec, which the review tooling never routes for agent code. Their agent-host halves now live in
  the direct-agent startup cleanup rule, with no change in meaning.

### Open questions and possible follow-ups

- Tests not written:
  - When a failed Restart's new agent host may still be running, the cleanup takes a path no test reaches; a test would
    need a stand-in host that holds its socket but never answers.
  - At startup, the supervisor now waits for an interrupted leftover-agent cleanup to stop before it serves requests.
    This is checked only by reading the code: in a test the interrupted cleanup stops instantly, so the wait cannot be
    observed.
  - When the supervisor ends an agent host that never finished starting, it now sends shutdown messages in the oldest
    protocol version every Farhelm understands, rather than in its own protocol version. Both protocols involved are
    still at their first version, so no test can tell the two apart and nothing changes for users today.
- Known gaps left as they were:
  - A working directly integrated agent that goes into an error state updates its last-active time only at the next
    batch, not at once.
  - If a Restart replaces the agent while a tab is being opened (after the tab's wait, before it starts), the tab does
    not wait again for the new agent. This is rare.
  - When a session's saved conversation reference cannot be used by its agent, the Restart refusal says the agent "has
    not reported its conversation", which is imprecise.
- Spec follow-ups (wording or citations only):
  - The rule about a failed Restart's pending cleanups still has a direct-agent paragraph in a spec the review tooling
    does not route for agent code; it could move into the direct-agent internals spec, as this plan did for the startup
    cleanup (searchable reference: R-SQ6T4).
  - The new macOS helper test could be cited by the two rules that require the helper not to hold the agent's connection
    open (R-HRGEV, R-R602C).
  - An orphaned agent host's socket is removed once its shutdown was accepted, while the general host rule says an
    accepted shutdown alone does not prove the host stopped (R-0P9V7 against R-SCC4F). Older than this work.
  - Three rules could mention edge cases this plan handles, with no behavior change: the rule for resuming a
    conversation on Restart could name a saved reference the agent cannot use (R-F9K19), and the process-cleanup rules
    could name an agent host's own agent process and the cleanup of a host that never finished starting (R-BBM85,
    R-6Z86Z).
- Not fixed by this plan: a separate queued review finding is still open
  (`review_feedback_queue/trailing-failed-direct-restart-drops-pinned-child.md`). It is narrower than the Restart
  cleanup PR: when a failed Restart's new agent host dies or stops answering while it is being shut down, Farhelm
  forgets the agent process it had already recorded for that launch. On macOS, or Linux without systemd user scopes, an
  agent process from that failed start that ignores the hangup can then outlive the cleanup, and later Stop, Restart or
  Delete do not reach it.
- Already on main, not from this plan: the lint of the `farhelm` package fails because of an unused helm function
  (`save_ntfy_config` in the helm's ntfy module). Removing or using it is a small follow-up.

### PRs

1. Delete ends stopped or stuck agent hosts: https://github.com/scode/farhelm/pull/5548/changes
2. Stop keeps a finished agent's exit code: https://github.com/scode/farhelm/pull/5553/changes
3. Restart reports a database failure to record it: https://github.com/scode/farhelm/pull/5557/changes
4. A failed Restart keeps the new launch when its cleanup is unconfirmed:
   https://github.com/scode/farhelm/pull/5563/changes
5. macOS: the version-keeping helper no longer holds the agent's connection:
   https://github.com/scode/farhelm/pull/5565/changes
6. Safer, more thorough startup cleanup of leftover agents: https://github.com/scode/farhelm/pull/5571/changes
7. Supervisor stop waits for agent sessions being started; truthful unreachable messages:
   https://github.com/scode/farhelm/pull/5574/changes
8. A working agent's activity is batched like other sessions': https://github.com/scode/farhelm/pull/5579/changes
9. Tab opening, Restart offers and stop races guarded: https://github.com/scode/farhelm/pull/5585/changes

### Checks

Run now through the test recorder (run ids are its short ids; the per-PR runs are `cargo nextest run` with a test-name
filter for the named suites):

- On the finished stack (all nine PRs together): `cargo nextest run -p farhelm-supervisor`, 1992 passed (9ca0b835);
  `cargo nextest run -p farhelm -E 'binary(e2e) & test(/^(direct_agents|host_reclaim|launch_sentinel_error_status|host_restarts)::/) | binary(session_hold)'`,
  60 passed (3b7a3448). One helper test returned early because this machine has no zsh, so its zsh case did not run.
- PR 1 (#5548): `cargo nextest run -p farhelm-supervisor`, 1972 passed (06b0f439); direct-agent tests after the review
  fixes, 299 passed (7662abcb). One existing test failed on the first wider run (1c2e38eb) as an expected result of the
  fix: its stand-in host is the test process itself, which can never exit, so its end is now reported as unconfirmed. It
  was adapted and passes (46176929).
- PR 2 (#5553): direct-agent, status, stop and sweep tests, 562 passed (c2e44e50); 157 passed after the review fixes
  (a8fa620e).
- PR 3 (#5557): direct-agent and Restart tests, 160 passed (151ed50f).
- PR 4 (#5563): direct-agent and Restart tests, 161 passed (a811824d).
- PR 5 (#5565): the version-keeping helper's tests, 10 passed (ed0da6b9).
- PR 6 (#5571): startup cleanup and Restart tests, 168 passed (e506342e); 40 focused tests passed after the reviews
  (c88d5472).
- PR 7 (#5574): stop-wait, agent connection and spawn tests, 120 passed (8c47d6c0).
- PR 8 (#5579): activity and status tests, 146 passed (6df65651).
- PR 9 (#5585): direct-agent, Restart-offer and tab tests, 371 passed (a38d545c); tab tests after the final wording, 3
  passed (99ff8b7f).
- The new tests of PRs 2 to 9 were also run with their fix disabled, and each failed: b21c89d5 (PR 2), 5a62ef67 (PR 3),
  033b5d22 and 46c5595f (PR 4), e0f3331d and 96102cbf (PR 5), 772e75c9, 4187fffb, 1826823a and 28de78d7 (PR 6), 531368e7
  and f94487b5 (PR 7), 8856671f, b646e8ab, 658559d0 and cc575e3d (PR 8), 565e6c42, 5635e834, 1f3b7452, 1a04fc13,
  111519f3 and 2e9d0695 (PR 9). The one exception is PR 6's startup wait check, which passed with the wait removed
  (6ae3424f; see "Tests not written" above). PR 1's new tests were not run with the fix disabled; this was not done, and
  it is a gap in the evidence for PR 1. One of them was written for a case PR 1's spec review found missing in the code,
  and it was added together with that code fix.
- On every PR: `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`, the spec check (0 errors), the
  changelog fragment format and the test-sleep check all pass.

Reused: none. Skipped: the full test battery (each change is local to the suites above, and the finished stack's
supervisor and end-to-end runs cover their interaction); CI, which runs only on demand. Not completed: the lint of the
`farhelm` package, which PR 5 changes. It fails on the unused helm function already on main (see follow-ups), so PR 5's
own test code has not been lint-checked.

### Review gate and spec review

Every PR had an independent code review (one fresh reviewer each). None found a blocking bug. Fixes applied from them
include: a Restart that races a Delete now ends the old agent host it took over (PR 1), the startup cleanup now waits
for an interrupted pass to stop before the supervisor serves (PR 6), and opening a tab now waits outside the session's
lifecycle lock, so a stuck agent cannot hold up Stop or Delete (PR 9). PR 1's spec review also caught that an
unconditional Delete could not end a host that had stopped across a supervisor restart; that was fixed and tested.
Findings not applied are listed above as follow-ups.

Spec-compliance reviews ran on each PR that edits a spec (1, 2, 4, 6, 7, 8 and 9) before its first push; PRs 3 and 5
change no spec and were screened against the plan's spec list. The whole-stack review then found text fixes, applied in
their PRs: three summary lines that read wider than their rules (which hosts Delete may signal, and that pending Restart
cleanups are left to their retry), and the two leftover-agent cleanup rules the review tooling never routed for agent
code, moved as described above. A second blind review, limited to those fixes, found two more small text fixes (the rule
about sessions that stay undeletable now covers a leftover host that does not answer, and one code comment cited the
wrong rule); they were applied and checked without a further review. Outcome: reviewed, then verified via delta review,
then corrected locally. Nothing needed your decision.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained, among others:

- direct-agent-runtime-stability: a direct agent's views close when its host goes away (dropping its connection), it
  shows as unknown while its host is unreachable, a start whose input breaks fails, and a direct agent catches up with
  its host before it is served.
- direct-agent-startup-and-replay and direct-agent-clear-and-restart: how a direct agent's run and transcript are
  restored at startup, and the supervisor's side of `/clear` and Restart.
- Terminal tab changes, among them not counting a tab whose close confirmed its host ended.

Two more plans landed in the same round: slash-command-selection (the desktop app's slash menu for direct agents), just
before this one, and config-export-import (a configuration export and import in Settings), just after. Neither touches
the supervisor's direct-agent code.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in four places in
the supervisor, each resolved by keeping both sides:

- Main and this plan each added a field to a running direct agent's state: main's marker for an agent that continues no
  conversation, and this plan's record of the agent host it adopted. Both are set everywhere the state is built.
- The description of which hosts a session still has untold: this plan's unreadable agent host first, then main's tab
  whose close confirmed its host ended. The code checks them in that order.
- The rule text about a Restart refused while the agent catches up with its host (main's) and this plan's sentence on an
  unconditional Delete.
- In the Restart code, main's trimmed comment now sits above this plan's moved line, and still describes it.

The cross-plan review, the monitor's and an independent one, found no interaction that needs a fix. In particular, when
main now drops a direct agent's connection because its host went away, this plan's record of the adopted host is kept,
so Delete and Restart can still end that host with a verified signal, as the plan intends. It recorded two points that
need nothing now:

- Since main's catch-up change, opening a direct agent's tab during a long catch-up is refused after about five seconds
  with a "still connecting" message the user can retry. The comment on that wait does not mention catch-up.
- If the agent host dies after its agent has ended but before Stop, the agent's last error output is no longer kept,
  because main's change drops the connection that held it. Stop still records the exit code.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in three shards. One came back clean. Another found one thing to fix
in this work: the rule on reclaiming leftover agent hosts at startup said only that a missing agent socket directory
reclaims nothing. The code also reclaims nothing, not even launches that were only recorded, when the directory is one
the supervisor refuses for safety (a symlink, or one whose permissions let others reach it) or cannot inspect. A reader
of the rule could have expected those launches to be settled first, which would mean contacting sockets in a directory
the supervisor does not trust. The landing added that case to the rule's detail. It follows the unchanged code and the
rule that governs the agent socket directory, and changes no behavior or routing, so it closed locally without another
review, after the spec-tree check and the delta routing (no newly routed rules) confirmed it.

Two shards also reported their review as incomplete, only because the spec-tree check failed on the slash plan's rule
summary (fixed in that plan's landing) and on the configuration plan's client rules (fixed in that plan's landing).
Neither file is one this plan changes, and both reviews were otherwise complete, so the passing spec-tree check after
those fixes closes that gap without a rerun.

So: reviewed, then corrected locally.

The reviews recorded points that need nothing now:

- Several rules could name existing tests as their enforcement, among them the unconditional Delete's signal tests.
- One new history entry, for Restart, does not name its source (a triage of the Restart unwind order, this plan's fourth
  PR).
- Optional wording: the rule on a Stop waiting for its hold could list Restart among the closes that settle it; the rule
  on resuming a direct agent could say "that its kind accepts", as the code checks; the rule on ending a host could say
  the process found serving its socket is verified as the recorded host.
- Several warnings about undeclared module dependencies on touched code predate this plan.

Nothing in the executor's report was made untrue by the landing.

#### Checks

The round's three plans were checked together, stacked in queue order on the rebased main: slash-command-selection, then
direct-agent-supervisor-lifecycle, then config-export-import.

Checks run now, on the round's rebased stack with the configuration plan's compile fix but before the landing's other
fixes (each plan's notes describe its fixes):

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on
  main; `cargo build -p farhelm --bins`; the library and binary unit tests of every crate the three plans change,
  through `python3 scripts/record-test-run.py` (`cargo nextest run --lib --bins` with `-p` for `farhelm-gui`,
  `farhelm-helm`, `farhelm-helm-client`, `farhelm-proto`, `farhelm-supervisor` and `farhelm`, c1131013: 9105 passed, 19
  ignored by design); the `session_hold` integration test the lifecycle plan changes (28379c0a: 7 passed); the
  end-to-end modules over direct agents and restarts, `direct_agents`, `structured_launches`, `host_restarts` and
  `restart_with_resume` (b10bec84: 69 passed; one test, `the_protocol_survives_a_login_zsh`, skipped itself at runtime
  because the worker has no zsh, and none of the plans touches it).
- Locally: the desktop app's screenshot goldens, full comparison (`python3 scripts/check-gui-goldens.py` through the
  recorder, 925c8298: every picture matches). The slash plan changes the prompt editor's drawing and the configuration
  plan adds a Settings page.

Checks run now, after the fixes:

- On the test worker, after the configuration plan's code fixes: `cargo clippy -p farhelm-gui --all-targets`, clean; the
  desktop app's whole Settings test module (`cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/)'`). Its
  first run (b946f980) failed one test, the configuration landing's new scroll test, whose setup shrank the window
  before clicking Export, so the click missed; with the window shrunk after the export starts, the rerun (ebbf3757)
  passed all 333 tests, both new tests among them. Only rule text and one code comment changed after that run.
- A red check of the configuration landing's two new tests on the test worker: with both of its code fixes undone, both
  tests fail (2663ffb8). Without the scroll fix, the outcome line is drawn far below the visible part of the page;
  without the refusal, the import goes ahead.
- Locally, at the final head: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the
  changed files; `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0
  unexplained); `python3 scripts/check-agents-md.py`.

Reused: the clippy, build, library, integration, end-to-end and golden runs above were on the head before the fixes.
Since then the slash and lifecycle plans changed only rule text, and the configuration plan changed rule text, its
Settings page's close refusal and import refusal, and two tests. The Settings rerun and the clippy run cover those code
changes, and neither changes any drawing at rest, so the earlier runs still cover the final head.

Skipped: the full test battery, because the runs above cover every crate and end-to-end area the plans change.
