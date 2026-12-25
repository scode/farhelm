# A host managed by another Farhelm names the owner only by a code that no Farhelm shows

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has Farhelm on two computers, or shares a build server account with a colleague. A host says that it is managed
by another Farhelm, "helm ab12". Before taking it over they want to know whether that is their own desktop, an
installation they deleted, or the colleague. They look for the code on the desktop and find it nowhere, because Farhelm
never shows its own code. The website promises that Farhelm "tells you who owns it".

## Details

Suggested bucket: `other`. The user can still take over, and "connected now" or the last time helps, but the one fact
the decision needs is missing.

The supervisor's refusal carries a tag, a revision, whether the owner is connected and a time
(`crates/farhelm-supervisor/src/service/agent_relay.rs:586-591`). The tag is four base-36 characters derived from a
private registry value (`crates/farhelm-helm/src/tensorlake/config.rs:85-112`). It is printed at
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:562-579`, `crates/gui/farhelm-gui/src/hosts/menu.rs:403-431` and
`crates/gui/farhelm-gui/src/hosts/add.rs:593-662`. The helm sends its own tag to the app with the Tensorlake settings,
but in the GUI source the field appears only in tests and fixtures. The one indirect trace is that the tag is part of
the names of sandboxes this Farhelm creates.

Fix: show this Farhelm's own code in Settings and mention that place in the Take over question, or send a readable name
such as the computer's name with the connection and show that. The second changes the protocol. To verify, search the
GUI source for `helm_tag`.

Confidence: confirmed from source for what is shown. That no screen or command shows the own tag rests on searches of
the GUI and command-line code.

Possible cover: R-FS03P requires the supervisor to report who owns the host, and does not accept an answer nobody can
recognize. The plan `hosts-reconnect-with-reasons` adds the same tag to another sentence and does not make it
recognizable.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
