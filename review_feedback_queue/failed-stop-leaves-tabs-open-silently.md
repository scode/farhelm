# A Stop that fails at the agent leaves the terminal tabs running and does not say so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user finishing for the day confirms "Stop the agent and close 2 terminal tabs?". On a slow host Farhelm cannot confirm
that everything the agent started is gone. The error says something about the agent's processes. The dev server and the
watcher in the two tabs keep running, and nothing says that Farhelm did not try to close them.

## Details

Bucket: `other`. It needs a cleanup failure, and pressing Stop again offers to close the tabs.

In the Stop handler (`crates/farhelm-supervisor/src/service/handlers.rs`), line 1258 closes the tabs only when there was
no error. A failed sweep after an agent that had already ended returns before that, at 1246, although there the question
may have asked only about the tabs. `close_tabs_for_stop` (`service/core.rs`) itself goes on past a tab that fails.

Fix: close the tabs also when the agent's cleanup is unconfirmed, and report both. At the least add "The session's 2
terminal tabs were not closed." `cleanup-failures-speak-in-internals.md` is about the words of the same error.

Rules: R-PHXYW (`CONTRACT/sessions-lifecycle.md`) keeps one stuck tab from blocking the others. R-A2RY0 requires a
visible failure. Neither covers this.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
