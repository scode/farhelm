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

### Landing

Clearing a blank screen after the terminal shrinks no longer erases older output. Scrollback also stays within a limit
when a program keeps redrawing while the terminal is resized. Past the limit, the oldest lines are dropped and the
terminal says so.

This landed in the same round as launcher-yolo-visible-before-enter, stop-card-pinned-tab-summary,
held-click-consent-changes and ctrl-c-cancel-turn-commands. None of them touches terminal history. Since the work began,
main had gained clarified documentation, safer uninstall advice, and a fix to the template editor. None of that affects
this plan.

An independent reviewer checked the whole change again, and another compared it with the other plans and everything main
had gained. They found no bug in the code. The first asked for three small corrections, which I made and checked myself:

- Removed a queued review finding about repeated redraws, because this plan fixes it.
- Updated two code comments that still said only new output can push old lines out. Resizing can now do that too.

**Run at landing.** I ran the tests and the lint on all five plans together, on Linux cloud machines because the test
worker couldn't be reached. After that I only corrected two code comments and removed a fixed item from the review
feedback queue, all in resize-scrollback-surplus, so the results still apply. The source checks ran on the final
version.

- All 7,734 unit tests of the desktop app passed (`24523221-254c-4429-92d2-688c354a6645`). Another 28 aren't part of a
  normal run and were left out.
- The full screenshot comparison matched (`09c7e56d-1618-4810-bea9-cf12e6e3e29f`).
- All 3,093 supervisor unit tests passed, with 12 left out of a normal run (`fcb6f243-c7ab-40ec-b47f-3196eb5b8869`).
- The terminal tests passed: 138 for Farhelm's terminal code, with 22 left out of a normal run
  (`253ab7ee-0483-4188-9bf0-a84306c29d24`), 168 for the bundled terminal library
  (`d4374c2a-3bc7-4681-ae84-00c193c7f88b`), and 3 that test that library together with its bundled parser
  (`48f8c757-2e11-459f-a804-e20f993e6865`).
- The 98 checks of the script that drives the app for testing passed (`0561e986-6c38-4017-a4ba-73dc3f7858b1`).
- The lint passed for the desktop app and the terminal code, and I allowed three kinds of warning that main already had,
  because fixing them means changing code these plans don't touch.
- The specification, changelog, instruction, test delay, formatting and whitespace checks passed. The Markdown formatter
  complains only about older entries in the archive of triage outcomes, which must stay as they are.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py
cargo nextest run --locked -p farhelm-supervisor --lib
<terminal emulator, bundled terminal library and paired terminal tests>
python3 -B scripts/test-gui-agent.py
cargo clippy --locked -p farhelm-gui -p farhelm-terminal-emulator --all-targets -- -D warnings <3 older lints off>
python3 -B scripts/spec-for check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
rustfmt --edition 2024 --check <changed Rust files>
dprint check <changed Markdown files>
git diff --check
```

**Reused.** I didn't repeat the executor's check that the bundled terminal library can be rebuilt from its patches. Its
code landed as delivered. I didn't run the lint on the supervisor either. The executor's run covered it and found
warnings only in files this plan doesn't change.

**Skipped.** I ran nothing on a Mac. This change is in shared terminal code and has no Mac-specific part.
