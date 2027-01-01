# Leftovers from showing whether the agent picked up a message

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of prompt-pickup-status
- Commit: fdc26c082375b773bfe37e77e270036b4990f5bb
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After landing quiet waiting lines under messages sent to busy or slow-starting agents, unread-message warnings when
stopping Codex, and hook block reasons for Claude:

1. **Full-queue wording for Codex mid-turn messages.** In Codex (Farhelm), the 16-message and 128 KiB waiting caps now
   count mid-turn messages that Codex has already accepted but not yet added to the conversation. Those messages do not
   appear as queued and cannot be taken back with Escape, yet hitting either limit still says prompts are "queued".
   Should those messages stay as landed, or be reworded to say "waiting"?
2. **Codex goal starting a new turn while lost output hides message acceptance.** If a user gave Codex a goal, sent a
   mid-turn message, the host's supervisor temporarily lost a burst of output (for example, while disconnected or
   restarting) covering Codex's immediate reply saying it took the message, and Codex starts a new goal turn before
   Farhelm finishes reading back history, that new turn has no prompt-area Stop control until history settles,
   permission requests from it are automatically declined, and another turn starting before then fails the session.
   Should this be left as landed or planned for a follow-up?
3. **Anything else.** Now that this change has landed, does anything else in it need attention?

## As the user

1. You are sending follow-ups or pasting logs to Codex during a long command. Each message appears dim at the bottom
   saying `Waiting for the current step`, with no queue count. When a third large paste (or seventeenth message) hits
   the waiting limit, Farhelm keeps your draft in the editor and says too many prompts are "queued". Because "queued" in
   Farhelm means a message you can take back with Escape, you could press Escape expecting to free room and accidentally
   stop Codex's running turn instead.
2. You gave Codex a goal and sent a message mid-turn, and the host's supervisor temporarily lost a burst of output (for
   example, while restarting) that hid Codex's immediate reply accepting your message, while Codex started the next goal
   turn on its own. Once Farhelm reconnects, for up to 15 seconds while it reads back history to find out whether Codex
   took your message, the new turn has no prompt-area Stop control, its permission requests are safely declined rather
   than approved, and **Stop** on the session row still ends the session immediately.
3. Sending a message to a busy or slow-starting agent now quietly shows what it waits for after a brief pause, stopping
   Codex before pickup warns you and lets you press the Up arrow key in the prompt box to get the text back, and a
   Claude hook refusal explains why right under the prompt.

## Decision

