# Switch Replace over to keeping the session

## Goal

Replace keeps the session and its terminal tabs and swaps only the agent, the way Restart does. This is the step that
users see. The app's Replace, Replace with and bulk Replace, and `farhelm agent replace`, move to the operation that
milestone 5 built in the supervisor, and the old one, which creates a second session and deletes the first, is removed.
It is milestone 6, the last, of `efforts/replace-agent-in-place.md`. Read the whole brief first.

Accepted when:

- After every kind of Replace the session has the same ID, tabs, group, pin, mute, attachments, tunnels and unsent
  draft, and a new agent. The one exception is a chat that becomes a terminal agent: its draft and undelivered messages
  are gone unless the start definitely failed and the old chat is back.
- The open session stays open, whoever replaced its agent, and nothing of the old agent's transcript or screen is left
  in it. A notification gives the old conversation's ID if Farhelm knows it.
- When the new agent can't start, the user or the asking agent is told whether the old agent was stopped and whether
  Restart can bring it back.
- Nothing that was meant for the old agent reaches the new one: no approval, no request the old agent had in flight, no
  card another agent was waiting on, no retry key.
- No code path creates a second session for a Replace, and the wire fields, messages and texts for it are gone.
- The changelog fragment describes the whole effort, and the unreleased ones about today's Replace don't contradict it.

## Decisions already made

Settled with the maintainer. The brief has the full list under "What was decided".

- A failed Replace may leave the old agent stopped. Farhelm then puts its record back where it can.
- Replace still asks first when the agent is idle, unless session confirmations are skipped.
- With confirmations skipped, Replace asks only what Restart would. It no longer asks because of tabs or a draft.
- When Farhelm can't tell whether the old agent is still running, Replace asks first, also with confirmations skipped.
  Restart refuses such a session today. If it's easy, make it ask in the same way.
- A chat that becomes a terminal drops its draft and its undelivered messages, also when nobody can tell whether the
  terminal started (2027-01-01). They come back only if the start definitely failed and the old chat does.
- The marked bar's Restart/Replace includes sessions whose agent may still be running, and names them in the one
  question that it already asks (2027-01-01).
- A chat that failed in a way Farhelm can't identify can be replaced. Replace asks first (2027-01-01). Milestone 5's
  report recommends refusing it instead. The maintainer had already decided, so follow the decision.
- Nothing refuses an agent's Delete of a session it just replaced the agent of. Only the manual and the command's own
  message guard against it (2027-01-01). See section 5.
- An approval card to stop, restart, delete or replace a session holds only for the agent it was made about. If that
  agent was replaced while the card waited, Allow does nothing to the new one, and the asking agent is told to look at
  the session again. A Restart keeps the card valid. A Stop card that couldn't show what was running, because the host
  was too slow, still goes ahead, also after a Replace (2027-01-02).
- After a failed start, a chat shows "stopped by user" as a terminal does, and Restart's failure messages say that the
  old agent was stopped. Only if Farhelm already knows or a very small change makes it known.
- All callers switch in one PR, with the preparation before it and the deletions after.
- Each PR is reviewed by a fresh Opus agent at high effort and, in addition, by a fresh GPT 6.3 Astra agent at high
  effort.
- The effort's one release note belongs to this plan. Its text is settled during the release.

Planner's choices, which a reviewer may challenge:

- **Every request names the run it was made for.** The app sends the launch number and the agent ID that the user was
  shown. For an agent's request the helm sends the agent ID from the card and the launch number from its live reading
  after Allow, because a Restart keeps the card valid. The supervisor refuses if the session has moved on from either.
  The route's retry key goes away. The app never sends one, and nothing sends the same Replace twice by itself. Don't
  add an automatic retry: after an undo the agent and settings match again, so a repeat could stop the old agent a
  second time. Naming the run doesn't refuse an agent that runs `farhelm agent replace` again, since each run reads the
  session anew. Only the manual prevents that.
- **The app's own open questions follow the rule for cards.** One that described an agent which was replaced meanwhile
  does nothing to the new one.
- **The open session stays selected and keeps the focus where it was,** also when an agent did the replacing. Today the
  app treats that as a deletion and moves somewhere else.
- **For `farhelm agent replace`, only the agent counts as running.** Open tabs survive, so they no longer call for
  `--stop-if-running`.
- **The prompt box isn't locked when an agent replaces the session,** as today. A message sent at that moment goes the
  way of any message that a stopping chat didn't deliver: it comes back as undelivered. If the new agent is a terminal,
  it is lost with the others.
- **The host's own number is the one to name.** A list row can carry a launch number that the helm only guessed
  (`LaunchOrder::Disputed`, made in `session_cache.rs`). The supervisor always knows its own. `replace_session_inner`
  already reads the session live before it acts. Refuse if that reading's agent ID, launch settings or (where the row
  had a certain one) number differ from what the app showed. If the row's number was only a guess, settle it from that
  reading before the action is accepted. Use that one number for the whole action, including the answer to a YOLO
  question. Never read a newer one halfway.
- **Verified leftovers are ended without a question, as today.** An agent of an earlier start can still run where the
  list doesn't show it and nobody can open it. So can the session's own, if its runtime was lost while the session
  showed its agent as ended. The maintainer confirmed on 2026-12-13 that Delete and Replace end such a run once its
  process is verified (R-9BG71). The answer of 2027-01-01 about an agent that Farhelm can't judge is about a session
  that shows as unknown. Milestone 5 built it more strictly than that, and the row would give the user no way to agree
  (section 1).
- **The app may keep a draft that it could have dropped.** If a terminal and then another chat take over before the app
  sees a list, it can't tell that from a single change of chat. Keeping text that the user typed does no harm. Don't add
  anything to the list for it.
- **A request that an agent had queued when its Replace was undone may go ahead,** as one does after a Stop or a
  Restart.

## What milestone 5 left

Checked in the code on 2027-01-02, after it landed. `Supervisor::replace_agent` in `service/core/replace.rs` takes a
`ReplaceRequest` and returns the session or a `ReplaceFailure` (`relaunch.rs`). Only tests call it. Its rules are
R-FWBYQ and R-6T2HM. Read them, its report (`plans/reports/replace-agent-in-supervisor.report.md`, or its history if it
has been approved) and the module docs first. Limits that the switch has to respect:

- An agent's request needs the folder it was approved for (`approved_cwd`), refuses a launch that was never confirmed,
  and can't replace over another agent's launch. The app's can.
- Two terminals that claim the same launch number prevent Replace whatever was agreed to. Only Delete helps.
- A session without saved settings needs Replace with.
- Nothing of it was tried on a Mac or with real vendor agents.

Three other plans landed after it on 2027-01-02. Go by the code when you start, since more can land:

