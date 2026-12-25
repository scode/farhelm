# The bell's announcement entry does not say what it is about, and once read has no way back to it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The bell lights up with "New announcement" and a button, without saying which announcement. The user opens it, reads it
and closes it. Later they want its link again and return to the bell, where they found it. The entry now reads "New
announcement" and under it "Resolved", with no text, title or button. Nothing points to Announcements in the Help menu,
where past ones are kept.

## Details

`announcement_entry` (`crates/gui/farhelm-gui/src/rail_notices.rs:818`) draws a fixed heading (831), "Resolved" once
resolved (836), and the Open Announcements button only while unresolved. `NoticeContent::NewAnnouncement` carries no
title. `resolve_new_announcement_notice` (`crates/farhelm-helm/src/notices.rs`, about 204) marks the notice resolved
when the last pending announcement has been shown. The entry stays until Clear resolved.

"Resolved" fits a problem that ended, which is what the panel's other entries report. Here it means that the message was
read.

Fix: once read, either remove the entry, or say "Announcement read" and keep a button that opens the past announcements.
Showing the newest title would help before opening too.

Confidence: confirmed from source, not run. Suggested bucket: `other`: a small confusion, easily solved by anyone who
finds the Help menu's item.

Possible cover: R-7QMGA and R-V68AV (`CONTRACT/notifications-notices.md`) specify the notice's name and when it
resolves, and give no reason for the missing title or the missing way back.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
