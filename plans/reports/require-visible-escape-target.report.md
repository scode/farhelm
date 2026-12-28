### What this was about

If a permission question first appeared behind an approval card, pressing Escape just as the card closed could refuse
the request before you saw it.

### Things you should know

Escape now leaves the question alone until you see it uncovered. That keypress also leaves help open. Holding the key
through the change does nothing. A fresh press can refuse the visible request immediately. Choosing an answer still
takes the usual 400 ms wait.

Escape can still stop a running turn while the card is up. Clearing a draft leaves a visible question available to
Escape. A different question or a reconnect needs a fresh appearance even if the request ID stays the same.

### Open questions and possible follow-ups

None.

### PRs

- [#7082](https://github.com/scode/farhelm/pull/7082/changes) Prevent Escape from refusing an unseen permission request.

### Checks run, reused and skipped

- On Linux x86-64, all 975 tests selected by
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::)'` passed at `c97e5b246a6e` (recorded
  run `7eb1d803-e001-4bfe-8cd7-ae5f1b417fa1`). This covered key routing, focus, reconnects and answer timing. Only stop
  tests changed afterward, so the other results still apply.
- All 22 tests with the filter narrowed to `test(direct_agent::tests::stopping::)` passed at `9d230509b445` (run
  `5ff8c6a2-b955-4eb3-a0d7-0c4b497c1866`). Both runs used four slots and no retries.
- Formatting, whitespace, changelog, spec structure and test-delay checks passed. Skipped screenshots and the full
  workspace suite because only keyboard handling changed and the simulated window tests exercise the timing between
  drawing and presentation.

### Review gate

Opus high review led to testing replacement requests, reconnects, tooltip retention and clearing a draft before another
card arrives. It also caught that the original change has yet to ship, so the existing release note covers both. No
in-app wording changed, so the wording review did not apply.

Full spec review found no issues at `9d230509b445`.

### Landing

Escape no longer refuses a permission question before you've seen it.

This landed together with eight other plans. Three of them change the same chat: Stop while disconnected (#7080), why a
message waits (#7078) and outdated explanations for a refused `/clear` (#7083). A reviewer read them together. The
visibility check runs only while the chat is connected, and the message about a failed Stop only while it isn't. Main
had also gained the previous landing round's eight changes to Settings, Hosts, the Stop dialogs and the rule documents
(#7066, #7067, #7070 to #7075) and the changelog for v0.48.0 (text only). None of it touches the chat. Only the TODO
list conflicted in the rebase. The code landed as delivered. The work had added to a changelog entry that has since gone
into the v0.48.0 changelog, so I moved the new part to an entry of its own.

One independent reviewer covered it in full, and it was clean. An independent reviewer also compared all nine plans with
each other and with what main had gained, and found no conflict in behavior.

This landing adds no follow-ups about the change itself. The only other things I left are three older style warnings,
described with the checks below.

On the test worker (arm64 Linux) I ran the desktop interface's unit tests with all nine plans in place. All 7,244 that
ran passed (`5db45547-ebeb-4e48-9a3c-f7eff6bcf138`). After making the corrections for this round I ran them again, and
all 7,249 passed (`34c15678-2234-4b92-bd01-a6b1fe4b2564`). I also ran them after two earlier versions of the
corrections, and those runs passed too (`802103c3-6b65-493e-97c9-70d5b6142333`, `9c40d011-6812-4297-b488-107850144a20`).
The final run skipped 19 tests that are marked to be run separately, mostly benchmarks.

I also ran the three new tests for the title band (#7076), Stop while disconnected (#7080) and a refused `/clear`
(#7083) with those corrections taken out. All three failed as expected (`fe474869-f870-4821-b216-f450035ef97a`). I did
the same for the later corrections to #7080 and #7083, taking them out one part at a time. Each time the tests for the
missing part failed (`b1cace8a-191e-4907-8190-52109f864d61`, `0a58e2ca-9007-49a1-b6a7-fd3ab4c58713`,
`85a594d7-331f-43a0-9335-72d7b938a959`).

I compared every reference screenshot of the desktop interface with its accepted picture on a rented Linux machine
(x86_64). They all matched (`cde4dd9d-4639-46e2-8a7e-3aa62f7be7ee`). That was before the corrections. Those change how
presses and connection events are handled, plus tests and text, but not how anything is drawn, so the comparison still
counts.

The Rust linter passed for the desktop interface before and after the corrections, including on the final code. I
allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the helm, supervisor and protocol tests because no plan changes their code. I skipped the end-to-end and
installer tests because the unit tests drive the changed dialogs, launcher and chat with a stand-in for the helm, and no
plan touches the installer. I didn't rerun the tests of the GPUI copy we maintain (#7077). The executor's run
(`a2f9c1cf-fd43-43fa-8b28-b39e5c473dbf`) still counts because the rebase didn't change those files. I ran nothing on a
Mac because this round's test machines run Linux.

The spec check reported no errors and 370 warnings, one fewer than main before this round. The formatting, whitespace,
changelog, instruction, TODO and test delay checks passed for the changed files. The whitespace check flags only a
generated patch file for GPUI, where the spaces are part of the format. While I was checking, main gained the v0.48.0
changelog. I moved the plans onto it, gave three of them their own changelog entries (#7069, #7077, #7082), and reran
the spec, changelog and whitespace checks. Nothing outside the changelog files changed, so the earlier test and linter
results still count. Main now matches that final tree, apart from status changes in the plan queue.

```sh
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(a_veiled_title_band_press_closes_a_menu_over_the_dialog)
  or test(offline_stop_follows_work_that_changed_out_of_view)
  or test(a_clear_refusal_survives_the_step_between_two_turns)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(offline_escape_counts_a_change_that_waited_out_of_view)
  or test(a_clear_refusal_survives_the_step_between_two_turns)
  or test(a_clear_refusal_ends_with_a_message_that_never_went)'
python3 scripts/check-gui-goldens.py --jobs 16
cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check -p farhelm-gui
git diff --check <base> <tip>
```
