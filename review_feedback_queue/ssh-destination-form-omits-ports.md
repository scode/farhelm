# Add host never says how to give an SSH port, and refuses destinations without a reason

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's server listens on port 2222. Add host has no port field and does not mention ports. Typing 'me@server:2222' is
accepted and then fails as if the machine did not exist. Typing the options they use in a terminal, or nothing at all,
gives '"-p 2222 me@server" is not a usable ssh destination' or '"" is not a usable ssh destination'. Neither says what
is wrong or what to type.

## Details

`destination_is_usable` (`crates/farhelm-helm/src/store.rs:3042-3047`) accepts `host:2222`, which SSH reads as a host
name. The refusal is one sentence for every case (`crates/farhelm-helm/src/store.rs:2601`), although the startup
configuration's version of the same check states the rules (`crates/farhelm-helm/src/store.rs:8908-8913`). The help text
(`crates/gui/farhelm-gui/src/hosts/add.rs:1629-1650`) lists `user@host`, a Tailscale node name and a Host name from the
SSH config. Add stays enabled on an empty field.

The form `ssh://me@server:2222` and an entry in the SSH config both work, but neither the dialog nor the website's page
on adding a host mentions them.

Verify: read the check, the refusal and the help. Fix: say in the help how to give a port, answer a value of the shape
name, colon, digits with that advice (leaving bare IPv6 addresses alone), and word the refusals separately: 'Enter an
SSH destination' for an empty field, and 'Enter only the destination, without ssh options' for a leading dash.

Suggested bucket: `other`, because it stops first-time users with a non-standard port, but an SSH config entry works and
nothing is lost.

Confidence: Confirmed from source for what is sent, checked and said. SSH reading the port as part of the name was seen
in a parse-only run; the lookup error itself was not produced.

Possible cover: R-9TEP1 leaves how SSH reaches a host to the user and does not cover the missing hint. R-0GZCQ asks for
actionable errors.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.

Host settings shows the same sentence, for example when the user clears the field and presses Save. The check refuses
four cases that need words of their own: an empty value, a leading dash, a NUL byte and the prefix `podman:`. The
refusal should give an example of a valid destination, such as user@host or a name from the SSH configuration.
