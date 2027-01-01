# Leftovers from showing context usage after manual compaction

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of context-after-compact
- Commit: fdc26c082375b773bfe37e77e270036b4990f5bb
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After landing `/compact` in Codex (Farhelm) and Claude (Farhelm) chats so the context meter updates with a `~`-marked
estimate as soon as manual compaction finishes:

1. **Stop controls during a rare Codex turn/compaction overlap.** If a user chooses `/compact` in an idle Codex chat
   just as Codex happens to start a turn on its own (for example, from an internal wake-up) before receiving the
   compaction request, Escape, Ctrl+C, and the **Stop turn** button (if that turn opens a question) all target the
   pending compaction until it finishes or fails; **Stop** on the session row in the sidebar ends the whole agent
   immediately. Should this stay as landed, or should **Stop turn** beside a waiting question be changed to stop the
   displayed turn?
2. **Untested end-to-end Claude compaction.** Automated tests exercised Farhelm's new Claude compaction support only
   against simulated Claude responses, while an earlier check ran the real Claude CLI outside Farhelm. Should this stay
   as landed, or should we plan and run an automated test that runs Farhelm's own compaction support against the real
   Claude CLI using a local mock model server (spending no paid API turns)?
3. **Anything else.** Now that this change has landed, does anything else in it need attention—in particular, Codex
   post-compaction estimates currently accept only exact Codex version `0.180.0`, so updating Codex to `0.180.1` or
   `0.181.0` drops the context estimate?

## As the user

1. You pick `/compact` in an idle Codex chat. Only if Codex happens to start a turn on its own in the split second
   before receiving `/compact` (and doesn't refuse compaction as busy) can both run together. If that turn also opens a
   question showing a **Stop turn** button before compaction settles, clicking **Stop turn** tries to cancel the
   compaction instead of the turn, and after about ten seconds tells you it is still running and how to end it. Sidebar
   **Stop** still ends the agent at any time.
2. You run `/compact` in a Claude (Farhelm) chat expecting a shorter conversation and a fresh context reading. If
   Farhelm misunderstands what the real Claude CLI sends back during compaction, `/compact` could disappear from the
   menu, fail, or block new messages for up to 30 minutes waiting for a completion signal Farhelm never recognizes.
3. You update Codex routinely—say to `0.180.1` or `0.181.0`—and run `/compact` as usual. Compaction succeeds, but the
   context meter disappears and says "Context usage unavailable" on every session even though Codex sent the same
   estimate, leaving you back where you started until Farhelm ships a release recognizing the new version number.

## Decision

1. **Tentative — Leave as landed, no follow-up.** Keep Escape, Ctrl+C, and **Stop turn** aimed at the pending
   compaction; do not schedule separate work for this overlap.
   - _Limits:_ During that overlap, neither keyboard shortcuts nor **Stop turn** beside a waiting question can stop the
     concurrent turn until compaction finishes or fails (sidebar **Stop** still works). This is avoidable (splitting
     **Stop turn** and tracking two concurrent stop targets would remove it), and small because hitting an unprompted
     turn plus a question inside that sub-second idle window is very unlikely. Changing **Stop turn** now was turned
     down because the status line above the prompt tracks only one stop target at a time, so retargeting the click would
     also require redesigning how overlapping stop feedback is shown.
2. **Confident — Follow-up (automated integration test, zero paid API turns).** The app stays as landed for now. Plan
   and run an automated test extending Farhelm's existing local Claude integration test so Farhelm's own compaction and
   context-reading support runs end to end against the real Claude CLI using a local mock model server (spending no paid
   turns).
   - _Limits:_ A local mock model server cannot prove live Anthropic account behavior, custom user hooks, or future
     Claude releases. That is necessary without spending paid API turns or testing unreleased software. A paid
     live-account test was turned down because its extra evidence does not justify its cost.
3. **Confident — Change (small follow-up).** Accept Codex post-compaction context estimates on Codex `0.180.0` and later
   whenever Farhelm's existing sanity checks on the compaction report pass, instead of restricting to exact version
   `0.180.0`. Leave the separate open report where Stop stops working if Codex runs a second compaction attempt inside
   the same turn to be weighed separately.
   - _Limits:_ Codex versions older than `0.180.0` still show no post-compaction estimate (avoidable by auditing older
     releases, small since updating Codex is easy), and ambiguous or multi-report compactions still leave the meter
     blank (necessary because no trustworthy count exists). If a future Codex release ever changes the meaning of that
     undocumented report without changing its shape, Farhelm could briefly show an inaccurate `~` estimate until the
     next ordinary turn (necessary because Codex does not document it as a stable contract). Keeping an exact-version
     allowlist was turned down because it guarantees user-visible breakage on every routine Codex update.

## Why

1. While Member B accurately pointed out that **Stop turn** (`question_dock.rs:1304`) promises to stop the turn asking a
   question, `stop_turn_shown()` (`view.rs:6364`) shares `Stoppable::running()` and `stop_asked()` (`view.rs:12426`)
   with Escape/Ctrl+C. Retargeting the click alone would leave the activity line showing `"Compacting…"` without stop
   feedback or require tracking two concurrent stop targets, which is unwarranted for a four-coincidence idle race.
2. All 103 Claude adapter tests (`claude-v2.test.mjs`) ran against a hand-written fake SDK, while the planning probe ran
   SDK `0.3.358` outside Farhelm's adapter; `supportsSummary()` sets a floor of `0.3.354`/`2.1.354` and
   `claude/compact.rs` strictly validates event shapes. `scripts/claude-host-proof/run.py --driver` already runs the
   production driver, adapter, and pinned real SDK (`0.3.354`) against a local streaming server with zero vendor turns,
   making an automated compaction step the right verification (not a manual test).
3. `crates/farhelm-supervisor/src/direct_agent/codex/compact.rs:92` checks `== Some("farhelm/0.180.0")`, and `0.181.0`
   prereleases already exist. Neither the effort brief nor the plan asked for an upper ceiling; ordinary Codex context
   readings have no upper cap, Claude uses a `>=` minimum floor, and `codex/compact.rs::estimate()` already enforces
   strict shape, single-report, zero-breakdown, and non-window checks.

## Where the members differed

- **Q1:** In Round 1, Seats A and C chose Option A (leave as landed) while Seat B chose `other`, noting there is no
  permanent Stop button beside the prompt and proposing that **Stop turn** beside a waiting question target the
  displayed turn. In Round 2, Seats A and C verified Seat B's UI fact and held Option A (pointing out that
  `stop_asked()` tracks one stop target at a time and the mismatch needs four coincidences), while Seat B held `other`;
  stopped after Round 2 as a 2–1 tentative majority.
