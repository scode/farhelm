# Dropping a file into a shell tab while its session restarts fails with 'no such session'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Shell tabs stay open and usable while a session's agent restarts. A file dropped or pasted into one during that time is
refused with 'no such session', which is false and suggests that the session was deleted. Dropping it again after the
restart works.

## Details

Bucket: `other`. The failure is visible, nothing is lost and a retry after the restart works. Only the stated reason is
false.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-handlers-1/l17`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md's 'Rare, self-correcting glitches and imprecise diagnostics' may fit: the upload
fails safely, succeeds when retried, and only its reason is wrong. It was not applied because the window lasts for the
whole relaunch rather than a narrow moment, so the trigger may not count as rare.

Location: `crates/farhelm-supervisor/src/service/handlers.rs:2760`

Restart removes the session from the in-memory map before it detaches the old terminal and relaunches, and puts it back
only when the relaunch settles (`crates/farhelm-supervisor/src/service/core.rs`, the block starting 'Off the map for the
duration', about 13957-14005). `handle_begin_upload` looks the session up in that map without the lifecycle claim and
answers `NotFound` at once (`handlers.rs:2760-2770`). Its comment treats a missing entry as an unknown session.

The transfer's own check waits for the lifecycle claim first (`stage_upload`,
`crates/farhelm-supervisor/src/service/uploads.rs`, about 905). Without the early check, the same upload would wait for
the restart and succeed. Listings handle this window explicitly through `restarting_rows`
(`crates/farhelm-supervisor/src/service/listing.rs:109-116`), but this handler doesn't consult it.

The helm doesn't stop the request first: `route_active_session` runs before the send
(`crates/farhelm-helm/src/uploads.rs:187`), and the session is still listed. The app shows the reason followed by 'not
uploaded, and no path was inserted' (`crates/gui/farhelm-gui/src/terminal/attachments.rs:255-260`, `1202-1221`).

Route: with a shell tab shown (tabs stay attached through Restart, R-CBH9A), restart the session from its row, from
another client or through an approved agent restart, and drop a file into the tab before the relaunch settles. The main
terminal is detached at the start of the window, so the app refuses a drop there itself, except in the moment before
that detach.

Neighboring requests in the same window were checked. A main-terminal attach gets the same `NotFound`, but the client
retries it on its reconnect ladder (`crates/farhelm-helm/src/terminal.rs:323-327`; `detach_stops` in
`crates/farhelm-helm-client/src/terminal.rs`). A tab attach is refused as a retryable Conflict. File reads and link
relays read the stored row, not the map (`downloads.rs:60`, `tcp_relays.rs:281`). The agent prompt lookup has the same
shape, but that command is turned off (R-JWP00).

How to verify: follow a `BeginUpload` that arrives between the removal and the republication. The fault seam
`restart_window_gate` holds a Restart inside that window, so a test can send one there.

Fix: when the entry is missing but `restarting_rows` holds the session, let the transfer go on to its claimed check, or
refuse as retryable with text that names the restart.

Confidence: confirmed from source; not executed.
