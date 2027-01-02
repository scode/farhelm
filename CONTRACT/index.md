+++
summary = "The repository: the product spec (CONTRACT parts), global principles, the not-a-bug review policy and the concern triggers."
mixed = ["."]

[[owns]]
path = ".gitignore"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "AGENTS.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "BUGS_BURNDOWN.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "BUGS.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "dprint.json"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "FLAKES_ARCHIVE.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "FLAKES.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "LICENSE"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "SPEC.md"
tag = "permanent"
reason = "stays in .; the stub pointing at the module spec tree"

[[owns]]
path = "THIRD_PARTY_NOTICES.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "TODO.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "TRIAGE_OUTCOMES_ARCHIVE.md"
tag = "permanent"
reason = "stays in ."

[[owns]]
path = "TRIAGE_OUTCOMES.md"
tag = "permanent"
reason = "stays in ."

[[trigger]]
name = "window-frame-facts"
question = "Does this change which display, position trust, or window state the window side reports, or where it opens the window, which the desktop crate's frame keeper decides from?"
paths = ["crates/gui/farhelm-gui/src/desktop.rs"]
open = ["crates/farhelm-desktop/INTERNALS.md"]

[[trigger]]
name = "template-checkout-preview"
question = "Do template edits still invalidate pending checkout previews just like hand edits?"
content = ["preview_generation", "reset_checkout_numbering"]
open = ["crates/gui/farhelm-gui/src/templates/INTERNALS.md"]

[[trigger]]
name = "launcher-template-presentation"
question = "Does a launch press still require a frame showing the last applied template batch?"
paths = [
  "crates/gui/farhelm-gui/src/launcher/view.rs",
  "crates/gui/farhelm-gui/src/launcher/view/search/start.rs",
  "crates/gui/farhelm-gui/src/launcher/view/hook_question.rs",
]
open = ["crates/gui/farhelm-gui/src/templates/INTERNALS.md","crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md"]

[[trigger]]
name = "cached-session-rows"
question = "Can the helm still read the session rows it cached before an upgrade?"
paths = ["crates/farhelm-proto/src/lib.rs","crates/farhelm-helm/src/store.rs"]
open = ["crates/farhelm-helm/src/session_list/INTERNALS.md"]

[[trigger]]
name = "recovery-card-retention"
question = "Does the pane keep the tab set long enough to guard the next close shortcut?"
paths = ["crates/gui/farhelm-gui/src/terminal/set.rs"]
open = ["crates/gui/farhelm-gui/src/session_pane/INTERNALS.md"]

[[trigger]]
name = "supervisor-wire"
question = "Does this change what an older or newer helm or supervisor sends or accepts (messages, framing, the hello, the grid stream, the direct-agent stream, stored launches)?"
paths = ["crates/farhelm-proto/grid-fixtures/**","crates/farhelm-proto/src/grid.rs","crates/farhelm-proto/src/grid/**","crates/farhelm-proto/src/grid_tests.rs","crates/farhelm-proto/src/direct_agent.rs","crates/farhelm-proto/src/direct_agent/**","crates/farhelm-proto/src/lib.rs","crates/farhelm-proto/src/io.rs","crates/farhelm-proto/src/version.rs","crates/farhelm-proto/src/tcp_relay.rs","crates/farhelm-proto/src/session_ref.rs","crates/farhelm-proto/src/github_checkout.rs","crates/farhelm-proto/src/time.rs","crates/farhelm-proto/src/environment.rs","crates/farhelm-proto/src/recipes.rs","crates/farhelm-proto/src/launch.rs","crates/farhelm-proto/src/launcher.rs","crates/farhelm-proto/src/session_launch.rs","crates/farhelm-proto/src/command_shell.rs","crates/farhelm-proto/src/conversation.rs","crates/farhelm-proto/src/yolo.rs","crates/farhelm-proto/src/custom_agents.rs","crates/farhelm-proto/src/tensorlake/**","crates/farhelm-supervisor/src/direct_agent/runtime.rs","crates/farhelm-supervisor/src/service/direct_stream.rs"]
open = ["crates/farhelm-proto","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/launch","crates/SHARED/agent-relay.md","crates/SHARED/agent-credentials.md","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md","crates/farhelm-helm/src/sessions","durability-and-upgrades"]

