# What next for the effort to make chat queuing, stopping, and clearing predictable

- Outcome: confident
- Reserved: yes, only the maintainer starts, changes direction, pauses, resumes, or finishes an effort
- Asked by: landed-plan review of effort:direct-agent-slash-and-clear
- Commit: 1b297ea01c96fb5b24594d992a8e4e094121290e
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

On 2026-12-24, the maintainer set a multi-step plan to end recurring edge-case bugs in how Farhelm's chat view queues,
sends, stops, and clears messages. The first three steps are now built and merged into Farhelm's main line of work,
awaiting post-change review:

1. Make `/clear` refuse while the agent is busy instead of throwing away waiting messages, while letting Escape stop a
   busy agent reliably.
2. Have the host machine keep one authoritative record of every message you send so messages an agent missed or could
   not run stay recoverable with the Up arrow across exits, disconnects, and restarts, instead of having the desktop app
   guess from timing and text what happened to each message.
3. Rebuild the slash command menu so Farhelm remembers the exact command you picked instead of re-interpreting the text
   box, and stop the menu's rows from shifting around while the menu is open.

Because those three fixes are in place, a separate, already-planned step — adding experimental support for the Codex
coding agent in Farhelm's chat view, which builds on the same message tracking and slash menu and also needs a way to
prepare a fresh conversation before switching — is now ready to run next.

One later, not-yet-scheduled step remains under this chat-reliability work: preparing the new conversation of an
Antigravity `/clear` in the background and switching only once setup finishes. It was ordered after experimental Codex
chat support and held behind three checks:

- seeing what conversation-setup work Codex builds that can be shared,
- checking on a real Antigravity agent that one running agent keeps permission mode, model, and reasoning level strictly
  separate across two open conversations (so preparing a second conversation cannot loosen Guarded permissions on your
  current conversation, the one you would stay in if `/clear` fails or before the switch completes), and
- seeing whether `/clear` wait times (in addition to making a failed `/clear` harmless) are noticeable enough in real
  use to justify building background preparation.

Now that all three core fixes are in place, the two checks set up at the start of this work both passed: all of the old
guesswork behavior targeted for removal is gone, and the written rules needed to describe how the slash menu works
shrank to less than a quarter of their previous length (reflecting simpler behavior rather than cut features). The few
remaining bugs in this area are ordinary usability issues rather than unpredictable timing bugs. None of the three
checks before scheduling background `/clear` have been completed yet.

What should the maintainer choose for this work now: continue as planned without adding new items or scheduling
background `/clear` yet (letting experimental Codex chat support go next), continue while adding follow-up items now or
starting background `/clear` sooner, reconsider the direction, or pause or finish this work now?

## As the user

I send messages, stop the agent, and start fresh conversations many times a day. With all three fixes in place, `/clear`
no longer throws away waiting messages, messages the agent could not run stay recoverable with Up instead of vanishing,
and the slash menu runs the exact command I picked. Next, I care more about getting experimental Codex support in this
chat view than about another round of `/clear` redesign. One annoyance remains: on Antigravity, `/clear` waits for the
new conversation to finish setting up, and if setup fails halfway through, I have to use Restart to recover. Even so, I
do not want background `/clear` rushed ahead of proving that preparing a second conversation cannot loosen Guarded
permissions on my current conversation.

## Decision

**Confident (advisory; reserved for the maintainer):** Recommend continuing as planned, with no new items added now and
without scheduling background `/clear` yet — let the now-ready experimental Codex chat support go next, and keep
Antigravity background `/clear` unscheduled until Codex chat support is built and shows what conversation-setup work can
be shared, the live Antigravity multi-conversation isolation check runs, and real use shows whether `/clear` wait times
(along with recovery from mid-setup failures) justify building it.

Adding new redesign items or scheduling background `/clear` sooner was turned down because the three completed fixes
eliminated the old message and slash-menu guesswork, remaining bugs are ordinary small usability fixes rather than
timing bugs, Codex will build related conversation-preparation work first, and preparing a second conversation inside
one Antigravity agent is unsafe until a live check proves it cannot alter permission mode, model, or reasoning level on
your current Guarded conversation. Reconsidering, pausing, or finishing this work now was turned down because the
completed fixes confirmed the direction, nothing is currently running under this work that pausing would stop, and
closing it early would drop the planned evaluation of background `/clear` before its evidence exists.

