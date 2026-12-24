# Upload and ntfy log lines print a host's session IDs without escaping hidden characters

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A host picks its own session IDs. If a malicious host uses an ID with invisible or right-to-left override characters,
some of Farhelm's log lines print it as it is, so the line can read as something else, such as another session's. This
happens when ntfy waiting alerts are on, or when the user uploads a file to such a session.

## Details

Bucket: `other`. It only misleads someone reading the log. A new line or a terminal escape cannot be forged, because
control characters are refused at ingress.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-hosts-2/f3`, `helm-notices-1/f1`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-RJVZX is the rule violated. Its coverage note leaves other log sites to review, which
does not accept a violation. (INTERNALS.md R-RJVZX)

Location: `crates/farhelm-helm/src/uploads.rs:357`.

Two places log the ID with tracing's unescaped % form.

1. `upload_attachment`, `crates/farhelm-helm/src/uploads.rs:273, 286, 316` and 357; the last is an info line on every
   successful upload.

2. `ntfy::Policy::observe`, `crates/farhelm-helm/src/ntfy.rs:257, 261` and 270; the last ('waiting spell settled;
   queueing an ntfy alert') is an info line when a waiting session's alert is queued. A search of the non-test helm
   source for a session or id field logged with % found no other unescaped site; `terminal.rs:121` and
   `sessions.rs:2259` pass the ID through `manager::peer_text` first.

Admission (`crates/farhelm-proto/src/session_ref.rs:100`, `bare_session_id_problem`) refuses only empty, over-long,
control-character and dot-segment IDs, so characters such as U+202E, U+2066, U+200B or U+2028 pass (its own test accepts
non-ASCII). Listing admission goes through it (`session_id_problem` in `crates/farhelm-helm/src/session_cache.rs`). The
formatter does not help: tracing-subscriber 0.3.23 writes a % field with no escaping (`DefaultVisitor::record_debug`,
its `src/fmt/format/mod.rs:1332-1338`); its EscapeGuard covers only the message and errors, and there only ESC, BEL, BS,
FF, DEL and C1. Both programs use its default text format (`crates/farhelm/src/main.rs:3009`,
`crates/farhelm-desktop/src/lib.rs:485`). R-RJVZX (`INTERNALS.md:316`) forbids session IDs that disguise themselves in
logs this way. Forging a whole line is not possible, because control characters are refused at ingress.

Route: a malicious or modified supervisor lists a session with such an ID; then either ntfy waiting alerts are on and
that session waits, or the user attaches a file to it.

Verify: read the log calls beside `bare_session_id_problem`.

Fix: refuse IDs outside printable ASCII at ingress, which R-RJVZX names as acceptable and which covers every site at
once; or pass the ID through `manager::peer_text` at these seven lines.

In `uploads.rs` the logged `id` is the full session reference from the URL path. `resolve_session_ref` and
`route_active_session` succeed first, so it names a listed session and its bare part is the host's own ID under the same
admission rule.

Other code escapes the same value with `manager::peer_text`, for example `terminal_input` and `clear_blocked` in
`crates/farhelm-helm/src/attention.rs`, and `clear_finished_blocks` in `crates/farhelm-helm/src/manager.rs`. The
TracedAttachment fields logged at `crates/farhelm-helm/src/terminal.rs:129` and 141 are already escaped when built.

To verify in a test: feed `Policy::observe` an Observation whose ID holds U+202E and inspect the formatter's output.

Confidence: confirmed by source reading (not executed).

Possible cover: R-RJVZX is the rule violated; its coverage note leaves other log sites to review.
