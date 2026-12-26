# Follow-ups after viewport-only rendering in Farhelm's agent interface

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-agent-viewport-rendering
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's own agent interface now draws only the conversation and table rows near the visible part of the pane while
remembering offscreen row heights, cutting redraw times on long conversations and huge tables from hundreds of
milliseconds down to a few milliseconds. Four follow-up questions came out of reviewing what landed:

1. **Real screen-reader testing and fallback speed:** Connecting a screen reader switches back to drawing every row so
   long conversations stay slow, and no real screen reader (VoiceOver or Orca) was tested. Should Farhelm leave it as
   is, run a manual check first, or plan work to keep offscreen rows fast for screen readers now?
2. **Remaining slower edge cases:** Four slower cases remain: conversations with hundreds of small tables (~45–55 ms
   redraw), changing pane width or reconnecting in very long plain-text conversations of 4,000–8,000 lines (~0.5–1.1 s,
   and ~0.6–0.9 s to open), new output in conversations near Farhelm's 8,000-line history limit (~13–17 ms with
   occasional spikes), and new output while scrolled inside queued prompts taller than the pane. Should Farhelm leave
   all four alone unless real use hits one, plan a follow-up for specific ones, or fix any now?
3. **Reading position when widening the pane:** Farhelm holds the start of the top visible row on resize, so widening
   the pane sharply while scrolled deep inside one very long paragraph can jump past what you were reading (and queued
   prompts can shift). Should Farhelm keep row-start anchoring or plan finer anchoring?
4. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. If I use VoiceOver on a Mac or Orca on Linux, I expect to read through an entire long conversation and still type
   while the agent works. Even if I do not use a screen reader—or only turn VoiceOver on briefly and turn it back off—I
   expect long conversations to stay fast and not silently stay sluggish because of VoiceOver or an everyday Mac utility
   like a launcher, dictation tool, or window manager.
2. Scrolling, typing, and watching an agent work all day are now snappy. I resize a multi-thousand-line plain-text
   conversation far less often, and rarely have hundreds of tables or a pane full of queued prompts—though if dragging
   the divider felt sluggish on a Mac I would notice.
3. Widening the pane usually keeps my place now, which is already much better than before. Deep inside one unusually
   long paragraph I might occasionally need to scroll up slightly to find my sentence, with nothing lost.
4. When I pan a wide table sideways and scroll down through it, I expect newly appearing rows to line up under their
   column headings without blank areas or missing rows.

## Decision

1. **Screen-reader testing and fallback speed — tentative:** Keep drawing every row while a screen reader is connected,
   and run a manual spot-check on a Mac (with VoiceOver—reading past the visible edge, typing during a turn, and turning
   VoiceOver back off—plus testing whether everyday Mac utilities like a launcher, dictation tool, or window manager
   trigger the permanent slow mode) and try Orca on Linux when handy. Plan code work only if reading breaks,
   responsiveness is unusable, or everyday Mac utilities trigger the permanent slowdown.
   - _Limits:_ Long conversations stay slow while a screen reader is active (avoidable by giving screen readers
     lightweight summaries of offscreen rows instead of drawing everything; small for non-screen-reader users,
     noticeable for screen-reader users). On macOS, once accessibility activates on a window, drawing every row stays
     stuck on for the rest of that window's life even after VoiceOver or another tool stops (avoidable by detecting when
     accessibility turns off or not tying fast rendering to that permanent state; could plausibly bother typical Mac
     users if everyday utilities trigger it).
2. **Remaining slower edge cases — confident:** Leave all four cases alone for now, and test dragging the sidebar
   divider and switching back to a long session during the Mac check in item 1; plan resizing work only if real dragging
   feels sluggish.
   - _Limits:_ Resizing, reconnecting, or reopening conversations of thousands of plain-text lines can pause briefly,
     and hundreds of tables, streaming near the 8,000-line history limit, or pane-tall queued prompts can still stutter
     (all avoidable by delaying remeasurement while dragging, keeping more text layout in memory, or reusing unchanged
     layouts; small because they require extreme conversations or infrequent actions).
