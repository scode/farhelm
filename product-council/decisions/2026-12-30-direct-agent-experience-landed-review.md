# Should conversation history come before precise copying?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-agent-experience
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

With Claude Code awaiting landing and Antigravity recovery already queued, should the effort add a history plan now or
wait until precise selection lands?

## As the user

I come back to a long investigation. Copying a command takes the whole paragraph and command output may already have
pushed my opening request out of view.

## Decision

Agent conversations (tentative). Follow-up — Wait for existing work. Add no plan now. Finish Claude Code, then precise
selection across Claude, Codex and Antigravity. Continue Antigravity restart recovery independently. After selection,
plan only shortening older tool results before dropping messages on reconnect and on the host. Long open chats can still
lose their beginning, and reboot can erase visible history. Saving and paging history would need later work.

## Why

Selection fixes frequent friction. The first history change must account for the finished Claude work and may miss the
reported loss. Reproduce it before claiming a fix. No repeatable speedup justified another formatting experiment.

## Where the members differed

All kept the sequence. C came to agree with A and B that missing early messages can force people to repeat real work.
That meaningful avoidable loss makes the recommendation tentative despite agreement.

## Members' answers

### A, first answer

#### As the user

I give Claude, Codex or Antigravity a big job and come back later. I want to read what happened, copy a few words from a
reply, and scroll up to see what I asked for.

Today, dragging over a few words copies the whole paragraph, which I'd hit almost daily. After a host reboot,
Antigravity continues the conversation, but I can't see the earlier messages. After a very busy turn, command output can
push my own request out of view. All three would bother me. The first two are already planned.

#### Decision

Finish the work already lined up: Claude in Farhelm's own view, precise text selection, and getting Antigravity's
messages back after a reboot. Add nothing now. Once text selection lands, plan one small step that keeps my messages and
the agent's replies ahead of old command output.

#### Why

- The maintainer already set this order: Claude, then selection, then history. History was to be checked against the
  finished shared code and planned one milestone at a time.
- I confirmed the loss in the code. On reconnect, Farhelm keeps the newest 1 MiB and drops older entries, whether they
  are prompts or command output.
- That first history step is well specified, at about two PRs of medium risk. Planning it now saves only a planning
  sitting, because it would still wait for selection. Claude and the Antigravity repair both touch conversation
  recovery, so the plan would need rechecking.
- The Claude report suggests one shared history plan next. I'd keep the smaller milestones, because saving and deleting
  conversations carry much more risk.
- The four landed plans need no follow-up now. The formatting experiment found no repeatable saving, and the routing
  study is no longer a prerequisite.

#### What the user would still run into

- **Early messages can disappear after a very busy turn.** Nothing fundamental requires this, and a typical heavy user
  would be bothered. Removing it on reconnect takes the two-PR step above. Doing that sooner means putting it ahead of
  selection, which reverses the maintainer's order.
- **Codex and Claude conversations can still lose their visible history after a reboot.** This is also avoidable, but it
  needs the later saved-history milestones.
- **A half-answered form can't be copied while its host is offline.** This is avoidable but uncommon, and the answer is
  only lost if I discard it.

#### Doubts

If losing the opening request happens more often than bad copying, history should go first. I found one report and no
measure of how often it happens. I couldn't inspect the unlanded Claude code here.

Option: A Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I give an agent a long job, switch to another session and come back. The first thing I look for is what I asked and what
it found early on. If a flood of command output has pushed that out, Farhelm tells me something earlier is missing, but
I can't get it back. I may have to ask again or repeat the work.

I'd also be annoyed, much more often, that copying a few words gives me a whole paragraph. That costs me seconds. Losing
the start of a conversation costs more, but only after an unusually busy turn or a reboot.

#### Decision

Keep the agreed order and commission nothing in this review. Finish Claude, then text selection, with Antigravity's
restart repair proceeding independently. After selection lands, plan only the first history step, which keeps messages
ahead of old command output.

#### Why

Early messages can be lost in four ways, and the first history step fixes only some of them:

| When it happens                                   | While waiting for selection                                                  | After the first history step                                            |
| ------------------------------------------------- | ---------------------------------------------------------------------------- | ----------------------------------------------------------------------- |
| Coming back to a session                          | Only the newest 1 MiB returns, whatever it contains                          | Old command output is shortened before messages are dropped             |
| Host's own copy fills up (2 MiB or 8,192 entries) | Oldest entries go first                                                      | Same improvement, though very long conversations still lose their start |
| Conversation stays open on the desktop            | Oldest entries go first at a similar limit                                   | Unchanged until paging is built                                         |
| Host reboots                                      | The host's copy is lost; the queued repair recovers what Antigravity returns | Unchanged for Codex and Claude until history is saved to disk           |

The first two rows are the best case for moving history ahead. I still wouldn't:

