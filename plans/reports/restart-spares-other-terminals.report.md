# Restart leaves other terminals alone

## What this was about

A damaged launch record could point to an open terminal tab. Clicking Restart on the agent disconnected whoever was
viewing that tab. Just asking the terminal which launch it belonged to took over its connection. Restart could also stop
the shell if it belonged to the same session.

Restart now checks the whole list of relevant records before it contacts a recorded terminal or ends a recorded startup
process. If that first check finds a record pointing to a tab or another session's terminal that Farhelm holds, Restart
refuses. The viewer stays connected, the programs keep running and the records stay put. Finish any work in the named
tab before closing it and retrying. If it's already closed, wait for cleanup.

## Things you should know

- Recovery can pick up a terminal during Restart. Farhelm checks again just before connecting. The late refusal also
  says “Nothing was stopped or restarted.” That refers to the session's agent. Farhelm may already have ended a startup
  process for a leftover launch or removed a record for a terminal that's gone. Restart still skips old records and
  references to its own main terminal.
- If nobody holds the terminal, Farhelm has to connect to learn whose it is. A tab or a different launch can't account
  for the missing agent, which might still be running. Restart refuses and leaves the program running. As agreed on
  January 2, Restart also refuses when the terminal belongs to another session. In that case Restart, Replace and Delete
  can all be blocked until that terminal ends, possibly requiring a host reboot.
- The supervisor's in-place Replace gets the same protection, including after failed reconnects. Only its own launch
  record can name its main terminal. The Replace command users have today still creates a session and deletes the old
  one.

### What the refusal says

For example, with the record path and tab number filled in by Farhelm, “Nothing was stopped or restarted. The launch
record at {path} points to Terminal 1 in this session. Close that tab, then try again.”

In-place Replace starts with “No agent was replaced.” For a chat the first sentence is “Nothing was restarted.” or
“Nothing was replaced.” When the saved address itself conflicts, Replace uses “This session's saved terminal address
points to” instead of “The launch record at {path} points to”.

These are the other endings. Farhelm substitutes the quoted session title and the tab number shown in the strip. A tab
without a stable number is “a terminal tab”. A tab in the current session uses “in this session”.

- “Terminal 1 in session "Build". Close that tab, then try again.”
- “a terminal tab in this session that Farhelm is still cleaning up. Wait a moment, then try again.”
- “the main terminal of session "Build". Restart or delete that session, then try again.”
- “a terminal that is still in use. Wait a moment, then try again.”
- “this session's main terminal. Restart this session, then try again. If you can't restart it, rebooting the host ends
  all terminals on it. After a reboot, try again.”
- “a terminal tab or another launch of this session, so Farhelm can't tell whether the recorded agent is still running.
  Deleting this session ends that terminal. Delete removes the session and its Farhelm history. Rebooting the host ends
  all terminals on it. After a reboot, try again.”
- “a terminal belonging to another session, so Farhelm can't tell whether the recorded agent is still running. Rebooting
  the host ends all terminals on it. After a reboot, try again.”

When the record for the current launch points to a different terminal in use, freeing it still leaves the wrong address.
In the first four cases and the example, Replace changes “then try again” to “then restart this session before trying
Replace again. If you can't restart this session, rebooting the host ends all terminals on it. After a reboot, try
again.”

## Open questions and possible follow-ups

Delete can still disconnect another session's terminal before refusing a bad record. The plan explicitly left Delete
separate. Today's Replace also goes through Delete, so it can still run into this problem. Avoid both as workarounds
when the message names another session.

## PRs