3. **Reading position on resize — confident:** Keep row-start anchoring on resize and leave mid-paragraph and
   queued-prompt anchoring alone.
   - _Limits:_ Widening sharply while deep inside one unusually long paragraph can jump slightly past your sentence, and
     queued prompts can shift on resize (both avoidable, for example by keeping the same proportional spot inside a
     paragraph or tracking queued prompts' positions; small because rare and trivial to scroll back from).
4. **Anything else — tentative:** Nothing else needs to happen beyond the manual Mac check in item 1 (which should also
   try ordinary scrolling, copying, wide-table panning, and live divider dragging).
   - _Limits:_ Scrolling down through a long panned table while distant rows are skipped has no dedicated automated test
     checking alignment (avoidable; small because every row in a table reads the same horizontal scroll position).
     Pressing a link or heading, scrolling it far away and back with the mouse button held, and releasing now cancels
     the click (avoidable; small and harmless).

## Why

1. Inspecting `vendor/gpui_platform_macos/src/window.rs` revealed that `accesskit_macos::SubclassingAdapter::new` wires
   `activation` and `action` callbacks with no deactivation callback (`callbacks.deactivation` is dropped). Once macOS
   activates accessibility on the view, `window.is_a11y_active()` remains `true` for the life of the window, permanently
   disabling viewport rendering in `DirectAgentView::reach()`. Because nobody knows which everyday Mac tools trigger
   that adapter or how VoiceOver/Orca actually feel on a live turn, a quick manual Mac check should precede building
   complex offscreen stand-ins or workarounds.
2. Viewport rendering already solved the continuous 4 Hz and scrolling bottleneck. Resizing plain text is the one
   everyday action that got slower on the slow cloud machine, but on faster arm64 hardware 8,000-line resize was ~339 ms
   and 2,000-row tables got 2× faster; checking live divider dragging during the Mac tryout gives real evidence before
   adding debouncing complexity.
3. Ordinary replies use short paragraphs, bullets, code lines, and table rows. Neither last-line clamping nor adding
   `local_rows()` into `Geometry` and `SinceDraw` justifies its complexity on its own once Q2 requires no resize
   follow-up.
4. Code inspection of `DirectAgentView::table_row` confirms every row—new or existing—applies the same `.ml(-grid.pan)`
   from the table's shared `Grid`, leaving no per-row pan state to drift; adding a dedicated pan step to
   `tests/reach.rs` can wait for an opportunistic edit rather than a standalone fix.

## Where the members differed

- **Q1:** All three agreed on Option B (manual check before code work). In round 1, A and C caught the sticky macOS
  `SubclassingAdapter` activation risk while B focused on VoiceOver/Orca responsiveness; in round 2 all three converged
  on one Mac check covering VoiceOver, turning VoiceOver off, everyday Mac utilities, and live turn typing (plus Orca
  when handy), with C staying unsure and all three marking the sticky macOS fallback as an avoidable limit.
- **Q2 and Q3:** In round 1, A and C chose Option A while B (unsure) wanted a resizing follow-up (Q2) plus last-line
  clamping and queued-prompt anchoring (Q3). In round 2, B moved to Option A on both, agreeing that trying live divider
  dragging during the Mac check should precede planning resize work.
- **Q4:** In round 1, A chose A, B chose C (add a focused horizontal-pan parity test now), and C chose `other` (expand
  the Mac check for everyday Mac utilities). In round 2, C moved to A after folding everyday Mac utilities into Q1,
  while B held C—the best argument against A being that if a Mac utility silently triggers full rendering, a manual Mac
  check would not actually exercise virtualized horizontal panning.

## Members' answers

### Q1: A, first answer

#### As the user

I work on a Mac with a long conversation open. If I use VoiceOver, I expect to read past the edge of the view, and I'd
notice if every key press lagged. Without VoiceOver, I expect the new speed. I may also run a dictation tool, text
expander or window manager, and I'd never guess that one of those could make long conversations slow again.

#### Decision

Do a short check on a Mac: read a long conversation with VoiceOver, then see whether everyday helper apps bring the
slowness back. Plan code work only if reading breaks, or if ordinary apps trigger the slow mode.

#### Why

The brief says only a screen reader causes full drawing. On macOS the code is broader. The accessibility library
switches on when any program asks for the window's focused element, its contents or what is under the pointer. Farhelm's
Mac code also never handles a switch-off, so the window appears to stay slow until it closes.

I couldn't check which apps do this. If common ones do, many Mac users miss the improvement without knowing why, and
that must be known before leaving this for good.

The maintainer has called screen reading "a little bit more best-effort", so stand-ins for undrawn rows aren't worth
planning yet. Simulated tests can't answer either question.

#### What the user would still run into

- Long conversations stay slow with a screen reader. Nothing fundamental requires it. Removing it needs lightweight
  stand-ins for undrawn rows, or a toolkit change.
- On a Mac, another app may cause the same slowness, lasting after that app quits. Nothing fundamental requires this
  either. A typical user could be bothered if their tools trigger it.

#### Doubts

The Mac behavior comes from reading code, not from running it. If no common app triggers it, this shrinks to a small
limit.

Option: B Confidence: unsure Limits: avoidable

### Q1: A, final answer

#### As the user

With VoiceOver, I expect to read a whole long conversation, including rows I haven't scrolled to, and to type while the
agent works. Without a screen reader, I expect the new speed all day. If a dictation tool or launcher made long
conversations slow again, I'd simply think the improvement never worked.

#### Decision

Do one short check on a Mac, before Codex comes off hold:

- **VoiceOver:** read past the edge of the view in a long conversation, type during a running turn, then turn it off and
  see whether speed returns.
- **Everyday tools:** use a dictation tool, launcher, text expander or window manager, and see whether scrolling stays
  fast.
- **Feel:** drag the divider, copy text and pan a wide table.

Try Orca on Linux if a machine is handy, but don't wait for it. Plan code work only for what the check turns up.

#### Why

A missing row would be worse than a slow redraw, so drawing everything for screen readers is the right fallback. The
open question on a Mac is who else gets it. Any program asking for the focused element can trigger it, and nothing turns
it off for that window.

If common tools do trigger it, fix that promptly. If only VoiceOver does, best effort is enough for now.

#### What the user would still run into

- Long conversations are slow with a screen reader. Removing this needs lightweight stand-ins for undrawn rows.
- On a Mac, the slowness stays after the screen reader or other tool is gone. Removing this needs a way to switch full
  drawing off again.

Neither is fundamental. The second could bother a typical Mac user.

#### Doubts

Which everyday tools trigger this is unknown.

#### What changed

My option is the same, but I'm now confident. The missing fact is exactly what the check finds out, so it doesn't weaken
the case for checking. I took typing during a turn from B, and switching VoiceOver off and dragging the divider from C.

Option: B Confidence: confident Limits: avoidable

### Q1: B, first answer

#### As the user

I’m listening to a long answer and want to check a value in an earlier table. I expect to hear the column heading and
value without having to find the table visually. I also need Farhelm to respond while the agent is still writing.

#### Decision

Keep the whole conversation available to screen readers. Arrange a manual check with VoiceOver and Orca when convenient,
including responsiveness during a running turn. Plan further work if that check reveals a problem.

#### Why

Missing part of the conversation would be worse than a slow redraw. The simulated tests compare what a screen reader can
discover, including after connecting halfway through a conversation. They cannot establish what someone actually hears
or how readily they can navigate.

The original plan called for checking both operating systems. That remains worthwhile. Try connecting before opening the
session and halfway through, reading past the visible rows, returning from a shell tab and typing while output arrives.

Making offscreen rows cheaper without losing their names, actions or place in reading order is substantial work. I would
first establish how much that matters in practice.

#### What the user would still run into

Long conversations can respond very slowly. The simulated screen-reader measurements reached 392 ms per redraw for a
large table and 711 ms for 8,000 short entries. Someone relying on a screen reader could plausibly find that disruptive.
Removing it would require sharing the information used for reading aloud independently of drawing every row.

#### Doubts

The measured cost is high enough that a performance follow-up may already be justified. We lack evidence about actual
navigation and typing delays.

Option: B Confidence: unsure Limits: avoidable

### Q1: B, final answer

#### As the user

I use VoiceOver to read a long answer and navigate an earlier table while the agent keeps working. I need to hear every
row and type without waiting for the screen to catch up. If I turn VoiceOver off, I expect normal performance to return.
I would never suspect that a window manager or dictation utility could cause the same slowdown.

#### Decision

Check VoiceOver on macOS and Orca on Linux when convenient. On a Mac, also check whether everyday utilities bring back
the slowdown. Plan code work if ordinary utilities trigger it, reading breaks, or responsiveness makes working
difficult.

#### Why

The Mac adapter accepts activation but has no path to signal deactivation. Once activated, the window draws every row
for the rest of its life. Which everyday utilities actually activate it remains unknown.

Start with a fresh window and establish normal scrolling and typing speed. Try the usual utilities separately, using
fresh windows between checks. Then connect VoiceOver halfway through a long table, read beyond the visible rows, type
during output, switch sessions and turn VoiceOver off. Check actual reading and responsiveness with Orca too.

The simulated tests cover what information is available. They cannot establish the experience of using it.

#### What the user would still run into

Long conversations remain slow with assistive technology active. Mac users may experience that slowdown even after the
original trigger disappears. Avoiding it requires cheaper access to offscreen content or reliable detection of when full
drawing is needed.

#### Doubts

I cannot establish how often everyday Mac utilities activate this behavior.

#### What changed

The missing Mac deactivation callback makes the check more important and broadens its scope. It strengthens the case for
checking before choosing a technical solution.

Option: B Confidence: confident Limits: avoidable

### Q1: C, first answer

#### As the user

If I rely on VoiceOver on a Mac or Orca on Linux, I expect to read through a whole long agent conversation—including
rows scrolled out of sight—without missing anything. I would care a lot if turning on my screen reader broke navigation,
skipped rows, or froze the app. Even if I only turn VoiceOver on briefly and turn it back off, I would not expect my
long conversations to stay sluggish for the rest of the day.

#### Decision

Do a manual VoiceOver spot-check on a Mac when convenient—checking both reading past the edge of the view in a long
conversation and whether turning VoiceOver back off restores fast redraws—with no planned code work unless that check
reveals a bug.

#### Why

Screen-reader support in Farhelm is best-effort rather than a core driver for heavy architecture work, and simulated
accessibility tests already verify full-tree parity on Linux. Building lightweight offscreen accessibility stand-ins
(Option C) would duplicate every row's names, roles, links, buttons, and focus stops across two code paths or require
invasive GPUI accessibility changes—high inherent complexity before anyone has even run a real screen reader against
this view.

Leaving it untested for good (Option A) misses a real risk we found in the macOS platform layer:
`vendor/gpui_platform_macos/src/window.rs` wires `accesskit_macos::SubclassingAdapter` with no deactivation callback
(`callbacks.deactivation` is dropped). Once `window.is_a11y_active()` flips on, it stays on for the window's entire
lifetime, locking `DirectAgentView::reach()` into full-render mode permanently. A quick Mac spot-check is cheap and
tests both real VoiceOver behavior and that sticky fallback.

#### What the user would still run into

- While a screen reader is active, long conversations stay as slow to redraw as before. Nothing fundamental requires
  this—GPUI's accessibility tree could be virtualized or fed lightweight offscreen nodes—so it is avoidable, though
  small for typical users who do not use a screen reader.
- On macOS, turning VoiceOver on and back off—or anything else activating macOS accessibility on the window—leaves
  full-rendering stuck on until the window is reopened. Nothing fundamental requires keeping full-rendering on after a
  screen reader disconnects; fixing it requires handling macOS deactivation or decoupling rendering from the sticky
  flag. A Mac user who toggles VoiceOver or runs accessibility-based Mac tools could plausibly hit this and be bothered.

#### Doubts

None about choosing a Mac spot-check before planning code work, though without a Mac here I could not test how VoiceOver
actually behaves on a 2,000-row table or how often real Mac setups trip the sticky flag.

Option: B Confidence: confident Limits: avoidable

### Q1: C, final answer

#### As the user

If I use VoiceOver on a Mac or Orca on Linux, I expect to read through an entire long conversation—including earlier
tables scrolled out of view—and still type or navigate cleanly while the agent is working. If I don't use a screen
reader, or only turn VoiceOver on briefly and turn it back off, I expect long conversations to stay fast and not
silently revert to being sluggish because of VoiceOver or an everyday Mac utility like dictation, a launcher, or a
window manager.

#### Decision

Keep full rendering when a screen reader connects, and do a manual spot-check on a Mac (with VoiceOver, turning it back
off, and alongside everyday Mac helper apps) and on Linux (with Orca), testing responsiveness during a running turn.
Plan code work only if reading breaks, responsiveness is unusable, or ordinary Mac apps trigger the permanent slow mode.

#### Why

Screen-reader support is best-effort, and building lightweight offscreen accessibility stand-ins or changing GPUI's
accessibility tree (Option C) carries high inherent complexity before we have real-world evidence. At the same time,
leaving it untested (Option A) ignores two real unknowns: nobody has heard or navigated a long conversation with
VoiceOver or Orca during a running turn, and `vendor/gpui_platform_macos/src/window.rs` constructs
`accesskit_macos::SubclassingAdapter` with no deactivation callback (`callbacks.deactivation` is unused), so once macOS
activates accessibility on the view, `window.is_a11y_active()` stays true for the life of the window. A short manual
check settles both questions cheaply.

#### What the user would still run into

- Long conversations remain slow to redraw while a screen reader is active (392–711 ms in simulated cloud runs). Nothing
  fundamental requires this—virtualizing GPUI's accessibility tree or supplying lightweight offscreen nodes would remove
  it—and it could bother screen-reader users.
- On macOS, turning VoiceOver on and off—or an everyday Mac tool querying the view's accessibility tree—leaves full
  rendering stuck on until the window closes. Removing this requires handling macOS deactivation or decoupling viewport
  rendering from the sticky flag; a typical Mac user could plausibly hit it.

#### Doubts

Without running on a Mac or with Orca, I cannot verify whether everyday Mac utilities actually trigger the view's
accessibility adapter or whether 392–711 ms redraws already make VoiceOver/Orca unusable during a live turn.

#### What changed

Kept Option B and `Limits: avoidable`, broadened the manual check to include Member B's VoiceOver/Orca running-turn
responsiveness check alongside the Mac sticky-activation check Member A and I raised, and lowered confidence to `unsure`
because those unverified real-hardware facts directly determine whether immediate code work is needed.

Option: B Confidence: unsure Limits: avoidable

### Q2: A, first answer

#### As the user

I've had a session open all day and scroll, type and watch output. That is now quick, and it's what I do constantly.
Occasionally I widen the pane or reconnect and wait about half a second in a very long conversation. I'd notice, but it
wouldn't interrupt my work. I can't easily picture a conversation with 200 tables. I might read tall queued prompts
while the agent writes, but rarely under a huge conversation.

#### Decision

Leave all four. Reopen one only if somebody meets it in real use.

#### Why

The frequent actions became dramatically faster. What remains needs an extreme conversation, an occasional action, or
both.

- **Many tables:** still more than twice as fast as before. Going further risks the keyboard order of table buttons.
- **Width and reconnecting:** this did get slower, but it is a single pause. Avoiding it means keeping the memory this
  work saved.
- **New output near the limit:** 13–17 ms is hard to see. The skipped work adds a second way to build the same rows,
  which is a lasting source of subtle bugs.
- **Tall queued prompts:** no worse than before, and what you see is correct. The fix changes what stays in place while
  reading.

#### What the user would still run into

- A pause of roughly half a second to a second when resizing, opening or reconnecting to a conversation of thousands of
  lines. Dragging the divider there may look jerky.
- Stutter with hundreds of tables.
- Occasional brief hitches from new output near the size limit, or while reading tall queued prompts.

None is fundamental. More caching or incremental layout would remove them. A typical user would rarely meet them, and
nothing is lost.

#### Doubts

Nobody has tried dragging the divider in a very long conversation. If that feels bad, the resize case deserves another
look first.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I scroll, type and watch output all day, and that is now quick. Sometimes I drag the divider. In an ordinary
conversation I expect that to feel fine. In a huge one it may trail my pointer for a moment, which I'd notice but could
live with. Hundreds of tables, or a pane full of queued prompts, I'd hardly ever see.

#### Decision

Leave all four, and try dragging the divider during the Mac check in Q1. Plan resizing work only if that feels bad.

#### Why

B is right that resizing is the one ordinary action that got clearly slower, and that nobody has tried a continuous
drag. The first step in B's plan is to measure it, and to stop if it feels acceptable. A minute on a Mac answers that
without a plan.

The numbers don't suggest an urgent problem. At 400 lines, a width change took 36 ms on the slower test machine. On the
faster one, the two large cases that were repeated took about a third of the time. At thousands of lines, dragging was
already slow before this work, at roughly a quarter to three quarters of a second per change.

The other three need unusual conversations, and fixing them adds subtle machinery.

#### What the user would still run into

- Choppy dragging, and pauses of up to about a second when resizing, opening or reconnecting to conversations of
  thousands of lines.
- Stutter with hundreds of tables.
- Brief hitches from output near the size limit, or while reading tall queued prompts.

None is fundamental. Skipping measurements during a drag, or keeping more layout, would remove much of it. A typical
user would seldom meet these.

#### Doubts

If day-long conversations often reach thousands of lines, the pauses matter more than I assume.

#### What changed

B's argument turned the drag from a doubt into something to try. It didn't change my option, because a plan should
follow evidence that the drag feels bad.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I drag the sidebar narrower to give a long answer more room. If the divider trails my pointer or the whole window stops
responding, I notice immediately. I mind a short wait when reopening a long session less. While the agent writes, I
expect to be able to type my next instruction.

#### Decision

Plan a focused follow-up on resizing long conversations. Measure continuous dragging with realistic conversations and
keep the pane responsive through the drag. Leave the other cases alone for now, with streaming checked again when Codex
arrives.

#### Why

Resizing is the one ordinary interaction here that got substantially slower. Even 400 short entries took 36 ms for a
width change, up from 13 ms. The measurements alternated settled widths. Nobody established how a continuous drag feels.

I would investigate avoiding repeated measurements at intermediate widths while preserving the reading position and
accurate scrolling when the drag ends.

The other cases have weaker claims. Two hundred separate tables require an unusual answer history. The 8,000-entry
example alternates 4,000 prompts with replies. At 400 entries, new output took 1.6 ms. Incrementally interpreting
unfinished replies adds considerable complexity.

#### What the user would still run into

Opening or reconnecting to a very long session can pause for around a second. Avoiding that would require retaining or
recovering more layout information. It could bother someone repeatedly switching between long sessions.

Hundreds of tables can still stutter. A long queue filling the pane can also slow incoming output while someone reads
inside it. Both require more specialized handling of keyboard navigation or reading position.

#### Doubts

Continuous dragging might already feel acceptable. I would stop the follow-up there if it does.

Option: B Confidence: unsure Limits: avoidable

### Q2: B, final answer

#### As the user

I drag the sidebar narrower to read a long answer. If the divider falls behind my pointer, I notice. I also switch among
sessions throughout the day, so repeatedly waiting for a long conversation to reopen could bother me. Most of my time,
though, goes into reading, scrolling and typing.

#### Decision

Leave all four cases alone for now. Include continuous divider dragging and returning to a long session in the Mac
check. Revisit resizing first if it feels sluggish.

#### Why

The measurements establish that changing width became more expensive. They don't establish how a continuous drag feels.
Even the 36 ms measurement for 400 entries includes settling the window after a discrete change. The faster machine also
substantially reduced the measured costs.

The Mac check already has a reason to happen. Trying these interactions there will give us better evidence before
committing to changes that could disturb scroll position or increase memory use.

Hundreds of tables are an unusual conversation shape. New output at 400 entries takes about 1.6 ms. Reading inside a
pane full of queued prompts while output arrives above them is possible, but requires several conditions together.

#### What the user would still run into

Very long conversations can pause on opening, reconnecting or resizing. Hundreds of tables, rapid output near the
history limit and unusually tall queues can still cause stutter. All are avoidable through additional caching, more
selective layout work or changes to how table controls and queued prompts participate in scrolling. None yet looks
frequent enough to justify that complexity.

#### Doubts

Repeatedly switching between long sessions could make opening costs more important than the measurements suggest.

#### What changed

I previously wanted a separate resizing follow-up. The proposed Mac check supplies the missing evidence without
committing to that work. I would use it first.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

In an ordinary session, scrolling, typing, and watching the agent work now feel snappy even in a huge conversation or a
2,000-row table. I would rarely end up with 200 separate tables in one chat, or queue enough prompts to fill an entire
pane and then scroll halfway through them while the agent streams. I might occasionally resize the window or reopen a
very long all-day session, and if that pauses for half a second I would notice, though far less than stuttering on every
scroll or spinner tick.

#### Decision

Leave all four remaining slower edge cases alone unless real-world use actually runs into one of them.

#### Why

Viewport rendering already eliminated the continuous 4 Hz and scrolling bottleneck (283 ms to 5 ms for a 2,000-row
table; 480 ms to 1.3 ms for 8,000 lines, and ~1 ms on faster arm64 hardware). Each remaining case hits diminishing
returns against high inherent complexity:

1. **200 small tables (~45–55 ms):** Requires unmounting table headings/buttons while preserving exact Tab order
   (`focus::scroll_region`), for a conversation shape almost nobody hits.
2. **Resize/reconnect/open in 4,000–8,000 plain lines (~0.5–1.1 s cloud; ~0.34 s faster arm64):** At 400 lines resize is
   only 36 ms, and tables actually got 2× faster on resize. Avoiding full remeasurement requires abandoning exact
   offscreen heights (estimated scroll extents with thumb jitter) or debouncing resize drags; worth revisiting only if
   Mac resizing actually feels bad.
3. **New output near the 8,000-line cap (~13–17 ms median, 1.6 ms at 400 lines):** Adding Stage 5 incremental layout
   reuse introduces a second Markdown/table layout path and subtle invalidation bugs for near-ceiling conversations.
4. **Tall queued prompts (> pane height) scrolled mid-list during output:** Each queued prompt renders only its first
   non-blank line (`view.rs::waiting_prompt`), so hitting this needs four rare conditions at once (`Geometry::end_above`
   returning false while `index.settled` is false).

#### What the user would still run into

- Resizing the pane, reconnecting, or reopening a near-limit plain-text conversation (4,000–8,000 lines) pauses briefly,
  and dragging a window edge or divider in such a conversation will feel choppy. Removing this is avoidable (debouncing
  offscreen remeasurement during drags or switching to estimated offscreen heights), but typical sessions are much
  shorter and resizing at 4,000–8,000 lines is infrequent.
- Conversations with hundreds of tables, rapid streaming right at the 8,000-line limit, or scrolling inside pane-tall
  queued prompts while output arrives can still stutter. All are avoidable (virtualized table stops, incremental layout
  reuse, or preserving the prior-frame end check in `Geometry::end_above`), but none is likely to bother a typical user.

#### Doubts

On an all-day 4,000+ line session, switching back to an idle session destroys and recreates `DirectAgentView`
(`session_pane.rs`), paying the full open cost (~0.5–0.9 s on the cloud machine) every switch. If daily use makes
long-session switching feel sluggish, that would justify revisiting cold open/resize.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

Scrolling, typing, and watching a working agent are now fast even in huge conversations and 2,000-row tables. Resizing
the window or sidebar in a massive 4,000–8,000 line plain-text session may pause briefly, and I would notice if dragging
the divider felt sticky—but I resize far less often than I scroll or type, and I rarely have 200 tables or pane-tall
queued prompts while scrolled up.

#### Decision

Leave all four slower edge cases alone unless real usage—starting with dragging the divider in a long conversation
during the Mac check—shows one actually bothers users.

#### Why

Member B's strongest point is that pane resizing in plain text got slower (36 ms vs 13 ms at 400 lines; 0.5–1.0 s vs
0.26–0.76 s at 4,000–8,000 lines on the cloud machine) and continuous dragging was not measured. Still, planning a
follow-up now puts design work ahead of evidence: on faster arm64 hardware closer to a modern Mac, 8,000-line resize
took 339 ms (so 400 lines is ~10–12 ms), 2,000-row tables actually got 2× faster on resize (125 ms), and 8,000-line
plain-text dragging was already sluggish before this plan.

