# Text printed by a host's shell startup file takes the host down with an internal protocol error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote host works. The user, a colleague or a tool adds a line to the host's .bashrc that prints a greeting. Plain ssh
still works. At the next reconnect Farhelm reads "Unreachable, retrying", and the explanation says that the supervisor
accepted the connection but did not finish answering, followed by "frame length 1214606444 exceeds maximum". The user
looks for a fault in Farhelm on that host, restarts or updates it, and nothing helps. The printed text itself can be
found only at the end of the long command report in Hosts.

## Details

Suggested bucket: `other`. It takes the host down completely with a misleading lead, but only some users meet it.

The connection reads protocol frames straight from the command's output, so the first four characters become a length
and are refused (`crates/farhelm-proto/src/lib.rs:694`). The helm notices the unexpected output
(`crates/farhelm-helm/src/manager.rs:6357-6371`) and uses that only to wait for more evidence. `ssh_failure_detail`
(about 7625-7712) then writes the ordinary sentence and appends the raw cause. If Farhelm's own "connected" marker was
seen, the sentence blames the supervisor; otherwise it says that the connection failed before a hello completed.

Fix: when unexpected output is present and no hello completed, lead with: The host printed text before Farhelm could
connect: "Welcome". A shell startup file such as ~/.bashrc probably prints it; make it print only in interactive shells.
To verify, let a scripted ssh print a word before the protocol bytes and read the failure text.

Confidence: confirmed from source for the wording and the unused detection. That bash reads .bashrc for commands run
over ssh is ordinary behavior and was not run here.

Possible cover: R-H3RQE requires the unexpected output to be included, which Hosts does; it does not address the missing
explanation.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
