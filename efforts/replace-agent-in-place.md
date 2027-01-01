# Replace the agent, not the session

Status: open

Replace should work like Restart with a different agent: the session stays, its terminal tabs stay, and only the agent
in it is swapped. Today Replace creates a second session and deletes the first. The goal is one implementation that
stops the agent running in a session and starts another in its place, used by Restart, Restart with, Replace, Replace
with and bulk Replace, and by `farhelm agent replace`. What differs between them is decided before that code runs.

NOTE: This brief is not a spec and doesn't change a rule. The design below was settled by reading code. Nothing in it
has been built, and no test was run for it. Expect details to be wrong, and check them against main when planning.

NOTE: The design was settled on 2026-12-31. On 2027-01-01, after agents became able to replace sessions, this brief was
checked against main again. That work changed neither of the supervisor's two Restarts. "Agents replacing sessions"
describes what landed.

## Why

**Users lose things they didn't ask to lose.** Someone replacing a Codex agent with a Claude one in the same folder also
loses the shells they had open beside it, files they attached and the unsent text in the prompt box. In the maintainer's
words: "Replace should replace the agent, but that doesn't mean we should be killing all the other terminals. It's
supposed to be like restart, except the agent is replaced."

**It keeps producing bugs.** Because Replace destroys a session, everything attached to a session needs its own answer:
copy it, warn about it, or explain its loss. Each answer came as its own fix. A few from one week:

