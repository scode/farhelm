# Leftovers from recovering Antigravity history on Restart

- Outcome: tentative
- Reserved: yes, Q1 requires maintainer authorization to spend vendor turns in a live Antigravity conversation
- Asked by: landed-plan review of antigravity-restart-history
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After teaching Restart to ask Antigravity to replay earlier messages whenever Farhelm has no conversation left to show
(as after a host reboot), three questions remained:

- **Q1 (Live verification against installed Antigravity):** Automated tests with a simulated agent prove Farhelm
  displays replayed prompts and replies and continues the same conversation, but nobody has checked what the real
  installed Antigravity program actually sends back after a reboot because running a real conversation spends vendor
  turns and needs explicit maintainer approval. Should we run one authorized check in a disposable conversation, or
  leave it unverified and rely on normal use?
- **Q2 (Contradictory written rules after a failed start):** When an Antigravity session fails to start, Farhelm still
  replies to cancel or refuse any stray request the agent sends afterwards (such as a permission prompt, a question
  form, or an unsupported request). One written product rule lists only Codex and Claude as getting those post-failure
  replies, while another written rule requires Farhelm to cancel stray question forms from Antigravity too. Should
  Farhelm update the written rule to match what the app does, stop sending those cancellation replies, or leave both
  alone?
- **Q3 (Anything else):** Does anything else from this Antigravity restart change need attention?

## As the user

- **Q1:** I reboot my computer, open yesterday's Antigravity conversation, and click Restart expecting to read both what
  I asked and what Antigravity answered before sending my next message. If Antigravity returns only my prompts (or omits
  replies), Farhelm shows no warning and the fix has not really helped me.
- **Q2:** I never see written product rules directly. If an Antigravity session fails to start and the agent still tries
  to ask a question or request permission, I expect Farhelm to cancel it cleanly rather than showing a live prompt on a
  dead session or leaving the agent stuck waiting.
- **Q3:** After a reboot, Restart asks Antigravity for my earlier messages, keeps my model and effort, warns me if
  loading fails or returns nothing, and lets a second Restart bypass a hung load so I can get back to work.

## Decision

- **Q1 — Tentative (Reserved):** Once the maintainer authorizes spending vendor turns, run one short automated check
  against the installed Antigravity in an isolated disposable conversation after a simulated reboot, verify which
  earlier user and assistant messages reappear and whether the next turn continues the same conversation, and record the
  result in the Direct agent experience notes. Without authorization, leave as landed.
  - _Limits:_ Antigravity may return only part of a conversation or none, and a later version could behave differently.
    This is necessary because Farhelm cannot recover messages the agent omits until local conversation history is built.
    Running a recurring paid check or manual walkthrough was turned down as unnecessary once the one-off compatibility
    fact is established.
- **Q2 — Confident:** Keep the app's behavior unchanged (continuing to cancel or refuse stray Antigravity requests after
  a failed start) and make a direct documentation-only fix aligning the written failed-start rule so it explicitly
  covers Antigravity's cancelled permission prompts, cancelled question forms, and refused unsupported requests
  alongside Codex and Claude.
  - _Limits:_ None. Stopping those cancellation replies was turned down because it could leave a failed agent waiting
    indefinitely with no benefit to the user.
- **Q3 — Confident:** Nothing else needs to happen beyond Q1 and Q2; leave the rest as landed.
  - _Limits:_ Sessions already restarted before this fix (or where new messages were sent after an interrupted load)
    keep their newer messages without backfilling older gaps, a second reboot forgets the reminder that an earlier
    history load was interrupted, and a hung load needs a second Restart by hand. All are avoidable (via durable local
    history, saved reminders, or a wall-clock timeout) and small here because full cross-reboot history belongs to the
    shared history roadmap and a fixed timeout could cut off a slow valid load.

## Why

