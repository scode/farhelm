# A notice that names a left-behind folder gives no way to copy its path

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After deleting a session, the bell says that its checkout was not archived and where on the host the folder still is.
The user wants to go there over SSH, but the text cannot be selected and there is no copy button, so they retype a long
path by hand.

## Details

`detail_entry` (`crates/gui/farhelm-gui/src/rail_notices.rs:660-682`) draws the text as a plain element and offers no
control. The band above the session list (`session_list/delete_notice.rs`) shows the same kind of path the same way.

A fix adds a Copy path button to both. In the panel this also gives the entry a place for keyboard focus.

Confidence: confirmed from source.

Suggested bucket: `other`. The path is readable and can be typed.

Possible cover: `R-BBMQG` specifies that the path is shown. The related problem that a keyboard user cannot scroll to
such an entry is recorded in `notifications-panel-not-keyboard-scrollable.md`.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
