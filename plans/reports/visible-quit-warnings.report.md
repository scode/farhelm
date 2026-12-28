### What this was about

Restart to update could name a chat that looked empty. A failed message could keep triggering the warning after the user
sent a newer message and the recovery notice went away. I reproduced that behavior without access to the reported chat.

### Things you should know

As requested, Quit, closing the main window, Restart to update and Replace ignore messages you can only find by pressing
Up. You can lose the last copy without a warning. With Skip session confirmations on, Replace can proceed on the first
click if no other safeguard applies.

For example, leave a draft in a chat and choose Restart to update. The dialog “Discard unfinished messages and restart?”
names that chat. Choose Cancel, open the chat and copy or finish the draft. “Discard and restart” loses the draft.

Pressing Up alone adds no warning. Editing the recalled text into a draft does. A draft still counts while you browse
history. Whitespace alone doesn't. A queued message counts until the host saves it. If the agent then refuses it, the
message comes back and counts again. Exit also protects files, recordings and partial answers in minimized forms. Files
alone still don't force a Replace prompt.

### Open questions and possible follow-ups

I recommend stopping here. The checks found a draft, a partial answer, a pending send or a recovery offer behind each
warning, even away from the session. Filtering a session out keeps its last known offer to copy interrupted messages. If
the host recovers with those same messages, the warning can persist until the session list catches up. A delayed replay
can predate the interruption, so clearing the warning on replay could lose the only copy.

After creating an environment, Farhelm asks the new host's session list which session got your first message and whether
it started. If the main list never showed the session, a failed start reported by that lookup still counts. If the main
list updates during the lookup, Farhelm uses that update. The two answers have no shared timestamp for the status. While
a filter hides the session, conflicting answers can therefore cause an extra warning or let you lose the first message
without one. Clear the filter, open the session and check for Copy first message before quitting. Establishing the exact
order would require a protocol change outside this desktop fix.

### PRs

