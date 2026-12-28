## What this was about

A disconnect could erase a download error before you finished reading it. A chat could also report a download result or
copy error in a window banner while you were reading the reply, just because the agent had started rewriting it.

## Things you should know

If you lose the connection to the helm or another window takes over, Downloads keeps undismissed download errors from
chat and terminal tabs, including hidden tabs. Two failures for the same file appear separately. An error you read
without dismissing can appear there again. Clearing it keeps it cleared.

The chat you’re reading now shows the result on its status line during a rewrite. Background chats still use notices.
Copy errors stay out of Downloads. Quitting still clears results and an interrupted save can still have an unknown
outcome.

## Open questions and possible follow-ups

None.

## PRs

- [#7158](https://github.com/scode/farhelm/pull/7158/changes) keeps download errors across disconnects and shows
  transfer results in the visible chat.

## Checks

I ran
`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Download outcomes on reset and rewrite' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(direct_agent::|terminal::set::|terminal::files::|store::downloads::)/)'`.
All 1,639 selected tests passed at `4e110f1a` in `c11166e2-a7c1-457b-b5e8-69ee019c9273`. I reused no test results. I
reran the checks at `8a7e6085` after review. All 1,640 passed in `4a6a443f-506b-4e9a-9977-85251e84f72c`, including the
added window takeover test.

The tests release both tabs, reconnect repeatedly, check the two results in Downloads and clear them. They also finish
transfers between a reply changing and the next chat frame. I skipped unrelated suites and live transfers because the
GUI tests control that timing and the transfer protocol is unchanged.

Rust and Markdown formatting, whitespace, TODO, agent instructions, test delays and changelog checks passed. The spec
checker reported 369 warnings and no errors.

## Review gate

Opus found stale comments on when a tab hands off a failure. I corrected them, stopped a cancelled copy from showing
progress during cleanup and added the takeover check. Both spec reviewers found the full change compliant at `8a7e6085`.
I skipped the wording review because no in-app wording changed.

### Landing

Download errors you haven't dismissed now stay in Downloads after you lose the connection or another window takes over.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. #7122 and #7125 change links in the same chat
view. An independent reviewer compared the ten plans with each other and with what main had when this round started. Its
one finding was that the warning about unfinished messages could disappear (fixed in #7147). I checked my own later
fixes against the other plans myself. The only conflict was in the code for those links. #7122 had already made the
change that keeps download results and copy errors in the chat you are reading while the reply changes. I kept main's
version, so this PR no longer changes that file. For that half of the plan it only adds tests and rule text.

I changed nothing else in the PR. The executor had already had the whole change reviewed against the rules. Two
independent reviewers together read all of it again here against every rule that applies and found nothing to fix.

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
