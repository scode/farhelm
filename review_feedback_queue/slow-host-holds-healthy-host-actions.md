# One host that does not answer holds up approvals, sign-in answers and work on healthy hosts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote host drops off the network, but Farhelm still shows it as connected for up to a minute. The user presses
Restart on a session there, or names a folder on it in the launcher. Until that request gives up after 20 seconds, most
other actions in the window do nothing visible. Allow on an approval card for an agent on the user's own computer goes
busy and the agent stays blocked. A new terminal, a rename or a launch on a healthy host hangs, and so does the answer
to another host's password question, whose own two minutes keep running. Several stuck requests follow one another, so a
minute is reachable. A restart queued on a healthy host even counts seconds under that host's name, although it has not
been asked yet.

## Details

Suggested bucket: `high`. A dropped network is ordinary, and the stall reaches unrelated work and keeps agents waiting.
The waits add up when several requests are stuck.

`Work::lane` (`crates/gui/farhelm-gui/src/operations.rs:262-297`) puts Launch, Restart, Replace, Rename, Save, terminal
tabs, tunnels, pins, mutes, group moves, approval answers and every keyless `send` (about 741) in the ordered lane. The
keyless sends include the launcher's folder check and Browse and the answer to an SSH question. The helm starts an
ordered command only after the previous one replied (`crates/farhelm-helm/src/ui_channel.rs:1034-1046`), and host waits
are bounded at 20 seconds each (`crates/farhelm-helm/src/sessions.rs:3961`). An ordinary SSH host counts as connected
until SSH's keepalive gives up, 15 seconds three times (`crates/farhelm-helm/src/ssh.rs:129-132`). A waiting rename or
pin also holds its session's key, so Stop and Delete on that session are refused meanwhile.

Fix: order commands only where they depend on each other, per host or per session, or give commands that wait for a host
their own lane, as Stop and Delete already have. Approval answers, sign-in answers and changes stored only on the user's
computer are the first to move. The wait line should start counting when the host is asked. The change should narrow the
`TODO.md` entry "A slow host still delays ordered desktop actions".

Confidence: confirmed from source for the ordering, the bounds and the time a dead host stays connected.

Possible cover: R-17MA0 and R-FECK4 specify the ordering and do not accept the effect. R-AHFM9, R-NJQ00, R-2N1JJ and
R-CZJE4 say that other hosts never wait for one host's slow work. The plan `host-commands-do-not-wait` fixed
`slow-host-check-stalls-other-actions.md`, `filter-change-waits-for-slow-commands.md` and
`tunnel-open-holds-command-lane.md`: checking, updating and uninstalling a host and the filters no longer wait in the
ordered lane, and opening a tunneled page waits at most 10 seconds for the browser. The `TODO.md` entry stands outside
the Planned bucket and names launches, renames, restarts and tabs as remaining work; it does not name approval answers
or sign-in answers. This item is about the rest.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
