## What this was about

Restart can leave a new agent running even though the user sees an error. Restoring the previous launch in that case can
hide the running agent when the supervisor restarts. Terminal and chat each had their own copy of the sequence that
makes that decision.

The maintainer wants Replace to change agents in the same session while keeping its other terminals. The decision was to
share Restart first, one milestone at a time, preserving today's outcomes. This milestone covers recording the new
launch through replying to the user. It adds no Replace control.

## Things you should know

Yes, the shared half stays readable. To change when we restore a launch, read one function in `relaunch.rs`. To decide
whether the new agent could still be alive, read the start and cleanup for that kind of host. A terminal start can fail
before creating anything. A chat can finish sweeping processes and still have an unaccounted-for host. Each side now
tells the shared function whether failure is definitive. Only then can it undo the launch.

If the supervisor can't save the new address, it still makes the new agent available and retires the old host before
returning the error. A failure preparing the reply also leaves the new launch in place. If the session disappeared at
confirmation, it tears down the new host instead. I found no change in user-visible behavior. I used one PR because
splitting at confirmation would have required a temporary way to distinguish deletion and errors after publication from
failures that allow undo.

## Open questions and possible follow-ups

I recommend planning only milestone 3. Allow two PRs, with high risk around the stop. Share the checks, consent and
reconciliation of earlier launches first, then stopping and preserving history. The shared second half gives that work a
clear endpoint. It doesn't remove the timing risks. Chat closes input before stopping, a terminal can still learn which
conversation to resume during the stop, and Codex goal consent needs rechecking. Keep those decisions with each kind of
agent. Watch several days of real Restart use for missed consent, lost input, wrong conversations and stranded hosts.
Only then consider milestone 4, which would record when each agent began and extend cleanup and recovery across terminal
and chat, including sessions saved before that change.

Before Replace starts retiring hosts, decide whether chat should use its existing connection to stop the old host. Today
it reconnects even with a known process and checks that the host belongs to the session. The shutdown rule allows
reconnecting when the peer isn't known or for a separate history host (R-5S878). The plan explicitly preserved this
discrepancy. Changing which host can receive shutdown needs its own decision.

The plan left these previously reported problems for separate fixes because changing what users see would make it harder
to verify the move. They remain possible even when Restart correctly keeps a launch that might be running.

- After uncertain cleanup and a retry whose undo can't be saved, a chat can remain inaccessible until Restart succeeds.
  A failed plain Restart can also leave a retry using an older model or effort. The shared undo decision makes these
  easier to isolate, though the chat still decides what to restore.
- A refresh during Restart with can revert a terminal's permission indicator. If a chat reports a conversation during a
  failed named restart, the next plain Restart can resume an older chat. Both fixes still need to account for updates
  arriving while Restart is in progress.
- A failed start can leave the user thinking the old agent is still working or show “stopped by user”. A failed chat
  start may omit a warning about a surviving container. A failed Claude Restart with ten warnings can erase the oldest
  warning. There is now one place to check when errors are sent, but warning storage and host diagnostics remain
  separate.
- If process information can't be read twice after deletion, terminal jobs can survive. After restoring a backup, a
  leftover record from a failed Restart can hide a surviving terminal even after the supervisor restarts. Fixing either
  still requires checking which processes and records survived.

## PRs

- [#7575](https://github.com/scode/farhelm/pull/7575/changes) shares Restart from recording the launch through the reply
  and tests chat deletion and recovery.

## Checks run, reused and skipped

Linux worker runs used `python3 scripts/record-test-run.py` with nextest, four slots and no retries. The focused run
checked Restart and related paths. The full run covered the supervisor and end-to-end suite because Create and Delete
also use these helpers.

- f325cb55 `c2cae851-92c1-4ab1-b2fa-ba4b6d325814`, 1,605 passed.
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E 'test(/restart|relaunch|host_handover::tests::|_seed_of_an?_|a_seed_whose_runtime|direct_agents::|direct_agent::/)'`
- 3bd8ef51 `4ccb7747-cd16-4631-8bbd-8357f9423584`, 4,164 passed, 128 skipped by selection or ignored.
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e`
- fea79dd5 `61059b0e-4f9f-4913-a8af-2d84cf9bdf12`, passed with zsh 5.9 available. The login test was the only runtime
  early return in both broader runs.
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(the_protocol_survives_a_login_zsh)'`
- fea79dd5 `d31ad7a6-43ee-4715-b3de-09eff929b35c`, both new chat tests passed again without early returns.
  `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(a_direct_restart_that_loses_its_row_at_confirmation) | test(a_reload_adopts_the_new_host_of_an_interrupted_direct_restart)'`

`cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed before and after code review. I reused
the final Clippy and runtime evidence. 3bd8ef51 and fea79dd5 have the same tree as caf5315f. Only two spec dependency
lists and a Rust comment changed since. I skipped unrelated platforms and opt-in live agent tests because host formats
and agent protocols didn't change. The new Linux tests use real hosts and stand-in agents.

Formatting, whitespace, test wait policy, TODO removal and spec routing passed with `rustfmt --check`, `dprint check`,
`git diff --check`, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check`. The last two reported existing warnings.

## Review gate

Independent Opus and GPT 6.3 Astra reviews at high effort found no behavior regression or weakened assertion. I paired
recovery evidence with its outcome, preserved logging targets, improved timeout diagnostics and clarified recovery
comments. Two spec reviewers checked caf5315f. I linked both modules to the conversation capture contract and corrected
the rule reference for keeping a published launch. A fresh reviewer verified those corrections and the additional rules
they brought into scope at 235687a1. I skipped the user-facing text review because no in-app wording changed.

### Landing

This was the only plan in this landing. Since it started, main has gained only this plan's own report, so nothing could
conflict with it.

The PR landed exactly as delivered. I compared its changes before and after the rebase and they are identical. The spec
reviews before delivery covered the whole change and the corrections that followed, so I didn't repeat them.

I read the full change myself and compared the old and new steps for terminals and for chats, including what happens
when the start fails, the new address can't be saved, or the session is deleted partway. The order of the steps, what
gets undone, what gets ended and the error texts are the same as before. I found nothing to fix.

One small leftover: the findings in the Replace effort brief still name two internal functions that this change removed
(in the steps that start the new agent and end the old host). The plan reserves that brief for its review, so I left it.
What the findings say about behavior is still right.

Checks for the landing:

- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass on the landed version. The two
  instruction warnings and 378 spec warnings were there before.
- I reused the Clippy and test runs in the report. By the report's account, only two lists of spec dependencies and one
  rule reference in a code comment changed in the PR after the final runs. I read those edits, and none of them changes
  code.
- I ran no tests again, because the landed code is the code that was tested.
