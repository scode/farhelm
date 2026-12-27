### What this was about

A reconnect could erase the only indication that Farhelm had refused a chat action. Someone pressing Escape to take back
a queued message might not know whether the agent already had it. In both chats and terminals, Reconnect now still
looked available during an attempt. Separately, another failed Restart could hide warnings from an earlier attempt to
reopen an Antigravity (Farhelm) conversation.

### Things you should know

Farhelm checks the refreshed chat before showing a note outside the conversation. It reports whether a message is still
queued or already went to the agent. It keeps refusals and flags stops, model or effort changes and `/clear` that may
have been lost. It never retries them. As agreed, switching chats alone doesn't trigger a note. A note survives
switching until the user acts or the session settles the issue. Asking for Restart here clears it. If the run changes
elsewhere, the warning that the agent already got a message stays.

A setting can still take effect when the turn ends. The note appears in the meantime. A newer pending change can make a
stop look unresolved even when its target has gone away. Both are reasons to check before trying again.

Reconnect now dims after a quarter second to avoid flashing on quick attempts. It keeps keyboard focus and becomes
available as soon as the retry wait starts. The 60-second wait is unchanged.

Warnings now appear once below the Restart divider until the conversation opens successfully. The tests also reproduced
a missing warning about waiting messages after repeated failures, including when a replacement process became
unreachable. Up can recall those messages while the same supervisor is running. Recovery from a lost host covers
prompts, without restoring that host's transcript or reload warnings.

### Open questions and possible follow-ups

The existing session guide says `/clear` immediately discards waiting messages. They can still be waiting when clearing
fails. Correct that in the next website docs pass. Product code plans leave those pages to that separate review.

### PRs

- [#6958](https://github.com/scode/farhelm/pull/6958/changes) keeps warnings and waiting messages through failed
  Restarts.
- [#6959](https://github.com/scode/farhelm/pull/6959/changes) shows when Reconnect now is busy.
- [#6960](https://github.com/scode/farhelm/pull/6960/changes) reports interrupted chat actions.

### Checks run, reused and skipped

- On Linux x86-64,
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::) | test(direct_agent::outbox::) | test(reconnect_now) | test(reconnect_card) | test(a_host_that_answers_again_reattaches_the_open_terminal_at_once) | test(returning_to_a_parked_session_reconnects_it_at_once)'`
  passed 939 tests at `bc430599` (run `472cc59b-a994-4177-8a03-4e1aa90eaaad`). This covers reconnect timing and focus,
  interrupted actions and layout at maximum text size.
- Reused
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(direct_agent::runtime::tests::) | test(service::core::tests::direct_agents::)'`
  on Linux x86-64 at `e678b1b8` (run `ab2e5c35-4bbc-4ea5-af70-cecadab26f7a`, 351 passed). This includes the reproduced
  losses. Later changes left the tested supervisor behavior and shared message tracking unchanged.
- `cargo fmt -p farhelm-gui -- --check`, `dprint check`, the instruction, changelog and test sleep checks, and
  `scripts/spec-for check` passed for the changes. The spec check reported 382 existing warnings. Skipped the full suite
  and live agents because the focused tests exercise the failures with controlled process and connection states.

### Review gate

Each PR passed its independent Opus review after corrections. The reviews led to fixes including recovery of unsaved
waiting messages and handling ambiguous refusals. The whole-stack spec review and two follow-up reviews checked the
corrections, including Ctrl+C followed by taking back a queued message while an older turn was still running. I added
the final missing test references locally and verified the review scope stayed the same. The final wording review led to
three edits to shorten refusals and remove repeated message labels. The GUI run above covers those edits.

### Landing

Main had gained recovery of waiting messages and drafts for ended sessions. I kept the waiting messages separate from
the new action warnings so a reconnect can settle either without losing the other. The shell tab plan in this round also
touches the terminal view. Its shortcut safeguard leaves Reconnect now alone.

The independent cross-plan review and full three-part review of the rebased chat changes led to further checks of model
changes. I fixed cases where an unrelated effort change could hide a lost model change, or changing back before the
first reply could look successful just because the old model was still on screen. A follow-up review caught replies
arriving out of order. An older request can become visible again when a newer one finishes. It no longer counts as
evidence that the host got the new command.

During a turn, an earlier effort change can disappear from view until the turn ends. Seeing it again no longer hides the
warning about a lost model change. If you switch back to the original model while the first change might still take
effect, a second reconnect checks that choice too.

A supervisor can show a pending setting and restart before saving it. After reconnecting to an idle agent, the app now
accepts that same request number for a new change. This keeps a pending change from showing a false warning.

The independent reviewers checked the landing fixes in follow-up reviews of the changed code and tests.

The Linux arm64 test worker ran these selections through `python3 scripts/record-test-run.py --runner nextest` with four
slots. No runtime skips.

`cargo nextest run --locked -p farhelm-gui -p farhelm-supervisor -p farhelm-proto --lib -E 'test(direct_agent) | test(reconnect) | test(tab) | test(terminal::set) | test(settings::) | test(hosts::) | test(host_terminals)'`

Passed 3,697 tests on the combined tree at `01546692` (run `b89c5c3b-7e3a-4f87-8a65-3f16a13eb1cf`). Reused for the
unchanged behavior. Later fixes got focused runs.

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close_still_counts) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 29 tests at `c49d4054` (run `41438810-774c-4679-a47d-44b17317d6ca`) before the out-of-order reply fix.

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close) | test(a_close_refused) | test(a_refused_close_still_counts) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 37 tests at `28261b30` (run `3210605a-4aa4-4ba3-a000-e4243b42d8cb`).

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(a_refusal_names_the_tab) | test(a_refused_close) | test(a_close_refused) | test(when_another_tab) | test(closing_tabs_in_a_row) | test(a_recently_refused) | test(skip_confirmations_help)'`

Passed 42 tests at `1c749bdb` (run `4cf838c4-6ddb-4002-a1c8-1ae32644bbfe`).

`cargo nextest run --locked -p farhelm-gui --lib -E 'test(action_notes::) | test(terminal::set::) | test(operations::)'`

Passed 285 tests at `0a7c5b2f` (run `d050c47c-a6b3-4d59-80ac-5ca7b86828d0`), including request number reuse after
recovery and clearing recent tab closes on reset.

On Linux x86-64, `python3 scripts/check-gui-goldens.py --jobs 16 --update` passed on the same initial tree (run
`0e89d511-8d62-45c6-8f1b-c077922bd370`). I inspected and published 12 chat question images with the revised spacing and
four Settings images with the combined help. Later fixes leave those scenes unchanged.

Both rebased stacks passed `python3 -B scripts/spec-for check` with 385 warnings for chat and 384 for the combined
stack. These include references to rules outside the citing module. The reviews checked the affected rules and found no
missing implementation responsibility to add. Rust formatting, `git diff --check`, instruction, TODO, test delay and
changelog checks passed. `dprint check` passed on changed Markdown. Its full run flagged six unchanged files in the Mac
test instructions and triage archive. I left them alone because they are outside these plans. Skipped manual CI, the
full workspace and native Mac tests because the focused Linux runs cover the interactions and platform key bindings did
not change.
