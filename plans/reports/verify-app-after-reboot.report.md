### What this was about

When the Mac installer refuses an update because the installed version is too old or can't be determined, it recommends
uninstalling first. If uninstall can't finish, the fallback used to tell you to reboot and delete the app at the
original path. Another app could have taken its place during the restart.

### Things you should know

As requested in the earlier review, the installer and guide now tell you to check the app at that path after restarting.
Leave it alone unless it's the Farhelm app you meant to remove. Check that each command (`farhelm` and
`farhelm-desktop`) belongs to this installation before removing it. The normal uninstall instructions still don't ask
you to reboot. This changes advice only. Farhelm performs no new checks or deletions.

### Open questions and possible follow-ups

None.

### PRs

- [#7494](https://github.com/scode/farhelm/pull/7494/changes) covers the installer message, guide, rule and regression
  tests.

### Checks run, reused and skipped

All 39 installer tests selected by `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/^installation::/)'`
passed on Linux at `2f48146dc` (run `75967944-6118-4266-be77-4ab374807313`). The tests use temporary homes and check the
order, app and command paths, and leave-alone instructions for old, missing and unreadable version records. I reran the
suite after strengthening the test, so no earlier results were needed. The final revision passed
`cargo fmt --all -- --check`, `dprint check` on changed Markdown, `git diff --check 9b97858b1`,
`python -B scripts/check-test-sleeps.py`, `scripts/spec-for check` (369 warnings, no errors),
`python3 scripts/check-agents-md.py`, `python3 -B scripts/todo-picker.py check` and
`python3 releasing/check-changelog.py format`. I skipped live Mac installation and reboot tests because the change only
affects instructions and the live install is off limits.

### Review gate

Opus found no behavior issues. I clarified the release note and two code comments. The whole change received a spec
review. I corrected and verified one test locally so it proves the version record is missing in one case and oversized
in the other, both before and after the refusal. The user-facing text review found no issues.