[[trigger]]
name = "terminal-attach-refusal"
question = "Independently of the advice shown, does the distinction between a terminal Farhelm will keep checking and one that needs a new adoption attempt still hold?"
paths = ["crates/farhelm-supervisor/src/service/handlers.rs","crates/farhelm-supervisor/src/hosts/terminal.rs"]
open = ["crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md"]

[[trigger]]
name = "terminal-host-wire"
question = "Does this change what a running terminal host, its client tag, the client's hello negotiation, adoption and replay, or a stored terminal snapshot means to a newer or older build? (spec-for lists crates/terminal-host/SPEC.md in full when this opens crates/terminal-host.)"
paths = ["crates/terminal-host/**","crates/farhelm-supervisor/src/hosts/tag.rs","crates/farhelm-supervisor/src/hosts/client.rs","crates/farhelm-supervisor/src/hosts/lifecycle.rs","crates/farhelm-supervisor/src/hosts/terminal.rs","crates/farhelm-supervisor/src/hosts/terminal/checkpoint.rs","crates/farhelm-supervisor/src/service/core/host_handover.rs","crates/farhelm-supervisor/src/service/core/host_reclaim.rs","crates/farhelm/tests/e2e/host_reclaim.rs","crates/farhelm-supervisor/tests/fixtures/host-tag/**","crates/farhelm-terminal-emulator/src/snapshot/**","crates/farhelm-terminal-emulator/tests/fixtures/snapshots/**"]
open = ["crates/terminal-host","crates/agent-host","crates/farhelm-supervisor/src/hosts","crates/farhelm-terminal-emulator","SHARED/running-sessions.md","durability-and-upgrades"]
content = ["TAG_VERSION","SPEC_VERSION"]

[[trigger]]
name = "agent-host-wire"
question = "Does this change what a running agent host, its protocol, its child spec or its journal means to a newer or older build, or what it shares byte for byte with the terminal host? (A running agent host outlives every release, as a terminal host does.)"
paths = ["crates/agent-host/**","crates/farhelm-supervisor/src/hosts/stop.rs","crates/farhelm-supervisor/src/hosts/client.rs","crates/farhelm-supervisor/src/hosts/lifecycle.rs","crates/farhelm-supervisor/src/hosts/agent_client.rs","crates/farhelm-supervisor/src/hosts/spawn.rs","crates/farhelm-supervisor/src/direct_agent/checkpoint.rs","crates/farhelm-supervisor/src/direct_agent/checkpoint/**","crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/**","crates/farhelm-teststate/src/hosts.rs","crates/farhelm/tests/agent_host_entry.rs","crates/farhelm/tests/terminal_host_support/mod.rs"]
open = ["crates/agent-host","crates/terminal-host","crates/farhelm-supervisor/src/hosts","SHARED/running-sessions.md","durability-and-upgrades"]

[[trigger]]
name = "release-site-and-web"
question = "Does this change what the app or helm fetches from get.farhelm.io or farhelm.io, or what the feedback endpoint accepts?"
paths = ["crates/farhelm-desktop/src/updater/advisories.rs","crates/farhelm-desktop/src/whats_new.rs","crates/farhelm-helm/src/network_announcements.rs","website/feedback/**","website/api/feedback.js","website/scripts/release-notes.mjs",".github/workflows/sign-sums.yml","scripts/check-release-archive.py"]
open = ["SHARED/release-site.md","website","app-updates","feedback-announcements-help","crates/farhelm-helm/src/notices","crates/farhelm-desktop/src/updater"]
content = ["get\\.farhelm\\.io","farhelm\\.io/(api|whats-new|latest|advisories|announcements)"]

[[trigger]]
name = "shared-supervisor-plumbing"
question = "Does this change behavior a supervisor rule governs through the crate the helm and the supervisor share: the state directory's mode and the socket in it, the credential and token files read at each spawn, or the private files the launch path writes?"
paths = ["crates/farhelm-common/src/lib.rs","crates/farhelm-common/src/supervisor_socket.rs","crates/farhelm-common/src/recipe_credentials.rs","crates/farhelm-common/src/github_token.rs","crates/farhelm-common/src/files.rs"]
open = ["crates/farhelm-supervisor","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/launch/INTERNALS.md"]