- **Q2:** All three members agreed from Round 1 on Option B with confidence and necessary limits; no debate was needed.
- **Q3:** All three members flagged the exact `0.180.0` version pin in Round 1 under Option B, but Seats A and C
  proposed `>= 0.180.0` while Seat B proposed keeping exact-version checks updated via Codex compatibility tests. In
  Round 2, Seat B was persuaded by the predictable breakage on every routine Codex update and moved to `>= 0.180.0`,
  reaching unanimous confident agreement.

## Members' answers

### Q1: A, first answer

#### As the user

I choose `/compact` in an idle Codex chat. To hit this, Codex would have to start working by itself in the instant
before my request reaches it. I can't come up with a realistic way to get there. Farhelm already withholds `/compact`
while a goal is active or background agents are running, and those are what make Codex act by itself. If it did happen,
I'd press Stop, see "Stopping", and after about ten seconds be told it is still running and how to end it.

#### Decision

Leave it. Keep one Stop beside the prompt, aimed at the compaction I can see.

#### Why

- The overlap needs an unprompted turn to land in a tiny window, and nothing is lost.
- The user is told when Stop hasn't worked. Stop on the session row always works.
- Two Stop controls, or one whose target changes, would add confusion and subtle state to everyday use.
- Landing already fixed the serious part: a refused compaction no longer ends the session.

This is separate from a queued review finding, where Stop does nothing during a second compaction pass. That one needs
no coincidence with an unprompted turn. See Q3.

#### What the user would still run into

