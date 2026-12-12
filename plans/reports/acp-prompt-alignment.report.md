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

### Landing

#### What landed with it

This was the only plan in the round. Since the stack's base, main gained the Guarded Codex change
(`codex-guarded-review`, #5293), which landed in the round just before. The two share only TODO.md, where each removed
its own entry; the rebase keeps both removals. An independent cross-plan review and the landing spec review both found
no interaction: the Codex change touched launch composition, the permission help and the session list's tests, none of
which this plan's prompt editor uses.

#### Fixes made at landing

Rule text and history only, from the spec-compliance review. Neither changes what a rule requires:

- The summary of R-P2FZ3, the product rule for the direct-agent surface's look, now also says a fold the user changes
  stays as they left it, which only its detail had said. Its enforcement now also cites this plan's new layout test,
  which checks the two-cell gutter that rule names.
- The summary of R-XJGTX, the desktop app's rule for the surface's text size, now also says the text size shortcut never
  reaches the prompt editor, which only its detail had said.
- History entries record both.

#### Review

Two spec-compliance reviewers each checked the change against one part of the routed rules. Neither found a violation or
anything that needs you. The editor change keeps the two-cell gutter (R-P2FZ3) and the shared text size (R-Q52B9). Every
entry the change added to the shared components' and the launcher's module manifests is true, including the ones the
plan did not list. Those entries make future changes there route to more rules. The narrowed review-feedback item still
matches the four modules that lack their dependencies. One reviewer asked for the two summary fixes above, then checked
them and found them clean.

#### Possible follow-ups

The report's open questions and follow-ups stand.

#### Checks

Run now on the maintainer's SSH test worker, an arm64 (aarch64) Ubuntu machine, at the rebased stack before the fixes
made at landing (those changed only rule text and history):

- the desktop GUI crate's tests through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop -E 'package(farhelm-gui)'`): run 7f6d2359, 3846 passed, 4
  skipped by the test list, no runtime skips. This includes the plan's new layout test with real fonts;
- `cargo clippy --all-targets`: only the unused `save_ntfy_config` warning in the helm that main already has.

Run now, locally: `cargo fmt --all -- --check`, the test-sleep check (`python -B scripts/check-test-sleeps.py`) and
`python3 releasing/check-changelog.py format`: passed. At the final tree: `python3 -B scripts/spec-for check` (0 errors)
and `dprint check` on every Markdown, MDX, JSON and TOML file the change touches (the changelog fragment is excluded
from dprint): passed. `python3 scripts/check-agents-md.py` reports the same errors main already has, so the renamed
review-feedback heading broke no citation.

Skipped: the rest of the workspace tests, since the change is limited to the desktop app's ACP prompt editor and its
tests, and main's only code change since the stack's base touches nothing they use. Also skipped: the GPUI screenshot
goldens and the GUI smoke, since only the direct-agent prompt uses the changed editor style and no golden scene or smoke
step draws it (the executor's run of the text input scenes matched); the docs website build, since no docs page changed;
the desktop app crate's tests, since nothing in `crates/farhelm-desktop` changed; and live agent turns.
