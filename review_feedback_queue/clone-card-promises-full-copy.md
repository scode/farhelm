# An agent's clone request is titled as a copy of a session, but only its setup is copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has a long conversation in a sandbox and asks an agent to clone it, to try another direction. The card says
"Copy a session into a new sandbox or container" and names the session. The user allows it. The new session has no
conversation and none of the old sandbox's files. It only starts the same agent with the same settings, and the new
sandbox costs money while it runs.

## Details

Bucket: `other`. Nothing is lost in the original session.

The headings are "Start a copy of a session" and "Copy a session into a new sandbox or container"
(`crates/gui/farhelm-gui/src/approvals/model.rs:228-262`). The spec says that a clone copies the stored launch
(`R-P3M2C`), starts a fresh conversation, and never copies a sandbox's disk (`R-PQX7A`). The line about what a new
environment does (`environment_ui.rs:588-598`) covers its creation, cost and deletion only. The app's own Clone is
clearer: "Open the session launcher with these settings (keeps this session running)" (`session_list/menu.rs:194`).

A fix words the headings the same way, such as "Start a new session with the same setup as another session", and adds
that the conversation, and for a sandbox or container the files, are not copied.

Confidence: confirmed from source for the words. That users expect a full copy is a judgment.

Coverage: `R-NEFS8` and `R-PQX7A` specify the behavior and not the card's words.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
