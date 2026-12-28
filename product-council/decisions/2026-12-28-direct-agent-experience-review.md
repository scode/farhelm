# Should streaming performance be investigated now?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-agent-experience
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Start measuring long conversations in parallel or finish the four queued improvements first?

## As the user

I type a correction as an agent streams a long reply. I care how quickly my words appear.

## Decision

**Next step (confident)** Finish context usage, work indentation, agent names and web links first. Reassess in daily
use. Measure latency if lag shows up or before adding another agent. Very long chats can still stutter, an avoidable but
likely uncommon problem. Claude stays in the terminal for now.

## Why

The simulated 28 ms figure combines work for output and typing near the history limit. It doesn’t measure how long a key
takes to appear. The same view is changing now.

## Where the members differed

B initially wanted measurements now because the queued changes won’t establish latency. A and C persuaded B to wait for
a more stable view. All agreed on when to measure.

## Members' answers

### A, first answer

#### As the user

I ask Codex for something big, and while its answer streams in I type my next message. In an ordinary conversation,
typing should feel immediate. In an enormous one, letters might appear a frame or two late while text arrives, and I
doubt I'd notice. I'd notice more if I couldn't tell which agent I was talking to, couldn't open a link from its label,
or lost replies among the work summaries. The queued work fixes those.

#### Decision

Finish the four queued improvements, then use Codex and Antigravity normally and reassess. Don't start a speed
investigation now. Start one if typing or scrolling visibly lags, or before adding another agent to this view.

#### Why

- **The slow figure is close to the worst case for row count.** The view keeps at most 8,192 items. With 400 rows,
  typing during output took about 9 ms at p95.
- **Part of the suggested fix exists.** Updates already waiting are applied together before a redraw. The remaining cost
  is laying out the whole conversation again after each change. Avoiding that adds subtle states around selection,
  folding and scroll position.
- **The queued work is nearly done.** Three plans are complete and awaiting landing, and the fourth is in progress. None
  depends on this measurement.

#### What the user would still run into

- Typing and scrolling may be slightly less smooth, with higher processor use, while output streams into a huge
  conversation. Nothing fundamental requires this. Removing it means reusing the layout of unchanged history. A typical
  user is unlikely to be bothered.
- Claude stays in its terminal until its separate decision.

#### Doubts

The typing-during-output test used only plain rows on Linux. Large tables or a slower Mac could be worse. While checking
history, I also saw the opening of an earlier, unreviewed council record on this effort that is missing from this copy.
I didn't rely on it.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I type a correction for Codex while its answer is still arriving, or scroll up to check something it said earlier. I
want letters to appear at once and my place to hold. In an ordinary conversation I'd expect no trouble. After days in
one conversation full of tables, I might see a stutter, and that would bother me. Nobody has reported it yet.

#### Decision

Finish the four queued improvements first, with no parallel investigation. Then reassess after ordinary Codex and
Antigravity use. If typing or scrolling lags, measure that delay next. Check it anyway before adding another agent to
this view.

#### Why

An investigation now could time simulated output separately from typing and estimate when Farhelm falls behind. A
simulation alone couldn't establish how a Mac feels or how live Codex paces its output.

We already know new output makes Farhelm go through the whole conversation again. We also know the ordinary cases are
cheap: 9 to 12 ms of combined work at p95 with 400 rows. More simulation would refine the threshold without showing
whether people reach it.

Waiting costs little. Three plans are complete and the fourth is in progress. Two of them change how replies are drawn
or clicked, so measuring afterwards describes what people will use.

#### What the user would still run into

- Typing or scrolling may stutter during output in very large conversations, especially ones with hundreds of tables.
  Nothing fundamental requires this. Removing it means reusing unchanged history. Typical users are unlikely to reach
  that size, and no work is lost.
- Claude stays in its terminal until its separate decision.

#### Doubts

