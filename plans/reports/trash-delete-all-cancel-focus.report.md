### What this was about

Checkout Trash has two kinds of "delete everything" confirmation: the footer's **Delete all**, which covers every
reachable host, and each host card's **Delete all on …**. Both open in place inside the dialog. Cancelling one, or
closing it with Close, the header's close or Escape, always moved keyboard focus onto the "Delete all" button that had
asked. On a Mac, clicking a button does not focus it, so a user whose focus sat on Close (where Trash starts) ended up
on Delete all after cancelling. Every other confirmation in the app returns focus to where it was before it opened, and
this one should too. The fix came from a review of settings dialogs and focus handling on 2026-12-15
(`settings-dialogs-and-focus`). When planning, you chose to fix the global and per-host confirmations together, with no
release note.

The plan delivered it as one PR. Cancelling or dismissing either confirmation now returns focus to where it was before
the confirmation opened:

- After a Mac click, which focuses nothing, that is where focus was as the click began.
- After keyboard activation, or a Linux click that focuses the button, it is the asking button, as before.
- Pressing a second "Delete all" while a confirmation is open replaces that confirmation. On a Mac, focus at that moment
  is inside the confirmation being replaced, so the new confirmation keeps the first one's return target. With the
  keyboard or a Linux click, the second button has focus, so it becomes the return target.
- If the user first moved focus out of the open confirmation, for example with Tab, the control they moved to becomes
  the return target.

### Things you should know

- To support this, the shared confirmation component gained a small way for a dialog to say where an in-place
  confirmation returns focus, instead of it always taking the control focused at that moment. Every other caller behaves
  exactly as before.
- The Trash rule for where its confirmations sit and how they hand focus back now follows the general rule instead of
  saying "cancelling refocuses Delete all" (R-SD38R, approved at planning). The confirmation component's rules describe
  the new option (R-4F46F, R-DQ0GN).
- If the user closes a confirmation after the control focus should return to has disappeared (its host card went away,
  say), focus stays inside Trash on the nearest remaining control. A new test covers this.
- Unchanged, and outside this work: when a host's confirmation closes by itself, because its host left or its trash
  turned out to be empty, focus still falls to the nearest control rather than returning to where it was. The user
  dismissed nothing in that case, and the spec-compliance review noted it as existing behavior that the amended rule
  does not cover. See the possible follow-up below.
- The PR adds a changelog fragment, because every bug fix gets one, but its note to the release curator repeats your
  planning call that this needs no release note.

### Open questions and possible follow-ups

- Possible follow-up: make a self-closing host confirmation return focus to where it was too, or have the Trash rule say
  it falls to the nearest control. I recommend leaving it: it predates this work, nothing reported it, and the
  confirmation vanishing is not something the user did.

### PRs

- #5683 fix: restore prior focus when cancelling trash delete all.

### Checks

Run now:

- The Trash and confirmation-component unit tests through the test recorder:
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^trash::/) | test(/^prompt_tests::/)'`, run `061e044f`, 100 passed,
  before the review fixes (which touched only Trash tests and a comment).
- After the review fixes, the Trash dialog tests again:
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^trash::dialog::/)'`, run `e269f7e1`, 30 passed, at the final tree.
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: clean at the final tree.
- `cargo fmt --check`, `dprint check` on the touched Markdown, `python3 releasing/check-changelog.py format` (the
  fragment's format), and the test-sleep check (`python -B scripts/check-test-sleeps.py`: 325 delays inspected, none
  lacking a rationale): all passed at the final tree.
- `python3 -B scripts/spec-for check --warnings` on the touched paths: 0 errors, and no new warnings.

Reused: none.

Skipped:

- The workspace-wide test battery: the change is confined to one dialog's focus handling and an additive option on the
  confirmation component, both covered by their own tests above.
- Screenshot goldens: nothing that is drawn changed.

### Review gate