In this overlap, Stop beside the prompt can't end the other turn until the compaction settles. Nothing fundamental
requires that. Removing it would take a second Stop target, or one Stop that ends both. A typical user won't meet it.

#### Doubts

I didn't check how long Codex keeps both pending if it accepts the compaction instead of refusing it. The wait is capped
at 30 minutes.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I choose `/compact`, and in that instant Codex starts a turn of its own and asks me a question. Beside the question I
see **Stop turn**. I'd expect it to stop the turn that is asking. Instead the line changes to "Stopping", and after
about ten seconds says it is still running and names the way out. I'd be puzzled, but I'd know it hadn't worked. I still
can't think of an ordinary way to get here.

#### Decision

Leave it as landed. Don't schedule work for **Stop turn** alone. If the queued compaction Stop problems are fixed later,
give **Stop turn** the meaning its label promises in that same change.

#### Why

- Member B is right about the label. In this state the button's help promises something it doesn't do.
- Reaching it takes an unprompted turn in a tiny window, a question from that turn before compaction settles, and a wish
  to stop rather than answer.
- The fix is slightly more than retargeting a click. While compaction is pending, the activity line tracks only a stop
  aimed at compaction. A retargeted click would leave it saying "Compacting…", with no sign that the press registered.
  The feedback and a written rule would need changing too.
- A queued finding, where Farhelm recovers a running turn it can't offer a Stop for, already needs a separate target for
  the turn. That is the sensible place to settle this.

#### What the user would still run into

During the overlap, neither Escape, Ctrl+C nor **Stop turn** ends the other turn until compaction settles. Nothing
fundamental requires that. Removing it takes a separate turn target with its own feedback. A typical user won't meet it,
and Stop on the session row still works.

#### Doubts

If the feedback change proves trivial, B's correction would be reasonable too. I just wouldn't plan it by itself.

#### What changed

I had described a Stop button beside the prompt, which doesn't exist. B's correction shows a real mismatch in the label.
It didn't change my decision, because the mismatch needs even more coincidences than the original overlap, and the user
is told when the stop fails.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I start compacting a conversation and press Escape because I’ve changed my mind. I expect it to cancel compaction. I
wouldn’t expect it to interrupt unrelated work that Codex happened to start.

If Codex also asks me a question and I click **Stop turn** beside that question, though, I expect the turn asking it to
stop.

#### Decision

Keep Escape and Ctrl+C aimed at compaction while it’s pending. Make the existing **Stop turn** button beside a question
target the displayed turn when there is one. Don’t add another button.

#### Why

The brief overlooks a distinction in the desktop. There’s no permanent Stop button beside the prompt. The button appears
with a question, and its help explicitly promises to stop the turn and withdraw its questions.

Currently that button shares the keyboard shortcuts’ preference for compaction. It can therefore do something different
from what its label promises.

The landing fixes already let the host interrupt a separately identified turn without touching compaction. The desktop
also knows which turn was displayed when the click began. Using that information for the existing button is a small
correction that needs no new interaction design.

#### What the user would still run into

Without a question, stopping the concurrent turn separately still requires waiting for compaction to settle or ending
the whole agent from the sidebar. Removing that limitation would require another control or shortcut. The overlap
requires an independently started turn during the narrow interval after Farhelm commits to dispatching an idle-only
command. I wouldn’t add a control for that.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I choose `/compact` and then press Escape because I’ve changed my mind. I expect that to stop compaction.

If Codex also asks me a question, I see a button labelled **Stop turn** beside it. Its help says it will stop the turn
and withdraw its questions. That’s what I expect when I click it.

#### Decision

Keep the existing keyboard shortcuts aimed at pending compaction. Make **Stop turn** beside a question stop the
displayed turn when there is one. Add no controls.

#### Why

The question button already has a specific purpose that distinguishes it from Escape. Even during ordinary use, clicking
it can immediately stop a turn while Escape first dismisses the form.

The supervisor already accepts a stop naming the concurrent turn. The desktop already records which turn was visible
when the press began. Using that target for the existing button requires no new state, cycling between targets or
additional controls.

#### What the user would still run into

Without a question, the user still has to wait for compaction to settle before interrupting the concurrent turn
separately, or end the whole agent from the sidebar. Removing that limitation would require another control or shortcut.
The narrow timing window and existing idle checks make that unnecessary.

