# A 'checkout was not archived' notice is lost when the window's connection to the helm resets

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When Farhelm deletes a session but cannot move its checkout to the trash, the session list names the folder left behind.
If the window's connection to the helm is reset before the user reads that, the message is gone, and the app shows the
folder's location nowhere else.

## Details

Bucket: `high`. No file is deleted, so nothing is lost but the pointer to the folder. The bucket is that of the finding
this file was narrowed from; `other` is defensible.

This is what remains of a wider finding. That later Deletes and a sandbox's "stays" count replaced an unread notice is
fixed by `plans/queue/deletes-finish-or-say-why.md`, for Replace too, since it publishes to the same band. The decision
and the original assessment are in `TRIAGE_OUTCOMES_ARCHIVE.md` under this file's name.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9, from reading the source only.

The band belongs to the window's current connection to the helm. When that connection is reset, the window starts with
no band (module docs of `crates/gui/farhelm-gui/src/session_list/delete_notice.rs`, pinned by
`the_band_survives_switching_sessions_and_a_reset_drops_it` in `delete_notice_tests.rs`). A notice that arrived in time
is kept nowhere else, because `retain_late_checkout_notice` (`crates/farhelm-helm/src/sessions.rs`) saves only the
notices of a late reply. A user who was away from the screen during a short disconnect, or an update of the helm,
therefore never learns which folders were left.

Several notices at once is the likely case, because the cause usually belongs to the host: a full or read-only trash
folder, a permission problem, or a file system that records no creation time for folders (R-WW17C). Every checkout
deleted in that batch is then left behind.

Coverage: the detail of R-74JV4 (`CONTRACT/sessions-delete.md`), as approved for that plan, says that the notice stays
until the user dismisses it "or the window's session with its helm is reset". The plan did not build saving the band. So
the rule allows this today, and a fix changes the rule. It was queued after that approval, with the new argument about
several folders at once.

Possible fix: put every such notice in the notices bell as well, as a late one is.