[[trigger]]
name = "helm-dials-supervisor"
question = "Does this change how the helm dials a supervisor on its own machine, or what it reports when nothing answers there?"
paths = ["crates/farhelm-common/src/supervisor_socket.rs"]
open = ["crates/farhelm-helm/src/manager/INTERNALS.md"]

[[trigger]]
name = "codex-endpoint-snapshot"
question = "Does this change how a Codex API endpoint and its bearer reach a spawned agent from the credentials snapshot?"
paths = ["crates/farhelm-common/src/recipe_credentials.rs"]
open = ["harness-codex"]

[[trigger]]
name = "shared-terminal-host-names"
question = "Does this change where terminal or agent hosts live under the state directory, or how long a stop waits for one, as the supervisor's host rules and the helm's provisioning both rely on?"
paths = ["crates/farhelm-common/src/terminal_hosts.rs"]
open = ["crates/farhelm-supervisor/src/hosts"]

[[trigger]]
name = "shared-escape-table"
question = "Does this change which characters shown text spells out or a check refuses, which the GUI's components module specifies but the protocol crate's table decides for the desktop app and the command line?"
paths = ["crates/farhelm-proto/src/text.rs","crates/farhelm-proto/src/custom_agents.rs","crates/farhelm-proto/src/launcher.rs","crates/farhelm/src/render.rs"]
open = ["crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/components/INTERNALS.md"]

[[trigger]]
name = "updater-readout"
question = "Does this change what the version readout's hover says, its warning mark, or how long an update outcome shows, which the GUI's desktop module specifies but the updater decides?"
paths = ["crates/farhelm-desktop/src/updater.rs"]
open = ["crates/gui/farhelm-gui/src/desktop/INTERNALS.md"]

[[trigger]]
name = "sandbox-ssh-readiness"
question = "Does the setup command still let a new sandbox wait for SSH before admitting its paths?"
paths = ["crates/farhelm-helm/src/provisioning/tensorlake_backend.rs"]
content = ["wait_sandbox_ssh", "R-40V4W"]
open = ["crates/farhelm-helm/src/tensorlake/INTERNALS.md"]

[[trigger]]
name = "persisted-state"
question = "Does this change what survives a restart, or what an older or newer build reads back: a schema, a file format, a state-directory layout, or the meaning of stored data (a changed default counts)?"
paths = ["crates/farhelm-helm/src/store.rs","crates/farhelm-helm/src/store/**","crates/farhelm-helm/src/preferences.rs","crates/farhelm-helm/src/ensure.rs","crates/farhelm-helm/src/templates.rs","crates/farhelm-helm/src/custom_agents.rs","crates/farhelm-helm/src/ntfy.rs","crates/farhelm-helm/src/environment/recipes.rs","crates/farhelm-helm/tests/fixtures/helm-v26.sql","crates/farhelm/tests/fixtures/helm-v26.db","crates/farhelm-proto/src/session_launch.rs","crates/farhelm-proto/src/voice.rs","crates/farhelm-proto/src/ntfy.rs","crates/farhelm-proto/src/recipes.rs","crates/farhelm-proto/src/custom_agents.rs","crates/farhelm-supervisor/src/store.rs","crates/farhelm-common/src/lib.rs","crates/farhelm-common/src/db.rs","crates/farhelm-common/src/files.rs","crates/farhelm-supervisor/src/working_copies.rs","crates/farhelm-supervisor/src/spare_checkouts.rs","crates/farhelm-supervisor/src/checkout_trash.rs","crates/farhelm-supervisor/tests/fixtures/supervisor-v*.sql","crates/farhelm-supervisor/src/launch.rs","crates/farhelm-supervisor/src/service/launch_artifacts.rs","crates/farhelm-supervisor/src/managed_supervisor.rs","crates/farhelm-desktop/src/state.rs","crates/farhelm-desktop/src/window_state.rs","crates/gui/farhelm-gui/src/voice/files.rs"]
open = ["crates/farhelm-helm/src/store","crates/farhelm-supervisor/src/store","durability-and-upgrades","settings-and-preferences"]
content = ["CREATE TABLE","ALTER TABLE","DROP TABLE","PRAGMA","user_version","SCHEMA_VERSION","WINDOW_STATE_VERSION","PREPARATION_STATE_VERSION","serde\\((default|rename|alias)"]

