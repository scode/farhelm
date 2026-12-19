## What this was about

Taking back a queued prompt sends nothing to the agent. If the supervisor loses its connection to the agent’s host, the
host’s last saved checkpoint decides which prompts are still waiting. Two removals can have the same output position, so
the test checks what happens when the host has saved just one of them.

## Things you should know

With two prompts waiting behind a permission question, the user takes back the newer prompt first. Once the host saves
that removal, the viewer sees only the older prompt waiting. If the connection drops before the host saves the second
removal, that older prompt is still queued on reconnect. Farhelm warns once that it may still be sent and tells the user
to check the queue. With both removals saved, the viewer sees both updates in order and reconnects to an empty queue
without that warning.

The desktop waits for the first update before requesting the second removal. The test also gives the supervisor both
requests before the host accepts the first checkpoint. In that order the viewer still sees both prompts until the second
checkpoint is accepted. Reconnecting after just the first still restores only the older prompt.

The test rebuilds from saved bytes and uses what the supervisor still remembers to detect the unsaved removal. It
doesn’t simulate a supervisor process restart, which loses that evidence. No shipped behavior changed.

## Open questions and possible follow-ups

These cases distinguish a saved removal from one that can roll back, even when an older acknowledgement arrives late.
I’d keep the explicit cases. The next useful test would disconnect during a conversation clear when the agent may
already have received it, then check which conversation comes back and what the user is told before trying again.

## PRs

- [#5741](https://github.com/scode/farhelm/pull/5741/changes) checks both disconnect points in both orders.

## Checks run, reused and skipped

Linux, pinned nextest through the recorder, four slots, no retries. All runs used
`cargo nextest run -p farhelm-supervisor --lib -E '<selection>'`.

- The two existing single-removal cases passed on the original code at 79c12e69 (c1984cd0-96b2-482e-bdaf-7477036fecb8).
- All 249 tests matching `test(/^direct_agent::/)` passed at 0417fc66 (3012a886-a68d-4bed-b55e-43a14cddf7d9), including
  asynchronous recovery and the three checkpoint compatibility tests. I reused that coverage for unchanged tests.
- After separating the two cases and checking the unsaved state explicitly, both new tests passed at 94f54314
  (259466a5-1e4b-4120-a72b-9d9760808851). Supervisor all-target Clippy with warnings denied and the test delay check
  passed there too. Only comments changed afterwards.
- Supervisor formatting, dprint, the TODO assignment check, whitespace and spec structure checks passed on the final
  revision. The spec checker reported unrelated warnings. I skipped the wider workspace and desktop suites because only
  synchronous supervisor tests and the TODO entry changed.

The baseline filter was
`test(a_retraction_reaches_viewers_once_a_checkpoint_holds_it) | test(a_replacement_warns_about_an_unsaved_retraction)`.
The final filter was
`test(two_retractions_survive_only_as_far_as_the_accepted_checkpoint) | test(a_late_checkpoint_acknowledgement_cannot_publish_a_second_retraction)`.
Static checks used `cargo fmt -p farhelm-supervisor -- --check`,
`cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`, `python -B scripts/check-test-sleeps.py`,
`dprint check TODO.md`, `python3 -B scripts/todo-picker.py check`, `git diff --check HEAD^ HEAD` and
`python3 -B scripts/spec-for check`.

## Review gate

Opus 5.5 at high effort found no correctness problems. I split the cases for clearer failures and added direct checks of
what’s still unsaved. The whole PR was reviewed against the specs, then I corrected a comment locally and verified the
change. I skipped the wording review because no in-app text changed.

### Landing

#### What else landed

Two other plans were in the same round. hidden-clear-history (#5742) landed just before this one: it stops the desktop's
prompt editor from forgetting that the user picked the agent's `/clear` when browsing prompt history closes a menu that
was hidden because the pane was too small. restart-helper-checks (#5743) was stacked after this one, to land right after
it: it adds supervisor tests for a replacement that starts late after a failed Restart. hidden-clear-history changes
only the desktop and no message it sends the supervisor (it only stops one mistaken new-conversation request), and
restart-helper-checks adds tests in other supervisor files, so the landing's cross-plan review found no interaction.
Apart from hidden-clear-history, main had gained only queue bookkeeping since this plan's base. The only rebase conflict
was in TODO.md, where each plan removed its own entry; all removals were kept.

#### The landing's spec review

It ran (it may be skipped only for a lone plan whose rebase changed nothing) and was clean. The plan adds tests only and
changes no rule. The reviewer checked that what the tests pin down is what the specs already promise: a removal reaches
the viewer only once the host has saved it, nothing is published while a later removal is still unsaved, taking a prompt
back sends the agent nothing, and a reconnect that finds a removal unsaved warns once and tells the user to check the
queue. It suggested, as optional, listing the two new tests among those that enforce those rules; that needs no
follow-up unless you want it.

#### Fixes the landing made

None.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, on the round's three plans (hidden-clear-history, two-prompt-retractions and restart-helper-checks),
each rebased onto the latest main and stacked in that order. Each plan lands from its place in that stack, and after
each merge so far the landing confirmed that main matches the tested tree up to that plan, apart from queue bookkeeping:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 scripts/check-agents-md.py` (one unrelated warning about an old citation in the triage archive) and
  `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a rationale).
- On the test worker (arm64 Linux): `cargo clippy -p farhelm-gui -p farhelm-supervisor --all-targets -- -D warnings`,
  clean. Then, through the recorder, `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`
  (0ddeb358-c797-4e73-bc44-244f27ce1d23, 472 passed), the desktop's tests for the prompt editor of directly integrated
  agents, and
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(checks_again_after_the_starter_ends) | test(failed_restart) | test(failed_relaunch) | test(failed_replacement) | test(pending_restart_cleanup) | test(host_restart::)'`
  (25ba9db0-df69-4465-9b19-94d55b6fd929, 270 passed), the supervisor's tests for directly integrated agents and for a
  failed Restart. Every new test from the three plans ran and passed. nextest's skipped count is only the tests the
  filters excluded; none skipped itself at runtime.

Reused: the executors' `git diff --check` runs, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above.

Skipped: other crates' tests and the end-to-end suites, since the three plans change only the desktop's prompt editor
and add supervisor tests, with no saved format, wire message or interface changed; screenshot comparisons, since no
layout changed; and macOS, which an unattended landing cannot reach, while the change is platform-independent editor
logic and Linux-only or portable supervisor tests.
