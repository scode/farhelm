# A failed upload to a host names a temporary file on the user's own computer

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The remote disk is full during setup. The message reads 'transferring /var/folders/.../.tmpXXXX to the host: ... No
space left on device'. The only path in it is a meaningless file on the user's own computer, so they may check the wrong
disk. If the network stops instead, it reads 'the payload transfer stalled', which does not mention the connection or
the minute without progress. A command that hits its time limit says only 'the host command timed out', without saying
which.

## Details

`remote_put` (`crates/farhelm-helm/src/provisioning/backend.rs`, about 1853 to 1856) names the staged local file. The
stall text is in `capture_transfer_child` (2571 and 2597). `capture_child_with_status` (about 2436) returns 'the host
command timed out', and `require_shell_within` (about 1257) passes it on without its context. The upload's exit status
is not shown when the host printed nothing.

Verify: read those lines. Fix: name the destination on the host and what is being copied, say that the host stopped
receiving data for 60 seconds and to check the connection, and keep the caller's context on a timeout.

Suggested bucket: `other`, because the cause is often in the message, only hard to see.

Confidence: Confirmed from source.

Possible cover: R-0GZCQ asks for concrete, actionable errors. `helm-errors-quoted-as-host-stderr.md` and its plan change
which failures are labelled as host output and leave these words.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
