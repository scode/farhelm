# Replace the agent inside the supervisor

## Goal

Replace is going to keep the session and its terminal tabs and swap only the agent, the way Restart does. This plan
builds that operation in the supervisor, next to Restart and out of the same pieces: stop the agent that is there, start
a different one in its place, and put the old one back if the new one definitely didn't start. Only tests call it. It is
milestone 5 of `efforts/replace-agent-in-place.md`. Read the whole brief first, including "The target", "Details that
are easy to get wrong" and everything from "After milestone 3" to "While planning milestone 5".

Nothing users see changes. The app's Replace and `farhelm agent replace` still create a second session and delete the
first. Milestone 6 switches them over.

Accepted when:

- One supervisor function replaces a session's agent. It takes the saved launch settings or edited ones, a fresh
  conversation or a named one, an optional first message and an optional title.
- It works from terminal to terminal, chat to chat, terminal to chat and chat to terminal. The session keeps its ID,
  folder, tabs, attachments, credential and notifications in all four.
- Nothing of the old agent reaches the new one: no conversation, history, model choice or interrupted load. The only
  exception is the list of undelivered messages when a chat replaces a chat.
- When the new agent definitely didn't start, the session goes back to the old agent's record and can be restarted if it
  could be before. In every other failure the session stays with the new agent.
- It also works on a session that shows as unknown, if the caller says that the agent may be stopped whatever it is
  doing. It first makes sure that the old agent is gone. If it can't, it says so and starts nothing.
- The checks that bulk Replace and an agent's Replace have today exist as options of this function.
- Restart, Create, Delete and today's Replace behave as before.

## Decisions already made

Settled with the maintainer:

- Stop first, then start. Never run both agents at once. If the new one can't start, the old one stays stopped.
- The old agent's visible history goes. A notification gives its conversation's ID when Farhelm knows it.
- When a chat is replaced by a terminal agent, its undelivered messages are dropped ("it's fine to just throw those
  messages away"). The brief adds to keep them until the new agent is known to have started, because a failed start can
  bring the old chat back. When the start is unclear it can't come back, and they are lost (planner's reading, in the
  brief under "While planning milestone 5").
- Replace refuses over a checkout that Farhelm made for the session if Restart would: the folder is missing, is no
  longer that checkout, or was never made ready.
- Replace goes ahead when the old chat's history can't be read. Its agent still has to be confirmed stopped.
- When a start fails after the old agent was stopped, the message says that it was stopped.
- A chat's Restart ends its old host the way it does now, and the rule (R-5S878) changes to match.
- The effort is planned one milestone at a time. Don't prepare the wire messages, the helm or the app for milestone 6.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- No release note for this plan. The effort gets one when it is finished.

Planner's choices, which a reviewer may challenge:

- **An undo of a Replace takes one more launch number.** Today an undone Restart leaves the session at the failed
  launch's number. For the same agent that's harmless. For another agent it isn't: a late report, a failure file or a
  launch record of the failed agent would match the session and count as the old agent's. If the undo moves the session
  to the next number, none of them matches, and nothing has to be removed for the undo to be safe. Restart's undo stays
  as it is.
- **After a failed undo or an unclear start, the session stays with the new agent everywhere,** in memory too. Restart
  brings the old terminal or chat back in memory when the undo couldn't be saved. That is right for the same agent and
  wrong for another one.
- **The caller names the launch number and the agent ID the user saw,** and both have to be the session's current ones.
  Any start since then moves the number, including one that was undone, so this also refuses a repeated request. The ID
  is there because a restored database can use a number twice. Today's comparison of failed runs stays beside it.
- **A notification is always saved when the old conversation's ID is known,** also when the new agent was asked to open
  that conversation. Whether it could is only known later.
- **Consent has three levels:** only if the agent has ended, only if it isn't working (Restart's rule), and whatever it
  is doing. An unknown session needs the last.
- **After an undo, a session that was unknown before shows as unknown again.** Replace works on it again. The next start
  of the supervisor judges it by its record.
- **A request from an agent looks only at the agent's own starter,** not at a tab's. Today a tab that is still starting
  refuses it, because Replace would delete that tab.
- **No wire message and no handler yet.** They would be a second way to replace that nothing may use.

## Implementation outline

### The code today

All in `crates/farhelm-supervisor/src/`, mostly `service/core/`, as of `6d099812f`, with milestone 4 landed.

- `core.rs`, `restart_session_named`: the locks and first checks of both Restarts, then the terminal's. A terminal's old
  agent is handled by `TerminalAgentToStop` and `settle_and_stop_terminal_agent`.
- `direct_agents.rs`, `restart_direct_session`: the chat's, with `settle_chat_hosts`, `recover_chat`, `close_chat` and
  `stop_closed_chat`.
- `relaunch.rs`: `run` records the launch, starts it, decides whether to undo, publishes and ends the old host. The
  `Restart` trait supplies what differs. `TerminalRestart` is in `host_restart.rs` and `DirectRestart` in
  `direct_agents.rs`. Each covers both the old agent and the new one.
- `store.rs`: `begin_relaunch_named` records a launch and returns the old run as `PriorRun`. `abort_relaunch` puts it
  back.
- `core.rs`, `validate_create`, `check_named_create`, `launch_session` and `launch_reserved`: Create.
- Both Restarts already settle launch records of both kinds (`restart_records` and `settle_outstanding_launches` in
  `host_restart.rs`, `settle_earlier_agent_hosts` and `settle_chat_launch` in `direct_agents.rs`). Each checks a host's
  tag for the current agent's ID and refuses if another agent's host answers at the session's launch number or a later
  one (`other_agent_restart_refusal`).
- The agent's ID is in the row (`sessions.agent_instance`, R-6F34G), in `SessionEntry`, in `RelaunchClaim` and in the
  host's tag. So far it is always empty outside tests.
- `LaunchRecovery` in `core.rs` and the module docs of `host_handover.rs`: what a session looks like whose agent startup
  couldn't take over, or that turned out to be another agent's.
- `service/session_hosts.rs`: how Delete finds and ends every host of a session.
- `check_bulk_replace` in `core.rs`: today's check for bulk Replace.

### 1. Separate the old agent's part from the new one's

Split the `Restart` trait in two, so that a chat's old part can be combined with a terminal's new part and the reverse.

- **The old agent:** what to do when the launch couldn't be recorded; taking its entry out of view and holding its row
  and tabs; letting go of what it holds, on every way out; bringing it back after an undo; what to do when the session's
  row is gone; and ending its host at the end. Ending it includes removing the Codex profiles of earlier launches
  (`retire_superseded_profiles`, R-1C96D). Today only a terminal's `end_old` does that. A Replace needs it in every
  combination, also when the hosts were ended before the launch was recorded (section 7).
- **The new agent:** starting it, ending it when its row is gone, publishing it, publishing it as unconfirmed,
  publishing what is left after an unclear start, and the reply. A chat's `end_old` also logs and hints for the host it
  has just published. That belongs here.

`run` takes one of each and stays the only sequence. Restart passes two of the same kind and gets today's order and
results. The list shows the session throughout (R-1QVQG). `recover` mixes the two today: it stops or reads what is left
of the new agent, which is the new end's, and then restores the old one, which is the old end's. Neither end may have to
know the other's host type. Parts that are easy to put on the wrong side:

- The notice about a dropped Claude conversation is Restart's own. It belongs to what Restart gives `run`, not to an
  end.
- Cleanup that is still owed to the scope of an unclear start (`record_pending_scope_cleanup`, R-TTSY5) is the new
  end's.
- `tear_down_relaunch_deleted_meanwhile` takes the old and the new terminal together and has to be split.
- A terminal's held tabs are let go when the new entry is published, in the same hold of the `sessions` lock. Its held
  row stays until the old host has ended (`TerminalRestart::end_old`), because the row also protects the old terminal's
  socket from everybody who looks for hosts to check (R-S1W5K, R-K6QFQ). That has to hold for a terminal replaced by a
  chat too, on every way out.

**A row that is gone.** Each end cleans up as its own kind's Restart does (R-9A5TQ, R-SQ6T4). A terminal as the old
agent ends its host and lets go of the held row and tabs. A chat as the old agent leaves its host running, which has no
agent any more. Without this, a chat that replaces a terminal would leave a deleted session in the list. A chat's
Restart doesn't take the old entry off the map when the row is gone, and the list is read from the map. So for a Replace
the old end removes its own entry as well, unless a newer one is there by then. After an unclear start, check that the
row still exists before publishing. Only a terminal's Restart does that today.

