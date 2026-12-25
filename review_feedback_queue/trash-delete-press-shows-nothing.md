# Pressing Delete on a trash row shows no progress until the host answers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Delete on a trashed checkout on a slow SSH host. The row keeps its label and only dims. The Delete
buttons of all other hosts dim too, and their hover help still describes the action as if it could be used. If the link
has stalled this lasts 20 seconds. The user cannot tell whether the press counted or why the other hosts are blocked.

## Details

While a trash delete is out, `delete_in_flight` makes the actions of all hosts unavailable
(`crates/gui/farhelm-gui/src/trash.rs:415-420` and the dialog's render). A row says that it is being removed only once
the reply has set `removing` (`accepted_cleanup`, `trash/listing.rs:292-315`; `trash/dialog.rs:1026-1045`). The snapshot
knows which host is being asked (`trash.rs:422-429`), but the card does not say so.

A fix marks the rows named in the request as "Deleting" at once, and says on the held buttons that another trash delete
is running. Deletes on other hosts could also stay available, since a bulk delete runs hosts independently.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is short on most hosts.

Possible cover: `R-1BFZ9` says that Trash prevents overlapping deletes. It does not cover the missing feedback.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