If long conversations with many tables are common, B's order is better. As I said before, I saw the opening of an
unreviewed council record on this effort and didn't rely on it.

#### What changed

My choice didn't, but two of my reasons were wrong. B and the chair are right that 28 ms is processor work, so my "frame
or two late" was unsupported. I also called that case close to the worst. An earlier report measured 57 ms median and 91
ms p95 per update with 200 small tables. B's best argument is that the queued work won't answer this. That's true, but
it supports measuring after a sign of trouble, not before these changes land.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I come back to a busy Codex session, scroll up to check an earlier answer and start typing a correction while the agent
is still working. I want to see each letter as I type and keep my place while new text arrives. Having to wait for the
agent to finish before I can comfortably steer it would defeat much of the point of steering.

#### Decision

Continue the four queued improvements and separately investigate whether incoming replies make typing or scrolling
sluggish in Codex and Antigravity. Decide on a fix from those results. Keep Claude implementation a separate decision.

#### Why

The earlier speed work made reading unchanged conversations much cheaper. Incoming text still makes Farhelm revisit the
retained conversation, even when I'm reading something much earlier.

The reported 28 ms measures CPU time for an input, a four-byte update and all resulting frames together. It doesn't tell
us how long I waited to see a letter. Farhelm already groups updates that arrive together. The simulation let each pair
finish before delivering the next.

Measure input-to-display delay and scrolling smoothness with independently timed output, including bursts, ordinary work
groups and long replies. Compare following the latest answer with reading earlier work. The queued changes won't answer
this question. If ordinary sessions stay responsive, stop there.

#### What the user would still run into

Any existing stutter remains during investigation. Removing it could require reusing more of the unchanged conversation
during updates. The strongest evidence comes from an unusually long example containing 4,000 prompt-answer pairs. At 400
entries the paired typing and scrolling costs were under 13 ms at the 95th percentile.

#### Doubts

Real output may already arrive in groups that make the extra work imperceptible. That's a good reason to measure before
changing anything.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I scroll back to check an earlier answer while Codex is working and type a correction. I want the letters to appear
immediately and the conversation to stay where I'm reading. I'd be bothered if the app regularly fell behind while the
agent was writing.

#### Decision

Finish the four queued improvements and reassess responsiveness once they land. Start a separate investigation if
ordinary use reveals lag, or before extending the conversation view to another agent.

#### Why

The 28 ms figure measures combined CPU work across all frames caused by one input and one update. Each pair finished
before the next began. Farhelm already groups updates waiting together, so the experiment leaves open how often input
actually waits behind output.

An investigation could establish which combinations of conversation size and output frequency cause visible delay. It
would need independently timed input and output, measuring time until letters appear and scrolling smoothness. Another
simulation alone couldn't establish how frequently users encounter those conditions.

Three queued changes are complete and the fourth is underway. Two change how conversations are laid out or processed.
Measuring the resulting view would give us a more useful baseline, and no pending decision needs an earlier result.

#### What the user would still run into

Long conversations may still stutter during rapid output. Avoiding that could require reusing more of the unchanged
conversation layout. The strongest evidence comes from 4,000 prompt-answer pairs, close to the retained item limit. At
400 entries, paired typing and scrolling each took under 13 ms at p95.

#### Doubts

A few long, complex replies could cause trouble much sooner than the plain-text example suggests.

#### What changed

I moved from A to B. The others convinced me that starting before the queued work settles buys little. I disagree that
the existing measurements establish ordinary sessions feel fast.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

In everyday Codex and Antigravity sessions, the friction I notice is missing Codex context usage, expanding replies to
click web links, seeing which agent owns the prompt, and scanning replies past work summaries—all already queued. I also
type corrections and scroll back while an agent streams; I'd care if that stuttered, though normal sessions feel snappy.

#### Decision

Continue with only the four queued improvements and leave the measured streaming costs alone for now. Reassess once
those four land, using real daily use to decide whether streaming needs work, whether to pause the effort, or whether to
start Claude.

