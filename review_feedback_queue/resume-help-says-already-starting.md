# The help on Resume says a stopped container is already starting

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A container stopped when its host rebooted. The user points at Resume to see what it will do. The help says "Starting
the container again. Running sessions will come back exited (or interrupted if the host rebooted), and you can use
Restart to resume their conversations." For a sandbox it says "Starting the sandbox. This session will reconnect when
it's ready."

Nothing is starting. A user who takes this for progress waits for a session that does not come back.

## Details

Bucket: `other`. The button, the menu's visible line and the card are right; only the help is wrong.

`resume_help` (`crates/gui/farhelm-gui/src/environment_ui.rs:1516`) returns `starting_help` for a stopped environment.
That text is written for the card shown while the machine starts. It reaches four places: the row menu's Resume
(`crates/gui/farhelm-gui/src/session_list/menu.rs:1458`, whose visible line correctly says "Start this container
again"), the open session's top bar (`crates/gui/farhelm-gui/src/session_pane/header.rs:1161`), the button on the card
(`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:586`) and Hosts
(`crates/gui/farhelm-gui/src/hosts/lifecycle.rs:89`). In Hosts the row is a machine, so "this session" refers to
nothing.

Fix: give Resume its own words for a stopped machine, for example "Start this container again. Sessions that were
running come back exited or interrupted; use Restart to resume their conversations." Leave "this session" out of what
Hosts shows. The content must keep to R-XNR62 (`CONTRACT/environments-containers.md`), which says how sessions come
back.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