- asking before open tabs close ([#6253](https://github.com/scode/farhelm/pull/6253/changes),
  [#6254](https://github.com/scode/farhelm/pull/6254/changes)), then ignoring an answer given before the number of tabs
  changed ([#7213](https://github.com/scode/farhelm/pull/7213/changes));
- keeping the prompt box still while a Replace runs or waits for an answer
  ([#7253](https://github.com/scode/farhelm/pull/7253/changes),
  [#7258](https://github.com/scode/farhelm/pull/7258/changes));
- what to say when the new session exists and the old one wouldn't go, or was already gone
  ([#6216](https://github.com/scode/farhelm/pull/6216/changes),
  [#6713](https://github.com/scode/farhelm/pull/6713/changes)).

Keeping the session removes the reason for most of these, rather than handling each one better.

**How it got this way.** The September plan for Replace (`plans/replace-session.md`, added in
[#362](https://github.com/scode/farhelm/pull/362/changes) and since removed) records three decisions by the maintainer,
among them that the old session is deleted and that the new one has a new ID. It says the maintainer "was emphatic that
this is the entire point". Replace was then a small feature built out of two operations that already existed, Create and
Delete. Losing the terminal tabs appears only in the plan's own explanation. It isn't listed as a decision. On
2026-12-31 the maintainer chose to keep the session and its ID, which overrides the September decision.

The alternative was to keep creating a new session and move the tabs over to it. It was turned down because every other
thing attached to a session would still need moving, and because Replace would stay a second mechanism.

## What was decided

Settled with the maintainer on 2026-12-31, except where another date is given:

- **The session stays.** Its ID, open tabs, group, pin, mute, attachments, tunnels and unsent draft survive every kind
  of Replace. Host and folder don't change either, as today. The one exception is a chat that becomes a terminal agent,
  which has no prompt box. Its draft is dropped, and so are messages that were sent and never delivered, or possibly not
  delivered (2027-01-01). Keep both until the new agent is known to have started, because a failed start can bring the
  old chat back.
- **Stop first, then start.** If the new agent can't start, the old one is already stopped. When the start definitely
  failed, Farhelm puts the session's record back to what it was, so the old conversation can be restarted if it could be
  before. Today the old agent keeps running when the new one can't start. Running both at once was turned down: two
  agents could edit the same folder. Once Farhelm has confirmed that the new agent started, the swap counts as done,
  even if that agent then fails (on a bad login, say). A process that ran for a moment and was cleaned up doesn't count.
- **The old agent's visible history goes.** The chat transcript or terminal scrollback is cleared. A notification gives
  the old conversation's ID when Farhelm knows it.
- **Replace still asks first when the agent is idle,** unless session confirmations are skipped, because it ends the
  current conversation.
- **With session confirmations skipped, Replace asks only what Restart would** (2027-01-01). Today it still asks when
  tabs would close, a draft would be lost or the last status is unreliable (R-CR7XB, R-4B1FS). Restart asks about none
  of those. It goes ahead on the click, and gives consent to stop work only when the session shows the agent working.
  The supervisor checks again and refuses if it finds work nobody agreed to stop (R-ZHVGQ, R-2AHS7). The questions that
  are never skipped stay, such as the one about a Codex goal (R-HXPNJ).
- **One milestone is planned at a time,** and the effort is reassessed after each. See "Planning and order".

Two more came out of the design review. The maintainer saw the first in the design but was asked about neither:

- When a chat is replaced by another chat, messages sent to the old agent but never delivered, or possibly not
  delivered, stay recoverable. They are never sent to the new agent by themselves.
- Putting the record back is not promised when the supervisor dies in the middle of a swap, or when Farhelm can't tell
  whether the new agent started. The session then stays with the new agent. So the notification with the old
  conversation's ID is saved as soon as the new launch is recorded, before it starts. Terminal Restart already does this
  for a dropped Claude conversation (R-NEB0H).

## Direction

### What exists today

There are three implementations: Restart for an agent in a terminal, Restart for an agent shown as a chat, and Replace.

The two Restarts share their opening. `restart_session_named` in `crates/farhelm-supervisor/src/service/core.rs` takes
the locks and runs the first checks for both, then hands a chat to `restart_direct_session` in
`service/core/direct_agents.rs`. From there on each runs its own sequence, though both call several of the same helpers.
Terminal Restart continues in `relaunch`. Replace is `do_replace_session` in `crates/farhelm-helm/src/sessions.rs`,
which creates, copies some settings and deletes.

Restart does assume that it continues a conversation, but mostly in its first half, which decides whether and how to
resume. The second half of terminal Restart starts the new run or puts the old one back. It can already start without a
conversation, for a Claude session whose conversation was never saved (R-KFY26).

### The target

**Two ways in.** Restart and Replace each work out what to run, before anything stops. Whether the session's own
conversation can be resumed, and that Restart keeps the same agent type, are Restart's questions alone. Replace's step
checks the new settings the way Create does, by calling the same code and not a copy of it. Checks on **opening a
particular conversation** (one the user named, or a Codex goal that needs consent) belong to neither: both need them, so
they share them.

**One way through.** The shared part gets a prepared plan: what to launch, which conversation to open (resume, one the
user named, or none), whether this is the **same agent** continuing or a **new agent**, and what the user agreed to
stop. It also says which settings were given and which are inherited: Restart with and plain Restart can carry identical
settings, yet only the plain one keeps a model chosen during the chat. It is never told which button was pressed. The
plan can hold a choice that is only settled after the stop. Claude's fresh start when nothing was saved is one. In
order, the shared part:

1. takes the locks and checks that the session is still what the user saw;
2. deals with processes left over from earlier launches;
3. makes every remaining check that can be made while the old agent runs;
4. stops the old agent, re-checking the user's consent at that point, and collects its history if the same agent
   continues;
5. makes the checks that need the old agent stopped, which can still refuse, with the old agent already stopped;
6. records the new launch, starts it, publishes it, and then ends the old agent's host;
7. reports how it went, keeping these apart:
   - refused, with the old agent still running;
   - stopped, or perhaps not entirely, with nothing recorded;
   - the start definitely failed, so the previous record (title and the agent's start included) comes back;
   - the same, but the previous record couldn't be put back, and the session still has to be usable;
   - can't tell, so the launch stays marked as starting until that is settled;
   - running, but saving that failed: it is published as still starting, the old host is ended and the failure reported;
   - started, saved and published, which stands even if the cleanup or the reply then fails.

Terminal and chat agents stop differently and those differences stay, as two implementations of a stop step. A chat can
check and close its input in one move. A terminal can't.

**Why "same agent or new agent" is explicit.** An earlier draft had two parameters, the launch settings and the
conversation. That can't tell Restart with from Replace with when the user names a conversation in both, yet only
Restart with should keep the history. The distinction decides what is inherited:

| Action       | Settings | Conversation      | Agent |
| ------------ | -------- | ----------------- | ----- |
| Restart      | saved    | continue          | same  |
| Restart with | edited   | continue or named | same  |
| Replace      | saved    | fresh             | new   |
| Replace with | edited   | fresh or named    | new   |

A new agent's state is built from empty. Don't copy the old agent's state and clear fields: each field added later would
leak into the next agent until somebody noticed.

**When the agent began.** With the session's ID kept, something has to separate the old agent's launches from the new
one's, or recovery after a crash could bring back the old agent's conversation. Farhelm numbers a session's launches
already. It would also store the number of the launch at which the current agent began, in three places:

- the database, where existing sessions get one that covers all their earlier launches;
- each launch's record on disk, where a record in the old format counts as having that same number;
- session listings, so that the app can tell a replacement from a restart, even with the same type of agent, and drop
  the old agent's view while keeping the draft, the tabs and the selection.

Restart keeps the number. Replace sets it to the launch it opens, and undoing a definitely failed start puts the old one
back. Conversations and history are recovered only from launches whose own stored number **equals** the session's.
Comparing launch numbers isn't enough: a failed Replace keeps its launch number, so its leftovers would count as the old
agent's. All other launches are found only to clean them up.

### Details that are easy to get wrong

These came from reviews of the design and of this brief. Two were confirmed in the code on 2026-12-31: each Restart
treats the other kind's leftover launch record as damaged, and `superseded` (`core/host_handover.rs`) only considers
terminal launches. The rest are reviewers' findings to check while planning.

- **Switching between terminal and chat** is allowed by Replace with and never by Restart, so leftover processes and
  crash recovery have only ever met one kind per session. Both have to go by a launch's own record, not by what the
  session is now, in all four combinations.
- **Approvals can deadlock.** An agent waiting on an approval holds a lock that Replace needs. When the user starts the
  Replace, the helm denies the old agent's waiting approvals and refuses new ones until the supervisor answers, and only
  then does the supervisor take that lock. Denying the waiting ones alone leaves a gap, since a request already being
  worked on can still put up a card. Restart must do none of this, because an agent may restart itself while holding the
  lock. A Replace the user starts also ends the old agent's wait for a new environment, which holds the same lock. One
  that an agent asked for doesn't (`finish_replacement` in `crates/farhelm-helm/src/sessions.rs`). Holding the lock
  doesn't cover every card: one asking to open a link takes no lock (R-RNE2D) and outlives the command that asked
  (R-HFCDH). Today the old agent's waiting cards are refused in an agent's Replace too. Decide what happens to them when
  the session stays. (Before 5.)
- **Two agents can ask to replace each other.** An agent's Replace tries the other session's lock without waiting and
  refuses if it is held (R-3GFG3). Keep that, and don't deny the other's approvals first: that would refuse the one
  request that could still go ahead. Crossing requests must never hang. That one of them succeeds isn't promised.
- **A card can outlive the agent it described.** Another agent's request to delete this session may be waiting for an
  answer while the user replaces its agent. The ID still matches, so an Allow would now delete the new agent and every
  tab that was kept. Today the ID changes, which prevents this. Milestone 6 has to go through every request and card
  that targets a session and decide which still hold once its agent has changed.
- **The agent type of a session can change.** Code and rules rely on every launch of a session having the same type
  (R-VE4WN). The session list that agents read names the agent of a disputed session on that basis (R-Y95TV).
- **A restored older database** can meet a running agent that is newer than anything it knows. A later launch of the
  same agent is still adopted, as today. If that launch's agent began after the restored launch number, don't adopt it.
  The session shows as unknown, Restart is refused, and Replace and Delete still work. This changes R-6BT3F.
- **Terminal tabs share the session's credential** with the agent, so it can't just be rotated on Replace.
- **Retry keys last as long as the session** (R-J2SY6, R-76B1T). Today Replace frees the key that created the old
  session. Once the session is kept, that key stays reserved. The new agent also shares the old one's own keys, so
  reusing one with a matching request returns the old agent's child. Account for both when planning 5.
- **Bulk Replace's extra checks** stay. It refuses a session that turns out to be resumable, or whose conversation
  couldn't be checked.
- **A repeated request** can be refused when it names the launch number the user saw and that number has moved on.
  Comparing launch settings isn't enough, since two agents in a row can have the same ones. Without a number, a retry
  can replace the new agent, so never retry an unanswered Replace automatically.

### Rules that will change

A starting list, not a complete one. Each edit goes with the code that makes the old rule false, so most land in
milestone 6.

- What Replace does: R-FHFW5, R-5ET5A, R-FZD2N, R-2PHC8, R-A24HN.
- Restart as the only relaunch: R-8NVQA. R-2S4A6, which limits what Restart itself may change, stays true.
- A session's launches and its one agent type: R-E8RX5, R-VE4WN.
- What gets asked, and when: R-9H18Q, R-MSEN9, R-CR7XB, R-WP6AH, R-4B1FS, R-HEN3Y.
- The prompt box and other actions during a Replace: R-WCVME, R-DEXZZ, R-0HQSX.
- Opening the replacement afterwards: R-WPQ75, R-T99SW, R-H7K1G, R-V4P1S.
- Carrying the group, pin and mute over: R-GBQAC, R-5PSB5, R-0X06T, R-CPW3S, R-AVVY5.
- Recovery and notifications: R-6BT3F, R-NEB0H, R-CN3XF, R-0AM7N, R-W9SPS.
- Agents: R-A2HGK, R-2TJWS, R-YMJV2, R-YAQJ3, R-NSDWM, R-YJHT6, R-XSZ2K, R-91RPV, R-M2GWR, R-3SVK0, R-TFNEP, and the
  protocol in R-0RPAD, R-3GFG3 and R-66SF7.

## Milestones

Sizes are guesses from reading the code, and less reliable further down. The total is about 12 to 15 PRs.

| # | Milestone                     | Visible to users                    | Risk        | PRs    |
| - | ----------------------------- | ----------------------------------- | ----------- | ------ |
| 1 | Pin down today's Restart      | nothing                             | low         | 1      |
| 2 | Share Restart's second half   | nothing                             | medium-high | 1 or 2 |
| 3 | Share Restart's first half    | nothing                             | high        | 2      |
| 4 | Record when each agent began  | nothing                             | medium-high | 2 or 3 |
| 5 | Build the new Replace, unused | nothing                             | medium      | 2      |
| 6 | Switch over, delete the old   | everything under "What was decided" | medium-high | 4 or 5 |

"Nothing" means no intended change. Fixes for bugs found on the way are the exception. Each is decided on its own, and a
milestone that moves code doesn't quietly change what it does. A milestone that raises the protocol or a stored format's
version can still require updating hosts, or rule out going back to an older release. Its plan says so.

1. **Pin down today's Restart.** Compare the two Restarts step by step, including each point where they can fail, and
   match each step to the test that covers it. Record the comparison in a section of this brief, saying which
   differences are needed and which look accidental. Add tests for the gaps somebody could notice in the code that 2 and
   3 move. Record bugs, but don't fix them or write tests that lock them in. Many failure tests exist already, so start
   from those. Afterwards: do the differences still support merging, and should any be fixed first?
2. **Share Restart's second half,** from recording the new launch to publishing it and ending the old host, or undoing
   it. This is the main test of the whole idea. Afterwards: if the shared code is full of "if chat" and "if terminal",
   stop merging and rethink 3.
3. **Share Restart's first half:** the checks, settling what earlier launches left, and stopping the old agent and
   collecting its history, with "can this be resumed?" moved out into Restart's own step. Keep the checks that need the
   old agent stopped where they are, after the stop. Afterwards: has Restart held up in real use? Leave it a few days
   before starting 4.
4. **Record when each agent began,** with existing sessions and old records handled, and make cleanup and recovery work
   across terminal and chat. Restart uses this at once. No session can have had two agents yet, so those cases are
   tested with made-up records and only become possible in 6. Afterwards: does Restart still recover from a crash and a
   restored backup as before?
5. **Build the new Replace in the supervisor,** called only by tests: saved and edited settings, a named conversation,
   first message, title, bulk checks, the agent's form and all four terminal and chat combinations. When a chat replaces
   a chat, it must save the old agent's undelivered text before dropping anything. Afterwards: does every combination
   hold up with real agents, as far as can be checked before the switch?
6. **Switch over.** Move the app's Replace, Replace with and bulk Replace, and `farhelm agent replace`, to the new
   operation, and delete the old one. The checks on new settings that run in the helm today stay shared with Create.
   Undelivered text has to be reachable when a chat replaced a chat, also when nobody had the session open. This plan
   carries the release note for the whole effort. Afterwards: should the TODO about closing the main agent tab be taken
   up? It names Replace deleting the session as an obstacle.

### Why this order

**Restart is merged before Replace is added** because adding "new agent" to two separate Restarts would build it twice
and make the merge harder. It also means that Restart, which people use all the time, exercises the shared code before
Replace depends on it.

**It can stop early.** After 1, 2 or 3 the code is better off even if nothing else happens. Most of what 4 and 5 add is
only useful once 6 lands, so don't start 4 without expecting to finish.

**Nothing big sits unused.** Milestones 2 and 3 move code that runs every day and delete what they replace. What waits
unused is milestone 5's own step for Replace and the new agent's empty state. The checks on settings aren't a second
copy, because Create uses them too.

**Milestone 6 switches every caller at once.** Otherwise Replace would mean two things, keeping the session in one place
and deleting it in another. A rule against releasing from the middle isn't enough, since the PRs of a stack can land one
by one. Shape the stack so that every caller stays on the old operation until a single PR switches them all, with the
preparation before it and the deletions after. No release is cut between that PR and the last deletion.

## Planning and order

The maintainer asked for one plan at a time, to adjust to what each one turns up: "I want to schedule one plan at a time
and re-visit after each instead of planning a huge many-PR complicated plan." Plan one milestone, let it land, answer
its "Afterwards" question and update this brief before planning the next.

Plans for the separate milestones get no release note, since nobody sees them on their own. The effort gets one, in
milestone 6's plan. Each PR is reviewed by a fresh Opus agent at high effort, with a fresh GPT 6.3 Astra agent at high
effort as a second reviewer.

To keep the new Replace from drifting away from the old one while both exist:

- **Run 5 and 6 back to back.** They stay separate plans with a check between them. Don't start 5 until 6 can follow.
- **Pause other changes to Replace from the start of 5 until 6 lands.** A brief stops nobody, so before queueing 5,
  check the queue for plans that touch Replace, and ask the maintainer which to hold. An urgent fix in that window goes
  into both versions, with a test that the new one passes too.
- **Start 6 by listing what changed.** Go through everything that touched the old Replace or Create since 2026-12-31 and
  account for each change before deleting anything. That includes all of `agent-replace`.

Milestones 2 and 3 move code that other plans may be editing. Keep those PRs small and check conflicts by hand
(`.agents/careful-rebase.md`): a conflict resolved badly there loses a fix without a trace.

Don't avoid a protocol, database or launch-record version bump anywhere in this.

## Agents replacing sessions

Since 2027-01-01 an agent can replace a session other than its own with `farhelm agent replace` (plan `agent-replace`:
[#7558](https://github.com/scode/farhelm/pull/7558/changes),
[#7560](https://github.com/scode/farhelm/pull/7560/changes),
[#7563](https://github.com/scode/farhelm/pull/7563/changes)). It runs the same create-then-delete code as the app's
Replace, with stricter checks around it. Agents can also read each session's saved launch settings (plan
`agent-session-launch-settings`: [#7570](https://github.com/scode/farhelm/pull/7570/changes),
[#7571](https://github.com/scode/farhelm/pull/7571/changes)). Both are part of what this effort has to carry over.

Milestone 6 moves `farhelm agent replace` too. That affects:

- **Agents that learned the old instructions.** After a lost reply the manual tells an agent to look for a second
  session with the same title and folder before trying again, and that seeing the old session doesn't mean nothing
  started. Once the session is kept there is never a second one. An agent that still has the old text in a resumed
  conversation would then conclude that nothing happened and replace the new agent again, sending the first message
  twice. Changing the manual doesn't reach it. `farhelm agent replace` takes no retry key (the app's route accepts one,
  which the app never sends), so nothing else stops the repeat. The old text also says that after a Replace that
  started, the agent may delete the old ID if it's still listed. That ID will now be the new agent's, with the user's
  tabs. Decide before 6 how both are refused, or ask the maintainer for an exception (`SHARED/running-sessions.md`,
  R-ZZXEG). Test an agent that follows the old text. `farhelm agent sessions` shows no launch number or time today, so a
  row can look the same before and after. Decide in 4 whether it also shows the number at which the current agent began,
  or how else an agent can tell. The new wording has to say what to check instead, never suggest another Replace or a
  Delete after an unknown outcome, and stop an agent that is working through several sessions.
- **The ID it prints.** It prints only the new session's full ID on stdout (R-6CH56), and a line naming the old and the
  new ID on stderr (R-YAQJ3). Keep printing the resulting session's ID, which is then the one the agent passed in, and
  decide what the other line says.
- **Failures.** Three things leave two sessions today: the old one couldn't be removed, the new one's launch failed or
  couldn't be confirmed but its session was kept, or copying the group, pin or mute failed (R-YMJV2). They go away, with
  their wording and `AgentReplacementRetained`. Two outcomes take their place: the old agent was stopped and the new one
  didn't start, or Farhelm can't tell whether it started. The agent has to be told which, and only for the first whether
  `farhelm agent restart` can bring the old one back. The bell has to tell the user too, as it does now, because the
  agent may no longer be listening. Keep those entries apart from the app's own Replace problems, as today (R-W9SPS).
- **What counts as running.** It uses Delete's guard, so open tabs count. If the agent had ended and no tab was open, a
  tab that opens meanwhile refuses the Replace or leaves both sessions. Once tabs survive, only the agent should count,
  for `--stop-if-running` too. Keep the check that an ended agent hasn't been started again.
- **The check before creating.** `CreateSession.agent_replace` asks, before anything starts, whether the old session
  could be deleted, and `DeleteReplacedSession` checks again at the removal (R-0RPAD). The new operation checks before
  it stops anything, so neither should have a caller left. Confirm that and remove them. Keep what they check, where it
  still applies: a copied launch that changed since it was approved, a command of the target still in flight, a launch
  that was never confirmed, and a startup process still running. The check changes nothing on the old session. The new
  operation's checks before the stop may settle leftovers first, as Restart's do. That would be a change, so milestone
  5's plan has to name it.
- **The card, and the open session.** The card warns about unsent text in that window, which will mostly be kept. Under
  a host permission there is no card and the text can be lost, an accepted gap (R-9H18Q) that mostly closes. The card
  should still say what stops and that the conversation ends. An open session that an agent replaces counts as deleted
  elsewhere today, and the app moves to some other session (R-H7K1G). Its prompt box isn't locked, unlike in a Replace
  the user started (R-DEXZZ). Decide what somebody typing there sees.
- **The folder.** The new session gets the real path of the old one's folder, also when the old one was started through
  a symlink (R-FEC0R). When the session is kept, decide whether its listed folder changes. Keep the refusal when the
  folder now leads somewhere else.
- **The session list.** A session whose launch is in dispute keeps its agent's name without the settings (R-Y95TV), and
  one on an unreachable host keeps its last known settings. After a Replace either can describe the old agent.
- **What must stay:** one session per request, each with its own card unless a host permission waives it, the cards no
  permission waives and the refusals before any card; the launch exactly as approved, on the connection that was
  approved; the host's current trust setting for a copied launch, where the app's Replace keeps the saved one; no effect
  on the launcher's defaults; the folder checks; the rule that an agent never falls back to weaker permissions by
  itself; waits for environment launches; the rules for sessions inside an environment; and the refusal to replace the
  asking session. Keeping the session might make that last one possible. It isn't part of this effort unless the
  maintainer asks.

The app's own Replace still has the gap that the early check closed for agents: it can start the second session and only
then find that the first can't be removed. Milestone 6 removes the cause. It also has to tell the app when a Replace
succeeds after the app stopped waiting for the reply. Today the app learns that from the old session disappearing, which
will no longer happen, so the prompt box could stay locked. Restart has a signal for this (R-CN3XF).

## Earlier work that points the other way

The finished effort `efforts/failed-restart-cleanup.md` shared one decision between the two Restarts and stopped there.
It found that sharing more would hide a real difference: a late answer can end a terminal's cleanup before the process
sweep, while a chat can finish the sweep and still have to keep the new agent marked as launching. It also warned
against a general abstraction over how hosts live and die.

This effort goes further because Replace now needs the same sequence, a reason that effort didn't have. Its finding
still holds. The shared code has to show that difference as a distinct outcome, and the tests from that effort have to
keep passing unchanged. If milestone 2 can't manage that, the earlier conclusion was right, and this effort should stop
or change course.

## Open questions

- Does the shared second half stay readable with both kinds of agent in it? (Milestone 2.)
- What does Restart offer after a failed Replace of a session whose state was unknown? (4 or 5.)
- Restart refuses some sessions whose state is unknown, such as one whose agent's host can't be used (R-6EKEX). Today
  Replace asks and can then go ahead. With confirmations skipped it will no longer ask, so how does somebody replace
  such a session, short of deleting it? (6.)
- With session confirmations on, bulk Replace leaves out sessions whose agent may still be running (R-HEN3Y), because a
  failed removal would leave two sessions. It no longer could. Should it include them? (6.)
- Can the switch be made in fewer, larger steps, or does one of the callers need its own PR? (6.)

## How the design was reached

Three independent reviewers, Opus, Astra and Neon, all at high effort, read the code and argued over three drafts until
all three agreed on 2026-12-31. They were asked to attack the design, and the first draft didn't survive: it had the
two-parameter table described above, and no answer for approvals, for switching between terminal and chat or for
restored backups. Agreement among reviewers who read the code isn't evidence that it works. Milestones 1 and 2 are there
to find out.
