# Where should a terminal scroll after a resize?

- Outcome: tentative
- Reserved: yes, narrows when reconnecting restores the reading position
- Asked by: landing monitor for terminal-input-and-scroll
- Commit: 37de94b1a032bcec04e8b3fd0e19e1f9fbac30a6
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-29)

## The question

You scroll up a few lines to read a build error and make the window taller. The error now fits on screen alongside the
latest output. The build prints another page. Should Farhelm keep showing the error or follow the build?

## As the user

I want to keep reading the same error when I resize the window, switch sessions or reconnect. Two attempts at a build
can start with the same prompt and look almost identical. Landing on the wrong attempt could fool me. Once I can see the
latest output again, though, I expect to keep seeing it.

## Decision

Keep your place by tracking the line at the top of the window and your position within it, even if the same text appears
several times. Decide when the host starts sending history again after the resize settles. If the line is still in
history, stay there. If it fits on the live screen, follow new output. Don't jump back when it scrolls off again.

Go to the bottom after the supervisor restarts or rebuilds the terminal from saved output, when a program clears
history, or when an older host can't identify lines. A dropped connection alone keeps your place. Remembering it through
a supervisor restart would mean saving more state permanently or keeping a second way to find the line. Losing your
place once on an occasional restart seems a small cost. Released hosts already need an update to connect to the next
release.

A program that clears and reprints the same text will lose your place too. We don't know how often that happens.
Guessing could take you to unrelated output. If the line has already fallen out of history, show the oldest line left.
If the oldest surviving line has lost its beginning, you may land a few rows off within that line. Tracking exactly how
much disappeared would help only there. Text that was back on screen and got overwritten while you were away can also
change under you. None of this discards additional output.

## Why

Comparing text can pick the wrong copy of a prompt. Sending just the end of the history would settle when to follow
output but leave that ambiguity. Instead, count whole lines before wrapping, including how many have fallen off the
oldest end. Send that count, the end of the history and an identifier for this count on attach and reset. Start a new
count on recovery or a clear. This moves work into the emulator but removes the window's guesses about text and screen
size. It leaves the checkpoint format alone.

## Where the members differed

A and C initially preferred numbering lines. A dropped the requirement to save the count after C pointed out the cost of
supporting a new checkpoint format indefinitely. B initially preferred sending only the boundary because a user can't
distinguish recovery from a brief disconnect. B switched to numbering because a new count also distinguishes cleared
history, but remained unsure. B and C chose live output after a clear. A would try the same line number in case the
program reprinted the same material. B alone wanted to track exactly how much of a wrapped line was trimmed.

## Members' answers

### A, first answer

#### As the user

An agent is printing. I scroll up half a screen to read an error, then make the window bigger or the text smaller. I
want the error to stay put, and I'd be annoyed to lose it. If the bigger window shows both the error and the newest
output, I'm simply at the bottom again, and I expect new output to push old lines up as always.

Being pulled back up later, or landing on a similar-looking prompt, would feel broken. The exact corner is rare.
Resizing while scrolled up isn't.

#### Decision

Farhelm goes back to the exact line you were reading, because the host tells the window which line is which.

In the corner, what counts is where your line is when the host sends the history again. If it's still in history, the
view stays on it. If it's on the live screen, the view follows the newest output and never pulls you back, even after
the line scrolls off.

If your line has been dropped as too old, you see the oldest line left. If a program erased its history, you return to
the same line count in whatever it printed since, or to the newest output if there isn't that much.

#### Why

All three glitches come from the window guessing at something the host can know. More matching rules would mean more odd
cases. The earlier decision on Restart replaced guessing with a number from the host for the same reason.

D looks smaller than the brief suggests, though I only read the code:

- **Counting:** rewrapping doesn't change how many whole lines come before yours. The host only needs to count whole
  lines dropped from the old end since the last erase. Normal trimming happens in one function (`account_history`) and
  erasing in another (`clear_history`).
- **Messages:** the host sends that count when it starts sending history, on a reset and on attach. D also needs A's
  value, where history ends at that moment, or the corner stays ambiguous. The host already computes that
  (`HistoryBatch::end`).
