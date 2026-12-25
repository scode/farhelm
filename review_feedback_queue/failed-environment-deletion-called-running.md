# The marked bar says a sandbox is being deleted when its deletion has failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Deleting a sandbox failed, and its two sessions are still in the list. The user marks both and points at the greyed
Delete. It says that the sessions' environments are being deleted, so their actions are unavailable. The user waits.

Nothing is running. The deletion will not finish by itself: the user has to open Hosts and retry it, and until then the
sandbox may go on costing money. Each session's own disabled actions say this correctly.

## Details

`DrawnAction::unavailable` (`crates/gui/farhelm-gui/src/session_list/bulk.rs:1019-1034`) returns the fixed text
`ALL_BEING_DELETED` (line 893) whenever the marked sessions' environments are in deletion. That state also covers a
failed deletion that waits for a retry (`Environment::deleting`,
`crates/gui/farhelm-gui/src/session_list/environment.rs`, about line 264). Each excluded session carries its own help
text, which is right in both cases: for a failure it says that deleting the sandbox failed and to open Hosts to retry
(`session_deleting_help`, `crates/gui/farhelm-gui/src/environment_ui.rs:1272`). The function ignores it. The button is
disabled, so the line with the right advice never reaches the rows either.

How to verify: put a host into the failed deletion state in a test, mark its sessions, and read the bar's help for
Delete and Stop.

Fix: when the deletions of the marked environments have failed, use the failed wording. With a mix of failed and running
deletions, name the failed ones.

Possible cover: R-RY01J requires an explanation when Delete has no session to act on. This explanation is wrong for a
failed deletion, so the rule does not accept it.

Suggested bucket: other. The status is false and the remedy is missing, but the rows' own badge says "Delete failed".
Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