Avoiding intermediate remeasurements during drags requires debouncing `Room` invalidation and carefully managing
unmeasured offscreen heights without breaking `Gap` blank-space invariants or scroll anchoring. Testing live divider
dragging takes seconds during the Mac check already planned in Q1; if it feels bad, we can plan a targeted fix with real
evidence. The other three cases (200 tables, 13–17 ms near-limit streaming, and pane-tall queued prompts) are rare or
tiny in ordinary sessions.

#### What the user would still run into

- Resizing, reconnecting, or reopening a near-limit plain-text conversation (4,000–8,000 lines) pauses briefly, and
  continuous divider dragging there may feel choppy. Avoidable via debounced offscreen remeasurement or estimated
  heights, but infrequent and brief on fast desktop hardware.
- Conversations with hundreds of tables, streaming right at the 8,000-line cap, or scrolling inside pane-tall queued
  prompts during output can still stutter. Avoidable, but rare for a typical user.

#### Doubts

If the Mac check shows continuous divider dragging feels sluggish even in mid-sized conversations, resize debouncing
should become the first follow-up.

#### What changed

Nothing changed in option, confidence, or limits. I addressed Member B's resize-drag argument directly: even Member B
notes continuous dragging might already feel acceptable, so checking it on a Mac first beats planning a subtle geometry
change speculatively.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I've scrolled up to read and I widen the pane or hide the sidebar. I want to keep my place. With ordinary paragraphs,
the text shifts by a line or so and I find it at once. In one enormous paragraph, perhaps a long dictated prompt, I
could land just past what I was reading and would scroll up a little. That is a brief annoyance.

