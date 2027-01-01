# Next step for making a direct agent turn easy to follow

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of effort:direct-agent-experience
- Commit: fdc26c082375b773bfe37e77e270036b4990f5bb
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

With manual compaction estimates, Codex subagent task names, and prompt pickup status all landed, no more work is
scheduled yet for making chats in the Farhelm interface (Codex (Farhelm), Claude (Farhelm), and Antigravity (Farhelm))
easy to follow. Three unscheduled milestones remain:

1. **Conversation history Milestone 1 ("Keep messages ahead of tool details"):** shorten older finished tool output
   first (protecting up to 64 KiB of the newest finished tool output) so older prompts and replies survive in order when
   a chat hits the history cap replayed on reconnect or kept in supervisor memory across Codex (Farhelm), Claude
   (Farhelm), and Antigravity (Farhelm) (history stays in memory for now, without saving to disk or loading older pages
   on demand yet).
2. **Claude (Farhelm) on Mac hosts:** verify Claude (Farhelm) on a disposable Mac and remove the Linux-only host
   restriction.
3. **Stop and Restart safeguards during a subagent permission wait:** prevent Stop or Restart from proceeding without
   asking while a main Codex or Claude turn is still working and only a subagent awaits permission approval.

Should we leave the effort open with nothing scheduled yet, continue by scheduling Conversation history Milestone 1
next, reconsider the order to put Mac Claude support or the subagent safeguard first, or pause the effort?

## As the user

You give a Codex, Claude, or Antigravity chat a big task and come back later. Dozens of finished commands have pushed
your original prompt and the agent's first replies off the top of the conversation, so you cannot check what you asked
or how the work started, while pages of old command output still occupy the chat's retained history. Meanwhile, if you
run local sessions on a Mac, you still have to use terminal Claude until Claude (Farhelm) is verified on Mac hosts, and
if a main Codex or Claude turn is still working while only a subagent waits for permission approval, clicking Stop or
Restart can end the main turn without asking you first.

## Decision

**Tentative — Continue by scheduling Conversation history Milestone 1 ("Keep messages ahead of tool details") alone.**
Bundle nothing with it and keep Mac Claude support and the subagent-wait safeguard as separate later milestones.

- _Limits:_ Even after Milestone 1, a host reboot still clears the displayed conversation, an open desktop app window
  keeps its own display limit, very long conversations (even after older tool output is shortened) can still trim older
  messages, and shortened older tool output is lost from the supervisor's in-memory copy. These are avoidable (the later
  saved-history milestones remove them) and matter to heavy users until those later milestones land, which is why the
  work continues one milestone at a time. Separately, Claude (Farhelm) remains unavailable on Mac hosts until verified
  on a disposable Mac (avoidable; matters to Mac-local users, though terminal Claude works meanwhile), and Stop/Restart
  can still cut off an active main turn during a lone subagent permission wait (avoidable, small, already temporarily
  accepted). Bundling saved-to-disk history now was turned down because its privacy and deletion choices belong in later
  staged steps, and coupling Mac Claude verification to history work was turned down because the two are independent.

## Why

Losing your own prompts and early replies in a busy chat is an everyday failure the maintainer already reported, and
Milestone 1 helps all three direct agents at once. Text selection and all three intervening plans have landed, the queue
is empty, the maintainer already set the sequence ("text selection next, then shared SQLite conversation history"), and
Milestone 1's design is settled in `efforts/direct-agent-experience.md` ("Decisions for the first history plan") at
about 2 PRs with no protocol change or database schema yet.

Neither of the other milestones should displace it: the subagent-wait Stop/Restart gap was explicitly accepted
temporarily for both Codex and Claude, and Mac Claude verification requires a disposable Mac and has no technical
dependency on history, so the maintainer can schedule it independently whenever a Mac is ready.

## Where the members differed

