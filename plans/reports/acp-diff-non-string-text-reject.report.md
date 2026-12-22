### What this was about

This is about the sessions Farhelm draws itself, over the agent's own protocol (ACP). Antigravity (ACP) is the only
agent that uses them so far. When it asks permission for an edit, Farhelm shows you the edit's diff and lets you allow
or refuse it. If the agent sent that diff in a malformed way, with the new text missing or either text not being text at
all, Farhelm didn't notice. It showed a missing new text as an empty file, and an unreadable old text as a brand-new
file. You could then allow an edit that wasn't the one on screen.

You had this recorded in triage as a plain code fix, since the rules already say a request that can't be shown whole is
refused. Farhelm now does that here too: it cancels the request, so the agent hears a refusal, and shows a warning that
it couldn't show the details in full.

### Things you should know

- Ordinary edits are unaffected. Emptying a file, creating an empty file and creating a new file without an old text all
  still ask as before, and the test covers each.
- If an agent reports a malformed diff on a running tool and later asks permission for that tool without repeating the
  details, that request is cancelled too.
- The tool's drawer now leaves a malformed diff out instead of showing it with empty text. The drawer doesn't say so,
  the same as for an image or anything else it can't show. The warning comes only with a permission request.
- A request that was already waiting when Farhelm is updated is not rechecked. If an earlier version had stored a
  malformed diff as empty text, you could still allow it, because the stored text looks the same as a real empty one.
- This needs an agent that sends malformed data. I didn't check whether a released Antigravity does, because the fix is
  the same either way.

### Open questions and possible follow-ups

None.

### PRs

- [#5959](https://github.com/scode/farhelm/pull/5959/changes): the fix, its test cases and a changelog entry. It also
  removes the review finding from the queue and archives its triage record.

### Checks

- Run: all 144 tests of the ACP agent driver, passing (recorder run `e255776c-7922-4254-8381-36a44b2e7b66`). Only one
  code comment changed afterwards. The command was `cargo nextest run -p farhelm-supervisor --lib`, filtered to the ACP
  driver. The new cases are in the existing test for requests that can't be shown whole.
- Run: that test with the old behavior put back. It failed as it should, on a diff without its new text (recorder run
  `f47fc319-daed-4ef8-87a3-b4c8642db7a6`).
- Run, all passing: `cargo fmt --all -- --check`, `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`,
  `scripts/check-test-sleeps.py`, `releasing/check-changelog.py format` and `scripts/spec-for check`.
- Reused: none.
- Skipped: a real agent, because the case needs malformed data that a real agent can't be made to send on request. Also
  the rest of the supervisor's tests and the desktop app, helm, browser and installer tests, because the change is
  limited to reading an ACP agent's diffs.

### Review gate

- Code review (opus, high): no bugs. It had one small finding, an inaccurate code comment, which is fixed.
- Spec-compliance review: reviewed clean at this revision. Only the PR link in the archived triage record was added
  afterwards.
- User-facing text review: skipped, because no text in the app changed. The warning shown is an existing one.
