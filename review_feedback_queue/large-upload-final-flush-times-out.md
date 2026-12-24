# A very large upload can always fail at the end because its final flush to disk gets only 30 seconds

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Dropping a multi-gigabyte file on a session whose host has a slow disk can transfer completely and then report that the
upload could not be confirmed. The file is on the host, but its path is not inserted. Trying again stores another full
copy that stays until the session is deleted.

## Details

Bucket: `other`. The file is on the host and the message is truthful, but the upload cannot succeed and each retry
stores another copy. Files this large are not an expected use.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-EH4TX accepts the leftover file after a disk-stage timeout, not that a healthy but slow
disk hits it. R-2N1JJ and R-DCCV6 accept slowness and broken filesystems, and here a fixed limit turns slowness into a
failure. R-254X4 says that giant uploads are not an expected use, but also that no upload limit is imposed.

Chunks are written without any flush (StagedStream::write_chunk, crates/farhelm-common/src/files.rs:610), so
commit_upload's single publish_no_clobber call (uploads.rs:1219-1223) fsyncs everything still dirty in the page cache
(files.rs:657) before it links. That call is bounded by upload_disk_stage, 30 s (service/core.rs:302, used at
uploads.rs:1224). The constant's own rationale assumes 'a 32 KiB write and an fsync are milliseconds' (core.rs:297-298),
which holds for small files only: fsync time grows with the unflushed part of the file. Past the bound the wait ends
with 'could not confirm publication ... a complete attachment may remain until session deletion, and retrying may create
another copy' (uploads.rs:1263-1266) and the abandoned blocking task still links the file.

Effect depends on dirty bytes at commit: roughly min(file size, what the kernel lets stay dirty) divided by disk write
speed. At 100 MB/s that is about 3 GB or more. The kernel writes back in the background, so a slow network link usually
keeps the backlog small; a fast link or a local-host session with a slow disk is the exposed case.

This contradicts R-61HN9 ('a large file costs time, not memory'; no cap) in effect.

How to verify: use the upload_fs seam to make fsync_file take longer than the bound on a healthy disk and observe the
reply (e2e a_publication_that_outlives_its_bound_frees_the_session already pins the timeout path).

Fix: flush periodically while streaming so the final fsync is small, or scale the publication bound with the declared
size.

Confidence: likely; unverified premise is a real host whose flush exceeds 30 s.

Possible cover: R-EH4TX (CONTRACT/attachments.md) accepts that 'a disk-stage timeout may stop waiting for the final
publication without stopping it'; it accepts the leftover, and does not say a healthy but slow disk should hit the
timeout. R-254X4 says giant uploads are not an expected use, yet 'no new numeric upload limit is imposed'. R-2N1JJ
(CONTRACT/global.md) accepts that work 'may take as long as the host ... makes it take'; that accepts slowness, while
here a fixed limit turns slowness into a failed upload. R-DCCV6 (same file) accepts 'filesystem errors and hangs'; a
flush that is still progressing is neither.
