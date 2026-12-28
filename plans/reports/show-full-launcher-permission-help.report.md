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