- Code review: one fresh-context review on `gpt-6.3-astra` at `medium`, as the plan required, with the repository's
  test-authoring checklist. It found three things, all fixed:
  - one test did not check that focus was still inside the confirmation before pressing Escape;
  - one test could not tell a replaced confirmation from the original;
  - one code comment misdescribed the old dialog.
- Spec-compliance review: one review covering both the per-PR and the whole-plan pass, at the final tree. Outcome:
  reviewed clean at this revision. Its record-only notes:
  - the existing behavior when a host's confirmation closes by itself, described above;
  - two of the new tests could also be cited in the spec as covering the Trash rule (left as is).
- User-facing text review: skipped, because no user-visible in-app wording changed.

### Landing

#### What else landed, and how it met this plan

The plan's one PR (#5683) merged. This plan was the only one in the round. While the PR waited, main gained queue
bookkeeping and one other change, #5682, which reorganized the spec for notification settings and touched no code. It
changed no rule this plan edits or relies on, including the rules that govern the desktop app. The rebase applied with
no conflict, and the PR's own changes were identical before and after it. Neither side changed the wire protocol or a
database schema.

#### Fixes the landing made

One code comment, reworded. A comment in the shared confirmation component described Trash's own focus behavior, which
belongs to Trash's rules, not the component's. The comment now describes the two kinds of return target in general terms
and names Trash only as an example caller. The change was small enough that it needed no second review. After the fix,
the spec consistency check still showed 0 errors and no new warnings, no file came under any new rule, and formatting
and clippy were clean.

#### Reviews at landing

The spec-compliance review ran again at landing, because main had gained a spec change (#5682) since the PR was written.
One reviewer covered the rebased PR together with what main gained. Outcome: one comment to fix (the fix above),
otherwise compliant. The three rule changes match, word for word, what you approved at planning, and the spec's change
history records that approval. Its record-only notes:

- two of the new tests could also be listed as covering the Trash rule, as the executor's review also noted;
- a developer-only diagnostic message in the confirmation component, never shown to users, lists the ways a dialog can
  ask for an in-place confirmation but not the new option.

The landing monitor's own cross-plan check, and an independent second reviewer, found no interaction between #5682 and
this plan. The second reviewer also confirmed that every other place in the app that asks for an in-place confirmation
behaves as before.

#### Things you should know

Nothing in the report was made untrue by the landing. Its possible follow-up (a host's confirmation that closes by
itself, because its host left or its trash turned out empty, still drops focus on the nearest control) stands.

#### Checks

Checks run now, on the rebased PR, before and again after the landing's comment fix: `python3 -B scripts/spec-for check`
(0 errors), `cargo fmt --check`, `dprint check` on the changed files, `python3 releasing/check-changelog.py format`, and
`python -B scripts/check-test-sleeps.py` (325 delays inspected, none lacking a rationale). After the fix, also
`cargo clippy -p farhelm-gui --all-targets -- -D warnings` on the landed tree, on the test worker (clean), since
clippy's doc-comment lints are the one Rust check a reworded comment can affect.

Reused: the executor's test runs at the PR's final tree, listed in the report: the Trash dialog unit tests through
`python3 scripts/record-test-run.py` (`cargo nextest run -p farhelm-gui --lib -E 'test(/^trash::dialog::/)'`, recorder
run e269f7e1, 30 passed), and the earlier Trash and confirmation-component run
(`test(/^trash::/) | test(/^prompt_tests::/)`, recorder run 061e044f, 100 passed; the review fixes after it touched only
Trash tests and a comment, and the Trash tests ran again in e269f7e1). The rebase changed nothing in the PR's own diff,
what main gained since its base changed no code, and the landing's fix changes only a comment, so they still cover it.

Skipped: every other Rust, JavaScript, desktop-bundle, installer and provisioning test, and the screenshot goldens. The
PR changes focus handling in one dialog and adds one option to the confirmation component, both covered by their own
tests above, and nothing it draws changed.
