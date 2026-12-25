# An edit in two distant places is shown and approved as a rewrite of everything between

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent adds an import at the top of a 400-line file and changes one call near the bottom, in one edit. The approval
lists about 400 red lines followed by about 400 green ones, nearly all identical, with no line numbers and no mark on
what differs. You either allow it blind or give up. Later the conversation says `+400 -400`, as if the agent had
rewritten the file. In a large file such an edit may not reach you at all: Farhelm cancels the request because it holds
too much text.

## Details

`changed_region` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2546-2555`) removes only the lines the old and
new text share at the start and at the end. Everything between is drawn as removed and then as added. The row's count
(`diff_counts`, 2576), the drawer (`body_lines`, 2591) and the approval (`detail_rows`, 2638) all use it. For five lines
of which the first and last change, it gives `+5 -5` where a line diff says `+2 -2`.

An approval request is reduced the same way on the host (`diff_as_drawn` in `crates/farhelm-proto/src/direct_agent.rs`),
and the requests waiting on the user may hold at most 256 KiB (`MAX_PENDING_PERMISSION_BYTES`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:196`). Two small changes far apart in a file of about 130 KB or more,
sent as whole-file texts, therefore cancel the request. The warning says only that the agent asked "with more text than
Farhelm holds for the requests waiting on the user". It names neither the file nor the edit.

Fix: compute a real line diff, on the host for requests and in the app for the rest, and draw the changed hunks with the
unchanged lines left out. For requests this changes the reduction and needs a protocol bump, as R-BGGMT explains.

Suggested bucket: `high`. Approving edits and reading what changed is a core, repeated task, and what is shown is wrong.
A blind approval was considered for `highest`; the changed lines are all present, so nothing is hidden. Confidence:
confirmed for the drawing, the counts and the bound. The unverified premise is how often Antigravity puts several
changes into one old and new text; a test's comment says agents commonly send the whole file.

Possible cover: R-BGGMT specifies the lines "between the lines its old and new text share at the start and at the end".
It explains why more context needs a protocol bump and does not accept wrong counts. The settled outcome
`cut-diff-shows-untouched-lines-changed.md` (`TRIAGE_OUTCOMES_ARCHIVE.md`) was about texts cut before they are compared,
and its fix keeps this region.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.

`diff_common_lines` (`crates/farhelm-proto/src/direct_agent.rs:1359-1368`) calls itself a cheap stand-in for a real
diff. A mark should show where unchanged lines are left out, and a request must never show less than what changes. The
host already sends the whole changed span, so a desktop that finds the edits inside it may need nothing new, but the
terms of R-BGGMT on versions have to be checked. A comment at `crates/farhelm-supervisor/src/direct_agent/acp.rs:6180`
also says that agents commonly send whole files. An agent that sends each place as a part of its own is not affected.