[[trigger]]
name = "voice-preference-validation"
question = "Do saved voice values, export and import still use the same validation?"
paths = ["crates/farhelm-proto/src/voice.rs"]
open = ["crates/farhelm-helm/src/preferences/INTERNALS.md"]

[[trigger]]
name = "direct-agent-home"
question = "Does returning home preserve direct-agent focus forwarding and keyboard traversal?"
content = ["drawn_home"]
open = ["crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md"]

[[trigger]]
name = "persistent-hook-capture"
question = "Does the installed command still attribute reports to the agent and arm the setup diagnostic?"
paths = ["crates/farhelm-supervisor/src/agent_kind/grok.rs","crates/farhelm-supervisor/src/agent_kind/antigravity.rs","crates/farhelm-supervisor/src/agent_kind/persistent_hooks.rs"]
open = ["crates/farhelm-supervisor/src/service/capture/INTERNALS.md"]

[[trigger]]
name = "screen-reader-choice"
question = "Does a session still get the screen reader its stored launch calls for, and does the reading still mean what the status rules say?"
paths = ["crates/farhelm-supervisor/src/agent_kind/screen_reader.rs"]
open = ["crates/farhelm-supervisor/src/service/status/CONTRACT.md","crates/farhelm-supervisor/src/service/status/INTERNALS.md"]

[[trigger]]
name = "running-sessions"
question = "Could a session started by an older farhelm, or a resumed conversation, hand this build something it no longer accepts, or reach a path this change moves or deletes?"
paths = ["crates/farhelm/src/**","crates/farhelm-supervisor/src/launch.rs","crates/farhelm-supervisor/src/agent_kind/**","crates/farhelm-supervisor/src/procs.rs","crates/farhelm-supervisor/src/procs/**","crates/farhelm-supervisor/src/pi_extension.rs","crates/farhelm-supervisor/assets/**","crates/farhelm-supervisor/src/hook_report.rs","crates/farhelm-supervisor/src/version_lock.rs","crates/farhelm-supervisor/src/session_hold.rs","crates/farhelm-supervisor/src/app_bundle.rs","crates/farhelm-supervisor/src/service/core/host_restart.rs","crates/farhelm-supervisor/src/service/core/host_handover.rs","crates/farhelm-supervisor/src/service/core/host_reclaim.rs","crates/farhelm-supervisor/src/hosts/terminal.rs","crates/farhelm-helm/src/units.rs","crates/farhelm-helm/units/**","scripts/install.sh","crates/terminal-host/**","crates/agent-host/**","crates/farhelm-supervisor/src/direct_agent/**","crates/farhelm-supervisor/src/service/core/direct_agents.rs","crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/**"]
open = ["SHARED/running-sessions.md","crates/terminal-host/CONTRACT.md","crates/agent-host/CONTRACT.md","crates/farhelm-supervisor/src/direct_agent","durability-and-upgrades"]
content = ["FARHELM_(AGENT_ID|SESSION_ID|SESSION_TOKEN|SUPERVISOR_SOCK|TAB_ID|SESSION_START_PATH|GOOSE_[A-Z_]+|OMP_REPORTER_EXE|PI_REPORTER_EXE|LAUNCH_[A-Z_]+|WRAPPED_CHILD_[A-Z_]+)","internal (hook|goose-hook|version-lock|hold|keep-version|launch|stop-terminal-hosts|stdio|tab-shell|terminal-host|agent-host|agent-stdio)"]

[[trigger]]
name = "install-script"
question = "Does the installer verify the right checksums, hand locked work to the downloaded release and install where the Mac updater expects it?"
paths = ["scripts/install.sh"]
open = ["crates/farhelm-supervisor/src/installation/CONTRACT.md","releasing/INTERNALS.md","crates/farhelm-desktop/src/updater/CONTRACT.md"]