#### Decision

Leave it. Keep holding the start of the paragraph or table row at the top of the view.

#### Why

This work already improved the common case: conversations without tables used to lose your place entirely. What is left
needs an unusually long paragraph, a reader deep inside it, and a large width change at that moment. The text ends up
close by, and nothing is lost.

Holding the exact word means tracking a position inside wrapped text through every resize. That is subtle work for a
small gain. If someone does complain, try a simpler idea first: keep the reader at the same fraction of the paragraph,
so someone halfway through stays about halfway through. That would be close enough and shouldn't need word tracking.

Queued prompts are usually short and sit near the bottom, so losing your place there matters even less.

#### What the user would still run into

- After a large width change deep in a very long paragraph, you may need to scroll back a little.
- Queued prompts you're reading can move when the width changes.

Neither is fundamental. The proportional approach would mostly remove the first, and holding a place among the queued
prompts would remove the second. A typical user would seldom see either or be bothered.

#### Doubts

People who dictate long prompts as one paragraph may meet this more often than I assume.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I widen the pane while reading back. Usually my place holds. Deep inside one enormous paragraph, I might land just past
it and scroll up a little to find my sentence. I'd be mildly annoyed and then carry on.

#### Decision

Leave it. Keep holding the start of the top paragraph or table row, and don't add special handling for queued prompts.