- `restart-spares-other-terminals` (#7633) makes Restart and the new Replace refuse when a launch record names a
  terminal that a tab or another session holds. Nothing to add here. Its refusals have words for Replace already, and
  they reach users for the first time with the switch, so give them to the user-facing text review.
- `type-ahead-in-new-tab` (#7629, #7632) keeps what the user types in a tab that is still opening, and discards it when
  the user starts a Stop, Delete or Replace of the session. For Replace that was because its tabs went away. Once they
  survive, Replace must not discard it, like Restart (section 4). Its report recommends the same.
- `antigravity-background-clear` (#7631, #7634) changed the chat runtime and its checkpoint format. It changes nothing
  that this plan relies on.

## Implementation outline

### 0. List what changed first

Before anything is deleted, go through every commit since 2026-12-31 that touched the old Replace or Create, in the
supervisor, the helm, the app and the agent CLI, and account for each: carried over, no longer needed, or not about
Replace. Put the list in the working log and its result in the report. The brief asks for this because both versions
existed side by side for a while. `agent-replace` and `agent-replace-template-folders` are among them. Milestone 5's own
PRs are #7610, #7612, #7613 and #7620.

Go through `review_feedback_queue/` for Replace in the same way, by searching file names and contents. Some two dozen
reports there are about it, such as `repeated-slow-replace-starts-two-agents`,
`replace-creates-before-unremovable-source-check`, `slow-replace-opens-another-session`,
`replace-with-form-outlives-its-source` and `failed-restart-hides-stopped-agent`.
`trailing-replacement-created-mute-expired-sort` is about the copying that goes. Remove each with the change that
settles it, and only if it does. `agent-replacement-pending-paste.md` gets more likely (section 4).

### 1. The request and the reply

A new message asks a host to replace a session's agent, next to `RestartSession`. It carries what `ReplaceRequest`
takes, with two changes.

**Ending an agent that Farhelm can't judge is agreed to separately.** `Consent::Always` covers both that and stopping a
working agent today. A click on a working session agrees only to the second. Give the request a second answer for the
first, and require it wherever `Always` now stands for ending the session's own agent unjudged: an unknown session
(`check_source`), the retry on `NeedsCleanup`, `stop_lost_agent`, and both uses in `settle_earlier_agent_hosts` for a
host that doesn't answer usefully, whichever launch it is from. Without it, refuse before the agent is stopped.
`farhelm agent replace --stop-if-running` gives both, as it does now.

A verified leftover needs neither answer, whoever asks (see "Planner's choices"). That is a run of another launch,
except another agent's at the session's launch number or later, which needs the second answer. It is also the session's
own run if its runtime was lost while the session showed its agent as ended. Where the session shows as unknown, its own
agent needs the second answer. Judge that by the status the session shows, not by `unknown_agent`, which is also true
for a session that shows as ended but lost its runtime. `check_source` and `stop_lost_agent` refuse that session today
as well. They need the second answer only if the session shows as unknown, if another agent's host answers at its launch
number or later, or if a host doesn't answer usefully. `check_unobserved` and the leftover case in
`settle_earlier_agent_hosts` refuse there today unless the consent is `Always`. Change that, R-FWBYQ and the test that
asserts it (`replace_checks.rs`, "Another launch"). A leftover whose host doesn't answer usefully, although its process
is known, needs the second answer (R-JTD92). A leftover whose process can't be verified still refuses.

**A refusal for want of the second answer is a value of its own.** The row doesn't always show what the host finds: an
agent can read idle while its launch was never confirmed. The same click would then be refused forever. So after that
refusal the next Replace of the session asks the question, also with confirmations skipped, and sends the second answer.
The app remembers it for the agent ID and launch number that were refused, and drops it when either changes. The refusal
itself opens nothing (R-SBZ3E). A marked row points to its own Replace, and the command names `--stop-if-running`. A
refusal that no answer can change, such as two terminals with one launch number, never leads there.

**A failed chat that can't be identified.** `FailedRun::check` never accepts an unknown run, on either side. Keep that
for Stop and Delete. For a Replace, accept it if the request says that the run was unknown, carries the second answer,
and the host still shows a failure that it can't identify. If the host can identify it now, or the failure is gone,
refuse, so that the app shows the session anew. Launch number and agent ID still have to match, which ties the answer to
one launch.

Write one comparison for this and use it in `check_consent`, `check_lost_chat` and `check_chat_replacement`. They read
different things today: `SessionInfo::failed_run` turns an Error without an ID into `Unknown`, while the last two look
at `run_id()`, where a missing ID can also mean that nothing failed. Use the same reading that closes the chat's input,
and don't take the runtime's lock again inside that check. The helm refuses earlier still, in `guard.failed_run_refusal`
and `bulk_replace_refusal`. `replace_checks_the_failed_run_at_every_consent_level` is about a run that has an ID. Its
refusals stay, with the second answer too. Add a case with a run that has none.

The reply tells apart, as values and not as text:

| `ReplaceFailure` | What the user and the agent are told                                                   |
| ---------------- | -------------------------------------------------------------------------------------- |
| `Refused`        | the session's agent wasn't stopped                                                     |
| `Stopped`        | the old agent was stopped, or Farhelm tried and can't confirm it. No new one started   |
| `Restored`       | the new agent didn't start, and the old record is back. Say whether Restart is offered |
| `NotRestored`    | the same, but the old record isn't back. A lost draft is mentioned                     |
| `Unclear`        | the old agent was stopped. Farhelm can't tell whether the new one started              |
| `RunningUnsaved` | the new agent started, but saving that failed                                          |
| `Published`      | the new agent started and that is saved. A later step failed. A success with a notice  |
| `TaskFailed`     | nothing is known, not even whether the old agent was stopped                           |

Take these from values, never from an error's text. Some are missing today:

- `Stopped` covers a stop that failed halfway and one that is certain but was followed by a failed claim. Split it.
  Clearing the blocked mark, refusing the old agent's cards and the message all depend on which it was.
- Say whether Restart is offered wherever the record is known. `Restored` doesn't carry that yet.
- A session that was deleted meanwhile can come back as `Stopped`, `NotRestored` or `Unclear`. Say that it was deleted
  where that is known.
- `Published` carries only an error, whose text can speak of Restart. The caller needs the session, as for a success.
  The launcher would otherwise report that nothing was created.
- `Refused` never claims that nothing at all was stopped: settling an unfinished launch can end its starter first.
- "Started" is all that `Published` and `RunningUnsaved` prove. The agent can have ended since.

A success returns the session as it is listed now. Read its status again for the reply, since the entry starts as
unknown. An undo moves the launch number one further, so a request made before the failed Replace is refused afterwards
as well.

The handler in `service/handlers.rs` decodes, calls the function and replies. It must not take an admission slot of its
own, since the function takes one. The function also finishes when the connection goes away. Test that with a real
disconnect. It can wait for a slot where Restart refuses at once, so it mustn't hold up the connection's reader.

**A repeated Create during a Replace.** `replay_created_session` answers a retried Create from the stored row. During a
Replace that row already describes the new agent, which an undo may take back. Answer from the held listing
(`restarting_rows`) while a Replace is pending, without waiting for the session's lock.

`SessionInfo` gets the agent's ID, absent for a session's first agent. `farhelm agent sessions` shows it too, so that an
agent can see that a session has another agent now. It doesn't prove that a Replace succeeded (section 5).

This needs a new protocol version. Don't look for a way around it. Helm and supervisor can come from different builds of
`main`, so check at each of the second, third and fourth PR whether what it changes needs another: a helm from the
second still sends the fields that the fourth removes.

**A request of the old agent that waited for the Replace.** An agent's changing request waits for the session's lock and
then checks the credential (R-4TE2D). Today a Replace revokes the credential. Now the credential stays, because the tabs
use it. So note the session's agent ID when the request arrives, compare after the wait, and refuse if it changed. Read
it from the stored row both times. The sessions map lags behind: the new agent can send its first request before its
entry is published, when the map still has the old agent or nothing. A request that takes no lock, such as one to open a
link, names its agent in the same way. A command typed in a tab at that moment is refused as well. It can be repeated.

### 2. Checks on settings stay shared with Create

`do_create_session_with_environment` in `sessions.rs` does more than create: it checks the first message against the
launch, the launch's endpoint, the answer about a Codex goal, the host's YOLO rule (separately for users and agents),
the folder that Claude (Farhelm) was approved for, and what the launcher remembers. Extract the part that Create and
Replace both need into one function that both call, in an order that keeps Create's refusals. A plain Replace keeps the
saved trust setting and remembers nothing, an agent's takes the host's current one, and Replace with is checked like a
launch from the form. That is so today and stays.

What the launcher remembers needs a change to stay so. The helm's launch history takes each session ID once
(`create_history_sessions`, `launch_history`) and leaves out a session older than its newest 100. A kept session would
be ignored, and Replace with would no longer teach the launcher the setup and permission mode that the user chose
(R-0S4WZ). Give such a Replace an entry of its own, keyed by the session and the new agent's ID, with a place in the
order of its own, which R-VBKH2 under "Must change" defines. Another total order that isn't tied to the session's age
would do too, if it's simpler in the code. Don't change the session's `creation_seq`. This is a change to the helm's
database, decided here. A plain Replace, an agent's, and any inside a container or sandbox still remember nothing.

What `replace_session_inner` checks before its create stays too: the connection, the folder, the host, a launch that
changed, a retired session, and the bulk refusals. Checks that the supervisor repeats can go from the helm only if the
app needs no early answer from them. Avoiding a pointless YOLO question is such a need.

### 3. The helm's Replace

`do_replace_session` and `replace_for_agent` become one request to the host instead of a create and a delete. The
request carries the instruction to report when blocked, as a create does (`launch_instructions`, R-WZ1M0). Gone are
copying the group, pin and mute, forgetting the old session, and both halves' failure handling. Forgetting it also takes
off the mark that `farhelm agent notify` sets and withdraws the alert held for the phone (`attention::clear_blocked`,
R-KAMR0). Keep that, once the old agent is known to be stopped. A notify of the old agent that arrives late is dropped,
and the new agent's own mark isn't cleared by the Replace's late end. So the mark has to know its agent. It is a row in
`session_blocked`, which survives a restart of the helm. Add a column for the agent's ID, empty for a session's first
agent and for the rows that exist, and one for the launch number it reported from, which the supervisor sends along with
the ID. A mark without a number counts as older than any. A list that shows another agent with a higher launch number
clears the mark as well, whoever did the replacing. One with a lower number is behind: the new agent can report before
the host lists it. It clears nothing, and the helm doesn't drop a report because of it or of a saved row like it. Nor
does a row whose number the helm only guessed. Withdraw the phone alert (`ntfy.rs`) for the same agent only: clearing
the mark and withdrawing the alert are two steps, and the new agent can set its own mark in between. If it did, its
report replaced the old mark's row and there is nothing left to clear. Withdraw the old agent's alert at that moment.
Its first report counts as new even if the old mark is still there. What a replaced agent's late notify prints is a
plain refusal.

The phone's alerts for a waiting session treat another agent ID like a session that left the list and a new one
(`observe` in `ntfy.rs`). Waiting alerts and their withdrawals carry the agent too. Otherwise the end of the old agent's
wait also cancels one that the new agent starts in the same list. Today a Replace has that effect because the session
itself changes.

**What the helm remembers of a row.** `merge_cached_session`, `retain_provisional_status` and `unordered_permissions` in
`session_cache.rs` keep the last status, its flags and the failed run while a new reading is still unknown. A new agent
starts that way, so it would show the old one's work or failure, and a click could agree to stop work on that basis.
Carry none of it over to another agent ID, from a reply or from a list. The same settings don't mean the same agent. Do
this in the second PR. `farhelm agent sessions` mustn't pair one agent's name with another's ID either (R-Y95TV).

**Approvals.** For a Replace the user started:

- Deny the old agent's waiting approvals and refuse new ones before the request is sent, and keep refusing until the
  host has answered (`Approvals::deny_session`). Also end its wait for a new environment (`LaunchWaits::End`). Without
  this the host waits for a lock that the old agent holds while its card is open.
- `session_is_being_deleted` uses the same mark to refuse writes to a session that is going away, such as a pin or a
  mute. Those writes are fine now. Separate the two meanings.
- Refuse only the old agent. The host answers after the new one has started, and that one may already ask to open a
  link.
- The refusal has words of its own. Today's says that the session is being deleted. If the host then refuses the
  Replace, the old agent goes on without its cards, so tell it that it can ask again.
- Check that the request isn't stale before denying anything, as far as the helm can tell. A click on an old row must
  not cancel the new agent's cards. The same goes for Delete, which also denies cards and ends waits before it asks the
  host (`delete_session_teardown`, and the delete-or-seal path in `sessions/sandbox.rs`). A Delete meant for a replaced
  agent leaves the new one's cards alone.

For one an agent started, don't deny anything before the host has the lock: the host tries it without waiting, and the
other agent's request might be the one that can still go ahead (R-3GFG3). In both cases refuse the old agent's cards
that hold no lock, such as one to open a link, once the host reports that the old agent was stopped. The cards are keyed
by session, and the new agent's may come at once. So remember with each card which agent asked. The host knows that and
passes it along with the request. Compare when a card is added and when it is answered, not only once at the end: a
request can still be looking up names while the cards are cleared (`Approvals::ask`), and a lost answer from the host
would skip the clearing.

**Cards about this session.** Go through every request in `agent_requests.rs` that targets a session by ID: Stop,
Restart, Delete, Replace, Prompt (switched off today) and Rename. Rename compares the title it saw and is about the
session, so it stays. The others describe an agent. Take the agent ID when the card is made, and have the host compare
it when it acts. Comparing only in the helm leaves a gap between the check and the act. A Restart keeps the ID, so
nothing changes for it. "No agent ID" means the session's first agent. Don't use it for a target the helm couldn't read.
A Stop card that couldn't describe its target in time (R-CPAAY) has nothing to compare. Its Stop goes ahead, as today,
so the request needs a value for "no check" besides "first agent".

**Retry keys.** `asker_scoped_intent_key` forms an agent's keys from the session. Add the agent's ID, if there is one.
Then a new agent that reuses a key starts its own session instead of being handed the old one's. A first agent's keys
must come out exactly as today, since a retry can cross the update. The key that created the session itself stays
reserved (R-J2SY6).

**After a slow host.** The app stops waiting after 20 seconds. Today it learns that a Replace succeeded late because the
old session disappears. Give Replace a number in `late_successes`, as Restart has (R-CN3XF), so that the waiting line
and the prompt box's lock go away. A marked row that a filter hides when its request goes out has no number to compare
with, so take the last one seen before, or the lock could stay for good. Keep the unfinished Replace apart from the line
on the row. Another action's line can take its place today, and a Rename after the 20 seconds would unlock the prompt
box. Until it is settled, don't start a second Replace of the session.

An answer that is lost or can't be read before the 20 seconds is treated as for a Restart: not confirmed, never failed
(R-JEEEJ). A late failure reaches the bell as today (R-W9SPS). Entries for a Replace that an agent asked for stay
separate.

### 4. The app

**What is asked.** Rewrite the texts in `session_list/replace.rs`, `bulk.rs` and the launcher. They say that the
session's agent is stopped, that its conversation is no longer in the session, and that a new one starts. Tabs are
mentioned only to say that they stay, if at all. Get the wording through the user-facing text review.

- With confirmations on: ask as today, without the tab warning. Mention the draft and undelivered messages only if the
  new agent is a terminal and the old one a chat. Replace with shows that in its form, and has to follow the agent type
  chosen there.
- With confirmations skipped: go ahead, except when Farhelm can't tell whether the agent is running, and except for the
  questions that are never skipped. Consent to stop work is given only if the session showed work at the click, as in a
  Restart. If the host then finds work nobody agreed to stop, it refuses. The refusal stays on the row, and the next
  click goes by what is shown then, as for Restart (R-SBZ3E), except after a refusal for want of the second answer
  (section 1). A status that is unknown only for a moment, such as right after the supervisor started, doesn't make
  Replace ask today (`last_status_unreliable`). Say what it sends then.
- The three levels of consent replace Delete's guard here: nothing alive, not working, whatever it is doing. Agreeing to
  end an agent that Farhelm can't judge is its own answer (section 1), given only by the question that says so. The
  launcher's form gives it only if the form said so. The failed run that was shown goes along as today, also when it is
  unknown. That question says that the agent may still be working and that Replace stops it. It is asked with
  confirmations skipped too.
- Bulk: the bar still offers only sessions that ended or lost their terminal. Of those, the ones whose agent may still
  be running now take part (`WouldEnd` in `bulk.rs` goes), and the question names them. A yes covers ending those
  agents. It never covers losing a conversation that could be resumed: the host still refuses a marked session if it
  can't rule that out (R-M429Y), which includes every chat it can't read (`stop_lost_agent`) and some that failed. Such
  a row stays as it is and points to its own Replace, which can go ahead. So the question says that Farhelm skips those
  it can't check. With confirmations skipped, the bar asks only if Farhelm can't judge the agent of a row it would
  replace, as that row's own Replace does. Restarts and replacements still share the one question, and every refusal of
  the host still applies to its own row only. One yes isn't one permission: keep for each row what was shown and agreed
  to for it, through its turn and both YOLO answers, also when a filter hides it. A row that was shown as ended gives no
  permission to stop an agent. Restart's own limits stay.

The host checks a marked terminal for a conversation that could be resumed before it stops anything. A first report can
arrive after that, and today it would be used for the notification only. For a marked row, check again under the capture
lock that the claim already holds. If Restart is possible now or can't be ruled out, put nothing new there and report
that the agent was stopped and that Restart is offered. `check_bulk_source` takes that lock itself, so share its
conditions and not the call. `replace_waits_for_a_late_report_before_naming_the_old_conversation` shows the timing.

**Questions that are already open.** The app's questions for Stop, Delete, Restart, Restart with, Replace and Replace
with remember a session, and count on a replaced one being gone. An agent can replace the agent while one is open, and
the answer would then hit the new one. Close the question, or ask again, when the agent's ID changes. Replace with's
form must not quietly follow the new agent either. It asks for a new press (R-2PHC8). Send the ID that was shown with
the request, also for a marked row that waits its turn, and have the host compare it under its lock. A terminal tab's
Close isn't about the agent and stays as it is.

**What is shown.** The list tells a replacement from a Restart by the agent's ID. When it changes:

- Chat to chat: the view reattaches as after a Restart and builds itself from the new snapshot. Drop what belongs to the
  old conversation: messages in the prompt history that reached the old agent, interrupted actions, forms for its
  questions, unfolded entries and the reading position. Keep the draft with its attachments. The messages that the host
  handed on as undelivered come with the snapshot. Messages that only the app knows of must not vanish: let
  `direct_agent/outbox.rs` settle them against the new snapshot. One that may have been delivered is kept only in the
  prompt history, so it stays there. The same goes for the copy of a first message (`drafts.rs`): what the old agent
  read must not count for the new agent's.
- To another kind: the pane already changes its main view when the row's kind changes. Check that the tabs, the layout
  and the focus survive that. The draft is kept only if the start definitely failed and the old chat is back, or never
  went. If the new terminal stays although it didn't start (`NotRestored`), the draft goes and the message says so. From
  the list alone: drop it once the row shows another agent of the terminal kind and the Replace isn't running any more,
  as far as the app knows.
- Terminal to terminal: a new screen, as after a Restart.
- Uploads, pastes and recordings that are still on their way when the agent changes must not land in the new one. A
  terminal upload pastes its path into whatever terminal is attached when it finishes, and one for a chat remembers a
  place in the prompt history that may be gone. Keep the file, say that it wasn't inserted and offer its path with Copy.
  Leave uploads for other tabs and the kept draft alone. A recording stays on its bar for a new Send and is never sent
  to the new agent by itself.
- The view can attach to the new agent before the list shows it, and the reverse. Let the answer to an attach name the
  agent, before input is enabled. Compare late uploads with the agent that is attached, and ignore what an old view
  still reports.
- The copy of a first message that wasn't delivered stays as it does after a Restart (R-P62NG). The session isn't
  deleted any more, so nothing has to remove it. Say that it was written for the earlier agent. It goes only with the
  other undelivered messages, when a terminal agent takes over from a chat.
- When a new chat has no process after a failed or unclear start, it can't be opened, and the supervisor holds the
  undelivered messages in memory. The next Restart or Replace with a chat brings them back. Say so in the message. Don't
  build a view for it.
- The reason that the host gives when it detaches a viewer says that the agent was replaced, not that the session was
  restarted.
- If the start failed and the old record is back, the old view and draft come back.

**Typing in a tab that is still opening.** A Replace doesn't discard it any more, whether the user or a marked row
starts it (R-8E0C9). `Work::Replace` no longer counts in `Work::ends_session` (`operations.rs`). Remove
`record_pending_replacement` in the launcher with its calls, the one in `launcher/launch/wake.rs`, and the callback of
`settings::ask_claude_consent` if nothing else needs it. Stop, Delete and Stop and suspend keep counting. One of
Farhelm's own questions on screen when the text would be sent still discards it, Replace's included, as for Restart.

Keep the prompt box read-only while a Replace the user started is running, as today (R-DEXZZ). Unlock it on success,
failure and the late signal. The old reason, that the session is going away, no longer holds, but a message typed for
the old agent would otherwise go to the new one.

`selection`, `delete_notice` and `delete::record_removal` have no part in Replace any more. Neither does the move to the
new session. An answer that arrives after the user moved on changes nothing on screen.

**When the app didn't start it.** An agent may have asked for the Replace, the answer may have been lost, or the helm
may have been restarted while one was running. This app and its helm then see only the list and the stream. Everything
under "What is shown", and what the helm remembers about the agent, must work from those alone. An app and its helm are
always the same build, so their versions can't differ.

### 5. `farhelm agent replace`

- It prints the session's ID on stdout, which is the one it was given. Agents were taught to read that and to go on with
  it (R-ZZXEG). The line on stderr says that the session now has a new agent and keeps its ID, and not to delete it.
- The card says what stops, that the conversation ends and that the tabs stay. The draft is mentioned only if it would
  be lost. Showing the whole new launch stays, and so do all refusals before the card.
- `--stop-if-running` is about the agent only.
- Failures say whether the old agent was stopped and, if so, whether `farhelm agent restart` can bring it back. When it
  isn't known whether the new agent started, they say so. The bell gets an entry whenever the old agent was or may have
  been stopped and the new one isn't confirmed: `Stopped`, `Restored`, `NotRestored`, `Unclear`, `RunningUnsaved`,
  `TaskFailed` and a lost reply. The asking agent may no longer be listening. `Refused`, `Published` and a success add
  none.
- After a lost reply the advice is to stop, whatever the list shows, and to tell the user what is listed. A changed
  agent ID only says that somebody's Replace got as far as recording its launch. It doesn't say that the new agent
  started. Never advise another Replace or a Delete. That goes for the manual and for the command's own message
  (`AGENT_REPLACE_UNKNOWN_REMEDY`).

**Agents that still follow the old manual.** A resumed conversation can hold it. After a lost reply it says: the
replacement finished only if the old ID is gone and another is listed, otherwise stop, tell the user, and neither retry
nor delete. The old ID is still listed now, so such an agent stops and reports. That is safe. Only `v0.49.0-rc.8` has
been released with this command so far. Check again which releases have it. The danger is another sentence in it: "If a
replacement started, do not run replace again. Check farhelm agent sessions and use farhelm agent delete on the old id
only if it's still there." From now on it is always there, also after a clean success, and deleting it removes the new
agent and the user's tabs. With a standing permission nobody is asked.

The maintainer decided on 2027-01-01 to correct the text and not to refuse such a Delete.
[#7609](https://github.com/scode/farhelm/pull/7609/changes) has done that for the manual: it says to delete the old
session only if the command's own message says to. Make sure that no message of the new Replace says so. An agent that
learned the old text from `v0.49.0-rc.8` and still goes by it is an accepted risk. R-ZZXEG doesn't have that exception
yet, so add it. The line on stderr is what warns such an agent.

Test a clean success, one that couldn't be saved, each failure and a lost reply, each followed by what the manual and
the command's own message say, also with a standing permission.

### 6. Delete what is left

After the switch nothing calls these: `CreateSession.agent_replace` and `bulk_replace`, `DeleteSession.bulk_replace`,
`DeleteReplacedSession`, `AgentReplacementRetained`, `DeleteMode::AgentReplace`, `ReplacementExists`,
`inherit_viewer_state` and `original_state`, `SessionReplaceReply`'s cleanup fields, and the code for a retained
replacement. Confirm each with a search, and go by what the compiler reports as unused, not by this list. Keep a check
that Delete still uses. `check_bulk_replace` is the old Replace's wrapper and goes too. The new one calls
`check_bulk_source` through `recheck_bulk_replace`, which stays, without the target that only the old one passes. A
private helper whose last caller goes in the third PR can go there, since every PR has to pass Clippy. `with.intent_key`
is refused from the switch on, as `with.github_checkout` is. Ignoring it would look like a protection that isn't there.

### 7. Restart, where it should match

- **Unknown sessions.** Restart refuses most sessions whose agent Farhelm can't judge. A launch that was never confirmed
  and left no terminal can be restarted without a question today. Keep that, and list the cases that would newly ask.
  This isn't a small change. Milestone 5 ends such an agent in `stop_lost_agent`, which takes a `ReplaceRequest` and
  returns something only Replace's start accepts, and it throws a chat's history away, which Restart carries on. Look at
  it last, in a PR of its own. Do it only if Restart can use that stop by passing its own consent, without a second way
  of stopping, without changing which conversation is resumed, and with the history read as now or its loss named in the
  question (R-BQ832). It stays refused where another agent's launch was found, because there is nothing of its own to
  continue (R-6BT3F). Otherwise leave it out, keep today's refusal and say so in the report. The maintainer asked for it
  only if it is easy.
- **"Stopped by user."** A chat shows it after a failed start, as a terminal does.
- **Failed starts.** Restart's message says that the old agent was stopped.
- Restart's refusal over another agent's launch says that Replace removes the session and its history
  (`other_agent_restart_refusal`). That is wrong from the switch on, so it changes in that PR.

### Tests

Move the tests of the old Replace to the new one where they check something that still holds, and delete the others with
a word in the PR on why. Follow `.agents/test-authoring.md`. Cover at least, besides what milestone 5 tests in the
supervisor:

- through the helm with a real host: each combination of terminal and chat, with a tab running a program, a group, a pin
  and a mute, from the app's route and from `farhelm agent replace`;
- the old agent waiting on an approval, on a new environment and on a link when the user replaces it: nothing hangs, the
  cards go, and the new agent's first request is shown;
- a request of the old agent that was queued behind the Replace, and a card of a third agent for Stop, Restart, Delete
  and Replace that is allowed after it: all refused. The same for each of the app's own questions that was open when an
  agent replaced the session's agent, and for a marked row waiting its turn;
- a click that agreed to stop a working agent, where the host can't judge the session's agent: refused, asked at the
  next click, then replaced. The same with confirmations skipped, and with another agent there by then;
- a session that reads ended while an agent of an earlier launch still runs: replaced without a question, and that agent
  is gone. The same with an agent of its own launch whose runtime was lost. With another agent's later launch it needs
  the second answer;
- an agent's Replace card that waits while the target is restarted: Allow goes ahead. A Stop card that couldn't describe
  its target, allowed after a Replace: it stops what runs;
- a late reply to a Rename that names the replaced agent: the row keeps showing the new one;
- a chat replaced by a terminal whose start fails and can't be undone: the draft is gone and the message says so. A chat
  with an open tab that isn't on screen, replaced by a terminal: on return the tab attaches to the same shell;
- a session that waits for an answer when its agent is replaced, before and after the phone was told: the old alert
  goes, and a wait of the new agent is told anew;
- a Replace while agents are asked to report when blocked: the new agent gets the instruction;
- Replace with open in the launcher, or waiting, while another agent takes over: Launch needs a new press;
- a marked terminal whose first conversation report arrives during the stop: not replaced, and Restart is offered;
- a working agent replaced with the same settings, and a failed chat likewise, while the new agent still reads unknown:
  the row shows neither the old work nor the old failure;
- a stale Delete while the new agent has a card waiting: the card can still be answered;
- the new agent's first request, sent before its entry is published: accepted as its own;
- a Create that is retried while a Replace fails and is undone: nothing of the new agent reaches the app;
- a view that attaches before the list changes, and after;
- a Rename while a Replace is still running after the 20 seconds: the prompt box stays locked;
- Replace with on a session that the launch history already has, twice on the same one, on one older than its newest
  100, and in a history ordered by time: the launcher remembers the choice, and a plain or an agent's Replace changes
  nothing there;
- a helm that restarts during a Replace: the old agent's blocked mark goes, and one that the new agent set stays;
- a failed chat that can't be identified: refused without the second answer, replaced with it, and refused if the host
  can identify it by then or it has recovered;
- each row of the table in section 1, from the app's route and from `farhelm agent replace`, by its value and its text;
- a row whose launch number the helm only guessed;
- a command typed into a tab that is still opening, then a Replace, a Replace with that waits for a setting, and a
  marked one: it is sent once to that tab's shell. `terminal/set/tests/ending.rs` checks the opposite today. Turn its
  Replace cases around and keep those for Stop, Delete and an open question;
- an upload, a paste and a recording that finish after the agent changed, in a terminal and a chat;
- the old agent's blocked mark and a late notify of it, and one the new agent sets at once;
- the new agent's first `notify`, sent while the list still shows the old agent, followed by such a list: the mark and
  the alert stay;
- two agents that replace each other at once: neither hangs;
- a retry key used by the old agent, the same after an update, and by the new one;
- a Replace that succeeds and one that fails after the app stopped waiting: the lock and the line go, and a failure is
  in the bell;
- the app: the draft and the selection stay, nothing of the old transcript is left, a chat that becomes a terminal and
  the reverse, a failed start that brings the old view back, and all of it once more when an agent started the Replace;
- what is asked, with confirmations on and skipped, for an idle, working, ended, failed and unknown agent, with tabs and
  a draft;
- bulk: a mix of restarts and replacements with one refusal;
- a second Replace of the same row as it was shown before the first: refused;
- the sizes of messages and lists with the new field, where a limit applies.

Look at the result in the real app before the switch is called done (the devbuild and screenshot tests, as far as they
run unattended).

### PRs

Five, in this order. Callers stay on the old operation until the third.

1. **Let Restart say what it did.** Section 7's second and third points. Small, visible, and independent of the rest.
2. **Prepare the switch.** Sections 1 and 2, and from 3 and 4 what does nothing while no agent is replaced in place: the
   agent ID in listings, requests, keys, cards, the blocked mark and the app's open questions, and the app following it.
3. **Keep the session when its agent is replaced.** The switch: sections 3, 4 and 5 for all callers, the texts, the
   manual, the rules and the changelog fragment. Type `feat`.
4. **Remove the old Replace.** Section 6.
5. **Let Restart ask when it can't tell.** Section 7's first point, if it is easy.

If the third is too large to review, move more of its preparation into the second. Don't switch callers one by one. No
release may be cut between the third and the fourth. Say so in the report and in the PR descriptions.

### When to stop and think

Run the scope reassessment before adding a second way to tell the app about a replacement, a new kind of lock, a new
stored format in the helm beyond the two that this plan names (the blocked mark's agent and the launch history's
entries), or a fallback to the old Replace. If a caller can't move without changing what milestone 5's function does to
the old agent in a way that section 1 doesn't name, that's a change to the supervisor's operation and needs its tests
extended first.

## Requirement sources

- **The maintainer's request**, for the effort: "Replace should replace the agent, but that doesn't mean we should be
  killing all the other terminals. It's supposed to be like restart, except the agent is replaced." The decisions marked
  as settled are in the brief with their dates.
- **The repository:** the rules under "Spec compliance", and `AGENTS.md`, "Code rules".
- **The planner's choices** are everything else in the outline. Challenge them if they get in the way.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory). Never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/keep-session-on-replace`. After claiming the plan, run
`cargo xtask records path plan/keep-session-on-replace` from the checkout root and use `log.md` in the directory it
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
Bookmarks are `plan/keep-session-on-replace/<nn>-<short-name>`. Correct a PR by restructuring it, not by stacking a
correction on top, including PRs that an earlier run built. PRs stay drafts. Never mark one ready and never merge.
Follow `AGENTS.md` for commit messages and validation. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`.

Leave `efforts/replace-agent-in-place.md` to plan review entirely: its `Status:`, direction, decisions, findings, open
questions, any `## Review of keep-session-on-replace` section, and new TODOs for the effort.

### Review gate

Before a PR is finished, have it reviewed by two fresh-context agents that don't see each other's findings: one Opus at
high effort and one `gpt-6.3-astra` at high effort. These models and efforts are demands, and every PR needs both. Retry
one that can't be reached. Never substitute another model or deliver without both. If one stays unreachable, treat it as
an operational failure or a block, as `plans/.agents/executing.md` says. Give each the checkout root, the commit range,
this file's path, a findings file of its own, the full text of `.agents/test-authoring.md` pasted into the prompt, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Go through each way to start a Replace (row,
> header, interrupted card, Replace with, the marked bar, an agent) and each of the four combinations of terminal and
> chat. Try to make Farhelm give the new agent something meant for the old one (an approval, a queued request, a waiting
> card, a retry key, a draft or message that should be gone), lose a draft or message without saying so, stop work
> nobody agreed to stop, hang on a card, leave a lock or waiting line behind, move the user away from the session, or
> tell a user or an agent the wrong thing about what was stopped. Consider a Replace that the app didn't start, a
> question that was open at the time, a late answer, a late upload, a lost connection, and an agent that follows the old
> manual. Create and, outside what the plan names, Restart, Stop and Delete must behave as before. Check every changed
> or deleted test for lost coverage. Apply the whole of `.agents/test-authoring.md`, supplied here verbatim, to the
> tests. Report findings to the named file, most severe first, with the file, the quoted code, what is wrong, and the
> smallest fix. Edit nothing and touch no version-control state.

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

- the status file is `farhelm-plan-keep-session-on-replace-watchdog.json` in the parent directory of the executing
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
warnings as errors on the crates it touches, and the existing tests of Replace, Restart, Create, Delete, approvals and
the chat view. Run the whole test suites of the supervisor, the helm and the app and the end-to-end suite once on the
finished stack, through `python3 scripts/record-test-run.py`, and inspect the output for `SKIPPED`. Also run
`python -B scripts/check-test-sleeps.py` when tests change, `python3 -B scripts/spec-for check`,
`python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format` for the fragment, and
`dprint check` on the changed files. The third PR changes what users and agents read, so the user-facing text review
runs before delivery (`.agents/user-facing-text-review.md`). No real vendor turns are needed.

### Done

The plan is done when every PR exists as an open draft and has passed its review gate, the TODO entry is gone, and the
latest `## Decisions` entry, if any, is satisfied. Then close per `plans/.agents/executing.md`, "Executing one plan",
steps 11 and 12. In the report, say what was tried in the real app and what only in tests, which differences from the
old Replace users will notice, what became of each commit in section 0's list, what going back to an older version means
for a session whose agent was replaced, and what is left of the effort. Recommend whether it can be closed.

## Effort

`efforts/replace-agent-in-place.md`

## Spec compliance

A spec-compliance review checked the draft against the whole rule tree on 2027-01-02, and a second one the draft brought
in line with what had landed and with the maintainer's answer. The lists below join their results. Of the second one's
corrections, the launcher's history, the leftover agents, the phone's alerts and the agent's ID in requests were
reviewed once more. The others were checked against the rules they cite. The execution-time review runs once on the
whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11), and `.agents/spec-compliance-review.md`,
"Repeating a review", decides whether any of it is repeated. A rule change that isn't listed here and needs the
maintainer is a block.

Route the work by what it touches, not by this list. Besides the files that the outline names, it reaches the app's
session pane, launcher, terminal, voice and notices code, and the helm's `launches`, `store` and `notices`.

### Must honor

- Launching: R-QK6P5, R-P1BHA, R-2RVX3, R-8885F, R-GR8HA, R-GX1XF, R-FEC0R, R-JRBR8, R-ZTZX0, R-0S4WZ, R-DA72H, R-TN5FC,
  R-YA7TT, R-1QBY8, R-V6G9Y, R-Y0FQK, R-T8V44, R-XAMK5, R-8P0EV, R-TGTSF, R-EY9J7, R-VR614, R-6PA0Z, R-397JH, R-2ZPSB,
  R-ZAP3G, R-0N5E1, R-FYFY9, R-HPYP7, R-DMGBE.
- The marked bar: R-3V5KZ, R-QJK5S, R-T6SEX, R-E517W, R-X4PSX, R-Q4DVY, R-87FAP, R-YRP81, R-7VQSH, R-J664B.
- Guards and the session: R-12H9H, R-08Z5Q, R-A4QZ1, R-T55JR, R-NJQ00, R-6BR2C, R-SKATX, R-NNPK9, R-ADKGZ, R-J2SY6 (the
  key that created the session stays reserved), R-2DHS2, R-CAKMB, R-TNJT3, R-QH4C2, R-VZ9N7, R-R5MY8.
- View, focus and the app's state: R-GG433, R-5H8MK, R-SXBM3, R-9V7NV, R-EKCCH, R-4NHYT, R-V608W, R-XTSRJ, R-51X61,
  R-3J7J9, R-2P4J5, R-MC1DX, R-1S9PD, R-P8XKC, R-DBDAA, R-GF2M4, R-YNKQ8, R-4PAGG, R-M8STH, R-DJG9G, R-84SW3, R-ZQ9X6,
  R-SH3DN, R-W8CDF, R-Z6GFB, R-GB343, R-EDBS2, R-PGWZB, R-ZQQ17, R-4VRJV, R-B9RH8, R-S0XCJ, R-AVZ5E, R-X9EF2.
- Across the product: R-S6GA7, R-CWTPV, R-Y8JWQ, R-48XTJ, R-PKF9T, R-JF35D, R-4DGJ9, R-F64VS, R-0GZCQ, R-VVQ91, R-KJ5VF,
  R-DCCV6.

- R-NY78N: recent setups stay disabled in Replace with.
- R-2AHS7, R-ZHVGQ: stop only work that somebody agreed to stop. Check again at the stop. (PR 5 may change R-ZHVGQ.)
- R-D5TWK, R-KA324: a Codex goal and an unverified thread are never waived.
- R-4ANQM, R-4MQ7F: status decides what is asked.
- R-1B2H0, R-C5FE4, R-2S4A6: what Restart is offered for and may change.
- R-P951M: a replacement starts without observed YOLO.
- R-KFV1D, R-3N5WK: the blocked mark is the helm's, and survives a helm restart.
- R-W0R12: nothing is replaced unless somebody asked.
- R-92RSQ, R-C6P0Z: sessions from before launch kinds.
- R-6BT3F: Replace works where another agent's later launch was found, and Restart stays refused there.
- R-HECB1, R-7H7DZ, R-5V0X2, R-Y8JWQ, R-DEZFA: version bumps, no shims.
- R-W79B6: no further loss of data without asking.
- R-91B8Y, R-TMNM3, R-XEDC6, R-WYGMZ: what a teardown reaches.
- R-QQ90R, R-AR0S4: the checkout and attachments belong to the session.
- R-MQYER: the agent's ID changing owes a hint.
- R-6T2HM, R-C0AHZ, R-5P8S9, R-E8RX5, R-VE4WN, R-8G7M0, R-VYRDE: what milestone 5's operation promises (terminology edit
  only).
- R-ACCKR: undelivered messages are kept from chat to chat and never sent by themselves.

- R-DDMCR, R-2S0ZX, R-7WX44, R-NEB0H: session notifications and their limits.
- R-A2BX8, R-V6CP2, R-TR19B, R-DZJJT: what running agents were taught, self-targets and the target of an approval.
- R-76E2N: the supervisor never gates typing on status.
- R-CYFE7, R-DT3YT, R-2TZ5M, R-2ZREY, R-DRQ71, R-GYPW2: answers act on what was shown, without a generic mechanism.
- R-QGTVP, R-37E83: an upload or a recording that wasn't inserted is kept and said.
- Acting on sessions: R-NP5JC, R-99JCN (Rename compares the title), R-B9YFG, R-C5WEG, R-WEFWM, R-9W2C0, R-BTSG5,
  R-MBYYR, R-DSG87, R-YKTKW.
- Environments: R-CH25D, R-2YMN1, R-E9HP7, R-J2P84 and R-6Y7V6 (a user's Replace still ends the wait, and a later
  failure still reaches the bell), R-P0J9P, R-9EWET, R-24Q9F, R-J23JK.
- Launch flags and prompts: R-NSDWM, R-CJ1T5, R-2Q33Z, R-1K3Z6.
- Approvals: R-RS4TZ, R-6QGPK, R-050NV, R-PSRNR, R-YB868, R-3C414, R-RNE2D (link cards hold no lock and still have to
  go), R-HFCDH (the command may be dead while its card lives), R-M5C5G, R-PQBQ7, R-AWCHE, R-HMFAM, R-8C1PK, R-KWDGS,
  R-H87KX, R-CPAAY (what the exception for a Stop card rests on).
- Alerts on the phone end with what they report: R-JGNN8, R-5M4P1, R-EQPCR, R-2PWDY.
- The launcher's history: R-V8Z0H, R-SDCQG, R-S3MJX.
- The approval table: R-XC261, R-6CE4M, R-W22M9, R-2RM4X, R-DCZBK, R-VRPSF, R-P9FQE, R-GYDYA.
- The relay: R-7MK1E, R-MZC01, R-XMMNT, R-AHEN3, R-Z74K5, R-MBTTZ and R-56C4C (to an agent, `Unclear` and `TaskFailed`
  are unknown outcomes, never plain failures), R-KC3RE, R-QYJS7, R-MT5QX, R-QDESX, R-6DFVM.
- The reply tag: R-AG9QY. `Replaced` stays, so a CLI can't mistake another reply for it.
- The helm's sessions: R-85V5V, R-TD4PH, R-MGFDA (before stopping, with the current hello), R-C5P91, R-2ET33, R-P845M,
  R-VG5KV, R-9J13N, R-CP674, R-VZZNA, R-3FF5Q, R-K9Q1A.
- The session list: R-BW23J, R-W8FW7 (rows cached before the new field), R-TA3J8, R-MXQDN, R-WS4A4, R-QFDQ8, R-8776G.
- Busy hosts: R-V1P6N, R-R9RPJ. `replace_agent` waits for a slot where Restart refuses at once. The handler must not
  hold up the connection's read loop meanwhile. Waiting is allowed.

- R-S6GA7, R-CWTPV: an accepted Replace finishes without its client.
- R-PKF9T, R-KT45S, R-BN9KY: one owning helm. A host's word counts for that host only.
- R-Y8JWQ, R-BHMV9, R-GHG95, R-62WE3, R-5ED51: bump the protocol in each PR that changes what was sent before.
- R-48XTJ: no per-harness branch in shared code.
- R-7NVTN: no new start-up sweep or lock between processes.
- R-0GZCQ, R-KJ5VF: a concrete error for every outcome, and one shared state for every way to start a Replace.
- R-DCCV6: no extra recovery when the database can't save an undo.
- R-JF35D: every rule naming `--stop-if-running` or `farhelm agent replace` changes together.
- R-0S4WZ, R-4VQPH, R-MWNX1: a Replace with that the user filled in teaches the launcher, and nothing else does.
- R-Q543M, R-JQWJZ, R-CDEEH, R-0HJQN, R-D11RG: one resolved launch, never argv from an agent, trust checked at the
  start, the shared size limit.
- R-CVRP0: Restart's own refusal kind stays Restart's.
- R-36NEP: only a Restart sets the settling flag.
- R-PSX9S: `replaced` stays the code for a displaced viewer.
- R-MG4R6, R-6A50T: snapshot before live events. The Restart line stays Restart's.
- R-TM18F, R-C8037: the agent's ID is never part of a session ID.
- R-P932B, R-GAA80, R-MCNT4, R-PZPBN: exact IDs in listings and stderr that may fail.
- R-66XZH, R-57NB0, R-AY60M and `crates/terminal-host/SPEC.md`: no change to the terminal host.
- R-392EN, R-WZ9QD, R-56NCB: the launcher's folder checks, prompt and wrapper prefill.

### Must change

Each edit is a step in the PR whose code makes the old text false. Mostly that is the third. R-KZ016 and R-ZKTPS go with
the first. The agent's ID in lists, keys, cards and marks goes with the second: the new rules for the protocol, R-XYRYT,
R-76B1T, R-FK4GN, R-RMDS0, R-M52H9, R-13P8M, R-F8MVJ, R-PR742, R-DGZFS, R-EY962, the rules on blocked and waiting alerts
(R-PZ5XH, R-30P76, R-898F6, R-7GK73, R-KXXRN, R-AQNXK, R-JT5RA) and, for the actions that carry the agent, R-9BG71 and
R-G7ACS. No rule names a removed type after the fourth.

**Confirmed by the maintainer on 2027-01-02:** that an approval doesn't reach an agent that took the other one's place,
with the exception for a Stop card that couldn't describe its target. This is R-1K60C, the new rule in
`CONTRACT/agent-cli-approvals.md`, R-YART0, R-QK3AE and the part of R-6P0SX about cards. The maintainer decided the
behavior, not the wording. It narrows what was confirmed on 2026-12-24 and 2026-12-27 (R-1K60C), so the history entry
names those too.

Everything else carries out what the brief lists under "What was decided" or keeps what is true today, and needs no
further answer. Nothing below changes what the maintainer confirmed on 2026-12-13 about leftover runs (R-9BG71).

The texts can be pasted. Where only a part is given, the rest of the rule stays. Besides:

- Mint IDs for the new rules with the usual tool. They are marked "New rule".
- "In-place Replace" becomes "Replace" wherever a rule says it. Search the spec tree for it when done, also across line
  ends. It is in the contracts of the terminal host and of the supervisor's store, chats, launches, hosts and service.
- Retire the IDs of removed rules in their module's history: R-GBQAC, R-5PSB5, R-4NS6X, R-FG7RX, R-1WES3 and R-APG16.
- Add one dated entry to `spec-lore/HISTORY.md` for the product rules. It names what it supersedes: the decisions of
  2026-12-24, 2026-12-26 and 2026-12-28 on asking because of tabs, drafts and recovery text, those of 2026-12-29 and
  2026-12-31 on two sessions after a Replace, and the one of 2026-11-21 on R-V4P1S. The modules' histories get theirs.
- Tests named in `enforced_by` that check the second session go or get new names, and the rules follow.
- Two titles change that other files may quote, R-5ET5A and R-2PHC8. Run `python3 scripts/check-agents-md.py`.

#### `CONTRACT/agent-cli-core.md`: R-1K60C (confirmed 2027-01-02)

- Current: "Approval covers even a new run while waiting and requires the same target connection"
- New: "Approval covers even a new run of the same agent while waiting, but not another agent that replaced it, unless
  the card couldn't describe its target in time (new rule in `agent-cli-approvals.md`), and requires the same target
  connection"
- Detail, current: "Approval covers the session, including a new main program started while the card waits."
- Detail, new: "Approval covers the session's agent, including a new run of it started while the card waits. If the
  agent was replaced meanwhile, Stop is refused. A card that couldn't describe its target in time (R-CPAAY) has no agent
  to compare, so its Stop goes ahead."

#### What an open view shows when another agent takes over (two new rules)

- `CONTRACT/session-view.md`, beside R-H7K1G: "When another agent takes over a session, its main view starts afresh,
  whoever replaced it. Nothing of the old transcript or screen, its forms, interrupted actions, folds or reading
  position stays. Tabs, layout and focus stay. Between chats the draft with its attachments stays, and so do the
  messages the old agent didn't get or may not have got. If the new agent definitely failed to start and the old record
  is back, the old view and draft come back."
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`: "A different agent ID on the session's row or stream means
  another agent, not a Restart. Follow it from the list and the stream alone, since an agent may have started it or the
  answer may have been lost. Settle the app's own copies of messages against the new snapshot and never send them."

#### `CONTRACT/sessions-lifecycle.md`

**R-FHFW5**

- Current summary: "Replace creates a new session (new id, fresh conversation) with the same host, directory and title,
  then deletes the source, including its temporary prompt attachments (R-A24HN)."
- New summary: "Replace stops the session's agent and starts another with a fresh conversation in the same session. The
  session keeps its ID, host, directory, title, tabs, group, pin, mute, attachments, tunnels and unsent draft. The old
  transcript or screen goes, and a notification gives the old conversation's ID if Farhelm knows it. Only a chat that
  becomes a terminal agent loses its draft and undelivered messages, unless the new agent definitely failed to start and
  the old chat is back."
- Detail: attachments survive Stop, Restart and Replace. Restart keeps the conversation too. Replace with can change the
  title.

**R-5ET5A**

- Current summary: "Replace creates before it deletes, so a failed create leaves the source untouched. If the following
  removal fails, the reply (for the app past the reply deadline, the notice in the notices bell) says that the new
  session started and that the original was not removed or may still exist. The user resolves it by hand (accepted gap
  in detail). The app's message shows no session ID and the helm logs both. An agent's reply names both full IDs. An
  agent's Replace that leaves or may leave both sessions also adds a notice without IDs even on a timely reply. A source
  already gone by then counts as removed."
- New summary: "Replace stops the old agent before it starts the new one. A refusal before the stop leaves the session's
  agent and tabs alone. If the new agent definitely failed to start, Farhelm puts the old agent's record back where it
  can. Every failure says what is known: whether the old agent was stopped, or that this can't be told, and whether
  Restart is offered where that is known. If Farhelm can't tell whether the new agent started, it says so and keeps the
  session with the new agent."
- Retitle to "Stop first, then start". Detail: both agents never run at once. The swap counts once the start is
  confirmed, even if the agent then fails. Running but not saved, and a later step that failed, are reported as such. An
  agent gets the same facts, and the bell tells the user whenever an agent's Replace stopped the old agent without a
  confirmed new one. If the answer is lost, say that the agent may already have been replaced and to check when the host
  returns. The accepted gap about both sessions goes.

**R-VXX1F**

- Current: "starting an equivalent session on a different harness or effort" New: "continuing in the same session with a
  different harness or effort"

**R-FZD2N**

- Current summary: "Replace with creates then deletes the source under exactly Replace's contract and failure reporting,
  and is offered wherever Clone and Replace are."
- New summary: "Replace with is a Replace under exactly its contract and failure reporting, and is offered wherever
  Clone and Replace are."
- Detail: drop what it says about a failed create and a failed removal.

**R-KAVJ2**

- Current: "Launching either creates, or creates then deletes the source" New: "Launching creates a session, or for
  Replace with replaces the source's agent"

**R-2PHC8**

- Current summary: "Replace with's launch button confirms the delete. Warn before it strands an unsent draft or recovery
  text (R-WP6AH), even after the agent has ended. While the source's program or any tab is alive the form shows
  Replace's warning. Even with neither alive, if Restart can resume the conversation the form warns that replacing
  removes the session's link to it in Farhelm. Launch carries the precondition shown at the click (accepted same-text
  failed-run gap and pre-create check gap in detail). An open inline YOLO or hook-setup confirmation pins its captured
  non-ended direct-agent failed run across non-ended Error refreshes (live non-failed-run warning updates in detail)."
- New summary: "Replace with's launch button confirms the Replace. While the source's agent is or may be alive, the form
  says that it is stopped. If Restart can resume the conversation, the form warns that the session loses its link to it.
  If the agent chosen in the form turns a chat into a terminal, it warns that the draft and undelivered messages go
  (R-WP6AH), even after the agent ended. Launch carries the state shown at the click (accepted same-text failed-run gap
  in detail). An open inline YOLO or hook-setup confirmation pins its failed run."
- Retitle to "Replace with's launch button confirms the Replace". Detail: drop tabs, the known gap about both sessions
  and everything about refusing before the create as well as at the removal. The draft warning follows the agent type
  chosen in the form. The answer that ends an agent Farhelm can't judge is given only if the form said so. Keep the
  failed-run pinning and its accepted gap. Add: "If another agent takes over the session while the form is open or waits
  behind its notice, close any question in it, say so beside the launch button, and require a press made after that was
  on screen. The accepted gap covers only newer runs of the same agent."

**R-DEXZZ**

- Current: "The host could still remove the source session (R-0HQSX)." New: "The host could still replace the agent, and
  a message typed for the old one would reach the new one (R-0HQSX)."
- Current: "Even if the user dismisses Replace's waiting line, keep the box read-only with that note until the line
  would otherwise clear (R-FYHV7)." New: "Even if the user dismisses Replace's waiting line, or another action's line
  takes its place, keep the box read-only with that note until the Replace succeeds, its late notice arrives, the
  session is gone or the window resets. Until then a second Replace of the session is refused."
- The lock itself stays.

**R-FYHV7**

- Current: "Farhelm always saves Delete and Replace cleanup notices there too." New: "Farhelm always saves Delete
  cleanup notices there too."
- Current: "Delete and Replace cleanup notices, such as a checkout left behind" New: "Delete cleanup notices, such as a
  checkout left behind"
- Add: an agent's Replace that stopped the old agent without a confirmed new one is saved there too, even if the reply
  came in time (R-5ET5A).
- Add to the detail: "Another action's line doesn't settle a waiting Replace (R-DEXZZ)."
- Current: "If the user repeats an outstanding action, the first result" New: "If the user repeats an outstanding action
  other than Replace, the first result"

**R-RZT7J**

- Current: "during a Stop or Restart" New: "during a Stop, Restart or Replace, whoever started it,"

**R-WPQ75**

- Current summary: "A completed Replace the user started opens its replacement only if the source is still selected;
  otherwise the user stays where they are."
- New summary: "A Replace never opens, closes or switches a session. If the session is open it stays open with the new
  agent, whoever replaced it, and focus stays where it was."
- Detail: an answer that arrives after the user moved on changes nothing on screen except the row.

**R-CBH9A**

- Current summary: "Restart and an agent exiting on its own leave tabs running; tabs can be opened after Stop, and
  another Stop closes them too."
- New summary: "Restart, Replace and an agent exiting on its own leave tabs running; tabs can be opened after Stop, and
  another Stop closes them too."
- Retitle to "Tabs outlive Restart, Replace and an agent's own exit". Detail: Stop and Delete end tabs. Replace no
  longer does.

**R-4WWSV**

- Current: "A refusal keeps its ordinary explanation, including partial failure of the source's removal." New: "A
  refusal keeps its ordinary explanation, including whether the old agent was stopped (R-5ET5A)."

#### `CONTRACT/launcher-flow.md`

**R-T99SW**

- Current summary: "Replace and Replace with started in the app open the replacement only while their source remains
  selected; Restart with never navigates."
- New summary: "Replace, Replace with and Restart with never navigate. The session stays open if it was open."

**R-1ZYR9**

- Current: "If a completed environment launch or a partial Replace with confirms creation without identifying the new
  session" New: "If a completed environment launch confirms creation without identifying the new session"

#### `CONTRACT/session-view.md`

**R-H7K1G**

- Current summary: "A Replace started in the app selects its replacement if its source is still selected when it
  finishes; closing a terminal tab is not a session removal."
- New summary: "Replacing the open session's agent, whether the user or an agent did it, leaves that session open and
  its focus alone; neither that nor closing a terminal tab is a session removal."
- Detail: delete what it says about counting as a deletion elsewhere.

**R-3VXG8**

- Current: "Replace still asks for open terminal tabs, an unreliable last status or loss of an unsent draft or recovery
  text (R-WP6AH)." New: "Replace still asks when Farhelm can't tell whether the agent is running."
- The detail says the same and changes the same way.

**R-M95F6**

- Current: "row clicks, quick switching, creation, replacement and automatic selection record visits" New: "row clicks,
  quick switching, creation and automatic selection record visits"

#### `CONTRACT/checkouts.md`

**R-J31VM**

- Current: "the replacement keeps working in it" New: "the new agent keeps working in it"
- The detail changes the same way.

#### `CONTRACT/keyboard-focus.md`

**R-V4P1S**

- Current: "a Replace started in the app whose source is still selected selects its replacement (still moving no focus),
  and that" New: "that"
- Detail: "Two exceptions" becomes one. Drop the Replace exception and its reason. Delete the test
  `a_replace_after_the_user_moved_on_opens_its_replacement_without_focus`. This supersedes the decision of 2026-11-21.

**R-8E0C9**, detail. The summary stays.

- Current: "starts a Stop, Delete or Replace of this session in this window." New: "starts a Stop or Delete of this
  session in this window."
- Current: "Replace with starts when a press of Launch is accepted, also while it waits for a setting, and even if the
  user then takes it back." New: (remove)
- Current: "A Stop, Delete or Replace that an agent asked for doesn't discard" New: "A Stop or Delete that an agent
  asked for doesn't discard"
- Add: "Restart and Replace keep the tabs, so they don't discard it either."
- Add to the history entry: on 2027-01-02 Replace was among the actions that discard, because it ended the tabs. The
  decision that no command may start in a session the user agreed to end stands. Replace doesn't end it any more.

#### `CONTRACT/destructive-consent.md`

**R-MSEN9**

- Current: "Deleting a session, including through Replace, covers its temporary prompt attachments" New: "Deleting a
  session covers its temporary prompt attachments"
- Current: "so Delete and Replace need no separate warning or recovery offer for them" New: "so Delete needs no separate
  warning or recovery offer for them. Stop, Restart and Replace keep them"
- Add to the summary: "An answer to a question or card about a session's agent applies only to that agent. If it has
  been replaced meanwhile, the answer does nothing to the new one. One exception: a Stop card that couldn't describe its
  target (R-CPAAY)." A tab's Close stays about the tab. What it says about leftover agent runs on Delete or Replace
  stays.

**R-9BG71**

- Current: "(verified no-tabs on Stop/Delete/Replace showing no tabs; same failed run on Stop/Delete/Replace for
  non-ended direct Errors)" New: "(verified no-tabs on Stop/Delete showing no tabs; same failed run on
  Stop/Delete/Replace for non-ended direct Errors; the same agent on Stop, Delete, Restart and Replace from the app, and
  the same launch on Replace; on Replace also that the question said so if Farhelm can't tell whether the session's
  agent is running, which agreeing to stop a working agent doesn't cover)"
- Current: "a Delete or Replace whose prompt said nothing was alive (or that asked nothing, because the session showed
  nothing alive) is refused if the agent or any terminal tab is running;" New: "a Delete whose prompt said nothing was
  alive (or that asked nothing, because the session showed nothing alive) is refused if the agent or any terminal tab is
  running;"
- Current: "a Delete or Replace whose prompt warned only about open terminal tabs is refused if the agent is running
  again;" New: "a Delete whose prompt warned only about open terminal tabs is refused if the agent is running again; a
  Replace is refused if the agent is running and the screen showed it ended, or if it is working and the click didn't
  agree to stop work; a Replace from the app is refused if the session has another agent or launch than the one shown
  (an agent's card is bound to the agent only, see the new rule in `CONTRACT/agent-cli-approvals.md`); a Replace whose
  question didn't say that Farhelm can't tell whether the agent is running is refused before anything stops if the host
  can't tell either; a Stop, Delete, Restart or Restart with is refused if the session has another agent than the one
  shown (for an agent's card see the new rule in `CONTRACT/agent-cli-approvals.md`);"
- Current: "When the request may stop the agent, the session's own main terminal not answering doesn't refuse it" New:
  "When a Delete may stop the agent, or a Replace may end one that Farhelm can't judge, the session's own main terminal
  not answering doesn't refuse it"
- Current: "except the session's own main terminal when the request may stop the agent" New: "except the session's own
  main terminal when a Delete may stop the agent or a Replace may end one that Farhelm can't judge"
- Add after "An unconditional Delete follows R-JTD92.": "So does a Replace that may end an agent Farhelm can't judge,
  for agents' hosts only (R-FWBYQ)."
- Current: "With Skip session confirmations on, Stop can end work that began after the click." New: "With Skip session
  confirmations on, Stop can end work that the same agent began after the click."
- Current: "A Delete or Replace that showed no open terminal tabs must refuse before teardown" New: "A Delete that
  showed no open terminal tabs must refuse before teardown"
- Current: "This includes Replace with and applies to individual and bulk actions and when confirmations are skipped."
  New: "This applies to individual and bulk actions and when confirmations are skipped."
- Current: "if the displayed run has changed or cannot be identified, refuse before teardown (the same run having since
  ended still matches)." New: "if the displayed run has changed or cannot be identified, refuse before teardown (the
  same run having since ended still matches). One exception: a Replace whose question said that Farhelm can't tell
  whether the agent is running may end a failed run Farhelm can't identify, if the host still can't identify it and the
  launch and agent are the ones shown."
- In the paragraph about a warning that covers all tabs, "Delete or Replace" becomes "Delete" throughout. In the
  exception for Delete and Replace, the guard on open tabs is Delete's alone. What it says about leftover agent runs
  stays. The sentence on a Restart of a session whose status stays unknown doesn't match what Restart does for most of
  them. Correct it if PR 5 lands.

**R-SBZ3E**

- Current: "(Replace's new session may already exist, and Restart may end stray earlier launches before its final check
  or reconnect a working agent it found)" New: "(Restart and Replace may end stray earlier launches before their final
  check, and Restart may reconnect a working agent it found)"
- Current: "A Replace that is refused before it creates anything leaves only the old session (R-2PHC8). One that is
  refused when it removes the old session has already created the new one, and reports both sessions. Restart settles
  stray earlier launches before its final consent check" New: "Restart and Replace settle stray earlier launches before
  their final consent check"
- Add to the detail: "When the host refuses a Replace only because it can't judge the session's agent, the next Replace
  of that session asks the question for it, whatever the row shows and also with session confirmations skipped, until
  the session's agent or launch changes."
- Delete the test `a_delete_failure_after_a_successful_create_explains_cleanup_and_leaves_both_rows`.

**R-7KJS4**

- Current: "Stop, Delete or Replace also closes a tab opened too recently" New: "Stop or Delete also closes a tab opened
  too recently"
- Current: "In a bulk Stop, Delete or Replace, a session" New: "In a bulk Stop or Delete, a session"
- Current: "Stop, Delete or Replace closes the new tab too" New: "Stop or Delete closes the new tab too"
- Current: "not if the user has started a Stop, Delete or Replace of the session in this window" New: "not if the user
  has started a Stop or Delete of the session in this window"
- Current: "If the user starts a Stop, Delete or Replace of this session in this window after pressing New terminal"
  New: "If the user starts a Stop or Delete of this session in this window after pressing New terminal"

**R-CR7XB**

- Current: "Replacing a session with an open terminal tab, an unreliable last status, an unsent draft or recovery text
  (R-WP6AH) still asks." New: "Replacing a session still asks when Farhelm can't tell whether its agent is running
  (cases in detail)."
- Current: "the marked bar's question before any replacement and its exclusion of sessions whose agent may still be
  running (R-HEN3Y), subject to the exceptions below" New: "the marked bar's question before any replacement (R-HEN3Y),
  subject to the exceptions below"
- Current: "a Replace, single or bulk, of a session whose last status is unreliable for any of those reasons, or that
  would close an open terminal tab or strand a retained draft or recovery text (R-WP6AH), including after the agent
  ended;" New: "a Replace, single or bulk, of a session whose last status is unreliable for any of those reasons, or
  whose failed run Farhelm can't identify, or whose last Replace the host refused only for that reason (until its agent
  or launch changes);"
- Current: "Count unsent text and recovery text as defined in R-WP6AH. Attachments alone do not count (R-80P3Q)." New:
  (remove)
- Replace with's form warns about a lost draft whatever the switch says (R-2PHC8, R-HXPNJ).

**R-HXPNJ**

- Current: "the Restart with / Replace with launcher, or the activity" New: "the Restart with / Replace with launcher,
  the question before Replace ends an agent Farhelm can't judge (R-CR7XB), or the activity"

**R-0CP42**

- Current: "Delete and Replace with open terminal tabs or an unreliable last status and Replace when it would lose an
  unsent draft or recovery text (R-WP6AH)." New: "Delete with open terminal tabs, and Delete or Replace when Farhelm
  can't tell whether the agent is running."
- Current: "deleting or replacing a session with open terminal tabs or whose last known status is no longer reliable
  (R-PAD9D, R-CR7XB), replacing a session with a retained draft or recovery text (R-WP6AH) even after exit," New:
  "deleting a session with open terminal tabs (R-PAD9D), deleting or replacing one when Farhelm can't tell whether its
  agent is running (R-CR7XB),"

**R-BTHWQ**

- Current: "Environment Delete and bulk Delete or Replace of any target with open terminal tabs or whose last known
  status is no longer reliable (R-CR7XB) always ask. So does replacing a session with an unsent draft or recovery text
  (R-WP6AH)." New: "Environment Delete, bulk Delete of any target with open terminal tabs, and bulk Delete or Replace of
  any target when Farhelm can't tell whether its agent is running (R-CR7XB) always ask."
- Current: "So does Restart/Replace when it would replace a session with an open terminal tab or whose last known status
  is no longer reliable, or strand a retained draft or recovery text (R-WP6AH) even after exit (R-4B1FS, R-CR7XB)." New:
  "So does Restart/Replace when it would replace a session whose agent Farhelm can't judge (R-4B1FS, R-CR7XB)."

**R-MVW5B**

- Current: "loss of the old session and output on Replace" New: "loss of the old conversation and output on Replace"
- Current: "those whose open tabs will close and, for Restart/Replace, those whose unsent draft or recoverable message
  will be lost (R-WP6AH)." New: "and, for Stop and Delete, those whose open tabs will close."
- Current: "For Restart/Replace, count tabs only in sessions that will be replaced, since a Restart keeps its tabs. Also
  count sessions whose unsent draft or recoverable message the replacement would lose (R-WP6AH)." New: "Restart/Replace
  keeps tabs and drafts, so it counts neither."
- Current: "which open tabs a Replace closes, and whether an agent that may still be running is stopped. Explain that
  each replacement starts fresh and loses the prior session and output." New: "and whether an agent that may still be
  running is stopped. Explain that each replacement starts a fresh conversation in the same session and loses the prior
  one and its output, and that Farhelm skips sessions it can't check for a conversation that could be resumed
  (R-M429Y)."

**R-G7ACS**, detail

- Current: "Tab, failed-run or ended-agent changes need a new answer even if wording matches." New: "Tab, failed-run,
  ended-agent or agent changes (another agent replaced the one shown) need a new answer even if wording matches."
- Current: "follows a newer failed run." New: "follows a newer failed run of the same agent."
- Current: "a session whose listed failed run changes, whose agent runs again, or that can no longer be started leaves
  the question" New: "a session whose listed failed run changes, whose agent runs again or was replaced, or that can no
  longer be started leaves the question"

#### `CONTRACT/helm-connection.md`

**R-XRNS6**

- Current: "launches that retire a session" New: "launches that replace a session's agent"
- Detail, current: "A launch that retires a session is Replace with." New: "A launch that replaces a session's agent is
  Replace with."

#### `CONTRACT/session-list.md`

**R-CH7N8**

- Current: "Separate terminal tabs survive Restart." New: "Separate terminal tabs survive Restart and Replace."
- Current: "Replace closes them (R-CBH9A)" New: "So does Replace (R-CBH9A)"

**R-4B1FS**

- Current: "waives the question unless a replacement would close an open terminal tab, its last known status is no
  longer reliable or an unsent draft or recovery text (R-WP6AH) would be lost. Identify each replacement and what would
  be lost. Keep the exclusions in R-HEN3Y." New: "waives the question unless Farhelm can't tell whether a replaced
  session's agent is still running (R-CR7XB). Identify each replacement and the agents that may still be running
  (R-HEN3Y)."
- Current: "the displayed row's Delete guard (Replace)" New: "the displayed row's agent, launch and consent (Replace)"
- Current: "loses the prior session and output. Skip session confirmations waives this question only if no replacement
  shows open terminal tabs or an unreliable last status and no replacement would strand a retained draft or recovery
  text (R-WP6AH, R-CR7XB). Identify the sessions at risk of losing either in that same question. Apply the exclusions in
  R-HEN3Y first." New: "loses the prior conversation and output. Skip session confirmations waives this question only if
  Farhelm can judge the agent of every session to be replaced (R-CR7XB)."
- Current: "it would lose an unsent draft or recovery text the user wasn't warned about, or it is no longer one" New:
  "its agent was replaced, or it is no longer one"
- Current: "A session whose listed failed run is no longer the one shown, whose agent runs again, or that can no longer
  be started from here leaves it" New: "A session whose listed failed run is no longer the one shown, whose agent runs
  again or was replaced, or that can no longer be started from here leaves it"
- Add to the accepted gap about a row that the list no longer holds: "The host still refuses it if another agent has
  replaced the one shown."

**R-HEN3Y**

- Current summary: "Restart/Replace leaves out a row whose Replace would end an agent that may still be running, with a
  line pointing to its own Replace, unless session confirmations are skipped (and even then a row whose last known
  status is no longer reliable or whose unsent draft or recovery text would be lost asks first, R-4B1FS); an open
  terminal tab does not leave a row out, but makes the press ask (R-4B1FS)."
- New summary: "Restart/Replace includes a marked session whose agent may still be running. Its question names the
  session and says that the agent is stopped. With session confirmations skipped it asks only if Farhelm can't tell
  whether the agent is running (R-4B1FS). The host still refuses a session whose conversation it can't rule out resuming
  (R-M429Y), and that row points to its own Replace."
- Retitle to "Rows whose agent may still be running". Rewrite the detail to match and remove the "Why".

**R-0X06T**

- Current summary: "Restart keeps group membership; Replace and Replace with carry it and the pin's position; Delete
  removes it."
- New summary: "Restart, Replace and Replace with keep group membership; Delete removes it."
- The enforced_by tests name inheritance and need new names.

**R-CPW3S**

- Current summary: "Delete removes a pin, Restart keeps it, and Replace and Replace with carry it at its current
  position."
- New summary: "Delete removes a pin; Restart, Replace and Replace with keep it in place."
- Drop the detail about what a replacement inherits. The enforced_by tests need new names.

**R-F5QE5**

- Current: "(from the quick switcher, a launch, a replacement or automatic selection)" New: "(from the quick switcher, a
  launch or automatic selection)"

#### `CONTRACT/attachments.md`

**R-A24HN**

- Current: "This includes Replace. Stop and Restart keep them." New: "Stop, Restart and Replace keep them."

**R-WP6AH**

- Current: "Protect nonblank draft text and current local message recovery on exit and on a Replace the user starts,
  even with confirmations skipped. An agent's Replace warns only on its card." New: "Protect nonblank draft text and
  current local message recovery on exit and, when a chat becomes a terminal agent, on a Replace with the user starts,
  even with confirmations skipped. An agent's Replace warns only on its card, in the same case. After any other Replace,
  both stay (R-P62NG for a first message that wasn't delivered)."

**R-DYVZK**

- Current: "deleted, replaced, retired" New: "deleted, retired"
- Add: "If the session's agent is replaced while an upload is under way, the upload finishes. Its path is never typed
  into the new agent, and no chip joins a message of the old conversation. Say that it wasn't inserted and offer Copy.
  Uploads for other tabs and for a kept draft go on."

**R-FSQB0**

- Current: "If the terminal's agent reads waiting, its program has ended," New: "If the terminal's agent reads waiting
  or was replaced since the upload started, its program has ended,"
- R-PGWZB points here and needs no edit.

#### `CONTRACT/session-creation.md`

**R-P62NG**

- Current: "the desktop keeps the submitted text in memory for copying until quit or a UI session reset (R-KD04V), even
  without an editor or Resume." New: "the desktop keeps the submitted text in memory for copying until quit or a UI
  session reset (R-KD04V), even without an editor or Resume, and even after the session's agent is replaced, unless a
  terminal agent took over from a chat (R-WP6AH)."
- Detail: after a Replace say that the text was written for the earlier agent, and keep Copy. What the earlier agent
  read says nothing about the new one.

**R-Q8HQG**

- Current: "unless the session started or may still start (cases in detail)" New: "unless the session or its new agent
  started or may still start, or a Replace with stopped or may have stopped the old agent (cases in detail)"
- Current: "identifies a replacement that started" New: "says what is known after a Replace with that stopped or may
  have stopped the old agent"
- Current: "If Restart with… was sent but its answer was lost or unusable before the helm's deadline, both the alert and
  the notice say the agent may already have restarted and to check the session when the host returns." New: "If Restart
  with… or Replace with… was sent but its answer was lost or unusable before the helm's deadline, both the alert and the
  notice say the agent may already have restarted or been replaced and to check the session when the host returns."
- Detail, current: "the answer to a New, Clone or Replace with on an existing host was lost or unusable after it was
  sent, so the session may still start;" New: "the answer to a New or Clone on an existing host was lost or unusable
  after it was sent, so the session may still start;"
- Detail, current: "Replace with created the new session, but copying the source's group, pin or mute failed, or the
  source could not be removed or its removal could not be confirmed (R-WBB7X);" New: "Replace with was sent and its
  answer was lost or unusable, or it failed after the old agent was or may have been stopped, or its new agent started
  but that couldn't be saved (R-5ET5A, R-WBB7X);"
- Detail, current: "For a Restart with whose answer was lost, it does not say that the restart failed." New: "For a
  Restart with or Replace with whose answer was lost, it does not say that the restart or replacement failed."
- The tests `a_replacement_that_started_is_not_called_not_launched` and `a_replacement_that_started_has_its_own_notice`
  need successors about these outcomes.

#### `CONTRACT/environments-containers.md`

**R-ZKWC6**

- Current summary: "Container Restart and Replace stay in the existing container. Replace creates first and removes only
  its source. A failed or ambiguous Replace keeps the container and its files, identifies the container and reports what
  is known."
- New summary: "Container Restart and Replace stay in the existing container. A failed or ambiguous Replace keeps the
  container and its files, identifies the container and reports what is known."

#### `CONTRACT/environments-sandbox-sessions.md`

**R-9XTR3**

- Current summary: "Replace in a sandbox creates the replacement first; removing the source is session-only and never
  destroys the sandbox or files."
- New summary: "Replace in a sandbox swaps only the session's agent and never destroys the sandbox or its files,
  whatever the outcome."
- Detail: no session is deleted, so nothing seals.

**R-MSM0D**

- Current: "partial failures can leave several sessions, and rare failures" New: "rare failures"

**R-SQ92G**

- Current summary: "If the replacement is admitted first, Delete removes only the source and Replace succeeds even if it
  finds the source already gone. If Delete seals the sandbox first, creation fails and Replace reports the sandbox is
  being deleted."
- New summary: "Replace and Delete of the same session take turns. A Delete answered for the old agent is refused once
  it was replaced. If Delete goes first, Replace reports that the session is gone or its sandbox is being deleted."
- Detail: rewrite to match. There is no second session whose create the seal could refuse.

**R-CNY1E**

- Current: "a Replace whose reply was lost" New: "a create whose reply was lost"

**R-GF2WF**

- Current: "creates, Replace's replacement, agent spawns" New: "creates, Replace, agent spawns"

#### `CONTRACT/launch-agent-options.md`

**R-W7PNN**

- Current: "keeps the original Delete precondition" New: "keeps the original Replace's consent and the agent and launch
  it showed"

#### `CONTRACT/direct-agents.md`

**R-ATSYP**

- Current: "even across Restart, until a new conversation opens" New: "even across Restart or a Replace with another
  chat agent, until `/clear` opens a new conversation"
- Detail: a Replace also starts with an empty queue, and nothing is sent again. A Replace with a terminal agent drops
  these messages.

**R-0HQSX**

- Current: "retain the draft on Restart and warn before a Replace the user starts strands text covered by R-WP6AH" New:
  "retain the draft on Restart and on a Replace with another chat agent, and warn before a Replace that turns the chat
  into a terminal drops it (R-WP6AH)"
- Summary, current: "no Stop, Restart or Delete caused it" New: "no Stop, Restart, Replace or Delete caused it"
- Detail, current: "If Replace fails, is cancelled or otherwise settles without removing the source, restore editing at
  once with the draft intact." New: "When Replace settles or is cancelled, the lock goes at once. Where a directly
  integrated agent runs, editing comes back with the draft intact. If the old chat is back but stopped, its draft stays
  available to copy as after any exit. When a terminal agent took over, R-FHFW5 says what happens to the draft."

#### `CONTRACT/voice-dictation.md`

**R-27FD6**

- Current: "no `/clear` or Replace lock since Send" New: "no `/clear`, Replace lock or change of agent since Send"
- Summary, current: "If still locked then, leave the draft alone" New: "If still locked then, or if the agent was
  replaced, leave the draft alone"
- Detail, current: "If the box is still read-only for Replace when it finishes, explain why" New: "If the box is still
  read-only for Replace when it finishes, or the agent was replaced during the upload, explain why"
- Detail, current: "Otherwise add it to the draft under the usual delivery rules, but never auto-send it, even if
  Replace has already failed or been cancelled." New: "Otherwise, when the Replace failed before stopping the agent or
  was cancelled, add it to the draft under the usual delivery rules, but never auto-send it."

**R-D30DP**

- Current: "Type nothing for a reported Waiting or ended status at delivery or after a switch, detach or inert state."
  New: "Type nothing for a reported Waiting or ended status at delivery or after a switch, detach, inert state or a
  change of the session's agent."

#### `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

**R-5939G**

- Current: "non-ended direct Errors pin the snapshot's failed run across Stop/Delete/Replace (even with confirmations
  skipped)" New: "non-ended direct Errors pin the snapshot's failed run across Stop/Delete/Replace (even with
  confirmations skipped). Each of them also pins the agent that was shown, and Replace the launch"
