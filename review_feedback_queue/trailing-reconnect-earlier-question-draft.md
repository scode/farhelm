# Restoring an earlier wait on reconnect discards the draft for an unchanged later question

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Reconnecting can erase a draft for a question still waiting unchanged when an earlier question comes back ahead of it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l14` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:3312`.

Start with two checkpointed waits A and B. crates/farhelm-supervisor/src/direct_agent/acp.rs:4521-4525 removes A on
response. runtime.rs:1595-1601,3590-3596,4172-4199,3877-3890 publishes the resolution before checkpoint acceptance when
there is no clear or queue removal. The GUI can already edit B
(crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1090-1118). A lost host connection before acceptance
restores A then B (supervisor CONTRACT.md:1062-1072 R-650Q4, acp.rs:5893-5898). Even if B is unchanged, GUI
view.rs:3311-3312 and view/question_dock.rs:391-418 compare only A and discard B. ../drafts.rs:485-503 stores only one
form per session. Check recovery with B edited before the replacement snapshot, then settle A. Retain drafts for
matching questions anywhere in the queue until settled, per INTERNALS.md:1227-1230 and
CONTRACT/direct-agents.md:555-558.

Suggested bucket: other, rare loss of transient form input.

Confidence: confirmed from source for this ordering, which needs enough time to edit B before recovery.

Possible cover: R-650Q4 permits losing A's uncheckpointed response, not B's local draft. Unlike questions-2/l7 no ID
changes or new requests needed.

Proposed drop: none
