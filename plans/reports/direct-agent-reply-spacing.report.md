### What this was about

In the Farhelm chat view in 0.48.0-rc.14, progress replies between tool calls sometimes left their bullet and age on an
empty line above the text. Starting a reply with two newlines reproduced that layout. The original input wasn't
available.

### Things you should know

Farhelm now waits for the first line it will show before drawing a bullet. When the reply is complete and its time is
known, the age appears on that line too. This works as text arrives and when you reopen the conversation.

Only ordinary leading blank lines disappear. Indentation, paragraph breaks, trailing blanks, quoted lines and blank
lines in code stay. A reply made entirely of padding draws nothing but still separates groups of tool calls and counts
as an answer. The recorded conversation is unchanged.

### Open questions and possible follow-ups

None for the fix. The spec review noted an old rule count in the explanation for the transcript spec's size exception.
That explanation already calls for separate summary maintenance. It has no effect on the size check or on replies.

### PRs

- [#6742](https://github.com/scode/farhelm/pull/6742/changes) keeps the bullet and age beside the first visible line.

### Checks run, reused and skipped

- On Linux, `cargo nextest run -p farhelm-gui --lib --release -E 'test(reply_padding_never)'` failed as expected before
  the fix on the first newline (`c71f6ec1-6054-4ef7-960a-aa1ce4c3c39e`).
- All 963 tests passed with `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`
  (`8069aa44-cdbe-4858-bc2c-fb591597f996`). This covers streaming, replay, grouping, table copy, selection and
  scrolling. I first ran that suite with `--release` (`6fccf45f-0f69-46b1-9962-12762d231260`). The new tests passed but
  293 others failed. GPUI disables the selectors these tests use in release builds. I checked one failure with
  `-E 'test(a_clamp_to_the_exact_bottom)'` in the normal profile (`e103cc4d-9c16-4306-85f3-708005ab49ef`) before running
  the suite there.
- The 14 release transcript benchmarks ran (`a11f912e-62e2-4714-a254-c27dae2b2e86`) and the long comparison of drawing
  visible rows against drawing everything passed (`fbcde245-7596-45c5-91bf-03b56ee13364`). These use
  `--release --run-ignored only` with `test(/rendering::benchmark_/)` and `test(shows_in_nothing_for_long)`.
- Reused the passing `check-gui-goldens.py --scene 'direct-agent-*'` comparison (`bc6921c2-e3d5-46f4-bb3b-1d34c8f04371`)
  from the working tree on `a037856b` with the fix applied. Rendering code is identical to the final revision. Only
  tests and prose changed afterwards.
- GUI Clippy with warnings denied, Rust formatting, dprint, test delay, spec, changelog format and diff checks passed.
  Skipped other suites and live sessions because only reply layout changed and the recorded synthetic input reproduces
  it.

### Review gate

Opus High found no implementation problem. I added the suggested grouping test and gave the bullet fix its own changelog
entry because it affected the previous stable release. The combined PR and whole-plan spec review was clean at
`da0f23e7`. Skipped the wording review because no in-app wording changed.
