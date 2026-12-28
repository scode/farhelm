# Why can Delete refuse after a shell tab disappears?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of close-and-delete-frozen-shell-tabs
- Commit: 6538416ef0b89502edf936ce2c7de65270986b5d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-27)

## The question

What should Delete say when cleanup stalls after a shell exits, or when only the agent's helper is known to be running?
Does closing a frozen tab need any other changes?

## As the user

I closed a terminal and it disappeared. Now Delete says its shell might still be running. In a failed chat I can get an
even stranger explanation. Farhelm can't tell if the agent is running but says “its process still runs.” I need to know
what I risk stopping.

## Decision

1. Confident. Fix Delete now. When Farhelm knows the shell exited, explain that it couldn't confirm cleanup finished.
   Delete can still refuse. If Farhelm lost the exit information, for example after a restart, it still has to report
   uncertainty. Keeping extra history for this rare sequence isn't worth it.
2. Confident. Name the helper now. It is running but won't accept connections, so Farhelm can't check the agent. This
   introduces one unfamiliar term, but leaving it out hides why Farhelm won't assume the agent is gone.
3. Confident. Keep the safeguards. If Farhelm can't identify the tab's process safely, it must refuse. You may have to
   retry Close on a live shell. Automatic cleanup retries after exit don't survive a service restart. Saving those
   retries would help only rarely. A fully detached job can survive where the operating system doesn't keep it grouped
   with the tab and nothing identifies it anymore.

## Why

An incorrect warning can affect a decision to end work. Farhelm already remembers some shell exits and distinguishes a
helper that won't accept connections. Use those facts where available. Fresh evidence of a running shell takes
precedence. Retrying a failed Close automatically on a live shell could interrupt someone who went back to using it.

## Where the members differed

All agreed from the start. Rarity argues for leaving the cleanup message alone, but the information for the correction
is already available on affected tabs. C pointed out that other tabs can lose that evidence. A suggested changing the
agent wording locally. B and C favored naming the helper in the shared explanation. All would check terminal messages
too.

## Members' answers

### Q3: A, first answer

#### As the user

I closed a shell tab and it disappeared. Later I delete the session and Farhelm says it can't tell whether a shell is
still running. I see no tab, so I wonder whether something of mine is still going. This needs three things in a row: the
shell exits, its cleanup fails, and what's left of the tab freezes. I'd rarely see it, but I'd hesitate over a danger
that isn't there.

#### Decision

Change the message now. When Farhelm knows the shell ended, Delete says so and says that cleaning up after the tab
didn't finish. When it doesn't know, it keeps saying that. When it refuses and what it offers next stay the same.

#### Why

- Farhelm already records on the tab that its shell exited, and Stop already uses that fact. Delete's message just
  doesn't look at it.
- That makes this a small wording change with a test, so rarity isn't a good reason to skip it.
- It fits your earlier decision to correct every untrue message, including rare ones.
- C would be too much for this. One known fact needs one sentence, not a detailed breakdown of causes.

#### What the user would still run into

- Delete still refuses at first, though the app may offer to delete anyway. This is small given how rarely it happens.
  Removing it would mean changing the consent checks, which are to stay as they are.
- After Farhelm's service on that host restarts, it may again say it can't tell. This is small, because it is then true.
  Removing it would mean saving the exit to disk.

#### Doubts

The message is built in more than one place, depending on whether the tab was reconnected after a restart. Each needs
the same correction.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I close a terminal, get a cleanup error, and the tab disappears. I then try to delete the session. Farhelm says it
cannot tell whether the shell is still running. Now I'm wondering whether the tab disappeared while something was still
working in it, and whether I should agree to a stronger deletion warning.

#### Decision

Change the refusal now. When Farhelm observed the shell exit, say “The shell exited, but Farhelm couldn't confirm that
cleanup finished. Nothing was deleted.”

#### Why

A shell exiting and everything it started being cleaned up are different facts. Both matter when deciding whether to
proceed with deletion.

Farhelm already remembers that it observed the shell exit. Stop uses that information, while Delete groups this case
with other hidden tabs whose shells might genuinely still be running.

The sequence is unusual enough that I wouldn't build a detailed new account of cleanup failures. Using the evidence
already available is inexpensive and follows the maintainer's earlier decision to correct misleading messages even in
rare cases.

Keep the existing refusal and consent checks. If a fresh answer establishes that a shell is running, that evidence takes
precedence.

#### What the user would still run into

The tab can remain hidden and Delete can still refuse while cleanup is unresolved. Farhelm cannot establish what remains
running through an unresponsive helper. It must retain the applicable safeguards until it has sufficient evidence or
receives the broader consent already available.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I exited a shell tab and it vanished from the tab bar, then cleanup stalled in the background and its helper froze. When
I delete the session, Farhelm refuses and tells me it lost contact with a terminal tab and cannot tell whether its shell
is still running. That contradicts what I just did and makes no sense when no tab is even visible. If cleanup could not
finish, I want Farhelm to say that a closed tab's cleanup hasn't finished because it lost contact with it.

