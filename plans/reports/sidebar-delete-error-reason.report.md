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

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained one other change: the desktop launcher test fix
from plan `fix-launcher-pending-test` (#5831), which touches only that test file and a different TODO entry, plus plan
queue bookkeeping. The rebase applied without conflicts and left this plan's change exactly as delivered. A separate
reviewer checked the two against each other and found nothing that interacts: they share no file, test setup or rule.

#### The landing's spec review

It ran in full on the rebased stack, because main gained a code change since the stack's base. The rules split into two
parts, each with its own reviewer, and both also checked what main gained against this plan. Both found no broken rule
and nothing that needs the maintainer; one made optional suggestions, covered below. The plan's two rule edits match its
planned spec changes and keep their approved meaning: the attention list's description of a failed deletion, and which
tests check the sidebar half of the rule that the sidebar shows why a delete failed.

#### Fixes the landing made

Both are text-only and closed locally with the spec check below; neither brought any new rule into review.

- **A test link.** The plan's new test of a long delete error in a narrow sidebar also checks that the attention list
  stays within its height limit, so the landing listed it among the tests for that rule (R-DKCFE), as a reviewer
  suggested (in #5832).
- **A stale note in a desktop parity document.** The document that maps the old app's tests to the new desktop app's
  said the sidebar shows only the failure and leaves the reason to Hosts, following a migration-time call from 2026-11.
  The product spec always asked for the reason in the sidebar, and this plan makes the app show it, so the landing
  corrected the note to say so and name the new test (in #5832).

#### Left over

- **Where other warnings go when a reason shows.** When a delete reason shows, any other warning on the same row (such
  as undelivered credentials) moves to its own line below the reason, and comes after it in the hover help and the
  spoken name. A reviewer noted that no rule says where those warnings go, and suggested a sentence for the attention
  list's rules. The landing left it out because writing it down would add a new promise to the spec rather than correct
  an existing one, which is outside this plan's scope. Nothing is needed unless you want that order made a rule; if so,
  ask for a follow-up.

#### Checks

Checks run now, on the stack rebased onto the latest main. These passed on the final revision, after the landing's
fixes:

- `python3 -B scripts/spec-for check` (no errors; the only warnings naming a file this plan touched are older ones about
  rules it does not change)
- `cargo fmt --all -- --check`
- `dprint check` on the five changed Markdown files
- `python3 releasing/check-changelog.py format`
- `python3 -B scripts/todo-picker.py check`
- `python -B scripts/check-test-sleeps.py` (no unexplained delays)
- `git diff --check` on the stack's changes

On the rebased stack before the landing's fixes, which changed only a rule's list of tests and a note in an internal
document:

- On an arm64 Linux test machine, `cargo clippy -p farhelm-gui --all-targets -- -D warnings` passed (not run through the
  recorder).
- On the same machine, the whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, passed
  all 4,564 tests (`c1e9ddc0-b80a-470d-b64f-8f5ade8ca3af`). The executor ran only the 31 attention list tests, so this
  was the first run of the whole suite with this plan.
- On the landing machine, the full Linux GUI screenshot comparison, `python3 scripts/check-gui-goldens.py`, passed
  (`c32171d6-b284-44c4-8b23-a33b7f61fe64`). No screenshot scene shows a failed delete, but the change alters how every
  attention row lays out its text.

After the merge, the landing confirmed that main matches the tested tree outside the plan queue's own files.

Reused: none of the executor's runs. Its workspace-wide clippy run predates main's new launcher test fix, and the runs
above cover the desktop app, the only Rust this plan changes.

Skipped: end-to-end and browser suites, and live provider calls. The change only displays a reason the app already
receives, and the desktop tests cover both providers with controlled replies. On-demand CI was skipped because landing
does not require it.
