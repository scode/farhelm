# When a jump host or proxy command fails, Farhelm cannot say why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's work server is behind a jump host, or is reached with a tool such as cloudflared or the AWS session manager.
One morning the jump host is down, their key was removed from it, or the cloud login expired and the tool prints how to
renew it. Farhelm shows only that SSH failed, with "Connection closed by UNKNOWN port 65535". The fuller error in Hosts
and the answer in Add host have nothing more. The user cannot tell which machine is at fault or that a login has
expired. Only running ssh by hand explains it, and Farhelm does not suggest that.

## Details

Suggested bucket: `high`. Jump hosts and access proxies are ordinary for work machines, and every failure on the way
there is impossible to diagnose from the app.

Farhelm adds `ControlMaster=auto`, a `ControlPath` and `ControlPersist=60` to its shared connections, the sign-in
included (`crates/farhelm-helm/src/ssh.rs:430`, used by 357-378). OpenSSH sends the error output of a proxy command or
jump to the null device when a control path and persistence are both set and debugging is off (`sshconnect.c` in 9.6p1,
about lines 149-155 and 232-238). The text therefore never reaches the helm, in either the short or the full error.

Fix: let Farhelm's own helper for jumps (`crates/farhelm-helm/src/askpass.rs`, `run_askpass_jump`) pass each hop's
errors back, or run the sign-in connection so that proxy errors survive. As a first step, when a host has a proxy or
jump and the text names an unknown port, say that the connection failed at the jump host or proxy command and that
running ssh in a terminal shows why. To verify, configure a proxy command that prints a line and exits, and look for the
line in the failure.

Confidence: confirmed from Farhelm's source for the options. OpenSSH's behavior was taken from the reviewer's reading of
its published source and not checked again; the exact final line is from general knowledge.

Possible cover: none found. R-H3RQE asks Hosts to show the actual error of a failed command, which is not met here, and
R-6DKB4 promises that the user's SSH configuration is used. The plan `ssh-sign-in-completes` mentions that a check a
jump host itself wants may stay hidden, as a limit of its Tailscale link only.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.

Forward each jump host’s output while SSH is signing in. Enable logging on the jump hop itself so it prints the
Tailscale browser check, and open the same sign-in dialog for a complete link from that hop. Waiting for failure is too
late to sign in. Keep waiting for the line ending, since a pause can split a URL.