#### Decision

Update Delete's refusal message now so that when Farhelm already confirmed the tab's shell exited, Delete reports
incomplete cleanup after losing contact rather than saying the shell might still be running.

#### Why

An untrue error message erodes trust, and the Dec 24 precedent is to correct untrue messages—even on rare error
paths—when the fix is simple. Although an exited shell followed by failed cleanup and a frozen helper is rare, the fix
is trivial: `SessionHosts::untold` already inspects `self.placeholder_tabs`, and each `HostTab` there already stores
`shell_reaped`. Branching on `shell_reaped` in `untold` takes only a few lines and a unit test, keeps the existing
wording when a missing socket genuinely hides an unknown shell, and needs no separate follow-up plan (C).

#### What the user would still run into

- Delete still refuses while cleanup is stuck and the helper is frozen (the refusal itself is unchanged for safety).
- If a live non-placeholder tab's shell exits, fails cleanup before the helper stops, and then freezes, Farhelm does not
  preserve a separate exited flag once its live connection drops, so Delete would still report uncertainty about the
  shell. Tracking that flag on live tabs too would avoid it, but the sequence is rare and minor.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I delete a session and read: "Farhelm cannot tell whether this session's agent is still running (it no longer takes
connections, but its process still runs), so nothing was deleted." It contradicts itself. Is my agent running or not? I
need to know before I choose to delete it anyway.

#### Decision

Fix it now. The message says that Farhelm's helper process for this agent is still running but isn't responding, so
Farhelm can't tell whether the agent itself is running.

#### Why

- The sentence sits right where I decide whether to end an agent that might be working, so a contradiction there matters
  even if it's rare.
- The fix is small. Agent messages already pass through their own wording step before reaching the user, so this reason
  can be reworded there without touching terminals.
- The terminal messages that share the phrase should be read at the same time. There "it" means the terminal, so the
  phrase may be fine.
- C would design separate explanations for each context, but that split mostly exists already.
- This belongs in the same small change as Q1 and Q3.

#### What the user would still run into

Farhelm still can't say whether the agent is running. This is necessary, because only the helper knows and it isn't
answering.

#### Doubts

"Helper" is a new word for users, so the sentence has to explain it. I didn't follow every path by which the shared
phrase reaches the screen.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I try to delete a failed chat. Farhelm says it doesn't know whether the agent is running, then says its process still
runs. I'd read that as evidence the agent is alive and might still be changing files. I need to know exactly what
Farhelm found before deciding whether to end it.

#### Decision

Name the helper explicitly. For example, “Farhelm's helper is still running but isn't accepting connections. Farhelm
can't tell whether the agent is still running. Nothing was deleted.” Check the equivalent terminal messages too.

#### Why

The distinction changes the meaning of the refusal. A helper can remain alive after the program it was running exits.
Finding it establishes neither that the agent is working nor that it has finished.

The shared connection error already represents the specific case where Farhelm found the helper process despite being
unable to connect. Give that reason an explicit subject and check the surrounding messages for ambiguity. The terminal
equivalent must likewise leave the shell's status open.

This is a small correction to a shared explanation. Separate presentation systems for every context would add little
here.

#### What the user would still run into

The actual agent or shell status can remain unknown. Finding the helper alone cannot establish it. The user may still
have to decide whether to authorize ending whatever remains, where Farhelm offers that choice.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I try to delete a session and Farhelm refuses, telling me it cannot tell whether this session's agent is still
running—and right inside parentheses in the same sentence, adds “its process still runs.” That reads as a direct
contradiction and leaves me unsure whether my agent is actually alive or stuck. I want Farhelm to say plainly that its
background helper process is still running while not accepting connections, so it cannot check the agent inside it.

#### Decision

Reword the shared refusal reason now to name the helper process instead of “its process”, and check both agent and
terminal callers so every surrounding message reads cleanly without contradiction.

#### Why

Telling a user “cannot tell whether this session's agent is still running” and “its process still runs” in one sentence
is self-contradictory and easy to fix. The clash comes from `Unavailable::NotAccepting` in `hosts/client.rs` saying “it
no longer takes connections, but its process still runs”, combined with `look_up_agent_record` wrapping it as “the
recorded agent process cannot be read” inside `unreadable_agent_host`. Naming the helper in `Unavailable::NotAccepting`
and checking both agent (`look_up_agent_record`) and terminal callers (`ConnectError::Display`, `session_hosts.rs`,
`host_launch.rs`, `hosts/stop.rs`) resolves the contradiction in a few lines. Other contexts (`tab_problem`, chat cards,
Restart history reads) already supply their own wording, so planning a separate context-splitting follow-up (C) adds
overhead for little gain.

#### What the user would still run into

