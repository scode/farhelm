## What this was about

Farhelm records which running agent may identify the conversation to resume on Restart. A reviewer changing how the
supervisor saves that information could miss four rules because they were listed only with the code that accepts
reports.

## Things you should know

The rules now appear when reviewing either side. They explain why older sessions start without a recorded reporter, how
the conversation and reporter change together and why aborting Restart does not restore Muse's old reporter. The summary
now distinguishes the version being checked from the replacement version supplied by the caller. This changes neither
the database nor how Restart behaves.

## Open questions and possible follow-ups

None.

## PRs

- [#7073](https://github.com/scode/farhelm/pull/7073/changes) puts the four rules in the supervisor store contract.

## Checks

Under `crates/farhelm-supervisor/src`, I checked `scripts/spec-for` on `store.rs` and its `--index` on `service/core.rs`
and `service/core/vendor/positional.rs` separately. The store gets all four summaries and seven related product rules.
Both callers get all four rule IDs. I compared the moved rules with the originals, checked the database writes and
migration against them and verified one definition per rule.

`scripts/spec-for check`, `scripts/check-agents-md.py`, `scripts/todo-picker.py check`, `git diff --check` and
`dprint check` on the changed files passed. The spec checker reported existing warnings. I reused no checks and skipped
runtime tests because only Markdown changed.

## Review gate

Opus identified outdated pointers in the documentation. I corrected them. Both independent spec reviewers found the
final revision clean. No user-facing wording changed, so the wording review did not apply.
