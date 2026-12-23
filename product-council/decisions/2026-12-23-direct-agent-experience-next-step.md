# What should come next in making Farhelm's own view of an agent's conversation easy to follow?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of the effort direct-agent-experience
- Commit: 7ecd9055408843eec7c71d66f1251de901b2397d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

Farhelm can draw the conversation with a coding agent itself, instead of showing the agent's own terminal screen. This
works for the agent Antigravity today, and the agent Codex is meant to get the same view later. The maintainer, who
decides what goes into Farhelm, is having this view improved step by step. When you come back to a session, you should
see at once what the agent is doing, whether it needs you and how long you've been waiting.

Two steps were just finished. The commands, file reads and edits an agent makes are now collapsed into one row that you
can open, and the line above the box you type in shows how long the agent has been busy. One more step is planned but
not finished: letting the agent ask you multiple-choice questions, which this view doesn't support yet. After that the
maintainer wants to try everything together on a Mac before more is planned.

There is also a known problem. While the agent works, Farhelm redraws the whole conversation four times a second. When
that was last measured, a long conversation kept most of a processor core busy, which can also make scrolling stutter.
Collapsing the agent's work has made redrawing cheaper since, but nobody has measured by how much for a whole
conversation.

The choices were:

- do the planned step and the tryout, and decide after that;
- also plan a fix for the redrawing now;
- also start planning the same view for Codex now;
- stop after the planned step for the time being, without a tryout;
- call the whole improvement finished;
- change direction.

## As the user

I'd like the agent to be able to ask me something properly, because that is the biggest thing still missing. I also keep
a session open all day, and by the afternoon it holds many long answers and tables. If the app gets sluggish whenever
the agent works, that would bother me too, and more than any missing polish.

## Decision

This is a recommendation for the maintainer. Do the planned step, then the tryout on a Mac, and decide after that what
comes next. Don't plan the fix for the redrawing or the view for Codex before the tryout. But measure before the tryout
how much a long conversation really costs, so that the maintainer has a current number when they decide. The members
didn't fully agree on when to measure. Two would do it now, and one would do it as soon as the planned step is finished.

Until there is a fix, a long conversation can keep the processor busy and scroll badly while the agent works. Farhelm
could avoid that, and it isn't a small thing, because someone who works in one session all day could well run into it.
All three members agree on the recommendation, but because it leaves this problem in place for now, it counts as
tentative and not as settled. Codex keeps its own terminal screen for now, which is a small thing.

Planning the fix right away was turned down for two reasons. The planned step changes the same part of Farhelm, so a fix
designed now might not fit any more. And the maintainer has already decided to do the tryout first. Starting on Codex
was turned down for that second reason too, and because the tryout may still change the view that Codex would get.

## Why

Supporting the agent's questions closes the largest gap left. The tryout then shows how the parts feel together, which
decides whether polish, speed or Codex matters most. Starting on Codex earlier could carry rough edges into a second
agent.

The measurement is different from the fix. It needs no design decision, no real agent and nobody's attention, and a
short tryout could easily miss a problem that only shows up in a long conversation. Collapsing took finished work out of
the redrawing almost completely, but long answers, large tables and opened work are still redrawn every time. The old
numbers came from builds with extra checks switched on, and some from a busy machine, so the real cost may be lower.

## Where the members differed

A first wanted to plan the fix now if a new measurement showed that it is still slow, and was unsure. It moved because
the maintainer had already put the tryout first and because the fix would be planned against a view that is about to
change. B first wanted to measure right after the tryout and moved to measuring now. C wanted to measure after the
tryout and moved to measuring right after the planned step, so that the numbers describe the view being tried.

The script reported different options for B and the others, because B picked "other". Its decision is the same as
theirs, so I counted all three as agreeing. The best argument against the decision is that the tryout has no date, so a
real slowdown could stay for a long time.

## Members' answers

### A, first answer

#### As the user

I keep a session open all day. By the afternoon it holds many long answers and a few tables. While the agent works, my
laptop gets warm and scrolling stutters. I'd care about that more than about another refinement of the view. I'd also
want to answer the agent's questions, which is already queued.

#### Decision

Let the questions part land, then do the Mac trial before any Codex work. Meanwhile, measure a realistic long
conversation now, and plan a fix if it is still slow.

#### Why

Folding helped with finished work only. Answers stay visible, and they are still redrawn four times a second. In the
earlier rough measurements, about 2,000 lines of plain text took 0.27 seconds per redraw. At four redraws a second that
is more than a whole core. A long day could plausibly reach that, and tables cost about three times as much.

Being light is a core promise (principle 2). This problem doesn't depend on how the trial turns out, and Codex would
inherit it. Measuring first is cheap and could show that a small fix is enough. A fix should wait until the questions
part lands, since both change the same view.

Codex should wait, because the trial may change the view it would share. Grouping subagent calls isn't worth doing now
that they are folded away.

#### What the user would still run into