[[trigger]]
name = "installer-updater-layout"
question = "Does this change what the installer writes, what the updater or uninstall reads, what a release publishes, or what an older installer or app expects to find?"
paths = ["scripts/install.sh","scripts/test-install-sh.sh","scripts/fixtures/install-v*.sh","scripts/test-uninstall.py","scripts/build-desktop-binary.sh","scripts/check-release-archive.py","scripts/check-static-elf.sh","crates/farhelm-supervisor/src/installation/**","crates/farhelm-supervisor/src/app_bundle.rs","crates/farhelm-supervisor/src/version_lock.rs","crates/farhelm-supervisor/src/session_hold.rs","crates/farhelm-supervisor/src/managed_supervisor.rs","crates/farhelm-desktop/src/updater.rs","crates/farhelm-desktop/src/updater/**","crates/farhelm-desktop/src/bundle.rs","crates/farhelm-desktop/tests/fixtures/**","crates/farhelm/src/uninstall.rs","crates/farhelm/src/uninstall/**","crates/farhelm-proto/src/version.rs","packaging/**",".github/workflows/release*.yml",".github/workflows/sign-sums.yml",".github/workflows/rehearse.yml","releasing/payloads.py","releasing/candidate.py","releasing/github_release.py","crates/farhelm-helm/src/provisioning/release_payloads.rs","crates/farhelm-helm/src/provisioning/payloads.rs","crates/farhelm-helm/src/provisioning/assets.rs","crates/farhelm-helm/build.rs","crates/farhelm-helm/tests/fixtures/release/**"]
open = ["SHARED/mac-bundle-layout.md","SHARED/updater-installer.md","SHARED/release-site.md","install-local","app-updates"]
content = ["Contents/(MacOS|Versions)","running-version","Applications/Farhelm\\.app","farhelm-app-v","FARHELM_INSTALL_","exit 7[4-6]","SHA256SUMS","minisig","HANDOFF_FLOOR","UPGRADE_FLOOR"]

[[trigger]]
name = "mac-title-band-measurements"
question = "Does the Mac release test still check title-band drags, zoom, restoration and control presses against the app's rules?"
paths = ["releasing/mac-vm-test/window_geometry.py","releasing/mac-vm-test/test_window_geometry.py","releasing/mac-vm-test/checkpoint_contract.py","releasing/mac-vm-test/guest_tester.py","releasing/mac-vm-test/skydive_commands.py","releasing/mac-vm-test/skydive_assignment.py"]
open = ["desktop-chrome-and-ui","crates/gui/farhelm-gui/src/desktop/CONTRACT.md"]

[[allowance]]
file = "CONTRACT/open-url-and-tunnels.md"
kind = "size"
reason = "R-47Y29 keeps the approved Mac rules for early reveals and menu activation alongside the existing refusal and Linux gap"

[[allowance]]
file = "CONTRACT/security.md"
kind = "size"
reason = "the size limits on configuration bundles, in the wording the maintainer approved for R-GTD84, take the part past 25.0 KB"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "the cross-cutting principles, review policy and six concern triggers, one reviewable promise per rule; not folded to fit"

[[allowance]]
file = "CONTRACT/global.md"
kind = "size"
reason = "the always-read product constraints with their exceptions and accepted gaps kept whole; not folded to fit"

[[allowance]]
file = "CONTRACT/attachments.md"
kind = "size"
reason = "R-DMFXM distinguishes the original clipboard size from the terminal's encoded input budget alongside paste routing and filtering"

[[allowance]]
file = "CONTRACT/attachments.md"
kind = "summary"
reason = "when an uploaded path is shown and not typed, in the summary wording the maintainer approved for R-FSQB0, R-PGWZB and R-ZQQ17, takes the part just past the 5.0 KB summary cap"

[[allowance]]
file = "CONTRACT/harness-grok.md"
kind = "size"
reason = "Grok's lasting folder and repository trust, including the scope and limits in R-NGR7Y, takes the part past 25.0 KB"

[[allowance]]
file = "CONTRACT/harness-grok.md"
kind = "summary"
reason = "two Grok generations in one part, with Grok Build's Waiting rule and accepted Restart gaps in the summary, take it just past the 5.0 KB summary cap"

[[allowance]]
file = "CONTRACT/keyboard-focus.md"
kind = "size"
reason = "the focus rulebook is 56 rules, one per reviewable promise; about 55 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/keyboard-focus.md"
kind = "summary"
reason = "56 rule summaries come to about 11 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/notifications-alerts.md"
kind = "size"
reason = "what counts as a host's silent first list, with its accepted gaps kept whole, takes the part just past 25.0 KB"

[[allowance]]
file = "CONTRACT/notifications-notices.md"
kind = "size"
reason = "what the dropped-conversation notification says for each kind of session, with its accepted gap kept whole, takes the part past 25.0 KB"

