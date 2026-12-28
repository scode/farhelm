# How far should the next chat performance experiment go?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-agent-experience
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

How far should the next chat performance experiment go?

## As the user

You’re reading an earlier answer while a new one grows. Each update makes Farhelm process the old replies again. Waiting
to group updates can also delay corrections and approvals.

## Decision

**Follow-up — test reuse and ship it if it works (confident).** Compare 400 and 8,000 entries, including tables and
reading further up. Ship in this step only if reusing unchanged replies saves substantial work, stays simple and
preserves selection, position, memory use and immediate updates. Otherwise stop at the measurements. One huge reply may
still be slow. Fixing that rare case would require handling formatting that changes earlier text.

## Why

Typing alone skips most of this work. Reverse the typing test order, measure offscreen work and compare with a full
rebuild through folds, trims, resizing, corrections and reconnects. Fall back to rebuilding when unsure. CPU savings
alone won’t prove typing feels faster.

## Where the members differed

All favored reuse. B and C made conditional delivery explicit after A argued that a successful experiment could be the
fix. The visible gain could be modest, and only A proposed a specific numerical threshold.

## Members' answers

### A, first answer

#### As the user

I'm in a long Codex chat, typing a correction while a reply streams in. In an ordinary chat I'd probably notice nothing.
In a huge one, letters or scrolling might hesitate as new text arrives. I'd want my words, corrections and permission
requests to appear at once, however old the chat is.

#### Decision

Run one scoped experiment: when a reply grows, Farhelm should redo work only for what changed. Keep the change if it
passes the tests below. Otherwise record the result and stop. Don't hold text back to group it.

#### Why

This answers the maintainer's question. Typing alone is cheap: about 1.5 ms in a 400-entry chat and 3 ms at 8,000. The
cost comes from the arriving reply. Each small addition makes Farhelm reread earlier replies and recalculate their ages.
I confirmed both in the code.

Farhelm already combines updates that are waiting together. Adding a delay would hold up corrections and requests
without removing the waste.

Test:

- 400 and 8,000 entries, following the reply and scrolled back. Rereading earlier replies and recalculating ages should
  no longer grow with history.
- The result matches a full rebuild after corrections, requests, folding, resizing, selection and dropping old history.
- Typing alone, with the test order reversed.
- A key pressed while output is waiting, timed until its frame is ready.

The main cost is subtle reuse bugs, so stop if it needs a second, complicated copy of the chat's state.

#### What the user would still run into

One enormous reply may still cost more as it grows. Nothing fundamental requires that, but few users would notice.
Removing it means rereading only the end of a reply, which is harder because later text can change earlier formatting.

#### Doubts

Nobody has measured the delay on a real screen, so the visible gain may be small.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I'm in a long Codex chat, typing a correction while a reply streams in. I want my words, corrections and permission
requests to appear at once, and what I'm reading to stay put, however old the chat is. In an ordinary chat I'd probably
notice nothing wrong today.

#### Decision

Try redoing only the work a growing reply actually changes. If the prototype passes the bar below, ship it in this same
step. If it doesn't, ship nothing, record the numbers and stop. Never hold text back to group it.

#### Why

Typing alone is cheap. Arriving text makes Farhelm go through the whole history again, and that's the flaw the
maintainer wanted followed up. A prototype that passes is already the fix, so a second planning round would add delay
without new evidence.

Ship only if:

- One update at 8,000 entries costs no more than about twice what it costs at 400. Today it's roughly six times.
- The result matches a full rebuild after corrections, requests, folding, tables, resizing, selection and dropping old
  history, both following and scrolled back.
- Corrections and requests appear as soon as they do now.
- It falls back to a full rebuild when unsure and needs no second copy of the chat's state.

Reverse the typing-alone order too. Real display delay isn't needed to judge repeated work, so don't claim typing feels
faster.

#### What the user would still run into