#### Why

B's idea is much smaller than tracking exact words, and I took it seriously. But it only partly helps. If I was in the
middle of a long paragraph, seeing its last line still means scrolling back to find my sentence. It adds a rule and
saves little of the effort.

If this ever proves annoying, holding the same fraction of the paragraph would serve the reader better at similar cost.
Someone halfway through would stay about halfway through. It must apply only when the width or text size changes, so
that new output doesn't move the reader.

Queued prompts each show as a single line, as C notes. Losing your place among them takes a long queue and a resize at
the same moment, and finding it again is easy.

#### What the user would still run into

- After a big width change deep in a very long paragraph, you may have to scroll back a little.
- Queued prompts can shift when the width changes.

Neither is fundamental. Holding the fraction would mostly fix the first, and giving queued prompts a held place would
fix the second. A typical user would rarely notice either, and nothing is lost.

#### Doubts

People who dictate long prompts as a single paragraph may meet this more often.

#### What changed

B showed that there is a cheap middle ground, so cost is no longer my main argument. Rarity and the small benefit are.
C's point about one-line queued prompts strengthened my view on those.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I widen the window because an agent’s explanation is difficult to read in a narrow pane. Suddenly I’m looking at the
next paragraph. I scroll back to find the sentence I was reading. With a long list of instructions waiting to run, I’d
similarly expect the instruction I was checking to stay visible.

