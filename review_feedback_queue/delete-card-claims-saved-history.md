# An agent's Delete card says the session's saved history goes, but the agent's conversation stays

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to delete a finished session. The card is headed "Delete a session and its saved history". One user denies
it to keep a conversation they may want to resume, although Delete would not have touched it. Another allows it,
believing that a sensitive conversation is now gone from the machine, although the agent's own file is still there.
Deleting the session from the app uses other words and never mentions history.

## Details

Bucket: `other`. Misleading words on one card, with no loss caused by them.

The heading is at `crates/gui/farhelm-gui/src/approvals/model.rs:254` and also names the request in the waiting list.
The cleanup after a delete (`crates/farhelm-supervisor/src/service/teardown.rs:1125-1165`) removes the session's row,
its uploaded attachments, its hook trace and its waiting reports. Searching the supervisor's file removals found none
that targets an agent's conversation file. Two cases differ: deleting the last session of a sandbox or container removes
all its files, and Farhelm's own copy of a built-in chat goes with its session.

A fix uses the words of the app's own Delete question, or says what is removed and that the agent's own conversation
files stay on an ordinary host.

Confidence: likely. The words and the cleanup are confirmed from source. That nothing else removes the conversation
rests on a search and not on a full trace.

Coverage: `R-K3WPG` says that Delete removes the session and its stored state, which does not support "saved history".
`agent-delete-card-omits-checkout-trash.md` changes the same card.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