- Detail: a failed run that can't be identified is refused for Stop and Delete and asked about for Replace. No tabs
  guard for Replace.

**R-M29V6**

- Current: "with the original host incarnation, the Delete guard and a Guarded permission selection" New: "with the
  original host incarnation, consent, agent and launch and a Guarded permission selection"

**R-WCVME**

- Current: "its saved launch changes or becomes disputed, or it gains a draft or a failed or unconfirmed message
  recovery copy (R-WP6AH) the user was not warned about, the desktop sends no Replace" New: "its saved launch changes or
  becomes disputed, or its agent was replaced, the desktop sends no Replace"
- Detail, new first paragraph: "The read-only prompt box (R-DEXZZ) prevents typing for the old agent while the question
  waits. A message that fails or goes unconfirmed meanwhile doesn't refuse the answer, since a plain Replace keeps the
  kind of agent and so the draft and the undelivered messages. Cancelling the question leaves no refusal note."
- Detail, current: "also send the launch that the question showed" New: "also send the agent, launch number and launch
  settings that the question showed"
- Detail, current: "if the session's launch on the host differs" New: "if any of them differs on the host"
- Where the detail says "with nothing created" it becomes "with nothing stopped".
- The tests `yolo_answers_recheck_each_recovery_source` and `a_new_draft_refuses_an_unwarned_replace_and_its_yolo_retry`
  go. `an_unanswered_create_after_the_setting_was_saved_says_both` and `a_create_that_lost_its_answer_may_still_start`
  need successors about a lost Replace answer.