#### Decision

Keep the paragraph or table row I was reading at least partly visible when it shrinks, without promising to preserve the
exact word. Keep a queued prompt in view by its identity while it remains queued.

#### Why

The present rule preserves the position of the start of a paragraph even when that puts its last line above the window.
Farhelm already knows the row’s new height. Limit the adjustment so that at least its last readable line remains below
any pinned heading.

The queued prompts have identities of their own. Including them in the reading-position calculation would also give
Farhelm somewhere to hold steady when output arrives above them. That is worth doing alongside the resizing follow-up.

Exact word tracking is a much bigger commitment, particularly in a table where several cells wrap independently and
Farhelm doesn’t know which one I’m reading.

#### What the user would still run into

Inside an exceptionally long paragraph or cell, I might still need to scroll back several lines. Tracking a visible
character through wrapping would improve that, but the troublesome case requires being well inside one long row and
substantially changing its width.

A prompt that has already been taken from the queue cannot stay there.

#### Doubts

Keeping the last line visible may still be disorienting in unusually tall rows. I would check that with real examples
before investing in word tracking.

Option: other Confidence: unsure Limits: small

### Q3: B, final answer

#### As the user

I widen a narrow pane halfway through a long explanation and find myself reading the next paragraph. I scroll back to
find my sentence. That is annoying, especially with a long dictated prompt, but I still have everything I was reading.

#### Decision

Keep holding the start of the paragraph or table row in place. Leave queued prompts and more precise reading-position
tracking alone for now.

#### Why

The current behavior covers ordinary paragraphs, lists, code and tables reasonably well. The remaining problem becomes
substantial when a single row wraps over many lines and the width changes considerably while I am reading inside it.

My earlier proposal to keep the last line visible would prevent the paragraph disappearing entirely. It would still
leave me searching for my sentence. It also introduces another scrolling rule whenever a row shrinks, including during
repeated resizing.

Queued prompts normally show only their first nonblank line, though a single long line can wrap enough to fill the pane.
Giving them independent reading positions would require handling prompts that move from sending to queued, get retracted
or start running.

#### What the user would still run into

A large width change can move a long paragraph past the top of the view or shift queued prompts. Both are avoidable.
Preserving a relative position inside the paragraph could help without tracking individual words. Queued prompts could
participate in the same position tracking as conversation rows. A typical reader would encounter neither problem often.

#### Doubts

Frequent users of long dictated prompts may value this more.

#### What changed

The strongest objection to my earlier proposal is that keeping one line visible does little to preserve the actual
reading position. Without a resizing follow-up already justified, I would leave both cases alone.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

When I scroll up to read earlier output and widen the pane to give wrapped text more room, I expect what I am reading to
stay on screen. Most of the time, keeping the top visible line or table row anchored does exactly that—which is already
much better than before, when plain-text conversations drifted away on every resize. Only if I am scrolled deep into a
single unusually huge paragraph—or reading queued prompts below the conversation—and widen the pane dramatically would
my reading spot jump past the top of the screen, and a small scroll up brings it right back.

#### Decision

Keep row-start anchoring on resize, and leave exact mid-paragraph and queued-prompt anchoring alone.

#### Why

Normal agent output consists of short paragraphs, bullet points, single-line code rows, and table rows, so row-start
anchoring already keeps the user's place in almost every real resize. Jumping past your spot requires a single logical
row taller than your offset from the top of the viewport combined with a large widen—a rare annoyance with trivial
recovery (scroll up slightly, nothing lost).

Anchoring exact words inside a wrapped paragraph would require querying GPUI's shaped-line wrap layout for the visible
byte offset before resize, re-shaping at the new width to compute the new pixel inset, and reconciling styled/escaped
spans and links. Anchoring queued prompts would require bringing local waiting rows into `Geometry` and `SinceDraw` with
their own identities. That is significant inherent complexity for a rare edge case.

#### What the user would still run into

