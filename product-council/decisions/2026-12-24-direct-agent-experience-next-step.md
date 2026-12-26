# What should happen next for the direct-agent experience effort?

- Outcome: tentative
- Reserved: yes, only the maintainer starts, pauses, changes direction, or finishes an effort
- Asked by: landed-plan review of direct-agent-experience
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Every planned part of Farhelm's own conversation view for Antigravity—turn layout, voice prompts, formatted replies,
Markdown tables, compact work groups, pinned turn time, and structured question forms—has now landed. No plans are in
flight and no effort-linked TODOs remain. Should the effort pause with no new TODOs so the maintainer can use
Antigravity in Farhelm as a daily driver first, continue immediately with direct Codex support, continue immediately
with an Antigravity polish or redraw-speed pass, or reconsider/finish here?

## As the user

I want to use Antigravity in Farhelm for full days of real work on my Mac to see whether I can return to a session and
immediately tell what happened and who needs me. By the afternoon a conversation has long replies, tables, and opened
work; if scrolling stutters or my laptop runs hot while the agent works, I would care more about fixing that than about
bringing Codex into the same view, since Codex still works in its terminal.

## Decision

Recommend pausing the effort with no new implementation tasks while the maintainer uses Antigravity in Farhelm as a
daily driver on a Mac, and taking a fresh release-speed redraw measurement of a realistic long conversation early in
that trial so the maintainer can decide whether responsiveness or direct Codex support comes next. Starting Codex now
was turned down because supporting a second agent makes later UX changes more expensive, and planning a redraw overhaul
now was turned down because the only measurements on hand were taken before compact work groups landed and used slower
unoptimized builds.

**Avoidable limit that matters:** long conversations with many replies, large tables, or opened work still redraw the
entire conversation four times a second while the agent works, which could plausibly burn CPU and stutter scrolling in
all-day use; removing it requires avoiding repeated redraw work on unchanged or offscreen content while preserving
screen-reader support. That avoidable limit is why this outcome is tentative. Codex remaining in its terminal view for
now is small, and Antigravity's subagents staying out of a dedicated live roster is necessary because Antigravity itself
does not report live subagent status to Farhelm.

## Why

The maintainer already decided on 2026-12-23 to pause once question forms landed and use the view daily before adding
Codex. Measuring a realistic long conversation in a release build needs no plan or real agent and guards against a short
walkthrough missing all-day CPU burn; if fresh measurements confirm severe slowdown, fixing redraw performance should
jump ahead of Codex.

## Where the members differed

All three members agreed from the start on pausing with no new implementation TODOs, measuring long-conversation redraw
cost in a release build alongside daily use, and flagging the redraw-CPU cost as an avoidable limit that matters. None
moved in round 2 when asked whether that limit warranted flipping to an immediate redraw-CPU plan, because planning an
architectural rewrite without fresh post-folding release measurements would be guesswork.

## Members' answers

### A, first answer

#### As the user

I'd now use Antigravity (Farhelm) for a full day of real work. I'd want to learn whether I can come back to a session
and see at once what happened and what needs me. By the afternoon the conversation is long, and I'd notice if scrolling
stuttered or the laptop ran hot. I wouldn't miss Codex in this view yet, because it still works in its terminal.

#### Decision

Recommend pausing with no new planned work. The maintainer uses it daily on a Mac and decides from that. Before or early
in that period, measure how much a long conversation costs to display, as the council recommended on 2026-12-23.

#### Why

The maintainer has already chosen this. They want the basic experience in good shape before adding agents, because each
one makes later changes more expensive. The question forms were the last piece to wait for. Starting Codex now would go
against that, and finishing would skip the test the work was leading to.

I found no newer measurement in the effort's notes. It needs no real agent and no decision, and a short tryout could
miss the problem. If the numbers are bad, the display fix should come before Codex, which would inherit the problem.

#### What the user would still run into

- A long conversation, especially with big tables, may keep the processor busy and scroll badly while the agent works.
  Nothing fundamental requires this. Removing it means no longer redrawing the whole conversation several times a
  second. Someone who works in one session all day could well be bothered.
- Codex has no such view yet. It stays usable in its terminal, so that is small.

#### Doubts

Daily use has no end date, so the slowdown could linger. The old measurements were rough and may overstate it.

Option: A Confidence: confident Limits: avoidable

### A, final answer

#### As the user