- [#7633](https://github.com/scode/farhelm/pull/7633/changes) protects terminals during Restart and in-place Replace.

## Checks run, reused and skipped

Tests ran through `python3 scripts/record-test-run.py` on x86-64 Ubuntu with four nextest slots. No runtime skips.

- Before the fix, the regression test saw a connection to the earlier leftover instead of zero
  (2d7b899c-04ff-4f46-bfff-c7983fe915d3). The initial ten targeted tests then passed
  (73fa40f0-9621-4361-8445-dd905ce465a3).
- Reused the wider checks on the tree of 7f22f38e. All 1,814 selected supervisor tests for Restart, Replace, direct
  agents, tabs and host terminals passed (466ddaf4-c814-4d2d-9778-188ceff5c371). All 78 end-to-end tests for host
  relaunches and terminal tabs passed (66aaa306-70ee-485c-9071-2ab0316a61e1). Later changes affect the internal Replace
  check, its private evidence, messages and tests. The end-to-end paths still see the same terminal identity and Restart
  cutoff.
- A new lost-terminal test initially got an internal error (16c8da76-6c86-4ba5-9161-9073cf44d4f8). Isolating its launch
  records fixed the fixture. The exact test passed (e2ad36d8-7a03-46b7-a425-c6502097dc4e), then 172 supervisor tests
  covering Replace, wrong records and chat refusals passed (d62f1415-2779-4d77-bec1-ccca9d24ce69).
- After the wording edits, 34 affected supervisor tests passed (8d3fa234-8669-442c-894f-cc5a4df53cfc). Both supervisor
  Clippy runs with warnings denied passed after fixing a test assertion, including all targets. Rust formatting, dprint,
  test delays, spec, TODO assignment and changelog checks passed. No workspace-wide run or real agent turns. The failure
  occurs in the supervisor before agent-specific behavior matters.

The supervisor selections below use `cargo nextest run --locked -p farhelm-supervisor --lib -E '<selection>'` through
the recorder, in run order.

- Before the fix, `test(terminal_restart_checks_all_held_terminals_before_contact)`.
- First repair, `test(wrong_terminal::) | test(a_chat_record_cannot_displace) | test(chat_restart_spares_the_terminal)`.
- Wider run, `test(restart) | test(replace) | test(direct_agent) | test(tab) | test(host_terminals::)`.
- The 172-test runs,
  `test(wrong_terminal::) | test(replace) | test(a_chat_record_cannot_displace) | test(chat_restart_spares_the_terminal)`.
  The isolated rerun used `test(replace_checks_a_lost_terminals_launch_before_settlement)`.
- Final wording,
  `test(wrong_terminal::) | test(replace_lost::) | test(replace_mixed::) | test(a_chat_record_cannot_displace) | test(chat_restart_spares_the_terminal)`.

The recorded end-to-end command was
`cargo nextest run --locked -p farhelm --test e2e -E 'test(host_relaunches::) | test(terminal_tabs::) | test(host_tabs::) | test(tab_lifecycle_edges::)'`.

Static checks used `cargo clippy --locked -p farhelm-supervisor -- -D warnings` and the same with `--all-targets` before
`--`, `cargo fmt -p farhelm-supervisor -- --check`, `dprint check` on changed Markdown, `git diff --check`,
`python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`
and `python3 releasing/check-changelog.py format`.

## Review gate

Opus reviewed the change at high effort. The repairs narrowed how long recovery waits and covered the separate path for
a lost agent. Whole-stack spec review found further cases involving conflicting launch numbers and recovery advice. Two
rounds of delta review verified the repairs, including a terminal whose connection Farhelm lost and couldn't recover
twice.

The final wording review led to six changes, including putting the explanation before the recovery steps and clarifying
which session to restart. These corrections were verified locally.

### Landing

This was the only plan in this landing. It landed exactly as delivered. While it was being built, main gained only queue
and report updates, and the rebase left its changes identical, so nothing else interacts with it.

Because of that I skipped the separate spec review and the check for conflicts with main that a landing normally gets.
The reviews before delivery covered the whole change, the review of the last change in behavior came back clean, and
only wording changed after that. I did read all of the code, tests and spec edits myself, looking for a way that Restart
could still connect to a terminal somebody is using, and for two operations waiting on each other forever. I found
neither, and nothing that had to change.

Three things to know:

- The fix for Restart applies to the Restart people use today. The matching protection for the new in-place Replace
  can't be reached yet, since only tests call that operation until a later step switches the app's Replace over to it
  (milestone 6 of `efforts/replace-agent-in-place.md`).
- One of the new refusals covers a case where Restart did no harm before. If a damaged record points to another
  session's terminal that Farhelm isn't connected to, Restart used to leave that terminal alone and carry on. Refusing
  is what you chose on January 2. The report says what it can block.
- Delete still has the problem that Restart had. If a damaged record of the session you delete points to another
  session's terminal, Delete can disconnect whoever is viewing that terminal before it refuses. Farhelm normally
  reconnects by itself. If that terminal answers, its program keeps running. If it's frozen and you chose to delete
  anyway, Delete can end it. I found that by reading the code and didn't try it. The executor listed Delete as a
  follow-up. The plan left it out as a separate bug, so I did too. No TODO entry covers it yet, and I recommend adding
  one.

Checks for the landing:

- I ran all supervisor tests and the end-to-end tests for agent restarts and terminal tabs on the version that landed.
  All 3,700 passed, and none skipped itself for lack of something on the machine (run
  `ac70bf5b-0de4-48c4-bdc1-1864e07428fb`, on a rented x86-64 Linux machine). The report's wide test run was older than
  the last changes to how Farhelm remembers which launch a lost terminal belonged to. This run covers them. It used
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm`, with the second package limited to the four end-to-end
  modules that the report names.
- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass on that version too. The spec
  check gives no errors and 379 warnings, as many as main already had.
- I reused the executor's two Clippy runs. They were on exactly the code that landed.
- I skipped the other end-to-end tests, the desktop app, macOS and real agents. The change is inside the supervisor and
  doesn't touch them.
