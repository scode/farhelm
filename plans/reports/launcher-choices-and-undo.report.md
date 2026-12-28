### What this was about

A template could leave keyboard focus on the tab it hid. Pressing Enter could then start an unseen agent in YOLO mode.
As requested, Enter on the inactive Agent or Command tab now shows that tab first. Launch needs a fresh press after it
appears, even for a safe command. An already selected tab and the agent buttons keep their usual behavior.

### Things you should know

- Typing `farhelm` could select yesterday’s unrelated project solely because its agent name ended in “(Farhelm)”. In
  that contest, recent setups now outrank agents only when a usable setup matches elsewhere too. History stays in order
  and the first such setup is highlighted. A real folder match can still change the destination. Explicit searches such
  as `recent:` still work as before. Replace with… still holds the destination and refuses recent setups.
- The warning below the buttons in Replace with… now says it deletes this session and takes away its Restart action.
  Launch confirms deletion as part of replacing the session. The warning adds no separate confirmation. It no longer
  implies the conversation itself is lost. The warning stays even if you supply a conversation ID. As agreed, it appears
  only when nothing is running and ordinary Restart is available. If only Restart with… could reopen the chat, there’s
  no warning and you may need to find the ID yourself.
- When an agent change raises permissions, the warning offers Undo. It used to restore Grok or Antigravity (TUI) without
  an unanswered Restart setup question. The launcher now checks the setting again when that choice is visible, including
  when the old check was still pending. The check can take a moment. It restores neither an earlier launch press nor a
  settings write.
- Set up and launch enables automatic Restart setup for that agent on all hosts. Farhelm installs hooks where you start
  the agent so it can learn which conversation to reopen. Launch without skips setup this time. If Farhelm never learns
  the conversation ID, you may have to find it yourself. Don’t ask again hides the offer and hint until you turn them
  back on in Settings.
- Review found that you can change the Command agent again while Undo is available. Undo still restores the whole
  earlier form, including discarding later edits, but respects a later answer or cancellation. A template or recent
  setup can also bring a hidden choice back. Enter on a matching recent setup then waits for the check before launching.

### Open questions and possible follow-ups

One pre-existing issue merits a separate fix. If you switch agents while Restart setup is saving, the question
disappears. You can then dismiss the launcher or use Undo before the save finishes, and a failure may go unseen. This
plan preserves the existing save behavior because it covers unanswered questions. A follow-up should keep the result
visible until the save finishes.

No decision needed for this plan. The maintainer chose to keep the existing keyboard behavior for unavailable results,
so you may still need an arrow key to skip one.

### PRs

- [#7153](https://github.com/scode/farhelm/pull/7153/changes) Clarify what replacing a session deletes.
- [#7154](https://github.com/scode/farhelm/pull/7154/changes) Prefer genuine launcher matches.
- [#7155](https://github.com/scode/farhelm/pull/7155/changes) Require another press after Enter changes tabs.
- [#7156](https://github.com/scode/farhelm/pull/7156/changes) Recheck unanswered setup questions after Undo.

### Checks run, reused and skipped

- On Linux x86-64, the recorded `cargo nextest run --locked -p farhelm-gui --lib` selection for the launcher, tab strip
  and session-list replacement passed all 1,085 tests with four slots and no retries (run
  `2d26b12f-9910-4070-8532-b2b0df695226`). Two earlier test fixtures missed a scrolled control and answered requests out
  of order. The scrolling case failed in `8bf88bff-ac15-48af-b0c4-4a127eb97dfa` and passed in
  `79d67f8f-d5a4-4c3a-8d00-d07153b4515b`. The reply order case failed in `8c1e03e7-766c-4c49-a572-6d150c1c84ed` and
  passed in `7f7a6745-c841-4ec4-b9f5-b821be727b7f`. Both passed again in the combined run.
- The launcher sees the offer to resume but cannot see the original conversation ID. The test uses a stand-in ID and
  verifies both the warning and the ID sent with the replacement.
- Checked the diff, Rust and Markdown formatting, changelog fragments, spec structure and test delays. No spec errors,
  369 warnings. No earlier test pass substituted for the final run. Skipped broader platform and installer tests because
  the changes are confined to the launcher. No screenshot fixture covers the changed sentence.

### Review gate

Independent Opus High review covered each PR. The fixes above include the later Command edits, checks for hidden choices
and coverage for a delayed template preserving keyboard focus. The full spec review led to a narrower test of Undo after
a save and corrected dependency records for recent setups. Independent follow-up review verified both corrections. The
user-facing text review found no wording issues.

### Landing

In the launcher, Enter no longer starts an agent you can't see, project searches prefer real matches, and Undo brings
back a setup question you hadn't answered.

This landed together with nine other plans. Since this work was built, main had gained the five plans of the previous
round (#7122, #7125, #7128, #7129, #7130 and #7131) and planning text. None of it changes the launcher. An independent
reviewer compared the ten plans with each other and with what main had when this round started. Its one finding was that
the warning about unfinished messages could disappear (fixed in #7147). I checked my own later fixes against the other
plans myself. The only conflict was in the product's decision history, where other plans had added entries at the same
place. I kept both sides.

#7157 also changes the launcher. It counts first messages you haven't sent, and the changes here don't affect that
count.

I changed nothing in the PRs. The executor had already had the whole change reviewed against the rules. Two independent
reviewers together read all of it again here against every rule that applies and found nothing to fix.

One follow-up remains, which the executor found. If you switch agents while the choice about Restart setup is being
saved, a failure can go unseen. The executor left it because it was there before and this plan covers only unanswered
questions. It has no TODO entry, so it needs one if you want it fixed.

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