- **Restarts:** the count must be saved in the terminal's checkpoint, which has no field for it today. Lines cut to fit
  a checkpoint must be counted too.

In return, the text fingerprints, provisional matches and most of their tests can go. C is cheapest, but it keeps the
matching and sometimes loses your place needlessly.

#### What the user would still run into

- **Lines that reached the live screen can scroll away while you read.** Nothing fundamental requires this. Avoiding it
  takes a "stay here" state while at the bottom, which would surprise people more. Scrolling up brings the lines back.
- **After a program erases and reprints its output, the place is approximate.** This is necessary, since nobody knows
  which new line replaces which old one. The same applies after a gap in recorded output.
- **A host that doesn't send the count goes to the newest output, as today.** Supporting it means keeping the matching
  code. Every released host must update for the next release anyway, so typical users won't meet this.

#### Doubts

The checkpoint change is the least certain cost. If it turns out to be large, leave it out: after a host restart, open
at the newest output for terminals that had already dropped old lines. That needs a marker so that old and new counts
aren't confused.

I couldn't confirm from the repository which agents erase and reprint their history on a resize. If many do, the
approximate case will be common, though still better than jumping to the bottom.

Option: D Confidence: confident Limits: small

### A, final answer

#### As the user

I scroll up to read an error, then enlarge the window or click to another session and back. I want the same line, not
another prompt that looks like it. If my line now shows beside the newest output, I'm at the bottom and expect new
output to push it up. Being pulled back later would feel broken.

If the host's Farhelm was updated or restarted meanwhile, landing at the newest output once would be a small annoyance.

#### Decision

Farhelm returns you to the exact line you were reading, because the host tells the window which line is which.

**The corner:** if your line is still in history when the host starts sending it again, the view stays on it. If it's on
the live screen, the view follows the newest output and never pulls you back, even after the line scrolls off.

**After a restart or recovery on the host:** a scrolled-back terminal opens at the newest output once.

**If a program clears its history:** the view goes to the same line count in what was printed since. If there isn't that
much when the host resends, it goes to the newest output and stays there.

#### Why

The host sends three optional values on attach and on a reset: how many whole lines were dropped before the first one
sent, where history ends, and a random ID that is new after a recovery. The checkpoint doesn't change, and most of the
text matching goes.

On a clear, the count returns to zero under the same ID. That costs no more than C's new ID. The host can't tell a
reprint from new text, but the likely cases favor this choice. Someone who types `clear` is already back at the bottom,
because typing goes there. What remains is mostly programs that clear on their own. If they reprint, you land near your
text. If they print little, you get the newest output.

#### What the user would still run into

- **A restart or recovery on the host loses the place once.** Avoiding this takes a permanent new checkpoint format, or
  keeping the text matching.
- **After a clear, the place is approximate, and could be unrelated text.** This is necessary, since nobody knows which
  new line replaces an erased one.
- **Lines that reached the live screen can scroll away while you read.** That's what being at the bottom means.
- **Inside one huge wrapped line whose start was dropped, the place can be some rows off.** Sending how much was dropped
  would fix it, but this is too rare to bother.
- **A host that doesn't send the values goes to the newest output, as today.** Released hosts must update for the next
  release anyway.

None of these would bother a typical user much.

#### Doubts

This reworks a nearly finished change and touches vendored code. I couldn't confirm which agents clear and reprint on a
resize. If none do, C's rule for clears is just as good.

#### What changed

My choice is the same, but I concede two points to B. A user can't tell a restart from a dropped connection, so D does
add a visible difference. And with the end of history known, A would mostly pick a wrong copy only after old output has
been dropped.

I still prefer D. A long-running agent with a full history drops old lines constantly, so A's weak case is ordinary
there. A restart on the host is occasional and costs one scroll back. A also keeps the matching code that reviews keep
finding faults in.

I'm not adopting C's rule for clears. If an agent does reprint on a resize, that rule sends its readers to the bottom
every time, which is the annoyance this work set out to fix.

Option: D Confidence: confident Limits: small

### B, first answer

#### As the user

