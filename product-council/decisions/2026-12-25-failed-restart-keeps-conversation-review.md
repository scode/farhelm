# Follow-ups after keeping chat conversations across failed restarts

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of failed-restart-keeps-conversation
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Chat sessions now preserve their conversation across failed restarts and protect sessions with unsaved conversation IDs
or unread output during bulk Restart/Replace. Five follow-up questions came out of reviewing what landed:

1. **Bulk Restart/Replace when a chat session ended unseen while Farhelm was not running:** Each chat session is held
   open by a small background wrapper process while Farhelm's background service is away. If a chat agent opened a
   conversation and ended while Farhelm's background service was not running (for example, across a reboot while a new
   session was starting), Farhelm never heard from it. Bulk Restart/Replace then treats the session as having no
   conversation and replaces it, dropping the session's ability to resume that conversation automatically (the agent's
   own copy on disk stays intact). A related question was whether **Restart with** (choosing a conversation ID by hand)
   can leave a session similarly exposed if it fails without Farhelm knowing whether the new agent started and that new
   agent dies before reporting back to Farhelm. Should Farhelm leave bulk Replace allowing replacement in this
   unseen-downtime case, refuse those sessions too, or make the wrapper process track and save conversation IDs on disk
   itself?
2. **Plain Restart when Farhelm saw an unsaved conversation ID on an ended agent:** When Farhelm saw a chat agent report
   a new conversation ID while reading back output after a disconnect—before Farhelm saved that ID to the session
   record—and the agent then ended (such as during a Delete that stopped the agent and failed, or a crash while
   reconnecting), bulk Replace refuses to overwrite the session. Plain single-session Restart ignores that unsaved
   conversation ID, either silently resuming an older saved conversation or refusing without showing the newer ID.
   Should Farhelm leave plain Restart as it is, refuse and name both the unsaved and saved conversation IDs so the user
   can pick with Restart with, or record whether Farhelm had finished catching up before Delete so plain Restart can
   resume automatically when certain?
3. **Misleading "terminal host closed the connection" text in refused chat Restarts:** When Farhelm fails to read an old
   chat conversation during a Restart because the connection to the background process holding it drops (or hits another
   connection failure), the refusal message in parentheses says "the terminal host closed the connection" instead of
   plain chat wording. That mentions a terminal inside a chat session and calls an internal process a "host" (which in
   Farhelm means a machine). Should Farhelm leave the text alone, fix the chat Restart refusal now without waiting for
   unrelated terminal-session errors, or bundle it into a broader cleanup across chat and terminal sessions?
4. **Refused chat Restart repeating "Try again" without mentioning Delete:** When Farhelm permanently cannot read a chat
   session's conversation history, Restart's refusal notes that Delete still works. When the background process holding
   an old conversation instead hangs or drops the connection while Farhelm is reading its history, Restart only says
   "Try again"—even if every retry fails the same way. Should Farhelm keep saying only "Try again," add a conditional
   note that Delete is an option if retrying keeps failing, or add a new flow to confirm restarting without the old
   history?