- _Limits:_ Until background `/clear` is evaluated and built, `/clear` on Antigravity still switches immediately and
  makes you wait while the new conversation finishes setting up, and if setup fails halfway through establishing Guarded
  permissions, model, or reasoning level, the session requires Restart to recover (avoidable once background
  conversation preparation is proven safe across concurrent conversations and built, otherwise necessary without
  starting a separate agent; small because mid-setup `/clear` failures are rare, Restart recovers cleanly, and ordinary
  `/clear` wait times have not yet been shown to be bothersome).

## Why

All three core steps of `efforts/direct-agent-slash-and-clear.md` (`stop-first-then-clear`, `keep-typed-messages`, and
`slash-menu-keeps-the-pick`) have now landed on `main` at `1b297ea01c96fb5b24594d992a8e4e094121290e`, and both
reassessment checks in the effort brief passed:

- `git grep` across `crates/gui/farhelm-gui/src/direct_agent/` and `drafts.rs` finds zero remaining references to any of
  the deleted message-fate guessing symbols (`InFlight`, `Retracting`, `uncertain_before_clear`, `turn_pending`,
  `cancel_on_start`, `EscTarget::Sending`, `settle_stale`, `settle_cut_off`, `drop_unsendable`, `Unsent::Dropped`,
  `DirectAgentView::cleared`) or deleted slash-menu guessing symbols (`Completed` as a draft record, `LostPick`,
  `MovedDefault`, `unseen_pick`, `put_back_draft`, `advertised_name`, `possible_name`, `hold_unseen_default`,
  `presented_rows`, `keeps_menu_closed`, `pasted_over`).