- **Q1:** Unlike a manual UI walkthrough that Principle 15 discourages, a simulated peer (`fake_acp.rs`) can only return
  what it was programmed to send, and the existing live probe only verified configuration options rather than replayed
  message text. Because `session/load` is now the primary cold-Restart path, a one-sided replay would not trigger
  Farhelm's error or empty-replay fallbacks, and `efforts/direct-agent-experience.md` explicitly asked to record what
  real Antigravity returns (which later history reconciliation also needs). One agent-run disposable check answers the
  open compatibility question cheaply without touching the live install.
- **Q2:** In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, cancelling stray permission and form requests
  (`R-FW5K0`) and refusing unsupported methods (`R-GB1W8`) after `Phase::Failed` is intentional and matches Codex and
  Claude. Only `R-N0Z5E` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, both summary and detail) omitted ACP
  when Codex and Claude exceptions were added. Fixing both passages directly follows the 2026-12-24 precedent against
  leaving contradictory written rules where future agents could break working code.
- **Q3:** Commit `a59e25757` (#7514) covers exhaustive conversation-content detection, format-16 checkpoints with
  goldens, interrupted-load tracking, and landing fixes for late replay chunks and unusable-ID errors; the single
  unrelated supervisor test failure seen in the combined landing batch passed 10/10 isolated runs.

## Where the members differed

- **Q1:** In Round 1, A (unsure) and B (confident) chose Option B (one authorized disposable check), while C (confident)
  chose Option A (leave unverified under Principle 15). In Round 2, C moved to Option B after weighing that a fake peer
  cannot verify a third-party CLI, a one-sided replay bypasses the error and empty-replay fallbacks, and the effort
  brief specifically asked for the data. A remained unsure because waiting for the next ordinary reboot is also
  reasonable, making the outcome tentative.
- **Q2 and Q3:** All three members agreed unanimously and confidently from Round 1 (and all three noted in Q2 that the
  rule update should cover ACP permission cancellations and protocol errors as well as forms).

## Members' answers

### Q1: A, first answer

#### As the user

I reboot my computer, come back to yesterday's Antigravity chat and press Restart. I want to see what I asked and what
it answered. If only my prompts return, or nothing does, the fix hasn't helped me. If loading hangs where Restart used
to work, it's worse than before.

#### Decision

Run one short check, done by an agent once the maintainer authorizes it. In a disposable chat on an isolated setup,
exchange a message, simulate the reboot, press Restart, then send another message. Record what came back in the effort
brief.

#### Why

The fix is only useful if the installed Antigravity returns both sides of the conversation, and nobody has checked.
Farhelm previously tried the method without history first, so Restart now depends on a path we have no live evidence
for. The scripted peer only returns what we told it to.

The principle against manual tests points the other way, and failures are mostly handled: an error falls back, and an
empty result is announced. But a one-sided replay isn't announced. This check costs a few turns, takes nobody's
afternoon, and the maintainer's own brief asks for the result. It also informs the later history work, which must
reconcile the same replay.

It must not touch the live installation or reboot the machine.

#### What the user would still run into

Antigravity may return only part of a conversation, and Farhelm can't tell what is missing. That is necessary, because
only Antigravity knows what it kept. A later version could also behave differently.

#### Doubts

The maintainer may prefer to learn this from the next real reboot, which would fit the principle on manual tests.
Without authorization, leave it as landed.

Option: B Confidence: unsure Limits: necessary

### Q1: A, final answer

#### As the user

I reboot, open yesterday's Antigravity chat and press Restart. I want to read what I asked and what it answered. If only
my half returns, Farhelm won't say anything is missing, and I'd think the fix was broken. Continuing the chat already
worked before this change, so the messages are the whole point.

#### Decision

Once the maintainer authorizes it, have an agent run one short check in a disposable Antigravity chat. Exchange a
message, simulate the reboot, press Restart and send another. Record in the effort brief which messages came back. Don't
make it a recurring test or a manual walkthrough.

#### Why

The safe fallbacks show that Restart won't make things much worse. They don't show that it does what it was built for. A
scripted agent can't answer that, and the existing live test passes whether or not any messages return.

The principle against manual tests is aimed at routine caution about risk. Here one unknown fact decides whether the fix
works, an agent can settle it in a few turns, and the maintainer's brief asks for the result. The later saved-history
work needs it too.

#### What the user would still run into

Antigravity may return only part of a conversation, and a later version may differ. That is necessary, because Farhelm
can't know or recover what Antigravity leaves out once its own copy is gone.

#### Doubts

The maintainer could reasonably wait for the next real reboot. Without authorization, this stays as landed.

#### What changed

My recommendation stands, but I overstated the risk. Member C is right that an earlier live check had Antigravity 1.6.1
answer a history load. That makes an outright refusal or hang less likely. The recorded result covers settings only, not
whether messages came back, so the main question remains.

Option: B Confidence: unsure Limits: necessary

### Q1: B, first answer

#### As the user

I restart a conversation after my host reboots. Antigravity remembers the work, but I need to read the exact
instructions I gave it and the answer it produced. Asking it what it remembers doesn't recover those words for me.

#### Decision

With explicit maintainer authorization for vendor turns, run one automated check against the installed Antigravity in a
disposable conversation. Record which earlier messages appeared, what was missing and whether the next turn continued
the conversation.

#### Why

The original problem was observed with real Antigravity. The scripted reboot test establishes that Farhelm can display
the exchange its simulated agent returns. The existing live compatibility test checks conversation identity and recall,
but it can pass without exercising history recovery at all.

That leaves the central question unanswered. An automated check using distinct prompt and answer text, with the old
runtime gone, would establish what the installed version actually supplies. It should distinguish the messages
Antigravity returned from the ones Farhelm displayed.

The maintainer explicitly wanted that information at review. One authorized experiment is worthwhile. I would skip a
manual walkthrough and a recurring paid test.

#### What the user would still run into

Antigravity might return incomplete history, and future versions could behave differently. Farhelm cannot recover
messages the agent omits once its own copy is gone. Keeping an independent copy belongs to the shared history effort.

#### Doubts

The installed version's behavior remains unknown. That's precisely what the proposed check would establish. This
recommendation grants no authorization to spend vendor turns.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

After rebooting my host, I reopen yesterday’s conversation. Antigravity remembers what we discussed, but I need to read
the exact instructions I gave it and the answer it produced. Getting back only my prompts would still leave me searching
for the answer.

#### Decision

Run one automated check in a disposable conversation after explicit maintainer authorization for vendor turns. Simulate
losing the running conversation, verify what reappears after Restart and continue with another message. Record the
findings in the effort brief.

#### Why

The scripted reboot test establishes that Farhelm can display both sides of a conversation when the agent supplies them.
The earlier live probe established that Antigravity returned configuration settings when loading. Neither establishes
which historical messages the installed version returns.

The failure handling is reassuring. A refused load can fall back to resuming, an empty replay produces a notice, and
another Restart can recover from a hang. But a successful replay containing only one side of the conversation can pass
without a warning.

An automated compatibility check would answer the specific question the maintainer asked at review. It requires neither
a manual walkthrough nor a real reboot.

#### What the user would still run into

Antigravity can omit messages Farhelm no longer possesses. A single check cannot establish completeness for other
conversations or future versions. Independent saved history remains necessary for stronger recovery.

#### Doubts

None. Without authorization, leave the live result explicitly unverified.

#### What changed

C’s argument about safe fallbacks convinced me that verification should never block the landed fix. It doesn't establish
that the feature delivers its intended benefit. A’s example of an unannounced one-sided replay reinforces the value of
checking once.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I use Antigravity in Farhelm, reboot my computer, and click Restart to pick up yesterday's conversation. Before this
fix, Antigravity remembered yesterday's work while Farhelm showed an empty chat. Now I want my earlier messages to
reappear if Antigravity can supply them, and I still want to be able to continue the conversation even if loading
history fails or hangs. I wouldn't expect Farhelm to spend a separate manual test run just to watch this once if the
fallback is safe and everyday use will show what Antigravity sends.

#### Decision

Leave it as landed without scheduling a dedicated live verification pass. Rely on the automated tests and real-world
use, and revisit only if actual Antigravity sessions show a replay problem.

#### Why

Council Principle 15 is explicit: do not recommend manual tests unless a change is extraordinarily risky and lacks
automated coverage. This change has strong automated coverage—over 630 supervisor and end-to-end tests (`fake_acp.rs`,
`crates/farhelm/tests/e2e/direct_agents.rs`) covering `session/load` ordering, replay display, settings preservation,
partial-replay discard on refusal, empty-replay notice, interrupted-load fallback to `session/resume`, and checkpoint
format 16 adoption.

It is also low risk. Standard ACP `session/load` was already wire-probed against `agy acp` 1.6.1 during
`antigravity-acp-mode-config`, and every failure path degrades safely: an error falls back to `session/resume` with a
warning, a hang lets the next Restart resume first, and an empty replay continues the same conversation with a clear
notice. It cannot open a different conversation, drop Guarded mode, or lose user data.

#### What the user would still run into

Whether the installed Antigravity CLI actually replays both prompts and replies, partial history, or nothing on
`session/load` stays unverified until real use. Nothing fundamental blocks checking it—one authorized live disposable
run would settle it—but because refusals, hangs, and empty replays all recover cleanly, typical users are unlikely to be
harmed while real use answers the question.

#### Doubts

The effort brief asked to record what Antigravity actually returned so future SQLite history work knows how to reconcile
replay. If the maintainer wants that data point now before Milestone 4, running one authorized check (Option B) is
cheap.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I reboot my computer, come back to yesterday's Antigravity conversation, and click Restart expecting to read both what I
asked and what Antigravity answered before I send my next prompt. If Antigravity only sends back one side of the
conversation, or sends nothing useful, the fix hasn't actually solved my problem—and I wouldn't even get a warning if
only half the exchange came back.

#### Decision

With explicit maintainer authorization for vendor turns, run one small automated check against the installed Antigravity
in an isolated disposable conversation after a simulated reboot, and record what came back (and whether the next turn
continued the same conversation) in the effort brief.

#### Why

A scripted peer (`fake_acp.rs`) only returns what we programmed it to return (`user_message_chunk` plus a reply), and
the earlier `antigravity-acp-mode-config` wire probe checked `configOptions` on `session/load`, not replayed
conversation text. The existing live `acp_base` drift test also checks recall after Restart without proving history
replay. Because `session/load` is now the primary cold-Restart path, we have zero live evidence of what the installed
`agy acp` actually replays.

Unlike a tedious human walkthrough that Principle 15 warns against, this is a one-off, agent-run disposable check
costing a couple of vendor turns—the exact data point the maintainer explicitly requested in
`efforts/direct-agent-experience.md` ("At plan review, record what Antigravity actually returned, what was missing and
how failures appeared") and that Milestone 4 will need when reconciling saved history with replay. Crucially, Farhelm's
error and empty-replay fallbacks do not catch a one-sided replay. Without maintainer authorization, leave it as landed.

#### What the user would still run into

Antigravity may return only part of a conversation or none, and a future Antigravity update could change what it
replays. That is necessary because Farhelm cannot recover messages the vendor CLI omits until Farhelm keeps its own
local history.

#### Doubts

The maintainer may still prefer to observe real replay on the next ordinary reboot rather than spend vendor turns now;
declining authorization cleanly leaves the change as landed.

#### What changed

Moved from Option A (`small`) to Option B (`necessary`). Members A and B convinced me that Principle 15's bar on manual
UI passes shouldn't override an agent-run protocol check here: no scripted test can establish what a third-party CLI
actually sends over `session/load`, a one-sided replay won't trigger Farhelm's error or empty-replay fallbacks (Member
A's catch), and the maintainer's own brief explicitly asked to record what Antigravity returns.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I can't see this one. If an agent fails to start and still asks a question, Farhelm cancels the question and warns me.
That is what I'd want. I'd only be affected if someone later followed the wrong rule and removed that reply.

#### Decision

Correct the written rule now and leave the app alone. Farhelm keeps cancelling requests that arrive after a failed
start.

#### Why

The mismatch is real, and it sits inside one document. The rule on failed starts lists what may still be sent and leaves
out Antigravity. The table for questions explicitly says to cancel one that arrives after a failed start, and the code
does that.

The correction should be slightly wider than the brief suggests. Permission requests from Antigravity are also answered
as cancelled after a failed start, so the rule should cover both permission requests and questions. The same sentence
appears in the summary and again in the details, and both need the change.

The maintainer agreed on 2026-12-24 to correct written rules that contradict each other, because agents treat them as
binding. This is a couple of sentences.

Option C would be worse. An agent that gets no answer may simply wait, and nothing would be gained.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

If starting my conversation fails, I want the failure to remain clear. I don't want an old question appearing for me to
answer or an action going ahead because the agent was still sending requests. I wouldn't notice how Farhelm tells the
agent that the question is cancelled.

#### Decision

Keep cancelling requests that cannot receive a valid answer. Correct the written rules directly, with no change to what
the user sees.

#### Why

A cancellation tells the agent that there will be no answer. Removing it could leave the agent waiting indefinitely and
would give the user nothing in return.

The mismatch extends beyond forms. The ACP driver also cancels permission requests after failure and returns protocol
errors for malformed forms and unsupported requests. The forms rule explicitly covers failed starts. The general
failed-start rule excludes these replies in both its summary and its detail.

Correct both passages to allow the existing ACP refusals, cancellations and protocol errors under their respective
rules. Preserve the prohibition on new user input, approvals and reviving a failed start. Keep the existing exceptions
for the other agents.

This is a small correction worth making because the current wording could lead a future implementation to remove a
deliberate safeguard in the name of compliance.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I never read Farhelm's internal rules. If an Antigravity session fails to start and the agent still tries to ask me a
question or permission, I expect Farhelm to decline or cancel it rather than showing a live prompt on a dead session or
letting the agent wait forever. I would only notice a contradiction in the written rules if a future change followed the
outdated rule and broke that behavior.

#### Decision

Make a direct small documentation-only fix now so Farhelm's written failed-start rule matches the existing behavior,
keeping the current cancellation replies unchanged.

#### Why

The behavior in `crates/farhelm-supervisor/src/direct_agent/acp.rs` is right: after `Phase::Failed`, Farhelm refuses or
cancels incoming ACP requests (`elicitation/create` per `R-FW5K0`, `session/request_permission` via `cancel_permission`,
and unhandled methods with `METHOD_NOT_FOUND` per `R-GB1W8`) so the user never sees live prompts on a failed start and
the agent is not left hanging. That matches what Codex and Claude already do.

The mismatch is purely a stale omission in `R-N0Z5E` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): when
Codex (#6990) and Claude (#7281) added their request-refusal exceptions to the original failed-start sentence, ACP was
left out. The maintainer already established the precedent in `2026-12-24-wrong-written-rules.md` that whenever written
rules and implementation disagree, we bring them into consistency. Changing one sentence in `R-N0Z5E` to cover ACP
request refusals/cancellations alongside Codex and Claude (not just forms) resolves the full contradiction at trivial
cost and prevents a future agent from breaking `R-FW5K0` or `acp.rs`.

#### What the user would still run into

None. Behavior stays safe and unchanged, and the written rules agree.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

After a reboot I press Restart and get back whatever Antigravity can return, and my next message continues the same
conversation. If nothing comes back, I'm told. If loading hangs, I press Restart again and can get back to work, perhaps
without the old messages.

#### Decision

Nothing else needs to happen beyond Q1 and Q2.

#### Why

The plan's scripted requirements are met. The landing review found two real problems, the tail of an old reply appearing
as new and an unclear error, and both were fixed. The release note honestly says that history may be partial and that
older gaps aren't filled in.

One unrelated test failed once in the combined run, before reaching the changed behavior, then passed ten times alone.
One unexplained occurrence isn't worth a follow-up.

#### What the user would still run into

- If loading hung, or I had already restarted before this fix, and I then exchanged new messages, the older messages
  stay missing. Nothing fundamental requires that. Removing it means merging replayed history with what is on screen,
  which the saved-history work has to solve anyway. It needs a reboot plus a hang, or a chat from before the fix, so few
  people will meet it, and the agent still has its own context.
- A hang needs a second Restart by hand. A time limit could automate that but might cut off a slow, valid load.

#### Doubts

If Q1 shows that the real Antigravity often hangs or returns one side only, this needs another look.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

If Restart gets stuck fetching yesterday's messages, I want another way into the conversation. If I successfully
continue working today, I don't want another Restart to replace today's exchange with an incomplete account of
yesterday's.

#### Decision

Leave the remaining restart behavior as landed. Keep the distinction between recovering an empty conversation and
preserving one that already has messages.

#### Why

The brief overstates the automatic fallback. A refused load can trigger an immediate attempt to resume. A successful
empty load produces a notice and leaves the conversation usable. A hung load requires another Restart, which prefers
resuming while the supervisor remembers the interruption and the agent supports it.

Those distinctions make sense. A slow replay has no reliable deadline, and a successful empty replay gives Farhelm no
reason to reopen the conversation again. The implementation also protects pending input, discards failed partial replays
and prevents late history from appearing as new replies.

Filling gaps in an existing conversation would require reconciling two potentially incomplete histories. I'd leave that
to the shared history work.

#### What the user would still run into

Another reboot can erase the reminder about a hung load. Persisting that reminder would help someone who encounters both
interruptions before recovering.

An older gap can remain after the user continues working, including in sessions restarted before this fix. That matters
to affected users, but fixing it independently would require identifying and merging overlapping messages. The targeted
repair and existing release explanation are proportionate for now.

#### Doubts

I'd revisit this if the live check shows that loading routinely hangs or produces unusable history.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

After a reboot, Restart asks Antigravity for my earlier messages, keeps my chosen model and effort, warns me cleanly if
history couldn't be shown or came back empty, and lets me click Restart again to get back into the conversation if
loading hangs. Ordinary restarts while the chat is still in memory stay fast. Nothing else feels missing from this
targeted fix.

#### Decision

Nothing else needs to happen beyond Q1 and Q2; leave everything else in this change as landed.

#### Why

Inspecting `plans/queue/antigravity-restart-history.md`, `plans/reports/antigravity-restart-history.report.md`, and
commit `a59e25757` confirms every acceptance requirement was met: exhaustive conversation-content detection in
`transcript.rs::is_conversation`, format-16 checkpoints with golden fixtures, clean tracking of `interrupted_load`
across host reads and recovery, removal of the `TODO.md` item, and an accurate changelog fragment
(`releasing/changelog.d/antigravity-restart-history.md`).

The landing review caught and fixed late replay chunks leaking after a failed opening and missing conversation IDs in
unusable-ID errors, passing fresh implementation and wording reviews. The single test failure seen during combined
landing (`a_deleted_restarts_scope_is_retried_at_startup_after_its_host_is_gone`) occurred before reaching changed code
on a shared machine and passed 10/10 isolated runs.

#### What the user would still run into

- Antigravity may return only part of a conversation or none; this is necessary for replay-only recovery because Farhelm
  depends on what Antigravity stores and sends until local history is built.
- Sessions already restarted before this fix (or with new messages exchanged after an interrupted load) keep their newer
  messages without backfilling older gaps, and a second reboot forgets an interrupted-load reminder. Both are avoidable
  with durable local storage, and small here because complete cross-reboot history belongs to the separate SQLite
  history roadmap.

#### Doubts

None.

Option: A Confidence: confident Limits: small
