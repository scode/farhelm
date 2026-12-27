### What this was about

When a reader such as `head` closed a pipe early, a long `farhelm agent sessions` listing could end with a Rust panic.
Session, host, agent and template listings now exit successfully when the reader leaves, in table and JSON formats.

### Things you should know

A table cut short by Farhelm still gets one warning on standard error, even if the reader has gone. JSON keeps that
information in the response. Other output failures, such as a full disk, still fail the command and explain why.
Requests and commands that change sessions are unchanged.

### Open questions and possible follow-ups

No decision needed. The separate `farhelm-desktop --licenses` command can still panic when piped into `head`. The plan
excluded the desktop binary, so I kept that case in the review queue.

### PRs

- [#7040](https://github.com/scode/farhelm/pull/7040/changes) lets a reader stop early without crashing an agent
  listing.

### Checks run, reused and skipped

After correcting the mock session identity, I ran `cargo nextest run --locked -p farhelm --bin farhelm --test agent_cli`
(recorder run `2da9fcd7-c708-462d-bce1-de143988877b`). All 234 tests for the CLI binary and agent commands passed on
Linux with no skips. They cover the process exit and warning with a real closed pipe, exact output, partial writes,
flush errors and license output. Formatting, whitespace, spec, instruction, changelog and test-delay checks passed. No
previous runs were reused. I skipped unrelated desktop and fleet tests because the change is confined to writing the CLI
reply.

### Review outcome

The code review called for a real closed-pipe test and cleared the fix. Both spec reviewers cleared the change. I then
corrected the mock session identity to match real replies and verified that correction locally, including a fresh run of
the CLI tests and a check for newly applicable rules. The wording review found no issues.

### Landing

Session, host, agent and template listings now end normally when the program reading them stops early, for example
`farhelm agent sessions | head`. A full disk or any other write error still fails the command.

This was the only plan in the round. Main had gained only planning records since the work was based, so nothing on it
could interact with this change, and the landing changed nothing in the pull request.

I skipped a second spec review. Both of the executor's spec reviewers cleared the change. The only later edit corrected
a mock session identity in the tests, which the executor checked locally, and the rebased change is identical to the
delivered one. An independent review of the change and the code around it found no issues.

The executor left one case behind: `farhelm-desktop --licenses` can still crash when piped into `head`. The plan
excluded the desktop app, so that case stays in the review queue.

I reused the executor's run of 234 passing Linux tests at `14b7d97686fe` (run `2da9fcd7-c708-462d-bce1-de143988877b`,
`cargo nextest run --locked -p farhelm --bin farhelm --test agent_cli`). The code and tests that landed are the same as
in that run. I skipped other suites because the change only affects how a listing is written out.

Formatting, instructions, whitespace, changelog, TODO and test delay checks passed. The spec check reported no errors.
Its 374 warnings were already on main and none come from this change.

```sh
python3 -B scripts/spec-for check
python3 scripts/check-agents-md.py
python3 releasing/check-changelog.py format
python3 -B scripts/todo-picker.py check
python -B scripts/check-test-sleeps.py
git diff --check <base> <tip>
dprint check <changed-Markdown>
cargo fmt --all -- --check
```
