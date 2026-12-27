# Follow-ups after chat restart, unsaved-conversation recovery, and failed-start cleanup changes

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of chat-restart-and-helper-cleanup
- Commit: 2a5b277b33e1bbf1f302f07a645889a36a908409
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Several chat-restart and failed-start cleanup updates were recently made:

- **Protecting unsaved conversations on plain Restart:** When Farhelm last saw a chat agent running in a newer
  conversation whose ID it could not save, plain **Restart** now refuses and names both conversation IDs instead of
  quietly returning to an older saved conversation.
- **Showing an unsaved conversation ID when nothing was saved:** When a chat session ended without Farhelm ever saving a
  conversation ID, the explanation shown for the disabled **Restart** action now names the last conversation ID Farhelm
  saw and points you to **Restart with…** (which lets you enter a conversation ID to resume).
- **Plain-language history read errors and cleaner failed starts:** Chat history read failures now explain what happened
  in plain words and suggest trying again before offering **Delete** (while explaining what **Delete** removes), invalid
  conversation IDs are rejected instead of accepted when starting a chat, and failed chat starts and restarts clean up
  leftover background processes more reliably.

Three follow-up questions came up afterward:

1. **Bulk Restart/Replace after a failed Restart with… on a chat session with only an unsaved conversation ID:** Suppose
   a chat session ended without Farhelm ever saving its conversation ID. Farhelm disables plain **Restart**, and its
   explanation displays the last unsaved conversation ID it saw and points you to **Restart with…**. At that point, if
   you select (mark) the session and run bulk **Restart/Replace** (which restarts sessions that can resume and replaces
   ones that cannot), Farhelm refuses to replace it so it does not wipe out the session and the shown ID. If you follow
   Farhelm's suggestion, try **Restart with…**, and that launch fails before the agent opens a conversation, Farhelm
   keeps remembering and displaying that same ID on the session. However, bulk **Restart/Replace** no longer refuses: it
   starts a fresh session and removes the old one along with Farhelm's only visible place showing that ID (the agent's
   own conversation files stay on disk, but the shown ID is gone). Should Farhelm leave bulk **Restart/Replace** able to
   replace the session after a failed **Restart with…**, or keep refusing bulk replacement for as long as Farhelm still
   remembers and displays the unsaved conversation ID (leaving the session's own **Replace** available when chosen
   directly)?
2. **Still-running chat agent in an unsaved conversation across a failed Restart with… followed by plain Restart:**
   Suppose a chat session has an older saved conversation ID, while the agent is still running in a newer conversation
   whose ID Farhelm has not saved — for example, because saving failed, or after you cleared the chat to start a fresh
   conversation in the same session and continued chatting in it. You run **Restart with…**; Farhelm closes the running
   agent and starts a new one, which fails before opening a conversation. If you next press plain **Restart**, Farhelm
   has forgotten the newer unsaved conversation and quietly reopens the older saved conversation with no warning — even
   though it would have remembered the unsaved conversation and refused plain **Restart** (naming both IDs) if the
   earlier agent had already ended before you ran **Restart with…**. Should Farhelm leave this narrow case alone, or
   also remember a still-running agent's unsaved conversation across a failed **Restart with…** until a new run opens a
   conversation — and if so, should a completed clear you were already chatting in on screen be remembered while a clear
   that had not yet taken effect on screen stays excluded?
3. **Anything else needed after these updates:** Beyond items 1 and 2, does anything else in the chat-restart,
   unsaved-conversation recovery, history-read error wording, invalid-ID handling, or failed-start cleanup updates need
   a fix, follow-up, or decision?

## As the user

1. My chat session ended without Farhelm saving its conversation ID. Plain **Restart** is disabled, and its explanation
   shows me a long conversation ID and suggests **Restart with…**. I try **Restart with…**, and the launch fails before
   opening anything (say because of a temporary error). Looking back at the session, nothing changed — it still shows
   that same ID and the same recovery hint, so I plan to try again later. Later I mark several ended sessions and run
   bulk **Restart/Replace**. Before my failed attempt, bulk **Restart/Replace** would have protected this session; now
   it replaces the session and wipes out Farhelm's only visible place showing the ID it was just displaying to me.
2. I am working in a newer chat conversation whose ID Farhelm has not saved yet (after a save failure, or after clearing
   the chat to start a fresh conversation I am already chatting in on screen), while an older saved conversation is
   still on record for this session. I try **Restart with…**, and the new agent fails before opening a conversation.
   When I next click plain **Restart**, I expect Farhelm either to get me back to where I was or to stop and name both
   conversations. Instead, it quietly opens the older conversation without a word — risking that I send my next message
   into the wrong context — purely because the earlier agent happened to still be running when I clicked **Restart
   with…**.
3. Plain **Restart** is greyed out on my ended chat session, and its explanation in the Restart menu shows a long
   unsaved conversation ID and tells me to enter it in **Restart with…**. I click **Restart with…** right there. The
   menu closes — taking the ID off screen — the dialog opens with an empty conversation ID field, and its help text
   tells me to look for the ID in an earlier error message that may not exist. None of the places showing that ID offer
   a Copy button, so I have to close the dialog, find the ID again, and retype or manually select it even though Farhelm
   already knows it.

## Decision

