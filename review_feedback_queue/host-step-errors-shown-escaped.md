# A host's own error in a failed step is shown with \n and backslashes on one line

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The most useful part of a failed step is what the host said. Farhelm shows it the way a program prints a string: line
breaks appear as `\n`, quotes as `\"`, all on one line. The messages with several lines are the ones that say what to do
on the host, such as which background programs may still be running after a failed uninstall. A command quoted in them
does not work as shown.

## Details

`BackendFailure::rendered` (`crates/farhelm-helm/src/provisioning/backend.rs:436-451`) passes the host's text through
`peer_text` (`crates/farhelm-helm/src/manager.rs`, about 837), which uses debug formatting. The app then draws it as
host text, which makes control characters visible by itself, so it does not depend on the first escaping for safety.
`require_shell_within` (about 1246 to 1271) also puts Farhelm's own 'exit status N' inside the quoted part. Farhelm's
stop script (about 3762 to 3835) writes several lines on purpose.

If a cleanup after a failure fails too, its text is escaped a second time; the plan `host-updates-land-safely.md`, PR 4,
removes that part.

Verify: render a failure with two lines. Fix: keep the escaping in logs, and send the app bounded text with its line
breaks, drawn as host output on its own lines.

Suggested bucket: `other`, because everything is there, only hard to read.

Confidence: Confirmed from source.

Possible cover: R-GZX6D asks for escaping in diagnostics and R-0GZCQ for actionable errors. Neither accepts this form on
screen.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
