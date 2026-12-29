# Should Farhelm apply its 1-million-character cap on extra resize scrollback while a terminal is running?

- Outcome: confident
- Reserved: yes, extreme repeated resize-and-redraw cycles without scrolling can drop older scrollback lines
- Asked by: triage of trailing-repeated-primary-screen-redraws-across.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Normally Farhelm keeps up to 2.4 million characters of terminal scrollback. To keep narrowing a window from discarding
history, Farhelm temporarily allows lines pushed into scrollback by resizing to go beyond that 2.4-million-character
limit until normal scrolling trims history back. In a terminal whose scrollback is already full, however, a full-screen
program can redraw the main screen in place without scrolling while you narrow and widen the window repeatedly — for
example, over a hundred cycles on a normal 200-by-50 terminal, or two cycles on the largest supported 1000-by-1000
terminal. Later, the host's supervisor restarts (for example during an update).

Today, while the terminal is running, Farhelm keeps every extra line pushed into scrollback by those resizes with no cap
and saves all of them so the terminal can recover after a supervisor restart. When the supervisor restarts and reloads
that saved terminal state, however, it enforces a fixed 1-million-character cap on extra resize-kept lines (so damaged
saved state cannot allocate unbounded memory). As a result, older scrollback lines past that cap disappear on supervisor
restart even though no new output scrolled — and while running, repeated resize-and-redraw cycles without scrolling can
push live memory past Farhelm's memory limit for a terminal.

The choices were:

- keep live resizing uncapped and document the 1-million-character cap on supervisor-restart recovery in Farhelm's
  written rules;
- apply that same 1-million-character cap on extra resize-kept scrollback during live resizing too, trimming the oldest
  lines with the usual notice at the top of scrollback that earlier output was dropped if the cap is ever reached;
- raise the recovery cap so restart preserves all saved resize scrollback up to the overall saved-state size limit;
- change nothing.

## As the user

I narrow, widen, or zoom a terminal window with a full history and expect ordinary resizing never to lose my scrollback,
and I expect a routine update or supervisor restart not to drop scrollback I was just looking at. At the same time, if a
program continually repaints entire screens in place across a hundred resizes without scrolling, I do not expect one
terminal to grow its memory usage without bound at the expense of my other sessions.

## Decision

Apply the same 1-million-character cap on extra resize-kept scrollback while the terminal is running as Farhelm already
enforces on supervisor restart, trimming the oldest lines and showing the usual notice at the top of scrollback that
earlier output was dropped if that cap is ever reached, and document the limit in Farhelm's written rules. Ordinary
resizing and font zooming without fresh screen repaints still lose nothing.

What remains:

- Very long bursts of resizing paired with full-screen repaints and no ordinary scrolling can trim the oldest scrollback
  lines while running (with the usual notice that earlier output was dropped). Some finite cap is necessary to bound
  terminal memory; the specific 1-million-character ceiling is avoidable (it could be raised at higher memory cost), and
  it is small because on a normal 200-by-50 terminal it takes over 100 full screens of freshly redrawn content with zero
  scrolling to reach it (and even the largest supported 1000-by-1000 terminal fits a full screen inside it), and any
  subsequent scrolling would trim those extra lines back to the normal 2.4-million-character limit anyway.
- An unusually large terminal can still lose old lines on supervisor restart because of separate overall saved-state
  size and memory limits. This is already documented and is necessary to keep recovery bounded.

Leaving live resizing uncapped — either documenting the restart drop alone or raising the recovery cap — was turned down
because both leave live terminal memory unbounded during repeated redraw-and-resize cycles, breaking Farhelm's memory
limit for a terminal; raising the recovery cap also ties retention to saved file size, which is a poor measure of the
memory needed to display the terminal.

## Why

Ordinary wrapping and resizing never approach this cap because `HistoryBudget` bills by logical line length rather than
wrapped rows, and narrowing then widening existing content adds at most one screenful (which fits inside 1 million extra
characters even on a 1000×1000 terminal). Only a program painting fresh primary-screen content between resizes without
triggering ordinary `scroll_up` can exceed 1 million extra characters — over 100 full narrow-and-widen redraw cycles on
a 200×50 terminal — and those extra lines would be discarded as soon as anything scrolls.

