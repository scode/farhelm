### What this was about

Trying to copy a warning about charges or permissions could change the setting immediately. In Settings and Host
settings, only the switch and its short label now toggle a choice that saves right away. You can select and copy the
explanation even while a save is pending.

### Things you should know

The maintainer accepted the
[council's confident recommendation](../../product-council/decisions/2026-12-28-settings-consent-review.md) to trade a
smaller click target for safe selection without adding a confirmation. The Mac tunnel warning still appears when you
turn tunnels on. Play remains separate from each sound switch. Forms with a Save button keep their existing behavior.

If you had already selected a host address, Copy could still give you the address after you highlighted a warning.
Selecting the warning now clears the field selection without moving keyboard focus. This works even if you start
dragging in the margin. Selecting the address again gives it priority again.

The app's own automatic update switch could undo a keyboard change if you held the mouse button down, pressed Space and
released the button. It now ignores that stale click. The setting still saves locally.

### Open questions and possible follow-ups

I left these wording suggestions for separate review because the plan explicitly preserves existing labels, hover help
and permission wording. The wording reviewer suggested “folder trust” for the Muse and Antigravity switches and their
shortcuts. The reviewer also flagged two phrases in Host settings. “Other hosts and launch templates still ask” means
they still need approval. “Already covered” means that allowing commands also allows managing sessions on that host.
Host changes and the active-goal check on Codex resumes still require approval. A separate wording pass could make those
limits explicit.

### PRs

- [#7146 Keep Settings switch explanations safe to copy](https://github.com/scode/farhelm/pull/7146/changes)

### Checks run, reused and skipped

- The first GUI run at 81df1689 passed 659 of 660 tests (2b8cc2fa-3659-4389-b62c-b0f43bcbad05). After Escape during a
  destination save, focus returned to Edit destination. Moving Tailscale left made Edit closer to the field that
  disappeared. I verified that Escape cancels the save's focus request and updated the expected recovery target. The
  isolated case reproduced before the test change (20d473cc-133f-4f36-aae3-5ab21501ea66) and passed afterwards
  (6912b0ca-47ac-4ff6-ab05-e3e5b9c307de). Both used
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Focus recovery after Escape during destination save' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(=hosts::settings::tests::escape_while_a_save_is_in_flight_keeps_the_field_open)'`.
- All 660 passed at 17c8c1de (b3225948-a6c4-4d18-9505-b8a587404954). Both selections of 660 ran
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings switch clicks, selection and clipboard precedence' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(settings::) | test(hosts::settings) | test(components::checkbox) | test(a_later_clipboard_write_in_the_app_cancels_a_pending_copy)'`.
  The 6,699 filtered tests cover other behavior. The Linux run exercised the Mac Copy action through the dialog and
  simulated Mac tunnel consent. No native Mac run or unrelated workspace tests because the change is confined to shared
  GUI controls.
- The full screenshot update at 17c8c1de rendered 826 pictures (e70d94e3-2c68-4621-98b0-f68aa1b0e877).
  `env FARHELM_GOLDENS_DIR=<refs> python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16 --update`.
  Inspected and published all 44 changed pictures. Host permissions had no changed scene, so the interaction tests cover
  them. The same command without `--update` matched all 826 at ff8ca69b (ea4e8744-1799-4573-8cfa-951d0f1265aa) and
  c1673ea5 (f6a960f3-ca4e-41d8-ae4b-dc0c59f7e67e).
- To check which selection Copy uses, I ran
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Copying switch help with a selected destination' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(=hosts::settings::tests::copying_tailscale_help_after_selecting_the_destination)'`.
  The first attempt was interrupted before recording a result. The next reproduced the address copy
  (5ad25877-c23b-4fc1-87ad-7a797ab3f5c5). The initial fix passed (5e90ba1e-7494-4570-83a4-db1c0c807555) but starting in
  the margin exposed the same bug (926e54e6-ca92-4b1f-a484-03a8834a1140). The final fix passed both gestures
  (a1946ee4-b746-4b80-949b-68ab7b4a65c8).
- Expanded coverage to include text fields, checkboxes and actions with
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings switch clicks, selection and clipboard precedence' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(settings::) | test(hosts::settings) | test(components::tests::checkbox) | test(components::tests::text_input) | test(actions::) | test(a_later_clipboard_write_in_the_app_cancels_a_pending_copy)'`.
  All 711 passed at ff8ca69b (5270988e-d1a2-4c24-8007-61daa07212b6). All 712 passed at c1673ea5
  (8e91feaa-9788-4f62-9a54-8d7ac98e0165), including a test for multiple selections. The filter excluded 6,650 unrelated
  tests. No runtime skips. All 712 passed again on the tested revision d18840ae, identical to the delivered c4af76f5
  (312e3cc5-bc63-4d2f-b17a-3e842b3718e6). I reused the c1673ea5 screenshot comparison because only screen reader
  descriptions and their assertions changed afterward.
- Formatting, diff, instruction, fragment, TODO, test delay and spec checks passed. After an interruption following the
  fragment check, I repeated the remaining checks. The spec checker reported 369 warnings and no errors. The Settings
  warnings predated this change.

### Review gate

The independent Opus review led to preserving update details for screen readers and allowing long labels to wrap.
Independent visual review found no regressions. The whole-stack spec review caught the earlier field selection taking
priority and a missing reference from the shared controls to the Settings rule. A follow-up review caught the drag
starting in the margin. Both reviewers verified the corrections through a delta review. The final wording review led to
two locally checked changes. Screen readers now distinguish manual updates from the schedule when automatic updates are
on, and explain that remote host updates leave sessions running.

### Landing

In Settings and Host settings you can now select and copy the text that explains a switch without changing the setting.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131), the five plans of the round before that (#7114, #7119, #7120, #7123
and #7127) and planning text. None of it changes these switches. An independent reviewer compared the ten plans with
each other and with what main had when this round started. Its one finding was that the warning about unfinished
messages could disappear (fixed in #7147). I checked my own later fixes against the other plans myself. The conflicts
were in the TODO list, where I removed only this plan's entry, and in the product's decision history, where other plans
had added entries at the same place. I kept both sides.

I corrected two code comments that list where Edit > Copy works. They had left out Host settings. I checked those
locally and changed nothing else.

The executor had already had the whole change reviewed against the rules. Two independent reviewers together read all of
it again here against every rule that applies. They found only those comments.

The executor left some suggestions for clearer labels and permission wording for a separate pass, because the plan keeps
the existing words. They are described above and have no TODO entry, so they need one if you want them.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor, the protocol and the command line program with all ten plans in place. All 14,119 that ran passed
(`3311c114-e0d6-4beb-a8d8-f6adf8b388a3`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start.

After that I made the fixes in #7147 and #7157 and corrected text in #7146 and #7149. The desktop interface and terminal
grid tests then ran again on the worker with the final code, and all 7,510 passed
(`68be0682-6617-43a2-a952-a50c43028811`). My fixes changed no code outside the desktop interface.

On an x86_64 Linux test machine I ran the desktop interface tests around my fixes. All but one of 2,511 passed
(`e03f916e-c5eb-42b8-a3b8-1f632916deb3`). The one was a new test of mine that started from a wrong assumption. I
corrected the test and it passed with its neighbours, 224 in all (`93a0ff78-510d-4716-b546-d5c9a3b153b4`). I then took
out the whole fix in #7147, and the tests in #7147 and #7157 that cover it failed, as they should. The tests in #7147
also failed when I took out only the main parts of how it hands the keyboard back, one at a time
(`a38d5578-f4b4-49a2-8eba-621be43c5450`).

Two earlier runs of these tests also failed because of mistakes in how my new tests were set up, not because of the fix
(`e9fc0845-053f-48b4-85da-c8ae64e10bfe`, `593a5973-279b-4ca2-86c7-918913fa932b`).

All 283 command line and end-to-end tests that I selected passed (`7a19f5f0-5567-405b-97f0-c54d2e76f777`). They ran
before my fixes. Both benchmarks of long chats passed (`a0cf2d3c-aa5f-4c2a-94bc-b26923f78127`), also before my fixes.

The reference screenshots all match on the final code (`28bd4eb5-775f-4392-922b-df7b4e7d61c9`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the remaining end-to-end tests and the installer tests because the unit tests cover the changed parts with
stand-ins for the hosts. I used no live hosts and ran nothing on a Mac because this round's test machines run Linux.

The website built, including the check of its internal links, and its release notes tests passed. The spec check
reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction and test delay
checks passed. While I was testing, main gained only #7146 and #7152, which are part of this round, and planning text.
After the last test runs I changed two code comments in #7147.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib \
  -E 'test(desktop::) | test(layers) | test(prompt) | test(focus) | test(launcher::) | test(settings::)'
cargo nextest run --locked -p farhelm-gui --lib -E 'test(outlives) | test(layers) | test(exit)'
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
cargo nextest run --locked -p farhelm-gui --lib --release --run-ignored only \
  -E 'test(/rendering::benchmark_plain/)' --no-capture
python3 scripts/check-gui-goldens.py
cargo clippy --locked --workspace --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python3 scripts/check-agents-md.py
python -B scripts/check-test-sleeps.py
python -B scripts/test-check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
