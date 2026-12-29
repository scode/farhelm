### What this was about

A file upload could finish while you were copying a line from scrollback and take you straight to the bottom. Resizing
the window, changing text size, reconnecting or switching sessions could also lose the line you were reading. The
terminal now keeps your place through those changes. Ordinary file uploads leave the selection intact. A resize or
history reset still clears the selection.

### Things you should know

- Two slow Restarts could time out and leave one refusal notice. Guessing which attempt failed could hide a new run
  behind old output or lose your place after a refusal. The
  [council was confident](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-29-reading-place-after-restart.md)
  that the extra change to the supervisor and its messages was worth it. The terminal identifies the run directly. A
  refusal keeps your place, a new run opens at the bottom even if another window started it, and shell tabs keep their
  own places.
- After a resize, identical prompts and history arriving in pieces made it impossible to tell whether your line was
  already back on the live screen. The
  [council tentatively chose line numbers](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-29-terminal-reading-place-after-resize.md).
  The supervisor marks where history ends as it starts sending it. If your line was still in history, you see the same
  part of it after wrapping. If it was on screen, you follow live output even if the next message pushes it into history
  again. If it aged out, you see the oldest line left. A position within a partly trimmed line can be approximate.
- A supervisor restart or rebuilt terminal can look like a brief disconnect but takes you back to live output. The
  council was unsure whether preserving positions through recovery would justify maintaining a new saved format. Trying
  the old position after a clear might help if a program redraws everything, but could land on unrelated text. A clear
  therefore also returns to live output. Older hosts missing the new information start at the bottom on reattach.
  Positions stay in memory and the window can forget older ones after many terminals.

### Open questions and possible follow-ups

I recommend stopping here for reading positions unless recovery proves disruptive. This resolves the five reports about
Linux copy, contrast, uploads, reading positions and missing tab help. When another session action prevents opening a
tab, hover over New terminal to see why and retry after that action finishes. The same history handling serves agent
terminals and shell tabs. It doesn't address how to open a link or find tab controls. Keep that work in the separate
terminal links and controls plan. I found no reason to extend this change to other controls.

### PRs