Today `vendor/alacritty_terminal/src/grid/resize.rs` calls `account_history` with `usize::MAX` during live resizing,
leaving live memory unbounded past `R-B1E1E`'s per-terminal memory budget while
`crates/farhelm-terminal-emulator/src/emulator.rs` caps recovery at `1_000_000` (setting `budget.evicted = true` for the
trimmed-history notice) and the viewer's retention bounds already assume that 1-million-character allowance. Applying
the same cap live (~20–40 lines plus spec, along with an automated test confirming that resizing a full 1000×1000 screen
with full history loses nothing) aligns live resizing, checkpoint recovery, and viewer retention under one policy.

## Where the members differed

In Round 1, B and C chose Option B (apply the 1-million-character cap during live resizing too), while A chose Option A
(document the recovery cap only, concerned that capping live resizing might violate the maintainer's rule that resizing
alone never removes history). In Round 2, A moved to Option B after seeing that wrapping existing text adds no
characters under `HistoryBudget` (only fresh repaints between resizes can pass the cap), that dragging a window edge can
trigger many resizes quickly, and that viewer retention already assumes the 1-million-character cap. The best argument
against Option B is that no real-world program is known to redraw in place across 100 zero-scroll resizes, so
documenting the recovery cap alone avoids touching vendored terminal resize code.

## Members' answers

### A, first answer

#### As the user

I have a terminal with an enormous history. A program keeps redrawing the screen without printing anything new while I
narrow and widen the window a hundred times. Later Farhelm updates, and the very oldest lines are gone. I'd have to
scroll to the top to notice. There I'd find the usual note that earlier output was dropped. I wouldn't care, because the
next burst of output would have pushed those lines out anyway.

#### Decision

Keep today's behavior and add one sentence saying that recovery after a restart keeps only a limited amount of the extra
history that resizing created.

#### Why

The spec says that resizing alone never removes history, and lists the known losses on recovery. This one is missing, so
a sentence in that list settles it. The main description of scrollback should stay as it is.

The loss isn't silent. From the code, trimming on recovery sets the same mark that produces the "earlier output" note.

B would make things slightly worse for users. Resizing could then remove history while they work, which the maintainer
specifically asked to prevent. C spends memory and effort protecting lines nobody will look for. On a closely related
question about losing old history in an update, the maintainer wrote: "These are details that nobody cares about."

#### What the user would still run into

- The oldest lines can disappear after a restart in this extreme case. Some limit is necessary to protect memory, but
  this exact one isn't. C would raise it. A typical user would never meet it.
- Until something scrolls, endless resizing can use extra memory. New output clears it. B would remove this, at the cost
  above.

#### Doubts

I read the code but ran nothing. If a popular program turns out to redraw this way during ordinary window dragging, the
memory growth would deserve another look.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I narrow and widen a window, or change the text size, and expect my history to stay. It should also still be there after
an update. If a program repaints the whole screen each time I resize, I don't expect Farhelm to keep every old copy
forever, and I'd be annoyed if that slowed down my other sessions.

#### Decision

Use the same limit while the terminal is running as after a restart: up to one million extra characters created by
resizing. Past that, the oldest lines go and the usual note about dropped output appears. Resizing by itself still never
removes anything.

#### Why

Resizing without new output can add at most one screenful to history, because widening brings those lines back. The
limit has room for the largest supported screen. Only a program that keeps painting new content between resizes can pass
it, and that content is output. So this respects the maintainer's rule that wrapping alone can't remove text.

The lines at risk are also ones the user would lose anyway. As soon as anything scrolls, history is cut back to its
normal size.

Another part of the code already assumes this limit. It checks that the app can hold every line the host can send,
counting exactly one million extra characters. Running terminals can break that assumption today, so B restores an
intended rule.

The change is small, and the note already exists. The specification should state the limit.

