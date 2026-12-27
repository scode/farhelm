## What this was about

If you tried to open a deleted session, the quick switcher could refuse, move the highlight and give the next Enter to
another session or even a launch. In Cmd+J a template added in another window could take Enter from a template you had
already chosen. You asked for the switcher to wait for another choice and for Cmd+J to keep the chosen name.

## Things you should know

When the highlighted session disappears, the search and any refusal stay visible. Enter does nothing, even if the
session comes back. Up and Down choose the rows on either side of the gap. You can also edit the query or click a row.
The gap follows the surviving rows if several disappear together. A fresh search with no matches can still select New.

Cmd+J prefers an exact name when you open the list or edit your search. If an exact match arrives after the list has
chosen a template, Enter still uses the chosen name. As before, if someone edits that template, you get the current
version. If they remove it, Farhelm explains why it couldn't launch.

## Open questions and possible follow-ups

No decision needed. A filtered or truncated list can omit a session that still exists. The plan kept the existing rule
that such an omission alone cannot prove deletion, so a stale pick can still go through in that case.

The review also found an unrelated discrepancy for a template with no host set. The template guide says it uses the
current session's host. The spec says it uses this machine. The next docs refresh should verify the guidance. This plan
leaves launch placement unchanged and code plans cannot edit that page.

## PRs

- [#6983](https://github.com/scode/farhelm/pull/6983/changes) keeps Enter from switching targets when lists change.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run --locked -p farhelm-gui --lib -E 'test(quick_switcher::)'` passed all 76 cases in
  `38cf6dfd-0d04-4b83-a7be-c8a889fb69ce`. After review, all 79 passed in `128d8e62-0eb3-473c-9df8-0a33833a0bfa`. The
  quick switcher screenshot comparisons passed at `ce440790` in `c34d1ac6-20bc-4cbb-bdcc-bb4eb81b4ca9`. I reused those
  pictures because the later fix concerns a refused key before the first frame, outside those scenes.
- The delay checker caught a missing brace in the new regression test. After correction all 80 tests passed in
  `9ce2a15f-8a9a-4d7b-8a37-5656fcb14f2d` at `69adec86`. Only a comment changed afterward.
- Formatting, diff, test delays, agent instructions, changelog, TODO and spec checks passed with 384 existing spec
  warnings. The full suite and live agent tests would add little for local keyboard selection.

## Review gate

Opus High found that a second Enter could arrive before the first repaint and that losing several matches could skip the
next session. Both fixes have regression tests. The spec review found that a busy launcher could forget the template
Enter tried before repaint. The list now remembers that choice. Independent review of the correction passed, followed by
a locally verified comment clarification. The wording review was skipped because no in-app text changed.

### Landing

The quick switcher decides which session to open. The chat change in this round cancels a file check only when chat
actually disappears. Choosing a template still opens the launcher, where the new notices about missing launch replies
and the recovered first message apply after selection. Neither changes what Enter selects. The deletion messages don't
affect selection. The cross-plan review and an independent reader of the switcher and its callers found a gap in a test.
The other unchanged rules retained their full delivery review. Checking the highlight alone would miss Enter launching a
stale command. I changed the test to edit the selected template while the list is open and check which command launches.
Only the test and its explanation changed.

The revised test passed on the aarch64 worker at `9c27bf0c` (recorder `88a6d8be-279d-428b-ad59-05c591f75912`,
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib` with filter
`-E 'test(a_pick_uses_the_template_as_the_store_holds_it_now)'`). The recorder refused a bare filter before the first
attempt started. The earlier combined run still covers the unchanged implementation. A fresh independent review verified
the test change.

The aarch64 test worker passed all 3,986 selected tests on the combined tree at `4db08880` with no runtime skips.
Recorder run `c1a27656-b6c0-40b1-8f04-2aa1350c9da5` ran
`cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib -E 'test(/direct_agent|file_link|quick_switcher|session_list|trash::|templates::|podman|container|launcher::/)'`.
The fixtures cover the shared selection, cancellation and cleanup paths. I skipped live agents and the full workspace
because the changes stay within those paths and the rule lookup tool.

`python3 -B scripts/spec-for check` passed on each rebased plan (382 warnings on the first four, 376 on the last). The
combined tree passed all 239 tests in `python3 -B scripts/test-spec-for.py`, `git diff --check`, `dprint check` on
changed Markdown, `cargo fmt --all -- --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check` and
`python -B scripts/check-test-sleeps.py`. I reused these results where only plan bookkeeping changed.

The full desktop screenshot comparison passed on the x86_64 boat at `4db08880`
(`python3 scripts/check-gui-goldens.py --jobs 16`, recorder `a3d04ad1-b57c-4593-9ebe-37007b572daa`). I reused that
comparison after the switcher test edit because neither rendering nor the reference pictures changed. I reran the
formatting, test delay and spec checks on the corrected tree.
