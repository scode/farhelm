# History: crates/farhelm-supervisor/src/grid

Read before changing or removing a cited rule; nothing here is a current rule.

## Attach and size

- 2026-12-24 (R-M37BD): the maintainer decided that a paste in the first moment after a reconnect waits until Farhelm
  knows how the program wants it ("Fix all but the four that need a rare mode or a half-erased wide character", to
  "Should the terminal's keys, links, scrolling and text be right in the cases programs really use?"). Source: triage
  outcome `input-encoded-before-replay-ends.md`, which asked for a new viewer to wait, up to a limit, until the terminal
  has caught up. That the limit is three seconds, and that the wait comes before the screen is read, are the choices of
  the plan `hosts-reconnect-with-reasons`: the viewer gives up after five seconds without a message, and waiting first
  shows the current screen at once rather than a replay passing by.
- 2026-12-26 (R-M37BD): the maintainer chose to preserve the final screen after a crash in the triage outcome
  `resize-cuts-ended-agents-screen.md`. A viewer reopening the terminal can have a different size. Waiting for the
  screen to take that size would cost the full second on every such attach.