#### Doubts

None.

#### What changed

A and C make a persuasive case against adding another control for this overlap. I agree with that. Their reasoning
doesn’t address the existing button’s explicit promise to stop the turn asking the question. Honoring that promise is a
small correction even if the overlap is exceptionally uncommon.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm in an idle Codex chat and pick `/compact` from the slash menu. Normally nothing else is running, so pressing
**Stop** beside the prompt cancels the compaction. Only if Codex starts a turn on its own in the split second before it
receives my `/compact` could both be in flight at once. If that happened and I wanted to stop that turn immediately,
pressing **Stop** beside the prompt would try to cancel the compaction instead. Once compaction finishes or fails,
**Stop** beside the prompt stops the turn, and **Stop** on the session row in the sidebar ends the whole agent
immediately.

#### Decision

Leave this as landed with no follow-up, keeping a single **Stop** button beside the prompt.

#### Why

Hitting this requires an unusual coincidence: choosing `/compact` on an idle Codex chat with no active goal, Codex
starting an unsolicited turn in the sub-second gap between host handoff and Codex reading the request, Codex not
immediately refusing the compaction as busy, and the user wanting to cancel that turn before compaction settles without
using sidebar **Stop**.

The landing review already fixed the serious halves of this overlap—closing or warning about the earlier turn on
disconnect/gap, letting a busy refusal fail only the compaction, and accepting turn stops on the supervisor (`codex.rs`,
`runtime.rs`). Offering two Stop controls beside the prompt or adding stop-priority cycling to `Stoppable::running()`
(`view.rs`) would add UI and keyboard complexity for a race almost nobody will ever see.

#### What the user would still run into

During that rare overlap, while compaction is still pending, **Stop** beside the prompt cannot cancel the concurrent
Codex turn; the user must wait for compaction to finish or fail, or use **Stop** on the session row. Nothing fundamental
requires this—a second control or stop-both behavior could remove it—but typical users are unlikely to encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I choose `/compact` in an idle Codex chat. Normally no turn is running, so pressing Escape or Ctrl+C cancels the
compaction. Only if Codex starts a turn on its own in the split second before my request reaches it—and does not
immediately refuse compaction as busy—could both be in flight at once. If that unsolicited turn also opened a question
with a **Stop turn** button before compaction settled, clicking **Stop turn** would still try to cancel compaction
instead of stopping the turn. Once compaction finishes or fails, normal turn stopping works again, and **Stop** on the
session row ends the whole agent at any time.

#### Decision

Leave this as landed with no follow-up, keeping keyboard stops and **Stop turn** aligned on the pending compaction.

#### Why

Member B is right about the UI: there is no permanent Stop button beside the prompt, and **Stop turn**
(`question_dock.rs:1328`) appears only beside a waiting question with help promising to stop the turn and withdraw its
questions.

Still, reaching that mismatch takes four coincidences at once: an idle `/compact` with no active goal or background
work, an unsolicited Codex turn starting in the sub-second handoff window, Codex keeping compaction pending rather than
refusing it as busy, and that unsolicited turn opening a structured question before compaction settles. Worse,
retargeting `stop_turn_shown()` (`view.rs:6364`) to `shown.turn` is not a clean one-line fix: `stop_asked()`
(`view.rs:12426`) prioritizes `compact_target()` over `self.stopping`, so clicking **Stop turn** would either lose
`Stopping` status and its 10-second warning or force tracking two concurrent stop targets (`stopped_compact` and
`stopping`). Adding split-stop state for an unreachable four-coincidence leftover isn't justified.

#### What the user would still run into

During that rare overlap while compaction stays pending, neither Escape/Ctrl+C nor **Stop turn** beside a waiting
question can cancel the concurrent Codex turn until compaction finishes or fails; sidebar **Stop** still ends the agent
immediately. Nothing fundamental requires this—splitting **Stop turn** and tracking both stop targets would remove
it—but typical users will never hit it.

#### Doubts

None.

#### What changed

