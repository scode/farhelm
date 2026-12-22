### What this was about

Settings has a switch called "Skip session confirmations". With it on, Stop, Delete, Replace, Restart and closing a
terminal tab happen on the first click. The help under the switch lists what still asks.

That help said "Deleting a session with open terminal tabs ... still asks to confirm". This is only true when you delete
one session on its own. If you mark several sessions and delete them together, Farhelm follows the switch and doesn't
ask about open tabs. Someone who trusted the help could lose running terminals to one click.

The help used to say "a single session". The rewrite of the app's wording in
[#5669](https://github.com/scode/farhelm/pull/5669/changes) dropped the word "single", and the wrong text is in the
0.48.0 release candidates (rc.1 to rc.9) but in no stable release. Triage recorded this as a plain fix without asking
you, because the written rule already says "a single session": put the word back and add a test for it.

The help now says "Deleting a single session with open terminal tabs, or any sandbox or container session, still asks to
confirm." What Farhelm asks about did not change.

### Things you should know

- There is no new changelog entry. The wrong wording never reached a stable release, so the existing unreleased entry
  for the wording rewrite got a paragraph of context instead.
- The Settings page on the docs website has the same mistake. Plans don't edit docs pages, so a short note for the next
  docs refresh points at it. "Stop, restart, and resume" already has it right.
- The two reference pictures of Settings, Sessions (dark and light) were updated, because they show this help. No other
  picture changed.

### Open questions and possible follow-ups

- Marking exactly one session and pressing Delete in the bar for marked sessions counts as a bulk Delete. With the
  switch on, it doesn't ask about open tabs, although a reader could take "a single session" to cover it. This was so
  before this plan and matches the written rule (R-PAD9D). It was left alone because it needs a product decision: either
  the help adds something like "Deleting marked sessions doesn't ask about open tabs", or Delete on a single marked
  session starts asking. I'd add the sentence: it is the smaller change and keeps the behavior the written rule
  describes.
- The help says deleting any container session asks, but a "Retired container" session (left from Farhelm's earlier
  container support; Delete is the only action it still offers) is deleted without a question when the switch is on and
  it has no open tabs. This was so before this plan. It was left alone because the written rules don't count a retired
  session as a container session, and it is outside the one-word fix.
- The wording review proposed a smoother version of the whole paragraph. It was left out because triage settled on
  putting one word back, and the proposal changes style, not meaning. I'd leave the text as it is unless you prefer the
  new version.

  Now: "Stop, delete, replace, restart, and close terminal tabs on the first click. Deleting a single session with open
  terminal tabs, or any sandbox or container session, still asks to confirm. Stop and suspend skips only the warning
  about open tabs. Farhelm still asks before suspending if work may be active or sessions will be skipped. Other prompts
  (YOLO mode, hosts, trash, and config imports) aren't affected."

  Proposed: "Stop, delete, replace, or restart sessions and close terminal tabs on the first click. Farhelm still asks
  before deleting a single session with open terminal tabs, or any sandbox or container session. For Stop and suspend,
  this skips only the open-tabs warning. Farhelm still asks before suspending if work may be active or some marked
  sessions can't be suspended. Other prompts (YOLO mode, hosts, trash, and config imports) aren't affected."

### PRs

- [#5943](https://github.com/scode/farhelm/pull/5943/changes): the help says "a single session" again, with a test. It
  also updates the two pictures, removes the review finding from the queue and archives its triage record.

### Checks

- Run: the 29 tests for Settings' export, import and search and for the wording about sandboxes and containers, passing
  (recorder run `a5f030ce-8bcc-4ffa-8e06-486b5e21fb75`). They include the extended help test. The command was
  `cargo nextest run -p farhelm-gui --lib --locked`, filtered to those areas.
- Run: the help test on the old wording. It fails as it should (recorder run `a7bd5225-d59e-43d0-a879-5893a878c7d0`).
- Run: every reference picture of the desktop app, rendered again with `scripts/check-gui-goldens.py --update` (recorder
  run `46f5df51-c20c-479a-b17a-db920a6e4d0c`). Only the two named above differ, and only in the lines of this help.
- Run, all passing: `cargo fmt --check -p farhelm-gui`,
  `cargo clippy -p farhelm-gui --all-targets --locked -- -D warnings`, `scripts/check-test-sleeps.py`,
  `releasing/check-changelog.py format`, `scripts/spec-for check`, `scripts/check-agents-md.py` and
  `scripts/todo-picker.py check`.
- Run: `dprint check`. It reports only older entries in the triage archive, which it also reports without this change.
- The tests and pictures ran before two last edits: the rule declaration described below and the pull request link in
  the triage record. They still count, because neither edit touches code.
- Skipped: the rest of the desktop app's tests and the helm, supervisor, browser and installer tests, because only one
  sentence of help changed.

### Review gate

- Code review (opus, high): no defect. It raised two of the follow-ups above: one marked session, and retired container
  sessions.
- Spec-compliance review: one finding, fixed, and a follow-up review of the fix was clean. The help itself was correct,
  but the Settings code did not declare that it depends on the rule about deleting a session with open tabs (R-PAD9D). A
  later change to that rule would not have pointed anyone at this help. The declaration was added.
- User-facing text review (Gemini 4 Neon, high): it kept "a single session" and proposed restyling the rest of the
  paragraph. Nothing was applied; see the follow-ups above.