One enormous reply may still cost more as it grows. Nothing fundamental requires that, but few users would notice.
Removing it means rereading only the end of a reply, where later text can change earlier formatting. The first-message
risk B raises is serious, but it's under separate review and this decision doesn't affect it.

#### Doubts

The visible gain may be small. The "twice" bar is my judgment.

#### What changed

I now spell out that a passing prototype ships, with a bar set in advance. I added B's fallback and table cases. One
correction to B: the code already counts the work of adding up row heights, so that needs reporting, not a new counter.
C's case for measuring first is met by the bar, because nothing ships without passing it.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I’m reading an earlier answer while Codex works, and I start typing a correction. I want my words to appear immediately,
the paragraph I’m reading to stay put and any request for approval to appear promptly. I’d be bothered if keeping a
conversation going all afternoon made steering progressively harder.

#### Decision

Run one experiment that makes incoming replies cheaper by reusing unchanged history. Keep showing updates as they
arrive.

#### Why

The investigation answers most of the maintainer’s question. Typing alone took 3.15 ms of median CPU at 8,000 entries.
Four separate updates without typing took 38 ms. Each update revisited the entire history. Waiting to group them delayed
corrections and approvals.

Reuse completed replies, row positions and timing information when the last reply grows. Rebuild the affected reply and
fall back to the existing layout when earlier content might change.

Compare both versions at 400 and 8,000 entries, including folded work and tables, following and scrolled back. Reverse
the input-only test order and measure the work summing offscreen row heights, which the existing counters miss. Check
CPU, memory, first visible edits, corrections and approvals, selection and scroll position. Stop if savings are modest
or correctness requires elaborate bookkeeping.

#### What the user would still run into

Possible stutter remains during investigation. Separately, conflicting launch reports while a filter hides a new
environment can leave its first message unprotected on quit. Losing that message warrants separate review of how Farhelm
establishes which report is newer.

#### Doubts

Real output cadence and key-to-display delay remain unknown. Neither is necessary to establish whether repeated history
work is avoidable.

Option: A Confidence: confident Limits: avoidable

### B, final answer

#### As the user

I’m typing a correction while Codex streams a reply. I want my words to appear promptly, even after hours in the same
conversation. If I scroll back to check something, I want to keep my place while the answer grows.

#### Decision

Run one scoped experiment and ship the improvement in this step if it substantially reduces repeated work without
compromising conversation behavior. Keep delivering updates immediately.

#### Why

Typing alone skipped transcript parsing. Four separate updates without typing cost 38 ms of CPU at 8,000 entries,
revisiting the entire conversation each time. Deliberately grouping updates delayed corrections and approvals.

Compare reuse of unchanged replies, positions and timing information against full layout at 400 and 8,000 entries,
including tables, following and reading earlier work. Reverse the input-only test order and measure the remaining work
summing offscreen heights.

Require equivalent results through corrections, approvals, folds, selection, resizing, trimming and reconnects. Check
memory and short-chat performance. Retain the full rebuild for ambiguous changes. Stop at measurements if the gain is
modest or the implementation requires complicated parallel state.

#### What the user would still run into

An exceptionally long individual reply could still become expensive as it grows. Removing that cost requires
incrementally parsing the reply itself, including formatting that later text can change. Ordinary shorter replies are
unlikely to expose this limitation.

#### Doubts

CPU savings and simulated presentation frames cannot establish the improvement in actual keyboard-to-display latency.

#### What changed

A persuaded me to explicitly allow shipping a successful, simple implementation. The first-message loss concern belongs
to its separate review and doesn't affect this verdict.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I'm deep into a long Codex or Antigravity conversation. While the agent streams a reply, I type a steering correction or
scroll up to check an earlier answer. I want typing and scrolling to feel instant, and I want corrections and approval
requests to appear immediately without burning CPU.

#### Decision

Continue with one scoped experiment testing whether Farhelm can reuse unchanged earlier conversation history when new
text arrives at the end of a reply, without batching or delaying updates. Leave the five newly landed chat improvements
alone, and keep direct Claude a separate decision.

