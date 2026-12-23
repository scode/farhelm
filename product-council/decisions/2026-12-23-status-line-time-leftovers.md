# What is left to do about the line that shows how long an agent has been working?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-agent-pinned-turn-time
- Commit: 7ecd9055408843eec7c71d66f1251de901b2397d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

Farhelm can draw the conversation with the coding agent Antigravity itself, instead of showing the agent's own terminal
screen. While the agent works, a line above the box you type in shows what it is doing, for example
`Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7`. The first time is how long the agent has been busy with
your message. The second is how long ago the command named beside it was started, if it hasn't finished. `(+2 more)`
means that two other commands haven't finished either, and `plan 3/7` is the agent's progress through its own list of
steps. Showing both times here is new, and two questions came out of it.

**Is it all right that the text changes size in a very narrow window?** At the smallest width Farhelm allows, the line
doesn't always fit. When the agent also shows a plan, the text gets smaller while several commands are running and goes
back to full size when only one is. By calculation it goes from 14 points to about 12, and to about 11 once the first
time has grown to minutes and seconds. The choices were to leave it, to cut the command's name even shorter first, or to
leave something else out of the line instead.

**Does anything else about these times need work?** Two things may look odd. If a command had to wait for your approval,
that wait is part of its time. And when several commands are running, the line names whichever one the agent last sent
news about, so the second time can jump up or down as the line switches between them.

## As the user

I've squeezed Farhelm in beside my editor and several commands are running. The text gets slightly smaller for a while.
I might notice, but I can still read it and nothing else moves. In a window of ordinary width I never see it.

The times tell me what I came to find out: the agent is busy, I've been waiting this long, and the command it names was
started this long ago. When the second time jumps, the name beside it has normally changed too, so I can tell why. Only
two commands with the same name would leave me puzzled.

## Decision

**The changing text size (confident): leave it for now.** The maintainer is going to try out this view on a Mac, and
should watch the line while it changes. If it is distracting, the first thing to try is shortening `(+2 more)` to `+2`,
which one member had proposed. Doing that right away was turned down because nobody has seen the line change yet, and by
calculation the shorter count only surely helps during the first minute. Cutting the command's name shorter was turned
down because names become hard to tell apart and the text still shrinks after a minute. Leaving out the plan or the
count was turned down because both are more useful than slightly larger text.

So in a very narrow window, or in a somewhat wider one if you've made the text larger, the text can still shrink and
grow while the agent works. Farhelm could avoid that, but it is a small thing.

**Anything else (confident): leave the times as they are.** During the same tryout, the maintainer should also watch a
moment with several commands running, in case the jumping is more annoying than expected. Farhelm could avoid the
jumping by hiding the second time whenever several commands are running. But then you'd have no time for any of them,
just when one of them may be stuck. It could also leave the wait for your approval out of a command's time, but that
number would need explaining too. Both oddities stay, and both are small.

## Why

The size change needs a very narrow window, a plan and several running commands all at once, and the result is slightly
smaller text. The maintainer approved the order in which the line drops things when space runs out, with smaller text
last. All of this is calculated and nobody has watched it, so it isn't a good reason to change that order yet. By the
same calculation the shorter count fits comfortably in the first minute and is right at the limit after that.

For the times, the line always shows the time of the command it names, so it isn't misleading. Antigravity can announce
a command before it runs and doesn't say when it really started, so Farhelm has no better starting point.

## Where the members differed

**The changing text size.** A and C wanted to leave it from the start. B first wanted to shorten the count right away
and was unsure. The calculation that this may not be enough after a minute, and the fact that the line keeps its height,
made B confident in waiting. The best argument against waiting is B's first one: the shorter count is cheap and loses
almost nothing.

**Anything else.** All three agreed from the start. B would also have the user guide explain, the next time it is
refreshed, that the second time includes waiting for approval. A and C argue that hiding the second time would hide a
stuck command. That only holds while the line happens to name that command, so I put it more carefully above.

## Members' answers

### Q3: A, first answer

#### As the user

I've shrunk the Farhelm window to its minimum, perhaps to keep it beside an editor. The agent runs several commands at
once and has a plan. The status text gets a little smaller, then goes back. I might notice it, but I can still read what
is happening. In a normal window I never see it at the default text size.

#### Decision

Leave it. Look at it in motion during the Mac trial, and change it only if it is distracting.

#### Why

It takes the narrowest pane, a plan and several open calls together, and the result is slightly smaller text. That is
rare and harmless (principle 8). The line also follows the order the maintainer approved, where shrinking comes last.

