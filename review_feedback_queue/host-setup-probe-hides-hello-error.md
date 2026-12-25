# Host setup reports a closed connection when the host's greeting was malformed or refused

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When Farhelm sets up or updates a host, it first checks what answers there. If the answer is not a valid Farhelm
greeting, for example because a remote shell startup file prints to standard output, Farhelm says the check closed
before the greeting completed, with an exit status. The actual reason is discarded, so the user looks for the wrong
problem.

## Details

Bucket: `other`. Only the stated reason is wrong. The setup or update check fails either way, and no wrong action
follows.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-core-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: FILTER.md, 'Rare, self-correcting glitches and imprecise diagnostics', covers misleading
errors only when the trigger is rare. A remote shell startup file that prints to standard output is an ordinary
configuration, so the filter was not applied.

Location: `crates/farhelm-helm/src/provisioning/backend.rs:2768`

The cause is the contract of crates/farhelm-proto/src/io.rs. handshake_io_failure
(crates/farhelm-helm/src/provisioning/backend.rs:2768-2770) treats every io::Error whose kind is not InvalidData as a
transport failure, and its doc says 'A decoded but malformed protocol reply remains a protocol error'. The protocol
crate never returns InvalidData (grep finds no use in crates/farhelm-proto/src): frame decode errors (io.rs:167),
malformed JSON (parse_control), 'expected hello, got ...', check_hello_length, the helm id and check_helm_tag refusals
all use io::Error::other, kind Other. So the guard is true for all of them, the arm at backend.rs:3030 runs, never uses
`error`, and builds its text from the exit status only (3062, 3148). The arm that would print 'the supervisor probe
hello failed: {error}' (3158-3160) is unreachable for these errors. VersionSkew had the same misclassification and got
its own guard (comment at 2969-2976). The host connection is not affected: manager.rs handshake_termination matches
ClosedBeforeHello or BrokenPipe only. Not a wrong install: Absent still needs the reserved exit status and empty stdout
(3095-3104, 3134-3138). R-0GZCQ (CONTRACT/global.md:225) requires failed operations to surface; this one surfaces with
the wrong cause. How to verify: read the arm. Fix: classify as transport failure only ClosedBeforeHello, UnexpectedEof,
BrokenPipe and ConnectionReset, or have the protocol crate return InvalidData for protocol violations.

Confidence: confirmed from source for the misclassification; likely for the shell-output example (that a login shell's
output precedes the probe's bytes on stdout was not run).

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds what this means for a user
who adds such a host, and two more wrong messages.

Such a host cannot be added at all, however often the user tries, while plain `ssh` to it works in a terminal. The
dialog also shows Farhelm's own marker as if the host had printed it, for example 'host stderr
"farhelm-probe-command-started-v1\n"'.

If the text reaches the next check instead, `uname -s` no longer equals `Linux` or `Darwin`, and the user is told that
Farhelm 'does not support this host operating system' (`crates/farhelm-helm/src/provisioning/backend.rs:3166-3184`),
which is untrue.

Showing the decoder's error is not enough for a user to act on. When there was output before a valid greeting, say 'The
host printed text before Farhelm's reply. Make its shell startup files silent for commands run over SSH.' and quote a
short, escaped beginning of it. Strip Farhelm's own markers from what is shown. PR 5 of
`plans/queue/host-updates-land-safely.md` leaves advice about login scripts out. Neither the rules nor the website
mention such output.

This part could be argued to be `high`, since it blocks adding the host and gives nothing to act on. Confidence:
confirmed from source for the messages; the exit status shown in a real case was derived and not observed.
