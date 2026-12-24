# Uninstall accepts a service loaded from an unplanned file when that file's path does not resolve

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Before removing Farhelm, uninstall checks that the running service came from the file Farhelm installed. If the service
was loaded from another place that can no longer be looked up, the check is skipped and that service is stopped as if it
were Farhelm's own.

## Details

Bucket: `other`. It needs a service loaded from an unusual place whose path no longer resolves, and the other checks
(recorded identity, no unended sessions, program inside Farhelm's folder) limit what is stopped.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-2/l11`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: It contradicts `R-ESM6M` and, for the Mac, `R-CKS3J`; neither accepts the skip.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2701`

The comparison runs only when fragment.canonical is Some (`service.rs:2701-2712`). `canonical_path` returns empty when
`readlink -f` fails (`crates/farhelm-helm/src/provisioning/backend.rs`, `UNINSTALL_CANONICAL_PATH_SH`); on GNU that
means a missing or unreadable parent folder or a link loop, since a missing last component still resolves. A path with a
newline is refused, not skipped. The skip does not look intended: the comment beside it describes only the comparison,
and the retry after Farhelm removed its own file does not need it, because then the loaded and planned paths are the
same string and resolve alike, both to a path or both to nothing. So the guard only ever admits a path that differs from
the planned one. The Mac shares this planner check, and `stop_script` boots out the job without comparing the plist
again, although `start_script` does refuse an unresolvable one (`crates/farhelm-helm/src/provisioning/macos.rs`).

What still protects the user: a connected uninstall requires the recorded identity, no unended session or tab, and a
binary inside Farhelm's lib directory.

Fix: when the loaded path does not resolve, compare it with the planned path as text and refuse if they differ.

Verify: an inspection whose fragment has a different path and no canonical form must refuse.

Confidence: confirmed from source; the `readlink` behavior is from general knowledge of the tool, not checked on a Mac
or BusyBox.

Possible cover: none; it contradicts R-ESM6M ("The unit systemd loaded, or the plist launchd loaded, must be the planned
service file") and, for the Mac, R-CKS3J.
