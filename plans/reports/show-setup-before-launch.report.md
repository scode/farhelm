# Show a filled setup before launching

## What this was about

A fast Enter or Launch click could start a recent setup before you saw what it filled in. Search and Undo on a
permission warning could also launch the other tab before it appeared. The launcher now ignores a separate launch press
that starts too soon, even if you release the mouse after the form appears.

## Things you should know

Press again once the form appears. This applies even when permissions stay the same or decrease, and when the host skips
YOLO confirmation. It also covers “Launch without” on a conversation tracking question that stayed open while the setup
changed.

Enter on a highlighted recent in the empty search field still launches directly, subject to the usual checks for waking
a host and dropping a waiting template. Undo on the same tab adds no wait.

## Open questions and possible follow-ups

Long recent details can still cut off the Custom label. This plan covered when a press may launch and left layout
unchanged. At the next website refresh, explain that after a click or query fills the form, a separate Enter pressed too
soon is ignored. Press again after the form appears. Website edits were outside this plan.

## PRs

- [#7499](https://github.com/scode/farhelm/pull/7499/changes) waits for the filled setup or selected tab to appear.

## Checks run, reused and skipped

All 1,195 selected tests passed at `7df08de0`. The five new tests cover recent fills, the conversation tracking
question, built-in and custom agent searches, model picks and Undo in both directions. Earlier runs caught two test
setup errors. The starting list filters by folder, and Grok Build 2.x takes no model. The corrected tests use a matching
folder for the list and a saved wrapper for Grok Build. The failed runs were af48b528-a72c-4495-a36f-a2a89dcc40dd and
d88005c4-0026-48f7-8f39-323896b93dd8. The focused wrapper test then passed (ca4b2261-6a4a-4559-980b-3b705e30c8fd).

I ran the launcher and recent template cases on a Linux worker through `python3 scripts/record-test-run.py` with four
slots and no retries
(`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/) | test(enter_on_a_recent_setup)'`,
ab9a0e32-2098-434e-9339-7e7d6abf5a49). I reused the results from 7df08de0 after review because only a test comment and
spec references changed. Other suites and screenshots were unnecessary because the change only affects input timing
inside the launcher and changes no layout.

Rust and Markdown formatting, whitespace, instruction links, changelog, TODO, test delay and spec checks passed. The
spec checker reported 369 warnings, none on the two changed rules.

## Review gate

Opus found the conversation tracking case. I extended the existing presentation check and added tests for that answer
and for custom agents. The recheck found no remaining product issue. I made the folder explicit in the tracking test so
a change from a default folder cannot mask the bug. I skipped the wording review because no in-app text changed.
Whole-stack spec review covered both shards at 865ee1fe. I corrected three missing rule references and a test comment
locally, verified the final routing and reran formatting and spec checks. No runtime behavior changed after review.
