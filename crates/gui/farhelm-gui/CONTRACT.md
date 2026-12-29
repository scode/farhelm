+++
summary = "The GPUI desktop GUI: bootstrap and quit, window root and main view, sidebar frame, assets, the test harness and screenshot goldens; INTERNALS holds how the foundation children fit together and the GPUI cookbook."
depends = ["crates/gui/farhelm-gui/src/prompt","crates/farhelm-helm-client","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-proto/src/ntfy","crates/gui/farhelm-grid-model","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/voice","crates/gui/farhelm-input-mapping","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/approvals","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/templates","crates/gui/farhelm-gui/src/terminal"]
wire_depends = ["crates/farhelm-helm/src/ui_channel","crates/farhelm-helm/src/preferences"]
exports = ["crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/voice"]
implements = ["helm-connection","desktop-chrome-and-ui","security","keyboard-focus","session-view","hosts-ui","terminal-tabs","direct-agents","launcher-flow","terminal-core","templates-quick-launch"]
implements_rules = ["R-EF4P7","R-2P4J5","R-D30DP","R-3J7J9","R-GP73S","R-WTXW1","R-2XVX8","R-FN7TM","R-6R5W6","R-FF3JB","R-A39SS","R-9VCZC","R-ZAXXN","R-MQ7CY","R-ZQ22V","R-9BKQW","R-E34JP","R-818J3","R-5YFKT","R-DYVZK","R-EDBS2","R-632BV","R-9XT34","R-G7ACS","R-VA304","R-EJ3YB","R-Q8HQG","R-WP6AH","R-NY7J3","R-1JGRX","R-WSGMQ","R-T6ZEB","R-H5R6G"]
mixed = ["crates/gui/farhelm-gui/src","crates/gui/farhelm-gui/src/announcements","crates/gui/farhelm-gui/src/feedback","crates/gui/farhelm-gui/src/help_menu","crates/gui/farhelm-gui/src/marks","crates/gui/farhelm-gui/src/notices_bell","crates/gui/farhelm-gui/src/permission","crates/gui/farhelm-gui/src/rail_notices","crates/gui/farhelm-gui/src/shortcuts","crates/gui/farhelm-gui/src/sign_in","crates/gui/farhelm-gui/src/sounds","crates/gui/farhelm-gui/src/sounds/owner","crates/gui/farhelm-gui/src/trash","crates/gui/farhelm-gui/src/trash/cue","crates/gui/farhelm-gui/src/trash/dialog","crates/gui/farhelm-gui/src/trash/listing","crates/gui/farhelm-gui/src/update_readout","crates/gui/farhelm-gui/src/update_readout/view","crates/gui/farhelm-gui/src/welcome","crates/gui/farhelm-gui/src/whats_new","crates/gui/farhelm-gui/tests/fixtures/terminal"]

[[owns]]
path = "crates/gui/farhelm-gui/src/agent_startup.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/assets.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/bootstrap.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/demo_video.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/lib.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/main_view_tests.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/main_view.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/root.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/sidebar.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "crates/gui/farhelm-gui/src/test_support.rs"
tag = "permanent"
reason = "stays in crates/gui/farhelm-gui/src"

[[owns]]
path = "docs/gpui/screenshot-scenes.json"
tag = "permanent"
reason = "the GUI screenshot scenes the app renders"

[[owns]]
path = "docs/gui-agent.md"
tag = "permanent"
reason = "how agents drive the GPUI app to verify GUI changes; stays in docs/"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "32 rule summaries come to 3.4 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# The GPUI app

What the desktop binary (`crates/farhelm-desktop`), the GPUI app's one consumer, may rely on and must do when it starts
the app through the bootstrap (`crates/gui/farhelm-gui/src/bootstrap.rs`). How the app's own parts fit together is in
this module's INTERNALS; the agent feature's build guard is the shared test-automation-bridge contract.

## Summary

- R-ZD3T1: Desktop integration is area code the bootstrap calls at fixed points, passing the host's values through
  uninterpreted.
- R-S2A5M: The desktop menus install last, after every key binding.
- R-HVJ4R: The window's saved frame is read before the window opens; an agent run's window size wins over it.
- R-4GQ1R: The updater is handed over before the window opens.
- R-RNTF5: Second launches are handed over only once the window is open, when the Mac app also asks once to come to the
  front.

## Rules

### R-ZD3T1: Desktop integration hangs off the bootstrap

The desktop integration (menus, quitting when the main window closes, the window's saved frame, its title band, the
notices, the updater and second launches) is area code the bootstrap calls at fixed points. The bootstrap passes the
host's values through without interpreting them. The fixed points that carry an ordering obligation are the rules below.

enforced_by: review

### R-S2A5M: Menus install after the key bindings

The desktop integration's menus install last, after every key binding: GPUI's `set_menus` captures the shortcuts it
shows once, when it runs, so a key bound afterwards never shows in a Mac menu.

Why: a Mac menu reads the shortcuts it shows once, when it is set.

enforced_by: review

### R-HVJ4R: The saved frame is in place for the first frame

The window's saved frame is read before the window opens, so the first frame is already in place. An agent run's window
size wins over the saved frame.

enforced_by: test:crates/gui/farhelm-gui/src/bootstrap.rs::a_restored_frame_is_where_the_main_window_opens,
test:crates/gui/farhelm-gui/src/bootstrap.rs::an_agent_window_size_wins_over_a_restored_frame

### R-4GQ1R: The updater is known to the first frame

The updater is handed over before the window opens too, so the first frame already knows whether one runs.

enforced_by: review

### R-RNTF5: Second launches wait for the window

The source of second launches is handed over only once the window is open, since bringing the window forward needs the
window. At that same point the Mac app asks once to become the active app with its window in front.

Why: macOS activates only an app Launch Services opened and GPUI never asks on the app's behalf, so a binary started
from a terminal would otherwise open behind the app in front.

enforced_by: test:crates/gui/farhelm-gui/src/desktop/tests.rs::the_mac_brings_the_main_window_forward_at_startup,
test:crates/gui/farhelm-gui/src/desktop/tests.rs::each_second_launch_activates_the_main_window_with_its_token