B doesn't solve it, because the text still shrinks after the first minute, and the title gets harder to recognize.

If it does bother someone, C is the better fix, and the part to drop is `(+2 more)`. By my calculation the rest then
fits at the default size, even in turns over an hour. It would be one more step in the existing order. The price is
hiding that other calls are open, which I think is worse than slightly smaller text.

#### What the user would still run into

The text can change size during a turn in a very narrow pane, and in somewhat wider panes with enlarged text. Nothing
fundamental requires it. Removing it takes the extra step above. A typical user wouldn't run into it often or be
bothered.

#### Doubts

These sizes are calculated, and nobody has watched the line move. Repeated changes could be more distracting than they
sound.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My window is as narrow as it goes, and several commands run while a plan is showing. The status text gets slightly
smaller for a while. I can still read it, and nothing else moves.

#### Decision

Leave it, and look at it during the Mac trial. If it is distracting, shorten `(+2 more)` to `+2` before shrinking the
text.

#### Why

This takes a very narrow pane, a plan and several open calls together, and the harm is slight (principle 8).

B's abbreviation is a good idea, but it might only solve part of the problem. By my count it fits comfortably in the
first minute. After that the line is at the limit, and Farhelm reserves room for the widest time it may soon show, so
the text could still shrink. That would add a step to an order the maintainer approved without being sure that it works.

The Mac trial will show whether anyone minds, and the fix is just as easy afterwards.

#### What the user would still run into

The text can change size during a turn in a very narrow pane, or in a somewhat wider one with enlarged text. Nothing
fundamental requires it at the default size. Removing it takes the abbreviation, and perhaps leaving out the count as
well in longer turns. A typical user would rarely see it or be bothered.

#### Doubts

Nobody has measured it or seen it in motion.

#### What changed

My decision is the same, but the fix I'd reach for first is different. Shortening the count keeps the information, so it
is better than dropping it, which I suggested before. B's best argument is that the change is cheap and loses little. I
still wouldn't change an approved order based on a calculation that comes out at the limit.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I've made Farhelm narrow so I can keep my editor beside it. I'm glancing over occasionally to see whether the tests are
still running. Text getting smaller just when there's more going on makes that harder. I'd also have trouble telling two
commands apart if both were shortened to `run …`.

#### Decision

Shorten `(+2 more)` to `+2` before shrinking the text. Keep the turn time, a recognizable action, the other-call count
and plan progress, with smaller text as a last resort.

#### Why

The current layout spends quite a few characters explaining a count whose meaning is reasonably clear from its position.
For example, `⠹ (1m 38s) · run car… +2 · plan 3/7` carries the useful information in considerably less space.

I'd try that before cutting the title back to five characters or removing information altogether. It would require a
small amendment to the approved shortening order. The existing width measurement can decide when to use the compact
form, retaining the full wording for screen readers.

#### What the user would still run into

Very long times, large counts and enlarged text can still exhaust the available space. Keeping everything readable at
the requested size in those cases would require dropping information or allowing another line.

The abbreviated count is slightly less explicit. Someone encountering it for the first time might need to open the work
to understand it.

#### Doubts

I haven't seen the transitions in motion or measured the compact version with Farhelm's font. If it barely changes how
often the text shrinks, another variation may be more trouble than it's worth.

Option: other Confidence: unsure Limits: small

### Q3: B, final answer

#### As the user

I've squeezed Farhelm beside my editor. I glance over to see what the agent is doing and notice the text getting smaller
as more commands start. I'd prefer a consistent size, especially since I deliberately chose a readable text size. I'd
also like to know how many other calls are open.

#### Decision

Leave the current sizing in place for now. Watch the narrow line during the Mac trial, and try shortening `(+2 more)` to
`+2` before shrinking if the changes are distracting.

#### Why

The abbreviation saves seven characters without losing the count. That's a better candidate than dropping the count,
hiding the plan or cutting an action down to `run …`.

But we now know that even this abbreviation may leave the text changing size after the first minute. The existing line
has a fixed height, so the change doesn't move the conversation or editor. It also takes several conditions together to
produce the reported effect at the default size.

I'd want to see whether the proposed change appreciably improves readability before amending the maintainer's approved
order.

#### What the user would still run into

In a very narrow pane with a plan and several open calls, the text may shrink and grow repeatedly. Enlarged text can
encounter the same issue at wider widths.

