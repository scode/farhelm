# Permission help in the session launcher

## What this was about

The session launcher cut off permission help after eight lines. For Guarded Codex sessions that could hide the warning
that your settings or changes inside the session can loosen the restrictions. The question mark, Guarded choice and
permission search results now show the help in paragraphs without the eight-line limit.

## Things you should know

The card still has to fit in the window. In a short window some text can still be clipped. The wider card can appear
above or below search results when it won't fit beside them. The wording, permission defaults, launch flags and link to
the docs are unchanged. A disabled result still explains why you can't choose it.

## Open questions and possible follow-ups

None.

## PRs

- [#7068](https://github.com/scode/farhelm/pull/7068/changes) Show the full permission warning in the session launcher.

## Checks run, reused and skipped

- On x86_64 Linux, a recorded `cargo nextest run --locked -p farhelm-gui --lib` selection passed all 162 tests for
  launcher search, permission wording, hover help and tooltip layout (1d788152-e062-4f92-a548-f4822aa0c447). The filter
  was
  `-E 'test(guarded_permission_help) | test(layers::tooltip_tests) | test(components::tests::hover_help) | test(launcher::search_view_tests) | test(launcher::search_tests) | test(permission::words)'`.
  The new tests use real fonts to check that the last warning is visible beyond eight lines on hover and keyboard focus
  and in both search layouts. They also check short YOLO help and opening the docs.
- Two new assertions initially failed because the tooltip tracks the inside of the control's border
  (70f26941-171b-4002-9481-b0de07c2ffa4). Comparing centers identifies the control regardless of border width. Both
  tests passed on rerun with `-E 'test(guarded_permission_help)'` (23d11f7a-9981-4967-aadc-9c4507103a9f).
- The recorded screenshot comparisons passed (06f3766f-1170-46b1-b8e1-f6e80e1aa91c) with
  `python3 scripts/check-gui-goldens.py --jobs 16 --scene '*launcher*' --scene '*tooltip*'`. Reused those and the
  unaffected tests from `b725ffc932f2` because only comments, review routing and the two tests changed later.
- Rust and Markdown formatting, whitespace, changelog, instruction references, test delay and spec checks passed.
  Skipped the full workspace and end-to-end suites because only the presentation of existing help changed.

## Review outcome

Opus found no product bugs. I strengthened the checks for which control showed the help and corrected two comments. The
whole stack was reviewed, then corrected locally. I verified that reviewing launcher search alone now includes the
existing rule about the Guarded warning. Skipped wording review because no in-app text changed.

### Landing

Permission help in the session launcher now shows the whole warning instead of stopping after eight lines.

This landed right after the change to the container note in the same launcher (#7064). Both edit the launcher, but in
separate places, and neither affects the other. Since this work was based, main had otherwise gained only the screenshot
comparison tool (#7065) and plan queue updates, which don't interact with it. The rebase had no conflicts, and this
change landed exactly as delivered. I made no fixes to it.

Two independent reviewers covered it in full against the product's rules, because it affects how a permission warning is
shown. Both were clean. A third compared this round's changes with each other and with main, and found no problem with
this one. It did find an outdated screenshot scene in the container change, which I corrected there.

This landing leaves no follow-ups about the change itself. The only things I left are older style and formatting
problems, described with the checks below. As the executor's report says, a short window can still clip some of the
help, because the card has to fit inside the window.

I reused the executor's comparison of the tooltip screenshots at `b725ffc932f2`
(`06f3766f-1170-46b1-b8e1-f6e80e1aa91c`), because nothing that landed since changes how tooltips are drawn.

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