- The maintainer chose this order two days after describing the lost messages.
- Selection is fully planned and fixes something people hit constantly.
- The history step needs the finished Claude code either way, so moving it ahead would save only the wait for selection.
- Planning it early wouldn't deliver it sooner, because it would still wait its turn.

#### What the user would still run into

- **While waiting for selection, a busy turn can hide my request and the first replies when I come back.** Nothing
  fundamental requires this. A heavy user would plausibly hit it and be bothered. Removing it means putting the two-PR
  history step first and delaying selection.
- **After that step, a conversation left open can still lose its start, and a reboot can still erase Codex and Claude
  messages from view.** Both are avoidable, but need the later saving and paging milestones. Those are much larger and
  riskier, so they shouldn't be rushed into this review.
- **Extremely long conversations can still lose early messages** even with command output shortened. The later
  milestones remove this too.

#### Doubts

We have one report and never established which limit caused it. If the maintainer often loses the start of a
conversation, swapping selection and the first history step would be reasonable. The history plan should reproduce the
loss before claiming to fix it.

#### What changed

My order is the same, but my first answer blurred the separate causes. B is right that the first history step leaves the
open desktop and reboot cases alone, and I confirmed the desktop's separate limit in the code.

I disagree with C's `small`. C's reason for waiting is sound, but it explains why the limit is acceptable for now, not
why it wouldn't bother anyone. Losing sight of my own request and the early findings can mean redoing work. I also
wouldn't plan "shared history" as a whole after selection, as C's wording suggests. Only the first step is settled
enough.

Option: A Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I ask an agent to investigate a failure, switch sessions and come back to a comparison table. I want to copy one command
from a cell and scroll back to check what the agent originally ruled out. Getting the whole row is annoying. Finding
that the first five replies have disappeared is worse. I might have to repeat the investigation.

#### Decision

Finish Claude Code, then deliver precise selection across prose and tables for all three agents. Continue Antigravity
restart recovery independently and take up the agreed first history milestone after selection. Add nothing else now.

#### Why

The selection plan already covers the reported gestures. The first history milestone addresses an observed loss of
conversation and has a sensible stopping point. Two medium-risk changes would shorten older finished tool results before
sacrificing messages, first on reconnect and then in what the supervisor retains.

The formatting experiment answered the maintainer’s concern about typing. Typing alone showed no consistent penalty from
longer history. Streaming still repeats work, but caching increased memory use without repeatable CPU savings. I’d wait
for evidence of a slow interaction before pursuing that further.

The maintainer superseded the Claude routing prerequisite. The remaining settings and offline draft findings don't
justify delaying the agreed sequence.

#### What the user would still run into

A long turn can still lose its beginning even after the first history milestone. The open desktop trims independently,
and reboot can erase what Farhelm retained. Antigravity can recover only what it returns. These are consequential,
avoidable limits. Removing them needs the planned durable history and paging work. Reading an offline conversation also
needs a read-only view.

#### Doubts

We haven't established which limit caused the reported loss. The first milestone should demonstrate where the example
fails before claiming it fixes that experience.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I ask an agent to investigate a failure and come back after it runs dozens of commands. I want to compare its conclusion
with what I asked and copy one command from its reply. Losing the opening exchange matters more than having to trim a
paste. I'd be particularly surprised if closing and reopening Farhelm changed how much I could read.

#### Decision

Keep Claude Code first, precise selection next and shared history immediately afterward. Continue Antigravity restart
recovery independently. Commission nothing new in this review.

#### Why

The first history milestone already has a concrete example to reproduce and a two-PR estimate at medium risk. Planning
it early saves little because the finished Claude integration needs checking first. Moving it ahead of selection would
delay a frequent interaction without establishing that the first milestone fixes the reported loss.

#### What the user would still run into

- **Until selection lands**, one busy turn can push out the opening exchange. Reordering could shorten that wait.
- **After shortening output on reconnect**, messages the supervisor already discarded remain missing. The second change
  protects them there too, when the messages and summaries fit. Older command details can then be permanently shortened.
- **Even after both changes**, an open desktop can independently discard earlier messages. A host reboot can erase
  Farhelm's copy. Antigravity can replay only what it supplies. Durable storage and paging would address these limits.

A user running a substantial investigation could plausibly encounter and care about these losses.

#### Doubts

We have a real report, but no measurement identifying which limit caused it or how frequently it happens.

#### What changed

I agree with A that planning early buys little. C's rating understates the remaining problem. Even someone who never
disconnects can lose the start of a turn. That warrants keeping history next without expanding this review.

Option: A Confidence: confident Limits: avoidable

### C, first answer

#### As the user

In Farhelm's agent pane, I can now change Model, Effort, and Permissions above the prompt and copy unsent drafts when a
host drops offline. Next, I want Claude Code in this view, yesterday's Antigravity messages back after a reboot, and
text selection that copies just the words or table cells I drag across. After that, I don't want heavy tool output to
push my prompt and early replies out of sight.