I scroll back a few lines to read a build error and make the window bigger to see the whole message. If the error and
the latest output now fit together, I expect to see new output as it arrives. If the error is still further up, I want
to keep reading it. What would really confuse me is watching the build progress and suddenly finding myself back at the
error.

#### Decision

Keep my place if it was still in history when the resize settled. If it had reached the live screen by then, follow new
output, even after it pushes my lines off again.

#### Why

The settled size is a reasonable point to decide. A brief intermediate size while dragging the window shouldn't decide
where I end up.

The supervisor already knows where history ends when it starts resending it. Sending that number lets the window
distinguish missing pieces of history from subsequent output. It can stop guessing whether a wrapped line continues on
the live screen while history is still arriving.

That seems worth one optional field. Giving every logical line a permanent identity would solve more, but maintaining
that identity through trimming, clearing and recovery is disproportionate to an occasional misplaced view.

#### What the user would still run into

Identical passages can still fool the text matching. Permanent line identities would prevent that. The consequences are
small because the position and surrounding lines usually distinguish repeated prompts, and the output remains available.

An older host without the new information could still pull me back after showing live output. Updating it removes that
limitation.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I scroll back to compare two attempts at the same command. Both start with the same prompt and print similar output. If
resizing lands me on the wrong attempt, I might draw the wrong conclusion without noticing.

If the window grows enough to show my passage alongside the newest output, I expect to follow the build again.

#### Decision

Keep the same passage across resizes, session switches and ordinary reconnects. If it reached the live screen when
history started resending, follow new output even after it scrolls away.

After a supervisor recovery, open at the bottom once. **After a history clear, return to live output** even if the
program subsequently prints similar text.

#### Why

Stable line numbers distinguish repeated passages and eliminate much of the window's matching logic. Give the count a
new identity after recovery or a clear. Track the cells removed from a partially trimmed first line too, so the
surviving portion keeps its position.

Reusing positions after a clear assumes the program is reproducing the same material. We have no evidence for that
assumption.

#### What the user would still run into

Recovery loses the reading position once. Preserving it would require durable numbering or retaining a fallback matcher.
Recovery must coincide with a saved reading position for this to matter.

A program that clears and faithfully reprints history loses the position too. Text matching could help, but cannot
establish that the replacement is the same passage. Older hosts without numbering also open at the bottom until updated.

#### Doubts

If common agents routinely clear and reprint history on resize, I'd reconsider.

#### What changed

I switched from A to D. The deciding advantage is that the same identity needed for recovery also distinguishes
genuinely cleared history, including while the user was away. That makes the extra host accounting worthwhile without
changing the checkpoint format.

Option: D Confidence: unsure Limits: small

### C, first answer

#### As the user

I scroll up a few lines in a busy terminal, then make the window taller or wider so those lines now fit on the live
screen beside new output. Because I am watching live output at the bottom, when new lines push them off the top again, I
expect to keep following live output—not get yanked back into history. If my lines stayed in history, I expect to stay
on them, even on a repeated prompt or long wrapped line.

#### Decision

Have the host number each unwrapped line stably across resizes, and restore your place by that number (plus offset
within a wrapped line) instead of matching text. If a resize moves your lines onto the live screen, follow live output
even if they later scroll off again.

#### Why

Text matching puts the work in the wrong place: `viewport.rs` (~414 added lines) and `terminal.rs` carry intricate
fingerprints, previews, and geometry guesses (`before_resize`, `could_move_onto_screen`, `on_screen`) that still glitch
after reviews. Option A (`end` on `HistoryReset`) fixes split wrapped lines and pullbacks cheaply, but keeps the
matching heuristics and repeated-prompt jumps; Option F ships fragile complexity.

`vendor/alacritty_terminal`'s `HistoryBudget` already tracks every logical line in history, so counting evicted and
cleared logical lines is small without touching `resize.rs`. Sending the range and an in-memory emulator epoch as
optional JSON fields on `Hello` and `HistoryReset` is additive (`R-GHG95`, protocol 129 is unreleased), avoids binary or
permanent Snapshot v3 changes, and deletes most client matching code and tests.

#### What the user would still run into