An undo that changed nothing (`Undo(Ok(false))`) is not proof that the row is gone, because the update goes by the
launch number too. Look the row up, as a terminal's Restart does. If there is none, clean up as for a deleted session.
Otherwise a Replace goes on as after an undo that couldn't be saved. Nothing else can start a launch meanwhile, since
Replace holds the session's lifecycle lock. Restart keeps what it does now.

Don't add a flag that says "this is a Replace" to either kind's code. What a Replace does differently is given to `run`
as data: what to write in the claim, what an undo restores, and whether anything of the old agent may be shown after a
failed undo or an unclear start.

Tests can make a terminal's Restart fail at set points (`HostRestartStage`). A chat's has almost none. Move the stages
that both have in common into `run`. Don't add a second set.

### 2. Check the new settings with Create's code

`validate_create` checks the destination, the launch, the first message, the named conversation and the title in one
function. `validate_restart_with` has a second copy of some of the launch's checks. Extract what depends only on the
launch, the first message and the named conversation into one function, and have Create, Restart with and Replace call
it. Keep every refusal, its text and its order for the two that exist. If a difference between the two copies is
deliberate (Restart with needs a resume command, for example), or the order differs, leave that check with its caller.
Where Create checks something against the folder, such as how the program's path is resolved, Replace uses the session's
recorded folder.

**The folder that was approved.** When an agent asks for a Replace, the card shows the real path of the folder, also for
an older session that has none on record and was started through a symlink. Today's Replace then starts the agent at
that path and refuses if it leads elsewhere by now (R-FEC0R). `ensure_cwd_identity` checks nothing when no real path is
on record. So the request can carry the approved real path. Check it under the lock, against the recorded one where
there is one, and use it for the launch and everything filled in from the folder. What the session lists as its folder
stays.

An older session can have no real path on record. Claude (Farhelm) and Codex (Farhelm) then can't be restarted or
resumed (R-KA324), so a Replace that only used the path for its launch would start a chat that fails at its first
Restart. Find the real path as Create does, before anything is stopped, and save it with the new agent in the row and
the entry. The undo removes it again. A path that is on record is never changed.

Create also checks things outside that function, and there is no handler here to do it. The entry point applies them:

- a new title may not hold control characters (`ensure_title_printable`, R-EGXWB);
- the request stays within Create's 64 KiB (R-34SJ0, R-AR07K). Use `CreateFields::check`, which also counts the folder,
  a named conversation and its filled-in command. The folder is known only after the locks are taken, so check before
  anything is settled;
- what Create's handler checks before it calls `validate_create`: who wrote the first message, and which options may be
  combined. A bulk request or one from an agent can't name a conversation. Make a combination impossible in the
  request's type where that is easy.

Replace never takes an older session without launch settings of its own as its source of saved settings. Those go
through Restart's refusal today. Give a clear refusal that says to choose Replace with. A retired containerized session
can only be deleted, also when the new settings are good (R-6BR2C): apply `require_active_launch` to the **stored**
launch, under the lock, as Restart does.

### 3. Replace the agent

A new file, `service/core/replace.rs`, with one entry point. It needs a claim in a module manifest, because the
directory is `mixed`. `service/core/host_launch/CONTRACT.md` already claims `relaunch.rs` and fits. Give that manifest
what the file relies on as well: R-TNJT3, R-FEC0R, R-6BR2C and R-GF2WF in `implements_rules`,
`crates/farhelm-supervisor/src/service/core` in `depends`, a word about it in `summary`, and the module as a participant
in `crates/SHARED/agent-relay.md`. Write the module's docs as the place where somebody learns how Replace differs from
Restart.

The request holds the session; the launch number and the agent ID that the user saw; the saved settings or edited ones,
with the saved launch that the caller read; a named conversation, if any, with the answer about a Codex goal; the first
message and whether an agent wrote it; a new title or none; the extra instructions and hook choices that Create gets;
the consent; the failed run that the user's request was limited to, if any; the approved real path of the folder, if
any; and whether this is a bulk request or one from an agent.

The function runs its work in a task of its own, which holds the session's two locks and the admission slot until it is
done. The folder lock is one for the whole host. Release it after step 3, as `admit_restart` does, or every Create and
Delete on the host waits for this stop and start. So it finishes when its caller goes away (R-S6GA7). Milestone 6's
handler must not take a second slot. Say so in its docs.

In order:

1. Check the new settings (section 2). Nothing has been locked yet.
2. Take the locks in the order that the table in `core.rs` gives: the session's agent-request lock, admission, the
   folder and then the session's lifecycle lock. Restart doesn't take the first one, because an agent may restart itself
   while it holds it. A request from the app waits for it (R-4TE2D). One from an agent tries it and refuses (R-3GFG3).
   The helm has to deny the old agent's waiting approvals before it sends a request from the app, or this could wait for
   a card. That's milestone 6's job. Say so in the docs of the entry point.
3. Apply `admit_restart`'s checks on the checkout, the archive and the environment, and the one on retired sessions. Its
   refusals speak of a restart. Make the wording a parameter.
4. Drain conversation reports, as Restart does. Check that the launch number, the agent ID and the saved launch are
   still what the caller saw. Check the failed run, and the consent for the first time. For a bulk request run
   `check_bulk_replace`. For a request from an agent refuse a launch that was never confirmed and a starter of the agent
   that may still be running (R-0RPAD). Do all of this before anything is settled, so that such a refusal changes
   nothing.
5. Save a chat's conversation and model choice that haven't reached the database yet.
6. Make every check that is possible while the old agent runs: the folder and its identity, the service manager, the
   credentials and support for a chat, Claude's adapter, and the checks on a named conversation, including the claim on
   a Codex thread and its goal.
7. Settle what earlier launches left, of both kinds, with the code of the old agent's kind. This can end the starter of
   an unfinished launch before a later check refuses. Restart does that too.
8. For a bulk request run `check_bulk_replace` again. A first conversation report can arrive during the steps before,
   and that makes the session resumable without changing anything else. Today's removal repeats the check at this point
   for that reason (R-M429Y). Then check the consent and the failed run again and stop the old agent, with each kind's
   own code. For a chat this closes its input in the same step.
9. Drain conversation reports once more, for one that arrived before a terminal's agent stopped. Check a named Codex
   conversation's goal again. From here on a failure says that the old agent was stopped.
10. Record the launch with its notification, start the new agent, confirm it, publish it and end the old host, through
    `run`.

**None of Restart's own questions apply.** Whether the session's conversation can be resumed, whether its report is
still being read, whether the conversation on screen is the one that was saved, and whether the new settings are of the
same kind and type are not asked.

**An old chat's host is read where its Restart would read it** (`read_newest_settled_host`): when no runtime is
connected and the session's own newest host still answers. Two things need it. It says whether the agent is working,
without which the lower two levels of consent can't be decided, and it can hold the only copy of undelivered messages.
For such a chat, its history and what its agent is doing are the same saved data. If that can't be read, the lower two
levels refuse, and the highest goes the way of section 7 with what the supervisor has in memory. Reading takes the host
out of the list of settled ones and uses up its connection, and an error returns neither. That suits Restart, which
stops there. Here the host still has to be ended, so keep its socket, process, launch number and record on that path,
and check its tag again over a new connection after the sweep, as for a host that was read. Its record goes only once it
has ended.

**The failed run.** A chat that shows an error can still be running, and the number of the launch doesn't tell two
readings of it apart. The app's Replace names the failed run that was shown, and is refused if it is another one or
can't be identified (`FailedRun::check`, R-9BG71). Keep that: a request that names a failed run, or says that it
couldn't be identified, is checked at every level of consent. One that names none isn't. That is an agent's Replace with
`--stop-if-running`, which may stop such a chat today and still may. It is checked on its own, without Delete's guard,
which also counts tabs. A run that has ended since still matches. Milestone 6 decides whether the app's question for a
session that Farhelm can't judge also covers a failed run it can't identify.

**A conversation the user changed in the last seconds.** The chat takes input until step 8, so a `/clear` or another
model can come after step 5. Two things need a conversation, and not the same one. **The undo** restores what the
database holds when the launch is recorded, a withdrawn conversation included. What was only seen last isn't confirmed,
and restoring it could make Restart resume a conversation that Farhelm never accepted (R-K32D7, R-BPTZ2). If a model
change was confirmed in that time and the existing code can still save it before the claim, do. **The notification**
names the conversation that was seen last. Don't read from a host or the database inside the step that closes the input.

**A named Codex conversation.** In `resume_goal.rs`, `Resume::replacing` decides three things: which session isn't
another owner of the thread, which launch the goal answer has to name, and whether a thread that can't be read leaves a
notification, whose text speaks of trying Restart again. Only an inspection for a Restart makes an answer that names a
launch, and that inspection refuses another type of agent. So take the form that Create takes (`expected_launch: None`),
and separate the meanings. A Replace leaves no such notification and says it in its refusal. Step 4 has already compared
the launch. The tests must get the answer from `inspect_resume_goal` and not build it by hand, or milestone 6 will find
that nothing makes one.