- [#7151](https://github.com/scode/farhelm/pull/7151/changes) Warn about unfinished messages users can find.

### Checks run, reused and skipped

The recorder refused the first command before starting tests. With the unsupported option removed, 15 of 16 regressions
failed as expected against the original behavior at `0387ec89` (`4ec9228a-f649-4b26-8e6e-8451659ee1a9`). The steering
case already passed.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(pending_queue_and_echo|saved_list_needs_text|unfinished_input_guards|restart_rechecks_sessions|filtering_preserves_the_last_queue|a_live_list_uses|a_return_in_history|a_steer_stops|only_unsaved_queue|whitespace_and_unedited|a_displaced_file|sending_a_recalled_prompt|a_late_file_only|skipped_replace_ignores|only_the_marked_replacement|replace_with_keeps_only)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Unfinished messages, exit, restart, replacement and recall' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(desktop|direct_agent|drafts|launcher::replace_with_tests|session_list::(bulk_start_tests|lifecycle_tests)|settings::transfer_tests|session|update_readout)::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(hidden_recovery_expires|recovery_protects_messages|a_filtered_launch_failure)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(a_hidden_ordinary_row_supersedes|a_failed_launch_can_be_known)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(filtering_an_older_row|a_hidden_ordinary_row_supersedes|a_failed_launch_can_be_known)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(filtering_an_older_row|a_hidden_ordinary_row_supersedes|a_failed_launch_can_be_known)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Reproduce visible unfinished input loss checks' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/(a_complete_list_settles|filtering_an_older_row|a_hidden_ordinary_row_supersedes|a_failed_launch_can_be_known)/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Unfinished messages, exit, restart, replacement and recall' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(desktop|direct_agent|drafts|launcher|session_pane|session_list::(bulk_start_tests|lifecycle_tests)|settings::transfer_tests|session|update_readout)::/)'
```

The broader selection passed all 1,635 tests at `0f5d91cb` (`bd300f89-a57e-4962-ba4f-5a25c5cbb513`) and all 1,636 at
`a2aa1f75` (`ac1de650-d129-46e0-9384-54c4c5355ef2`).

I reproduced the review findings before each repair. All three new cases failed at `e46a369b`
(`ece0e094-27c2-4c68-a425-6d91e3c99557`). The environment lookup missed a failure at `07d98dbc`
(`9811d7c1-34bd-430c-bc4b-9a53ccbc6d6e`, one of two failed). Filtering an older row during lookup still missed it at
`ba0a0900` (`916bceb9-3d46-4eea-a6fa-0c90d55dc360`, one of three failed).

After widening to the launcher and session pane, 3,078 tests passed at `fb869012`
(`7d99a9eb-90fb-4c59-86fe-63a08a058748`) and 3,081 at `006027e0` (`775ac99f-2b78-47a7-a1fb-9f51bd43aaa7`). All 3,082
passed at `67e19057` (`020d9879-9b86-41fa-b758-818d1aee4b32`). Two of five checks at `1291d06c`
(`9b0ce6e4-347b-40b9-ba25-6cebf54d4618`) flagged warnings after a full list update. I fixed the case where a previously
listed session was gone and corrected the other test to allow for a new host whose first refresh hasn't reached the
list. The corrected selection passed all 3,084 tests at `16902d1a` (`1eeea8d9-6b87-4518-bbcf-71091e1d60ea`). All 3,084
passed again on the final revision `3ec2f61f` (`92b4a546-452f-460d-a0fa-7f25b1973309`). The retained failure summary
covered all five regression runs. The successful runs are reported from their individual results.

Rust and Markdown formatting, test delays, changelog format and instruction checks passed. The spec checker reported 369
warnings and no errors. I reran the checks on the final revision. I skipped the full workspace and live agents because
the change is confined to desktop decisions and the GUI tests control the order of host replies.

### Review gate

Opus High found that a saved queue could still cause a warning on agents that support steering. I corrected that and
added checks for a later refusal and for exiting before the editor can show a returned message.

The spec review found that filtering could revive a deleted session's warning or hide a failed launch. It also caught a
warning for a saved queue when the session offered no way to copy it. I tied that warning to the interruption card and
kept the first-message check separate. Follow-up reviews caught two more launch reply orderings and an unnecessary
dependency. I fixed those as well. The last independent review verified the corrections. Gemini recommended explaining
what counts in Settings and replacing the bare key name with “prompt history”. I applied both edits and checked the
wording and its test locally against the reviewed behavior.

### Landing

Farhelm now warns about unfinished messages only when the session gives you a way to find them. A message you could
reach only by pressing Up no longer counts.

This landed together with the plan for using the session list from the keyboard (#7160). Since this work was built, main
had gained the ten plans of the previous round (#7146 to #7150 and #7152 to #7159), the five plans before those (#7122,
#7125, #7128, #7129, #7130 and #7131) and planning text. An independent reviewer compared both plans with each other and
with all of that.

The change that matters here is #7157. It warns about first messages you haven't sent from the launcher, using the same
question and the same product rule. Both warnings now work side by side. The launcher counts its own messages, and this
plan decides which messages in existing sessions count. I combined the two approved texts of the rule and kept both
plans' obligations. The other conflicts were in the TODO list, where I removed only this plan's entry, and in the
decision history and one file of launcher tests, where I kept both sides.

I made four small fixes and changed no code:

- Four reference screenshots of Settings were out of date. This plan rewrote the help under Skip session confirmations,
  and #7146 had since changed the layout of that page. I looked at the new pictures. Only that text and the space it
  takes have changed.
- The installation guide still described the old warning. It now says that Farhelm doesn't ask about messages you can
  reach only with Up, and it mentions first messages in the launcher.
- An internal rule says the desktop app keeps no private copies of what the helm sends. This plan has to remember
  whether a hidden session last offered a message to copy, so I added that exception to the rule.
- The rule about these warnings and the rule about private copies now list more of the plan's tests.

The executor had already had the whole change reviewed against the rules. Three independent reviewers together read all
of it again here, because I had changed a rule about losing input. They found only the missing exception. The reviewer
who compared the plans found the screenshots and the guide. Four fresh reviewers then checked my fixes over three
rounds. They corrected my wording of the exception twice, and the last one found nothing to fix.

The executor described two gaps that remain, both only while a filter hides the session. If a host recovers with the
same interrupted messages, the warning can stay until the session list catches up. The executor left that because
clearing it sooner could lose the only copy. And after you create an environment, Farhelm looks up which session got
your first message. If that answer conflicts with the session list, you can get an extra warning, or lose the first
message without one. Fixing that needs a protocol change, which is outside this plan. Neither has a TODO entry. The
executor recommends stopping this effort here.

The website doesn't say yet that messages you can reach only with Up no longer count. The pages on Settings and on
Replace still use the broader wording. I left that for the next docs refresh, because code plans don't edit those pages.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface, the terminal grid, the helm, the
supervisor, the protocol and the command line program with both plans in place. All 14,155 that ran passed
(`11faa427-9d6b-4ae9-97f4-d9b6ef2d1c96`). It skipped 34 tests that are marked to be run separately, mostly benchmarks
and helpers that other tests start.

After that I made the fixes in both PRs. They changed code only in the desktop interface. Its tests and the terminal
grid tests then ran again on the worker with the final code, and all 7,544 passed
(`f824e0eb-c95b-4dc3-a80c-faaa4b7fa41f`).

While I worked on the fixes to #7160, I ran the 1,868 tests for the session list, session panes, sidebar, main view and
menu actions three times on an x86-64 Linux machine, and all passed (`ed4c4b1e-06c7-4e1c-b349-53aed1721a57`,
`3d35631a-335f-487e-8519-3686d50e36d6` and `982ba955-7c44-4b80-ae9f-c26f1056e8c4`). I also took out four parts of those
fixes in turn, and a test failed each time (`2851acd4-77ca-4a95-8830-9ae3b786cd32`). The remaining part, for the header
of a narrow Mac window, has no test.

The command line and end-to-end tests that I selected passed (`3631e4c6-9ff0-4004-90de-ca879dc5b996`). They ran with my
first fixes in place. The later ones changed only the desktop interface, which these tests don't use, and rule text.

The first comparison of the reference screenshots failed on the four outdated Settings pictures (#7151), which I then
replaced. All 828 match on the final code (`383c652c-3e92-4f4a-aefd-b920197f5033`).

The Rust linter passed for the whole project on the final code. I allowed three style warnings that were already on
main: a type with one much larger case (`large_enum_variant`), a roundabout error check in a test (`err_expect`) and a
needless copy in tests (`cloned_ref_to_slice_refs`). I left them because they are unrelated to this work. They have no
TODO entry, so they need one if you want them fixed. The linter also printed a few older warnings about unused
dependencies and package details, which don't make it fail.

I skipped the remaining end-to-end tests and the installer tests because neither plan touches what they cover. I used no
live hosts and ran nothing on a Mac because this round's test machines run Linux.

The spec check reported no errors and 369 warnings, all older. The formatting, whitespace, changelog, TODO, instruction
and test delay checks passed. While I was testing, main gained only planning text and #7151, which is part of this
round.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model -p farhelm-helm \
  -p farhelm-supervisor -p farhelm-proto -p farhelm --lib --bins
cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib
cargo nextest run --locked -p farhelm-gui --lib -E 'test(session_pane::) | test(session_list::) |
  test(sidebar::) | test(desktop::) | test(main_view) | test(focus) | test(actions::)'
cargo nextest run --locked -p farhelm --bins --test spawn_cli --test e2e \
  -E 'not binary(e2e) | test(direct_agents::) | test(host_creates::) | test(host_tabs::)'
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