I'd use this view for whole days and find out whether I can come back to a session and see at once what needs me. By the
afternoon the conversation is long, with big tables in it. If scrolling stutters or the laptop runs hot while the agent
works, that would bother me more than not having Codex in this view.

#### Decision

Recommend pausing with no new planned work while the maintainer uses it daily on a Mac. Measure a realistic long
conversation in a release build at the start of that period. If it is still slow, fixing that should come next, before
Codex.

#### Why

The slowdown doesn't change my recommendation, but the maintainer should see it clearly. The known numbers are rough,
and most were taken before finished work was folded away, which made a large difference for that part. Planning a
substantial change to how conversations are drawn on old numbers would be guesswork. The measurement is cheap and needs
no real agent, so it delays a fix very little.

The maintainer has already decided to use the view first and wants the basics right before adding agents.

#### What the user would still run into

- A long conversation with many replies, large tables or opened work may keep the processor busy and scroll badly while
  the agent works. Nothing fundamental requires it. Removing it means no longer redrawing the whole conversation four
  times a second, while keeping it usable with a screen reader. Someone working in one session all day could well be
  bothered.
- Codex stays in its terminal for now. Small.

#### Doubts

Neither the daily use nor the measurement has a date. The council already recommended measuring on 2026-12-23, and I
found no result since. Without someone assigned to it, the slowdown could linger.

#### What changed

Nothing in the recommendation. All three of us see the same limit, and I considered moving to C because of it. The case
for C depends on numbers nobody has yet. I now say outright that a bad result should put the fix ahead of Codex.

Option: A Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I want to leave an agent working, come back between other tasks, and immediately understand whether it needs me. An
attractive short conversation doesn't tell me how that feels after a day of commands, long replies, approvals and
questions. If scrolling starts to drag by the afternoon, that matters more to me than getting the same view for another
agent.

#### Decision

I recommend pausing the effort with no new implementation TODOs while the maintainer uses Antigravity (Farhelm) for
daily work on a Mac. Get current performance measurements alongside that trial, then decide whether responsiveness or
direct Codex support comes next.

#### Why

The maintainer explicitly wants the basic experience in good shape before adding another agent makes changes more
expensive. The last planned interaction has now landed. This is the point to exercise the whole experience, including
dictation, question forms, switching sessions and panning tables with a trackpad.

The previous council also recommended measuring redraw cost after the planned work. Collapsing completed work made a
substantial difference, but the conversation still redraws while the agent works. Measure long replies, large tables and
expanded work in a representative build before choosing an architectural fix. A short walkthrough could easily miss the
problem.

Keep Claude's account-risk decision separate.

#### What the user would still run into

Long conversations may still consume substantial CPU and scroll poorly. Avoiding that would require reducing work on
content outside the viewport while preserving accessibility. This is plausible in ordinary extended use and warrants a
prompt decision once measured. Codex users retain the terminal experience meanwhile.

#### Doubts

If current measurements reproduce the earlier severe slowdown, I'd prioritize fixing it before extending the view to
Codex.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I want to leave an agent working, come back between other tasks and immediately understand whether it needs me. By the
afternoon, the conversation contains long replies, tables and commands I've opened to investigate. If scrolling stutters
or the laptop runs hot, I'd care more about fixing that than getting the same view for another agent.

#### Decision

I recommend pausing the effort with no new implementation TODOs while the maintainer uses Antigravity (Farhelm) daily on
a Mac. Measure long-conversation performance in a release build at the start of that trial, and prioritize fixing it
before Codex if the slowdown persists.

#### Why

The maintainer explicitly wants the basic experience in good shape before adding another agent makes changes more
expensive. The last planned interaction has landed. This is the point to assess the whole experience.

The earlier performance measurements are concerning. Collapsing completed work substantially reduced one source of
expense, but the conversation still redraws while the agent works. Fresh measurements should include long replies, large
tables and expanded work. They need no real agent and needn't wait for weeks of daily use.

#### What the user would still run into

Long conversations may still consume substantial CPU and scroll poorly. This is plausible in ordinary extended use.
Removing it requires avoiding repeated work on unchanged or offscreen content while preserving accessibility. Codex
users retain the terminal experience meanwhile.

#### Doubts

An indefinite pause could leave a significant performance problem unresolved.

#### What changed

I stand by A. The avoidable slowdown makes early measurement important enough to insist on, but the degree of slowdown
remaining in the finished release build is precisely what the measurement should establish. If it confirms the earlier
results, I'd move directly to C.

Option: A Confidence: confident Limits: avoidable

