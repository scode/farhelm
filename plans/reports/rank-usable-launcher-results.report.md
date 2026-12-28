### What this was about

Typing `farhelm` and pressing Enter in Replace with could select a folder that Farhelm would immediately refuse. When
the folder is fixed, agents that match only in parentheses now come before unavailable folders and setups.

### Things you should know

A new sandbox or container shows folder choices as disabled. Clicking one does nothing. Enter explains why you can't use
it. If Farhelm can't read the folders, it still explains the failure and suggests typing a path only when you can change
the folder.

A whole recent setup can replace the new environment with its own destination. In that case the first usable match still
takes priority over agents found only in parentheses. Older, retired container setups keep their place in the list
without taking Enter away from a usable match. Restart with still holds the agent fixed.

### Open questions and possible follow-ups

Typing `farhelm` can still select a past launch in an unrelated folder if the only match is the agent's “(Farhelm)”
suffix. The
[council's seventh recommendation](https://github.com/scode/farhelm/blob/main/product-council/decisions/2026-12-26-launcher-finds-agents-and-models-review.md#decision)
would put the agent first in that case. This plan kept the existing matches and gave usable setups priority. Changing
what counts as a match for that priority is a separate decision.

### PRs

- [#7081](https://github.com/scode/farhelm/pull/7081/changes) ranks launcher choices and explains unavailable folders.

### Checks run, reused and skipped

- On Linux, ran `cargo nextest run --locked -p farhelm-gui --lib` filtered to `launcher::`. An early build failed on a
  partial snapshot during integration (`--no-run`, no recorder ID). The integrated build succeeded.
  `new_environments_disable_folder_results_wide_and_narrow` failed and reproduced alone
  (`279a2c79-db92-48d6-b5e0-cf908bc806bd`, `11c71a0c-bacb-4233-9711-2b0214e9147c`). Initializing both layouts in one
  test app registered Enter twice. After isolating each case, the focused test passed
  (`7e6033ce-7c95-4a40-8197-9547d6f5843e`) and all 1,047 launcher tests passed at `9e65f03a`
  (`217c35e6-5d35-4f4a-9f91-fa2496ecb3cf`).
- Spec, agent instruction, changelog, Rust and Markdown formatting and test delay checks passed. The spec checker
  reported 371 existing warnings. Rechecked the spec and Markdown after clarifying the summary. Reused the other checks
  from `9e65f03a` because only that summary changed. Skipped unrelated suites and screenshot checks because the
  interaction is confined to launcher search and no reference scene shows the affected states.

### Review gate

The independent code review led to a shared check for retired setups and more keyboard and pointer coverage. The
whole-plan spec review found that the summary should specify the first usable setup in the existing order. I corrected
it locally and verified it against the approved detail, code and tests. The wording review found no issues.

### Landing

Enter in the launcher's search now prefers a choice you can use over a folder or setup it would have to refuse.

This landed together with eight other plans. One of them makes Launch and Clone ask for a fresh press before waking a
host (#7069). It changes when a press may wake a host, not which result Enter picks. Main had also gained the previous
landing round's eight changes to Settings, Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070 to
#7075), a refresh of the docs site (#7050), the container note and permission help changes in the session launcher
(#7064, #7068) and the changelog for v0.48.0 (text only). None of it interacts with this. Besides the TODO list, the
rebase had conflicts in the list of rules the launcher's search follows and in the history of rule decisions. I kept
both sides of each. The code landed as delivered and I made no fixes to it.

One independent reviewer covered it in full, and it was clean. An independent reviewer also compared all nine plans with
each other and with what main had gained, and found no conflict in behavior.

The open question in the executor's report still stands: when the only match is an agent's name in parentheses, should
the agent come ahead of a past launch in an unrelated folder? That needs a decision from you about what counts as a
match.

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