Held Option A after checking `question_dock.rs` and `view.rs`. Member B's factual correction about **Stop turn** is
real, so I updated "As the user" and "Why" accordingly, but didn't adopt `other` because the mismatch requires four
coincidences and retargeting `stop_turn_shown` clashes with `stop_asked()`'s single-target stop tracking.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

My Claude chat is nearly full, so I choose `/compact` and expect a shorter conversation and a new reading. If Farhelm
misreads what Claude sends back, I might be told that compaction failed, or that it "may have compacted", after spending
tokens on it. I'd stop trusting the command.

#### Decision

Plan a small follow-up that extends the existing isolated Claude check to cover `/compact`, then run it once. It uses
the real Claude software with a scripted stand-in for the model, so it needs no account and spends no turns.

#### Why

- The fake SDK only repeats what we believe Claude sends. The probe showed that the real SDK can compact, not that
  Farhelm follows it correctly.
- Farhelm accepts success only after an exact sequence of events, and it tracks session identity across `/clear`.
  Compacting after a clear is a plausible place for a mismatch.
- The gap is wider than compaction. Every new Claude (Farhelm) session now uses a successor to the adapter this check
  last covered, and I found no record of a run since.
- The check already drives prompts, approvals, Clear and Restart through Farhelm's own code. It needs a compaction step,
  a compaction after Clear, and a check of the reading.
- This is a repeatable automated test, so the principle against manual tests doesn't apply.

The repository requires separate opt-in for this check, so approving the plan should explicitly include running it. A
live vendor run adds too little to justify its cost.

#### What the user would still run into

A later Claude release could still change its behavior. That is necessary, since nobody can test future releases.

#### Doubts

The scripted model may need some work to answer Claude's summary request convincingly.

Option: B Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I’ve spent a long time working with Claude and want to make room for another substantial request. I’d be frustrated if
Claude finished summarizing but Farhelm kept me waiting, or told me it couldn’t tell whether the conversation had
changed. I wouldn’t want to risk paying for a second summary to find out.

#### Decision

Plan one automated check that runs Farhelm’s Claude compaction against the real SDK and a local scripted server. Spend
no vendor turns.

#### Why

A mismatch could affect every compaction on an affected Claude version. The consequences extend beyond a missing
percentage. An unrecognized completion can leave submissions blocked for up to thirty minutes.

The planning probe established that Claude can provide the necessary information. The fake SDK tests establish how
Farhelm handles the events it expects. Neither establishes that the two agree when connected.

There’s already an isolated test running the production driver, adapter, SDK and CLI against a local provider. Extend it
with an ordinary exchange, manual compaction, a checked estimate and a subsequent message in the same conversation.
Check that measuring context generates no additional model request.

The existing fixture pins SDK 0.3.354, while the planning probe used 0.3.358. That makes the supported minimum
particularly worth checking. Rerunning the existing fixture unchanged wouldn’t exercise compaction.

#### What the user would still run into

A scripted provider cannot establish how an individual account, its limits or future Claude releases will behave. The
existing live test doesn’t exercise compaction either. A paid walkthrough would offer limited additional evidence.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I'm using a Claude (Farhelm) chat and choose `/compact` from the slash menu expecting it to summarize my conversation
and immediately refresh the context meter. Because Farhelm's own Claude compaction and context-summary code has never
run against the real Claude SDK, any mismatch in how the real SDK reports commands, compaction events, or context
summaries could make `/compact` silently disappear from the menu, fail, or leave the context meter blank in every real
Claude session.

#### Decision

Plan and run an automated integration test using the local scripted server against the real Claude SDK and CLI—spending
zero vendor turns—to exercise Farhelm's own compaction and context-reading code end to end.

#### Why

All 103 adapter tests (`claude-v2.test.mjs`) and Rust tests ran against a hand-written fake SDK that mirrors the
author's assumptions, while the planning probe ran outside Farhelm's adapter on SDK 0.3.358 / CLI 2.1.358. Real
mismatches are easy to miss: for instance, `hasCompact()` in `claude-v2.mjs` rejects the entire command list if any
entry has a non-array `aliases` field (such as `null`), `supportsSummary()` claims a floor of 0.3.354 / 2.1.354 even
though the probe used 0.3.358 / 2.1.358, and `claude/compact.rs` strictly validates exact event fields (`local_command`,
`compact_boundary`, `user_message_uuid`, `result_index`, `getContextUsage({ detail: "summary" })`).