- [#7297](https://github.com/scode/farhelm/pull/7297/changes) keeps selections through uploads, enables Ctrl+Shift+C to
  copy on Linux and explains why New terminal is temporarily unavailable.
- [#7305](https://github.com/scode/farhelm/pull/7305/changes) makes selected text and hovered link underlines visible on
  light and reversed backgrounds.
- [#7312](https://github.com/scode/farhelm/pull/7312/changes) keeps the reading position across changes to the terminal
  and its connection.

### Checks run, reused and skipped

- 1,892 selected tests passed for the terminal, supervisor, message format, client and GUI. After the last GUI
  corrections, 1,357 selected GUI tests passed again, including a delayed replay after leaving a session and a Copy
  press while a tab opens. The other crates were unchanged. The vendor suites passed (168, 3 and 62 tests) and the patch
  reproduced the vendored source.
- Formatting, delay annotations, instruction links, task index, changelog and specification checks passed. The
  specification checker reported 364 warnings. Strict workspace Clippy stopped on an unchanged large enum in the
  direct-agent protocol. Clippy passed on the six affected crates with large enum variants, cloned references to slices
  and err().expect() allowed.
- Reused the full component screenshot checks at `2e720192`. The painted styles and static scenes haven't changed since
  then. Skipped unrelated end-to-end and full-size snapshot runs because the new cases concern interactive state
  transitions and the saved format stayed the same.

The test recorder ran these commands. The two nextest selections above cover terminal and interaction tests.

- `cargo nextest run --locked -p farhelm-grid-model -p farhelm-terminal-emulator -p farhelm-supervisor -p farhelm-proto -p farhelm-helm-client -p farhelm-gui -E 'package(farhelm-grid-model) | package(farhelm-terminal-emulator) | test(grid_stream::) | test(grid_output::) | test(grid::) | test(terminal::) | test(session_pane::) | test(desktop::tests::) | test(shortcuts::tests::) | test(actions_tests::)'`
  (`959f1e5d-ce74-4b01-b82a-152f78594675`)
- `cargo nextest run --locked -p farhelm-gui -E 'test(terminal::) | test(session_pane::) | test(actions_tests::) | test(desktop::tests::) | test(shortcuts::tests::)'`
  (`f7cab450-81c7-4e4d-b854-14ba96dfd764`)
- `cargo test --locked --lib --manifest-path vendor/alacritty_terminal/Cargo.toml`
  (`fc8bfceb-4b44-4814-a80a-12a8e982a0c1`)
- `cargo test --locked --manifest-path vendor/pair-tests/Cargo.toml` (`ad43a9fc-05d4-4ce6-b01b-6ea4b7537bb5`)
- `cargo test --manifest-path vendor/vte/Cargo.toml --features ansi` (`7b6a9892-ef70-49ae-b8b4-2a7b5d846543`)
- `python3 scripts/check-gui-goldens.py` (`118e7c65-9e2d-422a-bcbf-85c34dda5a98`)

### Review gate

Code review passed. Whole-stack specification review found issues with keyboard attention, parked shells, history
eviction and comment scope. After corrections, a further review caught the opening tab and delayed replay cases. The
final delta review verified the fixes. The wording review found no issues.

### Landing

An upload that finished after a dictated prompt could leave the old advice to press Enter on screen. The dictation
change on main relies on noticing new terminal input. File completion now clears the advice while preserving the
selection and reading position.

A scroll back to live output on an interrupted first screen now overrides an older saved position. Losing the selection
to new output or typing during a drag also stops the drag timer so it cannot move the view again. The four-part
independent review and the combined review found these cases. Fresh reviews of the fixes caught the typing case and
verified the correction. Neither the prompt changes nor the host session listings take ownership of the terminal's
reading position.

This round covers prompts and forms, terminal input and scrolling, Hosts, credentials and sign-in, and command-line
errors. I compared all five stacks with one another and intervening changes on main, independently of a second review
covering the same changes. I kept each plan's removals in the shared task list and effort index.

`python3 -B scripts/spec-for check` passed on the rebased stack. Rust formatting, instruction links, test delay
rationales, changelog format and task assignments passed on the combined tree. Two earlier plans
(save-template-recreated-original and uninstall-manual-advice) cite a missing Testability and tests heading. Neither
plan changed here. The SSH worker was unreachable, so I used x86-64 Ubuntu boats. The recorder ran
`cargo nextest run --locked -p <crate> --lib -E 'test(/<filter>/)'` with four slots and no retries.

- On d16cd5d9 all 3,055 selected GUI tests passed without runtime skips (`farhelm-gui`,
  `direct_agent::|terminal::|voice|hosts::|credential|sign_in`, 256513fa-c585-4b55-aa4d-e867134f603d). Later edits
  affected screenshot references, prose and a helm fixture. Before the fixes,
  `an_oversized_restore_keeps_the_foot_for_other_commands` (758498c0-eff7-4535-95dc-07944af91d20) and
  `a_voice_upload_leaves_enter_to_the_user_for_unknown_status` (aedece79-d5af-42d5-8e3b-c2e9e69442d3) reproduced the
  menu and dictation problems.
- For `farhelm-helm`, `provisioning::|credential_delivery`, an interrupted attempt gave no usable result or recorder ID.
  On 67fc0774, 632 of 633 passed (599973cb-b323-4780-9f95-44f6a3e52d4f). The wake test
  `automatic_updates_wake_without_a_window` passed in isolation (ac1f60a6-953b-4ce5-9944-774c36072886). After isolating
  the first connection in the fixture, all three `automatic_updates_wake|automatic_failed_run_is_not_retried` tests
  passed on a9600db7 (b571e404-16ef-4d3b-8c10-11642faa3194). No runtime skips.
- `python3 scripts/check-gui-goldens.py` caught two empty permission menu changes
  (d1699e25-e864-4123-bc06-7274023e0daf). I inspected both after a full `--update`
  (8b023c25-54c3-428e-82ee-89e23b77ab67). The full comparison passed on ade4819d (2ad95b21-2f36-4b97-93b3-f40146b2e754).
  Only comments and spec text changed afterward.

I skipped the full workspace and on-demand CI. The checks above cover the interactions and landing fixes. The delivery
checks still cover unchanged behavior.