#### Why

The queued plans address real-use friction—three are complete and web links is in flight. A separate synthetic
investigation now would overlap `direct-agent-web-labels` and `indent-work-summaries` in `transcript.rs` and `view.rs`
without revealing real provider chunk sizes or Mac feel, and Claude isn't next anyway.

Existing numbers already show ordinary sessions stay quick during streaming (5.5–12.2 ms p95 paired typing/scrolling at
400 rows; 5.4–11.1 ms per update with 200-row tables). The 28 ms p95 cost appeared only near the 8,192-item cap under
forced per-keystroke deltas because `refresh_rows` reruns `Transcript::layout` across prior items. Incremental layout or
burst coalescing adds real complexity and should wait for real-use evidence.

#### What the user would still run into

- Typing or scrolling during rapid streaming in a very long conversation (thousands of visible rows or hundreds of
  tables) can stutter. Nothing fundamental requires this—reusing laid-out finished turns or coalescing deltas would
  remove it—but folded work keeps typical sessions much smaller, so this is small before reassessment.
- Claude stays terminal-only until decided separately; small since terminal Claude works.

#### Doubts

Real Codex sessions with many long replies or large tables could feel sluggish while streaming on a 120 Hz Mac; if so,
incremental transcript layout should come right after the queued work lands.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

While Codex or Antigravity streams a reply, I want to scroll back and type a steering correction without lag. In
ordinary sessions that already feels snappy; the friction I hit today is the four queued improvements—Codex context
usage, clicking links from their labels, seeing which agent owns the prompt, and indenting work summaries.

#### Decision

Do not run a parallel streaming investigation before the four queued changes settle. Land them first, then reassess from
real daily use—running a targeted latency check only if real sessions feel sluggish or before adding another agent like
Claude.

#### Why

A synthetic investigation would establish actual keystroke-to-frame and scroll delay under independently paced streaming
with long replies, tables and folded work, and show how well `DirectAgentView::open`'s `try_recv()` batch drain absorbs
bursts. It still couldn't establish live provider chunking, Mac feel, or real session lengths.

Running it in parallel now targets `transcript.rs` and `view.rs` right before `direct-agent-web-labels` and
`indent-work-summaries` settle—three queued plans are already complete and the fourth is in flight. Since 28 ms p95 is
combined output, input and frame CPU near the 8,192-item cap (and under 13 ms p95 at 400 rows), waiting for the queue to
settle avoids churn at almost no cost.

#### What the user would still run into

- Typing or scrolling during rapid streaming in a very long conversation (thousands of visible rows or hundreds of
  tables) can stutter. Nothing fundamental requires this—reusing finished turns' layout or coalescing spaced deltas
  would fix it—but folded work keeps ordinary sessions much smaller, so this is small before reassessment.
- Claude stays terminal-only until decided separately; small since terminal Claude works.

#### Doubts

Long sessions with large tables or long replies haven't been timed with concurrent typing and could stutter on a 120 Hz
Mac; if real use hits that, run the targeted latency check right after the queued work lands.

#### What changed

Held Option B, `confident`, and `Limits: small`. Member B's best point—that 28 ms is combined CPU rather than input
latency and the queued plans won't measure realistic streaming—sharpens what a later check should test. It didn't move
me to Option A because bursts already batch before redraw, 400-row combined costs are low, the four plans are nearly
done on the same files, and a synthetic check still misses real provider cadence and Mac feel.

Option: B Confidence: confident Limits: small

## Maintainer review

The fact that simply typing can take as long as reported just because there's a lot of history. Makes no sense to me,
and so, to me, I want to investigate this. Even if 28 ms may not be sufficient to be a problem, it still just tells me
that something is wrong here. Why is a long history making it slow to type? I want to follow up for that reason instead
of leaving something possibly fundamentally broken.
