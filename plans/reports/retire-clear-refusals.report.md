# Dismiss stale explanations for a refused `/clear`

## What this was about

In a chat with a directly integrated agent, Farhelm could still tell you to answer a permission request after you
answered it. The same thing could happen when work finished or a setting changed. The explanation now disappears when
the reason changes or goes away, without waiting for you to edit the draft.

## Things you should know

If two requests are waiting, answering the first removes its explanation even though the second still blocks `/clear`.
After a reconnect, Farhelm waits for the conversation to catch up before deciding whether the reason still applies.
Dismissing the explanation leaves the draft, attachments and unrelated warnings alone. It never retries the command. The
same rules still decide when you can clear a conversation and when an agent handles its own slash command.

## Open questions and possible follow-ups

None.

## PRs

- [#7083](https://github.com/scode/farhelm/pull/7083/changes) Dismiss stale `/clear` explanations in direct chats.

## Checks run, reused and skipped

- On x86_64 Linux, `cargo test --locked -p farhelm-gui --lib --no-run` checked the initial build. The recorder ran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::) & (test(clear) | test(refusal) | test(withdrawn) | test(cut_off) | test(take_back) | test(returned))'`
  with four slots and no retries. All 139 selected tests passed at `37d6493df4ea` in
  `e5d221a7-fd81-440a-8a50-8c0d73c1f7bb`. This covered overlapping requests, reconnects, successful and refused clears,
  draft recovery, withdrawn commands and warnings. No runtime skips.
- The first 137-test run used the same filter and exposed a mistake in the Escape test. The first press closes the menu
  (`ab2e20f9-74cb-4fd9-b5d1-8022484b07be`), and the isolated retry with
  `-E 'test(=direct_agent::tests::a_clear_steps_over_a_prompt_already_asked_to_stop)'` showed the next press has to come
  after the half-second guard (`8cd4224f-8bd3-40e2-9cfe-896af990c9f8`). With the test clock advanced, the same isolated
  command passed (`49497b9a-4999-4203-979a-1e06faa69523`), then all 137 tests passed with the original filter
  (`8a08dcb0-d688-41a3-b668-38d3a8479425`).
- `rustfmt --check`, `dprint check` and `git diff --check` passed on the changed files.
  `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py` and
  `python3 releasing/check-changelog.py format` passed. `python3 -B scripts/spec-for check` reported 371 warnings and no
  errors.
- I reran
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(=direct_agent::tests::a_clear_refusal_waits_for_complete_catch_up)'`
  through the recorder at `d3a14e6f8b44` after correcting the reconnect sequence. It passed
  (`74e3bd34-808f-49cb-a8c6-8d39cabd5707`). I reran Rust formatting, whitespace, delay and spec checks and reused the
  other 138 results and remaining source checks from `37d6493df4ea` because only that test and comments changed.
- I skipped the full workspace suite because the change only affects when the editor removes a local explanation. Host
  behavior, storage and the protocol are unchanged.

## Review outcome

Opus caught the case where two requests overlap. I tied the explanation to the first request, added coverage for that
case and a successful clear, simplified the checks and updated the comments and test references. The whole-stack spec
review caught an unrealistic reconnect sequence in a test. I corrected it and the Escape comment. A fresh delta review
verified both changes at `d3a14e6f8b44`. I skipped the user-facing text review because no in-app wording changed.

### Landing

The explanation for a refused `/clear` now goes away once its reason ends or changes.

This landed together with eight other plans. Three of them change the same chat: Stop while disconnected (#7080), why a
message waits (#7078) and Escape on a question you haven't seen (#7082). This work and #7078 both changed what happens
right after you take a message back, which was the only conflict besides the TODO list. I kept both. The message is
marked as being taken back first, and then the explanation is checked. Main had also gained the previous landing round's
eight changes to Settings, Hosts, the Stop dialogs and the rule documents (#7066, #7067, #7070 to #7075) and the
changelog for v0.48.0 (text only). None of it touches the chat.

I corrected one problem in the PR. When the agent finished a turn and went straight on to the last queued message, the
"still working" explanation disappeared although the agent never stopped working. `/clear` was still refused, with
nothing to say why. My first fix only worked when the app received all the updates about the change of turn together.
Three follow-up reviewers found that they can also arrive apart. Farhelm now recognizes that the next message is on its
way and keeps the explanation until that turn ends. If the message was taken back or dropped instead, the explanation
goes at once. New tests split the updates at every point, and they failed without the fix.

One case can still lose the explanation early. Codex can start another turn on its own for a goal, and nothing announces
that beforehand. If those updates arrive apart, the explanation goes. Trying `/clear` again brings it back. I left that
because the app can't tell it from an agent that has finished.

Two independent reviewers covered the change in full. One was clean and the other found that problem. After the three
follow-up reviewers, two more found that an unrelated failed message could still hide the explanation, and I fixed that
too. One more new reviewer checked that last fix and found nothing wrong with it. An independent reviewer also compared
all nine plans with each other and with what main had gained, and found no conflict in behavior.

Apart from that Codex case, this landing adds no follow-ups about the change itself. The only other things I left are
three older style warnings, described with the checks below.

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
