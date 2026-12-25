# Suspend in a session's menu does not say that it freezes the other sessions too

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A sandbox holds two sessions. The user is done with one and picks Suspend in its menu. The menu says "Freeze every
process; everything continues on Resume". The other session's agent has finished its turn, so Farhelm asks nothing. That
session is frozen as well, and the user finds out when they try to type in it.

Stop and suspend, the item beside it, does say "Other sessions freeze until Resume."

## Details

Bucket: `other`. Processes and files are kept, and Resume brings everything back.

The menu item's description is a fixed text and its help is `suspend_help`
(`crates/gui/farhelm-gui/src/session_list/menu.rs:1474`, `crates/gui/farhelm-gui/src/environment_ui.rs:1393`). The top
bar's Suspend uses the same help (`crates/gui/farhelm-gui/src/session_pane/header.rs:1162`). The words "including any
other sessions" exist only in the question (`environment_ui.rs:1551`), which opens only when a session there is working
or cannot be checked (`HostActivity::asks`, `crates/gui/farhelm-gui/src/session_list/environment.rs:584`).

Rules: R-JNWNQ (`CONTRACT/environments-sandbox-sessions.md`) requires the warning for Stop and suspend, because "a quiet
host can proceed without a question, so the control itself must explain the scope". The same reason applies here.
R-W3T7H says only that Suspend acts on the whole sandbox.

Fix: add "Other sessions freeze until Resume." to the menu line and the help. Hosts uses the same help on a machine's
row, where the words still hold. `suspend-question-hides-why-it-asks.md` is about the question.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
