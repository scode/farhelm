# Refuse excess attachments before upload in ACP sessions

## What this was about

Dropping three files on a draft with 30 attachments could upload all three to the host. Only two would appear above the
editor, and a note about an unconfirmed prompt could hide the explanation for the missing file.

You chose to refuse the whole drop or paste. Uploading part of it would leave users guessing which files the agent got.

## Things you should know

The desktop app counts waiting and running uploads toward the limit of 32, including paths it is checking for
directories. With 30 files attached and one upload in progress, only one more file fits. If you drop two, neither
uploads. The warning tells you how many files didn't upload and how many slots were free at the time. It stays visible
alongside the unsent prompt even if an earlier upload finishes. A later offer or successful submission can replace it.

A failed upload frees a slot. Removing an attachment does too, leaving the file on the host. You have to try the refused
files again yourself. Enter still sends or queues only the finished uploads. Later completions go on the next draft.

In a narrow window the file buttons wrap and scroll. A waiting permission request leaves one row of file buttons
visible, otherwise up to three. The editor and transcript still follow the terminal text size. The warnings and shortcut
hint use the controls' text size. A long draft scrolls sooner when space is tight. The unsent prompt preview can shorten
to two lines, with the full escaped first line available to assistive technology.

From the editor, press Shift+Tab as many times as needed to reach **Permission details**. You can scroll the title and
the whole command or diff there without answering. Keep going to reach **Transcript**. The changes are covered in _Work
in a session_ and _Keyboard shortcuts_.

## Open questions and possible follow-ups

There is no pending decision. Three earlier issues remain open for separate work.

- If the connection drops before the agent confirms a prompt, restoring it brings back the text but loses the
  attachments. A prompt with only files can come back as an empty editor.
- A note about an unsent prompt can still hide the reason a command failed or a prompt was too long.
- Permission requests can show shortcuts past 9 even though only single digits work. The buttons still use their
  positions for display IDs. The answers themselves use the agent's option IDs. The layout allows for the usual three
  choices. Unusually many or long choices could still crowd out the editor.

The transcript's size limit also has an exception for the newest item that the short version of its spec omits. This
change leaves retention alone.

## PRs

- [#5301](https://github.com/scode/farhelm/pull/5301/changes) refuses excess attachments before upload and keeps both
  warnings visible.

## Checks run, reused and skipped

- Reused
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^terminal::attachments::/) | test(/^terminal::set::.*(upload|attach|paste|direct_agent)/)'`
  through the recorder with pinned nextest on Linux. All 187 selected tests passed at `115f096b` in
  `f36f59be-ab54-40d7-85c3-40ed1993476f`. The fake transfers check exactly what reaches the uploader, including after
  earlier uploads finish or fail.
- The real-text test at 320 × 460 caught an editor pushed out of view at 28 pt (`fe360db4-467e-44a0-a2fa-99d6eeb5e1a9`),
  an 18 px jump when opening the command menu (`21de4ca9-f2ea-4c9e-9e59-d11b94941653`) and clipping with a long
  permission request even at ordinary text size (`9d744974-4005-44ee-9edb-93d9fa952c6e`). A title that wrapped onto
  several lines let the buttons and hint overlap the warnings by 61 px (`8a7f5292-aab3-41d2-a990-30937a574fc9`). After
  the fixes all three layout tests passed in `ee2591ac-4176-4471-809b-670bbfcc8f05` and again in the combined run.
