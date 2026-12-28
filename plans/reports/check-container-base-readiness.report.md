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

### Landing

The note under Container host now tells you when the chosen recipe can't run in a container, before it mentions an old
image or a first build.

This landed together with the change that shows the full permission warning in the session launcher (#7068). Both edit
the launcher, but in separate places, and neither affects the other. Since this work was based, main had gained only the
screenshot comparison tool (#7065) and plan queue updates, which don't interact with it either. The rebase had no
conflicts.

I made one correction. The executor's report says no comparison screenshot shows the states this work changes, but one
does: the scene where a container checkout is refused because of its name. Its sample host was still being checked, so
the note changed from "Checking build status…" to "Checking container host…". The new note is right, because an active
host check comes first. Left alone, the screenshot comparison would have failed on main. The scene now uses a host whose
check has finished, so it shows the same picture as before. Nothing in the app changed.

One independent reviewer checked this change against the product's rules, and relied on the executor's full review for
the supervisor, protocol and release rules, which this change doesn't affect. That review was clean. Another compared
this round's changes with each other and with main, and predicted the screenshot mismatch. A fresh reviewer then checked
only my correction. That review was clean too.

The three follow-ups the executor left in its report still stand, for the reasons given there. This landing adds no
follow-ups about the change itself. The only other things I left are older style and formatting problems, described with
the checks below.

On the test worker (arm64 Linux) I ran all of the desktop interface's unit tests with both of this round's changes in
place. All 7,162 passed (`3a209837-598c-499e-9ca6-d4cb5fe3bb53`). My correction to the container change's screenshot
scene came after that run. It changes only how one screenshot scene is set up, and none of those tests draw that scene,
so the run still counts.

I compared every session launcher screenshot with its accepted picture on a rented Linux machine (x86_64). The first run
failed only on the refused container checkout scene, in light and dark, because of the container change (#7064) and not
the permission help change (`970577e9-22de-4c4d-b73b-ed3f96e05720`). After the correction they all matched
(`8d835853-7960-4e35-b246-1d92093053c0`), so no accepted picture changed.

The Rust linter passed for the desktop interface after the correction. I allowed three style warnings that were already
on main: an error type with one much larger case (`large_enum_variant`), a roundabout error check in a test
(`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this
work. They have no TODO entry, so they need one if you want them fixed.

I skipped the end-to-end, installer and Mac tests because neither change touches what they cover.

The spec check reported no errors and 371 warnings, the same as main before this round. The formatting, whitespace,
changelog, instruction, TODO and test delay checks passed for the changed files. The Markdown formatter also lists six
files that were already unformatted on main: five Mac VM test guides and the archive of triage outcomes. I left them
because this work doesn't touch them, and the archive's records are frozen. Main now matches the tree I checked, apart
from status changes in the plan queue.

```sh
cargo nextest run --locked -p farhelm-gui --lib
python3 scripts/check-gui-goldens.py --scene '*launcher*'
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check --warnings
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check
cargo fmt --all --check
git diff --check <base> <tip>
```
