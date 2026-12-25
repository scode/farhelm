# A second agent cannot be started from the app in a session's own sandbox or container

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has an agent working in a sandbox or container that Farhelm made for that session. They want a second agent on
the same files, for example to review the work. The Host menu in New does not list that sandbox and does not say that
anything was left out. New sandbox, New container and Clone all prepare another, empty environment without the first
one's files. The app never says that the agent inside can be asked to start another session there.

## Details

`host_options` (`crates/gui/farhelm-gui/src/launcher/view/host_picker.rs:120-145`) drops every host whose
`is_session_owned` is set, unless it is already chosen. Its comment gives the only reason found: such a host is "not a
place to start an unrelated session". A related session is the case described here.

The environment can hold several sessions. R-QNERE (`CONTRACT/environments-sandbox-sessions.md`) lets agents inside it
create sessions there, and Delete already distinguishes one session from the last one in an environment.

The ways round it are to ask the agent inside to start the session, or to open a shell tab on the existing session and
run a second agent by hand, which Farhelm then does not track as a session.

To verify, read `host_options` and the test `session_owned_hosts_are_not_offered`. A fix could offer "New session in
this sandbox" from the session's own menu, which keeps the Host menu free of short-lived hosts. The smallest fix is a
line in the Host menu that says these hosts are left out and how to start a session in one.

Confidence: confirmed from source. Suggested bucket: `other`, because it is a missing convenience with ways round it,
and nothing is lost.

Possible cover: R-WZERZ (`CONTRACT/launcher-composer.md`), R-QNERE, R-E8CPJ and R-45WQF specify that these hosts are no
ordinary launch destination. None gives a reason or calls it an accepted gap. This is a product decision for triage.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
