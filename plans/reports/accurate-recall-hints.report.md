## What this was about

After a disconnect, a single unsent prompt could be in history without any hint about how to find it. In other cases the
note suggested Up even while the slash menu used it to select a command.

## Things you should know

For a single unsent message left in history after a disconnect, the note now says “Up browses history”. With the editor
available, press Up to recall the latest prompt and keep pressing to reach earlier prompts. It names history without
suggesting Up while the slash menu takes the arrows or a permission request waits over an empty editor. That request
stops a held arrow. A fresh press can still start browsing. Key behavior is unchanged.

The total includes every returned prompt, even when delivery is uncertain. Blank prompts without files count toward that
total but stay out of history. If only some prompts can be recalled, the note gives that count separately. Repeated
identical prompts can still share a history entry.

## Open questions and possible follow-ups

None.

## PRs

- [#7152](https://github.com/scode/farhelm/pull/7152/changes) updates the returned prompt note in Farhelm chat.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Returned prompt history' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`.
All 1,253 selected tests passed before and after the resize correction in `83a00c10-3c20-4b3f-b3a3-8a568ea2a33e` and
`dac112b3-6806-49b8-8d8b-af163f3175fe`. With the mixed return regression, all 1,254 selected tests passed in
`7288830c-ef85-40d3-9517-4ccb8fb188c3` and again after the wording edits at `28d075fd` in
`d77e093d-6aeb-4f6c-b8df-d8cccfa93673`.

I reran the checks on the final revision. The chat tests check the note and press Up as menus, permission requests,
drafts and forms change. I skipped unrelated suites and live agent launches because the change only affects the chat
display and the tests exercise the rendered editor with simulated returns.

Rust and Markdown formatting, whitespace, TODO, agent instructions, test delays and changelog checks passed. The spec
checker reported 369 warnings and no errors.

## Review gate

Opus found that a resize could leave the hint stale and that narrow window tests could miss a clipped hint. I refreshed
the note after layout changes and strengthened the display checks. The full spec review found that a group containing a
blank prompt could overstate how many prompts were in history. The independent follow-up spec review verified the count
correction at `9533c29f`. Gemini flagged a repeated phrase and a missing verb. I fixed both and verified those wording
edits locally.

### Landing

After a disconnect, the note about your unsent messages now tells you how to find them even when there is only one. It
no longer suggests the Up key while the slash menu is using it or a permission request is waiting over an empty editor.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. #7122 and #7125 change links in the same chat
view, which this note doesn't use. An independent reviewer compared the ten plans with each other and with what main had
when this round started. Its one finding was that the warning about unfinished messages could disappear (fixed in
#7147). I checked my own later fixes against the other plans myself. The only conflict was in the TODO list, where I
removed only this plan's entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One independent
reviewer read all of it again here against every rule that applies and found nothing to fix.

This landing leaves no follow-ups.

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
