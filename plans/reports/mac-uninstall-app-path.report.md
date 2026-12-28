# Point to the selected Mac app during uninstall

## What this was about

Suppose you moved Farhelm out of Applications and ran `farhelm uninstall` from that copy. If the volume holding
Applications didn't support file locking, uninstall stopped without removing anything, but told you to delete the copy
in Applications. That could be a different installation.

As requested, the message now names the folder it couldn't lock and gives the selected app's path in the deletion step.
Removal is still manual.

## Things you should know

The path comes from the uninstall preview. The lock failed before Farhelm could check the app again, so the message
can't track a later move. The guide now says to note that path before rebooting.

Farhelm's background service can keep running after you quit the app. The message still says to quit Farhelm and
everything started from it, reboot with “Reopen windows when logging back in” off, and leave Farhelm closed until
removal is finished. Remove the Terminal command only if it belongs to this installation. Keep other links and wrappers.
If another installer holds the lock, uninstall still tells you to retry.

## Open questions and possible follow-ups

None.

## PRs

- [#7150](https://github.com/scode/farhelm/pull/7150/changes) Name the selected Mac app in manual removal advice.

## Checks run, reused and skipped

- The recorder ran `cargo nextest run --locked -p farhelm --bin farhelm -E 'test(uninstall::)'` on x86_64 Linux with
  four slots and no retries. All 62 selected tests passed with no runtime skips
  (`bb93657a-7c8a-41c8-b8a5-97de5f113910`). They check the exact refusal with a newline in the moved path, lock
  contention in Applications and the separate version refusal.
- I reused that run and passing `rustfmt --check`, `python -B scripts/check-test-sleeps.py`,
  `python3 scripts/check-agents-md.py` and `python3 releasing/check-changelog.py format` from `406cade93cd8`. Only guide
  wording changed. `dprint check` passed, including a rerun on the guide. `git diff --check` passed.
  `python3 -B scripts/spec-for check` found no errors. The only warning in the changed files concerns an unrelated TODO.
- I skipped the full workspace suite and native Mac installation tests because only the diagnostic changed. The test
  exercises the message directly. Review traced the two paths to it without a volume that lacks locks.

## Review outcome

Opus found that readers could confuse the updated guide with the separate fallback for releases without uninstall. The
guide now refers to the corrected command's message. It leaves that fallback unchanged. With an older uninstaller, check
the app path in the preview before rebooting. If the refusal gives a different path, don't delete the copy it names. The
whole-stack spec review and Neon wording review were clean at `6f4ea68e5737`.

### Landing

When uninstall on a Mac can't lock the Applications folder, its advice now names the copy of Farhelm you ran it from,
not whatever is in Applications.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. None of it changes uninstall. An independent
reviewer compared the ten plans with each other and with what main had when this round started. Its one finding was that
the warning about unfinished messages could disappear (fixed in #7147). I checked my own later fixes against the other
plans myself. The only conflict was in the TODO list, where I removed only this plan's entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One independent
reviewer read all of it again here against every rule that applies and found nothing to fix.

The reviewer noticed that two older code comments say uninstall never waits for a lock, although it waits a few seconds
for one of them, as its rule says. I left them because this plan doesn't touch that code and nothing you see is wrong.
They have no TODO entry.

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