All three members agreed on Option B (Continue with Conversation history Milestone 1 alone) in both rounds. In Round 1,
Seats A and B marked `Limits: avoidable` and Seat C marked `Limits: small`; Seat A also suggested raising Mac Claude
support in the same sitting. In Round 2, Seat A dropped raising Mac support in the same sitting and kept `avoidable`,
Seat B switched to `small` (rating the scheduling choice itself), and Seat C switched to `avoidable` (agreeing that
reboot loss and unverified Mac Claude remain real user-facing limits worth the maintainer's priority check). Because two
members judged avoidable limits that matter remain, the outcome is recorded as tentative.

## Members' answers

### A, first answer

#### As the user

I give an agent a big job and come back later. It ran a hundred commands, and the chat now starts in the middle. My own
request and the first replies are gone, pushed out by command output I never wanted to read. I can't check what I asked
for. This happens in ordinary heavy use, and it's what the maintainer reported.

I'd want my words and the agent's answers kept, and old command output shortened first.

#### Decision

Continue. Draft the plan for keeping messages ahead of tool details, and schedule only that step. Ask the maintainer in
the same sitting whether to plan Claude (Farhelm) on Mac hosts as a separate, independent piece.

#### Why

The maintainer set this order: text selection, then history. Text selection has landed. History was left unscheduled
"for now" while other plans ran, and those are done. The step is designed, small at about two PRs, needs no new storage
and helps all three agents.

The alternatives are weaker as the next step:

- **Stop and Restart while a subagent waits:** the maintainer rejected this tracking for Codex as "just not worth it"
  and later accepted the gap temporarily for both agents. Nothing new makes it urgent.
- **Claude on Mac hosts:** the maintainer said it will be fixed, but it needs a disposable Mac. It doesn't depend on
  history, so neither should wait for the other.

Pausing would leave a reported problem unsolved for no benefit.

#### What the user would still run into

- A reboot still loses the displayed conversation, and very long chats can still lose old messages. Both are avoidable.
  Saved history removes them in later steps.
- Claude (Farhelm) still won't run on Mac hosts. This is avoidable through verification on a Mac. Mac users would
  plausibly be bothered.

#### Doubts

The maintainer may want to use the recent changes for a while first, or put Mac support ahead. That is a priority call
only they can make.

Option: B Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I come back to a long job and my request and the agent's first replies are gone, pushed out by old command output. I
want those kept first. I'd also want the conversation to survive a reboot, and on a Mac host I'd want Claude (Farhelm)
to work. Neither is a reason to wait for the first improvement.

#### Decision

Continue with a plan for keeping messages ahead of tool details, on its own. Bundle nothing with it and put nothing
ahead of it.

#### Why

This is the clean next step. It fixes a problem the maintainer reported, follows the order they set, helps all three
agents and is small.

Bundling saved history would be worse. It still needs decisions about privacy, deletion and where the data lives, and
the maintainer asked to review after each step. This step also produces the tool summaries that saved history will
reuse.

Claude on Mac hosts is independent. It can be planned whenever the maintainer wants and a disposable Mac is available.
The subagent safeguard was accepted as a temporary gap, and nothing new raises its priority.

#### What the user would still run into

- A reboot still loses the displayed conversation, and a very long chat can still lose old messages. Nothing fundamental
  requires this. The later saved-history steps remove it, and a typical user would be bothered until then.
- Output shortened in the host's copy is gone for good. Keeping it needs the later storage steps. The newest finished
  output is protected, up to 64 KiB.
- Claude (Farhelm) still won't run on Mac hosts until someone verifies it there. Terminal Claude works meanwhile.

#### Doubts

The maintainer may prefer Mac support first. The original cutoff was also never measured, so planning should show how
much this step saves in the documented example.

#### What changed

I dropped my suggestion to raise Mac support in the same sitting. It's separate work, and this step doesn't depend on
the answer.

I kept `avoidable`. C is right that these limits don't argue against this step: they exist today, and no better choice
of next step removes them all. But losing a conversation on reboot isn't small to the person it happens to, and being
planned for later doesn't make it so. The label means the effort must go on after this step, not that the choice is in
doubt.

Option: B Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I return to a long investigation and want to compare the agent's conclusion with my original request. The conversation
starts halfway through its replies, and Up can't find my prompt. Meanwhile, I can still expand pages of old command
output.

I'd much rather keep the question and the answers, with enough information to understand what ran and inspect the latest
failure.

#### Decision

Continue with a planning PR for Conversation history Milestone 1 alone, across Codex, Claude and Antigravity. Keep macOS
Claude support and the subagent permission-wait safeguard as later milestones.

#### Why

This addresses an observed failure during ordinary work across all three agents. Text selection has landed, the
remaining queued work has finished, and the maintainer explicitly chose this sequence. The recent decision to leave
history unscheduled for now doesn't give a further prerequisite.

The current reconnect and supervisor limits discard older conversation entries even when shortening completed tool
output could save them. The proposed two-step change addresses both limits while protecting recent diagnostic details.
It also gives the later SQLite work a useful way to summarize tools.

The subagent safeguard matters, but the maintainer explicitly accepted that gap temporarily. Nothing in these landings
changes its priority. Claude setup simplification is another independent milestone in the brief.

#### What the user would still run into

Older tool details can disappear permanently. Even summarized conversations can exceed the limits, an open desktop can
still trim its own copy, and a host reboot can lose history. Someone doing long investigations could still encounter
exactly the problem that motivated this effort. Durable storage and paging are needed to resolve it fully. That warrants
continuing the effort after reviewing this milestone.

#### Doubts

The original cutoff wasn't measured. Planning should establish what the proposed change saves in the documented
long-turn example before committing to the implementation scope.

Option: B Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I come back to a long investigation and want to compare the agent's conclusion with my original request. The
conversation starts halfway through its replies, and Up can't find my prompt. Meanwhile, I can still expand pages of old
command output.

I'd prefer to keep my question and the answers, with enough information to understand what ran and inspect the latest
failure.

#### Decision

Continue with a planning PR for Conversation history Milestone 1 alone, covering Codex, Claude and Antigravity. Keep the
other milestones independent and revisit priorities after this one lands.

#### Why

Text selection has landed, the intervening plans are finished, and the maintainer explicitly chose this sequence. The
first milestone addresses a reported problem across all three agents without committing to persistent storage before its
privacy and lifecycle decisions are settled.

Claude on macOS needs separate verification. Nothing requires coupling that work to history. The maintainer also
explicitly accepted the subagent permission-wait gap temporarily.

#### What the user would still run into

Very long chats can still lose messages, and reboot recovery needs later history milestones. Mac hosts still need
terminal Claude, and a lone subagent permission wait can still leave active work unprotected from Restart. All are
avoidable through their respective follow-ups. Scheduling this bounded milestone first adds little delay and forecloses
none of them.

#### Doubts

None.

#### What changed

I previously rated the limitations of the finished first milestone. C's argument and the chair's clarification persuaded
me to rate the scheduling choice itself. The remaining problems matter, but bundling their solutions now would delay a
useful improvement without resolving a dependency. I see no need to reopen the Mac priority decision in this sitting.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

I use Farhelm's own conversation view for real coding sessions in Codex, Claude, and Antigravity. When a single prompt
runs dozens of commands and edits and I switch sessions or reconnect, my original prompt and early replies vanish off
the top while bulky old tool output takes up the buffer. Getting my conversation messages to survive ahead of old tool
output helps me every day across all three agents. Meanwhile, if I run local sessions on my Mac, I still have to use
terminal Claude until Claude (Farhelm) is verified on macOS, and Stop/Restart can cut off an active main turn during a
lone subagent permission wait.

#### Decision

Continue the effort by drafting a planning PR for Conversation history Milestone 1 ("Keep messages ahead of tool
details"), shortening older finished tool output before dropping prompts and replies across Codex, Claude, and
Antigravity.

#### Why

Losing your own prompts and replies in a long chat is the biggest everyday pain left in this view, and Milestone 1 helps
all three agents at once. Its design is already settled in `efforts/direct-agent-experience.md` ("Decisions for the
first history plan"), it is small and self-contained (estimated 2 PRs, no protocol bump or SQLite writes yet), and the
three intervening plans that held up scheduling it have all landed, leaving the plan queue empty.

The maintainer already affirmed this order ("text selection next, then shared SQLite conversation history") on
2026-12-28 and 2026-12-31. Neither other milestone should jump ahead of it: the subagent-wait Stop/Restart gap is narrow
and was explicitly accepted temporarily for both Codex and Claude, while macOS Claude verification depends on a
disposable Mac and can follow right after (or in parallel once a Mac is available) without stalling a 2-PR history win.

#### What the user would still run into

- After Milestone 1, the desktop still has its own view limit and host reboots still lose the transcript until later
  SQLite milestones land (avoidable by continuing Milestones 2–8, small as a planned first step).
- Claude (Farhelm) remains unavailable on macOS session hosts — and still prompts for global first-use consent before
  refusing a Mac host — until verified on a disposable Mac (avoidable, small while a 2-PR milestone runs because
  terminal Claude works on Mac).
- Stop or Restart can still interrupt an active main turn without asking during a lone subagent permission wait
  (avoidable by tracking main turns separately, small and already accepted temporarily).

#### Doubts

If the maintainer has a disposable Mac ready right now and strongly prefers enabling local Mac Claude (Farhelm) before
starting the multi-milestone history track, Option C would make sense instead.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I give a direct agent (Codex, Claude, or Antigravity) a big task and come back later. Scores of finished commands push
my original prompt and early replies off the top of the chat, so I can't check what I asked or how the agent reasoned
early on. Meanwhile, if I run sessions locally on my Mac, I still can't use Claude (Farhelm) until Mac hosts are
verified, and Stop or Restart can cut off an active main turn during a lone subagent permission wait.

#### Decision

Continue by drafting a planning PR for Conversation history Milestone 1 ("Keep messages ahead of tool details") alone,
shortening older finished tool output before dropping prompts and replies across Codex, Claude, and Antigravity, while
leaving macOS Claude verification as a separate maintainer scheduling choice.

#### Why

Milestone 1 alone is the cleanest next step. It solves a real, reported daily failure across all three agents, its
design is already settled in `efforts/direct-agent-experience.md` (including proving the cutoff on the 14-reply
synthetic case), it is small (2 PRs, no protocol bump or SQLite writes), and the queue is now empty.

Neither other milestone should replace or be bundled into it: the maintainer explicitly staged history as separate
reviewable plans rather than combining Milestones 1–8; the subagent-wait Stop/Restart gap is narrow and temporarily
accepted for both agents; and macOS Claude verification is independent, requires a disposable Mac, and shouldn't block
or couple with shared history code. The maintainer can decide separately whether to also kick off macOS Claude in
parallel.

#### What the user would still run into

- Even after Milestone 1, host reboots still clear the transcript, an open desktop keeps its own view cap, and very long
  summarized chats can still trim older messages (avoidable by continuing SQLite Milestones 2–8; heavy users will still
  run into reboot and long-session loss until then).
- Claude (Farhelm) stays unavailable on macOS session hosts — and still prompts for global first-use consent before
  refusing a Mac host — until verified on a disposable Mac (avoidable; Mac-local users plausibly run into this and
  care).
- Stop or Restart can still interrupt an active main turn without asking during a lone subagent permission wait
  (avoidable by tracking main turns separately; small and already temporarily accepted).

#### Doubts

The maintainer may want to pause for real-world use of the newly landed direct-agent work or schedule independent macOS
Claude verification alongside Milestone 1 if a disposable Mac is ready.

#### What changed

Held Option B (Milestone 1 alone, without bundling) and changed `Limits` from `small` to `avoidable`. Members A and B
convinced me that because the queue is now empty and macOS Claude is an independent unscheduled track — while Milestone
1 intentionally leaves reboot persistence and long-chat paging to Milestones 2–8 — real user-bothering avoidable limits
remain and warrant the maintainer's priority check on whether to also schedule macOS Claude independently.

Option: B Confidence: confident Limits: avoidable
