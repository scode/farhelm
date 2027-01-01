# Should Conversation history Milestone 1 be scheduled now?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-agent-experience
- Commit: f92ccd8a264e355ddea86e6223422c88cef75862
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Now that character-level text selection has landed — the agreed prerequisite before conversation history — should we
draft a planning PR for maintainer approval for Conversation history Milestone 1 right away (keeping user prompts and
agent replies ahead of older finished tool output whenever the supervisor trims stored history or reconnects with a
capped history, while protecting the newest 64 KiB of finished tool output), wait until the three already-queued
direct-agent plans finish, or pause to reconsider Milestone 1's timing and scope?

## As the user

I give an agent a big task, switch away while it works, and come back to find my original prompt and the first several
replies pushed out of sight by pages of old command output. I want Farhelm to keep the conversation itself visible ahead
of bulky finished tool details as soon as practical, without breaking the three direct-agent improvements already lined
up.

## Decision

Draft a planning PR for maintainer approval for Conversation history Milestone 1 now, keeping the three already-queued
direct-agent plans untouched and ordering Milestone 1 to execute after them so they do not collide.

- _Limits:_ Waiting for the three already-queued plans to finish delays Milestone 1 slightly (avoidable by running in
  parallel, and small because parallel edits to the same conversation and reconnect paths would likely cost more time in
  rebase churn than they save). Milestone 1 alone still leaves history limits inside the desktop app, history loss
  across host reboots, and recalling older prompts with Up/Down separately from the visible conversation until later
  history milestones land; those are real gaps, but they belong to the already-agreed multi-milestone staging rather
  than to drafting Milestone 1 now versus waiting. Leaving Milestone 1 unscheduled was turned down because its
  prerequisite has landed, its scope is settled, and leaving it only as an unscheduled roadmap note risks forgetting or
  delaying it.

## Why

The maintainer already decided the sequence on 2026-12-28 and reaffirmed it on 2026-12-30 and 2026-12-31: direct Claude,
then text selection, then Conversation history Milestone 1 alone before pausing to reassess. Text selection (`#7512`)
has landed, Milestone 1's two-PR scope (reconnect copy first, then supervisor retention, protecting the newest 64 KiB of
finished tool output, tested on a 14-reply / 142-command / 37-edit turn across Antigravity, Codex, and Claude Code) is
already settled in `efforts/direct-agent-experience.md`, and no other `## Immediate` item is waiting ahead of it.

`context-after-compact` is already `[complete]` and landing. Ordering Milestone 1 after `prompt-pickup-status` avoids
concurrent protocol bumps and overlapping edits to reconnect state, `R-6A50T`, `R-ZE9PQ`, and
`CONTRACT/direct-agents.md`, while getting the plan approved and ready to run as soon as the current queue clears.

## Where the members differed

All three members chose Option A (Continue, ordered behind the queued plans) from Round 1. In Round 1, A and B marked
`Limits: avoidable` because Milestone 1 alone does not yet solve reboot loss or desktop trimming, while C marked
`Limits: small` because those limits belong to the already-agreed multi-milestone staging rather than to the scheduling
choice. In Round 2, A and B agreed with C and changed their limits to `small`, making the decision unanimous and
confident. The best argument against drafting now is that `prompt-pickup-status` could reshape reconnect state enough to
require minor wording adjustments to the Milestone 1 plan at execution.

## Members' answers

### A, first answer

#### As the user

I give an agent a big job, switch away and come back. My original request and its first replies are gone, pushed out by
pages of command output I never needed. I can't check what I asked for. That bothers me more than a missing task name or
not knowing whether a message was picked up.

#### Decision

Draft the plan for the first history step now and bring it to the maintainer for approval. Leave the three queued plans
as they are and place this one after them.

#### Why

The maintainer settled this order more than once: text selection, then this step. Text selection has landed, and the
scope and limits are already written down. Nothing new calls for reconsidering.

Waiting gains little. Drafting doesn't disturb the queue, and approval takes time anyway. Today the work isn't in the
queue or the to-do list, so it could be forgotten.

Execution should wait for the queued plans. They change the same conversation handling and what is saved for a running
agent. The draft should name that dependency and require a recheck against the code once they land. Keep it to the
agreed two changes: first what is sent on reconnecting, then what the supervisor keeps.

#### What the user would still run into

- A reboot can still lose the conversation, and a long chat can still lose its start in an open window. Nothing
  fundamental requires either. Removing them takes the later steps, which save history and load it in pages. Typical
  users would meet these and mind.