#### Decision

Continue the queued work—land Claude in the agent pane, run Antigravity restart recovery, and then execute precise text
selection—without adding a new plan now. Plan shared conversation history once Claude and text selection land, and leave
the formatting experiment and minor leftovers alone.

#### Why

Everything needed next is already complete or queued in the maintainer's 2026-12-28 and 2026-12-30 order:
`claude-conversation` awaits landing, `antigravity-restart-history` is queued independently, and
`transcript-text-selection` is already planned against the Claude drafts.

Planning shared history Milestone 1 now would target an unlanded 68-PR Claude stack plus supervisor carry and desktop
transcript code about to change. Another speed pass isn't justified: typing alone already skips history layout (~2–4 ms
at 400 and 8,000 entries), and caching formatted replies saved no repeatable CPU (row comparison and anchor matching
still ran) while adding ~7 MiB of memory. The routing study is no longer a prerequisite, and the
`copy-unavailable-drafts` and `prompt-setting-help` leftovers are rare or small.

#### What the user would still run into

- Heavy tool output can still push earlier messages out of view until shared history follows selection; avoidable by
  reordering, which would cause rework against unlanded Claude and selection code.
- Rapid streaming into multi-thousand-entry chats still rescans rows per update; avoidable via incremental indexing (or
  bounded paging in later history milestones), but small since typing alone is fast and folded work keeps typical chats
  shorter.
- Minor leftovers stay (no offline copy of partial form answers or offline transcripts, a rare double-failure permission
  warning, minor wording/hover quirks); avoidable with small fixes or a protocol bump, but unlikely to bother typical
  users.

#### Doubts

If real use shows visible lag while streaming long replies or tables, trace that interaction before waiting for history
paging.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

In Farhelm's agent pane, I can now switch Model, Effort, and Permissions above the prompt and copy unsent drafts
offline. Next, I want Claude Code in this view, yesterday's Antigravity messages back after a reboot, and text selection
that copies just the words or table cells I drag across—which annoys me daily. Heavy tool output can also push my
opening prompt and early replies out of view, and a reboot wipes Codex or Claude history. That hurts more when it
happens, though bad copying hits far more often.

#### Decision

Keep the queued order—land Claude in the agent pane, run Antigravity restart recovery, and execute precise text
selection—and commission nothing new in this review. Once selection lands, start shared conversation history with the
small step keeping messages ahead of old tool output, leaving durable storage and paging to the later milestones.

#### Why

Nothing here warrants reversing the maintainer's 2026-12-28 and 2026-12-30 order or planning ahead of it.
`transcript-text-selection` is already planned against the Claude drafts and fixes daily friction across all three
agents. Planning shared history Milestone 1 now would target an unlanded 68-PR Claude stack plus supervisor carry and
desktop transcript code that `antigravity-restart-history` and `transcript-text-selection` are about to change, forcing
rechecks anyway.

The four merged plans need no follow-up now: `reuse-chat-formatting` showed typing alone skips history layout (~2–4 ms
at 400 and 8,000 entries) while caching replies saved no repeatable CPU and cost ~7 MiB; the Claude routing check is
retired; and the `copy-unavailable-drafts` and `prompt-setting-help` leftovers are minor or rare.

#### What the user would still run into

- **While waiting for selection:** Bulky tool output can overflow the 1 MiB reconnect snapshot or 2 MiB / 8,192-event
  supervisor buffer and drop opening prompts and early replies. Avoidable by putting Milestone 1 ahead of selection, at
  the cost of delaying daily copy fixes and risking rework.
- **After Milestone 1:** Even once old tool output is shortened on reconnect and in supervisor retention, an open
  desktop window still trims its own 2 MiB / 8,192-item view independently, very long histories can outgrow summaries,
  and host reboots still erase Codex and Claude transcripts (plus anything Antigravity cannot replay). Removing these
  needs the later SQLite storage and paging milestones.
- **Smaller leftovers:** Streaming in multi-thousand-entry chats still rescans rows per update; partial offline form
  answers and offline transcripts aren't copyable/readable; minor menu/hover quirks remain. Avoidable, but small.

#### Doubts

If losing early messages on busy turns happens frequently enough to outweigh daily broken copying, Milestone 1 should
move ahead of selection.

#### What changed

Changed `Limits` from `small` to `avoidable`, holding `Option: A` and `Confidence: confident`. Members A and B convinced
me that losing early conversation messages on busy turns or reboots is an avoidable gap that bothers a typical
user—prior maintainer sequencing explains why we keep Option A, not why the limit is `small`. I also separated what
Milestone 1 fixes (tool-output eviction on reconnect and supervisor retention) from what persists until later milestones
(independent desktop trimming and host reboots).

Option: A Confidence: confident Limits: avoidable