- Codex in this view comes later. Nothing fundamental requires that, but Codex still works in its terminal, so it is
  small.
- Antigravity's running subagents stay invisible. This is necessary, because Antigravity doesn't report them.

#### Doubts

The old measurements were rough, taken on a busy machine with debug checks on, so the real cost may be much lower. The
maintainer earlier chose to do the trial before planning this, and A plus a measurement would be nearly the same.

Option: B Confidence: unsure Limits: small

### A, final answer

#### As the user

I keep one session open all day, and it fills with long answers and tables. If the app then gets sluggish whenever the
agent works, I'd notice. I'd also want to answer the agent's questions, which I can't do today.

#### Decision

Land the questions part, then do the Mac trial, then decide what comes next. Measure the redraw cost of a long
conversation now, so that the result is ready for the trial. Don't plan a fix before the trial.

#### Why

The measurement needs no design decision, no real agent and nobody's attention. Doing it now means the maintainer
chooses the next step with a current number. A short trial could easily miss the problem.

The fix is different. It changes the same view as the questions part, so it would have to wait for that anyway. The
maintainer also decided on 2026-12-22 that the trial comes before planning it. If the new numbers are bad, they should
go to the maintainer at once, who can change that order.

The measurement should cover what folding didn't help: many long answers, large tables, and opened work.

#### What the user would still run into

- A long conversation may use a lot of processor time and scroll badly until a fix lands. Nothing fundamental requires
  it. Removing it takes a change to how the conversation is redrawn. Someone who works in one session all day could
  plausibly run into it and be bothered.
- Codex stays in its terminal for now. This is small.

#### Doubts

The old numbers may overstate the cost. The trial has no date, so a real problem could wait a long time.

#### What changed

I moved from B to A. The maintainer had already put the trial before planning a fix, and C is right that such a plan
would target a view that is about to change. I still want the measurement now. B's reason for doing it right after the
trial would hold only if it needed the finished view, and a second run later is cheap. I also now call the redraw cost
avoidable, because my own example describes an ordinary long day.

Option: A Confidence: confident Limits: avoidable

### B, first answer

#### As the user

I switch between sessions while agents work. When I return, the first thing I need to know is whether someone is waiting
for me. I want to answer immediately, check a failure if necessary and get back to my own work. I'd also notice if
scrolling through yesterday's answers made today's conversation sluggish.

#### Decision

Finish the queued question support, then have the maintainer try the whole experience in a real Antigravity session on a
Mac before planning Codex. Include a long conversation in that walkthrough and remeasure redraw cost immediately
afterwards.

#### Why

Questions close the biggest remaining functional gap. The walkthrough can then establish whether returning to a waiting
session, answering, inspecting work and resuming feels coherent. Include parallel calls, a failed command, a draft,
dictation, reconnecting and panning a table.

The maintainer explicitly put this trial before planning redraw work or Codex. The new speed comparison strengthens the
case for revisiting the measurements first. It establishes a substantial improvement for hundreds of closed calls, but
says little about hundreds of visible replies, opened work or tables scrolled out of view. The renderer still visits
those rows.

I'd defer extra grouping inside open work unless repeated calls actually impede inspection.

#### What the user would still run into

Long conversations may still consume substantial CPU or stutter in the meantime. If fresh measurements confirm that,
isolate activity updates from unchanged conversation rendering and avoid repeatedly constructing offscreen content while
preserving accessibility.

Codex users keep their existing terminal interface during the trial.

#### Doubts

A short walkthrough could easily miss the performance problem. I wouldn't let a smooth trial replace the measurement.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I leave Farhelm open while working through a long investigation. By afternoon, the conversation includes pages of
explanations and several tables. If the app becomes sluggish whenever the agent works, I'd want that addressed even if
the new conversation layout otherwise feels excellent.

#### Decision

Measure long-conversation performance now while the questions work continues. Let questions land, then hold the combined
Mac trial before planning a redraw fix or Codex support.

#### Why

The existing speed comparison establishes a substantial improvement for closed work. It tells us little about long
replies, tables or opened work. Those remain part of every redraw.

A repeatable measurement with synthetic conversations can distinguish these costs without waiting for real agent access.
Use representative mixtures of replies, tables and closed and opened work. Measure steady activity and scrolling, with
an optimized build under controlled load. Repeat the relevant cases after questions land.

The maintainer explicitly wanted the walkthrough before planning performance work. Respect that order. Measuring now
supplies evidence for that decision without committing to a design while the same view is changing.

#### What the user would still run into

A long conversation could still consume substantial CPU and make scrolling stutter before a fix lands. This is
avoidable. Separating activity updates from conversation rendering and avoiding repeated work for offscreen content
could address it, while preserving keyboard and screen-reader access.

Codex remains available through its terminal interface. Antigravity still lacks reliable live subagent information.

#### Doubts

The old measurements may overstate typical costs. That's a reason to measure again.

#### What changed