- Reused the passing checks at `115f096b` including `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, GUI
  rustfmt, dprint on the changed prose and `python3 releasing/check-changelog.py format`. The isolated
  `python -B scripts/check-test-sleeps.py` found reasons for all 311 delays. Only the guide's spec mapping changed after
  these checks and the test run.
- At `33da7a8c`, `git diff --check`, `dprint check website/CONTRACT.md` and `python3 -B scripts/spec-for check` passed.
  The spec checker reported 371 warnings. Running `scripts/spec-for` on _Work in a session_ alone now includes the
  keyboard focus rules behind the permission instructions.
- Reused the website build (`bun install --frozen-lockfile` and `bun run build`) at `94c2ed7f`. The two guides haven't
  changed since. All 41 pages built and all internal links passed.
- `python3 scripts/check-agents-md.py` found eight pre-existing broken heading citations in unrelated feedback files and
  one warning in the triage archive. The affected files are unchanged.
- Skipped the full workspace, desktop smoke and screenshot comparisons. The smoke and golden scenes don't exercise this
  editor. The transfer protocol and server are unchanged. The tests use fake transfers and simulated input, so they say
  nothing about a live agent or the system clipboard.

## Review gate

The independent Opus 5.5 review at high effort and both stages of spec review passed. Review caught the crowded
permission request and a missing link from the session guide to the keyboard rules. Both are fixed. The full stack keeps
the existing upload and delivery promises. The earlier issues above are independent of the attachment limit. No product
rule or approval requirement changed.

### Landing

#### What landed with it

This plan was the round's only one. Since its stack was based, main gained six changes: the fix keeping OpenCode's tool
commands in their own session (#5295), the fix ignoring stale Claude background waits (#5296), Cursor's retirement for
new sessions (#5297), a docs note about Codex's deprecated `-c` flag (#5300), and two Antigravity (ACP) plans that edit
the same desktop code and rules as this one: `/clear` now discards prompts still waiting to be sent (`acp-clear-queue`,
#5298), and Escape and Ctrl+C can interrupt a turn right after you send (`acp-early-cancel`, #5299). The first four
touch nothing this plan relies on.

The two ACP plans conflicted with this one in the direct-agent pane's layout, its `/clear` handling, one test and the
rule files, and the landing merged them by hand:

- **Layout.** `/clear` puts its own notes beside the editor: how many prompts and files it discarded, a refused
  `/clear`, and a prompt whose delivery became uncertain. They now sit in the same place as this plan's two warnings,
  right after them: ask bar, unsent-prompt warning, attachment warning, `/clear`'s notes, then the editor. The slash
  menu opens above all of them. A closed pane keeps the same order above its closed line.
- **`/clear` and the attachment warning.** The `/clear` plan kept a "file didn't fit" refusal on screen through `/clear`
  by exempting it from the refusals `/clear` wipes. This plan moved every attachment-count warning into a row of its
  own, which `/clear` doesn't touch, so the exemption became unnecessary and was dropped. `/clear` still wipes the old
  draft's other refusals, and the attachment warning survives it. The `/clear` plan's test for this now checks this
  plan's warning ("1 file not uploaded. 0 of 32 slots were free.") and still passes.
- **Rules.** The desktop's rule on prompts that may not have been delivered (R-A70GF) keeps the `/clear` plan's
  exception for a prompt in flight when `/clear` was sent; this plan had split the rule into shorter sentences, and the
  exception now sits in that wording. The size limits recorded for the direct-agent pane's spec files were raised to fit
  the merged text.

An independent cross-plan review confirmed every resolution and found no other interaction that breaks either side. Both
ACP plans' own tests, the short-pane layout tests among them, passed against the merged code.

One thing in the report reads differently now: it says the warnings use the controls' text size. `/clear`'s notes, which
sit beside them since the merge, still follow the terminal text size.

#### Fixes made at landing

Beyond the merge above, only spec-file housekeeping: the size limit recorded for the direct-agent pane's internal rules
file now says about 38 KB, since the file had grown past the 37 KB it cited, and a blank line the merge left in the
pane's spec history was removed.

#### Review

The two spec-compliance reviewers each checked the change against half of the rules it touches and found it clean, with
record-only findings:

- The spec history entry says this plan brought the rule on undelivered prompts (R-A70GF) to distinguish an empty editor
  from a draft. The `/clear` plan landed that wording first; this plan's remaining change to the rule is punctuation.
  The entry was left as written.
- Rule edits beyond the ones the plan listed in advance match the code and need no approval: the keyboard rule for the
  transcript and the new **Permission details** stop (R-7Q1B1), wording in three rules on where keyboard scrolling stops
  in shared panels (R-KNSJK, R-2ZY9Q, R-PQ114), and the docs mapping that now ties _Work in a session_ to the
  keyboard-focus rules.
- Two gaps between the rules and the code predate this plan, and it does not depend on them. While a note about an
  undelivered prompt is up, a refused command's reason stays hidden; the review feedback queue still tracks that. And
  the 32-file limit per prompt is stated only in the desktop's and the protocol's rules, not in the product rules for
  attachments, which promise that dropped or pasted files upload. Whether the product rules should name the limit is a
  wording choice for you.

#### Possible follow-ups

- On a short or narrow pane with a permission request up, or at a large terminal text size, the space this plan budgets
  for warnings does not count `/clear`'s notes, which draw at terminal text size. With several of them up, the
  permission buttons can overlap the warnings, or without a request the editor can be pushed below the pane's bottom
  edge. This is not a regression: before this plan the same notes overflowed sooner. The fix would be to give `/clear`'s
  notes the warnings' compact type and count them in the budget.
- The report's open questions stand.

#### Checks

The plan's PR was checked at its rebased tip with the merge resolved (`4be8066b`). The landing's later edits change only
rule-file text and spec history, so no check needed repeating for them apart from the spec-tree check and dprint, which
ran again at the final tip.

Run on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: passed;
- the desktop GUI crate's unit tests, through the recorder (`cargo nextest run -p farhelm-gui --lib`): run
  b64a1977-2138-4262-b983-e0983cf36451, 3898 passed and 4 ignored (the screenshot goldens, which ran locally, and
  helpers that are only run by hand). This covers this plan's tests and both ACP plans' direct-agent tests against the
  merged code. The test binaries were built first with two parallel jobs, since in the previous round full parallelism
  ran the worker out of memory.

Run locally: the desktop app's screenshot goldens (`python3 scripts/check-gui-goldens.py`, through the recorder): run
49606a7f-0dac-429e-b6c4-260540f23e33, passed; the docs website build (`bun install --frozen-lockfile` and
`bun run build`), since the plan edits two docs pages: passed; `python3 -B scripts/spec-for check` (0 errors) and
`dprint check` on the changed rule files at the final tip; and at the checked tip `cargo fmt --all -- --check`,
`dprint check` on every changed Markdown, MDX, JSON and TOML file, `python3 releasing/check-changelog.py format` and the
test-sleep check (`python -B scripts/check-test-sleeps.py`): passed. `python3 scripts/check-agents-md.py`, run because
the plan removes the review-queue item it fixed (keyboard scrolling of permission details) and narrows another: 0 errors
and one warning, a stale heading citation in the triage archive that main already has. The eight broken citations the
report mentions are no longer reported on current main, which fixed stale citations with the Cursor retirement (#5297).

Reused: nothing from the plan's own report; the runs above supersede its runs from before the rebase.

Skipped: the Rust workspace tests and every other crate's lints, since the plan changes only the desktop GUI crate and
nothing other parts of the app call into; the tests of the desktop app's own process (its startup, updater and window
state, a separate crate around the GUI), for the same reason; the desktop app's end-to-end smoke, which drives no ACP
session: the shared upload queue only gains a count and a refusal that ACP sessions use, and terminal sessions' pastes
go through it unchanged; and live agent runs, which spend vendor turns and are opt-in.