#### What the user would still run into

- Very long bursts of resizing with full repaints and no scrolling can remove the oldest lines. Some limit is necessary
  to protect memory. This exact number isn't, but a typical user would never reach it, and the note explains it.
- An unusually large terminal can still lose old lines after a restart because of a separate size limit. That is already
  documented.

#### Doubts

I read the code but ran nothing. An automated test should confirm that resizing the largest full screen with a full
history loses nothing.

#### What changed

I moved from A to B. I had claimed that B would let resizing remove history, which the maintainer asked to prevent.
Working through the accounting showed that it can't, unless a program paints new content in between. I had also
dismissed the memory growth too easily. Dragging a window edge can cause many size changes in seconds, so a hundred
cycles is less extreme than I made it sound.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I resize a terminal to compare its output with another window. I expect to find the same history when I widen it again
or come back after an update.

If a program keeps repainting entire screens while I resize, I don't expect Farhelm to retain every previous display
indefinitely at the expense of other sessions.

#### Decision

Apply the same extra scrollback allowance during live resizing and recovery. When repeated redraws exhaust it, discard
the oldest output and show the existing scrollback-limit notice.

#### Why

Ordinary wrapping should preserve history. Here the program is also producing fresh screen contents between resizes.
Repeating that can accumulate arbitrarily much history without triggering the usual output-scroll limit.

The current live resize path suspends the budget entirely. Recovery already allows an extra million cells, enough for
the largest supported viewport, and the viewer's retention bounds assume that allowance too. B gives all three the same
policy. The existing accounting can mark actual eviction.

A leaves live growth unchecked. C ties retention to encoded checkpoint size, which is a poor measure of the memory
required to display the contents.

#### What the user would still run into

Repeated main-screen redraws and resizing can eventually remove old lines even without ordinary scrolling. A larger
allowance or more elaborate storage would postpone that loss. At ordinary terminal sizes it takes many cycles with
substantial redraws and no intervening scrolling. I don't expect typical users to notice.

Separate checkpoint size and recovery allocation limits can still trim history. Matching the resize allowance doesn't
eliminate those limits.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### B, final answer

#### As the user

I resize a terminal to compare its output with another window. I expect the same history when I widen it again or return
after an update.

If a program continually repaints entire screens while I resize, I don't expect Farhelm to retain every previous display
indefinitely at the expense of other sessions.

#### Decision

Apply the same extra scrollback allowance during live resizing and recovery. When repeated redraws exhaust it, discard
the oldest output and show the existing scrollback-limit notice.

#### Why

Ordinary wrapping should preserve history. Here the program repeatedly supplies fresh screen contents between resizes.
Those contents consume memory even though the program never scrolls.

Live resizing currently suspends the budget entirely. Recovery already allows an extra million cells, enough for the
largest supported viewport, and the viewer's retention bounds assume that allowance too. Applying it consistently limits
accumulation and removes this particular discrepancy on recovery.

The specification should distinguish rewrapping existing output from accumulating successive screen redraws.

#### What the user would still run into

Repeated redraws and resizing can eventually displace old lines before the program scrolls. A larger allowance would
postpone that loss. At ordinary terminal sizes it takes roughly a hundred full screens of additional content without
intervening scrolling. No common program exhibiting this behavior has been identified.

Separate checkpoint size and allocation limits can still trim history.

#### Doubts

None.

#### What changed

A correctly observes that recovery already signals the loss. That weakens the argument about surprise. It leaves the
memory problem unanswered, though. The maintainer wanted wrapping alone to preserve history within a bounded memory
budget. Accumulating fresh displays indefinitely goes beyond that promise.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

I have a terminal with a full scrollback and I narrow, widen, or zoom the window. I expect ordinary resizing never to
discard my history, and I also expect a routine supervisor restart (for example during an update) not to silently drop
scrollback I was just looking at—while keeping Farhelm's memory usage bounded if something resizes a screen repeatedly
without scrolling.

#### Decision

