# The bulk Delete question lists sessions with cut-off phrases such as "Delete anyway:"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks a running and an ended session and presses Delete. In the question, the running one reads "Still running"
followed by "deleting kills the agent:", and the ended one reads "Delete anyway:". Each ends in a colon with nothing
after it.

The text looks cut off, in the place that should say what will happen. For the ended session it says nothing at all, and
"anyway" refers to a warning that was never shown.

## Details

The single Delete question puts these words before the session's quoted title, so there the colon leads somewhere. The
bulk question reuses them (`Target::frozen_as`, `crates/gui/farhelm-gui/src/session_list/bulk.rs`, about line 344,
calling `delete::consequence`, `crates/gui/farhelm-gui/src/session_list/delete.rs:88-125`), but draws the title first
and these words last (`Rows::render`, about line 1688). `bulk_tests.rs:833-834` and line 1450 pin the strings.

The bulk Stop question has a milder form of the same problem. For a session that has already ended, its row under "Stop
3 sessions?" is itself a question, "Stop this session?".

How to verify: mark one running and one exited session, press Delete, and read the rows.

Fix: give the bulk rows statements of their own, for example "The agent is still running and will be killed." and
"Already ended. Deleting removes the session."

Possible cover: R-MVW5B asks each row to say what the action will do. It does not specify these words.

Suggested bucket: other. This is wording in a common destructive question, and the title still makes the action clear.
Confidence: confirmed from source and the tests' expected text.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