1. **Confident — Change (small direct fix).** Replace "queued" with "waiting" in both the message-count limit error and
   its neighboring size-limit error (keeping the size-limit error's advice to try again once the current turn finishes),
   so neither contradicts Codex's non-retractable mid-turn messages.
   - _Limits:_ The status bar above the prompt still does not show how much of the 16-message or 128 KiB waiting
     capacity Codex's accepted mid-turn messages are using. This is avoidable (Farhelm could add a capacity indicator),
     and small because few users hit the cap and the editor keeps their draft.
2. **Confident — Leave as landed, no follow-up.** Keep the existing recovery behavior for this rare four-way overlap.
   - _Limits:_ During the brief history-readback window (at most 15 seconds) of that overlap, the new goal turn lacks a
     prompt-area Stop control, its permission requests are declined automatically, and a third turn starting before
     settlement fails the session. This is avoidable (Farhelm could track overlapping turns independently or abandon the
     unsettled submission early), and small because hitting all four conditions together is very unlikely and Farhelm
     fails safely (declining permissions, keeping sidebar Stop available).
3. **Confident — Leave as landed, no follow-up.** Nothing else in this change needs work beyond bundling the neighboring
   size-limit wording with item 1.
   - _Limits:_ Antigravity cannot confirm pickup or show elapsed wait time (necessary, since Antigravity does not report
     reads); already-running Claude sessions need a Restart to show hook block reasons (necessary to avoid disrupting
     live sessions); hook reasons stop at 300 characters (avoidable, small, already agreed in the approved design); and
     in the separate case where Farhelm _did_ see Codex accept your message before output was lost and a goal starts a
     new turn early, Farhelm immediately gives the new turn Stop and permission controls while marking your earlier
     message uncertain and letting recovered text from the first turn appear below that first turn's closing line in the
     chat (avoidable, small, and giving the live goal turn immediate controls is the better tradeoff—unlike item 2,
     where Farhelm does not yet know whether Codex accepted the message at all).

## Why

1. In Codex (Farhelm), "queued" carries a real behavioral meaning: Escape pops a queued prompt back into the editor,
   whereas Escape during an active turn with only Codex-accepted messages stops the turn. Calling accepted messages
   "queued" right when the user wants to make room invites an accidental turn stop, and hitting the 128 KiB limit with a
   few large pastes is much easier than sending 17 messages. Both strings (`QUEUE_FULL_TEXT` and `QUEUE_TOO_LARGE_TEXT`)
   sit side by side in `crates/gui/farhelm-gui/src/direct_agent/view.rs:1051-1058`, need no state, logic, or screenshot
   changes, and align with the supervisor's own `"waiting for the agent"` refusal text.
2. Farhelm buffers 32 MiB of output per session while its supervisor is away, and history readback is bounded to 15
   seconds. Reaching this requires a goal, a mid-turn send, output loss covering the tiny acceptance reply, and a new
   goal turn starting inside that recovery window. Separating controls and settlement across overlapping turns in
   `codex/input.rs` and `codex/recovery.rs` would add substantial state-machine complexity for a four-way corner case
   that already fails closed.
3. All three commits (`4cf12ae`, `f0acfd7`, `6ded7d9`) match the mock and landed cleanly, including carrying `#7564`'s
   home-folder fix into `claude-v3.mjs` and fixing Codex lost-output recovery. Antigravity's
   `Sent, can't confirm pickup` line and the 3-second / 10-second delays should be evaluated through ordinary use before
   changing.

## Where the members differed

- **Q1:** In Round 1, Seat A favored leaving the wording alone to avoid PR ceremony for a 17-message cap, while Seats B
  and C favored changing "queued" to "waiting" in both the count-limit and size-limit messages. In Round 2, Seat A moved
  to Option B after weighing the easier-to-hit 128 KiB size limit with pasted text and the risk of Escape stopping the
  turn, reaching unanimous confident agreement.
- **Q2 and Q3:** All three members agreed from the start with confidence and small limits; no debate was needed.

## Members' answers

### Q1: A, first answer

#### As the user

Codex is stuck on one long step, such as a slow test run. I keep typing thoughts at it, and the seventeenth message is
refused. I can see my earlier messages at the bottom, each dim, most saying `Waiting for the current step`. The error
says too many prompts are queued, to wait for some to finish and try again.

I'd understand it. My text is still in the editor, and the advice works. I might notice that nothing else on screen says
"queued", but I wouldn't be misled. Sending 16 separate messages during one step is also very unusual.

#### Decision

Leave the message as it is. If someone changes these messages for another reason, "waiting" is the better word.

#### Why

The user learns the message wasn't sent, keeps the text and knows what to do. "Queued" is also ordinary English for
messages piling up behind a busy agent.

The edit is one string, so cost isn't the obstacle. It would still need its own PR, changelog decision and wording
review. To be consistent it should also cover the sibling message `Queued prompts exceed the size limit`. That is a lot
of ceremony for a word almost nobody will see, and the plan deliberately kept today's words.

#### What the user would still run into

The error says "queued" while the prompt strip may show no queued messages, and Escape can't take the accepted ones
back. Nothing fundamental requires the wording. Changing two short messages would remove it. A typical user would rarely
see it and wouldn't be bothered.

#### Doubts

The fix is so cheap that making it directly would also be reasonable.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm pasting logs and corrections at Codex while a long command runs. I don't need sixteen messages to be stopped. After
a couple of very large pastes, a third can be refused for size. The error talks about "queued" prompts, but my messages
say `Waiting for the current step` and nothing shows a queue.

I'd still have my draft and roughly know what to do. But in Farhelm "queued" now means "you can take it back", and these
can't be. Pressing Escape to get one back would stop the turn.

#### Decision

Change "queued" to "waiting" in both messages, as one small direct fix:

- `Too many prompts are waiting. Try again when the agent takes some.`
- `Waiting prompts would exceed the size limit. Try again once the current turn finishes.`

#### Why

The words should match what's on screen. The host's own refusals already say "waiting". The fix is two neighboring
strings, with no new state or behavior. The tests use the shared names, and I found no other copy of either sentence in
the specs or docs.

Keep the size message's advice about the turn finishing. One prompt full of characters that need escaping can hit that
limit alone, so "try again after some finish" could be wrong. An idle agent takes such a prompt at once.

#### What the user would still run into

Nothing shows how much room is left until a message is refused. Another indicator would remove that, but few people
would reach the limit, and the draft is kept.

#### Doubts

The benefit is small. This is worth doing only as a direct fix, not as a plan.

#### What changed

I had weighed only the seventeenth message. The size limit is easier to reach, and this plan made it apply to messages
sent straight into a Codex turn, which never counted before. One correction to C: a single message is capped at roughly
60 KiB, so it normally takes a third large paste, not two. B's point about Escape also holds, since the word suggests an
action that would stop the turn.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm feeding Codex corrections while a long command runs. Eventually Farhelm tells me too many prompts are queued, even
though there's no queue count and none of my messages says `queued`. I might press Escape expecting to retrieve one and
accidentally stop the turn.

I'd want the error to explain what filled up and when I can send again.

#### Decision

Change the error to “Too many messages are waiting. Try again when the agent picks some up.” Make the equivalent wording
change to the size-limit error in the same small fix.

#### Why

Farhelm now makes a useful distinction between messages I can take back and messages already in Codex's hands. The error
contradicts that distinction precisely when I might need to act on it.

The size-limit error has the same problem. Several large pasted messages can reach the shared 128 KiB limit well before
the seventeenth message. Both desktop errors can use the same terminology the supervisor already uses.

Neither change needs new state, a different limit, or a change to what Escape does. The plan's instruction to preserve
the wording was a planning choice. The maintainer's approved mock didn't settle these errors.

#### What the user would still run into

The queue count still doesn't show how much capacity remains. Showing that would require another indicator or changing
the meaning of the existing count. I wouldn't add either for someone who occasionally reaches the limit and keeps their
draft.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I send Codex several corrections while a command runs. They appear dim, each saying `Waiting for the current step`. When
I send another, Farhelm says too many prompts are queued. There's no queue count, and none of my messages says `queued`.

I'd understand that I need to wait. But if I wanted to make room by taking a message back, I might press Escape and stop
the turn instead.

#### Decision

Make a small direct fix to both refusal messages. Use “Too many messages are waiting. Try again when the agent picks
some up.” and “Waiting messages exceed the size limit. Try again when the current turn finishes.”

#### Why

Farhelm gives `queued` a specific meaning that matters to keyboard users. The distinction determines what Escape does.
The error should preserve it.

Sixteen messages during one step is unusual, but several large pasted messages can reach the size limit much sooner.
Both errors can use the supervisor's existing terminology without changing how messages are handled.

#### What the user would still run into

The queue count still doesn't show remaining capacity. A separate capacity indicator would address that, but occasional
refusals that preserve the draft don't justify another indicator.

#### Doubts

None.

#### What changed

A makes a fair point about the cost of a separate PR and wording review. I'd still make the fix because both errors can
mislead users about an available action. C's size-limit argument strengthens that case, although the individual message
limit means it takes more than two ordinary text prompts to exceed 128 KiB.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm in a Codex (Farhelm) chat during a long command and send several follow-up messages. Codex accepts them for its next
step, so they sit dim at the bottom saying `Waiting for the current step`, with no `queued` label and nothing in the
queue count. If I hit the 16-message cap — or paste two large chunks that hit the 128 KiB limit — Farhelm keeps my draft
in the editor and says `Too many prompts are queued. Wait for some to finish and try again.` (or
`Queued prompts exceed the size limit…`). I'd understand that I need to wait, though calling them "queued" when the
screen deliberately avoids saying queued is mildly confusing.

#### Decision

Make a small direct fix changing "queued" to "waiting" in the full-queue refusal message and its adjacent size-limit
refusal message so both accurately cover queued prompts and Codex mid-turn accepted prompts.

#### Why

Every waiting prompt across Codex, Claude, and Antigravity already uses "Waiting" language under the message, and the
host's own refusal text already says "waiting for the agent." Using "waiting" in the desktop pre-check matches what the
user sees on screen across all three agents without contradicting Codex's non-queued mid-turn messages.

Although hitting 16 messages in one Codex step is rare, hitting the 128 KiB limit with two large pasted messages is much
more plausible, and the fix is truly trivial: editing two string constants (`QUEUE_FULL_TEXT` and `QUEUE_TOO_LARGE_TEXT`
at `crates/gui/farhelm-gui/src/direct_agent/view.rs:1051-1058`, e.g., "Too many prompts are waiting. Try again after
some finish." and "Waiting prompts exceed the size limit. Try again after some finish."). It adds no state, changes no
logic or screenshots, and every test references the constants.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

I'm sending Codex (Farhelm) follow-ups during a long command. Codex accepts them for its next step, so they sit dim at
the bottom saying `Waiting for the current step`, with no `queued` badge and no queue count. If I hit the 16-message cap
— or paste two large chunks that hit the 128 KiB size cap — Farhelm keeps my draft in the editor and says
`Too many prompts are queued` (or `Queued prompts exceed the size limit`). Seeing "queued" when nothing on screen is
queued could make me press Escape expecting to pop a message off the queue to make room, accidentally stopping Codex's
running turn instead.

#### Decision

Make a small direct fix replacing "queued" with "waiting" in both the full-queue refusal message and its adjacent
size-limit refusal message so both match queued messages and Codex mid-turn accepted messages.

#### Why

Member A's strongest objection is that even a trivial wording tweak carries PR and review ceremony for a message few
users see. Two points outweigh that:

1. **Escape makes "queued" actively misleading.** In Codex (Farhelm), "queued" now marks messages Escape can take back,
   whereas accepted mid-turn messages cannot be retracted and Escape stops the turn. Calling accepted messages "queued"
   right when the user wants to free room invites an accidental turn stop.
2. **The sibling size limit is much easier to hit.** Two large pasted logs or diffs mid-turn reach 128 KiB long before a
   seventeenth prompt.

Both strings sit together in `crates/gui/farhelm-gui/src/direct_agent/view.rs:1051-1058` (`QUEUE_FULL_TEXT` and
`QUEUE_TOO_LARGE_TEXT`), require zero state, logic, or screenshot changes, and align with the host's own
`"waiting for the agent"` wording (`prompts.rs:807-814`).

#### What the user would still run into

The prompt strip still doesn't show how much of the 16-message or 128 KiB waiting capacity is used by Codex-accepted
messages. Nothing fundamental requires omitting that, but adding another counter for an occasional cap isn't worth the
clutter; a typical user keeps their draft and wouldn't be bothered.

#### Doubts

None.

#### What changed

Held Option B and changed `Limits` from `none` to `small` after Member B pointed out both the real Escape-stops-the-turn
risk (which answers Member A's ceremony argument) and the minor remaining limit that no capacity count is shown for
accepted messages.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I gave Codex a long-running goal and sent a message while it worked. The host's Farhelm service then went away while
Codex produced a huge amount of output, and Codex started its next turn just as Farhelm was catching up. For a short
while I have no Stop beside the prompt, and something Codex asked permission for is refused without asking me. At worst
the session fails and I restart it.

I would be confused if it happened. I struggle to imagine it happening to me even once.

#### Decision

Leave it as it is, with no follow-up.

#### Why

The brief understates how rare this is:

- **Lost output:** Farhelm buffers 32 MiB of agent output per session while its service is away. The code notes that a
  turn's text and tool output is typically well under a megabyte.
- **Short window:** reading the history back has a 15-second limit, so the overlap should be brief.
- **Everything at once:** it also needs an active goal, an unread message and the loss of that message's acceptance
  reply.

The failure leans the safe way. Permissions are refused, never granted. A failed session is visible, and Restart can
normally resume the conversation.

A fix means showing and controlling two turns while it's unknown which one owns a message. That is the kind of subtle
state we should avoid for a case like this. The maintainer dropped a more plausible Codex edge case on 2026-12-28 as
"just not worth fixing".

#### What the user would still run into

Briefly no Stop beside the prompt, a permission refused without asking, or a failed session with an interrupted turn.
Nothing fundamental requires this. Removing it takes a new design for overlapping turns. A typical user won't meet it.

#### Doubts

I read the code but didn't reproduce the case. Real reports of it would change my mind.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I gave Codex a goal, then sent a correction while it worked. After a host interruption, I see Codex carrying on without
knowing whether it got my correction. I want to stop it before it goes further. Instead, I can't stop that turn from the
editor, and Farhelm may refuse something I would have approved.

That would be frustrating, especially if I had to restart the session.

#### Decision

Leave this case as landed. Keep the existing recovery warning, conservative permission handling and ability to stop the
whole session.

#### Why

An ordinary disconnect doesn't cause this. Farhelm has to lose output covering the acceptance reply, still lack evidence
that Codex read the message, and see a goal start another turn before recovery catches up.

The recovery check has a 15-second deadline. Farhelm warns about lost output and reports refused requests. It grants
nothing on the user's behalf. The session-level Stop remains an escape route.

The distinction from the case fixed at landing matters. An outstanding submission can still be refused or confirmed.
Finishing it as uncertain immediately would give up recoverable information. Keeping it pending independently while
exposing the new turn would require separating their controls, message outcomes and recovery across another supervisor
restart. I wouldn't introduce that complexity for this combination.

#### What the user would still run into

The new turn can work without a usable turn-level Stop, lose an approval opportunity, or cause a visible session failure
if another turn starts before recovery settles. These are avoidable with the separate tracking described above. The
overlap required makes them unlikely in ordinary use.

#### Doubts

Repeated reports from users running autonomous goals would change my assessment.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I gave Codex a goal so it starts new turns on its own. Mid-turn I send a message, and right then the host's supervisor
goes down long enough to lose Codex's immediate reply saying it took the message. Before Farhelm finishes reading back
history to settle that message, the first turn finishes and Codex's goal starts the next turn. During that brief
catch-up window, the new turn has no Stop button beside the prompt, Farhelm automatically declines any permission
request it makes without asking me, and if yet another turn starts before history returns, the session fails. If I
actually hit this, seeing a failed session or auto-declined permission would be annoying, though Stop on the session row
still works and nothing approves unasked.

#### Decision

Leave this as landed with no follow-up; keep the existing behavior for this rare overlap of a Codex goal, a mid-turn
message, lost output hiding acceptance, and a new turn starting during recovery.

#### Why

Reaching this requires four unlikely events at once: an active goal, a mid-turn send, supervisor output loss hiding that
prompt's tiny immediate RPC reply, and a new goal turn starting (and asking permission or starting a third turn) inside
the short history-readback window (capped at 15 seconds). This behavior already existed on main, and landing already
fixed the less-rare case where acceptance was seen before output loss.

When it happens, Farhelm fails closed (declining permissions rather than approving) and still lets session Stop end the
run. Fixing it cleanly requires real state-machine and checkpoint complexity in `codex/input.rs` and `codex/recovery.rs`
to show and control a successor turn while an earlier write-ahead RPC (`input.submission`) remains unsettled, or
abandoning that RPC before history can prove delivery. That complexity isn't justified for a four-way corner case.

#### What the user would still run into

In that four-way overlap, for at most 15 seconds while history is read back, the new goal turn lacks a prompt-area Stop
button, its permission requests are declined automatically, and a second autonomous turn starting before history settles
fails the session. Nothing fundamental requires this — Farhelm could abandon the unsettled message early or track
cross-turn settlement — so it is avoidable, and small because a typical user is very unlikely to hit all four conditions
together.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I send a message to a busy agent and, a few seconds later, see what it is waiting for. If I stop Codex before it reads
the message, I'm told and can get the text back with Up. If my own Claude hook blocks a prompt, I see why. That is what
I wanted.

The remaining gaps wouldn't stop me. A Claude session I started before updating still won't explain a blocked prompt
until I restart it. Antigravity can't confirm it read my message, and Farhelm says so.

#### Decision

Nothing else needs to happen. Leave it as landed and let real use show whether the 3 and 10 second delays feel right.

#### Why

I read the plan, the report and its landing section, and the parts of the code that choose the waiting words, clean up
the hook's reason and handle Codex turn endings. I found no further problem a user would see. The landing caught the
serious ones: wrongly warning about messages Codex had read, and new Claude sessions refusing to start in the home
folder.

The other loose ends don't justify work:

- The test against real Codex was repaired but only compiled. It can run the next time someone authorizes those tests.
- One unrelated test failed once on a busy machine and then passed repeatedly.
- The docs website is handled by its own refresh.

#### What the user would still run into

- No pickup confirmation from Antigravity. This is necessary, because it doesn't report reads.
- No hook explanation in Claude sessions started before the update. Restart fixes it.
- Hook reasons cut at 300 characters. The maintainer accepted this. Removing it would need a way to expand the text.

The last two are avoidable, but unlikely to bother a typical user.

#### Doubts

No real agent ran with this change. The evidence is Codex's source, recorded Claude results and simulated agents. My
review was a reading, not a test.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I send a correction, switch sessions, and come back wondering whether the agent saw it. If I stop Codex first, I want my
correction back. If Claude takes a minute to start, I want to know it's still waiting. If my hook rejected the request,
I want to know why before trying again.

The new behavior answers those questions without leaving obsolete waiting messages throughout the chat.

#### Decision

Leave the rest as landed. Keep the Antigravity line and the agreed delays, and carry Claude's blocked-prompt explanation
into future saved history.

#### Why

The landed changes distinguish acceptance from pickup, preserve the waiting message across reconnects, and retain
uncertain text for Up without resending it. Permission waits take precedence when the user can actually unblock
progress. The temporary labels stay out of copied conversation text.

Antigravity's line is useful even without a clock. It tells me why I shouldn't treat the appearance of my message as
confirmation. Claude's permanent hook warning records an outcome worth reading later.

The reported comparison and automated coverage support the intended behavior. They don't establish how the delays feel
in everyday use, but I found no reason to change them now.

#### What the user would still run into

Antigravity cannot report an exact pickup time. Existing Claude sessions need Restart to gain hook explanations.
Replacing their running helper would disrupt continuity. Long hook reasons lose their ending, which would take an
expansion control to recover. The maintainer accepted that tradeoff. An early goal continuation after lost output can
still leave an uncertain warning and recovered text out of order. Fixing that would require reconciling earlier turns
after newer ones start.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

Across Codex, Claude, and Antigravity, messages waiting behind busy work now quietly explain what they wait for after 3
seconds (or 10 seconds for an idle Claude prompt), Claude's noisy 1-minute warning is gone in favor of
`Waiting for Claude`, a Claude hook blocking a prompt explains why under the prompt, and stopping Codex with an unread
message warns me and preserves the text under Up. Aside from the "queued" wording addressed in Q1 (including its sibling
size-limit message), everything behaves as expected.

#### Decision

Leave everything else in `prompt-pickup-status` as landed, with no further fixes or follow-ups beyond bundling the
adjacent size-limit refusal wording with Q1.

#### Why

Checking all three commits (`4cf12ae`, `f0acfd7`, `6ded7d9`), the landing changes, and the report shows a solid landing.
The `#7564` home-folder fix was carried cleanly into `claude-v3.mjs` (diffing against `claude-v2.mjs` shows only the
protocol bump to `3` and `blockFields`), the Codex lost-output fix is covered by targeted regression tests, all 19 mock
frames matched at wide and narrow widths with 20 new goldens passing, and the one unrelated supervisor test failure
passed 24 reruns.

The only small oversight found in the code is `QUEUE_TOO_LARGE_TEXT` (`view.rs:1058`), which shares Q1's "queued"
mismatch when Codex accepted mid-turn messages push the total over 128 KiB and belongs in Q1's two-line wording fix.
Docs refreshes and the 300-character hook truncation are already settled, and running live vendor tests isn't warranted.

#### What the user would still run into

- Antigravity can't confirm pickup or show elapsed wait time, and Claude doesn't report hooks dropping mid-turn messages
  (necessary — upstream agents don't report either, and Farhelm doesn't send Claude messages mid-turn).
- Already-running Claude sessions keep the older helper until restarted and won't show hook block reasons (necessary to
  avoid disrupting live sessions); hook reasons stop at 300 characters (avoidable, accepted with the mock, small).
- If a Codex goal starts a new turn during lost-output recovery after an accepted message, Farhelm marks that message
  uncertain even if Codex read it and recovered output from the first turn can appear below its end (avoidable, small —
  rare three-way overlap, and giving the live goal turn Stop and permission prompts right away is the better tradeoff).

#### Doubts

None.

Option: A Confidence: confident Limits: small
