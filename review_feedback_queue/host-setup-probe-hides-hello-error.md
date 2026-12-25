# A host whose shell startup prints text can't be added, and the error doesn't say what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a shell startup file on a host prints to standard output, Farhelm cannot set up or update that host, while plain
`ssh` to it works in a terminal. The error says that the host's answer couldn't be read, but not that startup output is
a likely cause or that silencing it helps.

## Details

Bucket: `other`. It could be argued to be `high`, since it blocks adding the host and gives nothing to act on.

This is what remains of a wider finding. That the check claimed a closed connection and dropped the real reason is fixed
by PR 5 of `plans/queue/host-updates-land-safely.md`, which leaves advice about login scripts out. The decision and the
original assessment are in `TRIAGE_OUTCOMES_ARCHIVE.md` under this file's name. The rest comes from the whole-product
user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, from reading the source only, and nobody has
decided on it.

Three things are left, all in `crates/farhelm-helm/src/provisioning/backend.rs`:

- The message shows only the reader's own complaint about the bytes that arrived ("Couldn't read the host's response
  while checking for a supervisor (...)"). A user can't tell from it what to change on the host.
- The dialog shows Farhelm's own marker (`REMOTE_PROBE_MARKER`) as if the host had printed it, for example 'host stderr
  "farhelm-probe-command-started-v1\n"'.
- If the text reaches the next check instead, `uname -s` no longer equals `Linux` or `Darwin`, and `inspect` tells the
  user that Farhelm 'does not support this host operating system', which is untrue.

Possible fix: when there was output before a valid greeting, say 'The host printed text before Farhelm's reply. Make its
shell startup files silent for commands run over SSH.' and quote a short, escaped beginning of it. Strip Farhelm's own
markers from what is shown. Neither the rules nor the website mention such output.

Confidence: confirmed from source for the messages; the exit status shown in a real case was derived and not observed.