- Older command output will be shortened, with a mark saying so. Limited space requires some loss until details are
  saved.

#### Doubts

The queued plans may change enough that parts of the draft need rewriting. That costs some planning effort and no user
harm.

Option: A Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I give an agent a big job, switch away, and return to find my request and its first replies pushed out by old command
output. I want those messages kept first. Whether the plan is written today or after three others finish, I'd only
notice if it got forgotten or started later than it could.

#### Decision

Draft the first history step now for the maintainer's approval, to run after the three queued plans. Keep it to the
agreed two changes: first what is sent on reconnecting, then what the supervisor keeps.

#### Why

The maintainer set this order, and text selection has landed. Drafting disturbs nothing, and approval takes time anyway.
Waiting only risks losing track of work that isn't yet in the queue or the to-do list.

Running it after the queued plans avoids conflicting changes to the same conversation handling. The draft should require
a recheck against the code once they land.

#### What the user would still run into

- This step ships after three other plans. That's avoidable by running them in parallel, and small because collisions
  would probably cost the time saved.
- Older command output gets shortened, with a mark. That's avoidable once details are saved, and small because the
  newest output is protected and messages matter more.
- Reboots and very long chats can still lose messages until the later steps. Users will mind that, but it's equally true
  if we wait. The maintainer has already chosen to fix it in stages, so it isn't a limit of this choice.

#### Doubts

The queued plans may force some rewriting of the draft.

#### What changed

My decision is the same, but I now agree with Member C on the limits. Reboot loss matters, as Member B says, but no
answer to this question removes it, and the work that does is already agreed. Flagging it here would ask the maintainer
to settle the staging again.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I give an agent a substantial task, switch away while it works, and return to find the first several replies missing. I
can still inspect command output, but I can't read my original instructions or the agent's early conclusions. I'd gladly
give up older command details to get those messages back, provided I can still understand a recent failure.

#### Decision

Draft the first conversation history plan for maintainer approval now. Keep the existing three plans in place and
schedule execution around their dependencies. Leave durable storage and paging for later decisions.

#### Why

The maintainer's chosen prerequisite has landed. None of the three queued plans settles whether old tool output should
displace messages. The prompt pickup work changes what reconnecting viewers receive, so account for that overlap when
ordering execution.

Keep the agreed two changes separate. First shorten older finished tool results in the 1 MiB reconnect snapshot. Then
apply the priority to the supervisor's 2 MiB transcript, where discarded detail becomes unrecoverable.

Protect the newest 64 KiB of finished tool output in total at each limit. Reproduce the old cutoff with the 14-reply,
142-command, 37-edit example across all three agents and establish that every reply and the original prompt survive when
they fit.

#### What the user would still run into

Older tool details can disappear permanently, and even messages can still fall outside the limits. An open desktop can
trim independently. Reboot recovery and independent prompt recall remain incomplete. These matter in exactly the long
conversations motivating the effort. Durable history, paging and separate recall work can address them.

#### Doubts

The original incident's exact cutoff remains unknown. Establishing it with synthetic data is a reason to start the first
milestone now.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I return to a busy conversation and find my original request and the agent’s first replies missing, while pages of
command output remain. I want Farhelm to preserve the conversation first. I would rather have that improvement sooner,
even if complete history takes longer.

#### Decision

Draft the first conversation history plan now for maintainer approval. Preserve the existing queue and schedule
execution after the overlapping work, with a recheck against what lands.

#### Why

The maintainer established text selection as the prerequisite, and it has landed. The first milestone already has a
settled scope. Waiting for the other plans to finish before drafting would add delay without resolving a product
question.

Keep the two changes separate. First shorten older finished tool results in the reconnect snapshot, then apply the
priority to what the supervisor retains. Protect the newest 64 KiB of finished tool output and exercise the agreed large
turn across all three agents.

The prompt pickup plan changes reconnect state, so ordering execution behind it reduces integration risk.

#### What the user would still run into

Users wait for overlapping work to finish before receiving this improvement. Parallel execution could shorten that wait
at some integration cost.

The first milestone still permits desktop trimming, permanent loss of older tool details and missing history after
reboot. These are meaningful, avoidable product limitations that require later history work. Waiting to draft the first
milestone would leave all of them in place for longer.

#### Doubts

None.

#### What changed

C persuaded me to distinguish the scheduling decision from the limitations of the agreed implementation sequence. My
original rating attributed the remaining history problems to drafting now. The practical cost of this scheduling choice
is the modest delay from ordering execution behind overlapping work.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

