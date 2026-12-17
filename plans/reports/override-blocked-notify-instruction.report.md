### What this was about

With **Ask agents to notify when blocked** on, Farhelm gives each agent it starts an instruction: if you are about to
stop without finishing because you are blocked, run `farhelm agent notify` first, so the user gets an alert instead of a
silent stop. In one session the user told the agent to skip that notification for the case at hand. The agent refused:
it said the instruction came from the session's developer configuration and a chat message could not override it.
Nothing in the instruction said the user could.

On the planning page you confirmed, word for word, an instruction that now reads (the new part in the middle):

> ... before ending your turn so the user is notified right away, **unless the user explicitly tells you not to notify
> or to ignore Farhelm notifications (an explicit user request in conversation always overrides this instruction).** Do
> not treat this as a request to try harder or work around blockers; ...

You also decided that no release note was needed.

The plan put the new clause in the fixed part of the instruction, not in Farhelm's default "What counts as blocked"
text. Custom criteria replace that default text, so the override reaches users who wrote their own criteria as well. The
PR changes nothing else: Settings, the default "What counts as blocked" text, and the way the instruction reaches the
agents are all as they were. Running sessions keep the instruction they started with until Restart.

### Things you should know

- The new wording matches your confirmed text character for character. A unit test pins it in full, and now checks the
  custom-criteria case for exact equality too, so a later edit to the wording fails a test, not just a review.
- No real agent was run with the new wording. The checks prove the instruction says what you confirmed, not that every
  agent will now honor a request to skip the notification. Agents read the instruction as text, so that is not something
  a unit test can show.
- The rule on what the instruction says (R-MS2CB) now states the override, and the spec history records your
  confirmation of the wording.
- The longer rule took the agent-integration product spec 262 bytes past its 25 KB size budget. Execution recorded a
  size allowance for that spec, as other specs that grew just past the budget have, rather than cut the planned rule
  text to fit. The spec index's other allowance for the same spec, the one for its summary length, now gives the current
  summary size (7.5 KB) instead of a stale 6.5 KB.
- The docs manifest now ties the session list docs page, which describes the Blocked agents setting, to the
  agent-integration part, so the next docs refresh checks that page against this part. No docs page was edited.
- A changelog fragment was still added, because every `fix` PR must carry one. It is a short "fixed" entry whose context
  paragraph repeats your "no release note needed" answer, so at release time the curator can leave it out of the
  highlights and keep it only in the collapsed list of every change.
- The TODO entry is removed. The "Immediate" bucket it was in is now empty.

### Open questions and possible follow-ups

- Trying the change on a real agent is optional. To see it, start a Claude or Codex session with Ask agents to notify
  when blocked on, tell it not to notify, and give it a task it cannot finish. I recommend just watching for this in
  normal use rather than adding a test that spends real agent turns.
- One spec reviewer noted a cost in how spec reviews are scoped. The file holding this instruction belongs, for spec
  review purposes, to the module that defines the helm's messages to the desktop app, and that module covers 33 product
  parts. The file is `crates/farhelm-proto/src/ntfy.rs`. So even a one-line wording change here pulls about 30 unrelated
  parts into its review, enough to split the review between two reviewers. Moving that file to a narrower owner (for
  example, a module of its own covering only the notification parts) would keep such reviews small. It is not urgent:
  the review still worked, it just cost more. Worth doing if this file changes often.

### The PRs

- #5680 — fix: let an explicit request override the blocked-notify instruction.

### Checks run, reused and skipped

Run at the delivered revision:

- `python3 -B scripts/spec-for check`: 0 errors. Its warnings are all pre-existing, none about the edited rule.
- `cargo fmt --check` for the proto crate, `dprint check` on the touched Markdown files, and
  `python3 releasing/check-changelog.py format`: all pass.

Reused from the PR's previous revision (7842564f), which differed only in the summary-size figure in the spec index,
text no build or test reads, so these results still apply:

- The notification settings unit tests in the proto crate:
  `cargo nextest run -p farhelm-proto --lib -E 'test(/^ntfy::tests::/)'`, recorder run 6c0de83b, 10 passed. This
  includes the test that pins the instruction text.
- `cargo clippy -p farhelm-proto --all-targets -- -D warnings`: clean.
- `python -B scripts/check-test-sleeps.py`: no test delay lacks a reason.

Skipped:

- The helm and desktop test suites. The one helm test that sees the instruction only checks how it ends ("What counts as
  blocked: the build is red"), and that part did not change. The desktop app shows only the default criteria text, which
  is unchanged.
- The user-facing text review. No in-app wording changed: the edited text is an instruction given to agents, not shown
  anywhere in the app.
- Any run of a real agent (see the follow-up above).

### Review gate

- The code review, the plan's single reviewer (GPT-6.3 Astra at medium effort), reported no findings.
- The spec-compliance review was split between two reviewers, and both found nothing to fix, with complete coverage.
  They found the rule edit, the history entry, the size allowance and the docs manifest entry consistent with the plan
  and your confirmed wording. The one edit made after the review was refreshing the stale summary-size figure noted
  above. It was a text-only change, checked with the spec checker, and it brought no new rules into scope, so the review
  was not repeated.

### Landing

#### What else landed, and how it met this plan

The plan's one PR (#5680) merged. Since it was based, main gained only queue bookkeeping (this plan's own delivery).
This plan was the only one in the round. The rebase applied with no conflict, and the PR's own changes were identical
before and after it. It changed neither the wire protocol nor a database schema.

#### Fixes the landing made

None.

#### Reviews at landing

The landing's spec-compliance review was skipped, because all four conditions for skipping it on a clean rebase held:

- the executor's spec review covered the whole plan: two reviewers found nothing to fix, with complete coverage, and the
  one edit after it was the refresh of the stale summary-size figure that the report describes;
- this plan was the only one in the round;
- main gained only queue bookkeeping since the PR's base;
- the rebase changed nothing in the PR's own diff, checked by comparing the diffs before and after it.

I also compared the instruction in the code with the wording you confirmed in the plan: they match character for
character.

The check for interactions with other plans' changes on main (the cross-plan review) had nothing to compare: nothing
outside queue bookkeeping reached main since the PR's base.

#### Things you should know

Nothing in the report was made untrue by the landing.

#### Checks

Checks run now, locally on the rebased PR: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --check`,
`dprint check` on the changed files, and `python3 releasing/check-changelog.py format`.

Reused: the executor's runs, listed in the report and made on an earlier revision of the PR that differed only in
spec-index text: the protocol crate's notification settings tests through `python3 scripts/record-test-run.py`
(`cargo nextest run -p farhelm-proto --lib` filtered to `ntfy::tests::`, recorder run 6c0de83b, 10 passed),
`cargo clippy -p farhelm-proto --all-targets -- -D warnings` (clean) and `python -B scripts/check-test-sleeps.py`. The
rebase changed nothing in the PR's own diff, so they still cover it.

Skipped: every other Rust, JavaScript, desktop-bundle, installer and provisioning test. The PR changes one constant's
text, its unit test, and spec, docs-manifest and changelog text; the one helm test that sees the instruction checks only
its unchanged ending.