This is not a manual test pass. `scripts/claude-host-proof/run.py --driver` already exists as an isolated, automated,
zero-vendor-turn integration harness that pins SDK 0.3.354 / CLI 2.1.354 and tests Farhelm's production adapter against
a local streaming Messages server (`messages.ts`). Extending `isolated_claude_driver` with one compaction and
context-summary step verifies both the new adapter and its 0.3.354 floor without spending paid turns.

#### What the user would still run into

Live Anthropic account behavior, custom user hooks, rate limits, and future SDK versions beyond the pinned test version
remain unproven by an offline scripted server. That is necessary because Farhelm cannot guarantee another company's live
service or future releases without spending vendor turns.

#### Doubts

Extending `messages.ts` to answer a real `/compact` summarization request may turn up minor work if 0.3.354 lacks
`detail: "summary"`, in which case bumping `stage.py` or raising the adapter's floor is itself a valuable catch.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I update Codex, as I do routinely. The next time I choose `/compact`, it works but says "Context usage unavailable", and
the meter disappears until I send another message. That is the problem this feature was meant to solve, and nothing
tells me the update caused it.

#### Decision

Plan a small follow-up so Codex estimates keep working on 0.180.0 and later, as long as Codex's report still passes all
the existing checks. If a report looks different, keep leaving the meter blank.

#### Why

- Farhelm shows the estimate only when the version is exactly 0.180.0. A test confirms that an otherwise perfect report
  from 0.181.0 is discarded.
- Another plan's report already mentions 0.181.0 prereleases, so most Codex users could lose this soon.
- The plan asked for "capability/version evidence", not one exact release. Claude's equivalent check already uses a
  minimum version.
- The strict checks on event order and counts would stay. If a later release changed what the number means, the harm is
  a wrong reading marked `~` until the next ordinary report.
- The change is small: the version comparison, its rule, a test and the changelog note.

The trailing review has already queued other compaction findings. The one to triage first is Stop doing nothing during a
second Codex compaction pass, possibly until the 30-minute limit. It needs no duplicate plan here.

#### What the user would still run into

Codex versions before 0.180.0, and compactions with ambiguous reports, still show no reading until the next message.
Older versions could be audited, but updating is easier. Ambiguous reports lack a trustworthy number.

#### Doubts

I haven't checked 0.181.0's behavior. The maintainer may have wanted each release verified, though I found no such
decision.

Option: B Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I update Codex as usual. `/compact` still works, but the meter now disappears every time. I've done nothing wrong,
nothing explains it, and I can't fix it except by waiting for a Farhelm update.

#### Decision

Plan a small follow-up that shows the estimate on Codex 0.180.0 and every later version, as long as the report passes
all the existing checks. If a report looks different, leave the meter blank as today.

#### Why

- Per-version approval means the feature breaks with each Codex release until someone verifies it, ships a Farhelm
  release, and the user installs it. That is a recurring chore and a recurring gap for users.
- The exact version isn't what detects artificial increases. Codex 0.180.0 can produce those too. The checks on event
  order, single report, counts and ownership reject them, and all of those would stay.
- Ordinary Codex readings also rely on OpenAI's public code, with no version ceiling. Claude's estimate uses a minimum
  version.
- The approved root rule asks for a verified compaction, not a verified release. The exact version appears only in the
  more detailed module rule, which this change would update along with the code, test and changelog note.
- The possible harm is small: a wrong number marked `~` until the next ordinary report.

Planning should include reading the newest Codex source once. Adding compaction to the existing opt-in Codex check is
optional, and the meter shouldn't depend on it.

Nothing else needs a new plan. Stop failing during a second Codex compaction pass is already in the review queue as high
priority and should be triaged early.

#### What the user would still run into

- Versions before 0.180.0 show no reading after compaction. They could be audited, but updating is easier.
- Ambiguous reports leave the meter blank, because no trustworthy number exists.
- A future release could change the number's meaning without changing its shape. Nobody can rule that out in advance.