Enforce the same 1-million-character cap on extra resize-kept scrollback while the terminal is running as Farhelm
already enforces on supervisor restart, so live memory stays bounded and restarting the supervisor never drops
scrollback that was visible live.

#### Why

Today `vendor/alacritty_terminal/src/grid/resize.rs` calls `account_history` with `usize::MAX` during live resizing,
leaving live memory unbounded whenever a program redraws the primary screen in place across repeated resizes without
scrolling, while `emulator.rs` caps restored resize surplus at 1,000,000 characters on checkpoint load. Applying that
same 1-million-character surplus ceiling during live resizing (~20–40 lines plus spec) fixes the root cause: it enforces
Farhelm's per-terminal memory budget (`R-B1E1E`) and eliminates the silent loss on supervisor restart. One million extra
characters above the 2.4-million-character scrollback holds an entire maximum-size 1000×1000 screen or over 100 full
narrow/widen cycles on a 200×50 window, so ordinary resizing and font zooming still lose nothing. Option A leaves live
memory unbounded and keeps the restart surprise; Option C also leaves live memory unbounded while complicating untrusted
checkpoint restore.

#### What the user would still run into

- **Extreme repeated zero-scroll resizes trim oldest scrollback live:** Pushing more than 1 million extra characters
  into scrollback without any scrolling (over 100 full cycles on a 200×50 terminal) trims the oldest history live and
  marks it trimmed. A finite cap is necessary to bound terminal memory; the specific 1-million-character ceiling is
  avoidable by raising the memory budget, but small because no ordinary resizing or known real-world program reaches it.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I resize or zoom a terminal with a full history and expect ordinary resizing never to lose my scrollback, and I expect a
routine supervisor update or restart not to silently drop scrollback I was just looking at. At the same time, if a
program keeps redrawing entire screens in place across a hundred resizes without scrolling, I don't expect one terminal
to grow its memory usage without bound at the expense of the rest of the machine.

#### Decision

Enforce the same 1-million-character cap on extra resize-kept scrollback while the terminal is running as Farhelm
already enforces on supervisor restart, trimming the oldest lines with the existing scrollback-limit notice if that cap
is ever reached, so live memory stays bounded and restarting the supervisor never drops scrollback that was visible
live.

#### Why

Ordinary wrapping never approaches this cap: `HistoryBudget` bills by logical line length rather than wrapped rows, so
narrowing and widening existing history adds zero characters. The surplus grows only when a program paints fresh
primary-screen content between resizes without triggering ordinary scrolling—taking over 100 full narrow/widen redraw
cycles on a 200×50 terminal (or a full max-size 1000×1000 screen) to exceed 1,000,000 extra characters on top of the
2,400,000-character scrollback. Today `vendor/alacritty_terminal/src/grid/resize.rs` passes `usize::MAX`, leaving live
memory unbounded past `R-B1E1E`'s 80/190 MiB budget while `emulator.rs` caps restore at `1_000_000`. Applying that same
cap live (~20–40 lines plus spec) bounds live memory and aligns live, recovery, and viewer retention under one policy.

#### What the user would still run into

- **Extreme repeated zero-scroll redraw-and-resize cycles trim oldest scrollback live:** Pushing over 1 million extra
  characters without ordinary scrolling trims oldest history live and shows the trimmed-history notice. A finite cap is
  necessary to bound terminal memory; the specific 1-million-character ceiling could be raised at higher memory cost, so
  it is avoidable, but small because ordinary resizing never reaches it.

#### Doubts

None.

#### What changed

Held Option B. Member A's strongest argument is that capping live resizing violates the maintainer's rule that resizing
alone should not evict history. That rule protects wrapping and ordinary width changes, which add zero characters under
`HistoryBudget`; hitting 1 million extra characters requires over 100 full-screen redraws between resizes with zero
scrolling, which is fresh output bypassing `scroll_up`'s budget. Option A leaves an unbounded live-memory hole
(`usize::MAX`) violating `R-B1E1E`, whereas Option B closes it cheaply while keeping ordinary resizing lossless.

Option: B Confidence: confident Limits: small
