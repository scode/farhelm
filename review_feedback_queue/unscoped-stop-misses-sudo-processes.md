# Without systemd scopes, Stop reports success while programs run through sudo keep running

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, or for a Linux session that an earlier release started without a systemd scope, Farhelm's process cleanup
can't see anything running under sudo. If a wrapper prefix starts the agent through sudo, Stop answers that the session
stopped although the agent was never signaled and keeps working, and Restart can then start a second one. Programs that
the agent or a tab started through sudo can also be left running without any warning.

## Details

Bucket: `high`. Stop says it stopped an agent that keeps running, Restart can start a second one beside it, and Delete
can report a clean removal. Processes are left behind, not lost, so not highest. The path relies on Bash replacing
itself and sudo staying resident, which were not run.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-3/f2`, `sup-teardown-2/l4`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-VWAAM's accepted gap is 'detached descendants Farhelm cannot identify'. The session's
own root process is neither detached nor unidentified, and R-A2RY0 and R-TMNM3 require an unexaminable process to count
as unconfirmed. R-EWWP0 mentions a setuid program, but only one whose environment is unreadable and that 'has left the
terminal's tree'. For detached programs started through sudo, R-EWWP0 and R-MMTRR may cover part.

Location: `crates/farhelm-supervisor/src/procs.rs:1536`

Both process-table walks drop every process whose effective uid is not the supervisor's before the caller sees it: macOS
procs.rs:1536, Linux procs.rs:1005-1007. The macOS sysctl returns those rows; they are discarded without a soft error.

Case 0, the sweep's own named root. validate_root_identity (sweep.rs, just before root_from_read) checks the terminal's
root process with procs::read_process. That read has no owner filter on either platform when the row is readable
(procs.rs:1029; macOS read_process, whose comment says no uid filter is needed), so a root-owned process passes. The
identity then enters enumerate_tree as a seed, and a seed is kept only if the filtered snapshot contains it (the loop
over `seeds`, sweep.rs around 661). A root-owned one is dropped with no error. Without a marked process, `found` is
empty: nothing is signalled, confirm_gone has nothing to check, and kill_process_tree returns Ok. So a process that was
positively identified and validated alive is forgotten between two reads that disagree about scope. The rule in
root_from_read (an unexamined root is unconfirmed, never gone) is bypassed.

Case 1. A descendant running as root is never in the found set, so nothing signals it or counts it as unconfirmed.

Case 2. A process running as the user below a root-owned sudo has a parent that is absent from the table, so
expand_ppid_closure cannot reach it although every parent link is intact. The marker scan does not recover it, because
sudo's default environment reset removes FARHELM_SESSION_ID.

The comment at procs.rs:118-122 justifies the filter by saying such rows are ones nothing downstream can act on; that
overlooks their use as validated roots, as links to the user's own processes, and as evidence that something survived.
When the terminal host is later ended, the hangup can still end a foreground job. Delete ends the hosts after the sweep
(teardown.rs, finish_teardown_steps); Stop leaves the terminal host running, so no hangup reaches the agent there.

How to verify: read the filters, the seed loop and expand_ppid_closure; unit tests can feed the closure a table with a
missing middle parent, and the seed step a validated root missing from the table. Fix: one change covers all three
cases: keep other-uid rows in the table as roots and walk-through links, and report any that survive as unconfirmed. A
fix limited to the descendant walk would leave case 0, and one limited to the named root would leave cases 1 and 2.

Confidence: confirmed from source for the filter, the dropped seed, the broken walk and the missing error; the sudo
environment reset is sudo's documented default, not checked on a Mac.

possible_cover: R-VWAAM promises unscoped cleanup of processes still descended from the session's terminal; its accepted
gap is limited to detached descendants Farhelm cannot identify. R-EWWP0 accepts a setuid program only through its
unreadable environment, once it 'has left the terminal's tree'. R-M2CHK and R-MMTRR accept only those limits. R-A2RY0
and R-TMNM3 want an unexamined process to count as unconfirmed.

The full path for case 0: a wrapper prefix is run by `bash -c` (R-A2100;
`crates/farhelm-supervisor/src/service/core.rs:3215`), and every stage before it replaces itself (`launch.rs:1009`,
`1678`), so with a one-command prefix such as `sudo -u someone` the terminal's own process is sudo, owned by root.
`validate_root_identity` (`sweep.rs:1699`) accepts it, and `enumerate_tree` (`sweep.rs:657-668`) then drops it because
the snapshot leaves out other users' processes. Signals and the final confirmation cover only what was found
(`sweep.rs:1168-1290`), so the sweep returns Ok. `stop_live_agent` records StopCompleted and the Stop handler replies
SessionStopped (`handlers.rs`, end of `stop_session`). The session list keeps showing the session live, since a live
terminal outranks the recorded exit (`session_status` in `status.rs`), which contradicts the reply. Restart treats the
Ok as permission to relaunch. It and Delete later end the old terminal host, whose hangup normally ends sudo, but
nothing confirms it.

R-A2RY0 says that an operation whose cleanup cannot be confirmed 'fails visibly instead of reporting success or carrying
on', and R-TMNM3's summary says 'an unexaminable process counts as unconfirmed'. The exception R-M2CHK is for processes
Farhelm has no way to identify; this one it identified by pid and start time.

A narrower fix for case 0 alone: after each enumeration, and before returning Ok, re-read every root that is missing
from the walk. If the same process is still there, report it as unconfirmed so that Stop, Restart and Delete refuse. A
scoped launch is not silent: its scope stays loaded and the operation refuses.

Unverified premises, all about outside programs: Bash replaces itself with a single simple command, sudo stays resident
as root above the agent, and sudo resets the environment by default. Nothing was run.
