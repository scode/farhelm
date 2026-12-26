# How much terminal output should Restart and resizing preserve?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `restart-drops-last-printed-screen.md`, `narrowing-window-deletes-old-history.md`,
  `resize-cuts-ended-agents-screen.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-26

## The question

How much terminal output should Restart and resizing preserve? Full-screen frames on Restart already have an explicit
exception. This concerns ordinary output on Restart and displays lost to resizing.

## As the user

Restart discards the last page of ordinary output. A temporary resize can permanently remove older rows or clip the last
full-screen display.

## Decision

Keep the final ordinary page on Restart. Preserve an ended full-screen display for scrolling. Keep history through
ordinary width changes within a fixed memory budget and explain trimming when the budget runs out.

## Why

A resize should not remove work when no new output arrived. Extremely wide or full histories can still exceed the bound,
and Restart can still discard full-screen frames.

## Where the members differed

Two initially preferred warning on eviction. All ultimately favored bounded preservation. One remained uncertain about
the cost of changing terminal history.

## Members' answers

### A, first answer

#### As the user

An agent prints an error and stops. I press Restart, then scroll up to copy the error. Everything older is there, but
that last page is missing. I'd notice and be annoyed, because it's the page I wanted.

A full-screen agent crashes and I enlarge the text to read its last screen. The ends of the lines are cut off for good.
That's rarer but equally baffling, since I was only trying to read.

If I narrow a window and lose the oldest part of a very long history, I'd probably never notice. If I did scroll that
far, I'd want to know why it stops.

#### Decision

Restart keeps the last page of ordinary output in the scrollback. A crashed full-screen agent's last screen stays intact
at any window or text size, and I scroll to see all of it. History stays limited, and when narrowing removes old lines,
a note at the top says so.

#### Why

The first two destroy what the user is looking at, through an ordinary action. Restart already keeps older output, so
losing only the newest page makes no sense. The stated reason for dropping a last screen covers full-screen programs and
pictures painted onto the new screen. Neither applies to printed lines moved into history.

History needs some limit to keep memory in check. Preserving it across widths means changing the third-party terminal
code, for lines that new output would soon push out anyway.

#### What the user would still run into

- Narrowing briefly can still remove the oldest history. A limit is necessary, but losing lines to a brief resize isn't.
  Option B would remove that. It takes thousands of lines plus scrolling to the very top, so few would be bothered.
- Restart still drops a full-screen agent's last screen. This is already accepted, and it can be read and copied first.
- Some agents' input box or status line may appear in the history. Harmless.

#### Doubts

I couldn't confirm which agents print into the ordinary terminal, so I don't know how common the first case is. The note
needs its own wording: the existing "could not be recovered" would sound like a fault.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I restart an agent and the error it just printed is missing from the scrollback. Or I enlarge a crashed agent's last
screen to read it, and the line ends are gone for good.

Or I narrow a window beside a long build log, widen it again, and the first error is gone. The build has finished, so
nothing else was going to push it out. A note wouldn't bring it back.

#### Decision

- Restart keeps the last page of ordinary output in the scrollback.
- A crashed full-screen agent's last screen stays whole, and I scroll to see all of it.
- A narrower terminal keeps more rows, within today's memory budget, so ordinary narrowing and widening doesn't shorten
  history. A note appears only when lines were actually removed.

#### Why

The minimum isn't a new kind of history. Today's limit is 12,000 rows at any width, though narrow rows use less memory.
Letting the limit follow the width gives about 30,000 rows at 80 columns, for the same memory as 12,000 at 200.

I checked C's objections in the source. The row limit can already be changed on a live terminal without patching the
third-party code. Saved snapshots are bounded by total size, which this fits. The app accepts up to 100,000 rows and
already reloads history after a resize. Snapshots and the app would need to use the new limit.

**Cost limit:** no increase to the memory budget and no third-party patch. If it needs either, ship the other two fixes
with the note.

#### What the user would still run into

- New output eventually replaces old history. Necessary, since memory is finite.
- A nearly full history can still lose its oldest lines, mainly when most lines are slightly too long for the new width
  or the window was very wide. More memory would avoid it. It takes thousands of such lines, so few would notice, and
  the note says so.
- Restart still drops a full-screen agent's last screen, as already accepted.

#### Doubts

I read the code but built and measured nothing. Reloading more rows after a resize could feel slower.

#### What changed

I kept B but correct my last answer, which suggested narrowing from up to 200 columns was safe. Lines slightly too long
for the new width waste space when they wrap, so some loss remains. B's point about finished commands strengthens the
case: those lines weren't about to disappear anyway. C's cost argument applies to rebuilding history around whole lines,
which this avoids.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

An agent prints an error and exits. I restart it, then scroll up to copy the error into my next prompt. The older output
is there but the error has vanished. In another session I make the text bigger to read a long log. I’d be surprised if
that permanently shortened the log, especially in tabs I wasn’t looking at.

#### Decision

Keep ordinary printed output through Restart, including the last screenful. Preserve history across changes in width
within a fixed memory budget, and let me scroll and copy an ended full-screen display at its original size.

#### Why

Changing how I read existing output shouldn’t change how much of it I have. A notice after narrowing tells me about a
loss I had no reason to anticipate and can’t undo.

The current limit counts wrapped screen rows. A full 160-column history of long lines can lose roughly half its contents
on a single resize to 80 columns. That’s quite different from the previously accepted case requiring hundreds of
thousands of resizes.

Keeping history independently of its wrapping costs more, but addresses the cause across tabs, text sizes and
reconnects. Restart can put ordinary output above a blank new terminal without making the old screen look live.

#### What the user would still run into

New output eventually displaces old history. Keep the limit clear and flag exceptional trimming. A smaller window
requires scrolling around a frozen full-screen display because the exited program can no longer redraw it. Restart
retains its existing exception for that display.

#### Doubts

The cost of preserving history across widths while keeping many terminals responsive is uncertain. I’d favor bounded
retention over raising every terminal’s memory allowance.

Option: B Confidence: confident Limits: necessary

### B, final answer

#### As the user

I narrow a window to compare a finished build log with my source. When I widen it again, I expect the same log. A
warning that the first error disappeared would explain the problem without helping me finish the job.

#### Decision

Keep the last ordinary screen in history through Restart and keep an ended full-screen display intact and scrollable.
Preserve existing history across ordinary width changes within a fixed memory budget. Explain any actual trimming caused
by reaching that budget.

#### Why

A's proposal makes a bounded improvement worth pursuing. Narrower rows generally leave room for more rows. But matching
the total cell count doesn't guarantee preservation. Twelve thousand separate 161-character lines fit at 200 columns. At
160 they need 24,000 rows, well beyond the 15,000 that the same cell allowance buys. Partly filled rows matter.

The minimum is to preserve what fits, including in hidden tabs, without increasing every terminal's memory budget or
making replay sluggish. I wouldn't require a second complete history representation or an extensive terminal rewrite
solely to eliminate exceptional trimming.

#### What the user would still run into

Very long histories can still shrink when wrapping leaves too much unused space. More compact storage could prevent
that. It requires enough retained output to exhaust the expanded allowance, so I expect few users to encounter it.
Restart retains the existing exception for full-screen displays.

#### Doubts

I don't know how much ordinary resizing the expanded allowance would cover in practice.

#### What changed

A convinced me that preserving substantially more history may be cheaper than C assumed. C convinced me to draw a cost
limit. I'd accept a notice where the bounded approach genuinely runs out of room, rather than retaining today's fixed
row count.

Option: B Confidence: unsure Limits: small

### C, first answer

#### As the user

An agent printing normal terminal output finishes or errors on the last screen; I press Restart, scroll up to check that
error, and the whole final page is gone. Or a full-screen agent crashes and I increase text size or narrow the window to
read it, permanently cutting off the right side. Or I briefly narrow the window, widen it back, and my oldest terminal
history quietly vanished. I expect Restart and resizing not to silently destroy what I was reading.

#### Decision

Carry ordinary terminal screen rows into scrollback on Restart (leaving the new live screen blank), freeze an ended
full-screen agent's last screen at its size so it scrolls instead of cropping, and clarify that history is counted in
screen rows while flagging when narrowing evicts old rows.

#### Why

The final printed screen before Restart and a killed full-screen agent's last frame are often the exact output the user
came back to inspect. Pushing nonblank primary-screen rows into Restart's history is a small change in `paint_history`
and keeps the live screen blank. Freezing an exited alternate screen stops destructive cropping while keeping ended
screens viewable. By contrast, Option B's logical-line history requires invasive patches to vendored
`alacritty_terminal`'s fixed-row `Grid`, reworking stream line numbering, and re-proving the 80/190 MiB hostile-output
memory budget—disproportionate for the oldest end of a bounded 12,000-row scrollback.

#### What the user would still run into

- **Brief narrowing trims oldest history:** Narrowing a full terminal—including hidden tabs on text-size changes—still
  drops oldest wrapped rows past 12,000, now with a notice. Avoidable via Option B's logical-line memory-capped buffer,
  but small: typical users run full-screen or chat agents and rarely scroll 6,000+ lines back in a transiently narrowed
  shell.
- **Full-screen frames on Restart, and memory/snapshot caps:** Still dropped or trimmed oldest-first. Necessary to avoid
  fake live frames and bound memory.

#### Doubts

Adding horizontal scrolling and selection for a frozen oversized terminal grid could prove costlier than expected;
freezing and clipping until widened or zoomed back is a simpler fallback if needed.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

An agent prints an error into the ordinary terminal and stops; I press Restart and scroll up to copy it, and that final
page is gone. Or a full-screen agent crashes and I enlarge the text to read it, permanently chopping off the ends of
lines. Or I briefly narrow the window—or enlarge text size across all my tabs—and a completed long build log silently
loses its opening lines, which a post-hoc warning cannot bring back.

#### Decision

- Carry ordinary terminal screen rows into scrollback on Restart, keeping the new live screen blank.
- Freeze an ended full-screen agent's last screen at its size so it scrolls instead of cropping.
- Preserve history across ordinary width changes within the terminal's existing memory budget, and show a calm note at
  the top if extreme narrowing still trims old rows.

#### Why

A warning alone arrives after an irreversible loss triggered merely by reading or zooming, including in quiet or hidden
tabs whose output won't soon be displaced. Checking the code confirms Member A's cheaper path:
`Emulator::set_scrollback` already adjusts `alacritty_terminal`'s history limit at runtime (even in alternate screen)
with zero patches to the vendored crate, `GRID_MAX_HISTORY_CAP` is already 100,000, and the client allocates history
lazily.

Minimum required: scale the row limit inversely with width inside the existing ~2.4M-cell grid budget (12,000-row floor,
capped around 60,000–100,000 rows to bound per-row overhead), raising before shrinking and lowering after widening,
updating snapshot restore and attach `history_cap`, plus the Restart (`paint_history`) and ended-screen fixes.

**Cost limit:** If narrow-width row counts breach the 80/190 MiB hostile-output memory budget, noticeably slow resize
resends, or require patching `vendor/alacritty_terminal`, fall back to Option A (fixed 12,000 rows with the non-fault
trimming note) alongside the Restart and ended-screen fixes.

#### What the user would still run into

- **Extreme widths or narrow row/snapshot caps:** Narrowing a full history from well over 200 columns, or below the
  narrow row ceiling, can still trim oldest rows, now with a calm non-fault note. Avoidable with more memory; small.
- **Widening after narrow output:** Extra rows accumulated past 12,000 while narrow trim when widened again (today they
  were never kept). Small.
- **Finite history and Restart's full-screen exception:** New output still displaces old history, and Restart still
  drops a full-screen frame. Necessary.

#### Doubts

Narrow-width resend latency and hostile-output memory behavior with higher row counts need measurement; horizontal
scrolling on a frozen oversized grid also has a simpler clip-until-widened fallback if needed.

#### What changed

Moved from Option A to Option B (`confident`, `small`). My Round 2 objection rested on thinking logical-width
preservation required deeply patching vendored `alacritty_terminal`. Verifying Member A's claim in `emulator.rs`,
`grid_stream.rs`, and `farhelm-grid-model` confirmed cell-budgeted dynamic row limits work without vendored patches
inside the existing memory budget, with a clear fallback if measured costs exceed it.

Option: B Confidence: confident Limits: small

## Maintainer review

The maintainer disagreed with keeping the last page on Restart and chose to discard that finding alone.

> I'm not saying there is no agent that doesn't use full-screen mode. I'm saying, even if an agent doesn't use
> full-screen mode, obviously, when it resumes a conversation, it needs to resume the actual reasonable conversation
> visually (even if it's not doing so using full-screen mode).

The agent is responsible for redisplaying its conversation. No practical problem was demonstrated from losing a
transient diagnostic that the agent doesn't repeat.

The maintainer agreed with both resize recommendations and gave no further reason. Limit history by stored size so that
wrapping alone cannot evict text. Say when new output exceeds the budget. Preserve the final screen of a crashed
full-screen program so it remains readable at any window size.