- Mentioning a “helper process” exposes one piece of Farhelm's background plumbing. Dropping the liveness clause from
  user text would avoid naming a helper, though knowing a helper is still alive explains why Farhelm refused to treat
  the session as gone; typical users would not be bothered.
- Other terminal-host wording in recorded-terminal refusals stays under the separate tracked cleanup.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

A shell tab freezes while my agent is working. I close the tab, it goes away, and the agent carries on. Deleting a
finished session with a frozen tab also works once I've agreed to close its tabs. That's what I wanted.

#### Decision

Leave it as landed, apart from the message corrections in Q3 and Q4.

#### Why

The original complaint is solved, including after Farhelm's service restarts. The landing review found one bug, a Stop
refused over a tab nobody could see, and fixed it. Deleting despite damaged records, tab numbering and recovery advice
have their own plans. Nobody tried this on a Mac, but nothing specific points to a fault there, and the principles
advise against scheduling a manual check.

#### What the user would still run into

- Farhelm refuses when it can't verify which process belongs to the tab. This is necessary, because guessing could end
  someone else's program.
- Where systemd isn't containing the tab, a background job that fully detaches from its shell can survive the close.
  This is necessary, because nothing then ties the job to the tab.
- If the first cleanup of a running shell fails, I have to press Close again. This is small, because I'm told and the
  retry is simple. Removing it would mean retrying automatically while the shell may still be running.

#### Doubts

Process handling on Macs differs from Linux and wasn't exercised, so a Mac-only fault could have gone unnoticed.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

One terminal has frozen while my agent and another terminal are doing useful work. I want to close just the broken tab.
If I leave and come back, I'd expect to have the same option. Later, when I delete the whole session and agree to close
its tabs, I expect that agreement to count.

#### Decision

Leave the closing behavior as landed, with the wording corrections above. Keep the existing checks on which processes
Farhelm may end.

#### Why

Close now handles the ordinary failure without sacrificing the session, including when the host's Farhelm service has
restarted. Delete and Replace honor permission covering the visible tabs. A shell that disappeared from the list gets
separate protection.

The distinction between retrying cleanup after an exit and retrying a failed attempt to end a live shell is particularly
important. I might have resumed using that shell in the meantime.

The subsequent work on damaged records and stronger Delete warnings also provides a separate route for some stuck
sessions. I see no further problem here that warrants another plan.

#### What the user would still run into

- Farhelm can refuse when it can't safely identify the process. An unavailable Linux service can also prevent
  verification. Guessing would risk other work.
- A failed first cleanup of a live shell requires another Close. That protects someone who returned to it.
- Automatic cleanup retries don't survive a supervisor restart. Remembering them durably would help when cleanup fails
  and the service restarts before recovery. That combination makes the inconvenience small.
- A detached job that sheds every identifying sign can survive outside managed process groups. Farhelm cannot safely
  attribute it to the tab.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

When a shell tab freezes—either while I'm working or after the host's Farhelm service restarts—I can close just that
frozen tab and keep my session and agent running. When I delete or replace an ended session or failed chat and confirm
closing open tabs, verified frozen tabs end cleanly instead of blocking me. When Farhelm cannot verify which process
belongs to a tab, it refuses safely without touching anything.

#### Decision

Leave the frozen-tab closing and deletion work as landed, aside from the two refusal-wording fixes in Q3 and Q4.

#### Why

Closing verified frozen tabs and ending them on confirmed Delete or Replace (consistently across ended sessions and
failed chats) are in place with strong automated supervisor and end-to-end coverage, including the landing fix so Stop
no longer refuses over a hidden tab whose shell already exited. Force-deleting sessions with damaged records, stable tab
numbering, and broader tab recovery advice already have separate plans or queue items. None of the remaining
leftovers—detached unmarked jobs outside Linux scopes, in-memory retry state, or the lack of a manual Mac run—justifies
further work or a manual test pass.

#### What the user would still run into

- Outside Linux systemd scopes (such as on macOS), a background job that detaches from its shell, drops its identifying
  markers, and ignores hangup can outlive closing the tab. This is necessary: without OS containment, Farhelm cannot
  safely attribute an unmarked detached process to the tab.
- Unverifiable frozen tabs (unknown process, foreign tag, damaged record, or a broken systemd manager on Linux when the
  tab's identity couldn't be read) still refuse Close and normal Delete. Refusing unverified processes is necessary so
  Farhelm never stops the wrong program; force-delete for damaged records is separate.
- Automatic cleanup retries after a failed Close live only in memory and stop if the host's Farhelm service restarts.
  Persisting retry state would avoid this, but after a restart the tab reappears from its record and Close or Delete can
  now end it directly, so the impact is small.

#### Doubts

Mac process handling was exercised only through unscoped-platform tests on Linux rather than on a real Mac, though this
change adds no new Mac-specific process code.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed. No reason given.
