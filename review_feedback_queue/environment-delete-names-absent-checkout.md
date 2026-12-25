# Deleting a sandbox session without a checkout still asks about "its checkout"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a session in a new sandbox in its home folder and has the agent clone a repository there. An agent later
starts a second session. The user deletes one of the two and is asked "Delete this session and its checkout?". On the
current version it adds that the checkout is deleted permanently.

This session never had a checkout made by Farhelm, and the repository stays as long as the sandbox does. The user takes
"its checkout" for the repository they are working in, and gives up tidying the list or believes that the files are
gone.

## Details

Bucket: `other`. The error is on the cautious side, and nothing is lost.

`session_delete_consequence` and `session_delete_help` (`crates/gui/farhelm-gui/src/environment_ui.rs:1295` and `:1321`)
are fixed per provider. `Asked::lane_consequence` (`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:180`)
passes no fact about the session, for a single Delete and for the rows of the marked question. The window knows the
difference: an ordinary Delete adds its checkout line only when `row.info.working_copy` is set
(`crates/gui/farhelm-gui/src/session_list/delete.rs:200`). On the host, a folder that Farhelm does not manage is never
touched (`crates/farhelm-supervisor/src/service/teardown.rs:293`). New environments can use their home folder instead of
a checkout (R-G5A4N).

A later change on main (pull request 6145) reworded the question to say that the checkout "is deleted permanently (not
moved to Trash) unless another session uses it". That is right for a session with a checkout and makes this case worse.

Rule: R-CGF1W (`CONTRACT/environments-sandbox-sessions.md`) says that the confirmation names the session and its
checkout, and does not consider a session without one. It needs a matching change.

Fix: without a working copy, ask "Delete this session?" and say that its folder stays unless this is the last session in
the sandbox. Change the help with it.

Verify: build the question for an environment session without a working copy.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
