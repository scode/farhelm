# A log file that is still being written cannot be attached

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A server on the user's computer keeps writing `server.log`. They drop it on a session on a remote host so that the agent
can read it. The upload runs almost to the end and then fails, because "the file changed size while it was being read".
Trying again gives the same result, since the log keeps growing. Nothing suggests attaching a copy, which would work.

## Details

`FileBody` declares the size that the file had when it was opened. Before it hands over the last chunk, `next_chunk`
(`crates/farhelm-helm-client/src/transfers.rs:941`) checks whether more bytes can be read and, if so, fails the whole
upload (`:955`, `changed_size`, `:966`). `failure_line` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:1204`)
shows the reason. A small file or a fast link usually gets through before the file grows.

The strictness has a reason: the helm stores a file only when the declared length has arrived, so a changed file must
never look complete. For a file that only grew, sending the declared number of bytes would meet that length and give the
log as it was at the drop. A file that shrank must still fail. Configuration bundles use the same code and should keep
the strict check.

Fix: allow growth for attachments, or say that the file is still being written and that attaching a copy works. To
verify, append to a file while it uploads; `a_file_that_changes_size_never_completes_its_declared_body` pins the
refusal.

Confidence: confirmed from source. Suggested bucket: `other`; the failure is visible and a copy gets round it.

Possible cover: none found. R-8QVF2 says that partial files are never published, which concerns an upload that was cut
off.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