1. **Keep refusing bulk Restart/Replace while Farhelm remembers and displays an unsaved conversation ID — confident:**
   Plan a follow-up so bulk **Restart/Replace** keeps refusing to replace a chat session for as long as Farhelm
   remembers and displays an unsaved conversation ID, even after one or more failed **Restart with…** attempts. The
   refusal explains why and leaves the session's own **Replace** available whenever you deliberately choose to start
   over. Allowing bulk **Restart/Replace** after a failed attempt was turned down because following Farhelm's own
   recovery advice should never strip away protection while the session still displays the ID, and bulk confirmation
   prompts do not solve this because confirmations can be turned off in settings. Persisting unsaved IDs to disk so they
   survive restarts of Farhelm's background service on that host was turned down because it adds persistent recovery
   storage for a rare case already accepted for plain **Restart**, and adding a per-session override inside bulk
   replacement prompts was turned down because the session's own **Replace** already covers a deliberate fresh start.
   - _Limits:_
     - Restarting Farhelm's background service on the session's host forgets the remembered unsaved conversation ID,
       after which neither the screen nor bulk **Restart/Replace** knows about it (avoidable by saving unsaved IDs to
       disk across service restarts; small because it takes an unsaved conversation, a failed attempt, and a service
       restart, the session no longer shows the ID afterward, the agent's own files stay on disk, and this limit was
       already accepted for plain **Restart**).
     - If you genuinely want to discard the session and start fresh while Farhelm still remembers the unsaved ID, you
       must use the session's own **Replace** instead of bulk **Restart/Replace** (avoidable by adding an explicit
       override inside bulk replacement prompts; small because it is one extra step for a session already in an unusual
       recovery state).
2. **Remember a still-running chat agent's last shown unsaved conversation across a failed Restart with… — confident:**
   Plan a follow-up (alongside item 1) so Farhelm remembers the last conversation a still-running chat agent had shown
   on screen across a failed **Restart with…** attempt until a new run opens a conversation — including when you cleared
   the chat to start a fresh conversation and were already chatting in it on screen, while keeping a clear that had not
   yet taken effect on screen excluded. Plain **Restart** then refuses and names both conversations when an older saved
   conversation differs (and disabled **Restart** keeps naming the unsaved ID when nothing was saved) instead of quietly
   reverting to the older conversation. Leaving this boundary as is was turned down because whether the earlier agent
   was still running or had already exited before you clicked **Restart with…** should not secretly change whether
   Farhelm protects your unsaved conversation, and silently opening an older conversation risks continuing work in the
   wrong context. Remembering a clear that had not yet taken effect on screen was turned down because that new
   conversation was empty and never shown on screen, so returning to the saved conversation matches what you saw.
   Persisting unsaved IDs across restarts of Farhelm's background service on the session's host was turned down for the
   same reason as item 1.
   - _Limits:_
     - Restarting Farhelm's background service on the session's host before you recover still forgets the unsaved
       conversation ID and lets plain **Restart** resume the older saved conversation (avoidable by saving unsaved IDs
       to disk; small because it requires a failed save and a service restart before recovery, the agent keeps its own
       copy on disk, and this limit was already accepted).
     - A clear that had not yet taken effect on screen is still forgotten if **Restart with…** closes the session before
       it takes effect, so plain **Restart** returns to the saved conversation (avoidable by waiting for or separately
       recording an unfinished clear; small because the new conversation was empty and never shown on screen, so nothing
       is lost).
3. **Explicitly offer the remembered unsaved conversation ID inside Restart with…, and leave the rest of the updates as
   is — confident:** Plan a small follow-up so when a session has only an unsaved conversation ID that Farhelm
   remembers, the **Restart with…** dialog displays that ID beside the required conversation ID field, updates the help
   text to reflect it (instead of telling you to hunt for an earlier error message), and provides a keyboard-accessible
   button to insert it into the field — keeping the choice explicit and still letting you enter any other ID, without
   needing to copy and paste it from the Restart menu. Nothing else across the chat-restart, history-read wording,
   invalid-ID handling, or failed-start cleanup updates needs follow-up beyond items 1 and 2. Doing nothing was turned
   down because every user who follows Farhelm's own disabled-**Restart** advice into **Restart with…** runs straight
   into an empty field and misleading help text (after the Restart menu closes and hides the ID) even though Farhelm
   already holds the ID. Silently pre-filling the conversation ID field was turned down because choosing which
   conversation to resume should stay an explicit user action rather than quietly selecting an unverified ID.
   - _Limits:_
     - When a session also has an older saved conversation and plain **Restart** refuses while naming both IDs,
       **Restart with…** does not automatically receive the unsaved ID today, so you still copy it from the refusal
       message unless the follow-up extends the suggestion to that two-ID refusal case as well (avoidable by also
       showing the remembered unsaved ID in **Restart with…** for the two-ID refusal case; small because the case is
       rare and the follow-up can cover it if inexpensive).
     - Only the agent can tell whether a remembered conversation ID can still be reopened; if an attempt fails, Farhelm
       keeps the explanation so you can retry or enter another ID (necessary because Farhelm cannot know whether the
       agent can still reopen that conversation).
     - On the rest of the updates left as is: if a failed **Restart** leaves Farhelm unable to tell which running agent
       process belongs to the session, Farhelm warns that the agent may still be running and does not stop it (necessary
       because stopping an unidentified process risks ending unrelated work); when Farhelm cannot reach a session's chat
       agent at all to read its history, the error omits **Delete** advice even when Farhelm cannot tell whether the
       session is still running (avoidable by adding **Delete** advice there; small because **Delete** usually refuses
       when it cannot confirm the agent is stopped, and this was already accepted); and user-guide updates wait for the
       next routine documentation refresh (avoidable by editing documentation now; small because the app explains the
       behavior directly).

