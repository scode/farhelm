# Deleting one session while its sandbox reconnects offers only the whole sandbox, with advice that cannot be followed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens the laptop and wants to clear away one finished session of a sandbox that holds others. The sandbox is
still reconnecting. The question says that Farhelm can't reach the sandbox to delete just this session, that deleting
now removes the entire sandbox with all its sessions, and "Resume or update the sandbox first if you only want to delete
this session."

Neither is possible: the sandbox is running, so the menu offers Suspend, and it needs no update. A few seconds later the
ordinary Delete of one session would be back, but nothing says to wait. The user gives up, or accepts losing the other
sessions and their files as the price of deleting one.

## Details

Bucket: `high`. An everyday network drop leads to a question whose safe way out is described wrongly, and whose only
other button destroys the work of other sessions. It is below `highest` because the question states exactly what it
destroys and starts on Cancel.

`lane` (`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:127`) picks the Delete of the whole environment
for every listed host state other than connected. That includes connecting, unreachable and waiting for SSH sign-in.
`whole_delete_warning` (`crates/gui/farhelm-gui/src/environment_ui.rs:1335`) has one text per provider and is not told
the state. Resume is offered only for a suspended environment, or a stopped one whose container host is available
(`resumable`, `crates/gui/farhelm-gui/src/hosts/offers.rs:450`); Update only when the version does not match.

The choice is frozen into the question, so the question does not improve when the host connects while it is open. The
same text appears when a connected environment does not answer (`settle`, `environment_delete.rs:315`). The question for
marked sessions uses the same warning for each environment.

Rules: R-HE8FA and R-T9JPD (`CONTRACT/environments-sandbox-sessions.md`) and R-HKQQ0
(`CONTRACT/environments-containers.md`) specify the whole Delete and the advice, with suspended and out-of-date
environments as their examples. None considers one that is reconnecting.

Fix: choose the last sentence by the state: resume it when suspended, update it when the version differs, sign in to its
host when sign-in is needed, and otherwise "Wait for it to reconnect if you only want to delete this session." While it
is connecting, consider holding Delete back, as other passing states do (`session_list/environment.rs:396`).

Verify: ask the question with the host in each state and read the last sentence.

Confidence: confirmed from source; how long a host stays connecting after a wake was not measured. Found in the
whole-product user-experience review.