Abbreviating the count would reduce the problem. Eliminating it completely would require sacrificing information or
allowing more room. I expect the current tradeoff to be tolerable for most users.

#### Doubts

Repeated changes could be considerably more noticeable in motion than the calculated sizes suggest.

#### What changed

The chair's calculation narrows the likely benefit of my proposal. Combined with C's point about fixed height, that
makes me favor observing the actual problem before changing the approved behavior.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I've squeezed my Farhelm pane down to its narrowest width (320 px), and the agent is mid-turn with a plan and several
tool calls running at once. The status line above the prompt shrinks slightly (from 14 pt to about 12 or 11 pt) while
multiple calls are open, then returns to full size when only one call is open or when the agent thinks. The line stays
the same height, so nothing above or below jumps, and I can still read the turn time, the start of the command, the
count of other calls, and my plan progress. In any ordinary pane width, nothing changes size at all.

#### Decision

Leave the narrow-pane sizing behavior as it is.

#### Why

At 14 pt, shrinking only occurs in panes roughly 320–375 px wide when both a plan and multiple open calls appear
together, and the fixed row height prevents vertical jitter. Option B (cutting titles to 5 characters) makes truncated
actions nearly unreadable (`read…`, `run …`) and still drops to ~12 pt once a turn passes a minute. Option C (dropping
plan progress or `(+N more)` instead of shrinking) hides useful context—causing plan progress to vanish whenever
parallel calls open—and still can't avoid shrinking at larger text sizes or hour-long turns. Keeping the maintainer's
approved drop order avoids inventing a new fallback hierarchy on calculated sizes before anyone has seen it in motion.

#### What the user would still run into

- In a very narrow pane (~320–375 px) with a plan active, the status line's font size dips to ~12/11 pt while several
  tool calls are open and returns to 14 pt otherwise. Nothing fundamental prevents keeping 14 pt by abbreviating or
  dropping `(+N more)` or `plan n/m`, but the pane width and condition are narrow, nothing shifts vertically, and live
  use can easily revisit it if it proves distracting.

#### Doubts

The size changes are calculated rather than observed in motion; if the Mac trial finds the font dip visually
distracting, abbreviating `(+2 more)` to `(+2)` in narrow panes would recover most of the space without dropping
information.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I've narrowed Farhelm to its 320 px minimum pane width while the agent runs multiple commands with a plan active. The
status line dips from 14 pt to about 12 or 11 pt while several calls are open and returns to 14 pt when one is open or
when the agent thinks. The row keeps a fixed height so nothing jumps vertically, every detail stays legible, and in any
ordinary pane width nothing changes size at all.

#### Decision

Leave the narrow-pane sizing behavior as it is, and revisit only if watching it in motion during the Mac trial proves
distracting.

#### Why

Member B's `+2` abbreviation saves 7 characters and avoids shrinking during the first minute at 320 px, but after the
first minute the line (`⠴ (59m 59s) · ` + 8 action chars + ` +2` + ` · plan 3/7` = 36 chars against ~36 cells of room)
sits right on the pixel boundary and still shrinks for two-digit plans, hour-long turns, or enlarged text. Bare `+2`
next to a truncated command (`run car… +2 · plan 3/7`) is also less self-explanatory than `(+2 more)` and could be
misread as part of the command.

Amending the maintainer's approved drop order on unmeasured calculations—for an edge case requiring a 320–375 px pane, a
plan, and parallel calls at once—isn't justified before anyone has watched it move (principle 8). Option B (5-character
titles) still shrinks after a minute while making actions unreadable.

#### What the user would still run into

- At 320–375 px with a plan active, the line's text can dip to ~12/11 pt while multiple calls are open and return to 14
  pt otherwise (with fixed row height). Nothing fundamental requires it—adding a compact count or dropping
  `(+N more)`/`plan` would avoid it at 14 pt—but the condition is narrow and causes no vertical jump.

#### Doubts

Nobody has watched the transitions in motion; if repeated size shifts prove distracting in the Mac trial, abbreviating
`(+2 more)` or dropping it is an easy follow-up.

#### What changed

Nothing changed my vote. Member B's strongest point is that `+2` saves 7 characters and removes shrinking in the first
minute, but the chair's check confirms it sits right at the limit after minute one, nobody has watched it in motion,
bare `+2` is ambiguous beside a cut command, and changing the maintainer's approved fallback order before the trial is
premature.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I glance at the line above the prompt and see `Working (1m 38s) · run cargo test (38s)`. I know the agent is busy, how
long I've waited, and whether one command is dragging. That is what I came for. With several commands running, the
second time sometimes jumps, but the name beside it changes too, so I can tell why.

