### What this was about

A user could press Launch in New or Clone while the host still looked connected and unknowingly wake a sandbox that had
just suspended. That starts billing again.

### Things you should know

If the host went to sleep unseen, the launcher keeps the draft and shows the host state beside the buttons. A fresh
press can wake it. Seeing the change while holding the mouse button is too late. A connected host or one already shown
asleep still takes one press.

Enter on a highlighted recent repository can fill the form even when it can't wake the host yet. If that setup targets a
different place from the form, the launcher checks the host the row offered. A managed checkout gets its new folder
after reconnection. A stale press can't launch later when a settings read finishes, and the launcher explains when it
cancels an earlier accepted launch. If the host falls asleep under a setup or YOLO question, answering the old question
cannot wake it. Review the current setup before pressing Launch again.

### Open questions and possible follow-ups

No decision needed. The phase stays readable even if the picker clips a long host name. Wider picker layout and
scrolling warnings were explicitly left for separate work. Hidden quick launches have no visible form and use the
consent given when the shortcut was set up. Restart with and Replace with already checked for an unseen wake. The
request explicitly preserved all three paths.

### The PRs

- [#7069](https://github.com/scode/farhelm/pull/7069/changes) requires a fresh press before an unseen host wake in New
  and Clone.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^launcher::/)'`
  passed all 1,049 launcher tests on `2a2c7afe` (`ee45f63c-461a-467e-a8a0-67f68d4604c5`). They cover old buttons, held
  clicks, Enter, changed installations, pending setup, launch answers, recents, checkout allocation and real text
  widths.
- Three screenshot fixtures initially clicked before presentation (`8d0c73b3-1b54-44f4-b2b8-39523345d018`). After fixing
  them, their focused render and the full render passed. I inspected all eight changed pictures from the final recorded
  `scripts/check-gui-goldens.py --update` (`4a538287-268b-4711-8657-fa075dafe75b`). Only the host status changed in four
  scenes across both themes. After an interrupted comparison that produced no recorder ID, `--scene 'launcher-*'`
  matched the published references (`857b753c-ea0d-4dd7-8fe5-e0cc29838edd`).
- Reused the launcher tests and full render because only screenshot hashes changed afterward. Rust and Markdown
  formatting, instruction, test-delay, TODO and changelog checks passed. The spec checker reported 371 warnings and no
  errors. Skipped unrelated suites and live sandbox launches because the change is confined to desktop input and
  display, and the fake helm checks the commands without incurring charges.

### Review gate

Opus high caught the cancellation alert, missing setup-read coverage, misleading wording and the need to refresh
screenshots. All four were addressed. The whole-plan spec review led to a clarification about history folders, search
rule references and a comment correction. A delta review verified the corrections and identified two more scrolling
references, which I added and verified locally. I applied all four Gemini 4 Neon high wording fixes and verified the
labels, alerts and screenshots at the final revision.

### Landing

Launch and Clone now ask for a fresh press when the host went to sleep without the launcher showing it.

This landed together with eight other plans. One of them ranks the launcher's search results (#7081). It changes which
result Enter picks, not when a press may wake a host, so the two don't affect each other. Main had also gained the
previous landing round's eight changes to Settings, Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070
to #7075), a refresh of the docs site (#7050), the container note and permission help changes in the session launcher
(#7064, #7068), the screenshot comparison tool (#7065) and the changelog for v0.48.0 (text only). None of it changes how
this works. The rebase had one conflict besides the TODO list: this work and an earlier one had each added a rule to the
list the launcher's search follows. I kept both.

I made two corrections, neither of them to the code. The first is to a rule. The work had narrowed the promise that a
recent setup stays tied to the host installation you picked it from, so that it covered only folders (R-AQDRR). The code
does behave that way for a recent setup of a managed checkout. But the review feedback queue has an open item about
exactly that, asking whether the code or the promise should change (`trailing-recent-repository-host-change.md`).
Changing the promise here would have settled it without you, so I put the old text back. That item waits for a later
triage and doesn't affect approving this plan.

The second is to the changelog. The work had added to an entry that has since gone into the v0.48.0 changelog, so I
moved the new part to an entry of its own.

Two independent reviewers covered the change in full. One found the narrowed rule and nothing else. The other had seen
the same edit and thought it acceptable. A follow-up review of the round's corrections, by three new reviewers, found
nothing wrong with this one. An independent reviewer also compared all nine plans with each other and with what main had
gained, and found no conflict in behavior.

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
