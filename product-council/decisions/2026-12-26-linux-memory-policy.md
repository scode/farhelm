# Should a Linux memory kill of one child end the session?

- Outcome: confident
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `memory-kill-ends-whole-session.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-26

## The question

Should a Linux memory kill of one child end the session? The Dec 24 memory ruling protected the supervisor. The outcome
here varies with host policy.

## As the user

On some Linux hosts, running out of memory during a build can take down the agent and other jobs along with the
compiler.

## Decision

Ask Linux to keep surviving programs alive in both sessions and terminal tabs when one process runs out of memory. Fall
back on older hosts. No new diagnosis is required here.

## Why

A failed compiler is recoverable while the agent survives. This cannot save a process Linux kills directly or a whole
group killed by another policy. The recorded example used a memory cap.

## Where the members differed

All three favored prevention from the start. One initially considered unexplained deaths a substantial gap. They agreed
that reliable diagnosis is a separate job.

## Members' answers

### A, first answer

#### As the user

My agent runs a big build on a small Linux machine, and memory runs out. I expect the build to fail, and the agent to
see that and retry with fewer parallel jobs. Instead the whole session ends, including my dev server, and it just says
"Exited". I restart, the agent runs the same build, and it happens again. I'd be annoyed and would blame Farhelm.

#### Decision

When Linux kills one program for lack of memory, everything else in that session or tab keeps running, wherever the
system supports it.

#### Why

This matches what recent Linux systems do for ordinary logins. The agent sees the failed command and can adapt, which is
more useful than explaining a dead session.

Farhelm starts each session and tab in its own systemd group without choosing a memory policy. The default on this
machine is to stop the whole group, and systemd's manual describes that behavior. The project already hit it in its own
test runs and set "continue" there.

The cost looks low. It is one launch setting, and Farhelm already checks for a launch flag that arrived one systemd
release later, so that check can probably cover this too. B would explain the loss without preventing it.

#### What the user would still run into

- **If Linux kills the agent itself, the session still ends without mentioning memory.** This is avoidable by adding B's
  explanation later. It should be less common, because Linux generally picks the largest process, often the build. The
  conversation can usually be resumed.
- **Some machines run a separate memory guard that kills whole groups.** Farhelm's setting can't prevent that.
- **Older systems may keep their current behavior,** because they may lack the setting.
- **Sessions already running change only after a restart,** because the policy is chosen at launch.

#### Doubts

Nobody has reproduced this on a machine without a memory cap. An isolated test should confirm that the agent survives.
If whole-group kills turn out to be common on desktops, B's explanation becomes worth adding soon.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

My agent runs a big build on a small Linux machine and memory runs out. I expect the build to fail and the agent to try
again with fewer jobs. Instead the agent, my dev server and everything else in the session end, and I see only “Exited”.
I restart, and the same thing happens.

#### Decision

When Linux kills one program for lack of memory, keep the rest of that session or tab running wherever the system
supports it. Explaining memory kills isn't required for this fix.

#### Why

Prevention solves the common complaint. The agent stays alive, sees its command fail and can adapt.

Diagnosis is a separate improvement for when the agent itself is killed. An exit code can't prove the cause, so Farhelm
would have to collect evidence from Linux before the session's group is cleaned up. It shouldn't guess “out of memory”
from the code alone.

We don't know how often this happens without a memory cap, but that doesn't change the answer. The setting is cheap, and
systemd documents the same policy for uncapped groups. It needs its own support check, because it arrived in a different
systemd version from the flag Farhelm already checks for.

#### What the user would still run into

- **If the agent itself is killed, the session ends without mentioning memory.** This is avoidable with the evidence
  collection above. I call it small because Linux usually picks the largest process, often the build, and the
  conversation can usually be resumed.
- **Linux or a separate memory guard can still kill the whole group.** Farhelm can't guarantee otherwise.
- **Older systems may keep today's behavior,** because they lack the setting.
- **Sessions already running need a restart to benefit.** That is small and happens once.

#### Doubts

The effect was seen only under a memory cap. An isolated test should confirm that the agent survives and that older
systems still launch.

#### What changed

My decision is the same. C is right that the two systemd features need separate checks, so I no longer suggest one check
could cover both. B rates the missing explanation as avoidable. I agree it could be removed, but after this fix it
affects a much narrower case, so I still call it small.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

My agent starts a large build on a small Linux host. If a compiler runs out of memory, I want the agent to see the
failed build and try again with fewer jobs. Losing the agent and my preview server too makes recovery harder. Seeing
only “Exited” gives me little reason to change the next attempt.

#### Decision

Ask Linux to leave surviving programs running when one runs out of memory, wherever supported. Apply that to both the
main session and each terminal tab.

#### Why

A failed compiler is something the agent or I can recover from immediately if the terminal stays alive. Explaining why
everything disappeared helps less than keeping it running.

Farhelm groups each launch and tab separately for cleanup. Neither requests a memory policy. The earlier protection
covers the supervisor's group, a different problem. The project's own capped test workload recorded the whole group
stopping under the default policy and surviving a subsequent memory kill with `OOMPolicy=continue`.

That warrants checking support before using the setting and verifying it under an isolated memory limit. Older hosts
should still launch normally.

#### What the user would still run into

Linux can kill the agent itself, select a whole group, or kill more processes if memory remains scarce. Farhelm can't
guarantee survival. An unexplained exit can still lead to a repeated failed build. Reporting confirmed memory kills
would require collecting reliable evidence from the host and retaining it with the outcome. An exit code alone doesn't
establish the cause.

#### Doubts

The recorded failure involved a memory cap. I couldn't establish how often an ordinary uncapped session would suffer the
same fate. The benefit when it does justifies the compatibility work.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

My agent starts a large build. If Linux kills a compiler for using too much memory, I want the agent to see the failure
and try again with fewer jobs. Losing the agent and preview server too makes an otherwise recoverable failure much more
disruptive.

#### Decision

Ask Linux to keep surviving programs running after a memory kill, wherever supported, for both sessions and terminal
tabs. Don't make diagnosing memory kills a prerequisite for this protection.

#### Why

Keeping the agent alive lets it respond to the failed command immediately. The project's capped workload demonstrated
both the unwanted group shutdown and the benefit of requesting `OOMPolicy=continue`. That's sufficient reason to check
compatibility independently and verify the behavior under an isolated memory limit.

The earlier supervisor protection addresses a different group. Adding diagnosis here would require collecting reliable
evidence before it disappears and preserving it for display. An exit code alone cannot establish that memory ran out.

#### What the user would still run into

Linux can still kill the agent itself or select the entire group. Farhelm cannot guarantee survival. Existing launches
won't gain the preference until relaunched, and unsupported systems retain their current behavior.

A remaining unexplained exit could cause someone to repeat a failed build. Reliable diagnosis would help, but that
requires memory pressure severe enough to end the agent despite the new preference, followed by a retry without useful
clues from the build.

#### Doubts

The frequency of the original failure on uncapped hosts remains unknown.

#### What changed

I still favor prevention. The others persuaded me that the narrower diagnostic gap merits a separate decision. The
unavoidable loss when Linux directly kills the agent is distinct from the inconvenience of an unexplained exit.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I'm working with an agent on a Linux machine and it runs a heavy build or test suite. Memory runs out and Linux kills
one compiler process. In an ordinary SSH login, the build reports a failure and my agent keeps going so we can fix it.
In Farhelm, the entire session dies—my agent mid-turn, any dev server it started, or my shell tab—and the row only says
"Exited", so I restart, run the same build, and hit the same wall. I want only the runaway command to die and my session
to stay alive.

#### Decision

Configure Linux sessions and shell tabs so that when the system kills one child process for lack of memory, the rest of
the session keeps running.

#### Why

Farhelm's own cleanup scopes cause this regression: transient systemd scopes inherit `DefaultOOMPolicy=stop`, whereas
Linux login sessions default to `continue` specifically so one OOM-killed command does not tear down the user's session.
Option B keeps killing healthy sessions and only labels the crash. Probing `-p OOMPolicy=continue` in `scope.rs`
alongside `--expand-environment=no` (independently, since scope `OOMPolicy` arrived in systemd 253 and
`--expand-environment=no` in 254), passing it in `launch_prefix`, and testing under an isolated memory cap fixes the
root cause with low complexity.

#### What the user would still run into

- If the agent itself is killed for memory, or `systemd-oomd` kills the whole group on systems enabling it, the session
  still ends (necessary: the OS killed the agent or whole group to reclaim memory).
- In those cases, Farhelm still shows an ordinary exit rather than naming memory. Removing this is avoidable—observing
  cgroup `memory.events` or systemd's OOM result before `--collect` removes the scope—but adds non-trivial machinery for
  a narrower case where the conversation remains resumable on disk, so it is small.

#### Doubts

None. The project already hit this exact failure on Linux in `crates/agent-host/TESTING.md` and fixed it with
`OOMPolicy=continue`.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I'm working with an agent on a Linux machine and it runs a heavy build or test suite. Memory runs out and Linux kills
one compiler process. In an ordinary SSH login, the build reports a failure and my agent keeps going so we can fix it.
In Farhelm, the entire session dies—my agent mid-turn, any dev server it started, or my shell tab—and the row only says
"Exited", so I restart, run the same build, and hit the same wall. I want only the runaway command to die and my session
to stay alive.

#### Decision

Configure Linux sessions and shell tabs so that when Linux kills one child process for lack of memory, surviving
processes in that session or tab keep running wherever the system supports it.

#### Why

Prevention and diagnosis solve different problems, and prevention fixes the root cause. Farhelm's transient systemd
scopes inherit `DefaultOOMPolicy=stop`, whereas Linux login sessions default to `continue` so one OOM-killed command
does not end the session. Once `OOMPolicy=continue` is set, the common case—a runaway build or test child killed by the
kernel—leaves the agent alive to see the failed build directly, making post-mortem session diagnosis unnecessary there.

Probing `-p OOMPolicy=continue` in `scope.rs` (independently of `--expand-environment=no`, since scope `OOMPolicy`
arrived in systemd 253 and `--expand-environment=no` in 254), passing it in `launch_prefix`, and testing under an
isolated memory cap is low-complexity. Confirming memory kills for the remaining cases is not warranted now: exit code
137 / `SIGKILL` alone is inconclusive, and reading cgroup `memory.events` or systemd's `Result=oom-kill` conflicts with
`--collect` (which removes the scope immediately on exit), requiring unit-retention or D-Bus/journald machinery for an
unmeasured uncapped frequency.

#### What the user would still run into

- If the agent itself is killed for memory, or `systemd-oomd` kills the whole group on systems enabling it, the session
  still ends (necessary: the OS killed the agent or whole group to reclaim memory). Existing sessions pick up the
  setting only after a restart (small).
- In those cases, Farhelm still shows an ordinary exit rather than naming memory. Removing this is avoidable—collecting
  verified host OOM evidence before `--collect` retires the scope—but is small once child-OOM session deaths are
  prevented and conversations remain resumable on disk.

#### Doubts

Uncapped frequency was not measured, though the project already hit this exact `DefaultOOMPolicy=stop` failure in
`crates/agent-host/TESTING.md`. Older hosts (systemd < 253) lacked scope `OOMPolicy` and were not affected by `stop`.

#### What changed

Nothing changed my decision or `Limits: small`. Addressing the chair's question and Member B's `Limits: avoidable`:
diagnosis is not required alongside prevention because `OOMPolicy=continue` prevents the primary child-OOM failure
outright, an exit code cannot prove OOM, and reliably capturing host OOM evidence around `--collect` adds substantial
complexity for a narrower residual case where saved conversations survive. If whole-group `systemd-oomd` kills prove
common on desktops, diagnosis can be added later.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason.

The maintainer chose to keep other programs running where systemd supports it. A separate diagnosis of the failure was
outside the choice.
