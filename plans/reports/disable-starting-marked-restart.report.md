### What this was about

After you clicked Restart/Replace for marked sessions, you could click it again and see nothing happen. The first press
had already started or queued every session that could start. The maintainer accepted the
[council’s recommendation](../../product-council/decisions/2026-12-31-marked-session-clicks-landed-review.md) with a
confident verdict. The marked bar and right-click menu keep the action visible but disable it and explain the wait.

### Things you should know

If one restart fails or you mark another session that can start, Restart/Replace becomes available again. An open menu
updates in place. A new press skips sessions already starting, so a Claude session from the first batch no longer
triggers a resume warning when the next press would only restart a shell.

### Open questions and possible follow-ups

One pre-existing keyboard difference turned up in review. When no confirmation is needed, starting from the bar moves
keyboard focus to the marked count. Starting from the menu opened with Shift+F10 returns focus to the opener instead.
The menu and marked-action rules point to different destinations. This plan only changes availability. A follow-up could
settle whether both paths should move focus to the count.

### The PRs

- [#7529](https://github.com/scode/farhelm/pull/7529/changes) disables Restart/Replace while no marked session is free
  to start.

### Checks run, reused and skipped

All 126 selected Linux tests passed at `9a31479b` with
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/session_list::(bulk_start_tests|context_menu_tests|retired_tests)::/)'`
(run `f93cfe16-1949-4e96-b87f-2c2228503c0d`). In the first run (`a42125f4-fac1-4d54-9fce-74fa516ec364`), one test looked
for new hover help after a click dismissed it. Moving the pointer away and back fixed the test. The focused rerun with
`-E 'test(/session_list::bulk_start_tests::a_second_press_leaves_the_rows_already_starting_alone/)'` passed
(`8edb6640-1b8e-4d34-baec-61005fad45ea`) before the full selection ran again.

Formatting, changelog, test-delay and spec checks passed. I reused runtime and delay checks because only comments and
the spec summary changed after testing. The tests cover both controls, queued sessions, and clicks before redraw. I
skipped broader suites because the change only affects the availability and help of this desktop action.

### Review gate

Opus passed the change. I added coverage for a second click before redraw and checked that a refusal lets the next
session start. After whole-stack spec review I clarified the rule for queued sessions and corrected comments about
individual starts. I verified those edits locally. The user-facing text review found no issues.
