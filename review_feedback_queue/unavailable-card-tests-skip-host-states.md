# The unavailable card's word tests skip several host states they claim to cover

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The tests that are supposed to pin what the unreachable-host card tells the user leave out several causes, one of which
shows a wrong sentence today (a standalone host being deleted).

## Details

Bucket: `other`. A test gap; the wrong sentence it would catch is its own finding.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs:914`.

The module docs (crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs:3-4) promise 'the card's words for every
way a host can be out of reach', and the test's doc (906-912) lists its cases 'each with its heading, explanation and
diagnostics'. the_cards_words_name_the_cause_the_remedy_and_the_evidence has no IdentityMismatch, OwnedElsewhere,
IdentityUnverified, Retired or Deleting case; the skew and duplicate cases bind the diagnostics to `_` (lines 957 and
965), the connecting case checks only the diagnostics (943) and the suspending case only the explanation (1000). All
these states share one or-pattern in notice() (crates/gui/farhelm-gui/src/session_pane/unavailable.rs:283-301), so
moving one to another arm, or losing the evidence line for skew or duplicate, fails nothing here. The host phase tests
cover phase::evidence on its own, not that the card uses it.

Fix: a table over every HostStateView variant asserting all three lines.

Confidence: confirmed by reading this file; it was not checked whether
crates/gui/farhelm-gui/src/session_pane/environment_tests.rs covers some of these through the drawn card, and it covers
session-owned environments, not ordinary hosts.
