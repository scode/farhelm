# One failed status check reports a Resume as failed although the sandbox goes on to start

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user launches a session on a suspended sandbox. Tensorlake accepts the wake-up, then a single status check fails,
for example a dropped connection or a brief server error. Farhelm says it could not resume the host and hands the launch
back as a draft, while the sandbox starts anyway, connects and bills. An explicit Suspend shows the same false failure
while the sandbox goes on to suspend.

## Details

Bucket: `other`. A false failure returns the launch as a draft while the sandbox starts, connects and bills. The draft
is kept and launching again works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-3/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GF62C accepts misattributed suspension times after a failed lifecycle operation, not a
false failure. R-EKMKD says Resume 'waits at most 120 seconds for running'.

Location: `crates/farhelm-helm/src/tensorlake/lifecycle.rs:276`.

Transition (`crates/farhelm-helm/src/tensorlake/lifecycle.rs`) sends the mutation, then polls about once a second for up
to 120 seconds on Resume and 60 on Suspend. Each poll is `api.get_sandbox(key, sandbox).await?`, so the first Transport,
Status (429, 5xx) or Decode error ends the wait, though the deadline is far away and the request was accepted.
`provider_failure` words it as 'Tensorlake could not resume this host: ...'. The HTTP client never retries by design
(`http.rs`, `client_builder`: `retry::never`). `Change::perform` (`crates/farhelm-helm/src/environment/lifecycle.rs`)
then releases the hold with a fresh retry window, and the actor's own check finds the sandbox running and connects, so
host and message disagree. In the app, a launch fails on it at once: `wake.rs`
(crates/gui/farhelm-gui/src/launcher/launch) rejects the wake on a refused reply, or, past the 20-second reply bound, on
the tagged outcome `record_wake` publishes (`own_failure` in follow), without looking at whether the host then connects.
No test in `hosts_tests.rs` makes a status read fail after an accepted mutation: the failure tests inject the error into
the mutation itself.

How to verify: in the `hosts_tests.rs` fake, let resume succeed and fail one following get; by source the route answers
503 while the host then reaches Connected.

Fix: after an accepted mutation, treat Transport, Status and Decode errors from a poll as 'not known yet' and keep
polling to the deadline; stop at once only for answers that settle it (Auth, NotFound, Terminated, ResumeFailed). If the
deadline passes, report the last error.

The same pattern exists in the wait for a new sandbox to start (`hosts.rs:531`) and in the recipe build waits
(`build.rs:1176`), recorded separately. One fix rule could serve all of them.

Confidence: confirmed in source; how often Tensorlake's status reads fail was not observed.

Possible cover: R-GF62C accepts misattributed suspension times after a failed lifecycle operation, not a false failure.
R-EKMKD says Resume 'waits at most 120 seconds for running'.