[[allowance]]
file = "CONTRACT/checkouts-trash.md"
kind = "size"
reason = "archiving, the Trash button and dialog and permanent cleanup in one part, with the tests that pin their rules, take the part just past 25.0 KB"

[[allowance]]
file = "CONTRACT/voice-dictation.md"
kind = "size"
reason = "every way a recording can end, with the test that keeps the speech for each, takes the part just past 25.0 KB"

[[allowance]]
file = "CONTRACT/voice-dictation.md"
kind = "summary"
reason = "the summaries name every exception that would make them false on their own (what throws speech away, what starts a microphone, what may be missing), which takes the part past the 5.0 KB summary cap"

[[allowance]]
file = "CONTRACT/process-cleanup.md"
kind = "size"
reason = "the limits of scoped and unscoped cleanup, each with its accepted gaps kept whole, take the part just past 25.0 KB"

[[allowance]]
file = "CONTRACT/process-cleanup.md"
kind = "summary"
reason = "the rules on confirmed cleanup, in the summary wording the maintainer approved with plan require-systemd-linux, take the part just past the 5.0 KB summary cap"

[[allowance]]
file = "CONTRACT/destructive-consent.md"
kind = "summary"
reason = "the expanded consent rules including R-9BG71 and R-BTHWQ take the part 3268 bytes past the 5.0 KB summary cap"

[[allowance]]
file = "CONTRACT/sessions-restart.md"
kind = "size"
reason = "Restart spans every harness and both supervisors; 49 rules, 28.6 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/sessions-restart.md"
kind = "summary"
reason = "49 rule summaries come to 9.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/agent-cli-approvals.md"
kind = "size"
reason = "79 approval rules, one per reviewable promise (who decides, same-host grant, card layout and content, waits, YOLO and prefix gates); 42.7 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/agent-cli-approvals.md"
kind = "summary"
reason = "79 rule summaries come to 12.4 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/agent-cli-core.md"
kind = "size"
reason = "81 rules covering every agent verb, discovery, the manual, no session hierarchy and the read-side acceptance; 37.8 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/agent-cli-core.md"
kind = "summary"
reason = "81 rule summaries come to 12.0 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/agent-cli-launch.md"
kind = "size"
reason = "72 rules, one per reviewable promise, across launch flags, keyed retries, prompts, template writes and host requests. At 39.1 KB the part exceeds the 25 KB budget."

[[allowance]]
file = "CONTRACT/agent-cli-launch.md"
kind = "summary"
reason = "72 rule summaries come to 11.4 KB, over the 5.0 KB summary cap for a product part. Left for summary maintenance."

[[allowance]]
file = "CONTRACT/app-updates.md"
kind = "size"
reason = "57 rules covering schedule, verification, advisories, readout, on-demand checks and What's new; 31.7 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/app-updates.md"
kind = "summary"
reason = "57 rule summaries come to 9.2 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/checkouts.md"
kind = "size"
reason = "114 rules, one per reviewable promise; 50.9 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/destructive-consent.md"
kind = "size"
reason = "the consent guards with their maintainer-confirmed exceptions kept whole; 25.5 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/direct-agents.md"
kind = "size"
reason = "The slash-command, mid-turn and queued-prompt cases, the ask bar's guard and draft obligations and the timing rules across gaps and reattachment with their enforcing tests exceed the 25 KB part budget."

[[allowance]]
file = "CONTRACT/direct-agents.md"
kind = "summary"
reason = "The summary exceeds 5 KB to keep the reply boundary, the three elapsed times and when to omit them visible alongside the existing command, queue and approval exceptions."

[[allowance]]
file = "CONTRACT/checkouts.md"
kind = "summary"
reason = "114 rule summaries come to 17.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/desktop-chrome-and-ui.md"
kind = "size"
reason = "80 rules, one per reviewable promise; 40.8 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/desktop-chrome-and-ui.md"
kind = "summary"
reason = "80 rule summaries come to 11.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/durability-and-upgrades.md"
kind = "size"
reason = "53 rules spanning restarts, reboots, mixed versions, the upgrade floor, legacy sessions and the terminal kind; 33.0 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/durability-and-upgrades.md"
kind = "summary"
reason = "53 rule summaries come to 8.8 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/environments-containers.md"
kind = "size"
reason = "the container session feature spec is 74 rules (hosts, images, launch, Delete, Suspend, leftovers, retired sessions); 38.4 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/environments-containers.md"
kind = "summary"
reason = "74 rule summaries come to 10.9 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/environments-recipes.md"
kind = "size"
reason = "79 rules (catalog, credential delivery, list, editor, builds, preparation, unowned sandboxes); 45.7 KB; splitting means redrawing the part map"

