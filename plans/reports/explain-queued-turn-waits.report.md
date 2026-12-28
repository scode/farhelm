### What this was about

After Stop, a message could stay marked “queued” without saying what it was waiting for. If you pressed Escape to take a
message back, you couldn't tell whether the request was still pending.

### Things you should know

The message now says when it’s waiting for the turn to end. Reconnecting restores the explanation from the current queue
and turn. It doesn't assume Stop succeeded or restart the old Stop timer.

Codex can accept a message during a turn. If a new viewer can't tell which turn a message was meant for, Farhelm
explains when next-turn messages go through. The host's queue listing omits that choice.

After a second, a pending take-back shows progress beside the message. The queue count can drop before the agent accepts
it. Progress stays visible through that gap. Only a confirmed return puts the message back in the editor. Reconnecting
doesn't retry the request.

### Open questions and possible follow-ups

The session and Antigravity guides still say that clearing the conversation discards queued messages. The existing
product rule says it leaves those messages alone. This predates the change and belongs in the docs refresh because code
plans leave those pages alone.

### PRs

- [#7078](https://github.com/scode/farhelm/pull/7078/changes) Explain queued messages and show pending take-backs.

### Checks run, reused and skipped

The desktop tests covered Stop, reconnect, questions, delivery races, staggered take-backs, closure, accessibility and
voice recordings at minimum pane width. All selected tests passed on each revision.

- `23def67e` ran 1,169 tests (`3596893a-4249-4eb9-8ad4-364a5080affb`).
- `100931c2` ran 1,173 (`8feab783-b7dc-4df5-a01b-859c9435dee0`).
- `69fc7790` ran 1,174 (`08b65b4a-0798-4cf2-90d5-7c8c9a91fee9`).
- `8e8549a6` ran 1,174 (`8a529745-9c47-4ff4-865c-081650ca9ac0`).

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Direct agent queue, stopping and view' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'
```

I reused the last run for unchanged behavior. After adding an explicit maximum text size check, I reran that test at
`5a0264d4` (`1f33ef3c-8ec6-4c4c-93f7-9036b1cc8cd8`). After the final label edit, all 28 stopping tests passed at
`2207549c` (`8d9429bc-ac89-4ce1-bcc8-d93df3f178c8`), including that layout.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Maximum text size recording and take-back layout' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/a_slow_take_back_leaves_the_turn_wait_readable$/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Take-back labels and stopping' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::tests::stopping::/)'
```

Formatting, whitespace, test delay, instruction and changelog checks passed. The spec checker reported 371 warnings and
no errors. I skipped live agent sessions and unrelated suites because only the desktop display changed. The fake host
lets the tests delay each answer independently.

### Review gate

Opus High caught waits after Stop in Antigravity, turns that lost timing information, and unknown destinations after
reconnect. I corrected all three. The spec already allowed both permission requests and forms between turns, so that
planned correction was unnecessary.

The whole-stack spec review found the gap before acceptance. Delta review caught clipped progress for a voice recording
at maximum text size. I corrected both and verified the result through delta review. The wording review suggested
“Taking it back…” so the action reads naturally on its own line. I applied that edit and verified it and the test
assertion locally.

### Landing

A queued message now says what it's waiting for, and taking one back shows that it's in progress.

This landed together with eight other plans. Three of them change the same chat: Stop while disconnected (#7080),
outdated explanations for a refused `/clear` (#7083) and Escape on a question you haven't seen (#7082). This work and
#7080 both edited the rule about stopping and queued messages (R-ATSYP), and I joined the two texts so it says both
things. Main had also gained the previous landing round's eight changes to Settings, Hosts, the Stop dialogs and the
rule documents (#7066, #7067, #7070 to #7075), a refresh of the docs site (#7050) and the changelog for v0.48.0 (text
only). None of it touches the chat. That rule and the TODO list were the only conflicts in the rebase, and the code
landed as delivered.

I made one addition in the PR. The feedback item about chats that don't respond after a stop had two parts left, and
this work fixes both. I removed the item from the review feedback queue.

Two independent reviewers covered the change in full, because of the joined rule. Both were clean. Three new reviewers
then checked the round's corrections. For this one they asked only for a stray blank line in the queue's index to go,
and it did. An independent reviewer also compared all nine plans with each other and with what main had gained, and
found no conflict in behavior.

The executor's note about the session and Antigravity guides still stands. They need a docs refresh, which code plans
leave alone.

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
