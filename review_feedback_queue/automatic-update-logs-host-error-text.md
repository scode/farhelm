# A refused automatic host update writes the host's error text to Farhelm's log

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

Farhelm updates hosts on its own. When it can't start such an update because SSH or the host reports an error, it copies
that error text into its log. The rules say that details of a failed connection command stay out of the log. The text
could contain something private if the user's own SSH scripts print it, but I found no way for a sign-in answer to end
up there.

## Details

Bucket: `other`. The log is local, the text is escaped and cut to a bounded length, and no route for a password or other
credential is established. A route for one would make this `highest`.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered. The plan `host-updates-land-safely` lists it only as a disagreement it
doesn't settle. `host-owner-name-forges-log-lines.md` is about the same log line, but about another Farhelm's name
forging log entries. R-JY959 accepts how much a host may write to the log, not what. No TODO.md or BUGS.md entry covers
it.

Location: `crates/farhelm-helm/src/provisioning/automatic.rs:412`

The route, traced to the end: the automatic scan plans an update, and planning probes and inspects the host over SSH. A
failure there is a `BackendFailure` holding the command's standard error. `plan_update_owned` (`service.rs:1947`) passes
it on as an ordinary error. `refused` in `automatic.rs` then logs it with `%error`, and the failure's display text is
`rendered()` (`backend.rs:436`), which is "<step>: host stderr <text>". So the text SSH or the host printed is logged.

What the rules say:

- R-H3RQE (`CONTRACT/hosts-connection.md`) describes the command errors Hosts shows, notes that a user's own script can
  print sensitive text, and says: "Keep the new command details out of agent replies and logs. The existing SSH log
  relay is unchanged." It is written for a local command that prevents a host connection. Whether planning an update
  counts is not clear from the text, and the existing relay already logs the standard error of the session connection.
- R-9AFPY keeps sign-in answers, and SSH's error text after a sign-in question, out of logs. I did not find this one
  broken. The sign-in failure log in the same file goes through `log_reason` (`setup_sign_in.rs:651`), which keeps the
  text after a question out, as R-9242Z requires. Ordinary provisioning commands run with `BatchMode=yes`, so they can't
  ask a question themselves.

Verify: an automatic-update test whose backend fails the probe with a marker in its standard error, checking that the
captured log doesn't contain it.

Fix: in `refused`, log which step failed and leave out the standard error. If the text is wanted in the log for
diagnosis, say in R-H3RQE that a failed update plan may log it.

Confidence: confirmed from source that the text reaches the log; not executed. That it breaks R-H3RQE depends on how
that rule is read.

Possible cover: R-H3RQE's sentence that the existing SSH log relay is unchanged. This line isn't that relay, but it logs
the same kind of text.
