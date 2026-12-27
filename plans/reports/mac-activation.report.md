## What this was about

On a Mac, clicking to bring Farhelm forward could stop a session without a question, replace the clipboard with a
directory or command, open a link, or send the click to a terminal program. The maintainer chose to use that click only
to activate the window.

Farhelm ignores the press, motion and release, including the rest of a double- or triple-click. A fresh click works
normally. Dragging an inactive window by the empty title bar still moves it. Linux keeps its existing behavior.

## Things you should know

Nobody has tried this change on a Mac yet. The shared test Mac remained unreachable. The decision on this plan allows
delivery after checking from Linux. The Mac window now marks the press before translating Control-click into a right
click. Otherwise the terminal could receive that press and the next ordinary click could go missing.

On a Mac, bring Farhelm forward by clicking over Stop, a copy button, a printed link and a terminal program that uses
the mouse. Repeat with Control held down. After each attempt, check that the first ordinary click works. Use a
disposable session for Stop. Also drag the window by its title bar while it is in the background.

## Open questions and possible follow-ups

No decision remains. Native testing is still useful because simulated events cannot establish which presses macOS marks
or how it handles the release after a drag.

## PRs

- [#6956](https://github.com/scode/farhelm/pull/6956/changes) Use the first Mac click only to raise the window.

## Checks run, reused and skipped

- On Linux, `cargo check --target aarch64-apple-darwin` passed for the vendored Mac window code in a scratch crate using
  `gpui_platform` with `font-kit` and `runtime_shaders`. The first attempt needed the documented placeholder for the
  Mac-generated Metal shader. This checks Rust types only, without linking or running the app.
- The spec check found no errors and 384 warnings. The instruction, changelog, patch application and whitespace checks
  passed. Checked formatting with dprint on changed Markdown and the new archive entry separately. The archive as a
  whole still has earlier formatting differences. Its older entries are frozen.
- Reused 362 passing Linux GUI tests at `204a171a`, run `7eb36cc1-7f25-4a26-9331-60c3d0fbe2fc`, including Stop, copy,
  text selection, terminal reporting, chat links and file drops after dragging the title bar.
  `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'activation_click|desktop::tests::|focus_tests::|session_pane::header_tests::|session_pane::details_tests::|terminal::attached::tests::.*(mouse|click|link|drag)|direct_agent::.*link|components::tests::.*button|a_printed_web_address_opens_on_click|text_selection' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/activation_click|desktop::tests::|focus_tests::|session_pane::header_tests::|session_pane::details_tests::|terminal::attached::tests::.*(mouse|click|link|drag)|direct_agent::.*link|components::tests::.*button|a_printed_web_address_opens_on_click|text_selection/)'`
- Reused 20 passing Linux GPUI tests at the same revision, run `64d7791c-7be1-4499-a481-3a1e66c56dc5`.
  `python3 scripts/record-test-run.py --kind development --selection 'vendored gpui native keys, driver record, hitbox occlusion, accessibility press, motion preference, activation token, ellipsis and right-to-left wrapping' --concurrency 'libtest default threads' -- cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support --test native_key_metadata --test driver_record --test hitbox_occlusion --test accessibility_press --test reduce_motion --test activation_token --test mixed_font_ellipsis --test right_to_left_wrap`
- Reused GUI Clippy with warnings denied and the test-delay check from `1dd0f967`, after replacing a redundant test
  closure with the same function. That was the only Rust edit after the tests. The rebase preserved the patch. Dictation
  checks the modifier keys when the window activates, the updater changes startup configuration and text fields handle
  paste differently. None changes mouse dispatch. Host, supervisor and release work was unrelated. Skipped the workspace
  suite because the change concerns desktop pointer input.

## Review gate

Opus found that a native drag could swallow the next file drop, Control-click could pass through, and existing text
selection could clear. Fixed all three, clarified repeat clicks and added regression tests. Spec review deferred to
landing (#6855). Skipped the wording review because no in-app text changed.

### Landing

#### What else landed

Five plans landed together in this round, this one third. The others are `recover-waiting`, `ended-drafts`,
`invalid-template-keys` and `preserve-final-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- The round before this one: `uninstall-retained-keys` (#6949), `attachment-lifetime` (#6950) and
  `slow-host-remove-and-forget` (#6945).

None of these changes what a click does.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, and read the code and tests for bugs. One more read the five plans of the round against each
other and against what main gained. Nothing needs a decision from you beyond the one below. The landing fixed these:

- If you brought Farhelm forward with a Control-click and quickly clicked again without Control, the second click could
  still get through. It is now ignored too, like the rest of a double-click.
- The new click filter was active in the tests on Linux but left out of the Linux app, so the tests checked something
  slightly different from the app. It is now in both, and does nothing on Linux.
- The written rules now say what the first click leaves alone. A ring around the focused control stays. The click
  doesn't count as you moving on, so a session that finishes starting right then can still take focus.

Three more reviewers then checked the landing's fixes across the round, and two more checked the corrections that
followed. The last corrections changed only comments and an open review finding, so the landing compared them with the
code itself.

#### What changed in the report

- "Including the rest of a double- or triple-click" has one exception, a second click with Control held. It is described
  below.
- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- Nobody has tried this on a Mac. The test Mac couldn't be reached, and the landing monitor decided on your behalf to
  deliver the change without that. The report lists what to try. TODO.md has an entry under "Plan decisions to revisit"
  (#6961) if you want to change that.

From the landing's review:

- If you bring Farhelm forward with a Control-click and Control-click again right away, the second one counts as a new
  click, so a terminal program can get one right click. Both reviewers found it. macOS code in Farhelm reports each
  Control-click as a single click, and changing that affects every right-click. The landing didn't want to do that
  without a Mac, so it wrote the exception into the rule (R-RXA7R).
- What a Cmd-click on a Farhelm window in the background does is not known. macOS may deliver such a click without
  bringing the window forward. One reviewer noted it. It takes a Mac to find out, so the landing left it. Nothing tracks
  it.
- If macOS ever asks Farhelm about such a click but then doesn't deliver it, the next ordinary click would be ignored.
  The same reviewer noted it from reading the code. It also takes a Mac to find out, so the landing left it. The things
  to try in the report include checking that the first ordinary click works.

The landing leaves nothing else.

#### Checks

Checks run now, on the five plans of this round together. Most of them ran on more than one version, because the landing
made fixes in between. The first reviewers read commit 927186bb. The first fixes gave 0a4db1fb, the next gave 45017c4f,
and the last ones, which only change comments and an open review finding, gave the final version fe84d96e. The landing's
fixes change only the desktop app, documents and written rules. So the results from outside the app still count at
927186bb, and all app results at 45017c4f still count. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at 45017c4f; all 6931 passed, 19
  more are ignored by design (run ee9d37da-ce64-453a-9f25-1f4c1601f51c). They also passed at 927186bb (run
  73685681-26d1-4d3e-a289-7f90c17e960e) and 0a4db1fb (run 89c5e78e-8a88-4262-8800-82afa69516c3).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed at 45017c4f too.
- The first of the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke`, at 45017c4f. Of
  49 tests, 48 passed, and the one that pastes is always skipped on Linux (run 389d3472-0efa-4471-87b8-9206efd95cb7).
  Earlier runs gave the same result at 927186bb (run bd5570ca-9f32-465f-9095-aa30993dbf55) and 0a4db1fb (run
  33d1c3b6-a667-47f8-926b-8d0b0c628ce2).
- The second, `scripts/test-worker/test-worker.sh gui lifecycle`, at 45017c4f; every step passed (run
  d389fb25-b6c6-4305-83e3-0609f16e2dc6). It also passed at 927186bb (run b0e3270f-7389-4205-8a5a-69e407b920fb) and
  0a4db1fb (run 61b39a4d-0ddd-4895-988b-120feb9dcaaa).
- The tests the landing added or changed, on their own. They passed (runs efc80058-a405-487a-b294-232b923351f2,
  5cec1614-0f0a-4e50-90b1-2ce74ae15a45 and 82d61881-69e7-4b44-aef4-fc39ea17110e). Two were also tried with their fix
  taken out, and failed as they should: the one for the Control-click (run 652f7fce-987e-4e13-be8f-87be6189b167) and the
  one for the accent in New's text fields (run 07e6f807-b73e-48fe-a428-312fdbfd6ccb).

On two rented cloud machines (Linux on x86_64):

- Everything else in the workspace, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 927186bb; all
  8160 passed, 182 more are ignored by design (run f6bb4fea-0c4d-4bc6-9981-926fc19857d2). One of the 8160 skipped
  itself, because the machine has no zsh.
- The reference pictures of the app, `scripts/boat/boat-tests.ts goldens`; all match, so none had to change. They ran at
  927186bb (run 31ca3af4-2bc9-45d4-b5a1-40d5341fa711) and one line of a test before 0a4db1fb (run
  5480d911-f088-4f39-a7ea-0c85480c2084). The later fixes draw nothing differently.

On the development machine these passed at fe84d96e: `python3 -B scripts/spec-for check` at each of the round's five
commits (0 errors and 385 warnings at the last), `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
`python3 -B scripts/test-gui-agent.py`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
`python3 scripts/check-gui-lints.py`, `python3 scripts/check-crate-layering.py`, and `dprint check` (Markdown
formatting) on the changed files, except the triage archive, which main already had unformatted.

Earlier runs that failed, and why:

- A run of the changed tests after the first fixes didn't compile, because a new test used a private name (run
  5017d05f-e1d0-481e-993f-634f878de4a3). The landing corrected the test.
- The first run of the app's unit tests at 45017c4f failed only the new test for New's text fields (run
  d3747a51-4a40-4493-af5a-1a4612e24a82). The worker had reused the build with the fix taken out. After a rebuild all
  passed.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real host reboot. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