**A working agent that is found only while settling** counts for the consent, as for a Restart. A terminal's code
doesn't check that: `settle_outstanding_launches` returns the program of a host that answers as one more process to
sweep, and `settle_and_stop_terminal_agent` asks only about the agent that the entry shows. So an entry that says ended
would let the lowest level stop an agent that is running in another launch of the session. Keep apart what is a host's
running agent and what is only a leftover process. At the lowest level a running agent refuses. At the middle one it
refuses too, unless Farhelm can tell that it isn't working. The same goes for each chat host that is pinned and not only
for the one that is read. Leave Restart as it is. If that refuses a chat's Replace, reconnect the host as a refused
Restart does (R-1PMHJ). Otherwise the working agent is left without a runtime.

**Another agent's launch,** at the session's launch number or a later one, makes Restart refuse if its host still
answers, also when that agent has exited (R-RZ3CE). The refusal sits inside the settling code of both kinds. Make it the
caller's choice there. Replace with the highest consent goes on and stops that agent (section 7). That is how such a
session gets going again (R-6BT3F). At the lower two levels Replace refuses too, in words of its own, since Restart's
text sends the user to Replace. **A request from an agent is refused over another agent's launch at every level,**
running or exited, also when only the settling finds it, and before anything is stopped. Today's check
(`still_alive_for_delete`) catches an unconfirmed launch, and a different agent where the session's main terminal isn't
held. Extend it to every host found at the session's number or a later one. Only the app may recover such a session.
Settling can be the first to find such an agent, in a session that looked ordinary until then. What the session says
about its agent no longer counts from that moment.

**What earlier launches left running outside their hosts.** A launch whose host is gone can still have a process in its
scope. A terminal's Restart sweeps the scopes of the chat launches it settled, but misses those of terminal launches
(`review_feedback_queue/trailing-restart-newer-scope-work.md`). A chat's sweeps both (`sweep_before_direct_restart`).
Replace gives the numbers of all launches it settled to the stop step, those with a dead host included, and removes
their records only after the sweep is confirmed. Leave Restart as it is.

**What it returns.** Keep the outcomes apart that the brief lists under "One way through": refused with nothing stopped;
stopped with nothing recorded; the old record restored; the record not restored; unclear; running but not saved; done,
even if the cleanup failed. `run` and its callers turn some of these into a message today. Milestone 6 has to tell them
apart without reading a text. A type is enough. No wire message.

### 4. What the claim writes, and what an undo restores

`begin_relaunch_named` gets told whether the same agent continues or a new one begins. For a new one it writes, in the
transaction that opens the launch:

- a new random agent ID, always, also when the first agent is replaced;
- the launch settings, and the title if one was given;
- everything else that Create writes for an agent, with the values Create would write: no captured conversation, source
  or ownership version, no model choice, no report pin, no skipped tracking, no address, this launch's hook choices and
  scope, and so on;
- the notification about the old conversation (section 6).

