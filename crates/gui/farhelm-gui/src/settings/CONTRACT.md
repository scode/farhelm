+++
summary = "The Settings dialog and its sections: shared-preference switches, appearance, terminal, checkouts, file types, notifications (ntfy), credentials, recipes and containers, Tensorlake, per-agent pages with workspace trust, custom agents, the app's own update switch, and search."
depends = ["crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/store"]
wire_depends = ["crates/farhelm-helm/src/notices","crates/farhelm-helm/src/ui_channel"]
implements = ["settings-and-preferences","launch-agent-options","agent-integration","environments-recipes","environments-credentials","environments-containers","tensorlake-hosts","notifications-alerts","checkouts","file-links","app-updates","harness-custom","keyboard-focus","desktop-chrome-and-ui","harness-claude","environments-sandbox-sessions","destructive-consent","terminal-links","open-url-and-tunnels","terminal-core","hosts-provisioning","feedback-announcements-help"]

[[owns]]
path = "crates/gui/farhelm-gui/src/environment_ui.rs"
tag = "move"
reason = "the one exhaustive per-provider UI wording module (AGENTS.md Code rules); environment wording, not harness; moves under settings/ later"

[[owns]]
path = "crates/gui/farhelm-gui/src/settings.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/tests/fixtures/credentials/example-auth.json"
tag = "permanent"
reason = "credential editor test fixture (staged auth file); test fixtures stay under tests/"

[[allowance]]
file = "CONTRACT.md"
kind = "share"
reason = "one rule per ledger obligation with short details; the summary share runs over 32% in a 5 KB file"

[[allowance]]
file = "INTERNALS.md"
kind = "share"
reason = "one rule per ledger obligation, most with one-sentence details; the summary share runs over 28% although the file is under its size budget"
+++

# Settings: contract

What other parts of the desktop app may rely on from the Settings dialog. Add host embeds the recipe editor this module
owns, and the endpoint pickers outside Settings read its credential catalog.

## Summary

**Embedding and pickers**

- R-TTVXZ: Add host embeds the full recipe editor with deletion disabled, chosen by the editor's host rather than
  inferred from delete permission; the editor still owns its draft, requests and leave handling.
- R-C5M7F: The metadata-only credential catalog reader also feeds the endpoint pickers in Settings and Add host, whether
  or not Credentials is mounted; a failed refresh keeps the last good list.

**Leftover sandboxes**

- R-VB603: The leftover-sandbox list keeps the last successful discovery, the current cleanup snapshot and a local-time
  "checked HH:MM".
- R-J1A8Q: With a saved Tensorlake key the leftover-sandbox list stays drawn when empty, with Refresh beside the
  heading, unavailable while a Delete is out.
- R-R2Y93: A successful Tensorlake key Test does not reread the leftover-sandbox list, whether the list was healthy or
  failed; a key saved or a failure fixed elsewhere shows after Refresh or reopening Settings.

**Notifications cards**

- R-84MEN: Settings draws a Blocked agents card above the ntfy alerts card from the one `NtfyAlerts` form, its one read
  and its one Save; there is no second form, route or stored row.

## Rules

### R-TTVXZ: The recipe editor embedded in Add host

Beyond R-Y8MF7: Add host embeds the full recipe editor with deletion disabled. The embedding is chosen by the editor's
host (`Host` in `recipes/editor.rs`: the Recipes section or Add host), never inferred from delete permission; Add host
shows the editor's answers in its own pinned footer (`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs`). While it is
open, the editor replaces Add host's whole body below the existing header (the kind choice hidden), and its answers
replace Add host's own footer buttons rather than scrolling inside the body. The editor still owns the draft, the
requests and the leave handling for Escape and Close (`Editor::leave` and `Editor::dismissal` in
`recipes/editor/leaving.rs`), and Add host keeps that leave handling, the unsaved-changes question included, for its
embedded editor.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::new_recipe_opens_the_editor_with_focus_in_name_and_pins_its_answers,
test:crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs::a_close_while_the_recipe_save_is_out_stays_and_asks_nothing,
review

### R-C5M7F: The credential catalog feeds endpoint pickers

The metadata-only credential catalog reader also populates the endpoint pickers in Settings and in Add host,
independently of whether the Credentials section is mounted. A failed refresh keeps the last good list.

enforced_by: review

### R-VB603: What the leftover-sandbox list keeps

Beyond R-NQXPW: The list (`tensorlake_sandboxes.rs`) keeps the last successful discovery, the current cleanup snapshot,
and a "checked HH:MM" time in the viewer's local time.

enforced_by: test:tensorlake_sandbox_tests.rs::rows_show_their_state_and_cleanup,
test:tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none, review

### R-J1A8Q: The list stays drawn with a saved key

Refines R-R0GSG.

enforced_by: test:tensorlake_sandbox_tests.rs::a_saved_key_reads_the_list_which_says_when_it_found_none

### R-R2Y93: A key Test does not reread the leftover-sandbox list

enforced_by: review

### R-84MEN: The Blocked agents card is part of the ntfy form

Beyond R-8BSR6: The card draws the choice and the criteria for blocked-agent alerts.

enforced_by: review