[[allowance]]
file = "CONTRACT/environments-recipes.md"
kind = "summary"
reason = "79 rule summaries come to 12.6 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/environments-sandbox-sessions.md"
kind = "size"
reason = "82 rules covering launch, failure, idling, Delete and the seal, bounded replies and Suspend; 40.1 KB; splitting means redrawing the part map"

[[allowance]]
file = "CONTRACT/environments-sandbox-sessions.md"
kind = "summary"
reason = "82 rule summaries come to 11.7 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/file-links.md"
kind = "size"
reason = "38 rules across detection, hover, three click gestures, file-type warnings, trust and power loss; 28.4 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/file-links.md"
kind = "summary"
reason = "39 rule summaries come to 6.7 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/hosts-connection.md"
kind = "size"
reason = "76 host-connection rules (reaching hosts, registry, identity, ownership, Tailscale, settings, SSH sign-in); 38.4 KB, over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/hosts-connection.md"
kind = "summary"
reason = "76 rule summaries come to 12.0 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/hosts-provisioning.md"
kind = "size"
reason = "setup, Update, automatic updates and uninstall in 53 rules; 29.0 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/hosts-provisioning.md"
kind = "summary"
reason = "53 rule summaries come to 8.8 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/hosts-ui.md"
kind = "size"
reason = "68 rules, one per reviewable promise; 45.3 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/hosts-ui.md"
kind = "summary"
reason = "68 rule summaries come to 10.3 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/install-local.md"
kind = "size"
reason = "89 rules, one per reviewable promise; 40.3 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/install-local.md"
kind = "summary"
reason = "90 rule summaries come to 14.0 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/launch-agent-options.md"
kind = "size"
reason = "76 rules, one per reviewable promise; 39.1 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/launch-agent-options.md"
kind = "summary"
reason = "76 rule summaries come to 11.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/launcher-composer.md"
kind = "size"
reason = "44 rules, one per reviewable promise; 26.6 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/launcher-composer.md"
kind = "summary"
reason = "44 rule summaries come to 7.0 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/launcher-flow.md"
kind = "size"
reason = "51 rules, one per reviewable promise; 30.5 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/launcher-flow.md"
kind = "summary"
reason = "51 rule summaries come to 7.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/session-creation.md"
kind = "size"
reason = "82 rules, one per reviewable promise; 32.6 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/session-creation.md"
kind = "summary"
reason = "82 rule summaries come to 11.7 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/session-list.md"
kind = "size"
reason = "128 rules, one per reviewable promise; 55.5 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/session-list.md"
kind = "summary"
reason = "128 rule summaries come to 17.6 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/session-status-row.md"
kind = "size"
reason = "72 rules, one per reviewable promise; 39.8 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/session-status-row.md"
kind = "summary"
reason = "72 rule summaries come to 10.6 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/session-view.md"
kind = "size"
reason = "54 rules, one per reviewable promise; 27.7 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/session-view.md"
kind = "summary"
reason = "54 rule summaries come to 8.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/sessions-lifecycle.md"
kind = "size"
reason = "49 rules, one per reviewable promise; 29.8 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/sessions-lifecycle.md"
kind = "summary"
reason = "49 rule summaries come to 7.4 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/templates-quick-launch.md"
kind = "size"
reason = "59 rules, one per reviewable promise; 34.8 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/templates-quick-launch.md"
kind = "summary"
reason = "59 rule summaries come to 8.8 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/tensorlake-hosts.md"
kind = "size"
reason = "61 rules, one per reviewable promise; 29.1 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/tensorlake-hosts.md"
kind = "summary"
reason = "61 rule summaries come to 9.6 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/terminal-core.md"
kind = "size"
reason = "71 rules, one per reviewable promise; 38.1 KB, over the 25.0 KB budget; not folded to fit"

