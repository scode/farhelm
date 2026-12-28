## What this was about

In the desktop chat editor, if the connection dropped mid-turn, pressing Escape or Ctrl+C to stop it could leave the
user wondering whether the agent had stopped.

## Things you should know

Farhelm now says which key failed to stop the agent and why. It sends nothing and never tries again on reconnect. If you
pressed Stop before the connection dropped, you may also see a separate note that the earlier stop may not have gone
through. Both can be true. The new warning stays through a quick reconnect so you can read it. Editing the draft,
sending a message or stopping the agent clears it.

The warning depends on what was on screen. Escape still puts a form away or asks for a waiting message back first.
Ctrl+C still copies selected text or clears a draft first. A pending approval can cover a permission question without
preventing you from stopping a running turn.

## Open questions and possible follow-ups

No decision needed. The separate plan `explain-queued-turn-waits` covers why a message waits after Stop and how to tell
that a take-back is in progress. I left those parts of the feedback open because this change covers only a failed stop
while disconnected.

## PRs

- [#7080](https://github.com/scode/farhelm/pull/7080/changes) explains when a disconnected session could not send Stop.

## Checks

I ran the direct-agent GUI tests to cover the real keyboard paths, reconnects and warning display.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Direct chat controls' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`

- `76d66be2-83c2-4378-8fc1-0ff2eff8b772` passed all 1,167 selected tests at `5d7b05a3`.
- `ee32ebae-4422-4038-afd0-4baa5f3fdbf2` passed 1,169 of 1,170 at `48f50a5f`. A new test expected an approval card to
  block a turn stop and lacked the approvals collection. I separated inactive and hidden chats from the approval test
  and checked both a turn and a permission question.
- `28b38ab6-72c3-4774-bab5-6f2b7bdfb343` passed all 1,173 at `cc02a594`, including a redraw replaced before
  presentation. I reused that result for unaffected tests after the wording change.

I ran the focused regression cases after correcting the approval test and again after changing the warning text.

`python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Offline stop regressions' --concurrency '4 slots, no retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^direct_agent::tests::action_notes::offline_stop_/)'`

All seven passed at `7e94588e` in `39fe019d-21e6-4161-be8e-586a8b58b84c`. All eight passed at `3c6d4c45` in
`6fb7c943-ce69-40bc-941e-8191668b7ed3`.

Only a line wrap in the test changed after that run, so its result still applies.

`cargo fmt --all -- --check`, `dprint check` on the configured Markdown files, `git diff --check`,
`scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, `scripts/todo-picker.py check`,
`releasing/check-changelog.py format` and `scripts/spec-for check` passed. Spec warnings concerned existing rules. I
skipped wider suites because only the desktop editor changed. The tests checked rendered text and its screen reader
announcement.

## Review gate

Opus caught missed warnings after a previous take-back and when automatic retries end. I corrected those cases.
Independent spec review and two rounds of review of the fixes verified the approval and presentation behavior. The last
review was clean. I applied both wording suggestions to use “session” and verified the copy changes locally.

### Landing

Farhelm now tells you when Escape or Ctrl+C couldn't stop the agent because the session was disconnected.

This landed together with eight other plans. Three of them change the same chat: why a message waits (#7078), outdated
explanations for a refused `/clear` (#7083) and Escape on a question you haven't seen (#7082). Each keeps its own
message or check. Main had also gained the previous landing round's eight changes to Settings, Hosts, the Stop dialogs
and the rule documents (#7066, #7067, #7070 to #7075), a refresh of the docs site (#7050), the container note and
permission help changes in the session launcher (#7064, #7068) and the changelog for v0.48.0 (text only). None of it
touches the chat. Only the TODO list conflicted in the rebase.

I corrected one problem in the PR. The new message went by what the chat last showed while connected. If you had
switched to another session, the agent could start or finish a turn before the connection dropped. Back in the chat,
Escape could then say nothing about a running turn, or say it didn't stop an agent that was idle. The same could happen
behind the card for an unavailable host. Farhelm now goes by the work the chat holds when the connection drops. So where
the report says the warning depends on what was on screen, that no longer covers a chat that was out of view. A new test
covers both cases. It failed without the correction and passes with it. I added a sentence to the rule (R-DBDAA) and
updated a comment that left out the new message.

I then corrected a second case in the same code. Escape can also give up on a setting change or `/clear` that the agent
is slow to answer. If one was left waiting while you were in another session, Escape said nothing about it after the
connection dropped. Farhelm now counts the time the chat was out of view. A second new test failed without this and
passes with it.

One independent reviewer checked this plan and found that problem. It relied on the executor's full review for rules
this change doesn't affect. Three new reviewers then checked the correction and found the setting change case. Two more
checked that second correction and found nothing wrong with it. An independent reviewer also compared all nine plans
with each other and with what main had gained, and found no conflict in behavior.

The report says two parts of the feedback item stay open. The plan about waiting messages landed in this same round and
covers both, so the item is gone from the queue.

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