### C, first answer

#### As the user

Every planned piece of Farhelm's own conversation view for Antigravity—turn layout, voice prompts, formatted replies,
tables, compact work groups, pinned turn times, and structured question forms—is now in place. Before building the same
view for Codex or spending weeks on speculative polish, I want to use Antigravity (Farhelm) as my daily driver on a Mac
to see how the whole experience actually feels: whether anything is awkward, whether tables pan smoothly on a trackpad,
whether live question forms work well, and whether long sessions stay snappy.

#### Decision

Pause the effort with no new TODOs so the maintainer can use Antigravity (Farhelm) as a daily driver on a Mac first and
decide from real use whether polish, long-conversation speed, or Codex support comes next. (Before or alongside that
tryout, run a quick release-build redraw measurement on a realistic long conversation with many replies, large tables,
and open work so fresh numbers are in hand when deciding.)

#### Why

This matches the maintainer's explicit 2026-12-23 decision to get the core user experience into good shape before adding
a second agent, because supporting Codex multiplies the cost of later UX changes. Starting Codex now (B) would carry any
unspotted rough edges into a second integration, and planning a polish or redraw-CPU overhaul now (C) commits to work
before real daily use shows what actually hurts. Finishing or redirecting the effort (D) is premature while Codex hasn't
been attempted and nothing in question forms argues against the direction.

The one cheap piece of evidence still missing since the 2026-12-23 council review is an optimized-build redraw
measurement of a long conversation (not just closed work groups), which needs no plan or design decision and guards
against a short tryout missing all-day CPU cost.

#### What the user would still run into

Until a redraw optimization lands, a long session with many prose replies, large Markdown tables, or an opened work
group still rebuilds the whole conversation four times a second while the agent works, which can plausibly burn CPU and
stutter scrolling in all-day use; removing it requires isolating activity ticks or caching/virtualizing offscreen rows
while keeping accessibility intact (avoidable). Codex stays in its terminal view for now (small), and Antigravity
subagents remain hidden because Antigravity doesn't report them (necessary).

#### Doubts

None.

Option: A Confidence: confident Limits: avoidable

### C, final answer

#### As the user

Every planned part of Antigravity's conversation view in Farhelm is now landed. I want to use it for real daily work on
my Mac to see how the whole experience feels—scanning work, panning tables on a trackpad, answering live questions, and
working through an afternoon-long session—before we invest in a major rendering overhaul or bring Codex into the same
view.

#### Decision

Stand by recommending Option A: pause the effort with no new implementation TODOs so the maintainer can use Antigravity
(Farhelm) as a daily driver on a Mac first and decide what comes next from real use, while taking a fresh
optimized-build redraw measurement of a realistic long conversation alongside that tryout.

#### Why

Even though all three members flagged long-conversation redraw CPU as an avoidable limit, it should not flip the
recommendation to Option C (planning a redraw fix right now). First, we still have no clean release-build measurement
after work-group folding—the alarming numbers came from debug builds on a busy machine before completed work was
folded—so planning a caching or virtualization overhaul now risks solving the wrong bottleneck or overbuilding before
knowing whether a lighter change suffices. Second, the maintainer explicitly agreed on 2026-12-23
(`2026-12-23-direct-agent-experience-next-step.md`) to pause after question forms for real daily Mac use before adding
Codex or more work. Running the benchmark needs no plan and ensures a short walkthrough cannot hide an all-day CPU
problem when the maintainer decides the next step.

#### What the user would still run into

Until measured and fixed, a long session with many prose replies, large Markdown tables, or an opened work group still
rebuilds the whole conversation four times a second while the agent works, which could plausibly burn CPU and stutter
scrolling in all-day use; removing it requires isolating activity ticks or caching/virtualizing offscreen rows while
preserving accessibility (avoidable). Codex stays in its terminal view for now (small), and Antigravity subagents remain
hidden because Antigravity doesn't report them (necessary).

#### Doubts

If daily use has no set date and fresh release measurements confirm heavy CPU burn on ordinary long conversations,
fixing redraw performance should immediately jump ahead of Codex.

#### What changed

Nothing changed: I confirm Option A with `Limits: avoidable` rather than switching to Option C. Flagging the avoidable
limit explicitly for the maintainer (who owns this reserved decision) while gathering clean release-build measurements
gives the right evidence without prematurely planning an architecture change ahead of the Mac tryout.

Option: A Confidence: confident Limits: avoidable