## Why

1. **Keeping bulk Restart/Replace protection while Farhelm remembers an unsaved conversation ID (Q3):** Trying **Restart
   with…** — the exact recovery path Farhelm recommends — should not weaken protection while the UI still displays that
   ID. Although the agent's own files remain on disk, losing Farhelm's only visible pointer to the ID makes recovery
   impractical, and batch confirmation prompts do not settle the gap because confirmations can be skipped in settings.
   The supervisor already keeps the remembered ID in `RunCells::previous_gone_conversation` (populated in
   `relaunched_entry_with` and surfaced via `status::unsaved_conversation` into `SessionInfo.unsaved_conversation`),
   whereas `check_bulk_replace` in `crates/farhelm-supervisor/src/service/core.rs` checks only `reading.conversation`
   (which is `None` after a failed **Restart with…**). Consulting `previous_gone_conversation` in `check_bulk_replace`
   before creating the replacement and again before deleting the original (including when the failed attempt left no
   runtime, while keeping existing checks for current and unread conversation reports) and updating `R-BQ832` /
   `R-M429Y` takes a few lines with no new state or protocol fields.
2. **Remembering a still-running chat agent's last shown unsaved conversation across a failed Restart with… (Q4):**
   Never silently reverting to an older conversation is the promise of plain **Restart**, and whether the previous agent
   process exited just before **Restart with…** or was still running when Farhelm closed it is an internal distinction
   no user could anticipate. In the code, `restart_direct_session` closes a live runtime as `Link::Closed` rather than
   `Link::Gone`, so `relaunched_entry_with` calling `status::gone_conversation` (which checks
   `reading.status.host_missing()`) drops the ID and stores `previous_gone_conversation = None` — even though
   `gone_conversation`'s own comment notes it was intended to carry across a just-closed runtime. Carrying the closed
   runtime's last published conversation across `relaunched_entry_with` (plus any unsaved conversation read from a
   surviving earlier launch host that **Restart with…** is about to end) is roughly 15–20 lines with no new state and
   fixes both the older-saved-conversation and nothing-saved cases together. Two Round 2 code corrections are worth
   preserving for implementation: first, `core.rs:13711-13716` does attempt `commit_direct_conversation` before
   dispatching even a named **Restart with…** (correcting the chair's Round 2 debate note), so hitting Q4 requires that
   save attempt to fail too — rarer, but still wrong to silently revert. Second, the `opening_unsaved` filter that
   excludes an uncheckpointed `/clear` lives on `CoreStatus.conversation` at `runtime.rs:2961`, not on
   `DirectReading.conversation` (which reads the driver directly); carrying over `CoreStatus.conversation` preserves a
   completed `/clear` already shown on screen while keeping an uncheckpointed `/clear` excluded (`R-BWGME`) and leaving
   separate transcript consistency checks that need to see a pending clear untouched.
3. **Explicitly offering the remembered unsaved conversation ID inside Restart with… and leaving the rest as is (Q5):**
   The whole reason Farhelm carries and displays `SessionInfo.unsaved_conversation` is to help the user recover that
   conversation via **Restart with…**, yet clicking **Restart with…** from the Restart menu closes the menu (hiding the
   ID), opens an empty conversation field, and shows generic help pointing to a possibly nonexistent earlier error
   message — with no Copy button on any of the surfaces showing the ID
   (`crates/gui/farhelm-gui/src/session_list/restart.rs`, `crates/gui/farhelm-gui/src/session_pane/card.rs`).
   `LaunchDraft::restart_with` already receives `session: &SessionInfo` containing `unsaved_conversation`, discards it,
   and lets `required_conversation_help` render the static fallback line. Retaining `unsaved_conversation` as an
   explicit suggestion beside the required field with accurate help wording and a keyboard-accessible insert button
   requires no new host storage or protocol fields, reuses existing validation and submission, and avoids silently
   pre-filling an unverified ID (`R-C7SQB`). If cheap, the follow-up can also pass the unsaved ID in the two-ID
   plain-**Restart** refusal case. Across the rest of commits `#6830`, `#6836`, `#6838`, and `#6849` (including the
   landing fix adding `unsaved_conversation` to `Actionable` stale-click checks), no other gaps remain; separate items
   (`review_feedback_queue/terminal-process-errors-look-like-host.md`,
   `review_feedback_queue/restart-help-cites-missing-conversation-id.md`) and user-guide updates
   (`website/src/content/docs/docs/using/stop-restart-resume.mdx`) are already tracked elsewhere.

## Where the members differed

- **Q3 (bulk Restart/Replace after a failed Restart with…):** All three members agreed from the start in Round 1 with
  confidence on Option B (keep refusing bulk replacement while Farhelm remembers and displays the unsaved conversation
  ID). The best argument against is that someone deliberately cleaning up ended sessions in bulk has to use the
  session's own **Replace** instead, while the agent's own files on disk were never deleted.
- **Q4 (still-running chat agent in an unsaved conversation across a failed Restart with…):** All three members picked
  Option B in Round 1, but Member A was `unsure` (questioning rarity, whether the boundary was deliberate, and noting
  the save attempt before **Restart with…**) and members differed slightly on `/clear` (Member A initially treated every
  `/clear` the same way, whereas Members B and C kept an uncheckpointed `/clear` never shown on screen excluded while
  preserving a completed `/clear` already shown). In Round 2, all three converged with confidence on Option B —
  preserving the last conversation shown on screen (including a completed `/clear` and any unsaved conversation
  recovered from a surviving earlier launch host ended by **Restart with…**) while keeping an uncheckpointed `/clear`
  excluded. Members A and B also corrected two code facts from the chair's Round 2 note: `core.rs:13711-13716` does call
  `commit_direct_conversation` before even a named **Restart with…**, and the `opening_unsaved` filter lives on
  `CoreStatus.conversation` (`runtime.rs:2961`), not `DirectReading.conversation`. The best argument against is rarity:
  because `commit_direct_conversation` runs before **Restart with…**, reaching this failure requires two failed saves
  followed by a failed **Restart with…** and then plain **Restart**, so if implementation proved unexpectedly complex,
  leaving and documenting the boundary would be reasonable.
- **Q5 (anything else needed after `chat-restart-and-helper-cleanup`):** In Round 1, Members A and C picked Option A
  (confident, nothing else needed beyond Q3 and Q4) while Member B picked Option B (confident), pointing out that
  following the disabled-**Restart** advice into **Restart with…** opens an empty conversation field with generic help
  pointing to an earlier error message even though `LaunchDraft::restart_with` already receives the unsaved ID. After
  the chair verified that finding for Round 2, both Members A and C moved to Option B with confidence — Member C also
  noting that clicking **Restart with…** from the Restart menu closes the menu and takes the ID off screen, and Member A
  noting the follow-up should consider forwarding the unsaved ID in the two-ID refusal case too if cheap. The best
  argument against is that this recovery path is reached only when a conversation was never saved, and on the recovery
  card the ID text may be selectable with the mouse — though the Restart menu closes on click and the help text is still
  misleading.

## Members' answers

### Q3: A, first answer

#### As the user

My chat's process died and its conversation was never saved. Farhelm shows me the conversation's ID and suggests Restart
with…. I try it and it fails, perhaps because the network is down. The row still shows the ID, so I plan to try later.
Then I mark several dead sessions and choose Restart/Replace. Farhelm deletes this one, and the ID goes with it. Before
my attempt, Farhelm would have refused. I'd be angry that following its advice removed the protection.

#### Decision

While Farhelm still remembers an unsaved conversation for a session, Restart/Replace on several sessions leaves that
session alone and says why. The session's own Replace still starts it over when I choose that.

#### Why

A failed attempt to recover something shouldn't make it easier to lose. The agent's copy survives on disk, but without
the ID most people couldn't find it.

The refusal and its wording already exist and already point to the session's own Replace. The check only needs to
consult the remembered ID as well as the current run's. It must keep the existing check too, which covers a case where
the ID is deliberately not shown. That is a few lines, one rule change and a test, with no new state.

The planned confirmation before batch replacements doesn't settle this. It can be skipped in settings, and it wouldn't
explain why this session was protected a minute earlier.

#### What the user would still run into

- Restarting Farhelm's background service on that host forgets the ID, and the session can then be replaced in a batch.
  Nothing fundamental requires this. Removing it means storing the unsaved ID. It needs an unsaved conversation, a
  failed attempt and a service restart, the row no longer shows the ID by then, and the agent's copy remains. The
  maintainer accepted this forgetting for plain Restart.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

Farhelm shows me the ID of a conversation it couldn't save. I try to reopen it, but the agent fails to start. Later I
mark several ended sessions and use Restart/Replace. I'd be surprised to lose the very session that still tells me how
to recover my conversation.

#### Decision

Keep refusing bulk replacement while Farhelm knows about that usable unsaved conversation. Explain why and leave the
session's own Replace available if I deliberately want to start over.

#### Why

A failed attempt gives Farhelm no new evidence about which conversation the agent opened. It shouldn't weaken the
protection the session had before I tried the suggested remedy.

The agent's files surviving is little consolation if I lose my only practical way to identify the conversation. A batch
confirmation also doesn't settle this. Confirmations can be skipped, and the same batch action previously protected the
same conversation.

The supervisor already retains the observation. Its bulk check should consider that evidence before creating the
replacement and again before deleting the original, including when the failed attempt left no runtime. Keep the existing
protections for current and unread conversation reports too.

#### What the user would still run into

Someone who really wants a fresh session must choose Replace individually. That extra action is avoidable with a
separate explicit override in the batch question, but it's a small cost for a session already in an unusual recovery
state.

The previously agreed limit on remembering an unsaved ID across a supervisor restart remains. This protection applies
while Farhelm still knows the ID.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

My chat session ended without Farhelm ever saving its conversation. On screen, Restart is greyed out and tells me the
last conversation Farhelm saw was `<id>`, pointing me to **Restart with…**. I follow that advice, try **Restart with…**
with `<id>`, and the launch fails before opening anything. Looking back at the session, nothing on screen changed—it
still shows `<id>` with the same guidance. Later I mark several dead sessions and press bulk **Restart/Replace**. Before
my failed **Restart with…**, bulk **Restart/Replace** protected this session from being wiped out. Now, while the screen
still displays `<id>`, it starts over and deletes the session along with Farhelm's only visible pointer to that ID. I
would feel blindsided.

#### Decision

Make bulk **Restart/Replace** keep refusing to replace a chat session for as long as Farhelm remembers and displays its
unsaved conversation ID, even after a failed **Restart with…** attempt.

#### Why

Actions should match what is on screen (Principle 4) and shouldn't work in one case and break in an identical-looking
one for an internal reason the user could never guess (Principle 13). Trying **Restart with…**—the exact recovery path
Farhelm recommends—should never strip away bulk-Replace protection while Farhelm still holds and shows that ID. Even
once batch replacement confirmations land (and especially when confirmations are skipped), silently downgrading a
protected session to replaceable after a failed retry breaks the promise that failed restarts keep the old conversation.
The fix is tiny and low-complexity: `check_bulk_replace` in `service/core.rs` only inspects `reading.conversation`,
while `entry.run.previous_gone_conversation` (and `status::gone_conversation`) already sit right beside it. Adding that
check and updating `R-BQ832` / `R-M429Y` adds no new state or protocol fields.

#### What the user would still run into

Restarting Farhelm's supervisor on that host forgets the in-memory unsaved ID, so after a supervisor restart neither the
UI nor bulk **Restart/Replace** knows about it. Avoidable by persisting unsaved IDs to disk, but small and already
accepted at planning.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm in a chat whose latest conversation Farhelm failed to save. I use Restart with… to go to another conversation, and
that start fails. I press Restart, expecting to return to where I was or to be told why not. Instead an older
conversation opens without a word. I might type into it before noticing. This is hard to reach, though: Farhelm tries to
save the conversation again during Restart with…, so that must fail too, or I must have cleared the chat a moment
earlier.

#### Decision

Remember the conversation the running agent was in, just as for an agent that had already ended. Plain Restart then
stops and names both conversations. Treat a just-cleared conversation the same way. Do it in the same small follow-up as
Q3.

#### Why

Whether the old process was still alive is something the user could never connect to the result. The plan's goal was
that Restart never quietly goes back to an older conversation than the last one seen, and this case wasn't among the two
limits the maintainer accepted.

Alone, it might be too rare to bother with. But the maintainer's stated reason for skipping such cases was "extreme
complexity", and this looks small. At the handover, Farhelm would keep the last conversation it saw whether or not the
process was alive. The refusal that names both already exists.

If it proves to need more than that, leave it and record the limit.

#### What the user would still run into

- Restarting Farhelm's service on the host forgets the unsaved ID. Storing it would fix that. It is rare, the agent
  keeps its copy, and the maintainer accepted it.
- A clear whose process disappeared before the switch was saved still returns to the saved conversation. Keeping that ID
  as well would fix it. It is rare, a just-cleared conversation holds little, and the maintainer accepted it.

#### Doubts

The current boundary was deliberate, and I haven't tested the change. Someone could reasonably accept the case on rarity
alone.

Option: B Confidence: unsure Limits: small

### Q4: A, final answer

#### As the user

I'm working in a chat whose latest conversation Farhelm failed to save. I try Restart with…, and the new agent fails to
start. I press Restart and expect to get back to my work, or to be told why not. Instead an older conversation opens
without a word. If I had just pressed clear and the screen still showed the old conversation, returning to that one
would be fine.

#### Decision

Remember the last conversation the running agent had shown me, even when Restart with… fails. Plain Restart then stops
and names both conversations. A clear that hadn't taken effect on screen doesn't count. One that had does.

#### Why

Whether the old process was still alive shouldn't decide if I'm warned. The maintainer agreed that Restart continues the
last conversation the agent reported, with "extreme complexity" as the reason to make exceptions. This is a small change
beside Q3, with no new kind of state.

One fact from the chair is incomplete. Farhelm does try to save the running conversation again at the start of every
Restart, a named one included (`core.rs:13711`, before `restart_direct_session`). So a clear that is already on screen
is normally saved by then, and this case needs that save to fail too. That makes it rarer, but doesn't change what is
right.

A detail for whoever builds it: the combined reading (`DirectReading.conversation`) does include an unfinished clear.
The published status (`status.core.conversation`) leaves it out, so that is the one to carry over, as C proposes.

#### What the user would still run into

- Restarting Farhelm's service on the host forgets the unsaved ID. Storing it would fix that. It is rare, the agent
  keeps its copy, and the maintainer accepted it.
- A clear that hadn't taken effect on screen is forgotten, and Restart returns to the saved conversation. Remembering it
  would remove this. The new conversation is empty and was never shown, so nothing is lost.

#### Doubts

None that would change the decision. If the change turns out to be large, the rarity would justify leaving it.

#### What changed

I'm now confident. I had wanted to treat every clear the same way. C's distinction is better, because it follows what
was on screen and matches how Farhelm already treats an unfinished clear.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I've been working in a newer conversation. I try Restart with… and the agent fails to open the conversation I requested.
When I try ordinary Restart, I expect to get back to my work or be told why I can't. I wouldn't expect the answer to
depend on whether the old agent happened to exit before I clicked.

#### Decision

Remember the last conversation Farhelm actually saw across failed Restart with… attempts, including a conversation
opened by `/clear` that Farhelm could still identify when it stopped the old agent. Refuse plain Restart on a mismatch
and give me both usable IDs to choose from.

#### Why

Naming a conversation expresses an intention. Only the agent opening it establishes that the switch happened. Silently
returning to an older conversation risks continuing work with the wrong context.

The distinction in the code is whether the old connection was already gone or Farhelm closed it itself. In the latter
case Farhelm can still read the conversation alongside the transcript it carries forward. Preserve that observation
across repeated attempts until a newer conversation report supersedes it.

This also covers a conversation recovered from a surviving earlier launch. Its origin shouldn't change the decision.

#### What the user would still run into

A `/clear` whose switch was already lost with its process before Farhelm could recover it remains subject to the agreed
exception. A clear that never opened a conversation supplies no new ID.

The supervisor can still forget an unsaved ID when it restarts. Persisting recovery evidence separately would remove
that limit. It requires the unusual combination of an unsaved switch and a supervisor restart before recovery, and was
expressly excluded at planning.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I clear a conversation, start working in the new one, then try Restart with…. That fails. If ordinary Restart opens the
conversation I deliberately left, I could send my next instruction into the wrong context before noticing.

Whether the previous agent was still running when I clicked shouldn't change which conversation Farhelm remembers.

#### Decision

Preserve the latest conversation Farhelm had made available to me across failed Restart with… attempts. Include a
completed `/clear`, exclude a switch that never became available, and refuse plain Restart with both usable IDs when the
saved conversation differs.

#### Why

The risk is continuing work in the wrong conversation. The existing recovery mechanism can protect against that without
automatically choosing either ID.

Two corrections to the brief matter. The caller in `core.rs:13716` invokes `commit_direct_conversation` before
dispatching even a named Restart with…. A failed save can still leave the mismatch.

Also, `DirectReading.conversation` reads the driver's conversation directly. The filter excluding an uncheckpointed
clear is on `CoreStatus.conversation` in `runtime.rs:2961`. Preserve the published conversation across the handover.
Keep the separate transcript consistency checks that need to see a pending clear.

#### What the user would still run into

A supervisor restart can still forget the unsaved ID. Avoiding that requires persistent recovery evidence. It is small
given the combination of a failed save and a supervisor restart before recovery, and was accepted at planning.

An unfinished clear can disappear before becoming available. Preserving it would require completing or independently
recording the switch.

#### Doubts

None.

#### What changed

A was correct about the additional save attempt. That narrows the problem without changing my decision. C persuaded me
to make the distinction between a completed clear and an unpublished one explicit.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

My chat session has an older saved conversation `A`, and the agent is currently running in a newer conversation `B` that
Farhelm hasn't saved yet (because a database write failed, or after a `/clear` I am already chatting in). I run
**Restart with…**—say to switch models on `B` or try another ID—and the new agent fails before opening a conversation.
When I next press plain **Restart**, I expect Farhelm either to stay safe and warn me about `B` or tell me what
happened. Instead, it silently drops me back into the older conversation `A` with no warning and no mention of `B`, even
though it would have remembered `B` and refused if the earlier agent had exited a second before I clicked **Restart
with…**.

#### Decision

Remember a still-running chat agent's unsaved conversation across a failed **Restart with…** until the new run opens a
conversation, so plain Restart refuses and names both IDs instead of silently reverting to an older saved one (and
disabled Restart still names it when nothing was saved). Keep excluding an uncheckpointed `/clear` that the user never
saw, while remembering a `/clear` that was already checkpointed and shown on screen.

#### Why

Never silently reverting to an older conversation is the whole promise of Restart and the core goal of this plan. Losing
the unsaved ID only because the previous agent was still running when **Restart with…** closed it is purely an artifact
of `status::gone_conversation` checking `host_missing()` (`Link::Gone`) while `restart_direct_session` closes a live
runtime as `Link::Closed` before `relaunched_entry_with` runs—in fact, `gone_conversation`'s own comment implies it was
meant to carry across a just-closed runtime. Fixing `relaunched_entry_with` to also carry a closed runtime's last
published conversation (`status.core.conversation`) is roughly 15–20 lines with no new state, fixes both the saved-A and
nothing-saved cases at once, and naturally excludes an uncheckpointed `/clear` (`opening_unsaved`, which viewers never
saw, matching `R-BWGME`) while protecting a checkpointed `/clear` the user was actively using.

#### What the user would still run into

- Restarting the host's supervisor before recovery forgets the unsaved ID and resumes `A`. Avoidable by persisting it,
  but small and accepted at planning.
- A `/clear` not yet checkpointed on the chat process when **Restart with…** closes it still resumes `A`. Avoidable in
  principle, but small: the user never saw the cleared conversation on screen, matching the accepted `/clear` rule.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

My chat session has an older saved conversation `A`, while the agent is still running in a newer conversation `B` that
Farhelm hasn't saved yet (after a database write failure, or a `/clear` I am already chatting in). I run **Restart
with…** and the new agent fails before opening a conversation. When I next press plain **Restart**, I expect Farhelm to
warn me about `B` and let me choose—not silently drop me back into the older conversation `A` just because the previous
agent hadn't exited before I clicked **Restart with…**.

#### Decision

Remember a still-running chat agent's unsaved conversation across a failed **Restart with…** until the new run opens a
conversation, so plain Restart refuses and names both IDs instead of silently reverting to an older saved conversation
(and disabled Restart still names it when nothing was saved). Keep excluding a `/clear` that was never saved to the chat
process and shown on screen, while remembering a `/clear` that was already shown on screen.

#### Why

Named **Restart with…** does not re-save the old conversation to the database before closing the live runtime as
`Link::Closed`, and `status::gone_conversation`'s own comment confirms it was meant to carry across a just-closed
runtime—dropping it on `Link::Closed` was an oversight from checking `host_missing()`. Carrying the closed runtime's
last published conversation (`CoreStatus.conversation`, which already filters out `opening_unsaved()` so uncheckpointed
clears stay excluded per `R-BWGME` while checkpointed clears shown to the user are kept)—and any conversation read from
a surviving earlier launch host that **Restart with…** is about to end—takes ~15–20 lines in `relaunched_entry_with`
with no new state.

#### What the user would still run into

- Restarting the host's supervisor before recovery forgets the unsaved ID and resumes `A`. Avoidable by persisting it,
  but small and accepted at planning.
- An uncheckpointed `/clear` not yet shown on screen still resumes `A`. Small and consistent with the accepted `/clear`
  rule.

#### Doubts

None.

#### What changed

Held Option B with confidence. The verified code facts resolve Member A's doubts: named **Restart with…** does not
re-save the running conversation, `gone_conversation`'s comment shows the `Link::Closed` omission was unintentional
rather than deliberate, and `CoreStatus.conversation` already draws the exact right `/clear` boundary. Also incorporated
Member B's point that an unsaved conversation recovered from a surviving earlier launch host being ended by **Restart
with…** should be preserved the same way.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I restart a chat after a disconnect. Farhelm either continues the right conversation or stops and names the two I can
choose from. If it can't read the history, it tells me to try again before suggesting Delete, and says what Delete
removes. Outside Q3 and Q4, I can't think of an ordinary situation that this work leaves broken.

#### Decision

Nothing else needs to happen. Approve the plan once Q3 and Q4 are settled.

#### Why

I read the plan, the report and its landing section, and checked the code for remembering, showing and refusing unsaved
conversations. I did not review the helper cleanup changes line by line. The remaining limits were accepted at planning,
or concern a process Farhelm can't safely identify.

The nearest problem I found is that a failed Restart suggests only Replace, although trying Restart again may work. That
is older than this plan and already in the review queue, so it needs no second entry.

#### What the user would still run into

- After Farhelm's service restarts on the host, plain Restart uses the saved conversation without mentioning the unsaved
  one. Storing the ID would fix it. It needs a failed save first, and the maintainer accepted it.
- When Farhelm can't connect to the old process at all, the message doesn't mention Delete. Adding it is easy, but
  Delete usually refuses then too. The maintainer chose this.
- After some failed Restarts an agent may still be running, and Farhelm only warns. This is necessary, because it can't
  safely stop a process it can't identify.

#### Doubts

Nobody tried this on a Mac or with a real agent, and one of the cleanup fixes matters most on a Mac. The automated tests
use stand-ins, and I don't think that justifies a manual pass.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Restart is greyed out. Its explanation shows a long conversation ID and tells me to enter it in Restart with…. I open
that, and the field is empty. Its help tells me to look for the ID in an earlier error message, which may not exist. I
have to go back, find the explanation again and retype the ID by hand, because there is no Copy button. I'd wonder why
Farhelm makes me type something it just showed me.

#### Decision

Plan a small follow-up. When Farhelm knows the unsaved conversation, Restart with… names it beside the field, with a
button that fills it in and works from the keyboard. The field isn't filled in by itself, and I can still enter another
ID.

#### Why

The ID is shown only so the user can recover that conversation, and the last step is the hardest one. The maintainer has
already asked for the same thing elsewhere. This round's other plan added Copy to a bell notice so that nobody has to
"transcribe a 36-character ID before opening Restart with…".

The launcher already receives the ID when it opens. The work is to keep it, show it, add one button and correct the help
text. What Restart resumes doesn't change.

It is rare, because it needs a conversation that was never saved. But everyone who gets there meets this step, and a
mistyped ID causes another failed attempt.

#### What the user would still run into

- When a saved conversation also exists, Restart's refusal names both IDs, but the launcher isn't given the unsaved one,
  so I'd still copy it by hand. Removing this means sending the ID in that case too. It is rare, and the follow-up
  should include it if that is cheap.
- The agent may no longer be able to open that conversation. This is necessary, because only the agent knows.

#### Doubts

I read the code and didn't run the app, so I haven't confirmed that the ID can't be selected with the mouse. The empty
field and the misleading help are certain.

#### What changed

B found a gap I missed. I had checked whether the explanation was correct, but hadn't followed its advice to the next
screen. C's point that the landed work is sound still holds, but it doesn't answer this.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

Restart is greyed out, but its explanation gives me a long conversation ID and tells me to use Restart with…. I open
that dialog. The conversation field is empty, and the help sends me looking for an ID in an earlier error. I have to go
back and transcribe the ID Farhelm just showed me.

#### Decision

Plan a small follow-up so Restart with… offers the known unsaved conversation ID beside the required field, with a
keyboard-accessible way to use it. Keep the choice explicit and let me enter another ID.

#### Why

The point of showing that ID is to recover the conversation. Farhelm already has it when it opens the launcher.
`LaunchDraft::restart_with` receives the session information but starts with an empty conversation field, and
`required_conversation_help` gives generic advice.

An explicit choice avoids transcription errors without silently selecting a conversation. It can use the existing
validation and submission path. There's no need to change what plain Restart resumes or to extract IDs from error
messages.

The existing finding about Restart help citing a missing conversation ID covers a different case, where no conversation
ever opened. I found no further issue in the helper cleanup, history-read advice or malformed opening-ID handling that
warrants another follow-up.

#### What the user would still run into

An ID Farhelm remembers may no longer work. Only the agent can establish whether it can reopen that conversation.
Farhelm should preserve the explanation and allow another attempt if it fails.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

Restart is greyed out, but its explanation gives me a long conversation ID and tells me to use Restart with…. I open it
and find an empty field. The help suggests looking in an earlier error message. I have to go back, find the ID again and
somehow get it into the field without making a mistake.

#### Decision

File a small follow-up so Restart with… shows the known unsaved ID beside the required conversation field and offers a
keyboard-accessible way to enter it. Let me choose that ID or supply another.

#### Why

Recovering the conversation is the reason Farhelm shows the ID. The recovery path should carry that information through
to the place where the user needs it.

The launcher already receives the session information containing the ID. Retaining it as an optional suggestion and
using the existing field validation requires no new storage or communication with the host. An explicit action also
preserves the user's choice of conversation.

The existing finding about misleading Restart help concerns a first start where no conversation was ever opened. It
doesn't cover this case, where Farhelm knows a usable ID.

#### What the user would still run into

The suggested ID may refer to a conversation the agent can no longer open. Only the agent can establish that. A failed
attempt should leave the user able to retry or choose another ID.

#### Doubts

None.

#### What changed

A and C make a good case that the remaining cleanup limitations were accepted or already tracked. I agree. Neither
addresses what happens when the user follows the newly added recovery instructions. Every user who reaches that
particular dialog with a remembered ID faces the transcription problem, and removing it is inexpensive.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

My chat sessions refuse to silently jump back to older conversations when an unsaved one was seen, show readable IDs for
**Restart with…** when nothing was saved, explain history-read failures in plain words without blaming a "terminal
host", reject malformed conversation IDs from misbehaving agents, and report honestly when failed-start cleanup couldn't
be confirmed.

#### Decision

Do nothing else beyond settling Q3 and Q4; approve the landed plan.

#### Why

Reviewing all four landed commits (`#6830`, `#6836`, `#6838`, `#6849`) and the landing notes shows the rest of the plan
is solid, tested (including the landing fix adding `unsaved_conversation` to `Actionable` stale-click checks), and
cleaned up in `TODO.md`. The two real gaps introduced during `#6849` are already captured by Q3 and Q4 (and fixing Q4 in
`relaunched_entry_with` covers both saved and unsaved-only sessions). Remaining items in the report are either already
accepted at planning (supervisor restart forgetting unsaved IDs, uncheckpointed `/clear` lost with its host, omitting
Delete advice on connect failures), already tracked elsewhere (`terminal-process-errors-look-like-host.md`), handled by
normal docs refreshes (`stop-restart-resume.mdx`), or covered by automated tests rather than manual Mac/live-agent
passes (Principle 15).

#### What the user would still run into

- After a failed Restart whose launch helper vanished before naming its agent, Farhelm warns that the agent may still be
  running and cannot stop it. Necessary: without a verified process identity, signalling risks killing an unrelated
  process.
- When Farhelm cannot connect to an old chat process at all, the refusal omits Delete advice even in the unknown-status
  case where Delete could work, and a supervisor restart forgets unsaved IDs. Both are avoidable, small, and explicitly
  accepted at planning.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

Restart is disabled on my ended chat session, and its explanation in the Restart menu shows me a long unsaved
conversation ID and tells me to use **Restart with…** with that ID. I click **Restart with…** right there. The menu
closes—taking the ID off screen—the dialog opens with an empty conversation field, and its help text tells me to look
for the ID in an earlier error message that doesn't exist. I have to cancel out, find the ID again, and transcribe or
manually select it even though Farhelm already knows it.

#### Decision

File a small follow-up so **Restart with…** explicitly offers the remembered unsaved conversation ID beside the required
conversation field, with accurate help wording and a keyboard-accessible way to insert it while still letting the user
enter another ID. Keep the choice explicit rather than silently pre-selecting it.

#### Why

The whole point of carrying `SessionInfo.unsaved_conversation` to the app in `#6849` is helping the user recover that
conversation through **Restart with…**. `LaunchDraft::restart_with` already receives `session: &SessionInfo` with that
ID, discards it, and renders `required_conversation_help`'s generic line pointing to an earlier error message. None of
the surfaces displaying `unsaved_conversation` offer a Copy button, and clicking **Restart with…** from the Restart menu
closes the menu before the user can read the ID. Offering the known ID explicitly inside **Restart with…** with a
keyboard-accessible fill action matches our keyboard-first principle and our bell Copy button work without silently
committing an unverified ID (`R-C7SQB`). No other gaps remain in the landed plan beyond Q3 and Q4.

#### What the user would still run into

- Only the agent can confirm whether a remembered ID can still be reopened; if it fails, Farhelm keeps the explanation
  so the user can try again (necessary).
- After a failed Restart whose helper vanished before naming its agent, Farhelm warns and cannot safely stop an
  unidentified process (necessary).
- Supervisor restarts forget unsaved IDs, and connect failures omit Delete advice even when status is unknown
  (avoidable, small, accepted at planning).

#### Doubts

None.

#### What changed

Changed from Option A to Option B, convinced by Member B. In round 1 I only verified that recovery-card text is
selectable and missed that users follow the prompt straight from the Restart menu—which closes on click—into an empty
**Restart with…** dialog whose help text sends them hunting for a nonexistent error message even though
`LaunchDraft::restart_with` already has the ID.

Option: B Confidence: confident Limits: small
