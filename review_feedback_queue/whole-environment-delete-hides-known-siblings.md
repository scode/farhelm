# Deleting a whole sandbox does not name the other sessions that go with it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent in a sandbox started two more sessions there. The sandbox was suspended overnight. The user deletes the one
that has finished. The question says that the entire sandbox goes, with "all sessions (including any started while
disconnected)", then gives the sandbox's generated name and the title of the one session.

A sandbox usually holds a single session, and the text is the same then, so users learn to accept it. Here two other
sessions with unfinished work disappear as well. Farhelm had them in the list and could have named them.

## Details

Bucket: `other`. The loss cannot be undone, but the question states it in general terms, starts on Cancel, and several
sessions in one sandbox are uncommon. `high` can be argued, and because other sessions' work is lost the bucket should
be checked by whoever triages this.

`whole_delete_warning` (`crates/gui/farhelm-gui/src/environment_ui.rs:1335`) is one fixed text per provider.
`Asked::consequence` (`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:189`) adds only the environment's
name, and the frozen question carries no other session. The session listing knows the host of every session.

Rules: R-HE8FA (`CONTRACT/environments-sandbox-sessions.md`) specifies the general warning. R-CNY1E there says that the
helm's list can miss sessions, so the general words must stay. Neither explains why the known sessions are not named.

Fix: add the known siblings, for example "This also deletes "Fix login" and "Update docs", and any session Farhelm does
not list." The listing the user sees may be filtered or cut short, so count from the helm's listing of that host, or say
that the names may be incomplete. The question about marked sessions uses the same warning.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