**R-0AM7N**

- Current: "With no row at all, the first value the app sees becomes the baseline and clears nothing." New: "With no row
  at all, the first value the app sees becomes the baseline and clears nothing. Only for a Replace does the app take the
  last number it saw before the row went, if there is one, so that the prompt box can't stay locked."
- Add after what it says about a reset clearing all lines: "Another operation can take the place of a Replace's line but
  doesn't end its wait. Until that Replace is settled, the prompt box stays locked and the app starts no other Replace
  of the session."
- Add to the detail: "Accepted gap: a Replace that succeeded while the row was hidden can clear the line of a later one
  early."
- An agent's success has a number or entry of its own and never clears the app's line. The sentence on a line that goes
  when the listing proves the session gone stays true: another client can delete it.

**R-B7W3Y**, detail

- Current: "never an automatic choice, or a launch or Replace opening its new session" New: "never an automatic choice,
  or a launch opening its new session"

#### `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`

**R-BYVTG**

- Current: "archiving Deletes and Replaces" New: "archiving Deletes"
- Detail: "a session Delete or Replace that archived a checkout" becomes "a session Delete that archived a checkout".

#### `crates/gui/farhelm-gui/src/store/CONTRACT.md`

**R-H800G**

- Current: "when its Delete or Replace was sent" New: "when its Delete was sent"

