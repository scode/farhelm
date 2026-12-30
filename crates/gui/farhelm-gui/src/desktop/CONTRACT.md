+++
summary = "Desktop integration and help surfaces in the GUI: menu bar, quit on main-window close, saved window frame, title band and Linux title bar, Open-Source Notices window, the updater's window side and version readout; the Help menu, Keyboard shortcuts overview, Welcome, What's new, Announcements and Send feedback."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/templates","crates/gui/farhelm-gui/src/voice","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm","crates/farhelm-helm/src/notices","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/ui_channel","website"]
implements = ["desktop-chrome-and-ui","app-updates","feedback-announcements-help","session-view","keyboard-focus","templates-quick-launch","terminal-tabs","attachments","direct-agents","hosts-ui","settings-and-preferences"]
implements_rules = ["R-AM5N4","R-D30DP","R-B37QE","R-07RYQ","R-ZTSHZ","R-MSEN9","R-G9KB0","R-SD8RV"]

[[owns]]
path = "crates/gui/farhelm-gui/src/announcements.rs"
tag = "move"
reason = "(from help) the Announcements dialog; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/announcements/tests.rs"
tag = "move"
reason = "(from help) Announcements tests; move with announcements.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/desktop.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/gui/farhelm-gui/src/feedback.rs"
tag = "move"
reason = "(from help) the Send feedback dialog; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/feedback/tests.rs"
tag = "move"
reason = "(from help) Send feedback tests; move with feedback.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/help_menu.rs"
tag = "move"
reason = "(from help) the Help menu; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/help_menu/tests.rs"
tag = "move"
reason = "(from help) Help menu tests; move with help_menu.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/shortcuts.rs"
tag = "move"
reason = "(from help) the Keyboard shortcuts overview opened from Help; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/shortcuts/tests.rs"
tag = "move"
reason = "(from help) shortcuts overview tests; move with shortcuts.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/update_readout.rs"
tag = "move"
reason = "the desktop updater's state as readout words and marks; belongs in desktop/update_readout/"

[[owns]]
path = "crates/gui/farhelm-gui/src/update_readout/view.rs"
tag = "move"
reason = "version readout view; moves with update_readout.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/update_readout/view/reminder.rs"
tag = "move"
reason = "version readout reminder; moves with update_readout.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/update_readout/view/tests.rs"
tag = "move"
reason = "version readout tests; move with update_readout.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/welcome.rs"
tag = "move"
reason = "(from help) Welcome and the window-start dialog owner; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/welcome/content.rs"
tag = "move"
reason = "(from help) Welcome content; moves with welcome.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/welcome/tests.rs"
tag = "move"
reason = "(from help) Welcome tests; move with welcome.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/whats_new.rs"
tag = "move"
reason = "(from help) upgrade highlights dialog; belongs in desktop/help/"

[[owns]]
path = "crates/gui/farhelm-gui/src/whats_new/tests.rs"
tag = "move"
reason = "(from help) upgrade highlights tests; move with whats_new.rs"

[[owns]]
path = "crates/gui/farhelm-gui/src/whats_new/view.rs"
tag = "move"
reason = "(from help) upgrade highlights view; moves with whats_new.rs"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "33 rule summaries come to 5.5 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Desktop integration in the GUI: contract

What the desktop app (`crates/farhelm-desktop`), the helm and other GUI areas may rely on from the GUI's desktop
surfaces: the window's title band, the build and version readout, and the updater state the readout reads. The updater's
own schedule and state transitions are the desktop crate's; the user-facing update promises are the app-updates part.

## Summary

- R-656ZK: On macOS the sidebar's and the session's top rows are the title band, where a drag moves the window and a
  double-click follows macOS's title-bar double-click setting. Text placed in a band row, and any control there not
  built on `Button`, must be wrapped in `claims_presses` to keep its presses.
- R-43VDK: The client-helm edge has no version hello: the desktop app talks only to the helm it embeds, which is its own
  build.
- R-J3YS3: The updater's published notice identity changes when a request starts or first joins a run, or when an
  unjoined automatic failure qualifies, so a later qualifying failure shows again after dismissal.
- R-MEVRJ: The updater's captured user success is announcement provenance only, not update readiness, and clears with a
  new request, the next run, a restart failure or a changed Installed record.
- R-ABBFH: The development-build test is one predicate in `farhelm-proto`, shared by the window's wording and the helm's
  native release decisions.

## Rules

### R-656ZK: Text in the title band claims its presses

A drag that starts on anything that does not keep its press moves the window. A control built on the component layer's
buttons keeps its presses, but text placed in a band row (a tab's label, a pill, a status) must be wrapped in
`desktop::title_band::claims_presses`, or a drag from it moves the window. So must a control that is not built on
`Button`. Preventing the default claims only an ordinary press, not one that also brings the window forward (R-RXA7R).

enforced_by: test:tests.rs::presses_on_empty_band_background_drag_and_controls_and_text_keep_theirs,
test:tests.rs::the_real_rows_drag_from_their_background_and_leave_their_controls_and_text_alone, review

### R-43VDK: No hello between window and helm

enforced_by: review

### R-J3YS3: The notice identity

Beyond R-KQ5YV (automatic work that no user joins shows no progress), the published state also records whether a user's
successful completion found an update waiting. Repeated requests joining a visible run keep its identity, and its
completion does not increment it again. Nonqualifying automatic failures and Installed-record changes neither create an
identity nor replace a retained failure's reason. A later qualifying automatic failure gets a new identity even for the
same reason.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::notice_identity_survives_coalesced_identical_answers,
test:crates/farhelm-desktop/src/updater.rs::automatic_notice_survives_failed_runs_and_dismissal_until_a_new_qualifying_failure,
test:crates/farhelm-desktop/src/updater.rs::joining_an_automatic_failure_does_not_create_two_notices

### R-MEVRJ: The captured success

The captured success is a user's successful completion that found an update waiting.

enforced_by: test:crates/farhelm-desktop/src/updater.rs::ready_completion_is_captured_only_for_successful_user_checks,
test:crates/gui/farhelm-gui/src/update_readout.rs::ready_announcements_require_a_successful_user_check, review

### R-ABBFH: One development-build predicate

The predicate is in `crates/farhelm-proto/src/version.rs`, so the window's wording and the helm's decisions cannot
classify a build differently.

enforced_by: review
