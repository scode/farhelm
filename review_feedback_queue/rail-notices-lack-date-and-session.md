# Notices in the rail's bell do not say when they happened or which session was deleted

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user comes back after a week to an unread notice: "Session deleted on build-box", followed by a sentence about a
checkout left behind or a container that may still be running. An agent had asked for the Delete, or the user's own
Delete timed out. Several sessions were deleted on that machine. The notice gives no session name and no date, and the
session is gone from the list, so the user has to guess from a folder path. Session limit and announcement notices carry
no date either.

## Details

Every notice has `raised_at` (`crates/farhelm-proto/src/notices.rs:45`), but the panel uses it only to sort
(`newest_first`, `crates/gui/farhelm-gui/src/rail_notices.rs:153`). `detail_entry` (line 661), `announcement_entry`
(line 818) and `feedback_notice_entry` (line 907) draw no time. Only the trash cleanup entry shows one, its own last
failure. A late or agent-requested Delete's notice stores the cleanup detail alone, and its title is "Session deleted
on" and the host (lines 731 to 740). `record_late_delete` (`crates/farhelm-helm/src/notices.rs:583`) has the session's
key and saves no title. Session notifications do better: R-ACM8Z has each entry show its age with the full time
available.

Fix: show when each notice was raised, as the session list's notifications do, and store and show the session's title in
the Delete notice.

Suggested bucket: `other`. Confidence: confirmed from source.

Possible cover: R-BBMQG (`CONTRACT/sessions-delete.md`) lists the host and the cleanup details and says nothing about
the session or the time. PR 9 of `plans/queue/deletes-finish-or-say-why.md` adds the session's title to notices of
failed or unconfirmed Deletes, in a field that is absent for a success. The successful Delete's notice and all missing
dates remain.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.

The text of the notice is written by the supervisor (`crates/farhelm-supervisor/src/service/teardown.rs`, about 927),
which names only the path. The title for a successful Delete and the title that the plan `deletes-finish-or-say-why`
adds for a failed one should share one field.