**R-B403W**

- Current: "the early lost Restart result (R-N3XXK)" New: "the early lost Restart or Replace result (R-N3XXK, R-5ET5A)"
- Detail, current: "A lost or unusable Restart answer before the helm's bound leaves the helm's unconfirmed result on
  the source row" New: "A lost or unusable Restart or Replace answer before the helm's bound leaves the helm's
  unconfirmed result on the session's row"

#### `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

**R-A70GF**

- Current: "settle it by ID after Restart" New: "settle it by ID after Restart or Replace"
- Where the detail says that after a run is replaced any other way only a message that has already gone to the agent is
  still noted, add: if another agent took its place, drop the note.

#### `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

**R-F8PMQ**

- Current: "a view made again opens on them with the caret visible at the draft's end, including after Restart." New: "a
  view made again opens on them with the caret visible at the draft's end, including after Restart and a Replace with
  another chat agent. When another agent takes over, drop the messages in the history that reached the old one and any
  answers filled into its forms. When a terminal agent takes over, drop everything kept for the session, unless it
  definitely failed to start and the old chat is back (or was never stopped)."

**R-W4Y0S**

- Current: "Manual folds, full-body expansion and lines opened to their full text survive updates and reattachment."
  New: "Manual folds, full-body expansion and lines opened to their full text survive updates and reattachment. Another
  agent's transcript starts with none of them."

#### `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

**R-CZFGC**

- Current: "When protection ends only a recent hidden surface stays attached." New: "Protection also ends when a
  terminal agent takes over the session. When protection ends only a recent hidden surface stays attached."

#### `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`

**R-VKBN0**

- Current: "for every kind of create" New: "for every kind of create and for Replace with"

**R-81NH1**

- Current: "Replace with inspects its nested create." New: "Replace with inspects only a named conversation too."

#### Tests only

- **R-269TH** (`CONTRACT/session-view.md`): its test `a_late_replace_interrupts_the_filtered_sources_upload` checks
  something that no longer happens. The rule stays.
- **R-XCBG6** (`crates/gui/farhelm-gui/src/approvals/INTERNALS.md`): its test
  `replace_shows_the_deletion_and_the_whole_new_launch` needs a new name.

- **R-2RM4X** (`crates/farhelm-helm/src/approvals/CONTRACT.md`): its test `agent_replace_holds_both_steps_to_the_card`
  needs a new name, since there is one step.

#### `CONTRACT/sessions-restart.md`

**R-9H18Q.** Current: "Even with Skip on, always ask for a replacement that would close open terminal tabs, replace a
session with an unreliable last status or strand an unsent draft or recovery text (R-WP6AH, R-CR7XB). Identify the
replacements and the losses in that question."

- New summary: "Replace asks unless session confirmations are skipped. The marked bar's Restart/Replace asks once before
  any replacement under the same rule. Even with Skip on, always ask when Farhelm can't tell whether the agent being
  replaced still runs, including a directly integrated one that failed unidentifiably (R-CR7XB, R-A2A3P). Name the
  sessions that the question covers. Terminal tabs stay and never make it ask. Mention an unsent draft or undelivered
  messages only when a terminal agent replaces a directly integrated one, which loses them (R-WP6AH). R-HEN3Y says which
  marked sessions take part. An agent's Replace is answered on its approval card or by a host permission instead
  (R-RS4TZ)."
- Detail: "The marked bar's question names the replacements and explains that each stops the session's agent, ends its
  conversation there and starts a new one. R-4B1FS governs the batch." Keep the accepted gap, but reduce it to: "under a
  host permission an agent's Replace asks nothing, as its Delete does. From a directly integrated agent to a terminal
  one it can lose unsent text and undelivered messages. With `--stop-if-running` it can replace an agent that Farhelm
  can't judge." Drop "close open terminal tabs". Update the enforcing tests about tabs, drafts and
  `a_lost_status_keeps_replace_out_of_the_batch_with_confirmations_on`.

**R-8NVQA.** Current: "Restart is the only relaunch mechanism: the resume offered on an interrupted session is the same
operation, and there is no fresh-restart variant."

- New: "Restart is the only way to start a session's own agent again: the resume offered on an interrupted session is
  the same operation, and there is no fresh-restart variant. Replace starts another agent in the session instead
  (R-FHFW5)."

**R-BPTZ2.** Current: "After a session or its conversation is replaced, Restart may resume the previous conversation
within a brief window, and Farhelm may then keep following it (accepted)."

- New: "After an agent switches to another conversation, as with `/clear`, Restart may resume the previous one within a
  brief window, and Farhelm may then keep following it (accepted). Once Replace has put another agent in the session,
  Restart never falls back to the earlier agent's conversation. It can resume it only if the new agent opened it, or if
  the Replace was undone (R-6T2HM)." The rest of the summary stays.
- Detail: "Replaced means by clicking, `/clear` in the agent, or similar." becomes "The switch can come from a click,
  `/clear` in the agent, or similar."

**R-KZ016.** Append to the summary: "If Restart stopped a running agent and the new one then definitely failed to start,
the kept session shows that the user stopped it (R-ZKTPS). Otherwise it shows what it showed before or that the start is
unconfirmed. The message says that the old agent was stopped where Farhelm knows it." Detail, first sentence: "The
previous terminal or conversation is kept. Its agent doesn't run any more, whether Restart stopped it or it had ended
before."

**R-RS0C3.** Current: "Restart touches the agent terminal only; the session's open terminal tabs keep running until
closed."

- New: "Restart and Replace touch only the agent and its terminal or chat; the session's open terminal tabs keep running
  until closed."

**Only if PR 5 is built.** These become false then:

- R-ZHVGQ. "It needs no stop confirmation for an idle, merely waiting or unknown live agent" becomes "It needs none for
  an idle or merely waiting agent. When Farhelm can't tell whether the agent still runs, it asks, also with Skip on."
  Keep the unconfirmed launch without a terminal as the exception.
- R-CYAAA. "Unclassified status alone triggers no stop question on Restart" becomes "A status that is unclassified only
  for the moment triggers no stop question on Restart. One that is no longer reliable does (R-A2A3P)."
- R-A2A3P. "its Delete and Replace in the app always ask" becomes "its Delete, Replace and Restart in the app always
  ask".
- R-6EKEX, R-NNGTQ, R-BQ832, R-RZ3CE: "consent to end an agent Farhelm can't judge" then also covers Restart, never over
  another agent's launch. R-8Y3CF and R-KZ016: say what happens to history that can't be read.

#### `CONTRACT/session-status-row.md`

**R-KAMR0.** Current: "or when the session stops, restarts, ends, is replaced, deleted or unlisted (details in detail)."

- New: "or when the session stops, restarts, ends, has its agent replaced, or is deleted or unlisted (details in
  detail). A mark belongs to the agent that set it: a late report from a replaced agent sets none, and a Replace never
  clears its new agent's."
- Detail, third item: "when the session stops, restarts, ends or is deleted, or no longer appears in its host's complete
  listing; when its agent is replaced, once the old one is known to have stopped or the listing shows another agent from
  a later launch."

**R-F8MVJ.** Current: "Blocked marks survive helm restarts; a host keeps at most as many marks as its session listing
can show." New: "Blocked marks, with the agent that set each, survive helm restarts; ..." (rest unchanged).

