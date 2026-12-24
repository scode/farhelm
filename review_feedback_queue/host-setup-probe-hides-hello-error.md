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
