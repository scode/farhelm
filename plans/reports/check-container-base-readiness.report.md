### What this was about

After a recipe switched to a base that only works in a sandbox, New container could still say Ready, suggest a first
build or show an old failure. Launch would refuse the recipe. The launcher now explains the incompatibility as soon as
the recipe changes, even if the window stays open.

### Things you should know

Running work, host problems and active checks still come first. If the launcher can't read the current recipe, it says
so. Settings still shows the old image for cleanup. Switch back to a supported base and the launcher can show that
image's history and any warning that you need to rebuild to pick up edits. Launch rules are unchanged.

### Open questions and possible follow-ups

If you edit packages and the host's image status fails to refresh, Ready may still lack the rebuild warning. This
existing issue is tracked in `review_feedback_queue/trailing-stale-ready-after-refresh.md`. The plan preserves the last
known status for compatible recipes, so it leaves that freshness issue open.

Two separate reports remain open because this plan only changes launcher status. Switching from a Tensorlake snapshot to
a container image can leave a billable snapshot with no direct removal action. Also, the Settings Rebuild test can miss
a regression that prevents retrying a failed first build after the host recovers.

### PRs

- [#7064](https://github.com/scode/farhelm/pull/7064/changes) Check the current recipe before showing container build
  status.

### Checks run, reused and skipped

- On Linux x86-64 at `1a5d4bbf9939`, all 110 selected tests passed, including 22 Settings regressions. Recorded
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(launcher::environment) | test(settings::recipe_place_tests)'`
  with four slots and no retries, run `5455456a-49e8-4171-b0ce-0f2d2a2e6a3a`. The tests switch bases under an open
  launcher and read the accessible status.
- Checked formatting, whitespace, changelog structure, spec references and test delays. All passed. Reused the 110 tests
  at `bdc544e5b388` because only spec routing and a comment changed after the run. Rechecked formatting and spec
  references there. Skipped full-system tests and screenshot comparisons because only the status text and its priority
  changed and no golden scene exercises those states.

### Review gate

Opus high found six tests whose sample host was still checking, confirmed in run `73585b9d-9ddd-4506-b0c0-38ab46f15c5f`.
Those cases now start after the check finishes. Separate assertions cover an active check, warning color and which
errors take priority. The missing-recipe note stays brief because the picker already names the recipe.

Both spec reviewers checked the full change at `1a5d4bbf9939`. I corrected the Settings rule references and a comment on
retained history, then verified both locally. The wording review found no issues at `bdc544e5b388`.
