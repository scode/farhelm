# What should users know about jobs that can end with a session, tab or host?

- Outcome: deadlocked
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `stopping-turn-ends-background-commands-unsaid.md`,
  `suspended-container-promise-ignores-reboot.md`, `restart-kills-background-jobs-unannounced.md`,
  `ended-session-delete-kills-background-jobs.md`, `exit-in-tab-kills-detached-jobs.md`,
  `tab-end-kills-users-tmux-server.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

What should users know about jobs that can end with a session, tab or host? On Oct 22 you accepted ownership of shared
servers (“you're on your own”). On Nov 21 you chose “Hang up shells; accept the reaping”. This keeps both cleanup
decisions.

## As the user

A dev server may die when the user cancels a turn. Jobs that look independent of a tab can still depend on it.
Suspending a container doesn’t save its memory through reboot.

## Decision

Deadlocked on extra safeguards. All would explain that cancelling a turn can stop earlier commands, a reboot ends
suspended container processes, Restart ends jobs, deleting an ended session can kill leftover work, shell exit can end
detached jobs, and a shared server started here can take outside work with it. One wants help alone, one would also
report confirmed stops, and one would check and ask before cleanup.

## Why

Help can be missed. A later notice cannot save a job, while asking about every helper could make warnings meaningless.
Only name commands known to have stopped.

## Where the members differed

Two initially favored warnings alone. They split over what additional evidence should trigger a notice or a question. No
pair agreed on the minimum. The maintainer's options were expanded after debate to include Report confirmed stops and
Check before cleanup.

## Members' answers

### A, first answer

#### As the user

I ask my agent to start a dev server or a long training run, then carry on. Later I press Escape on a bad turn, restart
the idle agent to update it, tidy away an old session, or type `exit` in a tab. The job is gone, and nothing connects it
to what I did. I'd care most about hours-old jobs, and about anything I started with `nohup` or tmux because those
normally survive. I'd accept Farhelm cleaning up if it told me.

#### Decision

Keep the cleanup, but say so where it happens:

- **Cancel:** name the commands that stopped with the turn.
- **Suspend (containers):** say processes continue "unless the machine restarts".
- **Restart, Stop, Delete, Replace and closing a tab:** say background programs end too, including a tmux server first
  started there.
- **New tabs and sessions:** put the `exit`, `nohup` and tmux rule in the help text, not a popup.

Restart gets no new question.

#### Why

Users can't guess these losses, and the suspend promise is wrong for containers. B leaves out `exit`, where expectations
differ most from an ordinary terminal.

You accepted the cleanup twice. The November finding also mentioned that Delete may ask nothing. Neither ruling said
users needn't be told.

Asking on every Restart would train people to click through. An idle agent also has helper processes that Farhelm can't
reliably tell from jobs.

One correction to item 21: after a reboot, sessions that were live should show as Interrupted, so the loss isn't
completely hidden.

#### What the user would still run into

- **Deleting an ended session with no open tabs still asks nothing, and `exit` still ends jobs without a word.** Nothing
  fundamental requires this, and typical users could be bothered. On Linux, Farhelm could check for leftover programs at
  that moment, then ask before Delete or show a notice after `exit`. That needs no ongoing tracking.
- **One-click Restart of an idle agent warns only in help text**, which keyboard users may miss.

#### Doubts

Help text read weeks earlier may not save anyone's job. The check at that moment may be the better fix, but it reopens
the November ruling, and notices about programs like `ssh-agent` could be noisy. I found no recorded run showing that
the real agent ends earlier commands on cancel.

Option: A Confidence: unsure Limits: avoidable

### A, final answer

#### As the user

I leave a training run going, and tomorrow I type `exit` in that tab or delete the ended session. A tip I read yesterday
won't come to mind. If the run stops, I at least need to know what stopped and when. Best of all would be hearing before
it happens. If a small helper I never knew about also stopped, one extra line about it would be a minor annoyance.

#### Decision

Keep the cleanup rules. The minimum is:

- **Help text: required.** Use A's wording for all six cases, with nothing popping up when a tab or session opens.
- **A notice afterwards: required when a tab's shell exits, or when an ended session is stopped, deleted, replaced or
  restarted.** Show it only if Farhelm saw programs still running just before cleanup and confirmed they ended. It lists
  them, for example “Also stopped: python train.py”, without calling them your jobs. If nothing was seen, it says
  nothing.
- **A check and question beforehand: not required.** It's the better protection for Delete, but it reopens the November
  ruling, so that choice is yours.

#### Why

Help text can't tell anyone that their run just ended. You called telling users what happened a basic principle, with an
exception only when a rare or minor problem would take extreme complexity to fix. This doesn't look extremely complex:
on Linux, Farhelm can already list a group's programs.

The chair is right that a successful cleanup proves nothing about whose program it was. A factual list doesn't need to
know.

#### What the user would still run into

- **The notice comes too late to save the work.** This is avoidable by checking first, then asking or keeping the tab
  open.
- **Restarting an idle agent warns only in help text.** This is avoidable, but its normal helpers would make a notice
  noisy.
- **Some detached programs survive cleanup.** The wording should say “can end”.

#### Doubts

Nobody has measured how often helpers would trigger the notice. If it's often, people will ignore it. Mac support needs
the slower process search. Real cancellation remains unobserved.

#### What changed

I narrowed the notice to programs seen beforehand and confirmed gone, and it no longer implies they were the user's
jobs. C dropped the notice over helpers such as `ssh-agent`, a risk I had raised. I still think it's worth having: the
written rules say a tab usually reuses a helper that is already running, so most exits should stay quiet. B is right
that asking before Delete protects more, and it could use the same check. I leave it out of the minimum only because of
the November ruling.

Option: other Confidence: unsure Limits: avoidable

### B, first answer

#### As the user

I ask my agent to start a preview server. Later I interrupt an unrelated request, or restart the idle agent to pick up
an update. I expect the preview to keep working.

I'd be more upset if I detached from tmux, did more work in it over SSH, then lost those windows when I typed `exit` in
an old Farhelm tab. Detaching was supposed to make that safe.

#### Decision

Keep the cleanup rules and warn about all six consequences. Explain them before the relevant action, including when
opening a tab or session, and make the warnings available to keyboard users without adding routine confirmation
questions.

#### Why

“Exited” tells me what happened to the agent. It tells me nothing about whether deleting its row will stop my build. The
maintainer accepted that cleanup, and separately made clear that questions should explain what the user is agreeing to.

Explain that Restart keeps separate tabs but ends the agent's remaining jobs. Mention earlier commands in Antigravity's
cancellation hint and outcome. Explain that exiting a tab can end detached jobs and shared servers first started there,
including later work from elsewhere. Say on Suspend and the paused container card that a host reboot preserves files but
ends processes.

These distinctions need no inventory of running jobs.

#### What the user would still run into

Someone returning days later can forget the warning and lose work through an action that asks nothing. Removing that
risk would require detecting remaining jobs and offering to keep them alive, or changing ownership. I'd keep the agreed
cleanup behavior. Some detached jobs can survive, so avoid promising every job ends.

#### Doubts

I couldn't verify which earlier commands the real agent stops. Describe the risk without claiming a particular command
died.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I delete an exited session while tidying up. If my overnight build is still running there, I'd want to find out while I
can still cancel Delete. A notice afterwards explains why I lost the build, but I've still lost it.

Typing `exit` after detaching from tmux is different. I've already ended the shell, but I'd still want to know if that
also ended my tmux server.

#### Decision

Keep A's warnings across all six cases. Before Restart, Stop, Delete or Replace of an exited session, check for
remaining programs and ask if any are found, respecting the confirmation preference. After a tab's shell exits, report
programs that cleanup demonstrably stopped.

#### Why

The minimum for an explicit destructive action is a chance to reconsider when Farhelm knows something remains. A single
check at that point needs no ongoing tracking. Show the programs found, without claiming they're user jobs. A successful
cleanup alone warrants no notice.

For automatic tab closure, preventing the loss would require retaining jobs after the shell exits. I'd keep the agreed
cleanup rule. Explain `exit`, detached jobs and shared servers in opening help. Warn about idle Restart, earlier
commands on cancellation, and container reboot on both suspension surfaces.

#### What the user would still run into

Automatic tab cleanup and idle Restart can still cost real work. Preventing that requires retaining jobs or asking more
often. Helpers can trigger unnecessary questions after exit. Unidentified programs may escape both warnings and cleanup.

#### Doubts

I don't know how often shell startup helpers would trigger questions. Real-agent cancellation remains unverified.

#### What changed

A's distinction between observing surviving programs and confirming their termination matters. But if Farhelm can
identify survivors before an explicit Delete, waiting until afterwards wastes its best opportunity to protect the user's
work. That justifies revisiting November's decision narrowly.

Option: other Confidence: unsure Limits: avoidable

### C, first answer

#### As the user

I leave a dev server, build, or `nohup` job running in an agent or shell tab, or suspend a container before its machine
restarts. Later I press Escape to cancel a turn, click Restart on an idle agent, delete an exited session, or type
`exit` in that tab. Nothing warned me—and for a suspended container, Farhelm promised its processes would resume—yet
those jobs vanish silently, along with any `tmux` windows I later opened from outside if that tab started `tmux` first.
I want honest wording where I act and to know when a background job is stopped.

#### Decision

Keep current cleanup behavior, but place warnings where the risk occurs: clarify Stop turn help, the prompt hint, and
`Turn cancelled` (naming stopped commands); add "until the container host restarts" to container Suspend and notify if a
suspended container is found stopped; say in Restart help, `Restart with…`, bulk Restart/Replace, existing
Delete/Replace/Stop prompts, and docs that leftover background jobs end too; fix the docs (and brief new-tab help) for
`exit` and shared servers like `tmux`, and show a notice when typing `exit` actually stops surviving jobs or containers
instead of warning on every tab or session open.

#### Why

Option B leaves Delete/Replace prompts contradicting the docs and leaves `exit` silent (with docs implying `exit` is
gentler than Close). Option A gets the first four right, but explaining detached jobs and `tmux` when opening tabs or
sessions clutters the normal flow, misses keyboard users (`Cmd+T`), and still kills `nohup` jobs silently on `exit`.
Reporting surviving kills on `only_if_dead` via `close_host_tab`'s existing notification path beside `sweep_for_close`
needs no continuous job tracking and stays quiet on normal shell exits, while fulfilling the Oct 22 docs decision for
shared servers.

#### What the user would still run into

- One-click Restart of an idle/ended agent, row-menu Delete of an exited session, and typing `exit` in a tab still kill
  surviving jobs (and a session-started `tmux` server) without asking first; on `exit` the notice comes after the kill.
  Avoiding this requires checking for live children before acting and asking or keeping the tab open; a typical
  developer using `nohup` or background builds can plausibly lose real work.
- Container memory loss on host reboot and Antigravity's own turn-cancel kills are necessary (Podman pause is in-RAM;
  the agent controls cancellation).

#### Doubts

The `exit` notice must verify actual surviving processes or stopped containers, not a briefly uncollected scope, to
avoid false alarms. Real `agy acp` earlier-turn cancellation was not reproduced; naming only commands the transcript saw
cancelled stays accurate either way.

Option: other Confidence: confident Limits: avoidable

### C, final answer

#### As the user

I leave a dev server, build, or `nohup` job running in an agent or shell tab, or suspend a container before its machine
restarts. Later I cancel a turn, click Restart on an idle agent, delete an exited session, or type `exit` in that tab.
Nothing warned me—and for a suspended container, Farhelm promised its processes would resume—yet those jobs vanish
silently, along with any `tmux` windows opened later from outside if that tab started `tmux` first. I want clear, honest
wording where I act without noisy alerts or extra prompts on routine cleanup.

#### Decision

Adopt Option A as the minimum required—keep current cleanup rules and warn in place with no process tracking or new
confirmation prompts:

- **Cancel turn:** say in Stop turn help and the prompt hint that cancelling can stop running commands, and name only
  commands the agent reported cancelled on `Turn cancelled`.
- **Container suspend:** add "until the container host restarts" to Suspend help and the paused card.
- **Restart and teardown:** say in Restart help, `Restart with…`, bulk Restart/Replace, existing Delete/Replace/Stop
  prompts, and docs that leftover background jobs (and shared servers like `tmux` started there) can end too, without
  promising every detached job stops.
- **New tabs and sessions:** put the `exit`, detached-job, and shared-server rule in concise help text and docs, never a
  popup.

#### Why

The three tiers trade off differently, and a cleanup sweep alone cannot tell a user's job from a stray helper:

- **Help alone (Option A — minimum required):** fixes every untrue promise and missing disclosure across all six items,
  respects both the Oct 22 and Nov 21 rulings, and adds zero false alarms or host inspection.
- **Notice after confirmed cleanup:** still loses the job, yet requires pre-kill process-name capture (since
  `kill_scope` returns only whether the scope existed, not what ran) plus post-Delete notice plumbing, and risks noisy
  notices whenever an exited agent leaves a stray MCP/language server or a tab starts a helper like `ssh-agent`
  (`R-1S92G`).
- **Check before cleanup:** the only tier that can save a job on exited-session Delete, but it reopens the Nov 21 ruling
  (`R-A4QZ1`), requires pre-Delete host checks (including macOS marker scans), false-prompts on stray agent helpers
  during routine cleanup, and still cannot save `exit` or idle Restart.

#### What the user would still run into

- One-click Restart of an idle/ended agent, row-menu Delete of an exited session, and typing `exit` in a tab still kill
  surviving jobs (and a session-started `tmux` server) silently if the user missed or forgot help text. Avoiding this
  requires inspecting live processes before teardown and asking or keeping the tab open; a typical developer using
  `nohup` or background builds can plausibly lose real work.
- Container memory loss on host reboot and Antigravity's own turn-cancel kills are necessary (Podman pause is in-RAM;
  the agent controls cancellation).

#### Doubts

Help text read earlier is easy to miss or forget for `exit` and row Delete. Real `agy acp` earlier-turn cancellation
remains unverified.

#### What changed

Held Option A (`unsure`, `avoidable`). Members A and B make a real user point that help text can be forgotten, but both
proposals run into the same fact: a cleanup sweep does not distinguish a user job from routine helpers. A post-cleanup
notice pays inspection and noise costs without saving the work, while a pre-Delete check reopens the Nov 21 ruling and
adds friction on stray agent helpers. Option A is the clean minimum required unless the maintainer chooses to reopen
November's ruling.

Option: A Confidence: unsure Limits: avoidable
