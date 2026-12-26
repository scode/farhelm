## What this was about

Start a tmux server in a Farhelm tab, then log in over SSH and open another window on that server. Exiting the original
shell can end the server and work in the new window too. The maintainer chose to warn in existing help and keep the
cleanup behavior.

## Things you should know

New terminal now explains the risk before you start the shell, including what can happen when you type `exit`. Stop and
Stop and suspend explain it in the session header and row menu. Screen readers get the same warning. Connecting to a
server that was already running does not give Farhelm ownership of it. Some jobs can survive if tmux moves them outside
Farhelm's reach. No new question appears.

## Open questions and possible follow-ups

The warning covers individual sessions and tabs. Restart, Replace, Delete and bulk actions can also end shared work. I
left their help unchanged because the outcome asked for an example in session and tab help. Repeating it on every action
would add to the other warnings there.

## PRs

- [#6925](https://github.com/scode/farhelm/pull/6925/changes) explains when a shared tmux server can stop.

## Checks run, reused and skipped

- Ran recorded `cargo nextest run --locked -p farhelm-gui --lib` for the session menu, environment controls, header and
  New terminal on Linux. Run `a277c514-a84b-43e9-acfe-f7f5090f8096` found four expectations missing the warning. After
  updating them and clarifying shell exit, all 192 selected tests passed in `2f28443b-3e0b-4cc9-bdd9-a3a686d8bef7`.
  Reran after the wording review. All 192 passed in `c5e7005d-bc91-49aa-a3bd-3ab7117f3b63` on the final tree. No earlier
  runs were needed as evidence.
- Rust formatting, the test delay check, formatting of the changed specs and active ledgers, instruction checks,
  changelog format, diff whitespace and spec structure passed. No spec warning named a changed rule.
- Skipped live tmux cleanup tests and the full suite because only help changed. No screenshot scene shows these hovers.

## Review gate

Opus High found the outdated assertions and suggested naming shell exit explicitly. Both are fixed. Its suggestion about
other actions is covered above. The user-facing text review led to two fixes. The warning now names the new tab and
describes stopping the session for both versions of Stop. Spec review deferred to landing (#6855).