Go through the columns of the `sessions` table itself. `SESSION_COLUMNS` leaves some out (the model choice, the report
pin, the credential and the checkout's origin among them), and so does Create's insert. Each column is one of three: the
session's, the agent's, or valid for a single launch only. List them in the PR description. A test that reads the names
from the database (`PRAGMA table_info`) fails when one is added and not decided on. Don't force Create's insert and this
update into one statement. Share only values that are computed.

These belong to the session and stay: its ID, creation time and order, folder in both spellings (apart from a missing
real path, section 2), checkout, parent, credential, and the times of its last activity and work. The launch number goes
up as in a Restart (R-5P8S9). A new agent doesn't compare the offer that Restart compares (`OfferBasis`, R-8G7M0). It
compares the launch number instead.

`PriorRun` saves the agent's columns and the title. In one transaction, the undo restores them with the old agent's ID,
removes every notification of the failed launch, and sets the launch number to one more than the failed launch's.
Farhelm keeps ten notifications per session (R-2S0ZX), so storing the new one can push out the oldest, perhaps the only
place with an earlier conversation's ID. `PriorRun` saves the notifications too, and the undo puts back those that the
failed launch pushed out, as they were. Restart has that bug
(`review_feedback_queue/trailing-claude-restart-evicts-notification.md`) and keeps it here.

Columns that authorize a single launch are the exception to what is restored: the report pin, OMP's reporter asset and
its launch program. The undo **clears** them. Restoring them is wrong, as for a Restart (R-7YANS, R-SHFRY, R-CMP9H).
Leaving them alone, as Restart's undo does, is wrong here, because the failed agent may have written its own.

The undo returns the new launch number. The restored entry, the chat runtime it reopens and each comparison with the row
use it. `TerminalRestart::recover` and `DirectRestart::recover` take the claimed number today, and with that the old
chat's exit, conversation and model choices would never be saved. Cleaning up the failed launch, including what is still
owed to its scope, goes by the failed launch's number.

The row's address then names a host of an earlier launch, which the recovery code already expects (R-X4F82, R-KMFRF).
Check every reader of a row whose own number has neither a record nor a host: startup's search for a later and an
earlier launch, the report check, failure files and both Restarts. Where a Restart's undo leaves the session starting
with no address because it kept a later host, so does this one. One case stays worse than after a Restart. If the failed
launch's record can't be removed there, startup's search for an earlier launch (`newest_recorded_earlier`) ends at it,
and the old terminal isn't shown again. Nothing is attributed to the wrong agent, and the session can be restarted or
replaced, which also settles the record. That takes two rare failures at once, so don't change the search for it.

Renaming takes the session's lifecycle lock, so the title can't change between the claim and the undo.

### 5. The new agent's entry

Build the entry in memory from empty, the way Create does, and give it only the cells the session owns: its tabs,
notifications and the times of its activity. Nothing that was read from the old screen comes along. Don't build it with
`relaunched_entry_with`, which carries the old conversation, its prompts and the last ID seen. The new agent isn't a
restarted run either, so `restart_settling` stays false (R-54KKX). Share Create's construction if it can be shared
without a large change to Create.

- **A terminal** starts with the size the old terminal had, or the size a Restart uses without one, and with nothing
  from the old screen.
- **A chat after a chat** gets the old chat's undelivered list: messages that weren't delivered or possibly weren't,
  with their warnings. It doesn't get the transcript, conversation, interrupted load or the record of delivered prompts,
  and the record starts new. Nothing in the list is sent by itself. Keep the limits that Restart has on the list.
- **A chat after a terminal** has nothing to carry, and neither has a terminal after a chat.
- The first message goes in as Create sends it. It never mixes with the carried list, and its ID collides with none in
  it.

**Taking only the list.** The structures that exist carry more. The warnings in `Recovery` include ones about other
input, and `Recovery::prompts_only` keeps the old record and the interrupted load. So make one projection from a closed
run, or from the host that was read, to the list alone. First merge what the old host hadn't saved yet. Make the
warnings about single messages again from the list (`UndeliveredList::warnings`). Keep one more: when the list was full
and the oldest messages were dropped from it, `append` returns a warning that the list itself can't reproduce. Keep it
from the appends that this Replace does itself. One from earlier, mixed with other warnings or lost with its host, can't
be told apart any more, and nothing has to be stored for it. Give `carry_prompts` a new record. Use the same result for
the new host's first state and for the copy that stays in memory.

After a failed undo or an unclear start the session stays with the new agent. Then:

- If a chat replaced a chat, its undelivered list stays available in the supervisor's memory as the fallback that a
  Restart's prompts have today, without anything else from the old chat. If the new host turns out to hold it already,
  don't show it twice. If no new host survived, the next Restart or Replace takes it from there.
- From the moment the launch is recorded until a new host holds the list, it is only in memory. If the supervisor stops
  in that time, or later with no new host, the messages are lost, also those that the old host had saved, because
  nothing reads another agent's host after the claim. The maintainer accepted this (2027-01-01). Keeping them would take
  a new place in the database. Don't build one.
- If a terminal agent replaced a chat, the messages have no place to go and are lost, also when the start definitely
  failed but the undo couldn't be saved. The maintainer said about this switch that it's fine to throw them away. They
  are kept until it is clear that no undo brings the old chat back. Don't build a place for them.
- An old chat's host that is left running after an unclear start has no agent any more. The next Restart or Replace ends
  it if the session holds no terminal by then. Otherwise only Delete does (R-R68CG, R-SC37A).
- The old terminal's or chat's history is never shown in the new agent's session.

### 6. The notification

When the old agent had a conversation whose ID is known, Farhelm saves a notification with that ID **in the transaction
that records the launch** (`record_notification_within` in `store.rs`), so that a crash can't lose it. A successful undo
takes it back in its own transaction. Terminal Restart already does this, in separate steps, for a Claude conversation
it had to drop (`notify_conversation_dropped`, R-NEB0H). Reuse its storage, its copy button and its rule about when an
ID can be copied. Leave Restart's own way alone.

**No client may see a notification that is taken back later** (R-2Q321). Its number is used again, and the helm
remembers by number what was read. A terminal's Restart is safe because its entry is off the map before the notification
is stored. Here it is stored with the claim, while the old entry may still be on the map, and a chat's stays there.
Anything that reloads the session's notifications meanwhile would show it. So change the reload
(`reload_notification_cell`), for everyone: it takes the published entry first, then reads the database. If any
notification belongs to a launch later than that entry's, it leaves the list in memory as it is. Leaving out only that
one isn't enough, since the later launch may have pushed older ones out, which the undo has put back by now. The entry
has to be the one from before the read. With the one published when the read is done, a reload that read before an undo
and finished after it would let the failed launch's through, because the session's number is then past it. Don't discard
what was read only because another entry was published meanwhile: a rename does that too, and a new warning would stay
hidden. Then nothing has to be hidden for this, and a chat stays on the map as in its Restart. Reload once the outcome
is known, for every outcome.

It has a text of its own, names the old agent's type, says that the agent was replaced, and gives the ID. Save it also
when the new agent was asked to open that same conversation: at that moment nobody knows whether it can. It may say how
to open the conversation again only where that works. Restart with… never does, since it can't change the agent's type.
Replace with… does for agents that can open a conversation by name, but not for Codex as a chat, because Farhelm only
opens a Codex conversation that a session still has as its own (R-KA324). Otherwise it says only what the ID is. Don't
say that the conversation still exists, since Farhelm doesn't know.

Use the ID that the user can use, not the stored form. Some agents' stored value is a path and an ID together. If the
chat's last conversation was never saved, use the ID that Restart's refusal would name for it. Write no notification if
no ID is known.

The kind is stored in the database and never leaves the supervisor, so a new one is fine if it makes the code clearer.
Older builds load it as plain text and show the notification, so it needs no new database version (R-DEZFA).

### 7. Sessions that show as unknown

This is a session whose launch was never confirmed, whose host doesn't answer or can't be read, or where another agent
holds the session's launch or a later one (`LaunchRecovery::Unreadable` and `Mixed`, R-6EKEX). A later chat that hasn't
sent its first state (`AwaitingFirstState`) counts as well. If the launch folder can't be listed (`FolderUnreadable`),
settling refuses. That can pass without a new start of the supervisor, so the message says to try again. Restart refuses
most of these sessions. Replace goes ahead only with the highest consent. It may do what an unconditional Delete may do
to the agent's hosts (R-FYA95, R-JTD92), and no more.

**Which of the two ways applies** is decided from what Replace finds after it took the locks, not from what the caller
says. The ordinary way needs to be able to stop the agent and confirm it. If a connected chat's history can't be read
but its runtime can still say what the agent is doing, by the evidence Restart uses (`direct_evidence`), that is still
the ordinary way. An exit that was recorded or seen earlier doesn't count once the runtime has refused the host for
good, or while an open runtime hasn't read it (R-1PMHJ, R-N0Z5E). Such a session goes this way. If Farhelm can't tell
what the agent is doing, such as when a chat's host answers but its saved state can't be read, it is this one. The
ordinary way must never end a host that doesn't answer.

- **More than one agent may have to be stopped.** After a restored backup, a terminal and a chat can both claim the same
  launch number (`LaunchRecovery::Mixed`). The chat is found through its launch record. The terminal may have no record
  at all, only the socket that startup kept in the session's unavailable handle. Check and end both. The terminal's exit
  says nothing about the chat. The same goes for a single terminal of another agent without a record (R-PJ6RK). Delete
  already checks that socket by the host's tag (`settle_by_tag`, R-DMQQK), and so does this. **Two terminals with one
  launch number** are refused before anything is settled, at every level. Startup keeps no socket for them in two of the
  three places that find them. In the third, for the session's own launch number with no chat (`attribute_host_rows`),
  it keeps the first one's, and nothing says that there is a second. Ending the first would then start the new agent
  beside the other. So have startup note the conflict where Replace can read it without parsing a text. Delete stays as
  it is.
- Use Delete's code in `session_hosts.rs`, in a form that looks at agents only. It checks each launch record and the
  host's tag and can end a host that doesn't answer through the process it knows. Tabs are left out entirely: their
  records aren't settled, their sockets aren't connected to, and their processes are spared by the sweep, as in a
  Restart (R-9QPBX). The same goes for scopes: take those of the session's launches (`launch_unit_glob`), not those of
  its tabs.
- **Before connecting to any socket,** here and in step 7 of section 3, leave out every socket that something else
  holds: the session's own tabs, including those that are only placeholders, and every other session's terminal, tab or
  chat (`held_terminals`, `held_agent_sockets`). A damaged or wrong record can name any of them. A new connection takes
  a host away from whoever has it (R-K6QFQ), and a host that doesn't answer would be taken for the agent's and ended,
  since its role then comes from the record's file name. An agent's record that names a held socket refuses the Replace.
- **A wrong record can also name a socket that nothing holds,** such as that of a tab whose opening failed. If a host
  answers there, its tag refuses. If none answers, nothing tells it from the agent's. Delete trusts the record there
  (R-JTD92), and so does this. Don't compare the record with those of other sessions or tabs.
- A session can also show as unknown only because its tabs couldn't be listed, with an agent known to have ended. That
  doesn't justify ending a host that doesn't answer.
- What Delete refuses, Replace refuses: a host with another session's tag, a **chat's** host whose tag can't be read, a
  damaged record, a refused socket folder, and a silent host whose process isn't known (R-NNGTQ, R-EEMBV, R-9K9QQ). A
  **terminal's** host whose tag can't be read counts as one that doesn't answer, as for Delete: it is ended through its
  process if that is known. Replace doesn't offer Delete's forced kind. The message names the cause. It suggests Delete
  only where Delete could go further, and then says that Delete removes the session and its history in Farhelm
  (R-0PMVC).
- A host found with a tab's tag at an agent's address refuses too.
- All of these are found before anything is stopped, except that settling can end the starter of an unfinished launch
  (R-MARCS) and that a connected chat's tag is checked again only after its runtime closed (R-FYA95). If that last check
  fails, nothing is started, the message says what was stopped, and the session can be replaced again.
- Hosts that can't be read, and hosts of other agents, are ended once their agents are swept and before the new launch
  is recorded. A failure to end one refuses, and the message says what was stopped. There is then no history to bring
  back after a failed start, only the old record. An undo doesn't connect to a host that was ended, or to one that isn't
  the old agent's.
- A session whose old host answers and can be read goes the ordinary way, so that an undo can reopen it.

After an undo the session shows as unknown again if its agent was unknown before, also if only this Replace's settling
found the other agent and the session was listed as exited until then. If only its tabs couldn't be listed, leave that
to the tabs' own state, or the agent's exit stays hidden once they can be. Keeping the old recovery state isn't enough,
because often it came from the terminal's handle or the chat's runtime. So the restored entry gets
`LaunchRecovery::Unreadable`, and a terminal whose socket is known also gets a handle whose reason is never retried, as
`other_agent_placeholder` makes one. Without a known socket, such as where only a later chat was found, it gets no
handle: one that names no socket would make the next Replace and Delete refuse. The handle of a silent host is retried
after about a second, found gone and dropped. Otherwise the old outcome in the database would count again. A terminal's
Restart is then refused by that handle, if there is one. A chat's goes by the restored record, as it would after the
next start of the supervisor. Nothing is left running that it would have to stop, so don't add a check for it. The
report on milestone 4 recommends showing it as unknown, since the failed start told nothing new about whose conversation
the restored record describes. The next start of the supervisor finds no such host any more and judges the session by
its record.

### 8. Bulk requests and agents

`check_bulk_replace` refuses a session that can be resumed, whose conversation can't be checked or hasn't been saved, or
that has a Codex goal. With `None` as its guard it doesn't compare tabs, and today's second check uses it that way. Use
that form, and no new one, unless it turns out to depend on tabs after all. Today's two callers keep their behavior.

For a request from an agent, the lock is tried and not waited for, and the two refusals in step 4 apply, as does the one
over another agent's launch (section 3). A session that was confirmed and only shows as unknown because its host's
connection was lost isn't refused for that, as today. Two agents replacing each other at the same moment must never
hang. One or both may be refused.

### What stays as it is

- The wire protocol, the helm, the app, today's Replace with `CreateSession.agent_replace`, `bulk_replace` and
  `DeleteReplacedSession`, and every message they show.
- Restart's wording, including "stopped by user" after a failed chat start. Milestone 6 changes that together with the
  other visible changes. Messages of the new operation say from the start that the old agent was stopped.
- The credential. The tabs use the same one.
- The key under which the session was created stays reserved (R-J2SY6). Keys for an agent's own creations are formed in
  the helm. Milestone 6 deals with them.
- What a viewer is told when it is detached. The app's handling of it changes in milestone 6.
- A damaged launch record that names an open tab can take away that tab's connection in a Restart from terminal to
  terminal. Milestone 4 left that alone, and so does this. Replace must not have the bug (section 7).
- Known bugs in this area are in `review_feedback_queue/`. Search it for Restart before starting. Don't fix them here,
  don't lock them in with tests, and don't copy one into Replace where the old agent's state is involved.

Nothing is stored in a new format. An agent ID that isn't empty makes a host's tag version 3, which milestone 4 already
reads. Tests are still the only thing that creates one.

### Code that only tests call

The supervisor is built with warnings as errors, and an unused function is a warning. Mark the entry point and the types
of its request and result as expected to be unused outside tests, with a reason that names milestone 6. The types need
it too, because an enum variant that only a caller constructs is reported on its own. An `expect` has the advantage that
it fails once something calls the function. Don't put the module behind a test-only switch: it has to compile in the
real build.

### Tests

Call the supervisor function directly, with real hosts and the stand-in agents that the Restart tests use. Follow
`.agents/test-authoring.md`. Put cases that differ only in the kinds in a table. Use all four combinations where
publishing or recovery is tested, and a focused store or runtime test for the rest. Cover at least:

- each of the four combinations, with a live old agent and an ended one: the session ID, tabs and a tab's running
  program stay, the old agent and its processes are gone, its host, record and Codex profile are gone, the list shows
  the session throughout, and the new agent has a new agent ID and nothing from the old one;
- a replacement whose settings are the same as the old agent's, which still gets a fresh conversation;
- two replacements in a row, and a Restart after a replacement, which resumes the new agent's conversation;
- a supervisor restart after a replacement, for each combination: the new agent is adopted and the old one's leftovers
  aren't;
- every column of the real `sessions` table after a replacement equals what Create writes, apart from the session's own;
- a start that definitely fails, in each combination: the old record is back with its agent ID, title, conversation and
  model choice, the launch number is past the failed one, the notification is gone, ten older ones are all still there
  although the failed launch stored two, the old terminal or chat can be looked at, and Restart brings its conversation
  back. What the reopened chat saves afterwards (an exit, a conversation, a model) is stored. The same after a
  supervisor restart;
- a failed start whose agent had already reported: no report pin or OMP provenance is left, neither the old one nor the
  new one;
- the notification: a listing during the replacement never shows it, one that was taken back never appears, not even
  through a reload that was paused across the undo and finishes after the undo's own, which doesn't hide any of ten
  older ones in the live list either, a warning recorded while a rename publishes its entry still appears, no other
  notification of the failed launch stays, the kept one appears in the live list and after a supervisor restart, in all
  combinations, and also for a named conversation that the new agent then can't open;
- after an undo, a late conversation report, a failure file and a leftover launch record of the failed agent don't count
  as the old one's, also where the undo left no address;
- an undo that can't be saved, and an unclear start, in each combination: the session stays with the new agent, shows
  nothing of the old one, and can be replaced and deleted. Undelivered messages are still there for a chat that replaced
  a chat, and a second chat that replaces that one gets them too;
- a crash after the launch is recorded, after the new host started and after it was published;
- the row disappears before the start is confirmed, and after an unclear start: nothing stays in the list, in all
  combinations, and an old terminal's host ends. Use an agent that ends when it is told to, since a chat's Restart
  doesn't sweep here (R-9A5TQ). An old chat's host may stay;
- undelivered and possibly undelivered messages: carried once from chat to chat, usable there, never sent, without the
  old chat's other warnings, beside a first message; with a list that overflows during the Replace, whose warning about
  dropped messages stays; also from a chat with no runtime whose host can be read; and gone after chat to terminal once
  the new agent has started;
- an old chat whose saved state can't be read, and one whose host died: Replace with the highest consent goes ahead, and
  the unreadable host and its record are gone afterwards. If that host can't be ended, nothing is started and its record
  stays;
- a named conversation: another session's, the session's own, one with an active goal and no answer, and a goal that
  changes while the old agent stops, where the helpers' tests can reach it. Get the answers from `inspect_resume_goal`;
- consent: an agent that starts working during the settling is refused at the lower two levels, with no agent stopped.
  An unknown session is refused at those levels too. So is an agent that runs in another launch of the session, found
  only while settling, when the entry says that the agent has ended;
- a failed run that is another one, or that can't be identified any more at the same launch number, is refused at every
  level. The same run having ended since is fine, and so is a request with the highest consent that names no failed run;
- a `/clear` that was saved, and one that was only seen, each before a start that fails: the undo restores what the
  database had, and the notification names what was seen last;
- a launch number, agent ID or saved launch that has moved on is refused, including after a Restart that was undone;
- new settings that are good for a retired session, a title with control characters, too large a request and an invalid
  combination: refused with nothing stopped;
- another agent's launch, at the session's number and at a later one, running and exited, in all four combinations:
  refused at the lower two levels with nothing stopped, and replaced with the highest consent, also when only the
  settling finds it, and refused for a request from an agent (the two Preflight cases of
  `readoption_and_delete_check_the_recorded_placeholders_agent`). If the new agent then can't start, the session shows
  as unknown, also where it was listed as exited before. A terminal and a chat that claim the same number: both are gone
  afterwards, also when the terminal had no launch record, and when the terminal's agent had already exited. Two
  terminals that claim the same number, with a record for the first only: refused, and both keep running;
- lost sessions of other kinds: a terminal host that doesn't answer but whose process is known; one that answers with a
  tag this build can't read; a chat host that doesn't answer; each followed by a failed start as well, after which the
  session still shows as unknown several seconds later. A terminal's session with only a later chat and no terminal
  socket: after a failed start it can be replaced again without restarting the supervisor;
- another session's tag, a chat host's unreadable tag, a damaged record and a silent host that can't be identified:
  refused, with every agent and tab still running;
- a connected chat whose host has another tag at the last connection: nothing starts, and the session can be replaced
  again;
- an agent's record that names a held tab, one whose host doesn't answer, and another session's terminal: refused, and
  that terminal keeps its connection and its process;
- a launch whose host is gone while a process runs in its scope, beside a tab's scope: the process ends and the tab's
  doesn't;
- a tab whose host doesn't answer, and one whose launch record is damaged, don't get in the way and are left alone;
- a chat whose agent exited and whose host was then refused for good: refused at the lower two levels, replaced at the
  highest;
- a sealed environment, and old settings that Farhelm no longer starts (old Grok): refused with nothing stopped;
- a checkout that is missing, changed or never became ready, and an approved folder whose symlink leads elsewhere by
  now, also for a session without a recorded real path. Such a session replaced by a chat can be restarted afterwards,
  also after a supervisor restart;
- bulk: each refusal, and a conversation report that arrives during the settling. Agents: a held lock, crossing
  requests, an unconfirmed launch, and an unconfirmed launch that the app's form replaces;
- the caller of the function goes away during the stop: the replacement finishes, with the session's locks and the slot
  held until then and the folder lock released. A real disconnect is milestone 6's to test.

Existing tests of Create, Restart and Delete pass unchanged, apart from type and helper names that section 1 changes.
Anything more has to be explained before it is accepted.

### PRs

Three, in this order:

1. **Split the two ends of a relaunch, and share Create's checks on settings.** Sections 1 and 2. No behavior changes.
   It also changes R-5S878, whose text has been wrong for a while.
2. **Replace a session's agent.** Sections 3 to 6, for sessions whose agent can be stopped the ordinary way. An unknown
   session is refused, and so are bulk requests and those from an agent. It already needs section 7's rule about sockets
   that something else holds. The PR description says that the next one handles them.
3. **Replace an agent that Farhelm has lost track of, in bulk, and for another agent.** Sections 7 and 8. Removes the
   TODO entry "Replace an agent inside its session".

Use `refactor:` as the type. Nothing users see changes, and neither needs a changelog fragment. If the second is too
large to review, split off the claim and undo in the store with their tests. Its description then says that nothing
calls them until the next.

### When to stop and think

Run the scope reassessment before adding a new lock, a new stored format, a new scan of a folder, a second way to end a
host, or a third implementation of the sequence in `relaunch.rs`. If section 1 can only be done by asking in the shared
code which kind an agent is, stop and reassess: that was the condition for going on with this effort. If one of the
combinations can't be built within these limits, or only by changing what Restart does, that is a block and not a reason
to leave it out.

## Requirement sources

- **The maintainer's request**, for the effort: "can we have a single implementation that just does this, that we try to
  get right, that is reused by all three of restart, replace, and replace with?" and "Replace should replace the agent,
  but that doesn't mean we should be killing all the other terminals. It's supposed to be like restart, except the agent
  is replaced." For this plan, the TODO entry named above and the decisions marked as settled.
- **The repository:** the rules under "Spec compliance", and `AGENTS.md`, "Code rules" (no branches on a particular
  harness in shared code, and no design chosen to avoid a version bump).
- **The planner's choices** are everything else in the outline. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/replace-agent-in-supervisor`. After claiming the plan, run
`cargo xtask records path plan/replace-agent-in-supervisor` from the checkout root and use `log.md` in the directory it
prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine where they finish the work
sooner at the same quality. Agents that could conflict may use separate worktrees or jj workspaces whose results you
merge back. You own every PR.

Exempt from the rule against delegating: the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists
(the resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR
review gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PR discipline

Use the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never on another plan's.
Bookmarks are `plan/replace-agent-in-supervisor/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a
correction on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge.
Follow `AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`.

Leave `efforts/replace-agent-in-place.md` to plan review entirely: its `Status:`, direction, decisions, findings, open
questions, any `## Review of replace-agent-in-supervisor` section, and new TODOs for the effort.

### Review gate

Before a PR is finished, have it reviewed by two fresh-context agents that don't see each other's findings: one Opus at
high effort and one `gpt-6.3-astra` at high effort. These models and efforts are demands, and every PR needs both. Retry
one that can't be reached. Never substitute another model or deliver without both. If one stays unreachable, treat it as
an operational failure or a block, as `plans/.agents/executing.md` says. Give each the checkout root, the commit range,
this file's path, a findings file of its own, the full text of `.agents/test-authoring.md` pasted into the prompt, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Restart, Create, Delete and today's Replace must
> behave exactly as before: compare the old and the new path, each place where they can fail included, and report any
> difference. For the new operation, take all four combinations of terminal and chat and try to make Farhelm leave two
> agents running, lose the old agent's conversation without saying so, give the new agent something that belonged to the
> old one, give the old one something of the new one after an undo, end or sweep a terminal tab, stop an agent nobody
> agreed to stop, or leave a session that can't be replaced or deleted. Consider a failure or a crash between any two
> steps, reports and prompts that arrive at the worst moment, and two requests at once. Check every changed test for a
> weaker assertion. Apply the whole of `.agents/test-authoring.md`, supplied here verbatim, to the tests. Report
> findings to the named file, most severe first, with the file, the quoted code, what is wrong, and the smallest fix.
> Edit nothing and touch no version-control state.

Address what they find before moving on.

### Scope reassessment

Before a substantial departure from the outline (anything listed under "When to stop and think", or a change to what
Stop, Delete or Restart may end), run a fresh-context review at your own model and effort. Give it the request, the
decisions, the outline, the current diff, and the proposed departure: what changed, why it's necessary, and which
simpler alternative was ruled out. Do the same when the same piece keeps failing review, before another round of
repairs. Its charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

A reviewer can't authorize a change to product behavior.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's `scripts/watchdog`
and keep it running until the plan closes. Follow that skill's "Resource watchdog" section in full for your harness:
observer first and then the sampler, the proof on throwaway status files, `check` before every launch of a build or
agent, what to do on an alert or a stale monitor, the fallback, and stopping it at the end. Resolve these yourself,
since this file holds no absolute paths:

- the status file is `farhelm-plan-replace-agent-in-supervisor-watchdog.json` in the parent directory of the executing
  checkout;
- the watched paths are the checkout root, the home directory, the system's temporary directory, the status file's
  directory, your scratch directory, and any worktree or build directory on another filesystem;
- the interval is 60 seconds, with the script's default alert levels.

On a shortage, launch nothing new, remove build leftovers and worktrees this run owns, and wait for `check` to pass.

### Decisions and questions while running

Log every decision that could reasonably have gone another way in the working log, labeled DECISION, with the
alternatives.

Nobody is watching. Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
routine forks within this scope and log them. Something only the maintainer can decide is a block
(`plans/.agents/executing.md`, "Executing one plan", step 10). A need to change what the product does is one. Finding a
bug isn't. Things worth knowing and possible follow-ups go in the report.

### Validation

Choose checks per `AGENTS.md`, "Tests and validation", and `.agents/validation.md`. At least, for each PR: Clippy with
warnings as errors on the supervisor, with and without its tests, and the existing tests of Create, Restart, Delete,
host handover, chat agents and the store, in the supervisor and in `crates/farhelm/tests/`. Run the supervisor's whole
test suite and the end-to-end suite once on the finished stack, because Restart runs through the code that changed. Run
them through `python3 scripts/record-test-run.py` and inspect the output for `SKIPPED`. Also run
`python -B scripts/check-test-sleeps.py` when tests change, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, and `dprint check` on the changed files. No real vendor turns are needed.

### Done

The plan is done when every PR exists as an open draft and has passed its review gate, the TODO entry is gone, and the
latest `## Decisions` entry, if any, is satisfied. Then close per `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. In the report, reassess the effort: say which combinations and failures were tested with real hosts and
which only with made-up state, what milestone 6 has to do before it may call this (the approvals, the waiting cards,
requests of the old agent that were queued behind the Replace, the keys, the viewer), every place where the new
operation had to differ from today's Replace, and whether anything that touched the old Replace landed meanwhile. Say
whether milestone 6 can follow at once. Recommend how much to plan next, or stopping.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

Reviewed at planning on 2027-01-01 in two full rounds. The first, three shards against `51d5e29e3`, came before
`tell-agents-apart` had landed. The second, four blind shards against `6d099812f`, was run because that plan had landed
and this one had changed since. All four asked for corrections to the text: rules missing below, and sentences of
existing rules that the new operation makes incomplete. They are made, and nothing needed the maintainer. An Opus and an
Astra reviewer read the plan at the same time. What they asked for afterwards keeps existing refusals and guarantees
(R-PJ6RK, R-0RPAD, R-FYA95, R-KA324, R-2S0ZX) in cases the outline had missed, so it was checked against those rules and
not by another full round.

The execution-time review runs once on the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11),
and `.agents/spec-compliance-review.md`, "Repeating a review", decides whether any of it is repeated. A rule change that
isn't listed here and needs the maintainer is a block.

### Must honor

The words beside an ID only say what it is about. Read the rule, since most have exceptions. What these say about
Restart holds for the new operation too, unless "Must change" says otherwise.

- What today's Replace does, which stays true until milestone 6: R-FHFW5, R-5ET5A, R-0RPAD, R-M429Y (also for a bulk
  request here), R-8NVQA.
- Consent: R-9BG71, R-SBZ3E, R-MSEN9 (no working agent is stopped unasked), R-ZHVGQ, R-2AHS7, R-BB0YW, R-N0Z5E (what
  counts as working, ended or unknown).
- Stopping and settling: R-RZ3CE, R-R68CG, R-KQHJK, R-TMNM3, R-6EZDQ, R-A2RY0, R-9QPBX, R-RS0C3, R-CBH9A (tabs),
  R-9K9QQ, R-K6QFQ, R-5S878 as changed below, R-VYRDE (never reuse a host), R-JNRMR (the scan guard), R-MARCS, R-DMQQK,
  R-75GZX.
- Ending a host that doesn't answer: R-FYA95, R-JTD92, R-QNMRT, R-NNGTQ, R-EEMBV, R-M9NRD, R-BY6RJ, R-BYFGV.
- Telling agents apart: R-6F34G, R-30NDZ, R-S1W5K (one try to take a host over).
- Recovery: R-6BT3F, R-6EKEX, R-HQJ57, R-PJ6RK, R-X4F82, R-KMFRF, R-1PMHJ, R-SC37A, R-HWJTJ (failure files), R-PR742,
  R-SQ6T4, R-TTSY5 (what is owed to a deleted session), R-RZQAY and R-ZWW0Y (how a failed launch is unwound, and what an
  unclear one keeps).
- What an undo leaves cleared: R-7YANS, R-SHFRY, R-CMP9H, R-DJSKB, R-9V221. What it does restore: R-Q9024 (the hook
  decision and the reason for skipped tracking, together), R-1DHJ0. A withdrawn conversation stays withdrawn: R-W5NN8.
  Which writes of a reopened chat count: R-K32D7.
- The list and the viewer during the swap: R-1QVQG, R-J75PP, R-PHAQ3, R-Z1G1R, R-NMG3V, R-54KKX (the new agent isn't a
  restarted run), R-MMB7S, R-48NJ4 (no ID twice in the undelivered list, or the chat can't be opened), R-QEZRK.
- Named conversations: R-KA324, R-K2W85, R-93YG7, R-893NT, R-ANCKG, R-Q5V18, R-6HNVR, R-A6JEC (opened as a Create opens
  one, not as a Restart).
- Settings: R-EGXWB, R-34SJ0, R-AR07K, R-8637G, R-6BR2C, R-P62NG (the first message isn't stored), R-ZVWEX, R-D11RG,
  R-CDEEH, R-FYFY9 (old Grok settings can't be reused).
- Launching: R-TNJT3, R-8570K, R-MQEMM, R-SQYV8, R-FEC0R (the folder), R-RASGT, R-D2NYC, R-3J0VK, R-GF2WF, R-2VF7V.
- Locks and waiting: R-3GFG3, R-4TE2D, R-91RPV, R-S6GA7, R-CWTPV, R-4TAK1, R-YDY4Q (a supervisor that stops), R-B1H60.
- Messages: R-0GZCQ, R-C34JG, R-0PMVC, R-NEB0H (stays as it is for Restart), R-2S0ZX (ten notifications). Attachments
  stay: R-A24HN.
- Keys: R-J2SY6, R-76B1T. Stored records and versions: R-DEZFA, R-AE47K, R-PS4ZX, R-RVEBF.
- How the work is done: R-7NVTN (no new startup sweep or lock between processes), R-DCCV6 (a broken disk needs no
  recovery), R-48XTJ (no branches on a harness), R-QMPWJ, R-TPVZ8, R-JYCGP, R-20YJ5 (tests).

### Must change

The change to R-5S878 was settled with the maintainer. The others describe the new operation, whose behavior was settled
too. The new text may be shortened as long as it says the same. Call the new operation an in-place Replace in the rules
until milestone 6, since today's Replace still has its name. Where a rule's summary names the same operations as the
sentence quoted here, change it too. Sentences about lost agents, bulk requests and requests from an agent go in with
the third PR, which adds those.

- **R-5S878** (ending the old host), in the first PR. Current: "The old host is ended through its runtime's `Shutdown`,
  else by the verified signal to the process the runtime adopted. Only on a platform that named no peer (so no process
  was adopted) is a host at its socket whose tag names this session shut down over a new connection." New: that is a
  terminal's. "A directly integrated agent's old host is shut down over a new connection that checks its tag, also when
  the runtime adopted its process. If it fails the `Shutdown` or lingers, the verified signal goes to the process behind
  that connection. If it gives no usable answer, the signal goes to the process the runtime adopted. A host whose tag is
  another's or can't be read is left alone." After it, "every launch record of the session naming its socket is removed"
  is true only of a terminal. A chat removes the record of the launch that its runtime drove. The summary and the rest
  stay.
- **New rule** "An in-place Replace", for `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`. No
  current rule. Text: "An in-place Replace stops a session's agent and starts another in its place. The session keeps
  its ID, folder, tabs, attachments, credential and notifications. It follows Restart's rules for its folder, checkout
  and environment, settling earlier launches, consent, the order of the steps and which failure restores the previous
  launch, with these differences. It doesn't ask whether the old conversation can be resumed or read, and it allows
  another kind and type of agent. It requires that the session's launch and agent are still the ones the user saw, and
  the failed run if one was shown (R-9BG71). It fills in the folder's real path for a session that has none. It can be
  limited to an agent that has ended, and keeps the refusals of a bulk Replace and of an agent's Replace (R-M429Y,
  R-0RPAD), except those about terminal tabs and Delete's guard, for which its own checks of consent and the failed run
  stand in. An agent can't use it over another agent's launch at the session's number or a later one (R-PJ6RK). Nobody
  can where two terminals claim one launch. The new agent gets an agent ID of its own and nothing of the old agent,
  except a directly integrated agent's undelivered messages when it replaces another one. The transaction that records
  the launch also stores a notification naming the old conversation, if its ID is known. It is withdrawn, before any
  client sees it, if the previous launch is restored, with every other notification of the failed launch. With consent
  to stop the agent whatever its state, it can also replace one that Farhelm lost track of. It then ends the agents'
  hosts as an unconditional Delete would (R-FYA95, R-JTD92) and refuses where that Delete would refuse over an agent's
  host. It neither contacts nor ends a tab, and a tab's own problems don't stop it. It refuses if an agent's record
  names a socket that a tab or another session holds. It also ends what settled launches left in their scopes. No
  product request uses it yet (R-FHFW5)." Summary: "An in-place Replace (not used by the product yet) stops a session's
  agent as Restart does and starts another with its own agent ID and nothing of the old one except undelivered messages
  from one directly integrated agent to another. The session and its tabs stay. With consent to stop the agent whatever
  its state, it also replaces one that Farhelm lost track of, ending agents' hosts as an unconditional Delete would
  (detail)."
- **New rule** "Undoing an in-place Replace", for `crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`.
  No current rule. Text: "Only a definitive failure restores the previous agent, in one transaction: its agent ID,
  launch, title, conversation, choices, outcome and address, but not what authorized only its last launch (R-7YANS),
  which is cleared together with what the failed agent wrote there. Notifications that the failed launch's own pushed
  out come back (R-2S0ZX). As after a Restart, the outcome stays launching and the address empty if a host of a launch
  later than the row's was kept (R-C0AHZ, R-6EKEX). A session whose agent was unknown before is unknown again in memory,
  and a host that was already ended isn't contacted. The launch number moves to one past the failed launch's, so that
  nothing that launch left (a late report, a failure file, its launch record) can count as the restored agent's. The
  restored entry and a reopened runtime use that number. If the write fails or the start is unclear, the session stays
  with the new agent and shows nothing of the old one, unlike a Restart (R-BQ832). Undelivered messages then stay
  available if both agents are directly integrated, until the supervisor stops, or longer if the new host holds them. A
  supervisor that stops before a new host holds them loses them. They are lost if the new agent is in a terminal. If the
  session's row is gone, each agent is cleaned up as its own kind's Restart does (R-9A5TQ)." Summary: "A failed in-place
  Replace restores the previous agent in one transaction at a launch number past the failed one (a kept later host and
  an unknown session in detail). Otherwise the session stays with the new agent and shows nothing of the old one except
  undelivered messages (detail)."
- **R-6F34G** (the session's current agent). Current: "Restart, its undo and moving the row to a later launch keep the
  value." Add: "An in-place Replace stores a new random one in the transaction that opens its launch, and its undo
  restores the previous one."
- **R-E8RX5** (the launch can't be changed). Current: "Restart with is the only exception to the create-time
  immutability of a session's launch." New: "Restart with and an in-place Replace are the only exceptions to the
  create-time immutability of a session's launch."
- **R-C0AHZ** (what survives a failed start). Current: "Every other outcome keeps the replacement" and "a directly
  integrated agent's session then still reads its previous host". New: the same for an in-place Replace, except that the
  session then never reads the previous agent's host.
- **R-NKQG2** (an unclear failure). Current: "a directly integrated agent's next Restart reads the old host first". New:
  it does so if that host is the same agent's. After an in-place Replace the old host is another agent's and is never
  read.
- **R-09ZDC** (the last conversation seen). Current: "Keep using it across later starts until a new run reports a
  conversation". New: "across later starts of the same agent". In the summary, "even across pending or failed starts"
  becomes "even across pending or failed starts of the same agent".
- **R-H47Y8** (restoring a terminal). Current: "The generation stays advanced". New: "The generation stays advanced, and
  after an in-place Replace moves one further". Add: "An in-place Replace's undo does the same, except where it ended
  the previous host before opening the launch or that host isn't the previous agent's. Then it restores the record
  alone, and an unavailable handle stands for the terminal if its socket is known."
- **R-KMFRF** (the launch number after a failed start). Current: "After a Restart that failed definitively, the row
  keeps the generation it claimed while its address names the previous host". Add after that sentence: "After an
  in-place Replace that failed definitively it holds the one after that." The next sentence, "When that undo could not
  be saved, the row has no address, and the running supervisor's runtime reads the previous host all the same
  (R-BQ832).", becomes one about a Restart's undo, followed by: "After an in-place Replace whose undo could not be
  saved, nothing reads the previous agent's host." R-BQ832 says of the runtime that goes back "under the claimed
  generation". Add "(after an in-place Replace, the one after it)" there. Writes check that number (R-K32D7).
- **R-5P8S9** (launch numbers). Current: "Restart reserves the next unused launch". New: and so does an in-place
  Replace, whose undo takes one more, refusing overflow before the launch is opened.
- **R-D2PVJ** (the kind). Current: "A relaunch writes its new launch's kind as it opens the generation". It stays true.
  Add that an in-place Replace can change the kind.
- **R-ZRWZT** and **R-N0C8H** (model choices, a launch that left no host). Each lists what clears the value. Add an
  in-place Replace to both lists. Its undo restores it, as a Restart's does. R-ZRWZT has such a list in its summary too.
  In its detail, "outside Restart with" becomes "outside Restart with and an in-place Replace".
- **R-9KS5Z** (the report pin). Current: "Why: a session has only one agent kind, so no migration or vendor tag is
  needed." New: "Why: opening a launch clears the column and an undo doesn't restore it, so it only ever holds the
  current launch's pin, and a launch has one agent kind. No migration or vendor tag is needed."
- **R-1WTF6** and **R-DDMCR** (the ID a notification carries). Current: "the dropped Claude conversation ID" and "(a
  dropped Claude conversation's, unconfirmed Podman containers')". Add to both: a replaced agent's conversation's.
- **R-2Q321** (a notification that is deleted again). Its exception is for Restart, and relies on the session being off
  the map. In the summary, add beside it: an in-place Replace's undone launch, with all its notifications. In the
  detail, add: "An in-place Replace stores the notification about the old conversation with its launch, and its undo
  deletes every notification of that launch. Loading a session's notifications changes nothing if one of them belongs to
  a launch later than the one that was published before they were read, so no client is shown one that is withdrawn or
  misses one that the undo put back."
- **R-8G7M0** (the comparison after the stop). Current: "After the stop, Restart reads the capture again." Add: an
  in-place Replace doesn't compare it. It requires the launch number the user saw.
- **R-BQ832** and **R-ACCKR** (undelivered messages). Current in R-BQ832: "Replace and Delete discard both the record
  and the list with the session." New: "Delete, and a Replace that creates another session, discard both with the
  session. An in-place Replace by another directly integrated agent carries the list alone into the new run, with its
  warnings, and starts a new record. It reads the newest host where Restart would. With consent to stop the agent
  whatever its state, it goes ahead without what it can't read." R-ACCKR, where it says that Restart carries the record
  and the list, gets a pointer to it, and so does R-BQ832's summary.
- **R-BQ832** and **R-K32D7** (what the conversation seen last may be used for). Current in R-BQ832: "Keep that
  observation across attempts to start a replacement." New: "of the same agent" at its end. Current: "The previous
  observation can only explain or refuse an unnamed Restart (R-09ZDC)." New: "..., or name the old conversation in an
  in-place Replace's notification". R-K32D7 lists the uses too ("to refuse an unnamed Restart and name the conversation
  to the user"). Add the notification there.
- **R-1PMHJ** (who may take over a chat's host). Its summary lists "the host a refused Restart read under R-BQ832", and
  its detail has "A Restart refused because it found the agent working adopts that host the same way (R-BQ832)." Add the
  in-place Replace to both.
- **R-HADPJ** (a chat host whose saved state can't be read). Its summary has "leave its host untouched" and its detail
  "never shuts it down". Add the exception to both: an explicit Delete, or an in-place Replace with consent to stop the
  agent whatever its state, once the host's tag reads as this session's (R-FYA95).
- **R-X6EM7** (a terminal host whose tag can't be read). Current: "leaves the host running and its terminal unavailable,
  never gone". Add: a user's Delete, or an in-place Replace, with consent to stop the agent whatever its state can still
  end it through its known process (R-JTD92). That is already so for Delete.
- **R-VE4WN** (checking new settings). It speaks of "The replacement launch" and means Restart with. Say so, and add:
  "An in-place Replace validates its launch the same way but isn't held to the stored launch's kind or agent type, a
  resume command or the `Resume` offer." R-PJ6RK reasons from it: "A chat launch always belongs to another agent
  (R-VE4WN)." The claim stays. Its reason becomes: R-VE4WN, and an in-place Replace gives the new agent its own ID
  (R-6F34G).
- **R-PJ6RK** (two claims on one launch number). Current: "Keep a unique terminal claiming the same launch only for
  confirmed Delete." New: "only for confirmed Delete and for an in-place Replace with consent to stop the agent whatever
  its state". Its detail adds that such a Replace has to end both. R-6EKEX has "Keep a conflicting terminal for Delete
  (R-PJ6RK)." Add the in-place Replace.
- **R-SSCZG** (what a launch spec holds that its row lacks). Current: "a create's prompt, a named start's or named
  Restart with's argv". Add an in-place Replace's first message, and its argv for a named conversation, here and in the
  detail.
- **R-3J0VK** (where the seal of an environment is checked). Current: "Every create that would launch, Restart, Restart
  with and tab open check the seal". Add the in-place Replace, also in the detail.
- **R-KTME5** (what comes along). Current: "only a running runtime gives a terminal's seed" and "Its prompt record,
  undelivered list and the ID of any interrupted preferred load survive the loss of its host". Add: an in-place Replace
  gives no seed, only the size, and of the rest carries only the undelivered list.
- **R-9A5TQ** (a row that is gone). It says what each kind of Restart cleans up. Add: "After an in-place Replace each
  host is treated as its own kind's Restart treats it. A directly integrated old agent's host may be left running. Its
  agent was already stopped."
- **R-1C96D** (Codex profiles). Current: "a published Restart unlinks every earlier generation's". New: "a published
  Restart or in-place Replace".
- **R-1P2ZG, R-JTD92, R-FYA95, R-NNGTQ and R-9K9QQ** name an unconditional Delete, or Delete alone, as what may end an
  agent's host that gives no usable answer, or settle one that no runtime holds. Add to each, where it says so: an
  in-place Replace with consent to stop the agent whatever its state, for agents' hosts only. In R-1P2ZG the sentence is
  "Only an unconditional Delete ends it (R-JTD92)."
- **R-KQHJK**. Add the in-place Replace beside Restart, and beside Delete in "For recorded agent hosts no runtime holds,
  pin the child over the connection whose tag reads as this session's. Delete pins right after its preflight verifies
  the connection", for an agent that Farhelm lost track of.
- **R-9QPBX** and **R-VYRDE** name Restart as what does what they describe. Add the in-place Replace to each, and no
  more than its name.
- **R-RZ3CE** (settling before the stop). Current: "A start that cannot be settled refuses Restart with nothing stopped.
  So does another agent's host answering for the row's generation or a later one". Add the in-place Replace to the rule,
  and: "With consent to stop the agent whatever its state, an in-place Replace goes on over another agent's host and
  over one it can't read. It sweeps their agents and ends those hosts before it opens its launch, and refuses if an end
  can't be confirmed. The current agent's host whose history it read stays until the new launch is published (R-5S878)."
  The summary gets the exception too.
- **R-6EKEX** (hosts that can't be used). Current: "Refuse operations except per R-BQ832 and R-NNGTQ." Add the
  exception: and an in-place Replace with consent to stop the agent whatever its state. Its undo keeps the session
  unknown in memory, like a Restart's.
- **The Codex resume checks.** R-KA324, current: "Exclude the session being restarted". Add that an in-place Replace
  with a named conversation excludes its own session in the same way, and takes the same inspection as a named Create.
  R-BQ832, where it applies R-KA324 to every Codex resume and says "Repeat the checks before resuming", gets the
  in-place Replace beside a named Restart with.

Update each rule's history and `enforced_by` lines as the spec instructions say. The maintainer's decisions that these
rules carry (2026-12-31 and 2027-01-01, in the brief under "What was decided") go in `spec-lore/HISTORY.md` (R-SMCM7).
Product rules in `CONTRACT/` don't change here. Milestone 6 changes them with the code that makes them false.

### Concerns

- Older or newer components (R-3BX7G): no message changes.
- Running hosts and their formats (R-6D400): no change. Tags of version 3 come from milestone 4.
- What survives a restart (R-ZM4W8): no new stored data. An undone Replace leaves a row whose launch number has no
  record, which startup has to read correctly. It's covered above.
- Sessions from an older Farhelm (R-QMPWJ): yes. Their agents have no agent ID. They can be replaced, and one without
  saved launch settings is refused unless new ones are given.
- The release site (R-RDJKN) and installing or updating (R-C5698): no.
- Commands or output that agents see, outbound connections, trust: no change. Credentials are read and passed as for a
  Restart.
- Destructive actions: yes. The new operation stops agents and ends their hosts, and tests are its only caller. What a
  user is asked first is milestone 6's.
- Branches on a particular agent or provider: none. Terminal and chat are two implementations behind one interface.
- Short UI operations: not applicable, since there is no UI.

## Release note

No release note needed.
