# A successful upload can disappear when setup fails before it finishes

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

A file can finish uploading after setup fails without showing where it went.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r35`, log line 94, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1977-1987,1996-2011,2850,2899`

TLDR A file dropped while the agent starts can finish uploading after the editor disappears. The session keeps the file
and puts it on the next draft, but shows neither its chip nor a completion notice while the failed session stays open.

Details in crates/gui/farhelm-gui/src/direct_agent/view.rs:1996-2011 live startup admits a file.
../terminal/attachments.rs:691-737,754-767 awaits the upload independently and clears busy on success, emitting Uploaded
without a strip line. view.rs:681,1977-1987,1778-1788 saves the chip without checking closure. The new Failed and
SessionLost branches at :1338-1339 hide the editor before the removable chips at :2850,2899. Parent
002ce5d86db1965e902ad4f68eaa96cd4bb50438:2617 only hid for inert or exited.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61
view.rs:709-712,1388-1396,1876-1887,2099-2109,2118-2138,2970-2974,3021-3042,3621-3630 still do so.
CONTRACT/attachments.md R-FSQB0:190-194 says “the chip appears when it completes”, R-EDBS2:53 “an attachment must never
disappear silently”. GUI INTERNALS.md R-1S9PD:390-393 explains why a new offer on a closed pane is refused, but an
already accepted offer is not covered. Keep completed chips visible/removable with the closed line, or disclose where
the file landed and whether it remains in the draft.

Check tests.rs:3163-3186 with the drop before failure and the transfer answer after.

Bucket other. Confirmed source only for the success callback racing setup failure, no claim of automatic prompt
delivery, unrequested upload or file loss.

possible_cover none. proposed_drop false.
