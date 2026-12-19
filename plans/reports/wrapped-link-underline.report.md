# Wrapped terminal links

## What this was about

Hovering a long link could underline just one line while the tooltip showed the whole destination. Codex could also draw
one correct address in six pieces and get a warning that it went somewhere else. Farhelm now uses the same visible
pieces for the underline, the warning and checking a click. Changing another row of the link while the pointer rests
updates the warning and cancels a pending click.

## Things you should know

As agreed at planning, Farhelm can recognize a link even when a program closes and reopens it without giving it an ID.
The destinations must match exactly. The pieces must meet at the edge or look like a word wrapped onto an indented line.
For the latter, the next token must be too wide to fit after allowing four columns for a margin. Intervening text,
including hidden ink, rules that out.

That distinction matters if the first row says `https://github.com` and the second starts with `.evil.test/`. Short
separate links with room to spare still warn on the first address. A split that looks like a wrap can be quiet if the
joined address matches the destination. The hover still shows the exact destination. As before, a program keeping a
reopened link open across a later arbitrary break need not carry the original identity across it.

Beyond 128 rows or 8,192 UTF-16 units, only the stretch under the pointer underlines. The hover warns that it couldn't
check the whole link and shows the full destination. Gaps and hidden text never underline.

## Open questions and possible follow-ups

Printed URLs now stop at table borders, including in direct-agent transcripts. Reconstructing one printed URL across
several table rows remains separate work. Another follow-up would be to check whether scrolling a wrapped file path
between frames can accept a click on a different row before repaint. The new check for that case covers web links. File
download behavior is unchanged.

## PRs

- [#5767](https://github.com/scode/farhelm/pull/5767/changes) underlines the whole link, refreshes warnings and stops
  printed URLs at borders.
- [#5769](https://github.com/scode/farhelm/pull/5769/changes) recognizes links redrawn a row at a time.

## Checks run, reused and skipped

- Recorded `cargo nextest run -p farhelm-grid-model` passed 139 tests (f70793b2-9a33-4965-8be0-2f992f84cfef), including
  the warning oracle without new exceptions, a grid modeled on Codex 0.179.0 and the layout matrix.
- Reused the recorded desktop run at e228eb30 (1b65ee87-2b8f-48bc-86c6-20f2c2c950b5).
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^terminal::/) | test(/^direct_agent::links/)'` passed all 448
  selected tests. The final change affects only linked blanks at indented breaks, covered directly in the grid tests.
  The desktop event handling and rendering didn't change.
- Retained three development failures. A Unicode border needed its own cell (548ea0fc-8039-4fa5-b0fb-4ba48e9a9d93), the
  scroll test let a repaint through (333b9ea3-ce91-4beb-91ac-b86c702581f5), and a long redraw fixture needed 258 link
  IDs (e9346159-b64f-4f7a-bce2-927d5bb3458f). After correcting the fixtures, including alternating partial redraws on
  long chains, exact retries passed (3bf2aedb-2e16-4e1d-94e5-df7ac6aae4fe, dd849da1-a175-4087-8bb8-08d0ef7d7836 and
  619e9fbf-a82f-4bb7-a089-b2d59f2fdb41 respectively).
- `python3 scripts/check-gui-goldens.py` failed on ten SSH sign-in images at c9511be9
  (fe008530-f840-49a9-942a-b645a783e2a7). No terminal image differed. Those sign-in scenes draw the session list and an
  unavailable host without terminal links. I didn't establish the cause or change references. I skipped repeating the
  comparison because the later changes didn't change the drawing code.
- Both crates passed Clippy with all targets and warnings denied. Formatting, spec, instruction, test delay, TODO and
  changelog checks passed. I skipped live agent runs and the rest of the workspace because the grid fixtures exercise
  the captured layout and the change is confined to link handling in the client.

## Review gate

Opus 5.5 at high effort reviewed each PR. I addressed the coverage, documentation and repeated work findings and kept
the agreed requirement for an indent away from the edge. Independent spec review of the first PR caught the
scroll-before-repaint case. Fresh delta reviews verified the fix and test timing, then I verified formatting locally.
Both the second PR and whole-stack spec reviews found that styling a trailing linked space separately could join two
links. A fresh delta review verified the correction on both sides of the break. No in-app wording changed, so the
wording review didn't apply.
