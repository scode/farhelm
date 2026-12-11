# Align the prompt in experimental Antigravity sessions

## What this was about

In an experimental Antigravity (ACP) session the cursor appeared a line below the › mark and indented past the prompt
gutter. The mark and the editor were already side by side. The editor kept the padding and line height of a form field
even with its border turned off.

## Things you should know

The cursor now starts two character cells from the left edge of the mark, on the same line. The mark stays by the first
row when the prompt grows. Shift+Enter and automatic wrapping both start the next line under the first character. The
mode line stays below the editor. The change applies only to the ACP editor. The launcher, templates and terminal
sessions retain their existing layout.

The spec review also found missing declarations of existing GUI dependencies and product rules. I corrected the
declarations and narrowed the corresponding review feedback. No product rule changed.

## Open questions and possible follow-ups

No decision is outstanding for prompt alignment. Two independent issues are already in the review queue. The app
identifies attachment buttons by their positions in the list, which can change when you remove an attachment. And the
launcher spec still describes request keys that the app no longer sends. Neither affects prompt layout.

## PRs

- [#5294](https://github.com/scode/farhelm/pull/5294/changes) aligns the ACP editor with its prompt mark.

## Checks run, reused and skipped

- With a fake agent stream and real bundled fonts, `cargo nextest run -p farhelm-gui --lib` filtered to
  `-E 'test(the_prompt_caret_and_text_start_two_cells)'` reproduced the bug on the original editor
  (`9518f567-576e-4262-84e7-9e2fbe12c6c4`). The cursor was about 10 pixels too far right and 9 pixels too low. The first
  run with the fix (`2b98bdb8-ba97-4f0d-9bee-25567dfe36e6`) exposed an error in the test's rounding of the third row.
  After correcting that expectation, `247e13d0-8af1-4594-b165-16cf73f36843` passed for an empty prompt, typed text,
  Shift+Enter and wrapping in a 320-pixel pane at 20 points.
- The same nextest command passed all 174 selected tests with
  `-E 'test(direct_agent::) | test(components::tests::text_input::) | test(text_size) | test(the_launchers_paths_and_command_are_monospace) | test(prompt_and_conversation_rows_follow)'`
  (`5358b745-be18-43c3-b61f-7435eac4d089`). `python3 scripts/check-gui-goldens.py --scene 'text-input*'` matched the
  existing input pictures (`dca11337-90fa-44a3-89c6-fb8cd6375922`). There is no ACP screenshot in that set.
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings` passed. These results still apply from `d13229d4` because
  only comments and Markdown changed afterwards.
- `cargo fmt -p farhelm-gui -- --check`, `python -B scripts/check-test-sleeps.py`, `dprint check` on changed Markdown,
  `python3 releasing/check-changelog.py format` and `python3 -B scripts/spec-for check` passed. Repository-wide
  `dprint check` flagged only the unchanged triage archive. `python3 scripts/check-agents-md.py` failed on eight
  existing heading citations in review records. An isolated checkout of the base (`6596189a`) gave identical
  diagnostics.
- I skipped live agent turns and the terminal smoke suite. Neither exercises the local ACP layout more directly than
  measuring the painted cursor and text in the test window. I ran the rendering checks on Linux only.

## Review gate

The independent Opus 5.5 high review passed after I clarified how the editor gets its line height and documented the
test setup. The PR and whole-stack spec reviews passed on `8e133cc6`. The reviewers verified the additional declarations
against existing callers. They also noted omissions in unrelated spec summaries about saving template prompts and
waiting for the host to reply. Neither changes the behavior of this editor.
