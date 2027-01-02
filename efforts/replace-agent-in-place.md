# Replace the agent, not the session

Status: open

Replace should work like Restart with a different agent: the session stays, its terminal tabs stay, and only the agent
in it is swapped. Today Replace creates a second session and deletes the first. The goal is one implementation that
stops the agent running in a session and starts another in its place, used by Restart, Restart with, Replace, Replace
with and bulk Replace, and by `farhelm agent replace`. What differs between them is decided before that code runs.

NOTE: This brief is not a spec and doesn't change a rule. The design below was settled by reading code, before any of it
was built. Milestones 1 to 5 have landed since, and the "After milestone" sections say where they differ from it. Expect
details to be wrong, and check them against main when planning.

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
  are never skipped stay, such as the one about a Codex goal (R-HXPNJ). The next point is an exception.
- **When Farhelm can't tell whether the old agent is still running, Replace asks first, also with confirmations
  skipped** (2027-01-01). This is a session that shows as unknown, such as one whose agent's host can't be used
  (R-6EKEX). On a yes, Replace makes sure the old agent is gone before it starts the new one. If it can't, it says so
  and starts nothing. Restart refuses such a session today. If it's easy, change Restart to ask in the same way, so that
  the two are consistent. Do both in milestone 6.
- **A chat's Restart keeps ending its old host the way it does now, and the rule changes to match** (2027-01-01). It
  reconnects to the old host also when it already knows the process, which R-5S878 doesn't allow. Change the rule before
  Replace relies on it in milestone 6.
- **After a failed start, a chat shows "stopped by user" as a terminal does** (2027-01-01). Low priority. Do it with the
  next point. It changes what users see, so don't slip it into a milestone that only moves code.
- **When a start fails after the old agent was stopped, the message says that it was stopped** (2027-01-01), if Farhelm
  already knows or a very small change makes it known. Don't build anything to find out. Restart's messages leave it out
  today. Do it in milestone 5 or 6.
- **Milestone 3 doesn't merge the first halves** (2027-01-01). It separates Restart's own questions from stopping the
  old agent, and shares only what fits. See "Milestones".
- **Replace refuses over a changed checkout when Restart would** (2027-01-01). This is about the session for which
  Farhelm made the checkout. If that folder is missing, is no longer that checkout or was never made ready, Restart
  refuses, and so will Replace. Today's Replace doesn't check this, because it starts a new session there. Do it in
  milestone 5.
- **Replace goes ahead when the old chat's history can't be read** (2027-01-01). Restart refuses then (R-BQ832), because
  it carries the history on. Replace clears it, so it doesn't need it. The old agent still has to be confirmed stopped.
  Do it in milestone 5.
- **When a terminal replaces a chat, the chat's draft and undelivered messages also go when nobody can tell whether the
  terminal started** (2027-01-01). The old chat can't come back then.
- **The marked bar's Restart/Replace includes sessions whose agent may still be running** (2027-01-01), and names them
  in the one question that it already asks. It leaves them out today (R-HEN3Y), because a failed removal could leave two
  sessions. That can't happen any more. Do it in milestone 6.
- **A chat that failed in a way Farhelm can't identify can be replaced, after asking** (2027-01-01). The app refuses
  that today (R-9BG71), which can leave Delete as the only way on. Do it in milestone 6.
- **Agents aren't stopped from deleting a session they just replaced the agent of** (2027-01-01). The manual in
  `v0.49.0-rc.8` tells them to delete the old ID if it's still listed, and after milestone 6 it always is. The manual is
  corrected instead, before milestone 6. Agents that still go by the old text are an accepted risk.
- **An approval card holds only for the agent it was made about** (2027-01-02). Say an agent asks to stop, restart,
  delete or replace another session, and the user replaces that session's agent while the card waits. Allow then does
  nothing to the new agent, and the asking agent is told to look at the session again. Today nothing happens either,
  because the session is gone. A Restart keeps the card valid, as confirmed before (R-1K60C). One exception: a Stop card
  that couldn't show what was running, because the host was too slow, goes ahead as today, also after a Replace. Do it
  in milestone 6.