#### Doubts

I haven't checked how 0.181.0 behaves. If its report has changed shape, the meter stays blank and the new shape needs
separate work.

#### What changed

My decision is the same. B's strongest point is that artificial increases can resemble real estimates. That justifies
the strict checks, but not the version ceiling, which would also discard perfectly good reports. I took B's
compatibility check as an optional addition.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I update Codex, continue using the same Farhelm chat interface and choose `/compact` as usual. The conversation gets
summarized, but now the meter disappears after every compaction. I’d wonder why a feature that worked yesterday stopped
working, especially since I still need to decide how much material to send next.

#### Decision

Plan a small follow-up to include post-compaction estimates in Farhelm’s regular Codex compatibility checks. Extend
estimate support to newer releases as their reporting behavior is verified. Leave the remaining work as landed.

#### Why

The current implementation accepts estimates from exactly Codex 0.180.0. A test explicitly checks that an otherwise
identical report from 0.181.0 produces no reading.

That restriction is justified today. Codex can report artificial token increases that resemble genuine estimates. But
without a routine for revisiting the restriction, an ordinary upgrade predictably removes the main benefit of this work.
Farhelm’s existing Codex compatibility test covers steering and Restart, leaving this behavior unchecked.

Keep the conservative fallback. Review the reporting sequence against newer releases alongside existing compatibility
work, and update the accepted versions and fixtures when justified. There’s no reason to relax the evidence requirements
or send another model prompt.

I found no other issue warranting a follow-up beyond Q1 and Q2.

#### What the user would still run into

There may be a delay between a Codex release and verified support. Reducing it requires more frequent compatibility
checks. Ambiguous reports must still leave the meter blank because Farhelm lacks a trustworthy count.

#### Doubts

The right frequency depends on how often Codex changes this behavior. I wouldn’t establish a separate release-monitoring
process for it.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I update Codex and suddenly every successful `/compact` leaves me without a context reading. I’m back to sending another
message before I know how much room I have. I’d expect an ordinary update to preserve this feature when Codex still
supplies the same information.

#### Decision

Accept post-compaction estimates from Codex 0.180.0 and later when all existing reporting checks pass. Keep the separate
finding about failed cancellation during a second compaction pass in the existing review queue and prioritize it there.

#### Why

Exact version matching guarantees a loss of functionality with every new Codex release until Farhelm catches up. The
remaining checks already require a dedicated successful compaction, one matching report, consistent timing and counts,
and no competing work or lost evidence.

The estimate is explicitly approximate and affects display alone. The risk of a future release changing what an
otherwise identical report means is worth accepting for this purpose.

The second-pass cancellation finding is independent. The first completed item permanently disables interruption even
when the same confirmed turn starts another pass. That can leave submissions blocked for up to thirty minutes.

#### What the user would still run into

Older versions and ambiguous reports still yield no estimate. A future change in reporting semantics could briefly
produce a misleading estimate. Per-release verification could reduce that risk at the cost of recurring gaps in support.

#### Doubts

Codex’s compaction report is less self-explanatory than ordinary usage or Claude’s dedicated summary. A future change
could preserve its shape while changing its meaning.

#### What changed

A and C persuaded me that I gave too little weight to the predictable interruption caused by requiring verification
after every upgrade. The strict evidence checks and limited consequences of a mistaken estimate make a minimum version
the better tradeoff.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I use Codex (Farhelm) and rely on `/compact` to see how much context I freed. Today my Codex CLI is version 0.180.0 and
the meter updates right away. Next week I update Codex to 0.180.1 or 0.181.0—an ordinary routine update—and `/compact`
suddenly stops updating the context meter on every single session, telling me "Conversation compacted. Context usage
unavailable." even though Codex still sent the exact same estimate.

#### Decision

Fix this now: accept Codex post-compaction estimates on version 0.180.0 and later instead of restricting them to exact
version 0.180.0, while keeping all existing shape and attribution checks.

#### Why

