# Dictation test misses the automatically opened form where the editor still has focus

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

The dictation test could pass if voice input became available under a question that opened automatically.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l31` at `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1434`.

crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1417-1435 promises dictation cannot start while the form is
open. Its only focus check follows Answer. view/question_dock.rs:1147-1156,720-737 therefore engages the form.
view.rs:2521-2527 returns no composer for that state, so even deleting !self.dock_open() at :5677 leaves the assertion
passing. The guard matters when opening takes no focus (CONTRACT/direct-agents.md:535, tests/questions.rs:425-430). Keep
the upload assertions and check voice_focused there too, with the composer still focused. voice/controller.rs:209-210
uses that predicate.

Suggested bucket: other, missing regression coverage.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