- `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) shrank from 3,902 detail words (4,086 combined) to
  867 detail words (998 combined) — 22.2% detail / 24.4% combined, inside the `<= 25%` acceptance criterion.

Remaining direct-agent slash and `/clear` items (including Q1–Q2 of `slash-menu-keeps-the-pick` and the open items in
`review_feedback_queue/`) are ordinary UX fixes rather than state-guessing races. All three prerequisites for
`direct-agent-codex` (`direct-agent-viewport-rendering`, `keep-typed-messages`, and `slash-menu-keeps-the-pick`) are now
on `main`, matching the maintainer's 2026-12-26 agreement on `2026-12-25-effort-direct-agent-experience-review.md` to
run `direct-agent-codex` next.

All three gates in `efforts/direct-agent-slash-and-clear.md` before planning the remaining unplanned `Near term` TODO
("Prepare the new conversation of an Antigravity (Farhelm) `/clear` in the background.") still hold:
`direct-agent-codex` builds candidate-conversation preparation first so its shape can be reused, a live `agy acp` check
must prove that one process isolates permission mode, model, and effort across two concurrent conversations before
risking Guarded mode on an active conversation, and real usage has not yet measured `/clear` latency or mid-setup
failure frequency. Keeping the effort open retains that planned reassessment without stalling Codex.

## Where the members differed

All three members agreed from round 1 with confidence and `small` limits on Option A (continue as planned, let
`direct-agent-codex` proceed next, and keep Antigravity background `/clear` unplanned until Codex lands, the live
Antigravity isolation check runs, and real use shows whether `/clear` wait times and mid-setup recovery justify it), so
Q8 did not go to round 2. B noted that recovery from failed mid-setup switches should be weighed separately from wait
times before ever dropping the item, A noted the isolation check is cheap and could run earlier if users report halfway
`/clear` failures, and C noted the maintainer owns effort lifecycle choices and could still close the effort early if
they already judge background `/clear` unlikely to pay off.

## Members' answers

### A, first answer

#### As the user

I send messages, stop the agent and start over many times a day. After these three changes, `/clear` no longer throws
away waiting messages, returned messages are accounted for, and the menu runs what I picked. I'd now care more about
using Codex in this view than about another redesign of `/clear`. One worry remains: a `/clear` that fails halfway can
leave a session that only Restart fixes.

#### Decision

Continue as planned. Let the queued Codex work go next, and keep the background `/clear` for Antigravity unplanned until
its three checks have answers. The effort stays open.

#### Why

The effort's own reassessment came out well. The old guesswork is gone from the code, and the menu's main rule is under
a quarter of its former length. What remains, such as Q1 and Q2, is ordinary small bugs, so the direction needs no
rethink.

Background `/clear` shouldn't start early. If one Antigravity process shares permissions between two conversations,
preparing the new one could loosen what the live one may do. That is a safety question, and nobody has checked it. Codex
also needs a new conversation prepared in the same way, so building it there first shows what can be reused.

Finishing the effort now would lose the link to a known remaining problem. Pausing gains nothing, since no work is
running under it.

#### What the user would still run into

Until then, an Antigravity `/clear` that fails halfway can require Restart. Nothing fundamental requires that, as far as
we know. Removing it takes the background preparation, once the permission check passes. A typical user should rarely
meet it, and Restart recovers.

#### Doubts

I found no figure for how often `/clear` fails halfway. If users report it, the permission check is cheap and could run
before Codex lands.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I want to start fresh without losing waiting messages or changing what a Guarded agent is allowed to do. If starting the
new conversation fails, I’d like to carry on with the old one. A short wait is considerably less troublesome than a
failed switch that forces me to restart.

#### Decision

Continue in the settled order. Let experimental Codex proceed next, and keep background preparation for Antigravity’s
`/clear` unplanned until the sharing, isolation and waiting-time questions are answered.

#### Why

The rebuilding work addressed the recurring sources of ambiguity. The host records message outcomes by ID, the desktop
retains the meaning of a draft, and a stop names its target. The menu rule is substantially shorter. The remaining menu
issues don't justify another redesign.

Codex already has a plan to prepare a conversation and switch only once its settings are ready. That work should reveal
what Antigravity can share.

The critical unknown is whether preparing another conversation in the same Antigravity process can affect the live
conversation’s permissions. Faster clearing cannot justify taking that chance. The earlier cancellation timings don't
answer that question or measure `/clear`.

Even if the wait proves imperceptible, weigh recovery from failed setup separately before deciding to drop the item.

#### What the user would still run into

For now, Antigravity can switch conversations before setup finishes. A subsequent failure to establish Guarded
permissions can require Restart. Avoiding that requires a safe way to finish setup before switching. The case requires
both a clear and a failure during that setup, but its consequence warrants keeping the work open.

#### Doubts

None about the order. Whether background preparation is ultimately worthwhile remains open.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

The three core fixes to direct-agent message handling are now in place: Escape stops busy agents cleanly so `/clear` no
longer destroys queued messages, sent and queued messages are tracked reliably instead of guessed, and the slash menu
remembers my pick and stays still while open. Next, I want experimental Codex support in Farhelm's own chat view.
Starting a fresh conversation with `/clear` on Antigravity already works well enough day to day unless real use shows
the wait is annoying or mid-setup failures hurt.

#### Decision

Recommend that the maintainer continue the effort as planned with no new effort items and without planning background
`/clear` yet: let the unblocked experimental Codex work run next, and keep background `/clear` unplanned until Codex
lands, the live Antigravity multi-conversation isolation check runs, and real use shows whether `/clear` wait times
justify it.

#### Why

Both reassessment checks in `efforts/direct-agent-slash-and-clear.md` passed: independently grepping
`crates/gui/farhelm-gui/src/direct_agent/` and `drafts.rs` confirms zero remaining references to the deleted
state-guessing symbols, and `R-51AQN` shrank below a quarter of its prior length. Remaining items (such as Q1–Q2) are
ordinary UX fixes rather than state-guessing whack-a-mole. All three prerequisites for `direct-agent-codex` are now on
`main`, matching the maintainer's 2026-12-26 agreement on `2026-12-25-effort-direct-agent-experience-review.md`.
Planning background `/clear` sooner would skip the safety check verifying that one Antigravity process keeps Guarded
mode, model, and effort strictly isolated across concurrent conversations and miss reusing whatever
candidate-conversation machinery Codex builds. Finishing or pausing the effort now would discard that planned
reassessment before its evidence exists.

#### What the user would still run into

If an Antigravity `/clear` fails halfway through setting up the new conversation, the old conversation is already gone
and the user must Restart to recover, and `/clear` still waits for setup before switching. This is avoidable if
Antigravity safely isolates concurrent conversations (otherwise necessary without spawning a new process), and small
because mid-setup `/clear` failures are rare and Restart recovers cleanly.

#### Doubts

The maintainer owns effort lifecycle decisions and could choose to close the effort early if they already expect
`/clear` wait times not to justify background preparation.

Option: A Confidence: confident Limits: small
