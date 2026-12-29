# An acknowledged /clear can leave the picked command in the editor when metadata wins the race

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

A Tab-completed clear that restores permissions can stay in the editor after it succeeds, ready to be run again.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l6 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:4321`.

Verified l6. crates/gui/farhelm-gui/src/direct_agent/view.rs:7655-7667 stores a Picked row and 7224-7225 captures the
draft. crates/farhelm-supervisor/src/direct_agent/runtime.rs:5329-5332,2361-2375 publishes a new revision on admission.
The stream can reach the same viewer before the HTTP receipt (crates/farhelm-helm/src/sessions.rs:3562-3570).
slash.rs:1815-1828 and view.rs:4313-4324 turn the obsolete pick into Typed. crates/gui/farhelm-gui/src/drafts.rs:467-475
includes kind in equality. Thus view.rs:7323-7340 skips consumption despite no user edit. A snapshot only retires the
wait at 4376. Track user edit identity separately from invalidating the offered action, retaining the viewer check.
Check a Tab pick followed by pending metadata then the matching receipt before a snapshot. tests/slash_menu.rs:1142-1156
stops at dispatch.

Reviewer priority — other, extra draft cleanup. Confidence: confirmed by source inspection only.

Possible overlap — R-QHC43 requires consuming the unchanged draft on acknowledgment. No reconnect needed.
