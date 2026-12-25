# An old container session's card contradicts itself and doesn't say what Delete does

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who made a container session with an early version updates Farhelm and opens it. One sentence stands where the
terminal was: "Containerized sessions are retired and support Delete only. Create a new container session from a
recipe." It says that these sessions no longer exist and then asks for a new one. It doesn't say that only the older
kind is gone, that the old agent may still be running in the user's project folder, or whether Delete touches that
folder.

## Details

Bucket: `other`. Only leftovers of an experimental feature are affected, and Delete is careful with the files.

`RETIRED_CONTAINER_REASON` (`crates/farhelm-proto/src/launch.rs:1069`) is all that the card shows
(`crates/gui/farhelm-gui/src/session_pane/retired.rs:71`). The supervisor's own message for the same case says "this
experimental containerized session" and is clearer (`crates/farhelm-supervisor/src/container.rs:14`).

Delete removes the old container and then handles the checkout as for any other session
(`crates/farhelm-supervisor/src/service/teardown.rs:634-637` and `805-925`): one that Farhelm manages goes to the trash
when no other session uses it. The changelog for v0.38.0 says that agents in these sessions keep running until they are
deleted. The app doesn't say that anywhere.

R-6BR2C, R-SKATX and R-BNSTJ specify that only Delete is offered. They don't cover what the user is told.

A fix, for example: "This session uses an older kind of container that Farhelm no longer supports. Its agent may still
be running. Delete stops it and removes the container. To work in a container, start a new session from a recipe." Add a
sentence about the folder that is true for both a managed checkout and the user's own folder. Confidence: the wording
and Delete's effect are confirmed from source; that the agent may still run rests on the changelog.

This came from the whole-product user-experience review. It was read from source and not reproduced.
