# Failed New and Clone requests retain one unreachable failure per attempt until reset

Reviewed commit: 06452fca3f8465d7b8ee5b34f042f150164aaccd

## TLDR

Repeated refusals and permission questions steadily add memory even after closing the form.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `menus-1/l5` at `crates/gui/farhelm-gui/src/launcher/launch.rs:910`.

Commit `06452fca3f8465d7b8ee5b34f042f150164aaccd` (pre-existing retention, now entirely redundant).

Source only under crates/gui/farhelm-gui/src. launcher/launch.rs:496 uses operations.rs:498's fresh launch key.
operations.rs:1201-1215 inserts a failure including for permission questions. The documented removal paths at :1221-1224
are reuse, forget or reset. launcher/launch.rs:873-877 forgets only session-key questions, while :910-921 keeps ordinary
refusal words on the form with no key for future removal. :1155-1165 similarly records failed environment runs. Forget
single-use keys once their result is owned by the form, including when showing a question. Preserve session-key results
used by rows.

Suggested bucket: other, small per failure.

Confidence: confirmed by source.

Possible cover: none.

Proposed drop: none.
