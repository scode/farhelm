# After a bulk action, sessions that failed lose their marks and nothing says how many failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks fifteen sessions on three hosts and presses Stop. One host has dropped off the network, so its five Stops
fail. When the last answer arrives, the marked bar disappears and all marks are gone, which looks like success.

The five failures are shown only on their own rows, which may be scrolled out of view or inside a collapsed group.
Nothing says that there are five. Several of the messages say to try again, but the selection to try again with is gone,
so the user has to find and mark the five sessions once more.

## Details

`finish_batch` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1349-1362`) removes the marks of every session in the
batch, including those that were refused, failed, or were never started because they were busy. `run_batch` (lines
1170-1215) adds a session to the batch before it checks whether the session is busy. Sessions left out before the batch
starts keep their marks, so two rows with similar "not started" lines can behave differently.

Tests that pin this: `a_refused_row_keeps_its_line_and_its_siblings_go_on` (`bulk_tests.rs:253`) and
`a_busy_sibling_withholds_only_its_host` (`bulk_environment_tests.rs:627`).

How to verify: mark two sessions, have the first Stop refused, and look at the marks when the batch ends.

Fix: clear only the marks of sessions that succeeded. The bar then stays and reads "5 marked", which gives both the
count and the selection for a retry.

Possible cover: R-Q4DVY says that a finished batch clears its own targets, "including when some rows failed or were
refused". `spec-lore/HISTORY.md` records on 2026-12-20 that the maintainer confirmed this: "Admitted failures clear
marks like successes. Skipped rows stay marked." Neither gives a reason, so this is recorded. If the reason is known,
triage can reject the item and write that reason into the rule. A count of failures would not conflict with the rule.

Suggested bucket: other. It costs repeated work, and each failure is reported on its row. One of the two reviewers who
found it suggested high, because a common partial failure looks like success. Confidence: confirmed from source and
tests.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
