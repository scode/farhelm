## What this was about

When Farhelm couldn't delete a Tensorlake sandbox or Podman container, the sidebar said **Delete failed**. You had to
open Hosts to see why. The sidebar now shows the provider's explanation on its own wrapping line below **Delete
failed**, before any unrelated warning. Clicking the row or **Details** still opens that host in Hosts, where you can
retry.

## Things you should know

The row, hover help and accessible name escape invisible and direction-changing characters in the message. A blank
response leaves just the failure label and any other warnings. Sign-in and work in progress still take precedence.

One long error can fill the whole list. With the row focused, Page Up, Page Down, Home and End now scroll the list so
you can read the whole message by keyboard. The heading stays put.

## Open questions and possible follow-ups

This fix is part of the first phase of the effort to make disposable environments ready for v1.

The same failure information already reached the app for both providers. Showing it needed no provider-specific handling
or change to deletion itself. I recommend waiting for the separate idle auto-suspend plan, still in progress at
delivery, before assessing Wave 1. Check that billing indicators and automatic suspension agree with host activity,
including while individual and grouped Stop and suspend operations are in progress. Check that shared code uses the
provider policies for cost, Stop, automatic start and suspension. Fix gaps before moving on.

If that holds, plan Wave 2 in one sitting as separate plans, starting with creation consent and recipe readiness for
each place. Those decisions inform how to bring standalone and session-owned creation together. Leave automatic agent
installation for later if its trust and credential requirements remain unsettled. These are decisions for effort review.

## PRs

- [#5832](https://github.com/scode/farhelm/pull/5832/changes) shows why a sandbox or container couldn't be deleted.

## Checks run, reused and skipped

- Recorded Linux `cargo nextest run -p farhelm-gui -E 'test(session_list::attention)'` passed all 31 selected tests on
  the final revision (run `2ab305d8-8ff6-4b2e-b6f0-c727455f42d9`). These cover both providers, escaping, compound
  warnings, navigation and scrolling with bundled fonts at minimum sidebar width. An earlier test build failed before
  execution because the keyboard helper needed a static lifetime for key names (run
  `8d8fe2f8-4bba-4561-815d-f7f774d7daa0`). Fixed and reran.
- `cargo clippy --all-targets -- -D warnings`, `cargo fmt --all -- --check` and the test sleep checker passed for Rust
  and test hygiene. Spec, changelog format and TODO assignment checks passed for the updated rules and bookkeeping.
- `dprint check` flagged only the unchanged, frozen `TRIAGE_OUTCOMES_ARCHIVE.md`. I left that history alone. The check
  passed on all changed Markdown.
- No earlier runs reused. Skipped the full suite and live provider tests because the change displays existing data. No
  golden scene depicts a failed deletion.

## Review gate

Opus 5.5 high found no blockers. I addressed all four comments, including keeping compound warnings after the reason on
screen and preserving all warnings in the accessible name. Both spec reviewers completed their checks. The keyboard
scrolling fix and hover comment correction passed independent delta review. I verified the test lifetime correction and
one Gemini 4 Neon high wording fix locally. The hover help and accessible name now use a dash before the reason to avoid
stacking colons.
