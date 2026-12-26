# Restart with says 'Restart error.' when the host connection drops after the restart was sent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user restarts a session with new settings and the connection to the host drops before the host answers. Farhelm says
'Restart error.', or, if the user moved on, that there was a problem restarting it. The host may already have restarted
the agent with the new settings.

## Details

Bucket: `high`, kept from the finding this one is the rest of. The harm is smaller than it was for a launch: once the
restarted session's new settings have been listed, a second press is refused because the settings changed. When only a
conversation was entered, it restarts the agent again.

This is what remains of a finding that also covered New, Clone and Replace with, from the whole-codebase review at
`4e37eb7dfda23b360aa77897bab84c00336c7631`. The maintainer decided that part on 2026-12-24 (see this file's name in
`TRIAGE_OUTCOMES_ARCHIVE.md`), and the plan `launch-answers-tell-the-truth` fixed it. The whole-product user-experience
review at a81241ccde7526f6b3020e5624c9e9c6accffef9 added Restart with afterwards, so nobody has decided it yet.

`do_restart_session_named` (`crates/farhelm-helm/src/sessions.rs`) passes the client's `SentUnanswered` error on
unchanged, and `http_error` (`crates/farhelm-helm/src/lib.rs`) answers it with a plain 500. The launcher (`settle` in
`crates/gui/farhelm-gui/src/launcher/launch.rs`) treats only a 504 as an outcome that is still open, so it says "Restart
error. the supervisor connection closed after the request was sent", or posts the notice that there was a problem
restarting it.

This happens only when the connection ends within the helm's 20-second bound, for example on an SSH reset or on a host
whose Farhelm is being replaced by an update. On a link that dies silently, the helm's own timeout answer comes first
and is worded correctly.

Fix: answer this error as the lost create is answered now (`CreateUnanswered` in `sessions.rs`, which gets the host
timeout's status), and tell the user to look at the session once the host is back. R-Q8HQG
(`CONTRACT/session-creation.md`) says that such a Restart with keeps "Restart error.", and R-9972H
(`crates/SHARED/agent-relay.md`) confines the timeout's status to creates, so both change with it.

Confidence: read from source, not run.
