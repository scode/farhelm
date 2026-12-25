# An attachment that was definitely not stored is reported as 'couldn't confirm whether it uploaded'

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When attaching a file fails because the host's disk is full, the transfer stalled or the connection dropped, Farhelm
knows that nothing was stored. The app still says it couldn't confirm whether the file uploaded, so the user may look
for a file that cannot exist. In one case the same line says both 'nothing was stored' and 'couldn't confirm whether it
uploaded'.

## Details

Bucket: `other`. Misleading and sometimes contradictory wording on a failed attachment. The error is on the cautious
side and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-connection-2/l3`, `helm-client-2/f2`, `helm-client-3/f1`, `helm-hosts-2/f1`,
`e2e-agents-2/l2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-632BV's detail forbids only the opposite error (claiming that nothing was stored when
that is unknown) and does not accept this one. The queued trailing-attachment-bad-reply-contradicts-itself.md is a
similar contradiction with another cause (a malformed reply).

R-632BV's summary (CONTRACT/attachments.md:62) says that an upload failure response must distinguish a definitely
unpublished upload from one whose publication outcome is unknown. Three groups of definite failures lose that fact:

1. Endings before any commit. The supervisor publishes only on CommitUpload, and UploadAborted 'means nothing was
   published by the transfer' (crates/farhelm-proto/src/lib.rs). Examples are the supervisor's failed chunk write
   (crates/farhelm-supervisor/src/service/uploads.rs:597), its stall (:511), a session deleted meanwhile and a lost host
   connection. send_upload_chunk (crates/farhelm-helm/src/client.rs:4673) and UploadGuard::ended return a bare String.
   commit() returns the same Internal error whether the transfer had ended before a commit was sent (4715-4721) or was
   lost while the commit was outstanding (4743-4750). upload_ended_error (crates/farhelm-helm/src/uploads.rs:89-99)
   turns them all into an unmarked 500.
2. A publication the supervisor knows failed. commit_upload answers both 'could not publish this upload: ...; nothing
   was stored' (:1226, for example a full disk at the fsync) and 'could not confirm publication ...' (:1264, the
   30-second bound of UPLOAD_DISK_STAGE_TIMEOUT or a panicked task, and the cancellation at :1256) with
   ErrorKind::Internal through one shared error arm (:1284; the bound is in service/core.rs:302). Only the prose
   differs.
3. A begin the supervisor refuses with an Internal error because the attachments directory or the staging file cannot be
   created (service/uploads.rs:940-1007). Nothing was created, and it also leaves the helm as an unmarked 500, so a fix
   must mark begin failures too.

The client reads any 5xx as UploadOutcome::Unknown (upload_outcome,
crates/farhelm-helm-client/src/transfers.rs:156-168). failure_line
(crates/gui/farhelm-gui/src/terminal/attachments.rs:1203-1224) prints the helm's text followed by the ending that
outcome selects. For a full disk at publication the line is 'Attaching x failed: could not publish this upload: \<os
error>; nothing was stored — couldn't confirm whether it uploaded, and no path was inserted'.

The opposite case is handled. A connection lost while the commit is outstanding also gives 500 and so Unknown, and the
4xx kinds at commit (service/uploads.rs:1154-1176) are given before publication starts. No unknown outcome was found
that is reported as not uploaded.

Route: paste or drop a file into a session's terminal. While it streams, the host's disk fills, the session is deleted
elsewhere or the host connection drops; or the disk fills at the final flush.

Test gap: the three client tests cited for R-632BV cover a lost connection, a 404 and a local read failure, never a
definite failure the supervisor reports. transfers/tests.rs:474 pins 500 as unknown, which is right only while the
status is the sole signal. each_failure_says_whether_the_file_was_attached uses a 500 with an empty body, so it does not
show the clash of the two texts.

How to verify: compare the responses for an UploadAborted received mid-stream, a refused publication and a connection
lost after CommitUpload. All are 500 with text only.

Fix: carry the distinction as data. Have the helm say whether a commit was ever sent, and have the supervisor mark a
definite refusal of a begin or a publication in its reply. Have the route set a header for definitely unpublished
uploads, as creates do with x-farhelm-create-outcome, and have upload_outcome read it. Keep unknown as the default.

Confidence: confirmed from source by five reviewers; not observed in a running app.

Possible cover: none accepts it. R-632BV's detail (CONTRACT/attachments.md:243-247) states only the other direction,
that an unknown outcome must not claim that nothing was stored. R-EH4TX accepts the unknown outcome of an abandoned
publication, not reporting a known one as unknown. The code comment in transfers.rs explains the choice for lost
connections but is not a rule.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The reason in the same
line is internal wording too. When the connection to a remote host drops during an upload, the user reads "Attaching
report.pdf failed: supervisor connection lost", and after a stall "transfer stopped making progress (stalled)". The user
knows the host by its name and has never seen the word "supervisor", so the line does not say that the host's connection
was the problem or that attaching again once it is back will work.

The words come from `crates/farhelm-helm/src/client.rs:2035`, `:4662` and `:4701`, and from
`UPLOAD_ABORT_REASON_STALLED` (`crates/farhelm-proto/src/lib.rs:2421`). `upload_ended_error`
(`crates/farhelm-helm/src/uploads.rs:94`) passes them on, and `failure_line`
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:1204`) shows them unchanged. A fix that marks these endings as not
stored touches the same place and could also say "the connection to the host was lost" and "no data got through for a
minute". R-0GZCQ asks for a concrete, actionable error. Confirmed from source, not run.