**R-AVVY5.** Current: "Restart keeps a mute; Replace and Replace with carry it, deadline included; Delete removes it."
New: "Restart, Replace and Replace with keep a mute, deadline included; Delete removes it." The named test checks the
copying, which goes, so it needs a successor.

**R-ZKTPS.** Add after the first sentence of the summary: "So does a stop by Restart or Replace if the new agent
definitely failed to start and the old agent's record was put back, unless Farhelm couldn't judge the old agent (it
reads unknown again, R-6T2HM)."

**R-A2A3P**, detail. Current: "A refused session that has failed keeps showing Error and follows the ordinary Delete and
Replace rules."

- New: "A refused session that has failed keeps showing Error and follows the ordinary Delete rules. Its Replace asks
  even with session confirmations skipped when Farhelm can't identify the failed run and doesn't know that its agent
  ended."

#### `CONTRACT/sessions-delete.md`

**R-74JV4.** Current: "A Delete or Replace that leaves a checkout unarchived is never silent". New: "A Delete that
leaves a checkout unarchived is never silent" (rest unchanged). Detail: "never fails the Delete or Replace" becomes
"never fails the Delete". Remove `a_replace_reply_carries_the_source_deletes_notice`, here and in R-CP3RF.

**R-CP3RF.** New summary: "Every cleanup notice of a Delete, such as a checkout left behind, is saved in the rail's
notices bell even when the reply was timely; if the reply to the app had already timed out, so is the reason a Delete or
Replace failed or could not be confirmed, and so is any agent's Replace that stopped or may have stopped the old agent
without a confirmed new one (a whole-environment Delete follows `crates/farhelm-helm/src/environment/CONTRACT.md`,
R-3575J)." The detail holds.

**R-3SVK0.** New summary: "An agent-requested Delete (`farhelm agent delete`) that succeeds always puts its notices in
the notices bell as well as in the agent's answer, even when its reply is timely. R-WJ1HG says where a failed removal
puts a Podman warning. Also save an agent's Replace (`farhelm agent replace`) that stopped or may have stopped the old
agent without a confirmed new one."

- Detail: drop ", or Replace's removal of the old session," and "The same applies when a Replace fails to remove the
  original." Replace "So does a Replace known to have left no replacement session. One that leaves or may leave both
  sessions is also saved in the bell (R-5ET5A)." by "So does a Replace that stopped nothing. Any other that ends without
  a confirmed new agent is also saved in the bell. A new agent counts as confirmed only once Farhelm has saved that it
  started. One that started but couldn't be saved is in the bell too."

**R-BBMQG.** In the summary, "or an agent's Replace that leaves or may leave both sessions, names the session and says
that the Delete or Replace failed or could not be confirmed, and why" becomes "or an agent's Replace that stopped or may
have stopped the old agent without a confirmed new one, names the session and says that the Delete or Replace failed or
could not be confirmed, and why. For a Replace it says what is known about the old agent."

**R-FN8KY.** Current: "Reading a Delete or Replace notice in the bell, or dismissing its copy in the app's window, marks
it resolved". New: "Reading a Delete or Replace notice in the bell, or dismissing a Delete notice's copy in the app's
window, marks it resolved". Remove the test
`a_replaces_delete_notice_shows_in_the_band_while_the_replacement_has_work_running`.

#### `CONTRACT/notifications-notices.md`

**R-W9SPS.** Summary: "Delete and Replace cleanup notices are separate entries." becomes "Delete cleanup notices are
separate entries." Detail: "Delete and Replace have separate rules for saving and showing cleanup notices" becomes
"Delete has ...", and "So does its Replace, and one that leaves or may leave both sessions is also saved here
(R-5ET5A)." becomes "So does its Replace, and one that stopped or may have stopped the old agent without a confirmed new
one is also saved here (R-3SVK0)."

**R-1E79V.** Current: "When Podman cannot confirm that a container stopped during Stop, Restart, a tab close, or a
failed Delete". New: "... during Stop, Restart, Replace, a tab close, or a failed Delete".

**New rule (no current rule).** After R-NEB0H:

- Summary: "When Replace swaps a session's agent and Farhelm knows the old agent's conversation ID, a notification on
  the session names that agent and ID and offers to copy it. It makes no promise that the conversation can be opened
  again. It stays unresolved, and is never shown if the old agent is put back."
- Pin the new ID in `implements_rules` of `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`, which
  saves the notification.
- Detail: "It is saved together with the new launch, so it is there when the start can't be confirmed and when the old
  agent can't be put back. If the old agent is put back, it is withdrawn before anyone sees it (R-2Q321). Copy follows
  R-NEB0H. Why: Replace clears the transcript or screen, so this is where the user finds the ID."

#### `CONTRACT/durability-and-upgrades.md`

**R-EY4Z6**, detail. "Why: Replace with deletes the original session, so naming it ..." becomes "Why: Replace with stops
the original session's agent and ends its conversation there, so naming it ...".

**R-2DFP2**, detail. "and Replace, which starts a fresh session under the same settings and keeps its inline destructive
confirmation" becomes "and Replace, which starts a new agent in the session with the same settings and keeps its inline
destructive confirmation".

#### `CONTRACT/agent-integration.md`

**R-WZ1M0.** Current: "sessions started or restarted afterwards get" New: "sessions started or restarted, or given a new
agent, afterwards get"

**R-XCQ5R.** "and their help says that the old session is deleted and gives the background-job warning (R-A4QZ1)"
becomes "and their help says that the session's agent is stopped and its conversation ends there, and gives the
background-job warning (R-A4QZ1)".

**R-P8CTX**, detail. "that press is also the confirmation of the source's delete (R-2PHC8)" becomes "that press is also
the consent to replace the session's agent (R-2PHC8)". "at most one session starts" becomes "at most one agent starts".

#### `CONTRACT/process-cleanup.md`

**R-WJ1HG**, summary and detail. "Stop, Restart and tab close" becomes "Stop, Restart, Replace and tab close".

**R-A2RY0.** "Restart does not relaunch" becomes "Restart and Replace start no agent".

**R-M5PQW**, summary. "Until Stop, Restart or Delete runs" becomes "Until Stop, Restart, Replace or Delete runs".

**R-SB991.** Summary: "by Stop, Restart and Delete" becomes "by Stop, Restart, Replace and Delete". Detail: "Stop,
Restart (before relaunching) and Delete reap it" becomes "Stop, Restart and Replace (before relaunching) and Delete reap
it".

**R-WTDKM**, detail. "Stop and Restart cover the agent's scope" becomes "Stop, Restart and Replace cover the agent's
scope".

#### `CONTRACT/host-operation-waits.md`

**R-EMX7P**, detail. Current: "The operations are create, restart, delete, and agent-requested spawn, create and clone
on the same host." New: "The operations are create, restart, replace, delete, and agent-requested spawn, create, clone
and replace on the same host."

#### `SHARED/running-sessions.md`

**R-6W088.** Append to the summary: "`farhelm agent replace` now keeps the session's ID. An agent taught by
`v0.49.0-rc.8` to delete the replaced session's ID if it is still listed can therefore delete the new agent and the
user's tabs. That is an accepted risk. Only the manual and the command's own message guard against it (R-ZZXEG)."
R-ZD671 stays as it is. This is its exception. If more releases have the old manual by then, name them.

#### `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`

**R-FWBYQ.** New summary: "Replace stops the agent as Restart does and starts another with its own agent ID. It carries
over only undelivered messages between directly integrated agents. The session and its tabs stay. Recording a missing
real path also joins any containing checkouts. Keep directory admission through launch or undo in that case (detail).
Consent to stop a working agent never covers the session's own agent when Farhelm can't judge its work or end. That
takes a separate consent, with which Replace can also replace an agent Farhelm lost track of, ending agents' hosts as an
unconditional Delete would (limits in detail)."

- Detail: in "With consent to stop the agent whatever its state", say "With the consent to end an agent Farhelm can't
  judge". Delete "No product request uses this operation yet (R-FHFW5)."
- Detail, in place of the sentences from "In addition to Restart's consent check, check any running agent found in
  another launch" up to the one on work that can't be checked there: "Settle every other launch found running. A run of
  an earlier launch, or a later one of the session's current agent, needs no consent of its own once its process is
  verified (R-9BG71). The same goes for the session's own run if its runtime was lost while the session showed its agent
  as ended. Another agent's host that answers at the row's number or later, and a host that doesn't answer usefully but
  whose process is known, need the consent to end an agent Farhelm can't judge (R-RZ3CE, R-JTD92). Refuse over any
  other."
- Rename the test `replace_requires_consent_for_other_launches`, whose two cases turn around, and add one for another
  agent's later host.
- Detail, add: "Accept a failed run that Farhelm can't identify only if the request says that it was shown as unknown
  and carries that consent, and the host still can't identify it. If the host now can, refuse."

**The phrase in the other rules.** Replace "consent to stop the agent whatever its state", and "unconditional stop
consent" where it means Replace, by "consent to end an agent Farhelm can't judge (R-FWBYQ)". Leave Delete's own
unconditional consent alone. Summaries: R-RZ3CE, R-6EKEX, R-PJ6RK, R-HADPJ, R-BQ832, R-NNGTQ, R-JTD92, R-1P2ZG. Details:
the same, and R-FYA95. `crates/terminal-host/CONTRACT.md` uses the phrase too, for Delete as well, so R-X6EM7 has a text
of its own. Search again when editing, since the phrase wraps over line ends in places.

**R-J75PP.** New: "A viewer of the old agent is detached before the relaunch, with a reason that says whether the
session restarted or its agent was replaced (a request refused before then keeps it attached), and reattaches to the new
host's stream (grid, or a directly integrated agent's direct-agent stream, which after a Replace can be of the other
kind); nothing streams from the old host afterwards."

**R-46B1R.** "which Restart shares, so tabs keep running across Restart" becomes "which Restart and Replace share, so
tabs keep running across both".

#### Other supervisor modules

**R-BQ832** (`direct_agent/INTERNALS.md`), detail. Current: "Delete and a Replace that creates another session discard
both the record and the list with the session."

- New: "Delete discards both with the session. A Replace by a terminal agent discards both unless the new agent
  definitely failed to start and the old agent's record was put back (R-6T2HM)."
- Add after "or, for an environment session, delete its whole sandbox or container from Hosts.": "Or replace its agent
  from the app, which asks first (R-FWBYQ). That keeps the session and its tabs but not the conversation in it."

**R-JGQCF** (`service/sweep/CONTRACT.md`), detail. Current: "An unknown identity never matches." and "The app's Stop,
Replace, bulk Delete and environment session Delete stay blocked (R-9BG71)."

- New: "An unknown identity never matches, except for a Replace that was shown an unknown run (R-FWBYQ)." and "The app's
  Stop, bulk Delete and environment session Delete stay blocked (R-9BG71). Its Replace asks first and can go ahead."
- Summary, current: "Only a single session's Delete in the app can ask to override a failed-run refusal (R-9BG71)." New:
  "In the app, only a single session's Delete can ask to override a failed-run refusal (R-9BG71), and only a Replace
  that was shown an unknown run can end one that Farhelm still can't identify (R-FWBYQ)."

**R-EY962** (same file), summary and detail. Add, with the number that the PR gets: "Protocol N gates the agent's ID."

**R-2YZEB** (`service/sweep/INTERNALS.md`). Summary: "Stop/Restart select the agent's `FARHELM_AGENT_ID`" becomes "Stop,
Restart and Replace select the agent's `FARHELM_AGENT_ID`". Detail: "The agent reap shared by Stop and Restart" becomes
"The agent reap shared by Stop, Restart and Replace", and "while Restart keeps them" becomes "while Restart and Replace
keep them".

**R-8SQ2T** (`direct_agent/CONTRACT.md`). Summary: "not because the user chose Stop, Restart or Delete" becomes "not
because the user chose Stop, Restart, Replace or Delete". Detail: "including when a failed Restart or Delete reopens the
session" becomes "including when a failed Restart, Replace or Delete reopens the session", and "a supervisor that dies
during a Restart or Delete" becomes "a supervisor that dies during a Restart, Replace or Delete".

**R-AY3K9** (`service/status/CONTRACT.md`). Summary: "an explicit restart keeps the accepted work-start history with
fresh transition evidence" becomes "an explicit restart or a Replace keeps the accepted work-start history with fresh
transition evidence". Detail: "An explicit restart keeps" becomes "An explicit restart or a Replace keeps". Retitle
"Rename, restart and Replace keep the work-start history".

**R-1P2ZG** (same file). Current: "When the app shows a direct agent's Error without showing that the agent ended, an
unidentified failed run blocks its Replace, bulk Delete and environment session Delete (R-JGQCF)."

- New: "... blocks its bulk Delete and environment session Delete (R-JGQCF)."
- Delete "; a Replace's deletion of the original is refused the same way". In "Even where unconditional Delete could end
  a known process, Replace, bulk Delete or an agent's Delete requiring no open tabs can keep refusing", drop "Replace,".
  Keep the first sentence on records that can't be read: Replace still refuses those.

**R-YNYEV** (same file), detail. Current: "because Replace takes `NotFound` as proof that its source is gone
(`crates/farhelm-helm/src/sessions/CONTRACT.md`, R-WBB7X)." New: "because the helm takes `NotFound` as proof that the
session is gone (R-W9SPS)."

**R-3J0VK** (`service/core/CONTRACT.md`). In the summary, "in-place Replace" becomes "Replace" and "which means nothing
was created" becomes "which means nothing was created or stopped". In the detail, drop "Replace's replacement," from the
creates.

**R-RZNNN** (`service/status/INTERNALS.md`). "on Stop, Restart, tab close, or a failed Delete" becomes "on Stop,
Restart, Replace, tab close, or a failed Delete", in summary and detail.

**R-8570K** (`hosts/terminal/CONTRACT.md`). Add to the summary: "Replace does the same, and its new host can be of the
other kind."

**Wording only.** "In-place Replace" becomes "Replace", with no change of meaning, in R-VYRDE, R-KTME5, R-9A5TQ,
R-NKQG2, R-5P8S9, R-9QPBX, R-6T2HM, R-H47Y8, R-SC37A, R-VE4WN, R-C0AHZ, R-8G7M0, R-E8RX5, R-KA324, R-ACCKR, R-KMFRF,
R-1PMHJ, R-K32D7, R-2Q321, R-9K9QQ, R-KQHJK, R-FYA95, R-1C96D, R-SSCZG and R-R68CG, and in the two manifest reasons in
`host_launch/CONTRACT.md`.

#### GUI modules

**R-CA47T** (`session_pane/CONTRACT.md`). New summary: "Replace on the interrupted card keeps its destructive
confirmation inline and reuses the row's Replace; on success the session stays open and the new agent's terminal or chat
takes the card's place, and a refusal stays on the card, or shows under the top row while a shell tab is shown. An open
Replace confirmation keeps its trigger visibly pressed." Detail: drop "the existing create-then-delete endpoint through"
and "it opens the new session if the source is still the open one". The test
`a_replace_from_the_card_holds_until_its_reply_and_opens_the_replacement` changes.

**R-2GRVD** (`prompt/CONTRACT.md`). Current: "Plain Replace's guarded answer can carry over a concurrent rename."
Nothing is carried any more, but a rename still mustn't invalidate the question (`replace_yolo.rs`, `as_asked`).

- New summary: "A concurrent rename doesn't invalidate plain Replace's question, and its answer keeps the new name."
- New detail: "It keeps the original host incarnation, saved launch choices, launch number and agent ID." This replaces
  "Delete guard". It remains an exception to R-CYFE7.

**R-6DWQA** (same file), detail. "such as the source running again, ending, or gaining or losing tabs, still update the
answer" becomes "such as the source running again or ending, still update the answer. If another agent replaced the
source's, the question closes."

**R-GQ2XD** and **R-PT006** (same file). In both summaries, after "when its subject is gone" or "when its subject goes",
add: "(for a question about a session's agent, also when that agent is replaced)". A bulk question is reworded instead
(R-BW9DK, unchanged).

**R-BQP53**, optional. "An acknowledged Restart" can become "An acknowledged Restart or Replace".

#### `CONTRACT/agent-cli-core.md`

**R-A2HGK.**

- Current: "`farhelm agent replace` starts a new session on an explicitly named session's host, in its folder and
  managed checkout, then deletes that session."
- New summary: "`farhelm agent replace` stops the agent of an explicitly named session and starts another in the same
  session. Its ID, folder, managed checkout, terminal tabs, attachments, tunnels, group, pin and mute stay. The
  conversation doesn't carry over. A session cannot replace its own agent (R-1SZ6C)."
- Detail: drop "The new session takes the old one's group, pin and mute (R-GBQAC)". Keep "One request names one session"
  and the environment limits. Point to the lifecycle part for what a failed start leaves.

**R-2TJWS.**

- Current: "The Replace card names the session to be deleted, what deletion can stop, what happens to its checkout …
  refuses with nothing started when Farhelm sees it before creating. Seen only when removing the old session, it leaves
  both and the reply says so."
- New summary: "The Replace card names the session, says what stops, that the conversation ends and that terminal tabs
  stay, names any conversation Restart could still resume, and shows the whole new launch. It mentions a draft or
  undelivered messages only if they would be lost (R-WP6AH). A changed connection, agent or copied launch, a busy target
  or more running than shown refuses before anything stops."
- Detail: "What stops follows the Delete card (R-WEFWM, R-C5WEG), without the tabs, and the launch half the launch card
  (R-PQBQ7, R-AWCHE, R-HMFAM, R-2Q33Z). The host checks the session against the card once, under its lock, after the
  Allow. The card has no line about the checkout, because nothing releases it."

**R-YMJV2.** Retitle "A Replace that stopped the old agent".

- Current: "A failure after the new session started exits nonzero, prints nothing on stdout and names the new and the
  old session's full IDs first …"
- New summary: "If a Replace fails after the old agent was or may have been stopped, the command exits nonzero and
  prints nothing on stdout. It says so, names the sandbox or container that was kept, if any, and says whether
  `farhelm agent restart` can bring the old agent back or that Farhelm can't tell whether the new agent started. It
  never advises another Replace or a Delete. The notices bell tells the user too. A lost reply means the outcome is
  unknown, even whether the old agent was stopped."
- Detail: one line per outcome of section 1's table. If the new agent started but that couldn't be saved, the command
  fails like the others, says that the new agent started, and the bell gets an entry. If that was saved and a later step
  failed, it succeeds with a notice. After a lost reply: stop replacing other sessions and tell the user what is listed.
  A changed agent ID shows only that some Replace recorded its launch. Retire nothing. The `AgentReplacementRetained`
  text goes.

**R-XSZ2K.**

- Current: "Agent delete and replace use the app's teardown and notices, and always also put any cleanup notice in the
  notices bell."
- New: "Agent delete uses the app's teardown and notices, and always also puts any cleanup notice in the notices bell."

**R-YJHT6.** Retitle stays.

- Current: "Without `--stop-if-running`, agent delete and replace refuse a session whose main program or any terminal
  tab is still running, except …"