- **Replace keeps what the user typed in a tab that is still opening** (2027-01-02), as Restart does, because the tab
  now survives. [#7632](https://github.com/scode/farhelm/pull/7632/changes) discards it on a Replace, which was right
  while Replace closed the tabs. Do it in milestone 6, whose plan already says so.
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

**Telling the agents apart.** With the session's ID kept, something has to separate the old agent's launches from the
new one's, or recovery after a crash could bring back the old agent's conversation. So each agent that replaces another
gets a random ID, and a session's first agent has none. The ID is kept in three places:

- the database, where existing sessions have none;
- each host's tag, where one in the old format counts as having none (until milestone 4 was planned, this was to be the
  launch's record on disk, see "After milestone 3");
- session listings, so that the app can tell a replacement from a restart, even with the same type of agent, and drop
  the old agent's view while keeping the draft, the tabs and the selection.

Restart keeps the ID. Replace makes a new one, and undoing a definitely failed start puts the old one back.
Conversations and history are recovered only from launches whose own stored ID **equals** the session's. Comparing
launch numbers isn't enough: two launches can have the same number after a restored backup, and a failed launch's
leftovers must never count as the old agent's. All other launches are found only to clean them up.

### Details that are easy to get wrong

These came from reviews of the design and of this brief, and are findings to check while planning. Two were confirmed in
the code on 2026-12-31. Each Restart treated the other kind's leftover launch record as damaged, which milestone 4 has
changed. `superseded` (`core/host_handover.rs`) only considers terminal launches, which is still so.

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
  (R-HFCDH). Today the old agent's waiting cards are refused in an agent's Replace too. Keep that when the session
  stays. How is milestone 6's to settle: the helm isn't told when the old agent is stopped, and refusing everything from
  the session once the Replace has succeeded would also refuse the new agent's requests.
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
  same agent is still adopted, as today. If that launch is another agent's, don't adopt it. The session shows as
  unknown, Restart is refused, and Replace and Delete still work. This changes R-6BT3F. It covers what Farhelm finds: if
  the launch files were restored too, a newer chat can go unnoticed, and so can a newer terminal agent in a session that
  is a chat in the backup. It lasts until the newer agent's host is gone. In a terminal that host stays after the agent
  has exited, so only Delete or Replace gets such a session going again.
- **Terminal tabs share the session's credential** with the agent, so it can't just be rotated on Replace.
- **Retry keys last as long as the session** (R-J2SY6, R-76B1T). Today Replace frees the key that created the old
  session. Once the session is kept, that key stays reserved. The new agent also shares the old one's own keys, so
  reusing one with a matching request returns the old agent's child. The helm forms the agent's keys from the session's
  ID, so 6 adds the agent's ID to them there. 5 changes neither.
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
| 2 | Share Restart's second half   | nothing                             | medium-high | 2      |
| 3 | Split Restart's first half    | nothing                             | medium-high | 1 or 2 |
| 4 | Tell a session's agents apart | nothing                             | medium-high | 2 or 3 |
| 5 | Build the new Replace, unused | nothing                             | medium-high | 3      |
| 6 | Switch over, delete the old   | everything under "What was decided" | medium-high | 4 or 5 |

"Nothing" means no intended change. Fixes for bugs found on the way are the exception. Each is decided on its own, and a
milestone that moves code doesn't quietly change what it does. A milestone that raises the protocol or a stored format's
version can still require updating hosts, or rule out going back to an older release. Its plan says so.

1. **Pin down today's Restart.** Compare the two Restarts step by step, including each point where they can fail, and
   match each step to the test that covers it. Record the comparison in a section of this brief, saying which
   differences are needed and which look accidental. Add tests for the gaps somebody could notice in the code that 2 and
   3 move. Record bugs, but don't fix them or write tests that lock them in. Many failure tests exist already, so start
   from those. Afterwards: do the differences still support merging, and should any be fixed first? "After milestone 1"
   has the answer.
2. **Share Restart's second half,** from recording the new launch to publishing it and ending the old host, or undoing
   it. This is the main test of the whole idea. Afterwards: if the shared code is full of "if chat" and "if terminal",
   stop merging and rethink 3.
3. **Split Restart's first half.** In each kind of Restart, separate "can this conversation be resumed?", which only
   Restart asks, from settling what earlier launches left, stopping the old agent and collecting its history, which
   Replace needs too. Each kind keeps its own sequence. Share code between them only where it fits without special
   cases. Shape the stop as a step of the old agent alone, because Replace with can go from a chat to a terminal or
   back. Keep the checks that need the old agent stopped where they are, after the stop, and keep settling before
   reading history and comparing conversations. Until 2027-01-01 this milestone was to merge the two first halves.
   "After milestone 2" says why they don't fit, and Replace only needs the separation. Afterwards: has Restart held up
   in real use? Leave it a few days before starting 4.
4. **Tell a session's agents apart,** with existing sessions and old records handled, and make cleanup and recovery work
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

### After milestone 1

The comparison under "Findings" supports going on, and nothing has to be fixed first as long as today's outcomes are
kept. That was the planner's reading on 2027-01-01. See also "Review of pin-down-restart".

- **Milestone 2 is two PRs,** first recording the launch and dealing with a failed start, then confirming, publishing
  and replying. Each kind of agent keeps its own way to start, clean up and end a host, and its own evidence of what is
  left. The shared code decides from that evidence whether an undo is safe.
- **How a chat's old host is ended stays as it is.** The findings show code and rule disagreeing there (R-5S878). The
  shared code calls each kind's own step and changes neither. The maintainer has since decided that the rule changes,
  not the code. See "What was decided".
- **Milestone 3 is less certain than it looks.** Its two PRs are a guess. A chat closes its input before the stop, and a
  terminal can still learn which conversation to resume while it stops. Estimate it again after milestone 2.

### After milestone 2

[#7575](https://github.com/scode/farhelm/pull/7575/changes) put both Restarts on one sequence, `run` in
`core/relaunch.rs`. These points come from reading it on 2027-01-01 with the next milestones in mind. Nothing was run.

- **It stays readable,** and it never asks which kind of agent it has. What is shared is the order of the steps and the
  one decision whether to undo. Most of the code still belongs to one kind or the other, so the gain is that decision,
  not less code.
- **Each kind supplies both ends of the swap.** The `Restart` trait has one implementation per kind, which brings back
  or ends the old agent and also starts and publishes the new one. That fits Restart, where both are the same kind. A
  Replace from a chat to a terminal needs the old end from one and the new end from the other. Split the trait before or
  in milestone 5, and count that in its size.
- **The first halves differ more than the second halves did.** A chat compares conversations after dealing with leftover
  hosts, because one of those can supply its own, and it checks the goal again after the stop. A terminal decides after
  the stop whether Claude starts fresh. Restart's questions are mixed in with the stopping in both.
- **Ending a chat's old host over a new connection looks safe.** The report on milestone 1 worried that another launch
  of the same session could answer at the old address. Every host draws a random name for its socket (`HostName`), so
  that practically can't happen.
- **Asking doesn't get every stuck session going.** Farhelm can end a host that stopped answering if it still knows the
  process. If it finds a chat's host that carries another session's tag, or one it can't read, even Delete refuses
  (R-NNGTQ). Replace and Restart will have to refuse there too.
- **Restart of a stuck chat can lose what is on screen.** The transcript is read from the old host, and today Restart
  refuses if it can't be (R-BQ832). The conversation itself can still be resumed. A question before such a Restart has
  to say so.

### After milestone 3

[#7581](https://github.com/scode/farhelm/pull/7581/changes) and
[#7583](https://github.com/scode/farhelm/pull/7583/changes) separated stopping the old agent from Restart's own
questions, in each kind. Planning milestone 4 on 2027-01-01 changed five things in the design above. They are the
planner's choices.

- **Agents are told apart by a random ID.** The design used the number of the launch at which each began. A review found
  that two agents can get the same one: an older database is restored together with its launch files while the newer
  agent's terminal host keeps running, and the next Replace uses that launch number again. Farhelm could then show the
  wrong agent's history and end the right one's host.
- **The launch's own copy of the ID goes in its host's tag, not in its record on disk.** Milestone 4 uses the ID only
  where a host answers (the last point below has a case that doesn't), both kinds of host carry a tag, and the tag's
  format already expects new versions. A terminal host that is found without its record is still told apart. The launch
  records keep their formats.
- **Listings get the ID in milestone 6,** when something reads it. `farhelm agent sessions` will show it too, which
  settles what "Agents replacing sessions" left for milestone 4. Without it an agent can't tell after a lost reply
  whether its Replace went through.
- **Milestone 5 makes the IDs,** and puts the old one back when a start definitely failed. Its first step is to decide
  what the session goes back to if it was unknown before. Presumably to unknown, where Restart is refused as it was.
- **Startup doesn't end a replaced terminal's host once the session has a chat.** It ends such hosts today only while
  the session still has a terminal agent. Extending that needs the maintainer's approval (R-7NVTN), and a failed end is
  rare. The session's next Restart or Delete ends it.

The reviews of that plan also found six things that milestone 5 has to get right, read in the code and not tried:

- **Put the old agent's ID back only together with the old run.** If the undo can't be saved, Restart today brings back
  the old terminal or chat in memory anyway, and after an unclear start a chat can still offer the old one's prompts.
  That is right for the same agent and wrong for a new one. After a failed undo or an unclear start the session stays
  with the new agent, and text the user must not lose is kept apart from that agent's history.
- **A late report must not reach the old agent.** An agent reports its conversation through a file, and with no terminal
  the report is matched by the socket in the launch record. A failed start can be undone even if its record couldn't be
  removed. The failed agent's report could then overwrite the old agent's conversation. Make sure that a record of an
  undone start can't vouch for a report.
- **An agent's Replace refuses a session whose launch was never confirmed** (R-0RPAD), which includes one that stands
  for a later agent. The app's goes ahead. Keep the two apart. A confirmed session can show as unknown too, when the
  connection to its host was lost, and there an agent's Replace works today.
- **The old agent must not get the new one's launch failure.** A failed start can leave a file that says why, and an
  undo keeps it. The next start of the supervisor matches it by session and launch number alone, so the old agent could
  show the new one's error. Remove it before the old run is put back.
- **A failed Replace's leftover terminal host can block recovery.** If it is still alive and the session's own newer
  launch left nothing to go by, startup takes no older host and leaves both alone. A start counts as definitely failed
  only once its host is gone, so this should be rare.
- **A failed Replace's leftover record can hide the earlier terminal.** This takes a terminal replaced by a terminal, a
  start that definitely failed, and a record that couldn't be removed. If the session also has no address, startup reads
  that record as the session's own. The host is gone, so nothing says whose it was, and the earlier terminal isn't
  found. The next Restart settles it.

### After milestone 4

[#7597](https://github.com/scode/farhelm/pull/7597/changes), [#7601](https://github.com/scode/farhelm/pull/7601/changes)
and [#7603](https://github.com/scode/farhelm/pull/7603/changes) landed on 2027-01-01. Restart still recovers from a
crash and from a restored backup as before: the existing tests for it pass on Linux. Everything about a second agent in
a session was tested with made-up rows, tags and records only. Nobody has run it on a Mac yet, where chats with Claude
(Farhelm) go through this code too. Reading the result brought up these points for what comes next:

- **Two agents can claim the same launch number.** After a restored backup that can be a terminal and a chat at once.
  Farhelm shows the session as unknown, and the terminal's exit says nothing about the chat. Milestone 5 has to stop
  both.
- **Another agent that has exited still blocks Restart,** as long as its terminal host is there. If that host goes away,
  a terminal's Restart can stay unavailable until the supervisor starts again. A chat's doesn't.
- **Restart's refusal says that Replace removes the session** and its history (`other_agent_restart_refusal`). That
  becomes wrong with milestone 6.
- **The list entry of a restarting terminal is held longer,** until its old host has ended, because it also keeps others
  from connecting to the old terminal. Milestone 5's split has to keep that when a chat follows a terminal.
- **Going back to an older supervisor** needs a copy of its state from before the update, because the database has a new
  version.

### While planning milestone 5

It was planned on 2027-01-01, before milestone 4 had landed, and checked against it afterwards. These are the planner's
choices.

- **It is three PRs, not two,** because Replace has to get along with sessions that Farhelm lost track of, which needs
  the part of Delete that ends such an agent's host.
- **Undoing a Replace moves the session one launch number further.** That answers three of the six points above at once:
  a late report, a failure file and a leftover record of the failed agent then belong to an older launch and can't count
  as the old agent's. Nothing has to be removed first. One rare case is accepted: if a later host was kept and the
  failed launch's record can't be removed either, the old terminal isn't shown again after the supervisor restarts. The
  session still works.
- **A session that was unknown goes back to unknown** after a failed start. It can be replaced again. The next start of
  the supervisor judges it by its record.
- **An agent's Replace settles leftovers only after its own refusals,** so a refusal there still changes nothing. Checks
  that come later can refuse after an unfinished launch's starting process was ended, as in Restart.
- **It no longer matters to an agent's Replace that a tab is still starting,** since the tab stays.
- **An agent can't replace a session where another agent's host answers** at the session's launch number or a later one.
  Only the app can. Where two terminals claim the same launch number, nobody can, since Farhelm knows only one of them
  for sure. Delete treats that case as before.
- **Undelivered messages are lost if a chat is replaced by a terminal and the start is unclear.** "What was decided"
  says to keep them until the new agent is known to have started, because a failed start can bring the old chat back.
  After an unclear start it can't come back, and a terminal has no place to show them. The maintainer had said of this
  switch that it's fine to throw such messages away.
- **From chat to chat they can be lost too,** if the supervisor stops after the launch was recorded and before a new
  host holds them, or later if none does. That goes for messages the old host had saved as well. The maintainer accepted
  this on 2027-01-01. Keeping them would take a new place in the database.
- **The notification is stored together with the new launch,** and not right after it, so that a crash can't lose the
  ID. It is also stored when the new agent was asked to open the same conversation.
- **A replaced Codex chat can't be opened again from Farhelm,** only its ID is known, because Farhelm opens a Codex
  conversation as a chat only while a session has it as its own (R-KA324). Today's Replace has the same effect.
- **A chat that failed in a way Farhelm can't identify is still refused from the app,** as today (R-9BG71). Milestone 6
  decides whether the question for a session that Farhelm can't judge covers it. An agent with `--stop-if-running` can
  still replace it, as today.
- **The rule on ending a chat's old host changes here** (R-5S878) and not in 6.

Milestone 6 gets this to do from it: refuse a request of the old agent that was queued behind the Replace (the
credential stays the same, so the check after the wait has to compare the agent ID), deny the old agent's approvals
before sending the request, refuse its waiting cards, tell viewers the right thing, turn the function's separate
outcomes into replies, and mark the old conversation's notification as the place to find its ID.

### After milestone 5

[#7610](https://github.com/scode/farhelm/pull/7610/changes),
[#7612](https://github.com/scode/farhelm/pull/7612/changes), [#7613](https://github.com/scode/farhelm/pull/7613/changes)
and [#7620](https://github.com/scode/farhelm/pull/7620/changes) landed on 2027-01-02. The supervisor can now replace an
agent in place, in all four combinations of terminal and chat. Only tests call it. They ran on Linux with stand-in
agents, not on a Mac or with real ones, so milestone 6 is the first time that anybody uses it. Reading the result for
milestone 6 brought up:

- **Consent to end an agent that Farhelm can't judge** isn't separate from consent to stop a working one. Milestone 6
  separates them in the request.
- **The report recommends refusing a failed chat that Farhelm can't identify,** as today. The maintainer had already
  decided the opposite ("What was decided"), and that stands. What bounds it is that the launch number and the agent ID
  still have to match.
- **A marked Replace can't end every agent that may still be running.** The host refuses a chat that it can't read,
  because a batch must never cost a conversation that could be resumed. Its own Replace can go ahead.
- **Restart asking about an unknown session isn't easy.** What milestone 5 built for that throws a chat's history away
  and works only for a Replace. Milestone 6 looks at it last and may leave it out.
- **Two more outcomes came up** than the design lists: the new agent runs but a later step failed, and nothing is known
  at all because the task itself died.

### While planning milestone 6

Planned on 2027-01-01, before milestone 5 was built, and checked against it on 2027-01-02. These are the planner's
choices:

- **Every request names the launch number and agent ID it was made for,** and the supervisor refuses if the session has
  moved on. The route's retry key goes away, since the app never sends one and the numbers refuse a repeat.
- **The app's own open questions follow the rule for cards.** One about an agent that was replaced meanwhile does
  nothing to the new one.
- **The open session stays open and keeps the focus,** also when an agent replaced its agent.
- **For `farhelm agent replace`, only the agent counts as running.** Open tabs don't need `--stop-if-running` any more.
- **An agent's keys for retries name the agent too,** except for a session's first agent, whose keys stay as they are.
- **Restart asks about an unknown session only if that is easy,** in a PR of its own at the end.
- **After a lost reply an agent always stops.** A changed agent ID doesn't prove that the new agent started.
- **Agreeing to stop a working agent doesn't cover one that Farhelm can't judge.** The request keeps the two apart.
- **The helm takes the launch number from the host,** not from its list, where it can be a guess.
- **Leftovers of other launches are ended without a question,** as Delete and Replace do today (R-9BG71, confirmed on
  2026-12-13). Milestone 5 wants consent there, and nothing on the row would let the user give it. The question for an
  agent that Farhelm can't judge is about the session's own agent.
- **If the host refuses only because that question wasn't asked,** the next Replace of the session asks it, whatever the
  row shows.
- **The launcher keeps learning from Replace with.** Its history takes each session once, so a kept session needs an
  entry for each agent. That and the blocked mark's agent are the two changes to what the helm stores.

The maintainer has answered the five questions that came up. The answers are under "What was decided".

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
  row can look the same before and after. Decide in 4 whether it also shows which agent is the current one, or how else
  an agent can tell. The new wording has to say what to check instead, never suggest another Replace or a Delete after
  an unknown outcome, and stop an agent that is working through several sessions.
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

## Findings: how the two Restarts compare

For `pin-down-restart`, the important distinction is between stopping the agent and ending its host. The host can still
have the only copy of the history long after the agent exits. A second distinction matters just as much. A Restart can
return an error after the new agent has taken over. Retrying then stops the agent that just started.

A host runs the agent. A runtime is the supervisor's connection to that host. A launch number (generation) tells
successive runs apart. A launch record helps find a host even if its address never reached the database. Fencing a
starter means making sure it can't still launch an agent. A sweep checks the process tree from a known starting process
(a pinned root) and any process group the service manager tracks (a scope). A placeholder stands in for an unavailable
terminal. A held row keeps the session listed while Restart has taken it off the session map.

The names below are search keys. Tests without a path are in the supervisor or in `crates/farhelm/tests/e2e/`. A test of
one part is identified as such. The numbers follow the plan, including where the order differs.

### What happens before a new launch is recorded

Both go through `handle_restart_session`. Admission can refuse a busy supervisor. Once admitted, a task owns the permit
and the mutation even if the connection goes away (R-S6GA7, R-CWTPV,
`a_restart_on_a_saturated_host_is_refused_and_typing_continues`, `restart_survives_connection_task_cancellation`). In
`restart_session_named`, in order:

1. Check the submitted launch and any named target and its arguments. Take directory admission, then the session's
   lifecycle lock. Refuse a sealed environment, an unresolved archive or checkout plan and an unusable original
   checkout. Only its creator needs the ready marker. Release directory admission. Keep the lifecycle lock through the
   reply, excluding ordinary Stop, Delete and another Restart. See
   `restart_with_refuses_create_check_failures_before_lookup`,
   `named_restart_with_refuses_malformed_argv_without_stopping_the_old_run`,
   `the_last_sessions_delete_seals_and_refuses_every_new_session_or_run` and
   `checkout_restart_requires_ready_only_for_origin`.
2. Require permission to record state. Drain conversation reports, sample pending read retries, look up the entry, check
   the source, approved launch and compatibility. Commit chat capture and accepted settings before reading the durable
   snapshot. Even Restart with must be able to undo to those settings. A settings write failure refuses here (R-K32D7,
   `restart_retries_a_switch_accepted_just_before_a_clear`). See also `restart_of_an_unknown_session_replies_not_found`
   and `a_restart_expecting_another_launch_is_refused_before_anything_stops`.
3. Recheck bulk eligibility, whether the launch can continue, conversation evidence, replacement compatibility, pending
   report and offer. A name bypasses the ordinary offer and pending read, never the launch or consent checks. The same
   launch that cannot continue can still be refused (R-RG0ME, R-A6JEC). See `bulk_restart_refuses_a_live_idle_agent`,
   `restart_with_refuses_a_harness_mismatch`, `a_waiting_report_does_not_stop_a_restart_that_names_its_conversation` and
   `a_restart_whose_agent_cannot_continue_fails_and_withdraws_restart`.

| Step                            | Terminal, continuing in `restart_session_named`                                                                                                                                                                                                                                                                                                                                                                                                                                               | Chat, in `restart_direct_session`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1. Before looking for leftovers | Fill the saved or edited resume command, or take the checked named arguments. Check the custom program and placeholders. Prepare Claude's possible fresh command now. Check the folder, any required report-only resume target and folder identity. Probe the live process and pin its tree or leftovers. Check consent, Grok version where applicable, then scope manager.                                                                                                                   | Check both launches are chat launches, read credentials and check support. Claude needs its original folder and cannot take a name here. Choose the name, saved ID or eligible runtime ID. Check liveness, consent, scope manager, folder and identity, start arguments and session token. Take a copy of the conversation and history for the decision.                                                                                                                                                                                       |
| Tests for 1                     | `a_start_command_that_fails_its_checks_resumes_unchecked`, `a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone`, `grok_generations_survive_adoption_without_permitting_old_launches`, `a_terminal_agents_restart_is_refused_before_the_stop_without_a_user_manager`                                                                                                                                                                                                 | `codex_direct_refuses_a_managed_endpoint_before_stopping`, `a_direct_restart_resumes_no_conversation_its_kind_refuses`, `a_repointed_folder_refuses_restart_and_keeps_chat_connected`, `a_direct_agents_restart_is_refused_before_the_stop_without_a_user_manager`                                                                                                                                                                                                                                                                             |
| 2. Older hosts and processes    | `settle_outstanding_launches` looks above the held host's launch number, or at all records without a host. Fence starters and keep roots through the sweep. Keep gone current records until it succeeds.                                                                                                                                                                                                                                                                                      | `settle_earlier_agent_hosts` checks every agent launch except the held host. Keep roots through the sweep. Reading history releases that connection, but keeps the child pinned (R-KQHJK, R-BQ832). Keep the other connections. If no runtime caught up and the address is absent or later work unreadable, `read_newest_settled_host` can recover the newest transcript. Check recovered work before comparing conversations. Try to reconnect on a failed close check. An ID mismatch alone refuses an unnamed Restart without reconnecting. |
| Tests for 2                     | `a_wedged_replaced_host_does_not_hold_up_a_restart`, `a_terminal_restart_names_the_damaged_record_and_both_delete_routes`                                                                                                                                                                                                                                                                                                                                                                     | `a_restart_with_no_runtime_settles_the_rows_own_launch_first`, `a_restart_refused_by_one_earlier_host_leaves_those_checked_before_it_running`, `a_recovered_working_chat_requires_consent_before_restart`                                                                                                                                                                                                                                                                                                                                      |
| 3. Last chance to refuse        | Recheck current work using the earlier liveness result. No corresponding close of the viewer yet. `a_restart_asks_again_for_consent_after_settling_earlier_starts`                                                                                                                                                                                                                                                                                                                            | Prepare Claude's adapter or claim the Codex thread and check ownership, capture and goal consent. Keep the claim across the stop. Under the attachment lock, `close_if` checks work and liveness with input excluded, including background work and a changed Claude root. Take the viewer there and tell it “session restarted” before stopping. `a_restart_refuses_a_prompt_sent_while_it_settles_and_keeps_the_viewer`, `restart_rechecks_background_work_at_close` (close predicate)                                                       |
| 4. Stop only the agent          | For a live agent `stop_live_agent` records intent, sweeps, then records completion. A failed completion write warns. Without a live agent sweep recorded scope and roots directly. `restart_of_a_host_agent_stops_its_tree_before_a_new_host_starts`, `a_restart_reaps_a_daemon_left_by_a_self_exited_agent`                                                                                                                                                                                  | Take history at close, pin current or leftover child, then `sweep_before_direct_restart` marks the run user-ended in memory and sweeps current and settled roots and scopes. End settled spare hosts after the sweep, keeping the host supplying history. `restart_reaps_the_unmarked_trees_of_the_current_and_earlier_runs`, `a_restart_whose_earlier_launch_host_does_not_confirm_its_end_names_no_delete`                                                                                                                                   |
| 5. After stopping               | For eligible Claude launches drain reports again, accept another representation of the same ID and check the transcript now. Only definite absence without a finished turn selects the prepared fresh command. Then `restart_seed` takes size and scrollback, excluding screen and modes. Prepare a named reporter if needed and move the lock into the relaunch task. `a_turn_finished_while_the_old_agent_stops_is_resumed`, `the_seed_can_hold_what_the_old_program_printed_as_it_stopped` | Select scope. If a live agent or recovered root could have changed the goal, repeat `verify_resume` on a claimed Codex thread. Failure leaves the old agent stopped. No fallback to starting fresh (R-KA324). `unknown_goal_consent_still_requires_a_verified_captured_thread` tests the check only.                                                                                                                                                                                                                                           |

The different searches are required (R-RZ3CE, R-R68CG, R-9QPBX). Neither sweeps tabs. A refusal can follow a starter
already fenced or a recovered host already reconnected. A recovered chat with no live input gets one reading (R-BB0YW,
R-SBZ3E). The order of folder and scope errors appears incidental. Moving the credentials read would have a visible
effect. A chat holds its checked snapshot through launch, so an unsupported managed Codex endpoint refuses before the
stop (R-ZVWEX). A terminal reads credentials at spawn and can fail then (R-MQEMM, R-FXQYA,
`claude_endpoint_survives_shell_startup_and_refreshes_on_restart`). Both use one snapshot per spawn (R-SQYV8). Both read
the separate GitHub token at spawn. An unusable token file can fail either Restart after the stop (R-865TB, R-N26NZ).

History has different cutoffs by design. A terminal waits up to five seconds for final output and can use the history
processed so far or start empty (R-E956A, R-817Q5,
`a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen`). A chat refuses unreadable history still held by
a host but can proceed without a gone host's transcript. It can still keep the prompt ledger, undelivered messages and
evidence of an interrupted load. A late ACP clear can leave the decision's transcript alongside prompts from close.
Never automatically resend those prompts (R-KZ016, R-BPTZ2, R-ACCKR,
`an_unreadable_old_host_refuses_the_restart_and_delete_ends_it`, `a_restart_keeps_a_prompt_a_clear_still_holds`,
`a_clear_racing_restart_changes_only_the_transcript_choice` for the choice alone).

**A chat also checks which conversation it was last in.** This belongs to row 1. An unnamed Restart refuses, with
nothing stopped, if the chat's current conversation is unconfirmed or isn't the one Restart would resume. If its host is
gone, the last ID that host reported is compared instead. If a `/clear` was lost with the host, no ID is compared and
Restart resumes the saved conversation if there still is one. If the current run never named a conversation, an ID
remembered from an earlier launch can still refuse, but only after step 2, because a host recovered there can supply its
own. Failed starts keep that remembered ID until a new run reports a conversation. A supervisor restart loses it, and
Restart then resumes the saved conversation. Naming a conversation skips these checks. A terminal has no runtime
conversation to compare and relies on the comparison in step 6. The difference is required (R-BPTZ2, R-BQ832,
`a_restarts_carried_transcript_matches_what_it_resumes` for the choice alone,
`a_restart_never_carries_one_conversation_into_another`, `a_clear_lost_with_its_host_resumes_the_saved_conversation`,
`a_gone_host_leaves_both_conversations_for_restart_with`, `failed_named_restarts_keep_the_last_observed_conversation`).

### Recording, starting and publishing

6. Both select scope again and call `begin_relaunch_named` in `store.rs`. Compare captured identity **and** ownership
   version, even for a named restart. Reserve one above both the row and the highest artifact seen. Save the old run for
   undo. Write Launching with an empty address, reset outcome and launch evidence and store any replacement settings in
   the same transaction (R-5P8S9, R-2VF7V, R-8G7M0). See `a_capture_landing_mid_restart_refuses_the_generation` (store
   only), `a_terminal_restart_steps_past_a_later_status_file` and `a_chat_restart_skips_every_kind_of_launch_artifact`.
   Plain Restart keeps the chat's saved model and effort, resetting the report position. Submitting even an identical
   launch clears them (R-ZRWZT, `a_restart_keeps_the_viewers_model_and_effort`). Keep the old ID and source until the
   next report, even for a name. Exceptions are a terminal fresh start and a named launch without reliable reporting.
   Clear the capture with its evidence then (R-K9YVJ, R-7ST9B, R-XV9Y4,
   `named_goose_restart_clears_live_capture_and_restores_it_on_definitive_failure`,
   `named_pi_restart_clears_capture_when_reporter_preparation_fails`,
   `a_named_restart_with_resumes_the_named_conversation`).
7. **What a refresh sees.** Terminal `prepare` takes the entry off the map and holds the last listed row for that launch
   or a current reading, updating title, warning and terminal loss. Keep tabs separately. Post the dropped Claude ID
   before starting the new agent (R-NEB0H). Chat keeps the entry. Once the runtime reports Closed, it reads Unknown
   unless the outcome already settled (R-N0Z5E). Both call `detach_for_restart` for the agent only. Chat already took
   the viewer when it closed input. Both use `take_restart_viewer` and `tell_restart_viewer` to stop forwarding before
   giving the reason. Lists needn't wait for the lifecycle lock. An upload can wait, and a report can arrive against the
   new generation before publication. See R-J75PP, R-RS0C3, R-1QVQG,
   `a_listing_during_a_restart_keeps_the_session_as_last_listed`,
   `an_upload_begun_during_a_restart_waits_for_it_and_commits`,
   `a_report_during_a_restart_with_is_judged_by_the_new_reporting_setting` and the viewer tests below.
8. **Start.** Always use a new host. Under the guard against host scans, write the tagged launch record before releasing
   the starter. Neither repeats checkout preparation or the initial prompt (R-VYRDE, R-8570K, R-TNJT3). Terminal `start`
   gets the session token and uses `spawn_agent_in_host` with the chosen command and seed. `spawn_direct_agent_in_host`
   uses the checked credentials, token and a new checkpoint with target, history, choices and instructions. Confirmation
   records the address and reads back the committed outcome. The chat protocol can still fail to resume after that. ACP
   can load the conversation instead. See `a_restart_before_claude_saved_anything_runs_the_start_command`,
   `restart_resumes_with_session_resume_keeping_the_carried_transcript` and
   `restart_falls_back_to_session_load_when_resume_is_not_advertised`.
9. **Publish.** Both build on `relaunched_entry_with`. Replace run state while sharing the session's activity,
   notifications and tabs. Under the sessions lock fence publication against shutdown and install the new entry.
   Terminal `publish_relaunched` removes the held row and tabs. Chat installs through `publishable_direct`. Signal the
   list change and release the scan guard before ending old hosts. See R-PHAQ3, R-Z1G1R,
   `restart_with_claude_yolo_updates_live_and_future_restarts`,
   `restarting_the_agent_leaves_a_tab_attached_running_and_unswept` and
   `a_shell_tab_runs_beside_a_direct_agent_and_survives_its_restart`.
10. **End the old host.** Terminal `end_old` uses the old runtime unless it is a placeholder. Chat
    `end_agent_host_adopted` reconnects and checks the tag even when the runtime identified the host process. This
    disagrees with R-5S878, which allows reconnecting only when the platform named no peer or a separate host supplied
    history. Whether the rule or the ordinary chat path should change remains open. Fall back to verified process
    identity when possible. Remove records on confirmed end. Terminal also retires superseded profiles. See
    `a_restart_starts_a_new_host_that_keeps_the_history_on_a_blank_screen` and
    `a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart`.
11. **Reply.** Terminal samples tabs before spawn and starts its reply with the publication snapshot and Unknown status.
    Chat projects the live entry after cleanup, including any open shells. Both finish through `restart_reply`, adding
    checkout information and resampling availability. Neither initial status is a guarantee that the agent is ready
    (R-NMG3V, R-54KKX). See `terminal_availability_follows_the_published_host_across_restart` and the chat tab test
    above. The terminal settling flag applies to subsequent Running listings and is lost on reload. A chat derives it
    from protocol state and the saved plan and can recover it (`ending_restart_startup_alone_changes_the_listing` tests
    the projection).

### When something goes wrong

Unless noted, the failures below can happen in ordinary use, including bad storage or a host becoming unreachable. A
failed request before the stop keeps the current agent, viewer and tabs, subject to the earlier reconciliation and
settlement. After the stop, restoring the previous run means restoring its record and access to history. It never brings
the old agent process back.

| Boundary                                 | What remains and what the next attempt sees                                                                                                                                                                                                                                                                                                                                                                               | Evidence                                                                                                                                                                                                                                                                         | Cause                              | Listing                            |
| ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------- | ---------------------------------- |
| Old processes possibly still running     | No new launch. A failed terminal intent write prevents the stop. A failed sweep can leave StopRequested, roots or records to check again. A chat reopens the previous host after a failed pin or sweep. Its detached viewer must attach again. Neither can assume every process died.                                                                                                                                     | R-6EZDQ, R-KQHJK, `restart_refuses_while_the_prior_scope_is_unconfirmed`, `a_chat_restart_reopens_the_old_host_when_its_scope_wont_empty`                                                                                                                                        | Unconfirmed group or I/O           | Old run, possibly Unknown          |
| Old agent stopped, no claim              | Scope selection, changed conversation, goal recheck, history preparation during shutdown or a database error can still prevent a start. Old settings, generation and host history remain, with any later report. Chat reopens its old runtime if present, including after a spare host fails to end. Retry from the current offer. A supervisor crash here leaves the old row for ordinary adoption.                      | R-BPTZ2, `a_turn_finished_while_the_old_agent_stops_is_resumed`, `a_stop_during_a_restarts_seed_refuses_it_promptly`, `an_unsaved_undo_leaves_the_replacement_launchs_model_alone`                                                                                               | Changed state, storage or shutdown | Old run or its exit                |
| Start definitely failed                  | No new process left. Both call `abort_relaunch` to restore the prior outcome, address, scope, settings, saved choices and any cleared capture, keeping the higher generation. Try to remove the dropped notice on successful restoration. Keep the terminal or reopen the chat for history. The next Restart uses the previous launch. A retained later host requires Launching without an address so reload can find it. | R-C0AHZ, R-H47Y8, `a_refused_restart_with_keeps_the_previous_launch`, `a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit`, `undo_after_restore_keeps_the_surviving_later_terminal`, `a_chat_restart_after_undo_recovers_the_later_transcript_on_reload` | Launch refused or cleaned up       | Prior outcome, see user stop below |
| Undo write fails                         | Keep the replacement settings and Launching, with the stopped host still readable. A chat reports both failures, a terminal logs the undo failure. Retry uses the edit. Loss of a capture can leave no ordinary Restart. A missing row has nothing to restore.                                                                                                                                                            | R-DCCV6, `a_restart_with_whose_undo_fails_keeps_the_edit_for_retry`, `a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable`, `a_fresh_start_that_goes_wrong_still_names_the_conversation`                                                                              | Database failure                   | Edited settings, possibly Unknown  |
| Uncertain start or cleanup               | The new agent might run. Keep its settings, Launching and surviving records for settlement. A terminal drops its runtime. Retrying here starts empty even with the old host alive. A chat can follow a surviving replacement. If it catches up and is then lost, retry here gets no transcript. Without that evidence an older transcript can still be recovered.                                                         | Accepted R-NKQG2, R-KZ016, `a_restart_fences_an_earlier_restarts_held_start_first`, `a_conversation_survives_restarts_that_fail`, `only_an_unconfirmed_launch_nothing_followed_reads_an_older_host`                                                                              | Host loss or failed sweep          | Unknown or surviving chat          |
| Running but confirmation write fails     | Publish the new host with Launching, report the error and still end the old host. The listing can say Unknown until observation. Reload can find the new host by record.                                                                                                                                                                                                                                                  | `a_failed_confirmation_write_still_ends_the_old_host`, `a_direct_restart_whose_confirmation_fails_reports_it_and_keeps_the_new_run`                                                                                                                                              | Database failure                   | New run, initially uncertain       |
| Cleanup or reply fails after publication | An old host that won't end can delay success and leave a record for Delete or recovery. Chat also retries cleanup on Restart. A checkout read failure instead returns an error explaining success. The new host and launch remain published in either case.                                                                                                                                                               | R-B1H60, `a_chat_restart_leaves_an_unconfirmed_old_host_for_the_next_restart`, `a_restart_with_keeps_the_published_terminal_when_the_reply_fails`, `a_direct_restarts_reply_follows_its_agent_host_and_a_failed_checkout_read_says_it_succeeded` (reply helper)                  | Host or checkout failure           | Published run                      |

**A refusal can change the next offer.** For a terminal that checks an exact target, a missing conversation file
withdraws Resume and posts a notice. A different ID withdraws it silently. A read error keeps the offer. Claude has the
separate check above. A refused metadata read for the chat's own Codex thread warns but keeps the capture, since it
doesn't prove the thread is gone (R-816JY, R-H13YT, `pi_and_omp_notify_only_when_withdrawing_a_missing_file`,
`a_refused_thread_read_stays_visible_while_restart_is_offered` for the verifier and goal inspection respectively). A
newer report can defeat a stale withdrawal. A goal lookup failure alone doesn't trigger the warning. A named chat
restart can carry history from a different conversation
(`an_old_host_in_another_conversation_refuses_only_an_unnamed_restart`).

**How certain is a failed start?** A terminal goes straight to undo on a token read or launch spec write failure. Chat
already has its token. Chat still requires the new scope's sweep to succeed. Even without a host, failure there can
leave Launching with no runtime. When a host might have started and appears gone, both check again after fencing the
starter. Terminal cleanup can stop before the sweep on a late answer without a pinned child. Chat can finish sweeping
and still leave Launching if the host may remain. Remove unconsumed launch files when safe. Neither a missing socket nor
a successful sweep alone establishes both facts. Keep these outcomes separate (R-ZWW0Y, R-BQ832,
`failed_terminal_restart_checks_again_after_the_starter_ends`,
`failed_direct_restart_checks_again_after_the_starter_ends` both for the cleanup helpers,
`a_failed_restart_sweeps_the_agent_of_a_new_host_it_cannot_end`). An unmarked survivor without a scope or usable pin
after multiple failures is an accepted risk (R-XJFA6). After confirmed cleanup, terminal `unwind_failed_host_relaunch`
tries to remove the failed profile and record. A record removal error needn't prevent undo. Chat deliberately leaves the
record and any sentinel for the next Restart or Delete (R-BQ832,
`a_failed_restart_whose_sweep_fails_keeps_the_replacement_and_says_why` for the sweep).

**A supervisor restart can change what the user gets back.** After an unsaved chat undo, the old runtime works only
until reload. There's no saved address to open or stop. The chat then reads Unknown or shows its earlier exit, and
Restart can find the old host by record (R-BQ832, `a_restart_whose_undo_cannot_be_saved_leaves_the_session_usable`). The
chat cannot let the old host's model or inability to resume override the new launch
(`an_unsaved_undo_leaves_the_replacement_launchs_model_alone`,
`an_unsaved_undo_does_not_hold_the_old_agents_limits_against_the_new_launch`). A terminal can get its earlier host back
on reload. This difference is accepted (R-DCCV6, R-HQJ57). After an uncertain start, evidence that a newer chat caught
up and then lost its host also dies with the supervisor. Restart can show the earlier conversation again, missing the
newer additions (R-KZ016, R-BQ832). `only_an_unconfirmed_launch_nothing_followed_reads_an_older_host` covers the cutoff
before reload. No test here requires the loss after reload. It's an accepted gap, and recovering more history would be
an improvement.

**Row gone meanwhile.** This takes fault injection or an outside writer. Ordinary Delete waits. At confirmation a
terminal sweeps the new tree and tries to end both hosts. Chat closes the new runtime and tries to end only its host,
without that sweep. It can silently fail to end that host and leave the previous entry in memory. No row to list on
reload. On a failed start a terminal suppresses republication on proven deletion. An unreadable row proves no deletion.
A chat can still republish an ambiguous failure. A recorded scope can give startup a cleanup obligation if the sweep
failed and deletion is known. An unresolved terminal starter can require that retry even after a sweep. At confirmation,
failure to end a terminal host after a successful sweep adds no retry. A chat starter or host can survive reload after a
successful sweep. Startup retires an obligation when its scope is settled and its recorded host is gone or ended
(R-3QJK3). See accepted R-9A5TQ, R-TTSY5, `a_restart_that_loses_to_delete_ends_both_hosts`,
`a_failed_replacement_keeps_scope_cleanup_when_its_row_is_deleted` and
`a_deleted_sessions_failed_direct_restart_scope_is_retried_at_startup` for the retry.

**Supervisor stop and crash.** An orderly stop fences new launches and late publication, including tabs. A terminal can
publish a placeholder. A chat closes the runtime or skips reopening. Hosts remain for adoption (R-YDY4Q, R-4TAK1,
`a_failed_host_restart_after_a_stop_began_restores_a_placeholder`, `a_stop_during_a_restart_closes_its_host_tab`,
`a_runtime_published_after_the_stop_began_is_closed_for_the_stop` for the chat helper). A disconnected client loses its
reply, not the work (`a_client_that_disconnects_still_gets_the_dropped_conversations_notice`).

After a crash between recording and publication, look for the new host by record. With neither address nor current
record a terminal can adopt the newest usable earlier host, passing known dead ones. A dead **current** record can
instead cost the history (accepted R-SBF9G). Chat doesn't make that earlier-host choice at startup. Its next Restart can
read the transcript. If the new address was confirmed before the crash, including after publication but before cleanup,
reload follows it. Terminal startup retires superseded hosts. A chat can leave them for Restart or Delete. A restored
backup needs the later-record search first. Don't skip an unreadable host to reach an older one (R-HQJ57, R-6EKEX,
`a_crash_right_after_the_generation_claim_keeps_the_old_terminal`,
`a_restart_interrupted_after_its_new_host_started_converges_at_the_next_start`,
`a_restart_interrupted_before_the_old_host_ended_converges_at_the_next_start`,
`a_reload_adopts_an_unconfirmed_launch_without_repeating_its_prompt` for the lookup on Create,
`a_reload_finds_a_direct_agent_restarted_after_the_backup` for a restored backup). Neither chat test interrupts a
Restart with both hosts present. Finding the new host while the old one still answers depends on the same lookup, but a
mistake choosing between them could escape those tests.

**Separate writes.** A crash or failed notice write after the capture clears can leave only the log naming the dropped
Claude ID. Failed withdrawal can leave the warning after undo. Tests check successful posting and removal
(`a_client_that_disconnects_still_gets_the_dropped_conversations_notice`,
`a_fresh_start_that_fails_before_spawning_keeps_the_old_capture`). Injecting another storage failure here would test
best-effort reporting, with a missing or stale warning as the accepted risk (R-NEB0H, R-DCCV6). Undo doesn't restore the
Muse pin (R-7YANS). Power loss can cost the latest conversation (R-GC9N8). A runtime stopped during encoding can lose
its emulator for good (R-V496Y, `a_seed_whose_runtime_is_stopped_mid_encode_answers_and_ends`).

### Differences to revisit and limits of the evidence

| Difference                                  | What to preserve                                                                                                                                                                                                                                                                           |
| ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Commands, credentials, fresh start and goal | Required where the agent depends on them. Terminal Claude needs the last chance to find a save (R-KFY26). A Codex chat needs the last goal check (R-KA324). The exact order of independent preparation errors appears accidental.                                                          |
| Input and viewer                            | Required. Chat must take the attachment at close to win the race with stream shutdown (R-J75PP). Terminal can detach after recording. Both leave tabs alone.                                                                                                                               |
| List and reply                              | The visible availability and settling rules are required (R-NMG3V, R-54KKX). Whether the terminal needs a cached row and earlier tab sample while chat reads live state remains open.                                                                                                      |
| Old host cleanup                            | Required. A terminal with a held host can skip an older record, a chat checks it again (R-R68CG, R-BQ832). A slow reply is accepted (R-B1H60).                                                                                                                                             |
| Failed start                                | Keep separate cleanup evidence (R-ZWW0Y, R-BQ832). Whether a chat should need a sweep even on a failed spec write is unresolved. A single failed write plus failed sweep can leave edited settings without a new process. No test combines those faults. It would pin an unsettled choice. |
| Errors during undo                          | Chat must mention failed undo (R-BQ832). Whether the terminal should too is unresolved.                                                                                                                                                                                                    |

- **What counts as a user stop looks accidental.** A live terminal agent's stop is durable. If a start fails and undo
  succeeds, the list can say “stopped by user”
  (`a_refused_replacement_keeps_the_previous_host_for_this_and_the_next_supervisor`). Chat marks the stop only in
  memory. Undo can restore Running until the host reports the exit, which then needn't have that annotation
  (`check_restart_without_a_root` checks the row and
  `a_definitive_failed_restart_removes_its_spec_and_records_the_previous_exit` checks the proposed exit). The
  distinction also matters after a crash before recording. Reload can lose the fact that Farhelm stopped the chat. Does
  the user-stop rule (R-ZKTPS) cover both? See `review_feedback_queue/failed-restart-hides-stopped-agent.md`. Don't lock
  in the difference with a test until that's settled.
- The terminal's handling of an undo that updates zero rows looks accidental. It copies the prior outcome into memory
  even when the launch stays edited. A missing row normally hides this, but a trigger ignoring the write with the row
  still there can make memory and disk disagree. Chat skips republication on a lost claim and can leave the closed
  runtime listed. The `AbortRestoresNothing` case of `a_fresh_start_that_goes_wrong_still_names_the_conversation` checks
  the cleared capture and the notice. Don't make the injected mismatch a requirement.
- Preserve the different history and cleanup outcomes above. A common transaction and a common decision about when to
  undo still look worthwhile. Keep the evidence for that decision with each host.
- The goal probe and thread claim have helper tests (`goal_inspection_runs_only_the_authorized_wrapper`,
  `unknown_goal_consent_still_requires_a_verified_captured_thread`). They wouldn't catch losing the second probe across
  a real stop. A convincing change of goal needs a controllable app server and a live thread. The equivalent Claude
  adapter and Clear race also lacks a full Restart test. Neither justifies a new fixture layer here. Keep both checks
  visible in review. The shared archive and recording checks don't branch on the kind of agent.
- The crash tests inject boundaries or supply saved state. They don't kill each supervisor between every pair of writes.
  In particular, a failed terminal stop completion followed by a failed claim can leave a stop intent, and a crash
  before the claim can leave the previous address. There is no separate restart transaction there to test. The chat
  reply helper doesn't establish the caller's behavior on a failed checkout read. The row deletion tests don't cover
  every combination of a lost row, a failed read and a surviving host. These would need additional faults and could pin
  the accepted gaps above.
- Before changing conversation selection, check the existing reports in `review_feedback_queue/`:
  `restart-other-conversation-keeps-old-transcript`, `trailing-failed-named-restart-let-plain` and
  `trailing-earlier-host-displace-newer-unsaved`. The user can see the old conversation or resume it after a failed
  switch. The last case takes overlapping recovery failures. Should those be fixed separately first? The launch shown in
  Restart with and the guidance after a failed start have their own reports (`restart-with-reverts-switched-model`,
  `failed-restart-advises-abandoning-conversation`).

## Review of pin-down-restart

[#7573](https://github.com/scode/farhelm/pull/7573/changes)

The two Restarts can share code as long as today's outcomes are kept. The comparison is under "Findings". Restart can
report an error although the new agent is running, so Replace can't go by the reply alone when it decides what to drop
from the old one.

Approved 2027-01-01. Both questions it raised are answered under "What was decided": how a chat's old host is ended, and
"stopped by user" after a failed start. The reports in `review_feedback_queue/` of an older conversation coming back
after a failed Restart with a named one stay there for triage. The effort goes on.

## Review of share-restart-second-half

[#7575](https://github.com/scode/farhelm/pull/7575/changes)

The shared half stays readable and never asks which kind of agent it has, so the effort goes on. "After milestone 2"
says what this means for the rest. The gain is one place that decides whether to undo, not less code. Nothing users see
is known to have changed. It was tested with stand-in agents on Linux only, so real use is still the test that counts.

Approved 2027-01-01. The bugs it kept on purpose stay in `review_feedback_queue/`. Milestone 3 is narrower than its
report recommends, as described under "Milestones".

## Review of split-restart-first-half

[#7581](https://github.com/scode/farhelm/pull/7581/changes), [#7583](https://github.com/scode/farhelm/pull/7583/changes)

Stopping the old agent no longer depends on what runs next, for a terminal or a chat, so Replace can use those steps.
Nothing users see is known to have changed. Two rare failures after the old agent has stopped have no test of a whole
Restart: an error while looking up its child processes, and a Codex goal that changes at that moment.

Approved 2027-01-01. Both questions it raised are answered under "What was decided": Replace refuses over a changed
checkout when Restart would, and goes ahead when the old chat's history can't be read. Milestone 4 was started without
waiting for a few days of use. The bugs in Restart that it lists stay separate work. The effort goes on.

## Review of tell-agents-apart

[#7597](https://github.com/scode/farhelm/pull/7597/changes),
[#7601](https://github.com/scode/farhelm/pull/7601/changes), [#7603](https://github.com/scode/farhelm/pull/7603/changes)

Recovery now goes by which agent a surviving host belongs to, so a later milestone can keep the session when its agent
changes. "After milestone 4" says what this means for the rest. Everything about two agents in one session was tested
with made-up data on Linux only. Nobody has run it on a Mac yet, where chats with Claude (Farhelm) use this code too.

Approved 2027-01-01. The bug it found in Restart, where a damaged launch record that names an open tab takes away that
tab's connection, is an immediate TODO of its own. Milestone 5 only keeps Replace from having it. The effort goes on.

## Review of replace-agent-in-supervisor

[#7610](https://github.com/scode/farhelm/pull/7610/changes),
[#7612](https://github.com/scode/farhelm/pull/7612/changes),
[#7613](https://github.com/scode/farhelm/pull/7613/changes), [#7620](https://github.com/scode/farhelm/pull/7620/changes)

The supervisor can replace a session's agent and keep the session, its tabs and its attachments. Nothing users see has
changed, because only tests call it. "After milestone 5" says what this means for milestone 6.

Approved 2027-01-02. Milestone 6 was already planned and picked up by then, so the review adds no work. The effort goes
on.

## Earlier work that points the other way

The finished effort `efforts/failed-restart-cleanup.md` shared one decision between the two Restarts and stopped there.
It found that sharing more would hide a real difference: a late answer can end a terminal's cleanup before the process
sweep, while a chat can finish the sweep and still have to keep the new agent marked as launching. It also warned
against a general abstraction over how hosts live and die.

This effort goes further because Replace now needs the same sequence, a reason that effort didn't have. Its finding
still holds. The shared code has to show that difference as a distinct outcome, and the tests from that effort have to
keep passing with the same setup and the same facts asserted, even if a helper or type they use changes shape. If
milestone 2 can't manage that, the earlier conclusion was right, and this effort should stop or change course.

## Open questions

- Is it easy to make Restart ask, instead of refuse, when it can't tell whether the agent is still running? (6.)
- Can the switch be made in fewer, larger steps, or does one of the callers need its own PR? (6.)

## How the design was reached

Three independent reviewers, Opus, Astra and Neon, all at high effort, read the code and argued over three drafts until
all three agreed on 2026-12-31. They were asked to attack the design, and the first draft didn't survive: it had the
two-parameter table described above, and no answer for approvals, for switching between terminal and chat or for
restored backups. Agreement among reviewers who read the code isn't evidence that it works. Milestones 1 and 2 are there
to find out.