When an agent works through a large turn with many commands and edits, I return to the chat and find my original prompt
and the first several replies already gone—pushed out by bulky finished tool output. Losing the actual conversation
while old command output stays around makes it hard to follow what happened. Text selection is now done, so I want
Farhelm to start protecting my conversation messages next rather than sitting idle on that work.

#### Decision

Continue now: draft a planning PR for maintainer approval for Conversation history Milestone 1, ordered behind the
already-queued plans where needed so they finish cleanly without colliding.

#### Why

The maintainer already decided the exact sequence on 2026-12-28 and reaffirmed it on 2026-12-30 and 2026-12-31: Claude,
then text selection, then Conversation history Milestone 1. Text selection has now landed, Milestone 1's design is
already settled in `efforts/direct-agent-experience.md` (two PRs: reconnect copy first, then supervisor retention,
protecting the newest 64 KiB of finished tool output, no SQLite yet), and all three `## Immediate` items in `TODO.md`
are already queued—so nothing new is waiting to be planned ahead of it.

`context-after-compact` is already `[complete]` and landing. Queuing Milestone 1 after `prompt-pickup-status` (the same
dependency mechanism `codex-child-names` and `prompt-pickup-status` already use) avoids colliding on protocol version
bumps and overlapping edits to `R-6A50T`, `R-ZE9PQ`, and `CONTRACT/direct-agents.md`, while letting Milestone 1 get
approved now and start immediately once those plans land.

#### What the user would still run into

- Queuing Milestone 1 behind `prompt-pickup-status` means users wait for the three already-queued plans to finish before
  Milestone 1 ships (avoidable by running in parallel, small because it prevents protocol and spec merge churn).
- Milestone 1 alone still leaves desktop-side trimming and loss across reboots until later SQLite milestones land
  (avoidable, intentionally staged across Milestones 2–8 so each step is verified first; small for this scheduling
  choice).

#### Doubts

If `prompt-pickup-status` changes `R-6A50T` or protocol types significantly while executing, a Milestone 1 plan drafted
now may need minor wording reconciliation at execution—just as `codex-child-names` and `prompt-pickup-status` already
handle for `context-after-compact`.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

When an agent works through a large turn with many commands and edits, I return to the chat and find my original prompt
and early replies pushed out by bulky command output. Text selection is now done, so I want Farhelm to start protecting
my conversation messages next instead of sitting idle on that work.

#### Decision

Continue now: draft a planning PR for maintainer approval for Conversation history Milestone 1, ordered behind the
already-queued plans so they finish cleanly without colliding.

#### Why

All three members agree on Option A. The maintainer already settled the exact sequence (2026-12-28, 12-30,
12-31)—Claude, then text selection, then Milestone 1 alone before pausing to reassess—and Milestone 1's two-PR scope is
already written down in `efforts/direct-agent-experience.md`. Drafting now keeps momentum without disturbing the queue:
ordering execution after `prompt-pickup-status` avoids concurrent protocol bumps and overlapping edits to `R-6A50T`,
`R-ZE9PQ`, and `CONTRACT/direct-agents.md`, while ensuring the plan is approved and ready as soon as those three plans
finish.

#### What the user would still run into

- Ordering Milestone 1 after `prompt-pickup-status` delays its start until the three already-queued plans finish; this
  is avoidable by running in parallel, and small because `context-after-compact` is already landing and avoiding
  protocol/spec merge churn is worth the short wait.
- Milestone 1 alone still leaves desktop-side trimming, reboot loss, and independent prompt recall unaddressed until
  later milestones land. Those are real user-facing gaps, but they are the already-agreed boundary of Milestone 1 rather
  than a limit introduced by choosing Option A over B or C.

#### Doubts

If `prompt-pickup-status` reshapes `R-6A50T` or wire types during execution, the Milestone 1 draft may need minor
wording reconciliation—the same pattern `codex-child-names` and `prompt-pickup-status` already use.

#### What changed

Held Option A and `Limits: small`. Members A and B accurately note that reboot loss and desktop-side trimming remain
after Milestone 1 and bother typical users. That didn't move me to `Limits: avoidable` because Q7 is deciding whether to
draft Milestone 1 now or wait—not whether to collapse Milestones 1–8 into one plan. Choosing Option B or C wouldn't
remove those gaps either, and the maintainer already explicitly approved staging Milestone 1 alone (2026-12-28, 12-30,
12-31) and will review the planning PR itself. Marking every intermediate milestone `avoidable` for not yet including
later milestones would needlessly escalate already-agreed staging.

Option: A Confidence: confident Limits: small
