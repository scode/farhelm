# SSH connection errors are shown as a quoted program string with backslashes and a repeated cause

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a host refuses the connection or its name is wrong, the text that explains why reads like a log entry. The whole
message is in quotation marks. SSH's own words inside it are quoted again, with a backslash before each quote and
sometimes a stray "\r" at the end. In some failures the underlying cause is then given twice. The user has to pick
"Connection refused" out of the middle, and Copy copies the backslashes too. The app's own reference screenshots show a
cleaner text than users get.

## Details

Suggested bucket: `other`. The information is present and readable with effort, on the most common host failure.

`append_process_detail` (`crates/farhelm-helm/src/manager.rs`, about 7715-7775) puts each line of SSH's error output in
quotation marks. `failure` (about 7812-7842) passes the finished message through `peer_text`, which formats it as a Rust
Debug string (828-851) and so adds outer quotes and escapes the inner ones. `ssh_failure_detail` (about 7704-7710)
appends "cause:" with the root error and then the whole chain, which ends in the same root error. Output is split only
at line feeds (`crates/farhelm-helm/src/transport.rs:819-858`), so a carriage return at the end of an SSH line survives
and is shown as an escape. The app draws host text safely on its own and does not need the Debug form. Fixtures such as
`crates/gui/farhelm-gui/src/goldens/hosts.rs:409` use a clean text that the helm does not send.

Fix: escape control characters without wrapping the text in quotes, quote only SSH's own words, drop a trailing carriage
return when a line completes, and leave the cause chain to the copied details. Use a real helm text in the fixtures.

Confidence: confirmed from source for the quoting and the repeated cause. That OpenSSH ends its lines with a carriage
return was not checked.

Possible cover: R-H3RQE, R-SGMFC and R-GZX6D require bounded text with control characters escaped. They do not ask for
quotation marks. `helm-errors-quoted-as-host-stderr.md` is about texts of the helm that are presented as the host's.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
