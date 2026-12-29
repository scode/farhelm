### What this was about

After a terminal shrank, a program clearing an already blank screen could erase older output. A connected viewer could
keep showing those lines until the next connection. A program redrawing between width changes could also grow scrollback
indefinitely and lose lines on restart. The maintainer chose the same limit for live resizing and recovery.

### Things you should know

Clearing a blank screen now preserves the lines you see. Ordinary resizes keep history even when the screen starts at
1,000 by 1,000 cells. Above the usual 2,400,000 cells of history, Farhelm keeps up to 1,000,000 extra cells until output
scrolls again. If repeated resizes exceed that allowance, Farhelm drops the oldest rows, refreshes attached viewers and
indicates the loss. Resizing alone cannot count down an earlier warning about incomplete recovery.

### Open questions and possible follow-ups

No decision needed. A checkpoint can still lose history to its separate size limits. Those limits and the one-time trim
on upgrade from older checkpoints stay in place to preserve the existing recovery policy.

### PRs

- [#7264](https://github.com/scode/farhelm/pull/7264/changes) Keeps history when a program clears a blank screen.
- [#7269](https://github.com/scode/farhelm/pull/7269/changes) Limits extra history during live resizing.

### Checks run, reused and skipped

- The new blank-screen test reproduced the lost line before the fix. All 78 supervisor grid output and stream tests
  passed after it at `e78f903f` (`71fd9011-b0f3-4537-af49-ff664a8323f9`). The first fix took 82 changed lines including
  the test, documentation and patch.
- At `b0652ceb`, 216 emulator and supervisor grid tests passed (`35c56a05-6be6-4d8e-a36e-4cce5a943afc`), including the
  same 78 tests, maximum size, repeated redraws, checkpoint notices and both recovery formats. All 168 vendored emulator
  tests (`9ca3132e-1a81-4b2f-951c-a6e5c0b1a7f4`) and 3 paired tests (`6b80b9a7-cb08-4b50-8fb6-f062758c5a74`) passed.
  Reused these Linux results after changes only to documentation and review records. Skipped unrelated workspace suites
  because the behavior is confined to terminal history.
- Both patches reproduced the vendored tree from the published crate. Rust formatting, spec, instruction, changelog,
  test-delay and whitespace checks passed. Checked changed Markdown including the appended archive entries separately
  because older entries have unrelated formatting differences.
- Strict all-target Clippy stopped on an existing large enum in the direct-agent protocol. Ordinary all-target Clippy
  completed for the supervisor and emulator at `73c39ecf`. All warnings were in unchanged files outside this fix.

### Review gate

Opus reviewed both drafts at high effort. I clarified how resizing affects the memory estimate and the loss notice. No
in-app wording changed, so the user-facing text review did not apply. The whole-stack spec review at `d2467ce8` found
one comment that described checkpoint policy in the grid. I replaced it with a reference to the emulator rule and
verified the correction locally through `b62aeabe`.