- New: "Without `--stop-if-running`, agent delete refuses a session whose main program or any terminal tab is still
  running, and agent replace one whose main program is or may be. Open tabs don't count for replace, because they stay.
  Verified unreachable leftover agent runs (earlier or half-started runs, or a run whose runtime was lost) are ended
  with either (`CONTRACT/destructive-consent.md`, R-9BG71). For replace, a session that shows as unknown needs the flag
  even so, and so does a leftover whose host doesn't answer."

**R-91RPV.**

- Current: "Replace checks before it creates and again when it removes the old session."
- New: "Replace checks once, before it stops anything."

**R-M2GWR.**

- Current: "… it never claims the session survived."
- New: "A lost agent-delete or agent-replace reply means the outcome is unknown. It never claims that the session, or
  for Replace its old agent, survived."

**R-1SZ6C.** Summary stays. Detail only. Current "Why": "… while deletion must take that same fence before revoking its
credential." New: "… while Delete and Replace must take that same fence."

**R-6CH56.**

- Current: "… print only the new session id on stdout", and "Replace's stderr line names both sessions and is followed
  by any cleanup notice."
- New summary: "`farhelm agent create`, `clone` and `replace` print only the resulting session's ID on stdout, with the
  human-readable confirmation on stderr. For replace that is the ID it was given."
- New detail sentence: "Replace's stderr line says that the session has a new agent, keeps its ID and must not be
  deleted. Any notice follows."

**R-FEWG9.** Current: "A session an agent creates, clones or starts by replacing another appears in the window like any
other create." New: "A session an agent creates or clones appears in the window like any other create."

**R-76B1T.**

- Current: "Idempotency keys are scoped to the asking session on its host and live as long as the child; another
  session's key never replays it …"
- New: "Idempotency keys are scoped to the asking agent, in its session on its host, and live as long as the child.
  Another session's key never replays it, nor does a key of an earlier or later agent in the same session, and a replay
  never returns the asking session."
- Detail: a session's first agent has no agent ID, and its keys stay exactly as they were, so a retry can cross the
  update.

**R-TFNEP.** The summary stays. Add to the replace paragraph of the detail:

> It says that Replace keeps the session's ID, so never delete the session afterwards. After a lost reply or an unknown
> outcome, stop, tell the user what is listed, and run neither replace nor delete again. A changed agent ID doesn't show
> that the new agent started.

**R-FK4GN.** Add to the summary: "Each session also lists its agent's ID, absent for a session's first agent, so an
agent can see that the agent was replaced." Detail: it doesn't show who replaced it or that the new agent started.

**R-K8HYX stays as it is.** The listing keeps schema version 8. The code bumps it only "whenever a value an agent reads
changes meaning or disappears" (`crates/farhelm/src/main.rs`), and a new field does neither.

**R-GXX3A.** Add: "A notify of an agent that has been replaced is dropped and changes nothing." Say in the detail what
the command prints and its exit code. It is a plain refusal and a nonzero exit. Add: "An agent counts as replaced only
if another one has a later launch. A new agent that reports before its host lists it isn't."

**R-CRBR1** only if the optional fifth PR also changes `farhelm agent restart`. Current: "one whose status stays unknown
is stopped without `--stop-if-running`." Say there what the command does.

#### `CONTRACT/agent-cli-approvals.md`

- **New rule, after R-YB868** (confirmed 2027-01-02). "An agent's Stop, Restart, Delete or Replace of a session holds
  only for the agent the request was made about, except a Stop whose card couldn't describe its target in time
  (R-CPAAY). If that agent was replaced before the host acts, the host refuses and nothing changes, also under a
  standing permission. The asking agent is told to look at the session again." Title: "An approval is bound to the agent
  it described". Detail: "Restart doesn't change the agent, so a new run stays covered. Rename compares the title
  instead (R-99JCN). The host compares under the session's lock, because a check in the helm alone leaves a gap before
  the action. A Stop card that couldn't describe its target has nothing to compare and stops whatever runs. Why: the
  session and its tabs outlive the agent, so the session ID no longer shows that the target is still the one the user
  was asked about."
- **R-S3KVR.** Current: "Deleting a session first denies the approval requests it has waiting." New: "Deleting a
  session, or replacing its agent from the app, first denies the approval requests its agent has waiting. New ones are
  refused until the host answers. An agent's Replace refuses them only once the old agent was stopped. A request meant
  for an agent that was already replaced denies nothing, as far as the helm can tell." Detail: "The new agent's requests
  are never refused for this. If the host refuses the Replace, the old agent keeps running and can ask again." No
  question: what gets denied is the same as today, only the moment changes.

#### Other product parts

- **R-G6MD5** (`agent-cli-environments.md`). Current: "An agent deleting or replacing another session in its environment
  removes only that session, through the ordinary teardown, never the environment." New: "An agent deleting another
  session in its environment removes only that session, through the ordinary teardown, never the environment. Replacing
  one's agent removes neither."
- **R-EA1D2** (`agent-cli-launch.md`). Current: "An initial prompt is sent once at creation". New: "An initial prompt is
  sent once, to the agent that the create or Replace carrying it starts". Detail: "at creation" likewise.
- **R-6P0SX** (`session-identity.md`). Current: "Waiting cards' session targets and the GUI's Delete and Replace
  confirmations keep the full reference they showed." New: "Waiting cards' session targets and the GUI's questions about
  a session's agent (Stop, Delete, Restart and Replace, with their variants) keep the full reference and the agent they
  showed." The part about cards was confirmed on 2027-01-02.
- **R-C5RDQ** (`open-url-and-tunnels.md`). Current: "agent stop and restart keep it". New: "stopping, restarting or
  replacing the agent keeps it". Decided: tunnels survive.
- **R-0880Z** (`notifications-alerts.md`). Add to the detail: "A report of an agent that has been replaced sends nothing
  (R-GXX3A)."
- **R-P9EN0** (same). Current: "a blocked report marks the session blocked whatever the ntfy switches say". Still true
  of a report that counts. Add to the detail: "A replaced agent's report is none (R-GXX3A)."
- **R-48K13** (`tensorlake-hosts.md`). Remove: "The sandbox sessions part's exceptions include the failed-Replace case
  where several sessions remain in one sandbox."

#### `crates/SHARED/agent-relay.md`

- **R-4TE2D.** Current: "the supervisor claims the asking session's delete fence before checking its credential." Add to
  the summary: "After the wait it also refuses a request whose agent was replaced meanwhile, since a Replace keeps the
  credential." Detail: note the agent ID on arrival and compare it under the fence. A command typed in one of the
  session's tabs at that moment is refused too and can be repeated.
- **R-3GFG3.** Current: "Replace checks before creating and again at removal." New: "Replace checks once, before
  anything stops." Detail: "Replace tries the fence before its create and again at the removal." goes.
- **R-568QD.** Detail only. Current "Why": "… and deletion would revoke its credential before returning." New: "Why: the
  relay holds that same fence for its own request. A Delete would also revoke the credential before returning."
- **R-66SF7.** Current summary: "(for Replace, check for a second session as detailed below)". New: "(for Replace, stop
  and tell the user)". New detail text in place of the parenthesis: "for a Replace, to check `farhelm agent sessions`,
  tell the user what is listed, and retry neither Replace nor Delete, because the listing can't show whether the new
  agent started (R-YMJV2)".
- **R-ZTKTN.** Summary, current: "For a lost launch reply see the session check below." New: "For a lost create, clone
  or spawn reply see the session check below." Detail, current: "After a lost launch reply, check" New: "After a lost
  create, clone or spawn reply, check". Add at the end: "A Replace starts no session and is never retried (R-66SF7)."
- **R-9972H.** Current: "except that an ordinary create, Replace's included". New: "except that an ordinary create".
  Detail: point to R-JEEEJ for Restart and Replace.
- **R-8K281.** Current detail: "for a Restart or a new create, because a Linux host's systemd user manager is not
  usable". New: "for a Restart, a Replace or a new create, …". The new operation makes that check before it stops
  anything (`prepare_replace`, `check_scope_now`). The handler must keep the error's kind.
- **R-N9EVV.** Current: "the helm accepts the forwarded session id and host-by-connection claim without re-verifying."
  New: "the helm accepts the forwarded session ID, agent ID, launch number and host-by-connection claim without
  re-verifying."
- **R-J2N01.** Detail only, optional. A Replace of the asking session's agent can go ahead in the same way as a Delete.

#### `crates/farhelm-helm/CONTRACT.md`

- **R-WFG7C.** Remove from the summary "; a flag on a failed Delete cannot retire a successful replacement's identity"
  and the last clause of the detail. Keep "On any other reply the flag is ignored". Its first `enforced_by` test goes
  with the old operation, so name another or a new one.
- **R-YFS7C.** Summary: "Only the helm can mark a sent Restart or Replace whose answer it lost." Detail: extend the
  `RestartUnconfirmed` bullet to Replace, and add: "What a Replace did (nothing stopped, stopped, started or can't
  tell), and whether only the permission to end an agent Farhelm can't judge was missing, comes from the supervisor's
  typed reply to that Replace. The app uses it only for that session and, for the missing permission, only while its
  agent ID and launch number are the ones that were refused."

#### `crates/farhelm-helm/src/agent_requests/`

- **R-1QASV.** Current: "and its partial outcome names both IDs." New: "and its outcome after the old agent was stopped
  has the command line's own words." Detail: "its partial outcome" likewise.
- **R-XYRYT.** New: "An agent's key is stored on the target as
  `agent-v3-<SHA-256 of registry namespace, host entry UUID, session, agent ID if there is one, and key>`. Without an
  agent ID the hash is the same as before agents had one." Detail: the added field must not let two different inputs
  hash the same.
- **R-2Y9AW.** Current: "A confined Delete of another session, or a confined Replace's removal of one, in the same
  environment is a session-only supervisor delete that never seals." New: "A confined Delete of another session in the
  same environment is a session-only supervisor delete that never seals." Drop the detail's "it is the same supervisor
  operation Replace uses for its source".
- **R-GX2TV.** Detail only. Current: "A user's Delete, or a user's Replace's removal, of the asking session ends the
  wait early". New: "A user's Delete of the asking session, or Replace of its agent, ends the wait early".
- **R-Y95TV.** Detail. Current: "A disputed launch (R-86HKJ) keeps this word, since Restart with can't change the agent
  type (R-VE4WN)." New: "A disputed launch of one agent (R-86HKJ) keeps this word, since only a Replace can change the
  agent type (R-VE4WN). Never show one agent's word with another's ID."
- **R-AAJ6Z** (INTERNALS). Add: "The agent's ID from the same row goes with it."

#### `crates/farhelm-helm/src/approvals/CONTRACT.md`

- **R-2K7GT.** Current: "Deleting a session refuses its waiting requests first and keeps refusing new ones until the
  delete (or a replacement's teardown) finishes." New: "Deleting a session, or a user's Replace of its agent, refuses
  that agent's waiting requests first and keeps refusing new ones until the host answers. For a Replace only the old
  agent is refused, and viewer writes such as a pin or a mute go through. A Delete or Replace meant for an agent that
  the helm knows has been replaced refuses nothing." Detail: "Beyond R-S3KVR: `Approvals::deny_session` is held for the
  delete, and for a user's Replace until the host answers." What keeps viewer writes off a deleted session is a separate
  mark.
- **R-H5JWD.** Current: "(answer, session deleted, connection gone, or 9-minute expiry)". New: "(answer, session
  deleted, agent replaced, connection gone, or 9-minute expiry)".
- **R-YART0.** New: "An agent-requested Stop is refused if its target's connection changed between describing the
  session and dispatch, or its agent did and the card had described one." Detail: "A card that couldn't describe its
  target in time (R-CPAAY) has no agent to compare, so only the connection counts."
- **R-QK3AE.** New: "An agent restart carries the cached launch as `expected_launch`, the agent's ID and any required
  goal inspection." The launch alone isn't enough, because two agents in a row can have the same one.

#### `crates/farhelm-helm/src/session_list/`

- **R-CN3XF.** Current: "For the app's plain Stop, Restart, Rename and New terminal, a session row carries a number per
  action". New: "For the app's plain Stop, Restart, Replace, Rename and New terminal, …". Detail: "Delete, Replace and
  closing a tab show in the list itself" becomes "Delete and closing a tab show in the list itself", and "A confirmed
  Delete or Replace drops the session's numbers" becomes "A confirmed Delete drops …". An agent's Replace never advances
  the app's number.
- **R-X79PX.** Current: "confirmed Delete, Replace's source removal, and accepted listings". New: "confirmed Delete, a
  Replace once the marked agent is known to be stopped, and accepted listings". Detail item 3: "Confirmed Delete." New
  item: "A Replace, once the old agent is known to be stopped. It clears only that agent's mark." Item 4, add: "or one
  that shows another agent from a later launch than the mark's".
- **R-13P8M.** Current: "`farhelm agent notify` upserts the blocked row". Add: "with the reporting agent's ID and launch
  number".
- **R-PR742** and **R-DGZFS**. Add to each summary: "None of this carries over to another agent. When a listing, or a
  mutation reply that isn't from an older launch, names another agent than the cached row, take its status, flags and
  failed run as they are. A mutation reply from an older launch of another agent changes none of them, not even with an
  authoritative `unknown`, and a Rename's keeps only its title (R-86HKJ)." R-DGZFS: in the summary "An authoritative
  `unknown` replaces them regardless of launch order." becomes "An authoritative `unknown` about the same agent replaces
  them regardless of launch order." The detail's "An authoritative `unknown` replaces them all" changes alike.
- **R-7GK73** (INTERNALS). Summary, current: "(revision bump, blocked-alert withdrawal)" New: "(revision bump,
  withdrawal of that agent's blocked alert)". Detail, current: "withdraws the session's held blocked alert" New:
  "withdraws the held blocked alert of the agent whose mark it was". Add: "A report of another agent that takes the
  mark's place removes the earlier mark in this sense, so it withdraws that agent's alert too."
- **R-5D6N1** (INTERNALS). Summary, current: "Pins live in `session_pins` keyed by (host_id, session_id) with a NOT NULL
  signed position." New: "Pins live in `session_pins` keyed by (host_id, session_id) with a NOT NULL signed position.
  Ties are ordered by (position, host_id, session_id)." Detail: "New writes make no ties. A Replace of an older Farhelm
  that failed between its copy and its Delete can have left some." The summary group "Replace and Delete" holds only
  Delete's rules then, so retitle it "Delete".
- **R-GBQAC, R-5PSB5, R-4NS6X.** Remove all three. Nothing is copied any more, because nothing moves. Retire the IDs in
  `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`. R-5PSB5 is the only rule that states the pin tie order,
  which R-5D6N1 takes over.
- **R-M52H9.** Current: "keyed by (entry, session) with the latest report time". New: "keyed by (entry, session) with
  the latest report time and the reporting agent's ID (none for a session's first agent) and launch number".

#### `crates/farhelm-helm/src/sessions/`

- **R-JEEEJ.** Current: "An ordinary create, Replace's included, whose answer is lost or unusable after it was sent gets
  504 without the marker." and "A sent Restart with a lost or unusable answer before the bound gets 500 with
  `HelmMarker::RestartUnconfirmed`." New: "An ordinary create whose answer is lost …" and "A sent Restart or Replace
  with a lost or unusable answer before the bound gets 500 with its unconfirmed marker." Detail: drop "a Replace's
  included". Its last paragraph begins: "For Restart and Replace, only loss of a usable answer to the mutating request
  before the bound gets the unconfirmed marker with Internal. A failed preliminary read gets no such marker. An explicit
  supervisor timeout is a definite failure for Restart. For Replace its typed outcome decides."
- **R-HHW48**, detail. Current: "Replace, an agent's Delete and environment Delete never force and never carry a marker.
  They answer 409, or a plain conflict for an agent." New: "An agent's Delete and environment Delete never force and
  never carry a marker. They answer 409, or a plain conflict for an agent. Replace isn't a Delete and never offers
  Delete's overrides. Its refusal for want of the permission to end an agent that Farhelm can't judge has a marker of
  its own, which only the helm sets (`crates/farhelm-proto/CONTRACT.md`, "What a Replace names and allows")."
- **R-86HKJ.** Current: "create seeds, Restart and Rename store the newest known launch." New: "create seeds, Restart,
  Replace and Rename store the newest known launch." Detail: a Replace that failed after the stop may also have moved
  the launch number and has to be followed by a fresh listing.
- **R-33B77.** Current: "The final create dispatch reads hook-setup consent from the resolved launch kind;". New: "The
  final create or Replace dispatch reads hook-setup consent from the resolved launch kind;".
- **R-FG7RX, R-1WES3, R-APG16.** Remove, and retire the IDs in `spec-lore/crates/farhelm-helm/src/sessions/HISTORY.md`.
  There is no create that could return the source, no second key, and no Delete whose notice could be carried.
- **R-WBB7X.** Rewrite. The ID can stay, since it is still "what a Replace says when it fails part-way". Retitle "What a
  failed Replace says". New summary: "A Replace that doesn't succeed says what is known, by the supervisor's typed
  outcome and never its text: nothing was stopped; the old agent was stopped, and whether Restart can bring it back;
  Farhelm can't tell whether the new agent started; the new agent started but that couldn't be saved; or nothing is
  known, also after a lost reply (R-JEEEJ). Once the new agent's start is saved, a later failure is a notice and not a
  failed Replace. Never claim more than the outcome says. The app and an agent's command have words of their own. The
  app shows no session ID." Detail: section 1's table, one line each. History: the two R-WBB7X decisions of 2026-12-29
  and 2026-12-31 on naming IDs were about two sessions and no longer apply.
- **R-43TD4.** Detail. Current: "Replace with creates then deletes the source under exactly Replace's contract". New:
  "Replace with follows exactly Replace's contract". Also replace "used in place of the source's live row" with "used in
  place of the session's saved settings", and add: "`with` may not carry an `intent_key` (400)".
- **R-ENS24.** Current: "is refused with `Conflict` before create or delete runs." New: "is refused with `Conflict`
  before the host is asked."
- **R-05VEM.** Current: "Successful session deletion or replacement closes its tunnel listeners and relays". New:
  "Successful session deletion closes its tunnel listeners and relays". Its test
  `replacement_closes_old_tunnel_after_the_new_session_exists` turns into the opposite. Detail: "Closing covers the old
  session's listeners" becomes "Closing covers the deleted session's listeners".
- **R-8K2DW** (INTERNALS). Current: "through agent stop or restart and host disconnect". New: "through agent stop,
  restart or replacement and host disconnect". Detail: "survives the agent's stop and restart" becomes "survives the
  agent's stop, restart and replacement".
- **R-QT4W7** (INTERNALS). Rewrite. New summary: "Replace reads the session live and sends the host one request. The
  request carries the launch number from that reading and the agent ID, and the helm refuses first if the agent, the
  launch settings or a number the row was certain of differ from what the app showed. For an agent's request it compares
  the agent and any copied launch with the card, never the number. For a direct Error not shown ended it also carries
  the failed run, or that the run was unknown. Consent to stop a working agent and consent to end one that can't be
  judged are separate. The supervisor compares everything again under the session's lock, before it stops anything."
  Detail: retitle "Replace is one request". Keep the reasons for a live reading, the legacy refusal and the
  `expected_launch` of a YOLO answer. What Create and Replace both check is one function.