[[allowance]]
file = "CONTRACT/terminal-core.md"
kind = "summary"
reason = "71 rule summaries come to 11.2 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/terminal-tabs.md"
kind = "size"
reason = "32 rules, the close chord's unshown-tab refusal (R-M0DN7) among the longest; 26.0 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/terminal-tabs.md"
kind = "summary"
reason = "32 rule summaries come to 5.4 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/agent-cli-environments.md"
kind = "summary"
reason = "37 rule summaries come to 5.9 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/agent-integration.md"
kind = "summary"
reason = "41 rule summaries come to 7.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/checkouts-trash.md"
kind = "summary"
reason = "47 rule summaries come to 7.3 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/environments-credentials.md"
kind = "size"
reason = "how Git uses a host's chosen GitHub token, with its accepted gaps, in the wording the maintainer approved for R-AJ5AV, takes the part past 25.0 KB"

[[allowance]]
file = "CONTRACT/environments-credentials.md"
kind = "summary"
reason = "40 rule summaries come to 7.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/feedback-announcements-help.md"
kind = "summary"
reason = "47 rule summaries come to 6.5 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/harness-codex.md"
kind = "size"
reason = "34 rules on Codex launches, the per-session profile, credentials, trust and hooks, with the exceptions that saved launches keep; 25.8 KB, just over the 25 KB part budget"

[[allowance]]
file = "CONTRACT/harness-codex.md"
kind = "summary"
reason = "38 rule summaries come to 6.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/helm-connection.md"
kind = "summary"
reason = "37 rule summaries come to 5.9 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/hosts-supported-setup.md"
kind = "summary"
reason = "31 rule summaries come to 5.4 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/notifications-alerts.md"
kind = "summary"
reason = "40 rule summaries come to 6.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/notifications-notices.md"
kind = "summary"
reason = "56 rule summaries come to 8.2 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/open-url-and-tunnels.md"
kind = "summary"
reason = "39 rule summaries come to 6.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/security.md"
kind = "summary"
reason = "41 rule summaries come to 7.1 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/settings-and-preferences.md"
kind = "summary"
reason = "34 rule summaries come to 5.6 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/templates.md"
kind = "size"
reason = "46 rules, one per reviewable promise. At 41.0 KB the part exceeds the 25.0 KB budget it crossed when R-FFS9P named every editor text field and the custom model and effort save refusals (2026-12-13). The promises stay separate for review."

[[allowance]]
file = "CONTRACT/templates.md"
kind = "summary"
reason = "46 rule summaries come to 7.9 KB, over the 5.0 KB summary cap for a product part. Left for summary maintenance."

[[allowance]]
file = "CONTRACT/terminal-links.md"
kind = "size"
reason = "43 rules covering web link clicks, hover disclosure, link-text warnings and the clipboard; 25.2 KB, just over the 25 KB part budget once the Wayland paste rule named Enter"

[[allowance]]
file = "CONTRACT/terminal-links.md"
kind = "summary"
reason = "43 rule summaries come to 7.0 KB, over the 5.0 KB summary cap for a product part; left for summary maintenance"

[[allowance]]
file = "CONTRACT/settings-and-preferences.md"
kind = "size"
reason = "the configuration export and import rules (R-5YFKT, R-818J3) took the part just past the 25 KB budget after trimming; one reviewable promise per rule, not folded to fit"

[[allowance]]
file = "CONTRACT/agent-integration.md"
kind = "size"
reason = "41 rules, one per reviewable promise; 25.3 KB, just over the 25 KB part budget once R-MS2CB named the user's explicit override of the blocked-agent instruction (2026-12-17); not folded to fit"
+++

# Farhelm product spec

NOTE: This is a product specification, split into parts. It describes user-observable behavior and deliberately says
nothing about implementation technology (daemon language, terminal substrate, UI framework); how the code delivers each
promise is in the module specs. This file holds the root module's manifest and no rules, and no command routes to it:
the problem statement and the rules for reading the parts are in `global.md`, which everyone reads in full.

Each other file in this directory is one product part. A module declares the parts it implements in its manifest, and
`scripts/spec-for <paths>` lists those parts' summaries for a change; `scripts/spec-for --part <name>` starts from a
part when planning, and `scripts/spec-for --map` lists every part with its scope. A part's summary lines are its
must-read; the rule sections below them carry the nuance.