Codex CLI updates frequently, so pinning exact equality (`agent == Some("farhelm/0.180.0")` and
`cliVersion == "0.180.0"` in `crates/farhelm-supervisor/src/direct_agent/codex/compact.rs`, enforced by
`codex/tests/compact.rs:241` and `CONTRACT.md:2540`) guarantees the headline feature of this plan breaks for Codex users
on the very next Codex release.

Neither the effort brief nor the plan asked for an upper version ceiling. Ordinary Codex turn context readings
(`codex/settings.rs`) rely on the same `R-K9N6P` display-only exception with no version cap, and Claude's adapter
(`claude-v2.mjs`) uses a `>=` minimum floor (`>= 0.3.354` / `>= 2.1.354`) rather than exact equality.
`codex/compact.rs::estimate()` already validates the exact report shape (single report inside one `contextCompaction`
item on the dedicated root turn, zero breakdown fields, `total.totalTokens != modelContextWindow`). Replacing exact
equality with a `>= 0.180.0` floor, plus updating the test, `CONTRACT.md`, and
`releasing/changelog.d/manual-compact.md`, is a small direct fix. Everything else in the report and commits looks clean.

#### What the user would still run into

If a future Codex release changes the meaning of that undocumented report while keeping the same field shape, Farhelm
could briefly display an inaccurate `~` estimate until the next turn overwrites it; older Codex versions (`< 0.180.0`)
and local multi-report compactions still leave the meter blank. This is necessary because Codex does not document this
estimate as a stable contract.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

I update Codex routinely, as I do whenever new releases arrive, and run `/compact` in Codex (Farhelm). Compaction
succeeds, but the context meter disappears and Farhelm says "Context usage unavailable" on every session—not because
Codex changed anything, just because my Codex version is no longer literally 0.180.0. I'd be baffled why a feature that
worked yesterday broke after an ordinary update and stays broken until Farhelm ships a new release.

#### Decision

Fix this now (or in a small immediate follow-up): accept Codex post-compaction estimates on version 0.180.0 and later
instead of restricting them to exact version 0.180.0, while keeping all existing checks on event order and token counts.

#### Why

Codex releases frequently—`0.181.0` prereleases already exist (`plans/reports/prompt-pickup-status.report.md:67`).
Member B's per-version allowlist backed by opt-in compatibility checks (`drift_codex_direct`) would still break
`/compact`'s meter for every Codex user on every routine Codex update (`0.180.1`, `0.181.0`, …) until someone runs an
opt-in vendor-turn check, merges a version bump, ships a new Farhelm release, and users upgrade their supervisors.

Neither the effort brief nor the plan asked for an upper ceiling. Ordinary Codex turn readings (`codex/settings.rs:573`)
use the same `R-K9N6P` display-only exception with no upper version cap, and Claude (`claude-v2.mjs:469`) uses a `>=`
minimum version floor (`>= 0.3.354` / `>= 2.1.354`). `codex/compact.rs::estimate()` already guards against synthetic
fills by requiring a single report inside one `contextCompaction` item on the dedicated root turn, zero breakdown
fields, and `total.totalTokens != modelContextWindow`. Worst case if a future Codex version ever changes that
undocumented shape's meaning is a temporary `~`-marked estimate until the next turn—far better than guaranteed breakage
on every update. Replacing `== "0.180.0"` (`codex/compact.rs:92,110`) with a `>= 0.180.0` floor plus test, spec, and
changelog updates is small and self-contained. (Other trailing-review compaction findings, including Stop during a
second pass, are already queued for triage.)

#### What the user would still run into

Codex versions older than 0.180.0 still show no post-compaction estimate (avoidable by auditing older releases, but
small since updating Codex is easy). Multi-report/ambiguous compactions still leave the meter blank, and an undocumented
future Codex change could briefly show an inaccurate `~` estimate until the next turn (necessary, because Codex does not
document this as a stable contract).

#### Doubts

None.

#### What changed

Held Option B with `>= 0.180.0`, and updated `Limits` from `necessary` to `small` to reflect that excluding versions
before 0.180.0 is avoidable and small. Member B's proposal to keep an exact-version allowlist updated via compatibility
checks didn't persuade me because it guarantees repeated user-visible breakage on every routine Codex release for a
display-only `~` estimate already protected by strict shape checks.

Option: B Confidence: confident Limits: small
