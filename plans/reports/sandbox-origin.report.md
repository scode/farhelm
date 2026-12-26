### What this was about

Two computers sharing a Tensorlake project can see each other's sandboxes. Settings warned about losing files but left
out the clue that a sandbox might still be in use on the other computer. The maintainer chose to include origin and last
known state if the existing list could supply them.

### Things you should know

Delete now repeats “from another helm” when the list knows that and warns about possible use elsewhere even when the
origin is unclear. The tag gives no computer name. The question labels the last known state without contacting
Tensorlake again. Retry cleanup shows the failure reason because termination may already have succeeded. Cancel still
has focus, and snapshots used by recipes on this helm still survive.

### Open questions and possible follow-ups

None for this decision. A separate report about explicitly naming unpushed work is still queued for triage because the
decision here covered origin and state only.

### PRs

- [#6911](https://github.com/scode/farhelm/pull/6911/changes) Warn about possible use elsewhere before deleting a
  sandbox.

### Checks run, reused and skipped

`python3 scripts/record-test-run.py --kind development --runner nextest --selection 'sandbox origin run2' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/tensorlake_sandbox/)'`

All 19 sandbox GUI tests passed on the final code, including another helm, an untagged sandbox, escaped state,
cancellation and retry. The recorded run was `0eda2c93-0810-424f-9e40-b8d76ca1032e` at `eb403211`, identical to
`729f93ec`. Reused that run, `cargo fmt --all -- --check`, `python -B scripts/check-test-sleeps.py`,
`python3 releasing/check-changelog.py format` and `dprint check` on changed Markdown outside the archive because the
final edit only added the PR link there. Checked that append directly to preserve history.
`python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check` passed with 386 spec warnings. Skipped the
wider suite and screenshot comparison because the provider and deletion logic are unchanged and the Settings scene stops
before the question opens.

### Review gate

Opus High prompted corrections to origin wording, retry context, tests and decision history. Applied the Gemini 4 Neon
High suggestion to combine origin and warning, then verified both cases. Spec review deferred to landing (#6855).