#### Why

The measurement answered the maintainer's concern: typing alone does not re-read history (3.15 ms median CPU at 8,000
entries vs 1.53 ms at 400), but every 4-byte append to the last reply triggers O(history) work—`Transcript::layout`
walks 8,000 items and re-parses ~195 KB of old replies, `Clocks::new` recalculates 4,000+ ages, `Geometry::follow`
compares all rows, `refresh_rows` rebuilds sentences, and `Index::place` re-sums heights. Four separate updates take
34–38 ms CPU (earlier table benchmarks reached 57–91 ms per update). Grouping delays corrections and approvals on top of
the 400 ms guard, so fixing the cause beats waiting.

Because counts don't show which stage dominates and incremental layout adds subtle state around folds, tables,
selection, and scroll anchors, test narrowly first: time each stage, test tail-only reuse of unchanged prefix rows,
parsed replies, and clocks on plain 400/8,000 and table-heavy chats (following and scrolled up), reverse input-alone
order to explain the ~1.5 ms 400-to-8,000 gap, and verify immediate correction and approval display.

#### What the user would still run into

- Until a fix ships, very long streaming chats still redo history work per update. Avoidable by shipping a fix now, but
  small for one step since 400-entry chats stay under ~10 ms and measuring prevents building the wrong cache.
- Headless replays cannot establish real Codex pacing or Mac display latency (necessary for automated tests).

#### Doubts

Daily Mac use of the now-complete view could show long streaming lag rarely happens in practice, making a pause (Option
C) reasonable.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I'm deep into a long Codex or Antigravity conversation. While the agent streams a reply, I type a steering correction or
scroll up to read an earlier answer. I want typing and scrolling to feel instant, and I want corrections and approval
requests to appear right away without burning CPU.

#### Decision

Run one scoped experiment that reuses unchanged earlier conversation history when new text arrives at the end of a
reply, without holding updates back to group them. Ship that change in this step if it passes the checks cleanly and
stays simple; otherwise record the measurements and stop. Keep direct Claude a separate decision.

#### Why

Typing alone doesn't re-read history (3.15 ms median CPU at 8,000 entries vs 1.53 ms at 400), but every 4-byte append to
the open reply re-walks all 8,000 items in `Transcript::layout`, re-parses ~195 KB of old replies, recalculates 4,000+
`Clocks`, compares all rows in `Geometry::follow`, rebuilds sentences, and re-sums heights in `Index::place` (34–38 ms
per four updates; earlier table tests hit 57–91 ms/update). Grouping delays corrections and approvals on top of the 400
ms guard.

Test a narrow tail-only fast path (falling back to full rebuild on folds, trims, or earlier edits): measure per-stage
CPU and offscreen height-summing on plain 400/8,000 and table-heavy chats (following and scrolled back); reverse
input-alone order to explain the ~1.5 ms gap; verify exact equivalence with full rebuild across folds, resizes,
selection, and trims; and confirm test-frame readiness for a key pressed while output waits plus immediate correction
and approval display.

#### What the user would still run into

- One enormous growing reply still gets re-parsed as it grows (avoidable via incremental single-reply parsing, which is
  much harder; small since few single replies get that huge).
- If the experiment stops without shipping, very long streaming chats keep the current cost (small for ordinary
  400-entry chats).
- Headless replays measure CPU and test frames, not live Codex pacing or Mac display latency (necessary for automated
  tests).

#### Doubts

Without real Mac display measurements, the visible improvement in ordinary sessions may be modest.

#### What changed

Kept Option A, `confident`, and `Limits: small`. Clarified with Member A that a clean, passing tail-reuse change should
ship in this step rather than being thrown away, added A's single-reply limit and B's height-summing check, and kept
`Limits: small` since the separate first-message issue is under its own review.

Option: A Confidence: confident Limits: small
