# A mistake in the SSH config or a missing ssh program is reported in Farhelm's internal terms

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user edits their SSH config and mistypes an option. Every SSH host that reconnects becomes unreachable, and a
session's card says "could not read the shared SSH socket path". Nothing there points at the file they just edited. On a
Linux desktop without the OpenSSH client the message is only "No such file or directory (os error 2)", in Hosts and as
the answer in Add host.

## Details

Suggested bucket: `other`. It is uncommon. For the config typo, the full text exists one step away in Hosts.

Before each connection the helm asks ssh to print its configuration (`crates/farhelm-helm/src/ssh_sign_in.rs:432-491`).
A failure of that command gets the socket-path sentence (459-462). A failure to start ssh in this step or in the check
before it (408-440) is passed on without words of its own. SSH's explanation, with the file and line, is kept only for
"Last connection error" in Hosts, which shows when Details is on or the host was opened from its problem
(`crates/gui/farhelm-gui/src/hosts.rs:1069-1109`).

Fix: say "SSH could not read its configuration. Check ~/.ssh/config." with SSH's own line, and "The ssh program was not
found. Install the OpenSSH client."

Confidence: confirmed from source for Farhelm's wording. That ssh refuses to print its configuration because of an
unknown option is general knowledge and was not run.

Possible cover: R-H3RQE requires the actual error in Hosts and in Copy, which the config case meets there. R-0GZCQ asks
for a concrete, actionable error.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
