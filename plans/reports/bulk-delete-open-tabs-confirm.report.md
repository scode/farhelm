### What this was about

"Skip session confirmations" lets Stop, Delete and similar actions run on the first click. Deleting a session that has
open terminal tabs was already an exception: from the session's row menu, its header or the Delete shortcut, Farhelm
asked anyway, because the shells in those tabs go with it. Deleting marked sessions had no such exception. With the
setting on, Delete in the bar above the session list, or in the right-click menu for marked sessions, removed the marked
sessions on the first click, open tabs or not, unless one was a sandbox or container session. That was true even with a
single session marked.

You asked for the same policy everywhere, and at planning approved the new wording of the four written product rules
that describe this: when Delete asks, what the setting skips, what its help says, and when actions on marked sessions
ask.

### Things you should know

- With the setting on, deleting marked sessions now asks when any of them has open terminal tabs. This covers the bar
  and the right-click menu, one marked session or several, and sessions in any state.
- There is one question for the whole batch. It lists every session that would be deleted, including those without tabs,
  and says how many tabs are open on the rows that have them. Cancel keeps the marks and deletes nothing.
- When none of the marked sessions has open tabs, they are still deleted on the first click, unless one is a sandbox or
  container session. Deleting those always asks, as before.
- A marked session that can't be deleted right now, such as one in a sandbox that is already being deleted, doesn't
  cause a question for the others. Its row says why it was left out, as before.
- If the last tab closes while the question is open, the question stays open with updated wording and waits for your
  answer.
- Stopping marked sessions still closes their tabs without asking when the setting is on. Your request covered only
  Delete, and the rules you approved leave Stop as it was. Restart, replace, and stop and suspend are unchanged.
- The setting's help now says that deleting "a session" with open terminal tabs still asks, instead of "a single
  session".
- The docs page about stopping and restarting still says "a single session". Plans don't edit docs pages, so I left a
  note for the next docs refresh.

### Open questions and possible follow-ups

Nothing that needs a decision. The docs page above gets fixed in the next docs refresh.

### The PRs

- [#6027](https://github.com/scode/farhelm/pull/6027/changes): ask before deleting marked sessions when any has open
  terminal tabs, even with "Skip session confirmations" on.

### Checks

Run on this change (the tests through the test recorder):

- The desktop app's tests of the session list, the session view, and Settings search, export and import, which include
  the test of this help text
  (`cargo nextest run -p farhelm-gui -E 'test(session_list::) | test(settings::transfer_tests::) | test(session_pane::)'`):
  1048 passed, run `7a9b16c1-1ad2-42ed-bd04-bc846a7eeccd`. Only code comments changed in the app after it.
- The desktop app's image comparisons: a full capture (`scripts/check-gui-goldens.py --update`, run
  `dbea2495-c48c-472a-a984-028346a15910`) changed only the two pictures of the Sessions settings, dark and light. I
  looked at both, and only the help sentence differs. After publishing them, a full comparison passed
  (`scripts/check-gui-goldens.py`, run `113ae827-7fe7-4227-9559-54c9c438f511`).
- Source checks, all passed: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `dprint check` on the changed documents, `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format`,
  `scripts/spec-for check`, `scripts/todo-picker.py check` and `scripts/check-agents-md.py`.

Reused: none from outside this plan.

Skipped:

- The rest of the desktop app's tests, because the change is limited to deleting from the session list and one sentence
  of Settings help.
- The helm, supervisor and web suites, because none of their code changed. The protection they give a Delete (refusing
  it if a tab has opened that you weren't shown) already existed and is unchanged.
- A run on a real Mac, because this change adds no code that only runs on a Mac.

### Review gate

- Code review (opus, high effort): no bugs found. It raised one point, a code comment that claimed too much, which is
  fixed.
- Spec-compliance review: clean. Afterwards I took two of its optional suggestions, a clearer sentence in the spec
  history and one more test reference, and checked those locally.
- User-facing text review (Gemini 4 Neon, high effort): clean.

### Landing

#### What else landed

This plan landed alone. Two others reached main after the version it was built on: the size limits on imported
configuration files (`config-bundle-snapshot-cap-invariants`, #6007) and the refusal of permission requests after an
over-long agent message (`acp-overlong-tool-call-guard`, #6022). Neither touches deleting sessions, open tabs or their
questions. The rebase left the change as it was.

#### The landing's review

Two reviewers, each with a part of the rules, checked the rebased change against the specs and for bugs. One of them
also checked how it works together with the two plans above. Neither found anything to fix, and I changed nothing in the
plan. The four rules read as you approved them. The help text is the one the wording review read, so that review wasn't
repeated.

The executor's report still stands, except that its test runs were made before the rebase. The suites under Checks ran
on the rebased code.

#### Leftover

**The docs page about stopping and restarting is now out of date.** It says that with "Skip session confirmations" on,
Farhelm still asks before deleting "a single session" with open tabs. It now asks for marked sessions too. The executor
left this, and I left it for the same reason: code changes may not edit docs pages. The executor's note in the
repository tells the next docs refresh what to change.

#### Checks

Checks run now, on Linux, on commit b4822435, which is the rebased plan.

- The whole desktop app library suite, `cargo nextest run -p farhelm-gui --lib`; 5016 passed, and the 4 others are
  ignored by design (run e32b9ce8-a012-47bc-a63f-058e534332b9).
- `python3 scripts/check-gui-goldens.py`, which compares every scene of the app with its reference picture; all match
  (run f76c9452-8557-4049-bf59-0bb7b33cc2bb).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- `cargo fmt --all --check`, `python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py` with the
  isolated interpreter, `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`, `python3 -B scripts/test-gui-agent.py`
  and `dprint check` on the changed documents passed.

Reused: none.

Skipped:

- The helm, supervisor and end-to-end suites, and the smoke test that drives the real app. This plan changes only when
  the app asks before a Delete, and one sentence of help in Settings. The requests it sends are the ones it already
  sent, and the app suite checks them.
- A Mac. The plan adds nothing that runs only there.
- On-demand CI. Landing does not require it.