5. **Anything else needed now that this has landed:** Does anything else in what landed need a fix or follow-up beyond
   items 1–4? Distinct from item 2 (where plain Restart ignores a conversation ID seen during catch-up), when a previous
   agent launch after a failed Restart (or after restoring an older backup of Farhelm's session data) holds a valid
   newer conversation ID that differs from the session's saved one, Restart refuses by falsely claiming the conversation
   "cannot be recorded, so it cannot be resumed" and hides the newer ID. Other edge cases noted from this work are
   dropping earlier recoverable chat history after two failed restarts in a row, rare cases where a submitted message
   waiting to be sent is not mentioned in a refusal after consecutive failures, and a session list keeping whatever
   status a session had before when a failed Restart's cleanup could not be confirmed.

## As the user

1. After my computer reboots overnight, I select a dozen ended chat sessions—some with ongoing conversations and some
   brand-new or failed-to-start sessions that never had a conversation—and run bulk Restart/Replace. I want sessions
   with conversations to continue and empty ones to start over cleanly, without every rebooted empty session refusing or
   forcing a confirmation, since Farhelm sends my first message only after an agent reports its conversation ID.
2. I switch to a new conversation in a chat session, and shortly after either a Delete fails after stopping the agent or
   the agent ends while Farhelm is reconnecting. I decide to keep working and press Restart. I do not want Farhelm to
   silently drop me back into the older conversation I had already cleared—letting me type instructions with the wrong
   context—or to refuse without telling me the newer conversation's ID. I want to be told about the unsaved conversation
   and given both IDs so I can choose via Restart with.
3. I press Restart on a chat session and get a refusal saying Farhelm could not read the conversation history because
   "the terminal host closed the connection." I am not in a terminal, and in Farhelm a "host" means a machine—so I worry
   my remote server dropped even though my other sessions on that machine are fine. I also do not want to be told the
   process ended when it only closed the connection and may still be running.
4. After an earlier Restart failed, I press Restart on a chat session. It waits ten seconds and tells me to "Try again."
   After two or three identical refusals I feel stuck in a loop. I do not want to be pushed into throwing away my
   conversation on the first transient hiccup, but if retrying keeps failing I want to know whether deleting the session
   is an option and what I lose by doing so.
5. After a failed Restart (or restoring an older backup of Farhelm's session data), the previous agent launch holds a
   valid newer conversation ID that Farhelm had not saved yet, while the session record still points to an older one. I
   press Restart, and Farhelm refuses by telling me the agent is in a conversation Farhelm "cannot record, so it cannot
   be resumed," offering only the older conversation's ID. I would assume my newer conversation is unusable when I could
   actually reopen it via Restart with if Farhelm gave me its ID. Separately, if two restarts fail in a row and Farhelm
   still has the earlier part of the conversation, having the chat come back blank instead of showing what survived with
   a gap warning is frustrating.

## Decision

1. **Bulk Restart/Replace on sessions that ended unseen while Farhelm was not running — confident:** Leave bulk
   Restart/Replace allowing replacement when a chat session's process ended unseen while Farhelm was not running, and
   close the tracked issue as accepted (including the related failed **Restart with** case, because Farhelm already
   preserves any previously saved conversation ID across **Restart with**). Refusing unseen ended sessions or prompting
   for them in a batch was turned down because Farhelm sends a user's first message only after the agent reports a
   conversation ID, so ordinary reboots would block or prompt on empty sessions where retrying never helps; making the
   small background wrapper process parse and save conversations on disk itself adds disproportionate complexity.
   - _Limits:_ A conversation opened entirely while Farhelm's background service was down holds no messages sent through
     Farhelm, and if that process ends before Farhelm returns, bulk Replace starts the session over (necessary without
     turning the lightweight wrapper process into a persistent conversation tracker). If Farhelm crashes or power is
     lost during the brief (roughly two-second) window after Farhelm learns a new conversation ID and sends the first
     message, before its periodic save runs—and the agent also dies before Farhelm returns—or if **Restart with** fails
     ambiguously on a session with no saved conversation ID and the replacement agent dies before answering, bulk
     Replace drops the session's automatic resume for that conversation (avoidable by saving the conversation ID before
     sending the first message and carrying an unsaved ID across a failed **Restart with**; small because it needs
     multiple failures within moments and the agent keeps its own copy on disk).
2. **Plain Restart when Farhelm saw an unsaved conversation ID on an ended agent — confident:** Plan a small follow-up
   so plain Restart refuses whenever Farhelm saw an unsaved conversation ID on an ended agent, naming both the unsaved
   conversation ID and the saved one (if any) so the user can pick which to resume through Restart with—and when the
   session has no saved conversation ID at all (so plain Restart is already refused), include the unsaved conversation
   ID in the explanation pointing to Restart with. Automatically resuming when Farhelm had already finished catching up
   before a failed Delete was turned down because it adds extra state and tracking inside Delete just to save one
   Restart-with step in a rare failure, and cannot help when catch-up was cut short.
   - _Limits:_ After an unfinished catch-up, the user must pick the conversation themselves via Restart with, and if the
     agent switched conversations again in output Farhelm never saw before ending, Farhelm can name only the last
     conversation ID it saw (necessary: the process is gone and Farhelm must not guess). When Farhelm had already
     finished catching up before a failed Delete ended the agent, the user still takes the extra Restart-with step
     instead of getting an automatic resume (avoidable by saving or recording completed catch-up before Delete; small
     because it needs a rare sequence of failures, loses nothing, and gives the exact ID).
3. **Misleading "terminal host closed the connection" text in refused chat Restarts — confident:** Fix the chat Restart
   refusal now in a small follow-up alongside item 4 (with wording review) so every connection failure while reading
   conversation history—failing to connect, timing out, hitting a read error, or dropping the connection—says plainly
   that Farhelm lost its connection to (or could not read from) the process holding the conversation, never calling it a
   "terminal host" and never claiming the process ended unless Farhelm actually knows it did. Leave the broader
   terminal-session wording cleanup to its existing tracked issue. Waiting for that wider cleanup was turned down so an
   easy chat wording fix is not delayed behind a separate broader cleanup, and saying "the process holding it ended" was
   turned down because a process can close a connection while still running.
   - _Limits:_ When a connection closes mid-read, Farhelm cannot tell the user why it closed or whether the process
     exited (necessary: the closed connection does not distinguish those causes). Unrelated errors in terminal sessions
     still call a background process a "terminal host" until the separate tracked cleanup lands (avoidable through that
     tracked cleanup; small because those errors are rare, nothing is lost, and the cleanup is already tracked).
4. **Refused chat Restart repeating "Try again" without mentioning Delete — confident:** Fix this now alongside item 3
   (with wording review) by keeping "Try again" first and adding a conditional note that if retrying keeps failing, the
   user can try deleting the session—making clear that deleting removes the session and the conversation history shown
   in Farhelm (the agent's own copy on disk stays intact), without guaranteeing Delete will succeed, and omitting Delete
   whenever Farhelm already knows Delete is blocked (for instance, when Farhelm cannot verify what process belongs to
   the session, so Delete refuses rather than stop an unknown process). Building a new flow to confirm restarting
   without the old history was turned down as disproportionate complexity for a process that still answers when Farhelm
   checks that it belongs to the session yet permanently fails to read history.
   - _Limits:_ Deleting removes the session and its automatic resume in Farhelm rather than letting the user confirm a
     Restart that skips the unreadable history (avoidable with a new confirmed-skip-history flow; small because it
     requires a process that answers Farhelm's ownership check yet hangs forever on history reads, and the agent keeps
     its own copy on disk). If the process stops responding altogether—even to Farhelm's ownership check—between this
     refusal and clicking Delete, Delete can also refuse (rather than kill an unverified process) until the process ends
     or separate tracked work on undeletable chat sessions lets the user authorize ending it (avoidable in that separate
     tracked work, which should also cover old processes left by a failed Restart; small here because a process that has
     already stopped responding altogether never reaches this message—Restart fails earlier with a different refusal—so
     hitting this takes a second failure in a narrow window).
5. **Anything else after landing — tentative:** Recommendation: fix the misleading conversation-mismatch refusal on an
   ended previous agent launch alongside items 2–4 so Farhelm honestly explains that the previous launch was in a
   different unsaved conversation and names both conversation IDs so the user can choose via Restart with, reserving
   "cannot record / cannot be resumed" for conversation IDs Farhelm genuinely cannot store (such as malformed or empty
   IDs). Leave the remaining edge cases from this work out of new standalone plans, checking the rare unmentioned
   waiting-message cases inside the already-planned work for keeping typed messages. This is tentative because one
   member remained unsure and favored also investigating how to retain recoverable earlier chat history with a visible
   gap warning after successive failed restarts.
   - _Limits:_ When a previous agent launch and the saved session disagree on the conversation, the user must pick which
     one to resume via Restart with (necessary: Farhelm must not guess). After two failed restarts in a row—where a
     first Restart started a new agent before failing and that new agent also died—the next Restart opens an empty chat
     view instead of showing the earlier surviving history with a warning about the missing gap (avoidable by tracking
     conversation clears and history gaps across launches; two members considered this small because it takes a double
     failure and the agent keeps its own copy on disk, while one member treated it as an avoidable limit that matters
     and was unsure of the implementation cost). After a failed Restart whose cleanup could not be confirmed, the
     session list can keep showing whatever status the session had before instead of showing that the Restart failed,
     until you restart or delete it (avoidable by showing the failed Restart directly in the session list; small because
     the user just saw the Restart error and Restart and Delete remain available whenever Farhelm can still verify the
     session). After two failed restarts in a row with an unreachable process, a submitted message waiting to be sent
     can go unmentioned in the refusal (avoidable; small and expected to be verified in the already-planned work for
     keeping typed messages).

## Why

1. Farhelm sends even the initial prompt only after the chat agent reports its conversation name (`session/new`), so a
   conversation opened while the supervisor was down contains no messages the user sent through Farhelm. Refusing unseen
   ended sessions in `check_bulk_replace` (Option B) or adding a batch confirmation would repeatedly obstruct bulk
   Replace after ordinary reboots for empty or failed-start chat sessions where retrying never helps. Making the
   protocol-agnostic `agent-host` parse and persist conversations on disk adds major complexity, while committing
   immediately only shrinks the 2-second `TICKER_INTERVAL` save window while the supervisor is live. On the ambiguous
   named-Restart path (`publish_ambiguous_direct_restart`), `begin_relaunch_named` already preserves any previously
   saved conversation (`clear_capture = false`), leaving only a triple fault on a session with no saved conversation.
   Closing `review_feedback_queue/trailing-bulk-replace-loses-unpublished-conversation.md` as accepted fits the
   2026-12-24 ruling without breaking bulk recovery.
2. `restart_direct_session` checks only `snapshot.captured_conversation` and `old_status.core.conversation`, ignoring
   `DirectAgentHandle::reading().conversation` (which falls back to `SharedState::last_named` from commit `c4fdb9b29`).
   Once the old host is gone (`status.core` is `None`), plain Restart silently resumes the older saved conversation—or
   refuses without giving the ID—even though bulk Replace already uses that same retained name, and a full disk can
   cause both a missed save and a failed Delete after a long conversation. Because Farhelm saves a cleared conversation
   only when the host checkpoints it (`R-BWGME`), a differing `last_named` is strictly newer than the saved
   conversation. Reusing `reading()` takes ~20–30 lines with no new state or protocol, whereas tracking completed vs.
   partial catch-up across Delete (Option C) adds machinery just to save one Restart-with click in a rare failure.
3. Both `start_replay` and `read_host_run` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs` convert every
   `ClientError` (`Closed`, `Timeout`, `Io`, `Host`, `Malformed` in `crates/farhelm-supervisor/src/hosts/client.rs`) via
   `Ended::Lost(error.to_string())`, leaking `"the terminal host ..."` into chat Restart refusals and leaving the
   `Ended::Gone | Ended::Closed` arm (`"the process holding it ended"`) unreachable. Saying the process ended would also
   overclaim, because `ClientError::Closed` fires whenever the host closes the socket even while still running (as in
   `an_old_host_that_hangs_up_refuses_the_restart_for_now` or when another connection takes over). Translating all
   `ClientError` variants on this read path (~15 lines) alongside Q2, Q4, and Q5 fixes every `"terminal host"` leak here
   under one wording review without waiting on the broader, untriaged
   `review_feedback_queue/terminal-process-errors-look-like-host.md` sweep.
4. In `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `HostRunUnread::NotNow` ends in `"Try again."`,
   whereas `HostRunUnread::Unusable` right below calls `stopped_direct_refusal`, which mentions Delete unless
   `failed_run() == Some(FailedRun::Unknown)` (where Delete is blocked). Because `read_host_run` runs only after tag
   verification and child pinning—the checks Delete needs, without streaming history (`R-JTD92`)—Delete normally works
   here, though phrasing it as "try deleting" avoids overpromising if the process freezes in between. Adding one
   conditional sentence breaks the dead `"Try again"` loop (honoring the 2026-12-24 truthful-messages and
   no-wedged-states rulings) without building a new confirmed-skip-history flow across supervisor, protocol, and UI
   (Option C). A process frozen on `Welcome`/`Info` fails earlier in `settle_earlier_agent_hosts` and belongs to the
   separate `hung-exited-chat-session-undeletable` finding.
5. In commit `fffd2a85e` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs:3884`),
   `read_newest_settled_host` passes `|_| false` as `recordable` into `restart_carry`, reusing the unrecordable-ID
   refusal (`"cannot record, so it cannot be resumed"`) for valid, resumable conversations and hiding the newer
   conversation's ID. Fixing that is ~15 lines in the same file as Q2–Q4 and directly upholds the 2026-12-24
   truthful-messages ruling. On the other report leftovers: the two rare unnamed-waiting-prompt cases belong in the
   already-queued `plans/queue/keep-typed-messages.md`; provisional `Unknown` on an unconfirmed failed Restart
   (`status.rs:413,765`) is shared with terminal Restarts and avoids misattributing an old exit to a replacement launch;
   and retaining partial history with a gap warning after two failed Restarts requires cross-host clear/gap tracking
   whose scope remained uncertain to Member B.

## Where the members differed

- **Q1:** In round 1, A and C chose Option A while B chose `other` (unsure), proposing a single batch confirmation for
  possibly empty rebooted sessions. After round 1 noted that Farhelm sends the first prompt only after receiving a
  conversation name and the chair verified `begin_relaunch_named` keeps saved conversations (`clear_capture = false`), B
  moved to Option A (confident) in round 2, making it unanimous. Best argument against: adding a batch confirmation or
  saving conversation IDs before sending the first prompt would avoid losing the Resume shortcut across the 2-second
  save window.
- **Q2:** Round 1 split three ways: A chose Option A (leave plain Restart unchanged), B chose Option C (distinguish
  completed vs. partial catch-up before Delete and resume automatically when certain), and C chose Option B (refuse
  plain Restart and name the unsaved and saved conversations). In round 2, both A and B moved to Option B (confident): A
  agreed that silently resuming an older conversation is also a guess, and B agreed that reusing the already-retained
  conversation name delivers the key protection without complicating Delete. Best argument against: preserving
  completed-catch-up evidence before Delete would save one Restart-with step when Farhelm had already read everything.
- **Q3:** In round 1, A chose Option B (fix the chat refusal now with connection-closed wording across neighboring read
  failures), B chose `other` (the same fix, recording `other` because Option B's literal
  `"the process holding it ended"` can be false), and C chose Option C (bundle with the broader queued terminal-process
  error cleanup). In round 2, C moved to `other` (confident), adopting A and B's position: fix all `ClientError`
  variants on the chat history-read path now alongside Q4 with connection-lost wording that does not claim the process
  ended, and leave terminal-session errors to the queued cleanup. **Chair correction:** the script reported no majority
  in round 2 because A selected `B` while B and C selected `other`, but all three members agreed confidently on the
  exact same fix, so the outcome is `confident`. Best argument against: fixing `ClientError` and all sibling terminal
  errors in one pass avoids temporary wording inconsistency across error paths, at the cost of delaying a small chat fix
  behind a larger untriaged cleanup.
- **Q4:** All three members chose Option B (confident) in both rounds. In round 1, B marked an avoidable limit for
  processes frozen on preliminary checks and cautioned against guaranteeing Delete will succeed; C added the exception
  to omit Delete when Farhelm already knows it is blocked. In round 2, A and C adopted B's phrasing caution, A and B
  adopted C's blocked-Delete exception, and B agreed that a process frozen on preliminary checks fails earlier with a
  different refusal and belongs with the separate undeletable-sessions finding, reducing Q4's limits to `small` for all
  three members. Best argument against: a confirmed "Restart without old history" option would preserve the Resume
  shortcut when a process hangs only on reading history, at the cost of a new confirmation flow across supervisor,
  protocol, and UI.
- **Q5:** In round 1, A chose Option A (nothing else needed), B chose Option B (unsure, favoring partial-history
  recovery with a gap warning after successive failures plus explicit failed-restart status in the session list), and C
  chose Option B (confident, identifying the `read_newest_settled_host` refusal bug). In round 2, after the chair
  verified C's finding, A moved to Option B (confident) for that refusal fix alone, and B dropped the session-list
  status change while remaining `unsure` with `Limits: avoidable` on investigating partial-history recovery with a gap
  warning after successive failures. That lingering doubt and avoidable limit make Q5 `tentative`. Best argument against
  leaving partial history out: earlier conversation history can still exist after a double failure, and showing it with
  a visible gap warning preserves context that a blank chat hides.

## Members' answers

### Q1: A, first answer

#### As the user

My machine rebooted. I mark a dozen dead chat sessions and press Restart/Replace, expecting the ones with a conversation
to continue and the rest to start over. The feared case needs the reboot to hit while a new agent was still starting and
Farhelm was already down. I wouldn't notice, because I had said nothing in that conversation yet.

#### Decision

Leave it as it is. Marked sessions with no known conversation are started over after a reboot, and the queued finding is
closed as accepted, including the unconfirmed Restart case.

#### Why

Farhelm sends the first message only after the agent has told it the conversation's name. So a conversation Farhelm
never heard of contains nothing I typed.

Refusing (B) would break the command after every reboot for the sessions it exists for, and trying again would never
help. C adds a second place to save conversation names, for a gap of about two seconds.

The related Restart case looks smaller than described. Restart first saves the conversation the old run had reported.
What remains is an ID I typed myself, after a failed Restart whose new process also died unheard.

#### What the user would still run into

- Farhelm saves the name every two seconds. If it dies right after sending my first message, and the agent also ends
  before Farhelm returns, bulk Replace drops the offer to resume. This is avoidable by saving the name before sending
  the message. It is small because it needs two failures within moments, and the agent keeps its own copy.

#### Doubts

I read the code and ran nothing. The maintainer agreed that a doubtful Replace should be refused, but here the doubt
covers almost every session.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

My machine rebooted. I mark a dozen dead chat sessions and press Restart/Replace. I expect the ones with a conversation
to continue and the rest to start over. The feared case needs the reboot to hit while a new agent was starting and
Farhelm was already down. I had said nothing in that conversation yet, so I wouldn't miss it.

#### Decision

Leave it as it is. Marked sessions with no known conversation are started over. Close the queued finding as accepted,
including the unconfirmed Restart case.

#### Why

Farhelm sends the first message only after the agent has named its conversation. A conversation Farhelm never heard of
therefore contains nothing I typed through it.

Refusing would block the sessions this command exists for, and retrying would never help. The chair's fact also shrinks
the Restart case, since a conversation already saved stays protected.

#### What the user would still run into

- Farhelm saves the name every two seconds. If it dies just after sending my first message, and the agent ends before
  Farhelm returns, bulk Replace drops the offer to resume. This is avoidable by saving the name before sending the
  message. It is small because it takes two failures close together, and the agent keeps its own copy.

#### Doubts

I read the code and ran nothing.

#### What changed

Nothing. B's single question for the batch is the best alternative, and much better than refusing. But it would appear
after ordinary reboots and ask about conversations that are almost certainly empty. I couldn't answer it usefully, and
I'd learn to click through it.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

After a reboot I mark eight interrupted sessions and press Restart/Replace. I expect to get my work back wherever
possible. If Farhelm can't tell whether a session had a conversation, I want to know before it removes that session. I
also want to bring back several genuinely empty sessions in one go.

#### Decision

Keep refusing bulk Replace where Farhelm has evidence of an unsaved conversation. For sessions it never heard from, let
me confirm starting those named sessions over in one batch, and preserve any earlier conversation Farhelm knows about
across a failed Restart with.

#### Why

The reboot example is less alarming than it sounds. The chat agent must tell Farhelm which conversation it opened before
Farhelm can send even the initial prompt. If Farhelm never received that answer, the new conversation hasn't received my
work through Farhelm.

There's a different risk when Farhelm received the answer but hadn't saved it. Save confirmed identities promptly. The
process that survives the supervisor understands neither conversations nor the agent's protocol. Making it recognize and
save them independently would be substantial complexity.

The named Restart already keeps a saved identity. I couldn't establish that the remaining suspected case actually ends
in replacement. Check it with the unsaved-identity case.

#### What the user would still run into

An extra confirmation for possibly empty sessions after reboot. Avoiding it would require recording enough evidence
before the interruption to distinguish them. One question for the batch seems a small cost. An identity nobody retained
cannot be recovered from the session.

#### Doubts

The balance depends on how often people bulk-recover genuinely empty chat sessions. I couldn't establish that.

Option: other Confidence: unsure Limits: small

### Q1: B, final answer

#### As the user

After a reboot, I mark a dozen interrupted sessions and press Restart/Replace. I want my conversations back and the
sessions that never got started working again. I wouldn't want to confirm starting over every empty chat just because
Farhelm hadn't been running when it ended.

#### Decision

Keep bulk Replace available for sessions whose agent ended without Farhelm ever hearing from it. Retain the existing
protection for saved conversations, unsaved conversations Farhelm knows about, and output it knows it missed.

#### Why

Farhelm has to receive the new conversation's ID before it can send my first message. A conversation opened entirely
while the supervisor was down therefore contains no work I sent through Farhelm.

The related named Restart also keeps the previous saved conversation. The suspected remaining gap requires an unsaved
identity, an ambiguous failure and the replacement process disappearing before it answers.

Making the process that holds the agent interpret and persist conversation reports independently would add considerable
complexity. Asking about every empty session would impose a recurring cost without recovering the missing information.

#### What the user would still run into

A conversation Farhelm heard about shortly before a crash could contain work even though its ID hadn't been saved.
Saving the ID before releasing the first prompt would narrow that separate gap. Losing the Resume shortcut requires the
interruption to hit that short interval and the process holding the conversation to disappear too. The agent retains its
own copy.

#### Doubts

None.

#### What changed

A and C persuaded me that my proposed confirmation would mostly cover empty conversations. The verified preservation of
saved identities also removes the strongest reason I had for adding it.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

My computer reboots overnight, or Farhelm's background service restarts while I have several chat sessions open—some
that failed to start and some brand new that never got to a conversation. In the morning I select those dead sessions
and run bulk Restart/Replace to freshen them up. I expect bulk Replace to start them over cleanly, not refuse every
single one of them forever with no way for retrying to help. If an agent happened to open its very first conversation
during the brief window while Farhelm wasn't running and then died in a reboot, losing the Resume shortcut is annoying,
though the agent's own conversation is still on disk.

#### Decision

Leave bulk Restart/Replace allowing replacement when a chat session's process ended unseen while Farhelm was not
running. Don't add a follow-up plan for the rare downtime gap or the unconfirmed ambiguous named-Restart edge case.

#### Why

Refusing every unseen ended chat session (Option B) breaks bulk Replace after every reboot for all non-resumable or
failed-start chat sessions, which is the main reason bulk Replace exists. Option C's immediate durable save would only
shrink the existing 2-second ticker lag (`TICKER_INTERVAL`) while the supervisor is running—it cannot help when
Farhelm's service wasn't running at all, because the protocol-agnostic in-memory `agent-host` doesn't parse
conversations or persist them to disk. In the ambiguous named-Restart path (`publish_ambiguous_direct_restart`),
`begin_relaunch_named` already keeps any previously saved conversation (`clear_capture = false`), so a session with a
real Resume offer is already refused by bulk Replace; only a triple-fault on a session with no saved conversation at all
can slip through.

#### What the user would still run into

- If an agent opens its first conversation while Farhelm's service is down and dies before Farhelm returns, bulk Replace
  replaces the session (necessary without turning the host wrapper into a persistent protocol parser).
- The same can happen if power is lost in the 0–2 second window before a live supervisor saves a newly opened
  conversation, or in the triple-fault ambiguous named-Restart case (avoidable by committing immediately on report and
  forwarding `last_named`, but too rare and low-impact to bother a typical user, since the agent's conversation stays on
  disk).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

My computer reboots overnight while I have several chat sessions—some that failed to start and some brand new that never
reached a conversation. In the morning I select those ended sessions and run bulk Restart/Replace to start them over
cleanly. I don't want an extra warning or refusal on every rebooted empty session, especially since Farhelm never sent
any message of mine to a conversation it hadn't heard of yet.

#### Decision

Leave bulk Restart/Replace allowing replacement when a chat session's process ended unseen while Farhelm was not
running. Close the queued finding as accepted, without adding a follow-up plan or a new batch confirmation.

#### Why

As A and B verified, Farhelm sends even the initial prompt only after the agent reports its conversation name
(`session/new`). A conversation opened while Farhelm's service was down therefore holds nothing the user typed—refusing
(Option B) or adding a batch confirmation after every reboot (B's `other`) adds recurring friction to protect empty
conversations. On the live-supervisor side, `TICKER_INTERVAL` leaves a 2-second window before saving, which requires a
sudden power loss right after launch plus bulk Replace, and the agent keeps its own copy on disk. On the ambiguous
named-Restart path, `begin_relaunch_named` keeps any saved conversation (`clear_capture = false`), so sessions with a
real Resume offer are already refused.

#### What the user would still run into

- If power is lost in the 0–2 second window after a live supervisor receives a first conversation name and sends the
  initial prompt, before the periodic save runs, bulk Replace drops the Resume offer (avoidable by saving before
  sending, but small: needs two faults within moments, and the agent's own copy stays on disk).
- A conversation opened while Farhelm was down holds no user messages (necessary without persisting protocol state in
  the host wrapper).

#### Doubts

None.

#### What changed

Held Option A. A and B's fact that Farhelm never sends the first prompt before learning the conversation name makes
Option A even stronger and argues against B's extra reboot-batch confirmation.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I tried to delete a session. Delete stopped the agent and then failed. Now I change my mind and press Restart. I'd
expect my latest conversation. I could get an older one only if I had cleared the chat just before and Farhelm hadn't
saved the new conversation's name yet. I struggle to picture this really happening.

#### Decision

Leave plain Restart as it is. It continues the last conversation Farhelm saved, and Restart with can still open another
one by its ID.

#### Why

Farhelm normally saves a new conversation's name within about two seconds, and my messages reach the agent only through
Farhelm. So an unsaved conversation is nearly always empty or seconds old. Reaching this also takes a lost connection, a
failed Delete and a change of mind.

Bulk Replace is stricter for a good reason: it removes the session. Restart removes nothing, and the agent keeps both
conversations.

Refusing (B) could block a good Restart over a conversation the agent had already left. C is real work for a case nobody
has seen.

#### What the user would still run into

- Restart may return to the conversation from before a very recent clear, or be refused. This is avoidable by having
  Restart name the unsaved conversation and ask. It is small, because it needs several failures together and loses
  nothing on the agent's side.

#### Doubts

A full disk could cause both the missing save and the failed Delete, and then the unsaved conversation could be longer.
I'd still accept it, since I had asked to delete that session.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I cleared the chat, then tried to delete the session. Delete stopped the agent and failed. I change my mind and press
Restart. If Farhelm knows of a newer conversation than the one it saved, I want to be told. I don't want to type into
the old one and find out later.

#### Decision

Plain Restart should refuse when Farhelm saw a conversation it hadn't saved. It should name that conversation and the
saved one, so I can choose with Restart with.

#### Why

Farhelm already remembers this conversation and uses it to protect marked sessions. Having one action know about it
while the other silently ignores it is hard to defend. The maintainer has also agreed that Restart continues the last
conversation the agent reported, or says why it can't.

It is a small change that uses what is already remembered. The case is rare, so I wouldn't build more than that.

#### What the user would still run into

- I have to choose myself, even when Farhelm had read everything and could have continued by itself. This is avoidable
  with B's distinction between complete and partial reading. It is small because it costs one extra step in a rare case.
- If the agent moved on in output nobody read, Farhelm can't name that conversation. This is necessary.
- With nothing saved at all, plain Restart isn't offered. The explanation shown there should give the ID too.

#### Doubts

The case is rare enough that leaving it alone would also be reasonable.

#### What changed

C persuaded me. I had worried about blocking a good Restart, but going back to an older conversation is just as much a
guess, and the user wouldn't know it was made. B's version is more complete, but it adds states for a case nobody has
seen.

One correction to C: when nothing is saved, the usual refusal already points to Restart with. It only lacks the ID.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I delete a session, get an error, and find it still listed with its agent stopped. I decide to continue working there.
Restart opens a conversation I'd already left. I might send several instructions before realizing the agent lacks the
context I expected.

I'd much prefer an explanation and a choice over that surprise.

#### Decision

Resume the latest conversation when Farhelm can establish which one it was. Otherwise refuse plain Restart, identify the
possible conversations and let me deliberately choose one through Restart with.

#### Why

An earlier conversation is just as much a guess as the last one Farhelm glimpsed while catching up.

There are two different situations here. Farhelm can lose a conversation it had fully caught up with when Delete fails
and it reopens the session. It can also have read only part of the agent's output, including a conversation the agent
subsequently left. The current bulk protection remembers a name in both situations.

Preserve the distinction before Delete ends the process. Where the remaining output is available, finish reading it.
Where it isn't, keep the uncertainty alongside the name. That also gives Restart and bulk Replace the same evidence to
work from.

#### What the user would still run into

If the last part of the agent's output disappeared before anyone read it, I may have to choose a conversation myself.
Farhelm cannot establish what that missing output said. The explanation and available IDs should remain accessible when
I return to the session.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

Delete fails after stopping my agent. I decide to keep working in the session and press Restart. It opens the
conversation I cleared earlier. I might give the agent instructions before realizing it's working from the wrong
context.

I'd rather be told that Farhelm saw another conversation and given enough information to choose.

#### Decision

Refuse plain Restart when Farhelm has conflicting, unconfirmed evidence about the conversation. Show the last
conversation it saw and the saved one, if any, and explain how to choose through Restart with.

#### Why

A failed Delete doesn't establish that I'm happy to resume an earlier conversation. A full disk could also explain both
the missing save and the failed Delete, so the unsaved conversation needn't be just seconds old.

C's proposal uses information already retained for bulk Replace. It also avoids treating a conversation seen during
incomplete catch-up as current. Once the process has disappeared, further reading cannot establish what happened in the
missing output.

Make the explanation available even when ordinary Restart is disabled because there's no saved conversation. Otherwise
the people who most need that ID won't see it.

#### What the user would still run into

I have to select the conversation myself. That is necessary when output is missing. For a conversation Farhelm had fully
caught up with before Delete, this extra step could be avoided by preserving that distinction separately. It seems small
given the failed save, failed Delete and subsequent decision to restart.

#### Doubts

None.

#### What changed

C convinced me that preserving additional evidence about completed catch-up isn't necessary to deliver the important
protection. A's rarity argument supports keeping the fix small, but doesn't justify silently selecting an older
conversation.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I'm chatting with an agent, switch to a new conversation, and shortly after either a Delete fails partway through
(ending the agent) or the agent's process dies while Farhelm is catching up after a reconnect. I now press Restart on
that session. I expect Farhelm either to resume my latest conversation or to tell me plainly that it saw another
conversation it hadn't saved yet and give me its ID. I would be upset if Restart silently dropped me back into an older
conversation I had already cleared, or falsely claimed the agent never reported a conversation and told me to refresh.

#### Decision

Plan a small follow-up so plain Restart refuses when Farhelm saw an unsaved conversation on an ended run, naming that
conversation (and the saved one, if any) so the user can choose which to resume with Restart with.

#### Why

Right now `restart_direct_session` checks only `snapshot.captured_conversation` and `old_status.core.conversation`,
ignoring `DirectAgentHandle::reading().conversation` (which falls back to `SharedState::last_named`). When a host dies
during catch-up or after a failed Delete reopens a runtime on a gone host, `status.core` is `None`. Plain Restart then
silently resumes an older saved conversation—violating the 2026-12-24 Restart ruling—or refuses with the false advice
`"the agent has not reported its conversation yet. Refresh the session rather than retrying"`. Option C cannot prove a
conversation seen mid-catch-up was the final one once the host is gone (`R-K32D7`). Option B reuses `reading()` that
commit `c4fdb9b29` already added (~20–30 lines, no new state or protocol) and tells the truth.

#### What the user would still run into

- Recovering that conversation takes one extra step (using Restart with and naming it) rather than plain Restart
  resuming automatically. This is necessary because Farhelm cannot know whether the agent moved past a conversation seen
  only during an unfinished catch-up and must not guess.
- If the agent switched conversations again in output Farhelm never read before the process died, Farhelm can only name
  the last one it saw (necessary: the process is gone).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, final answer

#### As the user

I switch to a new conversation in a chat session. Shortly after, either a Delete fails partway through (after ending the
agent) or the agent's process dies while Farhelm is catching up after a reconnect. I press Restart. I expect Farhelm
either to resume my latest conversation or to tell me plainly that it saw another unsaved conversation and give me its
ID—never silently drop me back into an older conversation I had already cleared, or falsely claim the agent never
reported one and tell me to refresh.

#### Decision

Plan a small follow-up so plain Restart refuses when Farhelm saw an unsaved conversation on an ended run, naming that
conversation (and the saved one, if any) so I can pick which to resume via Restart with.

#### Why

`restart_direct_session` ignores `DirectAgentHandle::reading().conversation` (which holds `SharedState::last_named`).
Once the host is gone (`status.core` is `None`), plain Restart silently resumes the older saved conversation—or refuses
with the false advice `"the agent has not reported its conversation yet. Refresh the session rather than retrying"`.
Because Farhelm never saves a cleared conversation until the host checkpoints it (`R-BWGME`), any differing `last_named`
is strictly newer than `captured_conversation`, never one the agent left to return to the saved one. This also occurs
without Delete when a host dies mid-catch-up, or under a full disk where a long conversation goes unsaved. Option B
reuses `reading()` in ~20–30 lines with no new state, whereas B's Option C adds extra catch-up/Delete machinery just to
save one Restart-with step in a rare failure.

#### What the user would still run into

- After an unfinished catch-up, I have to pick the conversation via Restart with (necessary: Farhelm cannot know whether
  the agent moved on in unread output, and must not guess).
- When Farhelm had already caught up before a failed Delete closed the runtime, I still take the Restart-with step
  instead of automatic resume (avoidable by saving or tracking finality before Delete, but small: rare failure, nothing
  lost, exact ID given).

#### Doubts

None.

#### What changed

Held Option B and changed `Limits` from `necessary` to `small` to account for B's caught-up-before-Delete subcase. A's
worry about blocking a good Restart over an older conversation doesn't hold because `last_named` cannot predate a saved
conversation, and B's Option C isn't worth complicating Delete to save one click.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

Restart is refused: "Farhelm couldn't read this session's conversation history (the terminal host closed the
connection), so nothing was restarted. Try again." I understand the main sentence. The part in parentheses makes me
wonder whether my machine is in trouble, and I'm not using a terminal. I'd try again and move on.

#### Decision

Fix the words in this one refusal, in a small change together with Q4. It should say that Farhelm lost its connection to
the process holding the conversation, and never "terminal host".

#### Why

It is a few lines, and the maintainer has already agreed that misleading messages get corrected.

Two details matter:

- **Don't promise too much.** "The process holding it ended" can be false. That process can close the connection and
  keep running, and the existing test for this message does exactly that. "Closed the connection" is always true.
- **Cover the neighbors.** Other connection failures during the same read also say "terminal host", such as one that
  didn't answer in time. Fix them in the same place.

The wider cleanup (C) is already queued for terminal sessions. This fix shouldn't wait for it.

#### What the user would still run into

- Other errors, mostly in terminal sessions, still call a process a "host". This is avoidable through the queued
  cleanup. It is small, because those errors are rare and nothing is lost.

#### Doubts

Someone could fairly fold this into the queued cleanup. That would be fine if it happens soon.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

Restart is refused because "the terminal host closed the connection". I'm in a chat, and "host" means a machine to me. I
wonder whether my server is in trouble, though my other sessions there are fine.

#### Decision

Fix this refusal now, together with the other small message fixes here. It should say that the connection to the process
holding the conversation was lost. It should say that the process ended only when Farhelm knows that.

#### Why

The change is small and local. Q2, Q4 and Q5 already change neighboring messages, so one wording review can cover them
all.

C is right that fixing a single error isn't enough. Every connection failure while reading the history should be
covered, including a timeout and a failure at the very start of the read. That can be done where Restart words its
refusal, without touching the terminal messages.

#### What the user would still run into

- Other errors, mostly in terminal sessions, still call a process a "host". This is avoidable through the queued
  cleanup, which should go ahead. It is small because those errors are rare and nothing is lost.
- I may not learn why the connection closed. This is necessary, because the connection doesn't say.

#### Doubts

None.

#### What changed

My position is the same, but I now include every connection failure in this read. C's best argument is to fix the shared
cause once. That holds for the wider cleanup, but "the process holding it ended", which C proposes, can be untrue. B's
decision is effectively the same as mine.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm restarting a chat session. An error says the terminal host closed the connection. I wonder whether something is
wrong with the remote machine, especially if I have several other sessions running there. I haven't opened a terminal in
this session.

I want to know what Farhelm failed to read and whether another attempt might work.

#### Decision

Fix the chat refusal now. Say “the connection closed while Farhelm was reading the conversation history.” Say the
process ended only when Farhelm knows that happened.

#### Why

The proposed replacement makes a stronger claim than the evidence supports. The process can close a connection because
another connection took over. Its history may still be available. Even the agent host's permanent protocol explicitly
requires clients to allow for that possibility.

The existing wording comes from a shared connection error that is converted to text before Restart decides what to tell
the user. Handle that specific error while its meaning is still available, including when reading the first part of the
history. Keep the technical detail in the log.

The wider cleanup of terminal errors is already worth doing separately. This correction needn't wait for it.

#### What the user would still run into

I may not learn why the connection closed. The connection itself doesn't distinguish the possible causes, and a later
check can't reliably establish which one happened earlier.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

Restart says it couldn't read my chat because the terminal host closed the connection. I wonder whether my remote
machine disconnected, although its other sessions are working. I'm also puzzled about which terminal it's referring to.

#### Decision

Fix the chat refusal together with Q4. Say that Farhelm lost its connection to the process holding the conversation, and
use equally accurate wording for the other failures while reading that history.

#### Why

A closed connection establishes that the connection ended. The process may still be running, particularly if another
connection took over. Saying it ended would replace one misleading explanation with another.

C identified a real pattern. Several kinds of connection error use the same inappropriate terminal terminology. Handle
all of them where the chat history read turns failures into user-facing explanations, including the initial read. Retain
the underlying diagnostic for troubleshooting.

The broader terminal wording cleanup can proceed independently. Its cases include different operations, different
consequences and different recovery advice.

#### What the user would still run into

The precise reason for a disconnection may remain unknown because the connection doesn't report it.

Other operations can still call a background process a host until the queued wording cleanup lands. That is avoidable
but small, since those messages require separate failures and the cleanup is already identified.

#### Doubts

None.

#### What changed

C persuaded me to cover the neighboring connection errors in the same correction. I agree with A that the chat fix
needn't wait for the wider cleanup. I retain `other` because the literal wording proposed in B can be false.

Option: other Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I press Restart on a chat session, and it fails with an error saying Farhelm couldn't read the conversation history
because `(the terminal host closed the connection)`. I'm in a chat session, not a terminal, and in Farhelm "host" means
a machine—so I think my remote server dropped or my SSH connection broke, even though my other sessions on that machine
are fine. The same confusion hits me in terminal sessions when Delete or tab errors call an internal helper process a
"terminal host".

#### Decision

Plan a follow-up to replace "terminal host" and "agent host" process-error wording across both chat and terminal
sessions together so Farhelm consistently reserves "host" for machines, including fixing the chat Restart refusal to say
"the process holding it ended".

#### Why

In `direct_agent/runtime.rs`, both `start_replay` and `read_host_run` convert every `ClientError` via
`Ended::Lost(error.to_string())`, making the `Ended::Gone | Ended::Closed` arm (`"the process holding it ended"`)
unreachable dead code. Worse, `AgentConnection` shares `ClientError` (`hosts/client.rs`), where not just `Closed` but
also `Timeout`, `Io`, `Host`, and `Malformed` all say `"the terminal host ..."`. Patching only `ClientError::Closed` in
`read_host_run` (Option B) leaves the other four `ClientError` variants in chat Restart and all the sibling errors
already filed in `review_feedback_queue/terminal-process-errors-look-like-host.md` still calling internal processes
"hosts". Fixing the shared error source and sibling user-facing messages together under one wording review follows
Principles 12 and 13 and the 2026-12-24 truthful-messages ruling.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: C, final answer

#### As the user

I press Restart on a chat session, and it refuses saying Farhelm couldn't read the conversation history because
`(the terminal host closed the connection)`. I'm in a chat session, not a terminal, and in Farhelm "host" means a
machine—so it looks like my remote server dropped. I also shouldn't be told the process ended if it only closed the
connection and might still be running.

#### Decision

Fix the chat Restart refusal now in a small follow-up alongside Q4 (with wording review). Replace
`"the terminal host ..."` across all connection failures during that read with plain wording about losing connection to
the process holding the conversation (without claiming it ended), and leave the broader terminal-session cleanup to its
existing queued finding.

#### Why

A and B are right on two counts. First, `"the process holding it ended"` overclaims: `ClientError::Closed` fires
whenever the host closes the connection—even while still running (as in
`an_old_host_that_hangs_up_refuses_the_restart_for_now`) or after another client takes over—so connection-closed wording
is always truthful. Second, this small fix shouldn't wait behind the much larger, untriaged
`terminal-process-errors-look-like-host.md` sweep across terminal Delete/create/tab paths. Mapping `ClientError`
(`Closed`, `Timeout`, `Io`, `Host`, `Malformed`) in `start_replay` and `read_host_run` and removing the unreachable
`Ended::Gone | Ended::Closed` arm fixes every `"terminal host"` leak on this chat Restart path in ~15 lines right
alongside Q4.

#### What the user would still run into

- When the connection closes mid-read, Farhelm cannot tell whether the process exited or merely closed the connection
  (necessary: the socket close doesn't distinguish them).
- Unrelated terminal-session errors still say `"terminal host"` until the queued
  `terminal-process-errors-look-like-host.md` cleanup lands (avoidable, small: rare errors, already queued, nothing
  lost).

#### Doubts

None.

#### What changed

Moved from Option C (`Limits: none`) to `other` (`Limits: small`). A and B rightly showed that
`"the process holding it ended"` can be false for `ClientError::Closed` and that this small chat Restart fix shouldn't
wait for the broader terminal-error cleanup, while still translating all sibling `ClientError` variants on this read
path.

Option: other Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

A Restart failed earlier. Now each attempt waits, then says "Try again". After the third time I feel stuck and want to
know what else I can do. I'd rather keep the conversation, so I don't want to be pushed into deleting it on the first
failure.

#### Decision

Keep "Try again" first, then add that if this keeps happening, I can delete the session. The wording should make clear
that deleting is the last resort.

#### Why

It costs one sentence, and the maintainer particularly dislikes stuck states with no visible way out.

The advice should hold. This message appears only after the old process has identified itself, which is also what Delete
needs from it. The current rule deliberately avoids naming Delete here, because one lost connection doesn't mean the
history is gone. Putting it second respects that.

C is too much for something nobody has seen happen.

#### What the user would still run into

- If the old process stops answering completely, I get a different message, which also ends in "try again". Delete can
  then refuse as well, until that process ends. This is avoidable: Farhelm could ask once more and then end the process,
  as the queued finding about undeletable chat sessions proposes. That finding should cover this case too. It is small,
  because it needs a failed Restart and a frozen process together, and ending the process or rebooting clears it.
- Deleting gives up the history shown in Farhelm. This is necessary when nothing can read it.

#### Doubts

I confirmed from the code, not by running it, that Delete works in this state.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Restart keeps saying "Try again", and after the third time I feel stuck. I want to know what else I can do, without
being pushed to give up my conversation after one hiccup.

#### Decision

Keep "Try again" first. Then add that if it keeps failing, I can delete the session, which gives up its history here.
Leave that out when Farhelm already knows Delete would be blocked.

#### Why

It costs one sentence and gives a way out of a loop. The advice is sound where it appears, because the old process has
just identified itself, and that is what Delete needs. The text shouldn't promise that Delete will succeed.

On the chair's question, a process that stops answering completely is outside this refusal. Restart then fails earlier
and shows a different message. That case belongs to the queued finding about chat sessions that can't be deleted, which
should be extended to cover an old process left by a failed Restart.

#### What the user would still run into

- Deleting gives up the session and its history in Farhelm. Restarting without the old history would avoid that, but
  needs a new confirmation. It is small, because it takes a process that answers but can never be read, and the agent
  keeps its own copy.
- If the process freezes completely, Restart and Delete can both refuse until it ends. This is avoidable through the
  queued finding. It is small, because it needs a failed Restart and a frozen process together, and a reboot clears it.

#### Doubts

None.

#### What changed

I added C's exception for a Delete that is known to be blocked, and B's caution against promising success. I still rate
the frozen process as small, because a typical user is unlikely to meet both failures at once.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I press Restart, wait ten seconds and get “Try again.” I do that twice more. Now I'm wondering whether another attempt
could possibly help, and whether deleting the session would fail in exactly the same way.

I'd want to know my options without being encouraged to throw away a conversation that might still come back.

#### Decision

Keep retrying as the first suggestion. Add that if it keeps failing and I'm willing to give up the session, I can try
Delete, explaining that this removes the session.

#### Why

Restart has already established whose process it is and reached the point of reading the history. Delete normally
doesn't need to read that history. That's useful information I can't discover from the menu alone.

There is an important qualification. A process that stops answering altogether can also prevent Delete from establishing
what it would stop. The related finding about undeletable sessions confirms that some users have no way to grant the
necessary consent. Don't promise that Delete will succeed.

A conditional sentence is enough here. No need to count attempts or build a separate fresh-start operation.

#### What the user would still run into

If the process stops answering even the preliminary checks, both operations can remain blocked. Where Farhelm can
identify the process, the existing Delete follow-up should let me explicitly authorize ending it. That is avoidable and
frustrating, although it takes a further failure beyond the history read described here.

If Farhelm cannot identify what it would kill, refusing is necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: avoidable

### Q4: B, final answer

#### As the user

Restart takes ten seconds and tells me to try again. After several attempts I want to know whether there's another way
forward. I might decide to give up the session, but I'd like to understand what that costs first.

#### Decision

Keep “Try again” first. Add that if the problem persists and I'm willing to give up the session, I can use Delete. Omit
that advice when Farhelm already knows Delete would be refused.

#### Why

This particular refusal comes after Farhelm has identified the process and checked its child. Delete needs those checks
but doesn't need to read the conversation history. The distinction makes Delete useful advice here.

A process that no longer answers even those preliminary checks produces a different refusal. The queued work on
undeletable sessions should cover that case, including the opportunity to authorize ending an identified process.

A new way to resume while deliberately abandoning the displayed history would be useful, but it needs additional
confirmation and recovery behavior for a particularly unusual failure.

#### What the user would still run into

If the process consistently answers preliminary checks but hangs while supplying history, I still can't choose to resume
without that history. Removing this limit would require a confirmed way to skip the history read. Few users should
encounter a process that consistently fails at exactly that stage after an earlier failed Restart.

#### Doubts

None.

#### What changed

I previously counted the separate preliminary-check failure against this decision. A and C persuaded me that it belongs
with the undeletable-session finding. It remains worth fixing there. The narrower limitation C identified is small.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

After an earlier Restart failed, I press Restart on a chat session to bring my conversation back. Farhelm waits ten
seconds and refuses, telling me it couldn't read the conversation history and to "Try again." I try again. Same refusal.
I try a third time—same refusal. I feel trapped in a dead loop following Farhelm's own advice, unsure whether deleting
the session will work or get stuck too.

#### Decision

Fix this in a small follow-up (with wording review) by updating the refusal message to note that Delete still works if
retrying keeps failing, except when the session is in an unidentified error state where Delete is blocked.

#### Why

The maintainer has been explicit against leaving users in a "weird wedged state that you don't know how to get out of"
and against advice that sends users into a dead loop. In `direct_agents.rs`, `HostRunUnread::NotNow` only says
`"Try again."`, whereas `HostRunUnread::Unusable` right below it calls `stopped_direct_refusal`, which names Delete (and
checks `failed_run() != Some(FailedRun::Unknown)` so it never recommends Delete when it would be blocked). Delete
doesn't stream the conversation history (`start_read`), and falls back to signalling the verified host process
(`R-JTD92`), so Delete genuinely works here. Building a brand-new "confirmed Restart without old history" flow across
supervisor, protocol, and UI (Option C) isn't warranted for an `agent-host` that answers `Info` and child-pinning yet
wedges forever on `Read`.

#### What the user would still run into

- If the old process stays permanently wedged on reading history, using Delete removes the session and its Resume offer
  rather than letting me confirm a Restart that skips the old history while keeping Resume. Avoiding that would require
  a new confirmation flow across supervisor, protocol, and UI, which isn't worth its complexity because a typical user
  won't hit a local host that passes `Info` yet hangs forever on `Read`.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

After an earlier Restart failed, I press Restart on a chat session. It waits ten seconds and refuses with "Try again."
After two or three identical refusals, I feel stuck in a loop and want to know whether I have another way out, without
being pushed to discard my session on the first hiccup.

#### Decision

Keep "Try again" first, and add a note (with wording review) that if retrying keeps failing, I can try deleting the
session—making clear that deleting removes the session, and omitting or qualifying Delete when the session is in an
unidentified error state where Delete is blocked.

#### Why

A single conditional sentence prevents an endless "Try again" loop without adding a new confirmed-fresh-start flow
across supervisor, protocol, and UI (Option C). Because `read_host_run` runs only after the host passed tag verification
and child pinning, Delete normally succeeds since it doesn't stream history. Following B's refinement, phrasing it as
"try deleting" avoids overpromising if the process freezes completely in between. On the chair's question: a process
frozen on preliminary checks (`Welcome`/`Info`) fails earlier in `settle_earlier_agent_hosts` and never reaches this
refusal; guarded Delete (`DeleteGuard::NoTabs` on an `Unknown` session with no tabs) refusing an unreadable host belongs
to the separate `hung-exited-chat-session-undeletable` finding, not Q4's wording change.

#### What the user would still run into

- Deleting removes the session and its Resume offer rather than letting me confirm a Restart without the old history
  (avoidable with a new confirmation flow across supervisor, protocol, and UI, but small: requires a local host that
  passes `Info` yet fails `Read` forever).
- If the process freezes on preliminary checks right between this refusal and clicking Delete, guarded Delete can refuse
  too until the process ends or the separate undeletable-sessions work lands (avoidable in that separate finding, but
  small here: requires a further failure in that narrow window, and a process already frozen never hits this refusal).

#### Doubts

None.

#### What changed

Held Option B and `Limits: small`. Adopted B's wording caution against guaranteeing Delete succeeds, and confirmed for
the chair that the completely frozen-process case is outside Q4's refusal scope and `small` rather than `avoidable`
here.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

After a failed Restart, I press Restart again and my conversation is back. That is what I wanted. The remaining oddities
are a session listed as "unknown" when its agent has really ended, or a waiting message that isn't named after two
failures in a row. I'd hardly notice the first, and I'd be unlucky to meet the second.

#### Decision

Nothing new is needed beyond the small message fix from Q3 and Q4.

#### Why

I looked at each leftover in the report:

- **Listed as unknown:** Farhelm couldn't confirm the cleanup, so "unknown" is cautious and fair. Restart and Delete are
  still available.
- **Waiting messages not named:** the queued plan `keep-typed-messages` gives every message a recorded outcome. It
  should check these two cases when it runs.
- **A marked session refused although it was fully read:** its own Replace works, and nothing is lost.
- **"Check the session list and try again" repeating:** nobody could show that this happens.

The most noticeable gap nearby is that Restart after a reboot opens an empty chat without explanation, although the
agent remembers everything. It is older than this plan and already queued with high priority. I'd put it ahead of
everything in this review.

#### What the user would still run into

- After two failed Restarts, a waiting message can go unnamed. This is avoidable, and `keep-typed-messages` is the place
  to fix it. It is small because it takes two failures plus a process Farhelm can't reach, and before this plan the
  message was lost as well.
- "Unknown" can show for an agent that has ended. This is avoidable by showing the exit Farhelm saw. It is small,
  because it misleads nobody into losing work.

#### Doubts

I didn't confirm that `keep-typed-messages` covers both unnamed-message cases exactly.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Restart refuses and says the agent is in a conversation that "cannot be resumed", and offers only an older one. In fact
the newer one may be perfectly usable. I'd believe the message and give up a conversation I could have continued.

#### Decision

Fix that refusal. It should say that the earlier run was in a different conversation from the saved one, and name both
so I can choose. Say that a conversation can't be resumed only when that is true. Nothing else needs new work.

#### Why

I checked C's finding, and it holds. Restart with accepts the newer conversation if I name it, so the message hides a
way out that works. This is the same choice as in Q2 and should use the same words.

On B's points:

- **Partial history after two failures:** the plan deliberately chose not to show a history with a hole in it. A visible
  gap would be better, but it takes two failures and adds states.
- **Waiting messages:** the queued plan `keep-typed-messages` should check both reported cases.

#### What the user would still run into

- I have to pick the conversation myself. This is necessary, because Farhelm can't know which one I want.
- After a failed Restart that couldn't be cleaned up, the list can keep showing the session's earlier status. This is
  avoidable by showing the failed Restart there. It is small, because I was told about the failure and can restart
  again.
- After two failures, the older history can be missing. This is avoidable by showing it with a marked gap. It is small,
  because it takes two failures and the agent keeps its own copy.

#### Doubts

I didn't establish how often the two conversations differ in practice.

#### What changed

I missed C's finding and now choose B because of it. B also corrected me on the session list. I had called "unknown"
cautious and fair, but the app can keep showing the old status instead. I still wouldn't plan work for that alone.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

A restart fails. I try again and the whole chat is blank, although Farhelm still had the earlier conversation. Or I come
back later and see the earlier conversation with no indication that part of the exchange is missing.

I'd want whatever history can safely be recovered, with a visible warning wherever something may be missing. And I'd
want to know whether a message I left waiting ever reached the agent.

#### Decision

Follow up on retaining the recoverable portion of a conversation after successive failures, with a clear warning about
missing history. Include both waiting-message cases in the pending work on recovering typed messages, and make the
session list explain an unresolved restart.

#### Why

The current choice between blank history and apparently complete older history overlooks a useful third outcome. When
the earlier history belongs to the same conversation, show it with an explicit gap. Don't bring back a conversation the
user cleared. The result should be consistent across a host-service restart.

The pending message plan already calls for retaining text and delivery information independently of replay. Verify both
reported failure sequences there, particularly the handoff to a replacement that never answers.

An observed exit can belong to the previous agent. Showing Exited for the replacement would be misleading. But
provisional Unknown can leave the desktop displaying a cached running status indefinitely. An explicit restart failure
would be more useful.

#### What the user would still run into

Output whose only copy disappeared cannot be reconstructed. A message's delivery may also be unknowable. Keep its text
available without automatically sending it again.

#### Doubts

I couldn't establish how much extra state would be needed to distinguish safe partial history from history superseded by
a clear. That could change the scope of the follow-up.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

I press Restart after an earlier attempt failed. Farhelm tells me it can't resume the conversation the agent was using
and gives me only the ID of an older one. I'd assume the more recent conversation was lost. Finding out later that I
could have reopened it would be frustrating.

I'd also want a warning if the history Farhelm recovered was incomplete.

#### Decision

Correct the refusal to identify both conversations when they're valid choices and explain how to select one. Also warn
when recovered history may omit a failed run, and check both waiting-message cases in the pending message-recovery work.

#### Why

C found a concrete defect. The old conversation reader treats every differing identity as impossible to record. A valid
conversation that this recovery path won't save can still be opened explicitly. The refusal should distinguish those
cases.

For successive failures, the existing behavior can produce different histories depending on whether the supervisor
restarted in between. A warning about a possible gap is worthwhile even if reconstructing the missing exchange proves
too complicated.

I agree that an old agent's exit doesn't establish the outcome of its replacement. Keep Unknown where that remains
uncertain. The separate finding about failed Restarts hiding what stopped is the better place to improve the
explanation.

#### What the user would still run into

The user may have to choose between conversations. Missing output cannot be recovered once its only copy is gone.
Recoverable older history can still be omitted after successive failures. Retaining it safely would require
distinguishing matching history from a conversation the user subsequently cleared.

#### Doubts

I'm unsure how much work that last distinction requires.

#### What changed

C's finding makes the wording fix unequivocal. A and C persuaded me against a separate status change. I still favor
investigating partial-history recovery because the earlier conversation can remain available.

Option: B Confidence: unsure Limits: avoidable

### Q5: C, first answer

#### As the user

After a failed Restart (or after restoring an older backup), the old chat process holds a newer conversation that
Farhelm hadn't saved yet, while Farhelm's session record still points to an earlier conversation. I press Restart.
Farhelm refuses and tells me the agent "is in a conversation Farhelm cannot record, so it cannot be resumed" and tells
me to restart naming only the older conversation. That's untrue—the newer conversation is completely valid and
resumable—and Farhelm didn't even tell me its name so I could resume it.

#### Decision

Fix the misleading conversation-mismatch refusal on a settled old host so it honestly says the previous run was in
another unsaved conversation and names both conversations (reserving "cannot record / cannot be resumed" for genuinely
unrecordable IDs). Leave the other leftovers in the report alone.

#### Why

In commit `fffd2a85e` (`direct_agents.rs:3884`), `read_newest_settled_host` passes `|_| false` as `recordable` into
`restart_carry`. That reuses the unrecordable-ID error branch (`"cannot record, so it cannot be resumed"`) even for
normal, resumable conversations, hiding the newer conversation's ID from the user—a small (~15-line) untruth easy to
fold into the Q2/Q3/Q4 wording follow-up. The other report leftovers don't need work: listing an uncleaned/unsaved
failed Restart as `Unknown` even after an exit (`status.rs:413`) is intentional and safer than attributing an old exit
to a new `Launching` generation; the two rare unnamed-waiting-prompt edge cases are superseded by the already-queued
`keep-typed-messages` plan; and bulk Replace's rare mid-reread refusal fails safe with single-session Replace available.

#### What the user would still run into

- When an old run and the saved session disagree on the conversation, I still have to pick which one to resume via
  Restart with. This is necessary because Farhelm must not guess which conversation I want.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, final answer

#### As the user

After a failed Restart (or restoring an older backup), the old chat process holds a valid newer conversation that
Farhelm hadn't saved yet, while Farhelm's session record still points to an earlier one. I press Restart. Farhelm
refuses and tells me the agent "is in a conversation Farhelm cannot record, so it cannot be resumed" and tells me to
restart naming only the older conversation. That's untrue—the newer conversation is resumable—and Farhelm hides its ID
so I can't choose it.

#### Decision

Fix that misleading conversation-mismatch refusal on a settled old host (alongside Q2–Q4) so it honestly says the
previous run was in another unsaved conversation and names both conversations, reserving "cannot record / cannot be
resumed" for genuinely unrecordable IDs. Leave the remaining report leftovers alone.

#### Why

In `fffd2a85e` (`direct_agents.rs:3884`), `read_newest_settled_host` passes `|_| false` as `recordable` into
`restart_carry`, which misuses the unrecordable-ID message on normal resumable conversations and hides the newer ID.
Fixing it is ~15 lines in the same file as Q2–Q4 and honors the 2026-12-24 truthful-messages ruling. None of the other
leftovers warrant new work: the two rare unnamed-waiting-prompt cases are superseded by the queued `keep-typed-messages`
plan; B's partial-history recovery after a double failure adds real complexity to track clears and gaps across hosts for
a double fault the plan explicitly declined; and provisional `Unknown` on an unconfirmed failed Restart
(`status.rs:413,765`) is shared with terminal Restarts and safer than attributing an old exit to a new launch.

#### What the user would still run into

- When an old run and the saved session disagree, I must pick which conversation to resume via Restart with (necessary:
  Farhelm must not guess).
- After a double failure where Farhelm followed a new run and that process also died, the next Restart starts without
  the earlier history (avoidable with cross-host gap/clear tracking, but small: double fault).
- After an unconfirmed failed Restart, provisional `Unknown` lets the session list keep its prior cached status until
  restarted or deleted (avoidable by making failed-Restart `Unknown` authoritative, but small: the user just saw the
  Restart error, and Restart/Delete work).

#### Doubts

None.

#### What changed

Held Option B for the verified `direct_agents.rs:3884` refusal bug (which A missed), and updated `Limits` from
`necessary` to `small` to honestly account for the double-failure history gap and provisional-`Unknown` caching B
raised, neither of which justifies its complexity here.

Option: B Confidence: confident Limits: small