- If you are scrolled deep inside a single giant wrapped paragraph and widen the pane sharply, the paragraph can shrink
  above the viewport and leave you reading what follows it. Nothing fundamental prevents character-offset anchoring in
  prose (though in multi-column tables, choosing which column's words to hold is inherently ambiguous). Removing it in
  prose is avoidable by tracking shaped-line wrap offsets, but a typical user will rarely hit a single paragraph tall
  enough for this to matter.
- Queued prompts below the conversation can still shift when widening the pane. Avoidable by tracking local rows in the
  geometry index, but rare and minor.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

When I scroll up and widen the pane to make text easier to read, holding the start of the top visible paragraph or table
row keeps my place almost every time—already a big improvement for plain-text conversations that used to jump away on
every resize. Only if I am scrolled deep inside a single giant paragraph, or reading queued prompts below the
conversation, would widening shift me past what I was reading, and a small scroll back recovers it immediately.

#### Decision

Keep row-start anchoring on resize, and leave both mid-paragraph anchoring and queued-prompt anchoring alone.

#### Why

Member B's idea—clamping a shrinking anchored row so at least its last readable line stays in view, without full
character-offset tracking—is much simpler than exact word tracking, and Member A's proportional-position idea is neat
too. Either would be a nice touch if a resize follow-up ever happens.

On its own, however, this does not warrant a follow-up plan. Ordinary replies use short paragraphs, bullets, code lines,
and normal table rows, so a single row tall enough to vanish completely above the viewport on widen is rare and has
trivial cost (scroll up slightly; nothing is lost). Member B's second half—tracking queued prompts by identity—is
noticeably heavier because `local_rows()` sit outside `RowCache`, `Geometry`, and `SinceDraw`, so anchoring them means
adding identity and transition tracking across all three for a rare case where queued prompts exceed the pane height.
Without a Q2 resize follow-up to ride along on, neither justifies its complexity.

#### What the user would still run into

- Widening the pane sharply while scrolled deep inside an unusually tall single paragraph can leave you just past it.
  Avoidable (via last-line clamping, proportional offset, or shaped-line word tracking in prose; multi-column tables
  remain inherently ambiguous about which column you were reading), but rare and trivial to scroll back from.
- Queued prompts below the conversation can move when widening the pane. Avoidable by indexing local rows in `Geometry`,
  but rare and minor.

#### Doubts

Users who regularly dictate very long single-paragraph prompts could hit the shrinking-paragraph jump more often; if
that comes up in practice, last-line clamping or proportional anchoring is an easy fix later.

#### What changed

Nothing changed. Member B's last-line clamp is a smarter design than word tracking, but since Q2 needs no resize
follow-up right now, neither it nor adding queued prompts into geometry tracking is worth planning on its own.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I open a long conversation, scroll, copy, open a heading, follow a link and pan a wide table. I expect it to look and
act as it did, only faster. I'd care a lot about blank areas, missing rows or a jumping view. None has been reported.

#### Decision

Nothing else needs to happen beyond the Mac check in Q1.

#### Why

The main danger of drawing only nearby rows is that something goes missing. That was tested directly: long random
sequences of scrolling, resizing, selecting, copying and new output gave the same result with every row drawn and with
only the nearby ones. The landing's reviewers also found no wrong or missing row.

Two small things remain:

- No test pans a table sideways while rows are left out. A reviewer read that code and saw no fault. The steps could be
  added when someone next changes those tests, but they don't justify a plan.
- Pressing on a link, scrolling far away and back with the button held, then letting go does nothing. I can't picture
  anyone doing that by accident, and clicking again works.

The older finding about a table heading that could make text jump was already dropped by the maintainer, according to
the landing report.

#### What the user would still run into

- The cancelled click described above. It isn't fundamental, since the pressed row could be kept drawn, but a typical
  user would never meet it.

#### Doubts

The landed version hasn't been used with a real agent or on a Mac. The Mac check should therefore include ordinary
scrolling, copying and panning a wide table, not only VoiceOver.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I pan a wide table sideways and scroll down through it. I expect every value to stay under its heading, because a value
in the wrong column could mislead me without looking broken. Otherwise I expect everything to look as before, only
faster.

#### Decision

Nothing else needs to happen beyond the Mac check in Q1, which includes panning a wide table and scrolling through it.

#### Why

B's worry is the right one to have, since a misplaced value would be a silent error. But all rows of a table take their
sideways position from one shared value, so a single row can't easily end up out of step. Reviewers found no fault
there.

The existing coverage is also a little better than described. The random comparison compares the position of everything
in view with and without rows left out, and its steps include Tab and the Right key, which can pan a focused table. It
doesn't guarantee that a pan happens, so B's gap is real but narrower.

A deliberate pan step would be a sensible addition when someone next changes those tests. It doesn't need its own task
now.

C's concern about everyday Mac tools is serious, and I've placed it in Q1 so that it is decided once.

#### What the user would still run into

- Pressing a link, scrolling it far away and back with the button held, then releasing does nothing. This isn't
  fundamental, since the pressed row could be kept drawn. It is harmless, and a typical user would never do it.

#### Doubts

If the maintainer wants the pan test now, it is cheap and harmless. I just don't think it changes what users get.

#### What changed

B made me look at what the random comparison really does. That left me less worried about the gap, so I keep my option.
B, C and I agree that no defect is known.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I scroll sideways to compare the last two columns of a wide table, then scroll down several screens. I expect every new
row to line up with the headings I can still see. A value under the wrong heading could give me the wrong answer without
anything obviously looking broken.

#### Decision

Add a focused check now that scrolling vertically through a long table preserves its sideways position, including when
scrolling back. I see no other immediate fix beyond the preceding questions.

#### Why

This is a normal way to use a wide table. The existing sideways checks either use short tables or inspect a window that
draws everything. The test that explicitly checks sideways movement in a long table connects a simulated screen reader
first, which also restores full drawing.

The implementation gives newly drawn rows the same sideways position as the heading. I found no evidence of a defect.
But the existing comparison between partial and full drawing makes it inexpensive to check this deliberately. Verify
that rows really were omitted, then compare cell positions and link targets as they come back into view.

The older concern about a pinned heading at one precise fractional height was already considered and dropped by the
maintainer.

#### What the user would still run into

Pressing a link or expandable heading, scrolling it far away and back while holding the button, then releasing can
cancel the click. Preserving it would mean remembering the press across disappearance and verifying the target again.
That unusual gesture is easily retried, and cancellation is safe.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I pan across a wide table to compare its last two columns, then scroll down several screens. I expect newly appearing
values to line up with their headings. If they didn't, I could draw the wrong conclusion without realizing anything had
gone wrong.

#### Decision

Add one focused automated check now for sideways scrolling followed by vertical scrolling through a long table. Include
ordinary scrolling, copying and trackpad panning in the Mac tryout. No further product change is warranted.

#### Why

The current implementation uses the same horizontal position for the heading and every newly drawn row. I found no
defect.

There is still a specific gap in the evidence. The existing sideways checks don't establish that newly appearing rows
are positioned correctly while distant rows are omitted. The manual Mac check could also inadvertently run with
everything drawn if another utility has activated accessibility.

The existing deterministic comparison that scrolls between two tables already checks visible positions against full
drawing and counts omitted rows. A similar sequence can deliberately pan a wide table, verify that it moved, then scroll
out and back. It needs no new testing machinery or broader randomized testing project.

#### What the user would still run into

Pressing a link or expandable heading, scrolling far away and back with the button held, then releasing can cancel the
click. Remembering and rechecking the original target would avoid it. The gesture is unusual and clicking again is safe.

#### Doubts

None.

#### What changed

I agree that the Mac check should cover ordinary interactions. The permanent Mac fallback makes it less certain that a
manual check exercises the optimized behavior, which strengthens my preference for one automated comparison.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I use Farhelm on a Mac without a screen reader, alongside everyday Mac tools like a window manager, launcher, password
manager, or dictation. After an update promising fast long conversations, I expect them to stay fast—and I expect
dragging the sidebar divider or window edge to feel smooth. If an everyday Mac utility silently disabled the speedup for
my entire window without telling me, I would think the speedup never worked.

#### Decision

Do no code follow-up right now, but expand the manual Mac check beyond VoiceOver to verify whether everyday macOS
utilities trigger the permanent full-render fallback for non-screen-reader users, and to feel how live pane resizing
behaves in a long conversation on a Mac.

#### Why

Beyond Q1–Q3, the implementation itself looks sound: the landing leftovers—no automated horizontal-pan step in the
randomized parity test, and cancelling a click if you scroll a pressed link far away and back with the button held—are
low-risk or harmless (`table_row` reads the table's single `grid.offset` uniformly for newly entering rows).

However, inspecting `vendor/gpui_platform_macos/src/window.rs` revealed a risk that reaches beyond screen-reader users:
macOS's `accesskit_macos::SubclassingAdapter` has no deactivation handler, so the first time _any_ macOS accessibility
client queries Farhelm's view (such as launchers, clipboard/text tools, password managers, or dictation querying the
focused element), `window.is_a11y_active()` flips `true` permanently for that window and silently turns off viewport
rendering in `DirectAgentView::reach()`. Because everything ran only on headless Linux, neither that trigger nor live
divider dragging has been observed on a Mac. Checking on real hardware first avoids building a speculative workaround
before confirming whether common Mac tools actually trigger it.

#### What the user would still run into

- Everyday Mac users running common accessibility-based utilities could silently lose viewport rendering for the life of
  the window. Nothing fundamental requires this—checking which queries actually require full rendering or avoiding
  sticky fallback would remove it—and a typical Mac power user could plausibly run into it and be bothered.
- Horizontal table panning while rows are omitted has no automated parity test. Avoidable by adding a pan step to
  `tests/reach.rs`, and small since all rows share one offset.
- Holding the mouse button on a link or heading, scrolling it far out of view and back, and releasing now cancels the
  click. Avoidable, and small (harmless).

#### Doubts

Without a Mac here, I cannot confirm whether common utilities like Rectangle or Raycast hit the `NSView` subclass
(triggering `request_initial_tree`) or only `NSWindow` attributes. That uncertainty is exactly why a quick Mac check
should precede any code change.

Option: other Confidence: confident Limits: avoidable

### Q4: C, final answer

#### As the user

In a long conversation, I scroll, copy, open work groups, follow links, pan wide tables, and drag the sidebar divider. I
expect everything to stay aligned and behave identically to before, just faster, with no blank holes or mismatched table
columns.

#### Decision

Nothing else needs to happen beyond the manual Mac check in Q1—which should also cover ordinary scrolling, copying,
wide-table panning, and live divider dragging on real hardware. No code or test follow-up is needed now.

#### Why

The randomized parity suite, continuous two-table scroll check, and landing reviews found no missing rows, blank gaps,
or behavioral drift.

Member B's strongest point is that no automated test verifies horizontal table panning while rows are omitted. Checking
`crates/gui/farhelm-gui/src/direct_agent/view.rs` (`table_row`) confirms every row—whether previously drawn or newly
entering reach—is built fresh with `.ml(-grid.pan)` from the table's single shared `Grid`. There is no per-row cached
horizontal offset that could fall out of sync when a row leaves and re-enters reach. Adding a horizontal-pan step to
`tests/reach.rs` is a fine opportunistic cleanup the next time someone touches those tests, but does not justify a
standalone fix and review cycle now.

The other landing leftover—holding a mouse button on a link, scrolling it far out of reach and back, then releasing
cancels the click—is harmless. And the sticky macOS accessibility risk from everyday Mac utilities is now explicitly
covered by Q1's Mac check.

#### What the user would still run into

- Horizontal table panning while rows are omitted has no dedicated automated test. Avoidable by adding a pan step to
  `tests/reach.rs`, and small because all rows read the same `grid.pan` offset.
- Pressing a link or heading, scrolling it far away and back with the button held, then releasing cancels the click.
  Avoidable, and small (harmless).

#### Doubts

None.

#### What changed

Moved from `other` (`Limits: avoidable`) to Option A (`Limits: small`), aligning with Member A: now that Q1 explicitly
scopes the Mac check to cover everyday macOS utilities and sticky activation (and Q2 covers checking divider-drag feel
during that same Mac check), Q4 no longer needs a duplicate `other` recommendation. I rejected Member B's Option C
because code inspection confirms newly drawn table rows share `grid.pan` directly with no per-row pan state to drift.

Option: A Confidence: confident Limits: small
