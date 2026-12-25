# Retry now on a trash cleanup notice shows no sign that it is retrying

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The bell says that a host could not clean up a trashed checkout. The user fixes the permissions and presses Retry now.
The button goes grey, its hover help says "Can't retry right now", and the red failure stays as it was. That reads as a
refusal of the press they just made. Removing a large checkout can take minutes, and if the retry fails again only the
minute in the small "Last failed" line changes.

## Details

`actions_row` (`crates/gui/farhelm-gui/src/rail_notices.rs:952-975`) knows only whether Retry is available, and has one
sentence for every other state: "Can't retry right now", because the host must be connected with no other cleanup
running. `HostSnapshot::entry_target` (`trash/listing.rs:422-438`) also refuses while the request is out, while the host
is being read and while this very checkout is being removed.

The helm keeps the last failure text while a retry is queued (`crates/farhelm-helm/src/notices.rs:498-510`). The Trash
dialog shows "Deleting" for the same checkout (`trash/dialog.rs:1111-1121`), but the notice does not use that flag.

A fix shows "Retrying" in the notice while the request is out or the checkout is being removed, and gives the grey
button the reason that applies.

Confidence: confirmed from source.

Suggested bucket: `other`. The notice is rare and Open Trash shows the progress.

Possible cover: `R-8P5AM` says when Retry now is unavailable and `R-B0B63` that a repeated failure does not alert again.
Neither covers the missing progress.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