A persuaded me that measurement needn't wait for the walkthrough. C's concern about planning against a changing view
still stands. The two decisions can be separated, and the trial has no scheduled date.

Option: other Confidence: confident Limits: avoidable

### C, first answer

#### As the user

I've been trying the Farhelm interface for Antigravity. Folding routine work and pinning the turn and tool times made
turns much easier to scan, and the one glaring hole left before I can rely on it in a real session is answering the
agent's multiple-choice questions inside Farhelm. Once that lands, I want to sit down in real sessions on my Mac and see
how everything feels together—dictation, trackpad table panning, live work opening, parallel tool timers, questions, and
responsiveness—before we invest in a big rewrite or bring Codex into the same view.

#### Decision

Let only the already-queued questions plan land, then run the maintainer's combined Mac walkthrough and decide from that
whether redraw performance, polish tweaks, or Codex comes next.

#### Why

The questions plan is large and changes the same direct-agent view and transcript code (`view.rs`, `transcript.rs`) that
a redraw-architecture overhaul would refactor; planning redraw work now (Option B) plans against a moving target and
before we've measured real sessions with work groups folded (which already cut 400 closed tool calls from 520 ms to 0.9
ms per redraw). Planning Codex before the Mac trial (Option C) violates the effort's explicit gate and risks carrying
rough edges into a second harness. Pausing with no trial or finishing now (Options D and E) abandons Codex and leaves
redraw cost unresolved.

#### What the user would still run into

- Until a redraw fix lands, a long session with large Markdown tables (~129 ms per redraw at 200 rows), lots of prose
  replies, or an opened large work group still rebuilds the whole conversation four times a second while the agent
  works, which can burn CPU and stutter scrolling. Nothing fundamental requires this—isolating spinner ticks or
  caching/virtualizing offscreen rows while keeping accessibility intact would remove it—and a user in a long session
  with tables or open work could plausibly hit it before the post-trial work lands.
- Codex remains terminal-only, and repeated subagent calls stay ungrouped inside opened work until decided after the
  trial.

#### Doubts

If the maintainer wants to avoid any risk of sluggish scrolling or hot fans on large tables during the Mac trial itself,
Option B (measuring and fixing redraw CPU right after the questions plan) is a reasonable alternative.

Option: A Confidence: confident Limits: avoidable

### C, final answer

#### As the user

The one missing feature before I can rely on Antigravity in Farhelm is answering its multiple-choice questions. Once
that lands, I want to try the whole experience on my Mac—including a long session with tables and open work—and have
real release-build CPU numbers in hand so we know whether long-conversation redraws actually stutter before choosing
between a performance refactor, polish tweaks, or bringing Codex into this view.

#### Decision

Continue with only the queued questions plan, do not plan a redraw fix before the Mac trial, and run a clean
release-build measurement of a realistic long conversation right after the questions plan lands so the maintainer has
both live feel and fresh numbers at the trial to decide what comes next.

#### Why

The maintainer already chose on 2026-12-22 to run the Mac trial before planning redraw work or Codex. Planning a redraw
architecture refactor now (Option B) plans against a moving target while the large questions plan is about to modify the
same `view.rs` and `transcript.rs`, and before the trial reveals whether layout or interaction tweaks are needed first.

At the same time, Member A and Member B are right that a short walkthrough can miss all-day session cost, and the old
numbers were taken with debug checks on, on a busy machine, and before work folding. Measuring needs no design decision
and no real agent; running it cleanly right after the questions plan lands gives accurate numbers for the exact view
being trialed without delaying the trial or prematurely committing to a refactor plan.

#### What the user would still run into

- Yes, redraw cost remains an avoidable limit of deferring any fix until after the trial: the view still rebuilds every
  row in the conversation four times a second while the agent works, so a long session with large tables, many prose
  replies, or an opened large work group can plausibly burn CPU and stutter scrolling. Removing it requires isolating
  spinner ticks or caching/virtualizing offscreen rows while keeping accessibility intact.
- Codex stays in its terminal interface, and repeated subagent calls remain ungrouped inside opened work until decided
  after the trial.

#### Doubts

If the post-questions release measurement shows severe CPU burn even on modest conversations, a redraw fix should
immediately become the top post-trial priority ahead of Codex.

#### What changed

My option (`A`) and limits (`avoidable`) didn't change, but Member A's and Member B's points sharpened the timing of the
measurement: rather than waiting until after the trial to even benchmark (when a short trial could miss long-session
stutter), measure a realistic long conversation in a clean release build right after the questions plan lands—giving the
maintainer real numbers at the trial while still holding off on planning any redraw fix until the trial settles
priorities.

Option: A Confidence: confident Limits: avoidable

## Maintainer review

Agreed:

> This is a little bit vague, but basically, I just gut-feel agree that it's a good place to stop (because I want to get
> the basic user experience to a sufficiently good, reasonable state before starting to add additional agents being
> supported, which likely costs or adds costs to future changes to the user experience as well).
