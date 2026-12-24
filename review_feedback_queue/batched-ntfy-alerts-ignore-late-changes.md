# Held ntfy alerts due together can still be sent after alerts are turned off or the wait ends

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Several agents stop for an answer at about the same time and the ntfy server is slow. While the first alert is being
sent, the user turns ntfy alerts off or changes the server, or another agent stops waiting. That other agent's alert is
still sent, to the old server, although it had not gone out yet.

## Details

Bucket: `other`. An unneeded alert in a narrow window; what it reveals goes only to the server that was saved until
then.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-notices-2/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-Q0EM9 may cover the settings part, if re-reading at the due time is the intended limit.
R-8XZ82 covers the user attending to a session after the grace period. Nothing covers a wait that ended before its alert
was sent. (crates/farhelm-helm/src/notices/INTERNALS.md R-Q0EM9; CONTRACT/notifications-alerts.md R-645Y8, R-JGNN8,
R-8XZ82)

Location: `crates/farhelm-helm/src/ntfy.rs:731`.

The sender takes every due alert out of the held set at once (`Attention::take_due`, called at `ntfy.rs:731`), reads the
settings once after that, then awaits one POST after another in the loop at `ntfy.rs:743`, each up to `SEND_TIMEOUT` = 5
s (`ntfy.rs:42`). A withdrawal removes only entries still in Attention.held and leaves a record that only
`Attention::admit` consults, so alerts already in the `ready` vector are out of reach, and the settings snapshot is the
whole batch's.

Route: spells that began in the same listing settle in the same observation (`Policy::observe`) and are queued back to
back, so their due times differ by about a database read; once the first send takes longer than that, the rest are taken
as one batch.

What the rules say (`CONTRACT/notifications-alerts.md` unless noted): R-645Y8, 'The sender reads the host's display name
and the saved ntfy settings when it sends the alert': broken for every later alert of a batch. R-JGNN8, an alert 'is
withdrawn when what it reports ends first': broken for a wait that ends before its alert is sent; the rule sets no
cut-off at the due time. R-8XZ82 speaks only of the user attending to the session during the grace period; its text and
its accepted gaps say nothing about switches, so it does not accept sending after a switch-off. It does mean that
attention after the grace period is not promised to withdraw anything, so that part is only an unwanted alert, not a
breach. R-Q0EM9 (`crates/farhelm-helm/src/notices/INTERNALS.md`) says 'At an alert's due time the sender re-reads
settings (a switch turned off drops it)', which the code follows; it differs from R-645Y8 only when a send is delayed
past its due time, and neither rule calls that difference accepted.

Bounded: the rate cap (`ntfy.rs:964`) allows five sends per minute, so at most four late ones, over about 20 s with a
server that answers just inside the timeout, and usually far less.

Fix: take and decide one due alert per loop turn, or re-check withdrawal and settings before each deliver.

To verify in a test: hold two alerts with one due time, stall the stand-in on the first, save alerts off and expect one
request.

Confidence: confirmed from source, not run.

Possible cover: R-Q0EM9 for the settings part, if its due-time wording is taken as the intended limit.
