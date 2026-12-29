# Quit shows only the ID when a draft starts after the session row is filtered out

Reviewed commit: 84a6586308b4a95c7b9f065e3c1604647d385578

## TLDR

If you return to a recently used chat before its filtered row comes back and start typing, Quit can omit both the title
and host it already knew. The warning still names the full ID.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review messages/l5 at `crates/gui/farhelm-gui/src/drafts.rs:1165`.

Under crates/gui/farhelm-gui/src, drafts.rs:1144-1166 records names on removal but immediately calls forget_unused_label
at :1211-1226 when there was no input, launch copy, upload or queue. session_pane/tests.rs:10136-10184 shows a live
recent chat returning before its row and remaining selected on a cut. session_pane/unavailable.rs:137-145 and
session_pane.rs:854-864 leave it editable. A new draft at direct_agent/view.rs:6715-6727 and drafts.rs:897-905 cannot
restore the label. drafts.rs:1368-1397 counts that draft, but desktop/quit.rs:96-115,182-190 gets no label even with a
current host registry. Compare Quit in the interval before the push at session_pane/tests.rs:10166 or during the
selected cut at :10176-10184 with CONTRACT/attachments.md:91-94 R-WP6AH. Retain the last exit label while a view can
still receive edits without a listed row, discarding it on removal proof or reset. Additional source verification
removes any need for a timing race. crates/farhelm-helm/src/ui_channel.rs:740-759 emits selected_cut when the selected
host's list is capped. With a status filter active as in session_pane/tests.rs:10151-10184, session.rs:321-326,368-381
treats this as incomplete. The retained editor has no lock on an open chat without Replace
(direct_agent/view.rs:4899-4911). Type after that cut, or clear an existing draft and type again.
desktop/tests.rs:2320-2324 asserts the name is dropped after clearing, but never creates a new draft before the listing
returns. The prior title and host were known in both cases.

Reviewer priority — other, missing identification in a warning with the ID intact. Confidence: confirmed by source.

Possible overlap — store/CONTRACT.md:315-326 R-H800G permits keeping the last known title and host name for Quit. No
rule accepting this omission found.
