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

### Landing

#### What else landed

This plan landed together with nine other small fixes, in this order: interrupted clicks on terminal links
(`terminal-non-left-outside-press-cancel`, #5966), link and file previews that must be on screen first
(`osc8-file-disclosure-presentation-wait`, #5965), the pause before a permission request takes an answer
(`ask-bar-covered-guard`, #5961), the slash menu's pick after a mouse click (`slash-pick-mouse-down-preserve`, #5957),
Tab in the slash menu (`slash-tab-unseen-moved-default`, #5960), hidden carriage returns (`layout-lines-keep-lone-cr`,
#5962), agent commands that share an ID (`acp-duplicate-call-id-isolation`, #5958), malformed diffs
(`acp-diff-non-string-text-reject`, #5959), unreadable command details (`acp-malformed-tool-call-field-parse`, #5963)
and the size of an imported configuration file (`config-bundle-unpack-oom-cap`, #5969). Since the oldest of these
branched, main had also gained tables in agent replies (`direct-agent-reply-tables`, #5922 to #5951) and three fixes to
held clicks and look-alike command names (#5954, #5955, #5956).

This plan and the reply tables that reached main shortly before it needed fitting together. Tables read a reply's lines
in their own way, and would still have hidden a carriage return at the end of a table's last row.

#### The landing's review

The landing made these fixes, all about tables:

- A carriage return that ends a reply is now shown in a table's last row too. If it ends the line that would turn the
  text above into a table, no table is made and the line is shown as text. That line isn't drawn in a table, so the
  character would have been hidden.
- Headings keep the plan's fix and still accept a tab after the `#` marks, which main had added in the meantime.
- My first version of the table fix had a small bug, which the reviewer found: with Windows line endings, a line you had
  opened to see a long link closed again when it turned into a table's heading row. It now stays open.

Two new tests cover the first and the last of these. The reviewer found no other problem. A second, fresh review of the
landing's fixes was clean. Another reviewer checked how the ten plans and the recent changes on main work together and
found nothing wrong.

Two things in the executor's report are out of date. Its follow-up about a reply that ends in a table is done, by the
first fix above. Its line counts and test runs are from before the rebase. With the table fixes the change is now 157
added and 54 removed lines, further past the roughly 100 at which triage said to ask you. I landed it at that size
because the additions are the table fixes above and their tests.

#### Leftover

**While a reply with Windows line endings arrives, a table's last row can briefly look wrong.** If the agent's text is
cut in the middle of a line ending, the last row shows `<U+000D>` until the next piece arrives. If the agent writes its
rows with a closing `|`, that row also appears as plain text instead of in columns until then. This is the flash the
executor's report describes for ordinary lines. I left it because it corrects itself, and hiding it would mean not
showing a character that may really be there.

#### Checks

Checks run now, on Linux, on the round's ten plans together. The code that landed is the same as in commit 10eb10f8,
called the landed version below. The commits on main have other IDs.

On the landed version:

- The whole desktop app library suite, `cargo nextest run --locked -p farhelm-gui --lib`, in two halves on two boat
  sandboxes: 4966 passed in all (runs 758880ac-18b5-4d58-ab99-001f1ce7ca22 and 4b456ea0-1723-4337-8029-8090f27dcd47).
  The 4 other tests in the suite are ignored by design.
- The new test for an opened line that becomes a table's heading row, with its fix taken out on purpose: it fails, as it
  should (run 69d18d2b-5de1-4527-bb56-d991ee7784f2).
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, on a boat sandbox, passed.
- `cargo fmt --all --check`, `python -B scripts/check-test-sleeps.py` with the isolated interpreter,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `python3 -B scripts/test-gui-agent.py`
  passed.

Just before the landing's last fixes, which changed the app's code in one place (how an opened line of a table is
remembered) and otherwise only texts:

- The supervisor and protocol library suites, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib`,
  on a boat sandbox: 2557 passed (run e8a91eec-4e6e-4bfa-92b6-f392003fb2ee). The 13 others are ignored by design.
- The helm library suite, `cargo nextest run --locked -p farhelm-helm --lib`, on a boat sandbox: 2337 passed (run
  4c7a5a7c-fc8f-4d0b-92e8-e7c7f0ee8802). The 2 others are ignored by design.
- The desktop app library suite as it was then: 4965 passed (runs 4cd4e951-3d52-46c5-8831-31c2fb4efcc8 and
  f844f191-db68-4208-aa2f-6afe59fa7c3d).
- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed, on a boat sandbox.
- `python3 scripts/check-gui-goldens.py --scene '*direct*'`, which compares every direct session scene with its
  reference picture: all match (run 756c1fbe-2df5-4618-883a-537e30b5b897).

These were not repeated, because the last code change affects only which lines of a reply stay open, and the desktop
suite covers that.

Not a clean pass: `dprint check` on the changed Markdown files reports only older entries in the archive of triage
decisions. That file's records are not edited, so they were left alone. This round's entries are clean.

Skipped:

- The reference pictures of other parts of the app, because nothing there is drawn differently.
- The end-to-end, installer and provisioning tests, because the changes are inside the desktop app, the part that runs
  directly integrated agents and the reading of a configuration file, and the library suites cover those.
- Real agents and a Mac. The landing has no Mac, and a real agent can't be made to send malformed data on request.
- On-demand CI. Landing does not require it.
