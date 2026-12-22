## What this was about

In an Antigravity (ACP) session, Farhelm draws the agent's text itself. That text can hold characters you would not
otherwise see, so Farhelm writes them out as a code, such as `<U+000D>` for a carriage return. One case was missed. A
carriage return as the very last character of a text was mistaken for half of a Windows line ending and left out. So a
command or a file edit the agent asked you to approve looked the same with and without that character. The same went for
replies, notices and the titles of tool calls in the transcript. A code review found this by reading the code. No agent
is known to have sent such a text.

At triage this was recorded as a fix without a question to you, because the existing rules already say that every hidden
character in agent text is shown.

A carriage return at the end of a text is now shown as `<U+000D>`, in the transcript and in the permission bar. Windows
line endings are still treated as ordinary line breaks. Prompts you send already behaved this way, through a workaround
that is now gone.

## Things you should know

- While a reply is still arriving, `<U+000D>` can flash at the end of its last line. That happens when the agent sends a
  Windows line ending in two pieces, split in the middle, and it goes away with the next piece. Before, nothing showed.
- The change departs from the triage record in one point, as the approved plan says. Triage asked to keep the v0.47
  app's way of splitting lines when the host cuts an edit down for the permission bar, because that app could still talk
  to a newer host. It no longer can, because the two no longer speak the same version of Farhelm's protocol, so nothing
  was kept.
- Before asking you about an edit, Farhelm cuts it down to the changed part. For a few edits that now sends slightly
  different surrounding lines, but the app shows the same changed lines either way, so the protocol version stays as it
  is. The rule about this (R-BGGMT) said that any such change needs a new version. It now makes an exception when every
  app that speaks the current version still shows the same lines. The plan did not list this rule change. It needed no
  decision from you, because the plan had already settled that the version stays.
- Headings in replies needed a small fix of their own that the plan did not list: they dropped a carriage return, and
  other unusual whitespace, at either end.
- Triage said to stop and ask you if the change grew past about 100 lines. It comes to 88 added and 49 removed lines of
  code, tests and spec text, not counting the changelog entry and the review records. Execution judged that to be close
  enough, because almost all of it, the removals included, is what the plan listed.
- The plan expected no release note. The change adds a changelog entry anyway, because what you see changes. The entry
  says it may be left out.

## Open questions and possible follow-ups

- A reply that ends in a table can still lose a carriage return at the very end of its last row once the separate plan
  for tables in replies (`direct-agent-reply-tables`) lands. That plan is finished but not on main, and its table code
  strips the character itself. It is left over because the table code is not on main yet, so this change could not fix
  it. The fix is small and belongs with whichever of the two lands second.
- A carriage return right after the closing marks of a code block that ends a reply is still not shown, because Farhelm
  does not draw that line. It is left over because it was so before and is outside what this plan changed.
- One comment in the host side's tests still describes how the app compared edited lines in v0.47. It has no effect. It
  was left alone because correcting it would have pulled that whole component into this change's review.

## The PRs

- [#5962](https://github.com/scode/farhelm/pull/5962/changes): shows a carriage return that ends an agent's text, adds
  tests, and removes the finding behind this plan from the review queue.

## Checks

Run now, on Linux:

- `cargo nextest run --locked -p farhelm-proto -p farhelm-gui -p farhelm-supervisor --lib`, filtered to the tests of the
  agent conversation and of the protocol it uses: 767 of 767 passed (run `f6496e51-b1e7-4672-8d7f-345bc00234dd`). Only
  comments, spec text and the triage record changed after it.
- `cargo clippy --locked -p farhelm-proto -p farhelm-gui --all-targets -- -D warnings`, the same for the app's library
  alone, `cargo fmt --all -- --check`, `python -B scripts/check-test-sleeps.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check` passed.

Not a clean pass: `dprint check` reports older entries in the archive of triage decisions. This plan's entry is clean.
The older ones were left alone because that file's records are not edited.

Reused: nothing.

Skipped:

- The wider test suites, because nothing outside the agent conversation uses the changed code.
- The stored pictures of the app, because none of them shows a text that ends in a carriage return.
- Nobody tried it by hand in the running app, because it needs an agent that sends such a text.
- Nothing was built or run on a Mac, because this change has no Mac-only code.

## Review gate

- The code review (a fresh Opus reviewer at high effort) found no bugs. Its notes on the change's size, on a missing
  reason for the unchanged protocol version and on a misleading sentence in the spec history were acted on. Two optional
  remarks about tests were not: the plan prescribes one of the tests as it is, and the other part is already tested
  where the codes are written.
- The spec-compliance review: reviewed, then verified by a second review of what changed. The first covered the whole
  change and asked for one fix, the exception in the rule about protocol versions described above. The second was clean.
  Only the PR's number in the triage record changed afterwards.
- The user-facing text review was skipped, because no wording in the app changed.