- Supervisor restarts or recovery gaps open at the bottom once (scrollback stays). Avoidable with a permanent Snapshot
  v3 format; small because restarts are rare and nothing is lost.
- Unreleased protocol-129 hosts without these fields open at the bottom. Avoidable with a fallback; small because
  released hosts must upgrade from 128 anyway.
- Lines pulled onto the screen and overwritten while switched away can reuse a number; necessary without tracking screen
  edits, and rare.

#### Doubts

Widening a nearly finished PR into vendored `alacritty_terminal` and rewriting client code is real churn; a sensible
person could prefer Option A (no vendor patch) or Option F (best effort).

Option: D Confidence: unsure Limits: small

### C, final answer

#### As the user

I scroll up a few lines in a busy terminal, then make the window taller or wider so those lines now fit on the live
screen beside new output. Since I am watching live output at the bottom, when new lines push them off the top again, I
expect to keep following live output—not get yanked back into history. If my lines stayed in history, I expect to stay
on them, even on a repeated prompt or long wrapped line. Resizing, switching sessions, and network reconnects happen all
day and should keep my place; landing at the bottom once after Farhelm restarts on the host is fine as long as the
scrollback stays.

#### Decision

Have the host number each unwrapped line stably across resizes while the terminal stays in memory, and restore your
place by that number (plus offset within a wrapped line) instead of matching text. In the corner where a resize brings
your lines onto the live screen before history resends, follow live output even if they later scroll off again.

When a program clears its history, treat the old place as gone and follow the newest output. After a host service
restart or recovery, or on an older host without the numbers, open at the newest output once.

#### Why

Everyday resizes, switches, and network reconnects vastly outnumber supervisor restarts. Keeping ~400 lines of fragile
text-matching and screen-geometry heuristics (Option A) to survive rare supervisor restarts keeps the repeated-prompt
glitches and complexity reviews stumbled over.

Under Option D, `HistoryBudget::remove` already distinguishes dropping a whole logical line from trimming a wrapped
prefix, so `oldest_logical` needs no prefix-length tracking—only the single partially evicted oldest line shifts offset
(and text matching loses that line entirely). Sending the in-memory count, emulator generation, and `HistoryBatch::end`
as optional JSON fields on `Hello` and `HistoryReset` (`R-GHG95`, protocol 129 is unreleased) avoids Snapshot v3 and
deletes most client matching code and tests.

On `CSI 3 J`, bumping the generation (using `Grid::history_clears`) is consistent and never jumps into unrelated output.
Resetting the count to 0 under the same ID (Member A) stops working once any prior eviction raises the saved number past
the reprinted length, and risks jumping into unrelated output otherwise.

#### What the user would still run into

- Supervisor restarts or recovery gaps open at the bottom once (scrollback stays). Avoidable with a permanent Snapshot
  v3 format; small because restarts are occasional and nothing is lost.
- A program clearing and reprinting history sends the view to the bottom. Necessary without text matching since the grid
  cannot distinguish reprints from new output; small.
- Unreleased protocol-129 hosts without these fields open at the bottom until updated; small since released hosts must
  upgrade from 128 anyway.
- Trimming the prefix of the single oldest wrapped line shifts its offset within that line, and lines pulled to the
  screen then overwritten while switched away can reuse a number. Rare and harmless.

#### Doubts

If a common agent routinely clears and reprints scrollback on resize, going to the bottom on a clear would be
noticeable; no evidence shows that.

#### What changed

Held Option D, `confident`, `small`. Member B's concern about partial wrapped-line eviction needs no host prefix
tracking (only full-line evictions advance the counter, and text matching loses a trimmed line too), and rare supervisor
restarts don't justify keeping 400 lines of brittle heuristics. Against Member A on `CSI 3 J`, resetting to 0 under the
same ID breaks after prior eviction and risks landing in unrelated output, so a clear should follow live output.

Option: D Confidence: confident Limits: small

## Maintainer review

Yes. An agent and I got to the same solution after I discovered the block and discoverd the insanity around text
matching heuristics. This is the right decision because bump protocol version is not a concern and should never have
caused a work-around hacky solution, nor should the design have been constrained by plan queue constraints.
