# A host too old to update gets manual steps without the service name or a command

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user returns to a machine whose Farhelm is many versions old and presses Update. The answer is one long paragraph that
speaks of 'this helm's upgrade floor' and begins with 'stop its Farhelm supervisor service'. Setup created that service,
so the user does not know its name, whether it belongs to systemd or launchd, or what to type. Stopping it is the first
step, and nothing in the app or on the website explains it.

## Details

`upgrade_floor_refusal` (`crates/farhelm-helm/src/provisioning/service.rs:610-647`) writes the text with the exact paths
of the program and its data, but without the service. The name is known: `farhelm-supervisor.service` on Linux
(`crates/farhelm-helm/src/units.rs:20`), `io.farhelm.supervisor` on a Mac. The dialog draws it as one paragraph with
Close (`crates/gui/farhelm-gui/src/hosts/refusal.rs`).

The app's Uninstall cannot do it instead, because it needs a connected host and such an old Farhelm speaks another
protocol.

Verify: read the function. Fix: give the command for the host's system (for example
`systemctl --user disable --now farhelm-supervisor.service`), worded for hosts that Farhelm set up, put the steps on
separate lines, and replace 'upgrade floor' with 'oldest version it can update from'.

Suggested bucket: `other`, because few hosts are that old, but this text is their only way forward.

Confidence: Confirmed from source.

Possible cover: R-KFY6N specifies the steps, including 'stop the host's Farhelm supervisor service', and R-AXJCJ accepts
that this recovery needs a command line. Neither accepts leaving out the name or the command.
`host-updates-land-safely.md` leaves this text alone.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