#### Decision

Nothing more needs to happen. The Mac trial should include a turn with several calls running at once.

#### Why

The line answers the question I have when I come back. The time always belongs to the call named beside it, so it isn't
misleading. Holding the old time or choosing a different call to steady it would make the line less true.

Hiding the call's time while several are open would stop the jumping. It would also hide a stuck command just when
others run beside it, which is when I need it.

#### What the user would still run into

- The call's time jumps when the line switches to another call. This isn't fundamental, since the line could stay on one
  call, but it would then describe older activity. It is small.
- A command I left waiting for approval shows that wait in its time. Farhelm could subtract the wait, but the time would
  then need explaining. It is small, since I know I kept it waiting.
- Times disappear after lost output. This is necessary, because Farhelm can't know what it missed.
- Opened calls write `1:05` where this line writes `1m 5s`. It is small, and the maintainer chose it.

#### Doubts

Nobody has watched it in a real turn with many calls at once. If the jumping is distracting there, it is easy to
revisit.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I approve a command after leaving it waiting while I had lunch. Immediately afterwards it shows half an hour beside its
name. I might initially think it has been executing that whole time. When several commands are open, I'd also notice if
the time suddenly went backwards beside what looks like the same command.

#### Decision

Keep the current timing and selection behavior. Explain that the second clock measures how long the call has been open,
including approval waits, when refreshing the Antigravity guide.

#### Why

The turn clock answers how long I've been waiting overall. The second clock helps me spot a particular operation that's
taking a while. Both remain useful when calls overlap.

Antigravity can announce a call before execution. Farhelm doesn't have a reliable execution start to substitute.
Subtracting the approval wait would still leave a number that could be mistaken for execution time.

The latest report is a sensible way to pick the current action. Suppressing its time whenever other calls are open would
remove useful information precisely during busy turns. The individual calls retain their own times inside the work row.

#### What the user would still run into

Two identically titled calls can exchange places without any visible indication except the changing time. Adding
identifiers could distinguish them, at the expense of space and another piece of information to interpret.

A call carried into another turn can be older than that turn. Missing observations can leave clocks absent. Both follow
from what actually happened or what Farhelm knows.

#### Doubts

If identical-looking calls alternate frequently in real sessions, the apparent clock resets could be more distracting
than I expect. That's worth watching in the walkthrough.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

While the agent works, I glance just above the prompt and immediately see
`Working (1m 38s) · run cargo test (38s) (+2 more) · plan 3/7`. I can tell at once how long the turn has been running
and whether the current command is stuck, without scanning to the far right or opening the work row. When an approval
pops up, the line switches to `Waiting for your answer · turn 1m 42s`, clearly separating turn time from how long the
prompt has waited.

#### Decision

Do nothing more on the pinned turn and tool times right now; judge the live feel of parallel tool timers during the
upcoming Mac walkthrough.

#### Why

The line matches every approved frame, keeps the single one-second ticker clean across hidden and disconnected states,
and exposes readable labels to assistive technology without announcing ticks. The one behavior that can't be judged from
screenshots—the tool timer jumping up or down as parallel calls report updates—was explicitly chosen over hiding it so a
hung command stays visible; deciding whether to hide it when other calls are open belongs to live use.

#### What the user would still run into

- A tool's time includes time spent waiting for approval, and lost output hides both times. Both are fundamental:
  Antigravity doesn't report a separate post-approval start time, and lost output makes elapsed time unknowable.
- With several tools open, the tool timer follows whichever call reported last and can jump up or down (and a tool
  carried from an earlier turn can exceed the turn's time). Removing this would mean hiding tool time whenever other
  calls are open, trading away hung-command visibility.
- At a narrow slice of pane widths for commands running over a minute, `Working` is dropped alongside the tool time even
  when `Working` alone would fit (`ActivityParts::fit` doesn't check keeping `Working` without the tool time). Fixing it
  is trivial, but the spinner and turn time already read clearly.
- Time formatting differs from drawers (`1:05`) and settled work (`1m 03s`), as approved.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

Agreed:

> I agree because this is one of those things where you have an unreasonably small screen, and there are certain
> suboptimal UI behaviors with sizing jiggling around. But this is not an expected use case for any normal user. This is
> just completely outside of reasonable bounds for us to spend a lot of complexity or anything supporting extreme window
> sizes.