- **R-JA8WQ** (INTERNALS). New: "In a session-owned environment, Replace reports `Sealed` as “being deleted”." The new
  operation refuses a sealed supervisor before anything stops (`admit_relaunch`). Detail: "Beyond R-SQ92G: this is the
  wire name it maps. `NotFound` is an ordinary refusal."
- **R-D3VHJ** (INTERNALS). Remove "; Replace shares the successful local cleanup after inheriting its pin", and from the
  detail "the local cleanup tail Replace runs after inheriting the pin is `forget_deleted_session`".
- **R-2MM5W** (INTERNALS). Add: "For Replace it travels in the Replace request, also beside the launch."

#### `crates/farhelm-helm/src/notices/` and `environment/`

- **R-068V0.** Current, first sentence: "Save each Delete or Replace cleanup notice once per host and session". New:
  "Save each Delete cleanup notice …". Current, last sentence: "except an agent's Replace that leaves or may leave both
  sessions (R-5ET5A)". New: "except an agent's Replace that stopped or may have stopped the old agent without a new one
  confirmed as started and saved (R-YMJV2)". Detail: drop "This includes Replace's source Delete", the sentence on a
  source "already gone before the replacement was created", and the same "both sessions" wording in two places.
- **R-T383X.** Keep "Delete and Replace cleanup notices". Notices saved by an older Farhelm are still there.
- **R-8X42V.** Current: "The blocked-agent instruction sent on every create and Restart follows" New: "The blocked-agent
  instruction sent on every create, Restart and Replace follows". Detail, current: "every create and Restart, follows"
  New: "every create, Restart and Replace, follows".
- **R-PZ5XH** (INTERNALS). Summary, current: "holds held alerts (one per session and kind)" New: "holds held alerts (one
  per session and kind, with its agent)". Detail, current: "a session's spell ending or mark clearing, per session and
  kind" New: "a session's spell ending or mark clearing, per session, kind and agent".
- **R-30P76** (INTERNALS). Current: "a repeat keeps the earlier due time." New: "a repeat keeps the earlier due time,
  except that an alert of another agent counts as new." Detail, add: "It takes the held one's place with its own start
  and due time."
- **R-898F6** (INTERNALS). Current: "comparing with the start keeps them off later spells." New: "comparing with the
  start and the agent keeps them off later spells and another agent's alert."
- **R-KXXRN** (INTERNALS). Current: "withdraws it only if it finds its session over." New: "withdraws it only if it
  finds its session over or with another agent from a later launch."
- **R-AQNXK** (INTERNALS). Current: "removal discards it;" New: "removal or another agent in the session discards it;".
  Detail, add: "Another agent's first listing starts over even if it reads unknown. The old agent's held alert is
  withdrawn, and a wait of the new one is a new spell (R-5M4P1)."
- **R-JT5RA** (INTERNALS). Current: "(id, title, raw status, injected monotonic time)" New: "(id, agent ID, title, raw
  status, injected monotonic time)". Detail, current: "projection of session id, title and raw status" New: "projection
  of session id, agent ID, title and raw status".
- Add one entry for these alerts to `spec-lore/crates/farhelm-helm/src/notices/HISTORY.md`: until now a session had one
  agent, so the session was enough.
- **R-AW5H3** (INTERNALS). Current: "mark only the asking session blocked". Add: "for the agent that reported, and drop
  the report if the session has another agent from a later launch".
- **R-8KXJG** (`environment/CONTRACT.md`). Summary, current: "Before asking the supervisor, an environment session
  Delete denies the session's pending cards, waits its turn" New: "Before asking the supervisor, an environment session
  Delete refuses a request made for an agent that the helm knows has been replaced. Then it denies the session's pending
  cards, waits its turn". Detail, new first bullet: "refuses, denying nothing, if the helm knows that the session has
  another agent than the one the request names;". Last bullet, add: "The request names the agent too, and the supervisor
  compares it before it deletes or seals anything."
- **R-7GYHB** (`environment/CONTRACT.md`). Detail. Current: "one left by a failed Replace". New: "one left by a failed
  Replace of an older Farhelm".
- **R-5TV3R** (`environment/INTERNALS.md`). Current: "no transparent recovery of failed Replaces". Remove the clause.
  Routine.

#### `crates/farhelm-supervisor/src/store/CONTRACT.md`

R-1WTF6, R-6F34G, R-D2PVJ, R-ZRWZT, R-N0C8H stay true. "In-place Replace" becomes "Replace". In R-ZRWZT one sentence
uses both words with different meanings ("outside Restart with and an in-place Replace … Replace, Replace with, Clone …
never inherit"). Both stay true after the rename.

#### The agents' command, the protocol and the launcher's memory

**R-0RPAD**, whole rule, heading "An agent's Replace". Current summary: "An agent's Replace sends the same source,
Delete guard and any copied launch on `CreateSession` and `DeleteReplacedSession`. […] A failed launch that leaves a
session behind returns its ID in `AgentReplacementRetained`." New summary:

> - R-0RPAD: An agent's Replace says that an agent asked and names the real folder that was approved. The supervisor
>   refuses when the saved launch has changed from the one in the request, which is the card's if the request copies it
>   (R-2TJWS). It also refuses when an agent command is in flight on the session, when the launch was never confirmed,
>   or when a startup process of the agent may still be running. These refusals come before Farhelm stops or settles
>   anything. It refuses as well, before it stops the session's agent, when it finds another agent's launch at the
>   session's launch number or later. Tabs don't count.

Detail: an agent may replace a session that could be resumed, which a marked Replace may not (R-M429Y). The saved launch
is compared before the host's trust setting is applied. The command in flight is tried for and never waited for
(R-3GFG3). Later checks can still refuse after an unfinished launch's startup process was ended, as in Restart. Drop the
paragraphs on the two steps and on a retained session, and the test
`agent_replace_create_requires_its_source_and_guard`.

**R-M429Y**, whole rule. Current summary: "Marked Restart and both halves of marked Replace carry the batch precondition
through YOLO answers, […] Each half of Replace drains reports, refuses a source that can resume or can't be verified
even where Delete's guard allows stopping it, and enforces that guard (…)." New summary:

> - R-M429Y: Marked Restart and marked Replace carry the batch precondition through YOLO answers, refusing changed
>   actions and any resume with an active or unknown goal. Before it stops anything, a marked Replace drains reports and
>   refuses a session that can resume or can't be verified, even where the user agreed to end an agent that Farhelm
>   can't judge (fields, unverifiable cases and version gate in detail).

Detail: replace "For Replace, `CreateSession.bulk_replace` names … on that source." with "For Replace, the request says
that it is one of a batch." Replace "Before each half of Replace it drains" with "Before a Replace it drains", and "even
where the Delete guard allows stopping that run" with "even where the request allows stopping that run". Replace "Before
creation the Delete guard must still match … need not leave two sessions." with "The run check still matches a run that
has since ended (R-399SH). A refused row stays as it was. Its own Replace can go ahead." The unverifiable cases and both
accepted gaps stay word for word, since the maintainer confirmed them on 2026-12-28.

**R-6HNVR**, detail. Current: "`CreateSession` and `RestartSession` carry the observation as `goal_consent`." New:
"`CreateSession`, `RestartSession` and the Replace request carry the observation as `goal_consent`." Current: "For a
named create it sends the directory, resolved launch and named start." New: "For a named create, or a Replace with that
names a conversation, it sends the directory, resolved launch and named start."

**R-399SH**, detail only, two edits. Current: "The helm sends the guard from the displayed action (R-9BG71), including
on the source Delete of a Replace. In the Delete query and Replace body, `only_if_agent_ended` requests…". New: "The
helm sends the guard from the displayed action (R-9BG71). In the Delete query, `only_if_agent_ended` requests…".
Current: "The ordinary Delete query and Replace body send it as `failed_run` too." New: "The ordinary Delete query sends
it as `failed_run` too. A Replace carries the run in its own request, where `unknown` can match (new rule below)."
Change "a queued bulk Replace's run check likewise still describes a source whose run has since ended" to "a queued
marked Replace's run check likewise still describes a run that has since ended".

**New rule.** `crates/farhelm-proto/CONTRACT.md`, "Session fields". Heading "What a Replace names and allows".

> - A Replace request names the session, the launch number, the agent's ID (absent for the session's first agent) and
>   the launch settings that it acts on. The supervisor refuses, before the agent is stopped, if any of them has
>   changed. What may be stopped has three levels: only an ended agent, one that isn't working, or one that is. Ending
>   the session's own agent when Farhelm can't judge it is a separate permission, and no level implies it. A refusal for
>   want of it is told apart from every other. A verified leftover run needs neither (R-9BG71, limits in detail).
>   Nothing in the request is about tabs.

Detail: a leftover run is one of another launch, or the session's own if its runtime was lost while the session showed
its agent as ended. Another agent's at the session's launch number or later needs the separate permission, and so does a
host that doesn't answer usefully but whose process is known (R-FWBYQ). "The app sends what its row or question showed.
For an agent's request the card fixes the agent's ID and any copied launch settings (R-2TJWS). The launch number, and
the settings when the request describes a new launch, come from the helm's live reading after Allow, so a Restart while
the card waits doesn't refuse it. They still refuse a run that changes between that reading and the stop.
`--stop-if-running` alone decides what may be stopped." The launch number is the host's own, never one the helm guessed.
That also refuses a request that arrives twice, so a Replace carries no retry key. A displayed failed run has to match,
as for Delete (R-399SH), with one exception: `unknown` is accepted if the request also gives the separate permission and
the host still can't identify the run. If it now can, it refuses. Cite R-9BG71 and R-FWBYQ. `--stop-if-running` gives
the highest level and the separate permission.

**New rule.** Same place. Heading "How a Replace ended".

> - A Replace answers with a typed outcome, never one to be read from its message: the session's agent wasn't stopped,
>   and whether only the separate permission was missing; old agent stopped, or possibly stopped, and no new one
>   started; start failed and the old record is back, or couldn't be put back; unclear whether the new agent started;
>   new agent started but that couldn't be saved; new agent started and a later step failed (a success with a notice);
>   or nothing known. No message claims more than its outcome.

Detail: which outcomes say whether Restart is offered. A lost connection is a case of its own and isn't one of these.
"Nothing stopped" is what the launcher treats as not launched (R-QH0VN). The hello excludes peers without the message
(R-5ED51).

**New rule.** Same place. Heading "Which agent a session has".

> - `SessionInfo` carries the ID of the session's agent, absent for its first one. A Restart keeps it and a Replace
>   changes it. It is load-bearing (R-BHMV9): receivers use it to drop what belonged to the previous agent, and Stop,
>   Restart, Delete and Replace name the agent they were made for, so that an answer doesn't reach another one. "First
>   agent" is a value of its own in these requests, distinct from "no check". Only a Stop whose card couldn't describe
>   its target sends "no check" (R-CPAAY). Nobody may take a session that couldn't be read for one with its first agent.

Detail: listings tell a Replace from a Restart by it. A changed ID shows that a Replace recorded its launch, not that
the new agent started. Undo brings the previous ID back. The Stops inside a grouped Stop and suspend carry it as well
(R-RTG00).

**R-QEZRK**, summary and detail. Current: "On a fresh create the first prompt's ID is `initial-` followed by the prompt
record's ledger ID." New: "On a fresh create or a Replace the first prompt's ID is `initial-` followed by the prompt
record's ledger ID." In the detail: "On a fresh create or a Replace the supervisor uses […] even when the stream opens
before the reply. A Replace starts a new record, so the new agent's ID never equals the old one's."

**R-MDQ4B**, summary. Current: "replaces an explicitly named session." New: "replaces the agent of an explicitly named
session, which keeps its ID."

**R-YAQJ3**, whole rule. Current: "On success replace prints only the new session's id on stdout, and one escaped
`replaced <old id> with <new id> "<title>"` line and any cleanup notice on stderr." New:

> - R-YAQJ3: On success replace prints only the session's id on stdout, which is the one it was given. One escaped line
>   on stderr says that this session has a new agent and keeps its id, and not to delete it. Any notice follows.

Detail: why the line warns (R-ZZXEG's exception). After a lost reply the command says to stop and tell the user what is
listed, and never advises another Replace or a Delete (R-66SF7). Drop "could miss a second agent running in the same
checkout".

**R-PQZDH**, summary and detail. Current: "Without `--stop-if-running`, delete and replace refuse a live main program or
terminal tab." New:

> - R-PQZDH: Without `--stop-if-running`, delete refuses a live main program or terminal tab. Replace refuses only a
>   live main program or one that Farhelm can't judge, since it leaves the tabs running. Both can still reap background
>   jobs left after the main program exits and end verified unreachable leftover agent runs (R-YJHT6).

Detail: the same split in its parenthesis. Keep the last sentence on background jobs.

**R-ZZXEG**, one sentence added to the summary, before "A new retirement is a decision to surface":

> After a Replace the listed ID is the new agent's, so an agent that still follows `v0.49.0-rc.8`'s advice to delete the
> old session if it's still there deletes the new agent and the tabs. Nothing refuses that (accepted risk).

Detail: the manual (#7609), no message of Replace and the warning line (R-YAQJ3) say otherwise now. After a lost reply
the old manual makes the agent stop, which is safe. Add a history entry dated 2027-01-01 to
`spec-lore/crates/farhelm/src/agent/HISTORY.md` with the maintainer's decision, and the same exception to the list in
R-6W088.

**R-RMDS0**, last sentence. Current: "Its `launch` (R-FK4GN) is additive within version 8." New: "Its `launch` (R-FK4GN)
and its agent's ID, absent for a session's first agent, are additive within version 8."

**R-X6EM7**, summary and detail. Current: "With consent to stop the agent whatever its state, a user's Delete or an
in-place Replace can still end the agent's host through its known process (R-JTD92)." New: "With consent to stop the
agent whatever its state, a user's Delete can still end the agent's host through its known process (R-JTD92). So can a
Replace with consent to end an agent Farhelm can't judge (R-FWBYQ)."

**R-75PZX**, detail. Current: "A successful Delete or Replace from this window also proves removal once the store has no
row". New: "A successful Delete from this window also proves removal once the store has no row". Add: "A changed agent
ID on a real row ends what belonged to the previous agent's main surface. In the open session the shell tabs stay
attached. A parked set whose chat stays a chat keeps its shell tabs. One whose chat becomes a terminal goes as a whole
(R-CZFGC). The shells keep running, and the pane attaches to them again on return." Summary, add after "a known
incompatible kind": "A change of agent makes the main surface afresh." The test
`replacing_a_hidden_agent_releases_the_source_without_opening_its_replacement` needs a successor.

**R-V97RC**, summary. Current: "Later creates inside an existing session-owned environment (Replace, an agent's create)
record no history." New: "Later creates and replacements inside an existing session-owned environment record no
history."

**R-6AHDZ**, summary. Current: "one window of the newest 100 creates of any kind, which each accepted session ID enters
once". New: "one window of the newest 100 creates and Replace-with launches, which each session enters once when it is
created and once more for each agent that the user gives it with Replace with". Detail: "R-VBKH2 orders such an entry."

**R-VBKH2.** Summary, add: "A Replace-with entry sorts right after the newest entry there was when it was recorded, in
either order." Detail, after "No arrival counter or zero-valued synthetic sequence is used.": "A Replace-with entry is
the one exception, since its session's own values are as old as the session. It copies the sequence and the creation
time that are highest in the partition at that moment, its eviction frontiers included (its session's own if there are
none), and gets a tie number one higher than any entry or frontier with that sequence or that time, and at least 1.
Ordinary creates have tie number 0. A higher tie number sorts newer, and the session ID decides after that. Recent
folders keep the tie number of the entry that ordered them and compare it before the session ID too, in their order,
their refinement and their eviction. A copied sequence never counts as missing, so such an entry never switches the
order unless the partition has switched already. The host's next create has a higher sequence and sorts after it."

**R-2BTA1**, detail, add: "Both frontiers include the tie number of a Replace-with entry (R-VBKH2)."

Add one entry for these three to `spec-lore/crates/farhelm-helm/src/launches/HISTORY.md`: the session's own place in the
order is as old as the session, so a kept session would teach the launcher nothing. If the code gets another order
(section 2), these texts follow it.

**R-9JKB8**, detail. Current: "Replace with offers agent, model, effort, permission and session name and replaces the
session." New: "Replace with offers agent, model, effort, permission and session name and replaces the session's agent."

**R-VKBN0**, detail. Current: "serves ordinary, named, fresh-checkout, new-environment and Replace-with creates". New:
"serves ordinary, named, fresh-checkout and new-environment creates and Replace with".

**R-QH0VN**, detail, one sentence added: "A Replace with that was refused before the agent was stopped is settled the
same way. No other outcome is."

**R-6YTCT** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), summary sentence and a paragraph in the detail. No
current text.

> When a session's agent is replaced, an upload, paste or recording started for the previous agent is not inserted for
> the new one. An uploaded file stays on the host and the user is told where. A recording stays on its bar (R-27FD6).
> Shell tabs' uploads and the kept draft's attachments are unaffected.

### Concerns

- Older or newer components (R-3BX7G): yes. New messages, a field that receivers have to obey and, later, removed ones,
  with a protocol version for each PR that needs it. Helm and supervisor of different versions don't connect, as today.
- Running hosts and their formats (R-6D400): no change. Replaced agents now get tags of version 3, which an older
  supervisor can't read. The report says what that means for going back.
- What survives a restart (R-ZM4W8): yes. The helm's blocked mark and launch history also record the agent, which needs
  a new version of its database. Rows from before count as the session's first agent. The saved session list carries the
  agent's ID. Nothing new is stored on the host.
- Sessions from an older Farhelm (R-QMPWJ): yes. Their agents have no ID, and the listing leaves it out. Keys for
  retries of a first agent come out as today. What the old manual taught is the exception in R-ZZXEG.
- The release site (R-RDJKN) and installing or updating (R-C5698): no.
- Commands or output that agents see: yes, section 5. The listing keeps its schema version 8 (R-K8HYX).
- Outbound connections, credentials and trust: no new one. The tabs keep the session's credential, so a request of the
  old agent is refused by the agent's ID instead.
- Destructive actions: yes, sections 4 and 5. The conversation shown in the session goes, and the tabs no longer do.
  Ending the session's own agent when Farhelm can't judge it takes an answer of its own.
- Branches on a particular agent or provider: none.
- Short UI operations: the questions stay inline. A Replace itself isn't short. It stops one agent and starts another,
  and can take longer than 20 seconds. While one that the user started runs, the session's other lifecycle actions are
  refused and its prompt box is read-only (R-DEXZZ). Tabs and other sessions stay usable.

## Release note

No release note now; ask during the release.
