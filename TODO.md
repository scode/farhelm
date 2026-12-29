# TODO

A running list of things the maintainer wants fixed or built. This is intent, not history: an entry is REMOVED in the
same PR that addresses it, so the file only ever describes what is still wanted. It is not a roadmap and carries no
priorities unless an entry says so itself.

Sixteen buckets, assigned by the maintainer: "definite simplification" is complexity the maintainer has decided to
remove — the decision is made, only the work remains; "planned" holds accepted work to implement later and suppresses
duplicate review triage within each item's stated scope; "plan decisions to revisit" holds the calls made while a plan
ran or landed, often on the maintainer's behalf when a plan blocked, each recording the alternative; "immediate" is what
should be planned right away, ahead of everything in "near term", and the todo planning flow selects its entries by
default; "plan follow-ups" holds the entries that came out of plans (follow-ups asked for in review, leftovers from
reports and landing notes), kept apart from the rest of the work; "near term" is what should be picked up next after
those; "linux support" holds Linux desktop app installation, packaging, and Linux-specific feature work; "tensorlake"
holds Tensorlake sandbox work, split into "v1" (the first non-experimental release) and "v2" (later); "mid term" is
wanted after the near-term work, sooner than "maybe later"; "doc todo" holds documentation work; "tricky bugs" retains
unresolved bug reports and their investigation findings; "deflake" gathers test and harness reliability work, including
CI execution and restoring gates; "broken tests" records tests that fail deterministically, with the failure and the
evidence that it predates any in-flight work; "code cleanup" holds structural code smells from a whole-codebase
assessment, grouped by kind with a suggested order; "maybe later" is wanted but not soon, and may never happen;
"unbucketized" is everything not yet sorted, which carries no implication either way. Within a bucket, no order unless
the bucket explicitly says so.

Known product fixes stay in their product bucket. "Difficult deflake" retains unresolved failures and their
investigation evidence within "Deflake"; that placement does not establish that the cause is test-only. Move a diagnosed
product fix out of "Deflake" rather than changing user-visible behavior as a test correction.

Only a final ``Plan: `plans/queue/<slug>.md`.`` assigns an entry to a queued plan. Use ``From plan `<slug>`.`` for the
origin of a decision or leftover. The picker still offers those entries. An optional ``Effort: `efforts/<slug>.md`.``
links an entry to its larger effort and goes before any assignment (`efforts/AGENTS.md`).

## Definite simplification

## Planned

## Plan decisions to revisit

- **Revisit letting an update shorten the history of existing terminals with very long lines.** Decided on the
  maintainer's behalf on 2026-12-26 because the plan blocked. The new limit counts how much text a terminal keeps, not
  how many rows it takes on screen. After the update it also applies to history kept before it. A terminal full of very
  long lines can then lose its oldest part, up to about half with lines of 400 columns, and shows a notice. At least
  10,000 lines of up to 200 columns always stay. The alternative was to keep the old allowance until the program prints
  something new, which can take much more memory and could bring back output that was already gone. From plan
  `resize-history`.
- **Revisit letting the Trash Delete all fix use about 160 changed lines.** Decided on the maintainer's behalf on
  2026-12-29 because the plan blocked. The triage outcome asked to bring the fix back above about 100 lines. The extra
  room is for tests of a held click, a list still being read and a host that reconnected. The alternative was to keep
  the limit and leave those cases without direct tests, or to defer the fix. From plan `trash-delete-all-snapshot`.
- **Revisit leaving a permission question stuck when a Stop fails.** Decided on the maintainer's behalf on 2026-12-29
  because the plan blocked. If someone answers a chat agent's permission question while a Stop is running and that Stop
  then fails, the answer buttons stay disabled until the chat reconnects or the turn is stopped. This follows the
  2026-12-24 decision to drop the same symptom with another cause. The alternative was to change the chat protocol so
  the app can tell that the answer was refused and offer it again. From plan `idle-chat-stop-reject-message`.
- **Revisit how a terminal finds your reading place again after a Restart.** Decided on the maintainer's behalf on
  2026-12-29 because the plan blocked. When you come back to a session, the terminal says which run of the agent it
  shows. It opens where you were reading if the run is the same, and at the bottom if there is a new one or an older
  host doesn't say. The product council agreed on this with confidence
  (`product-council/decisions/2026-12-29-reading-place-after-restart.md`). The alternative was a smaller change without
  the run: keep your place only if the refusal arrives while Farhelm is still waiting for it, and open at the bottom
  once after any other Restart. From plan `terminal-input-and-scroll`.

## Immediate

- **Recover Antigravity history on Restart.** When Farhelm has no transcript to carry, ask Antigravity to replay the
  saved conversation if it can. Keep ordinary restarts fast. Follow
  [Restart after losing the transcript](efforts/direct-agent-experience.md#restart-after-losing-the-transcript). Effort:
  `efforts/direct-agent-experience.md`. Plan: `plans/queue/antigravity-restart-history.md`.

- **Use Claude Code in Farhelm's agent pane.** Implement a complete conversation on a trusted host using the user's
  installed Claude Code and its own authentication. Include tool decisions, interruption, reconnect and Restart. Follow
  [Planning boundary for Claude](efforts/direct-agent-experience.md#planning-boundary-for-claude). Land this before
  shared conversation history. Effort: `efforts/direct-agent-experience.md`. Plan: `plans/queue/claude-conversation.md`.

## Plan follow-ups

## Near term

- **Let an agent create a host with "Start YOLO sessions without asking" already on.** Support agents being able to
  create a host with the YOLO allow setting turned on immediately on creation. This does not bypass the approval shown
  to the user for the creation. It only lets that approval and that creation have the YOLO flag set from day one.
  Circumstances that prompted this: an agent was asked to add four new worker hosts and start a Claude Code session in
  YOLO mode, with a fresh checkout of the Farhelm repository, on each. It added the first host (Farhelm accepted it
  through the host-add dialog, installed it, and the agent waited for it to connect), then tried to create the session.
  Farhelm refused the YOLO launch and started nothing: the new host "asks before YOLO launches, so an agent may not
  start a YOLO launch … To let agents do this, turn on 'Start YOLO sessions without asking' in [the host]'s settings".
  The agent noted this is a per-host setting it cannot override, so it had to stop and ask the user to turn the setting
  on for that host and then tell it to retry, and to do the same for each of the other three hosts once added, or it
  would hit the same refusal on each. Its only other option was guarded mode (Claude's auto mode), which it can start
  without the setting, but the user had asked for YOLO and the existing executors run that way, so it waited.

- **Review the two-lane desktop channel before moving more commands.** Check how the shared queue limit, per-lane
  watchdog and operation keys interact, and verify the boundaries in `Work::lane()`. Connecting N hosts and opening
  Checkout Trash can send up to 2N reads in quick succession. Revisit the choice to wait for the pushed epoch after a
  delete times out. If a post-delete read reports that removal is finished, another read is pending when the old delete
  reply arrives, and that pending read fails, the can shows removal that already ended for one more recheck interval
  (three seconds). If the first refresh fails before the delete reply arrives, Trash may show the read failure without
  showing the accepted removal.

- **Prepare the new conversation of an Antigravity (Farhelm) `/clear` in the background.** Today the old conversation is
  given up as soon as the agent names a new one, before its permission mode, model and effort are set, so a `/clear`
  that goes wrong halfway can leave a session that only Restart gets out of. Set up the new conversation beside the live
  one, switch when it is ready, and drop it when anything fails. Plan this after experimental Codex (Farhelm), which
  needs the same thing. First check on a real agent that one process keeps two conversations apart, permission mode
  included. Effort: `efforts/direct-agent-slash-and-clear.md`.

- **Make the main agent tab closeable like any other terminal tab.** Allow closing the main agent tab on its own while
  keeping the session and any open shell tabs alive, with Restart/Replace recreating the agent tab and its only special
  status being that it always sits left-most when present. Deferred from `terminal-tab-shortcuts` because it spans the
  protocol, supervisor, helm, desktop UI, and product spec and needs decisions on two design tensions: Replace currently
  deletes the session (killing all shell tabs) while Restart is only available for resumable conversations, and closing
  the last tab needs clear session-deletion vs. recovery-card semantics (including managed checkouts and disposable
  sandboxes).

- **A slow host still delays ordered desktop actions.** The desktop app keeps live updates flowing during host waits.
  Session Stop and Delete, environment Suspend, Resume, Stop and suspend, Delete and Retry-delete, Checkout Trash
  listing and deletion, host checks, Updates and Uninstalls, the sandbox and container lists in Settings with their
  Deletes, and the Tensorlake key Test now run independently of ordered commands. Credential replacement is the next
  candidate. It waits at most 20 seconds total for delivery across hosts, with up to four deliveries in parallel. The
  remaining ordered work is launcher reads and Launch, session Rename, Restart, Replace, tabs and tunnels, the other
  host management, including Delete sandbox or container from the Hosts panel, the list's sort order and the saves in
  Settings. Review the two-lane channel and the operation boundaries before converting more of them. From plan
  `slow-host-async-actions`.

- **Run the desktop app's own supervisor as the same launchd job remote Macs get.** Asked for by the maintainer on
  2026-11-08 while planning remote macOS hosts: once that plan has landed and remote Macs are validated as stable, move
  the local Mac's supervisor from being started detached by the desktop app to the same per-user launchd job, so every
  Mac uses one consistent mechanism. Related: "Let the Mac's supervisor outlive the desktop app" under Maybe later.

- **Reconsider how desktop app settings are stored (consider a separate SQLite database).** Right now, desktop-app-level
  settings outside the helm live in JSON files (`desktop-client.json`, `desktop-window.json`) largely for historical
  reasons rather than a deliberate design choice. Reassess moving desktop-app-level settings into a dedicated SQLite
  database of their own — keeping it separate from `helm.db` so settings that logically belong only to the desktop app
  (such as automatic updates and window state) are not forced into the helm's database — and decide whether any of them
  should later participate in configuration export and import.

- **Improve cross-version schema compatibility for configuration export and import.** The initial `config-export-import`
  plan guarantees imports only between the exact same Farhelm version (cross-version imports warn of undefined behavior
  and run `apply_schema` on a temporary copy if the user clicks through). Making cross-version export and import
  genuinely supported is non-trivial for three main reasons:
  - Exported `helm.db` copies are scrubbed (identity and runtime tables such as `registry_namespace`,
    `helm_creation_build`, and `session_cache` are empty, and `Local.host_identity` is `NULL`), whereas `apply_schema`
    migrations are written and tested against live `helm.db` files. Promising older-to-newer upgrades requires keeping
    every future migration scrubbed-bundle-safe and maintaining historical scrubbed-bundle fixtures to test migrations
    against.
  - Semantic drift inside JSON columns (`launch_templates.fields_json`, `tensorlake_recipes.spec_json`,
    `custom_agents.spec_json`, `ntfy_alerts.config`, `hosts.credentials_json`) can silently misread or drop settings
    across two Farhelm releases that share the same `SCHEMA_VERSION`, without triggering any SQLite migration error.
  - SQLite `apply_schema` upgrades are one-way, so importing a bundle from a newer Farhelm into an older one is never
    supported by schema migration alone and would require an explicit interchange format or forward-compatible
    versioning if downgrades are ever wanted.

- **Handle links split across lines inside box-drawn table cells.** When a URL in the terminal wraps across lines inside
  a bordered table cell (breaking mid-URL before a vertical column separator and continuing on the next line of the
  cell), hovering only highlights and previews the split portion on that line, and clicking it misses the rest of the
  link and opens the wrong or an invalid location.
  - Findings from 2026-12-19 investigation: screenshot inspection showed Farhelm's OSC 8 destination preview panel (bold
    host plus target, no mismatch warning) with the target URI itself already truncated right at the column border
    (`.../permali` on row 2 while `nk/<id>/)` continued un-underlined on row 3). On that build, Farhelm only opened that
    preview panel for OSC 8 program hyperlinks (and Mac remote-localhost tunnel hints), never for plain printed external
    URLs—which proves the program inside the terminal wrapped the cell first and emitted an OSC 8 hyperlink with an
    already-truncated target.
  - Live capture of Codex 0.179.0 via `scripts/agent-tui.py` showed Codex draws borderless `━━━` tables (no vertical `│`
    column borders) and emits the full target URI on both wrapped rows of a table cell, so the broken box-drawn table
    was not Codex—it was likely Claude Code or another box-table TUI.
  - Next step: test Claude Code via `scripts/agent-tui.py` (with maintainer go-ahead for its folder-trust prompt in a
    scratch directory) on a Markdown table containing a wrapped URL, capturing raw PTY output to confirm whether Claude
    Code emits truncated OSC 8 targets (for an upstream bug report rather than overriding explicit OSC 8 targets in
    Farhelm under `R-0E2HJ`). Separately decide whether plain printed (non-OSC 8) URLs wrapped across box-drawn table
    cells also warrant multi-row reconstruction. Printed URLs already stop at box-drawing and block characters.

- **Prompt editor, attachments, and question forms.** Place the cursor at the end of a kept chat draft after switching
  sessions; let only × remove an attached file, show its full name on hover, and keep pasted-N numbering continuous
  across session switches; show the slash-command menu's key hint in the menu itself; fix question-form key hints for
  the Other box, multi-line Shift+Enter, and focused buttons; mark overflowing slash menus and question forms (revealing
  pre-selected options); and add a Copy button to waiting agent permission requests. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/prompt-and-form-ergonomics.md`.

- **Terminal copy key, selection contrast, and scroll continuity.** Bind Ctrl+Shift+C to copy a terminal selection on
  Linux, make selection highlights and hovered-link underlines contrast against light or reversed cells, explain why New
  terminal is disabled while a session action holds it, stop finished file uploads from jumping to the bottom or
  clearing selections, and preserve a scrolled-back terminal's reading place across resizes, text-size steps, history
  resets, reconnects, and session switches. Effort: `efforts/user-experience-tweaks.md`. Plan:
  `plans/queue/terminal-input-and-scroll.md`.

- **Dismissible session errors, unreachable-host Try now, and clearer Restart/Replace refusals.** Let users dismiss
  session error and notice lines from rows and open sessions, stop cancelled renames from leaving unlabelled errors
  behind, show full launch errors in compact and details-bar tooltips, replace "Waiting for supervisor" with
  host-centered wording, add a Try now button sharing live probe feedback and availability with Hosts' Retry on the
  unavailable-session card, and rewrite program-oriented Restart and half-finished Replace refusals into plain next
  steps. Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/session-errors-and-retry.md`.

- **Actionable launcher model, command, and folder validation.** Trim spaces around pasted model IDs (including hand-off
  to a custom agent) and catch invalid model syntax or unsupported OpenCode provider prefixes under Model (explaining to
  leave Model blank via Agent default to use the user's OpenCode setup), show the exact command or resume-command
  validation error in Restart with…, and validate empty, relative, and `~user` folders locally in plain words without
  internal supervisor jargon. Effort: `efforts/user-experience-tweaks.md`. Plan:
  `plans/queue/launcher-validation-errors.md`.

- **Templates dialog visibility, focus, and summaries.** Keep Save as template and Templates dialog refusals visible in
  default-sized windows, focus newly added fields in the template editor, show host names and folders or repositories in
  template list summaries, explain the quick-launch naming dialog, and fix garbled or unnamed template refusal messages.
  Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/template-dialog-polish.md`.

- **Hosts panel details, delete context, and setup errors.** Open the revealed host row's own explanation and remedy
  when following Details from sidebar attention without flipping the global Details switch or unfolding a folded run;
  list unfiltered known session titles on expanded host rows and in environment Suspend and Delete confirmations; add
  Copy buttons to host refusal dialogs and failed setup, Update, or uninstall runs; deduplicate failed setup/update
  messages using human step titles, real menu names, run-only preflight failures, and non-contradictory attach remedies;
  tailor the Mac desktop-app refusal per operation; and distinguish disconnected, stopped-service, retired, and
  unmanaged-service Uninstall refusals with working remedies and Remove guidance. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/hosts-panel-provisioning.md`.

- **Sandbox and container build errors.** Show multi-line recipe build and Podman errors as separate lines instead of
  `<U+000A>` codes, display plain step labels and counts for snapshot builds and failures, name the container host
  machine when a container status check times out, and include the last connection error when a new sandbox or container
  launch times out connecting. Effort: `efforts/user-experience-tweaks.md`. Plan:
  `plans/queue/sandbox-environment-errors.md`.

- **Plain missing-agent, checkout, and stuck-trash errors.** Replace raw launch, Codex home-probe, checkout, and
  Trash-removal errors with plain explanations, print a waiting line when a checkout waits for other work on the same
  repository's cache, show the failing file and current folder path on disk with a copy button when Trash cannot finish
  deleting a folder, and point uncaptured sessions to Restart with… wherever it is offered. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/supervisor-launch-errors.md`.

- **Settings validation visibility, updates, and ntfy setup.** Scroll refused Settings page saves and red-marked
  sections into view, clarify the Hosts panel from Settings → Hosts and in-Settings messages, show update check outcomes
  under Version in Settings → App, focus Name when opening New recipe in Settings, warn when ntfy blocked alerts are on
  without asking agents to report, trim and clarify ntfy setup validation and redirect errors, and replace raw or
  double-escaped Send test refusals with actionable advice. Effort: `efforts/user-experience-tweaks.md`. Plan:
  `plans/queue/settings-and-ntfy-ux.md`.

- **Improve voice dictation pill feedback and withheld-send notices.** Keep the microphone menu open while choosing a
  replacement device (and keep actionable microphone/permission errors readable), avoid showing an empty level bar under
  Reduce Motion or in an inactive window, and tell the user whenever a dictated prompt is inserted without being sent.
  Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/dictation-pill-feedback.md`.

- **Approval card agent names and keyboard scrolling.** Show product agent names and custom agent display names (with
  registration ID as extra detail, restarting the 700 ms answer pause if the displayed name changes) on agent approval
  cards instead of internal slugs, and give overflowing approval card bodies that hold no focusable controls a keyboard
  scroll stop. Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/approval-card-safety.md`.

- **Installer shell/network guidance and Mac startup alerts.** Warn in the Mac installer and desktop login-shell refusal
  when the login shell is not bash or zsh, show the real connection error (and a ~/.curlrc proxy hint when applicable)
  instead of HTTP 000 when get.farhelm.io is unreachable, and retitle and clarify Mac startup failure alerts with the
  background-service log path and reinstall steps. Effort: `efforts/user-experience-tweaks.md`. Plan:
  `plans/queue/installer-startup-guidance.md`.

- - **Session list row actions, groups, ordering, and hover cards.** Keep marked sessions selected when New group… is
    refused, give disabled Restart/Replace accurate single-cause and mixed-cause help, give skipped bulk Suspend, Stop
    and suspend, and Resume sessions plain state-specific reasons, explain why held row-menu metadata items and the held
    mute bell are unavailable, label Pin in group for grouped sessions, hide drag grips when no valid drop destination
    exists (while keeping an active grip drag's grip), sort Title A–Z naturally over ASCII numbers, scroll newly opened
    sessions (or their collapsed group header) into view when opened outside a row activation, and include ended details
    and stale, suspended, or deleting host state in the session hover summary card. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/session-list-row-and-menu-polish.md`.

- **Polish quick switcher, macOS title band, waiting notices, and session pane wording.** Distinguish empty session and
  template catalogs from unmatched searches in the quick switcher and launcher, truncate switcher folders from the start
  with host and full path on hover, honor macOS's title-bar double-click setting, call plain command sessions commands
  without mentioning a conversation, state waiting-detection limits under the Session waiting sound and empty Waiting
  filter, and add an Open Hosts button beside Hosts-naming remedies on unavailable session cards. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/switcher-shortcuts-and-pane-copy.md`.

- - **Clarify supervisor checkout, shell, cleanup, reporter, and Grok diagnostics.** Name checkout paths and settings in
    checkout refusals and vanished-folder Restart errors, use accurate trash or disposable-environment wording in Delete
    checkout notices, remove "agent" misnaming from shell startup, Stop, Delete, and Restart wording, replace raw
    systemd cleanup jargon with plain operation-specific retry advice, surface Pi/OMP reporter setup causes and
    actionable mismatch steps, report concrete Grok version-check failures, and explain undeclared-command Restart
    limits in the session view and launcher. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/supervisor-session-and-checkout-copy.md`.

- - **Improve rail notice context, retry progress, and Checkout Trash diagnostics.** Add recovery remedies and
    hidden-running-session wording to host and fleet session-limit notices, show live "Retrying…" progress (mirrored in
    Checkout Trash) and specific unavailable reasons on Trash Retry now, add ticking relative ages with full local
    timestamps and session context to rail notices, show host and session context plus Copy path for left-behind folders
    in the Delete notice band and rail bell, label unmeasured Trash checkouts and totals "Size unknown" instead of blank
    or "0 B measured · partial", and name blocking sessions when Trash refuses to delete a folder. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/rail-notices-and-checkout-trash.md`.

- - **Launcher search matching, dropdown focus, and app-switch list preservation.** Reopen focused Folder and Repository
    dropdowns on click (and Repository on Up/Down), keep open launcher search results and dropdown lists intact across
    app switches, explain missing controls in empty search messages, match displayed words and `~/` paths under
    `recent:` and folders, match full agent product names and `shell`/`terminal` aliases, offer new environments under
    `host:`, show sandbox recipe size on hover without a label, wrap long Host picker names in New and Clone so state
    stays visible, and fix the managed-checkout guide's repository suggestions description. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/launcher-search-and-lists-polish.md`.

- - **Clarify launcher form controls, refusal diagnostics, and YOLO confirmation wording.** Keep Restart with… controls
    from shifting under a click when a typed model settles, let users edit or copy an applied custom model ID in place,
    name and mark the exact unsupported saved model, effort, or permission choice, explain why a custom command agent
    locks YOLO on (and dim disabled plain-radio text), give agent-specific Restart with… conversation guidance with a
    Replace fallback, mark template rows disabled with a reason while Save as template is open (clearing the refusal on
    close), use neutral setup-changed wording for canceled launches, and match YOLO confirmation answer labels and help
    to Start, Restart, or Replace. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/launcher-form-and-confirm-copy.md`.

- - **Clarify conversation-tracking setup prompts, Replace answers, and shell alias notices.** Explain up front in the
    Grok Build and Antigravity setup prompt and Settings that Restart needs conversation tracking (without claiming
    declining always prevents resuming), use conversation tracking consistently across the prompt, session hint, and
    Settings, match the setup prompt's action labels and hover help (including deletion and background-job warnings) to
    Replace with, and note in Settings' post-clone command help and the launcher's Agent command and Wrapper prefix
    tooltips that login-shell aliases and unexported shell functions are not available. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/agent-hook-and-alias-guidance.md`.

- **Polish template editor keyboard, host list, field focus, and shortcut-key labels** — Explain missing model
  suggestions and add Retry on failed catalog reads, never open an empty + Add field menu, show unavailable hosts with
  accurate phase-based reasons in the editor's Host list, support fresh Enter-to-save in editable one-line editor
  fields, keep typing focus on empty-space clicks in Templates and Rename, scroll the number-key menu in short windows,
  show platform shortcut chords on launcher template rows, and name the unassigned key in shortcut hints and refusals.
  Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/template-editor-and-shortcut-polish.md`.

- - **Host refusals, version-mismatch advice, local-supervisor state, and SSH diagnostics.** Replace internal host
    numbers, raw debug text, and planning or probe jargon in host refusals; name the existing host when adding a
    duplicate machine; point version-mismatch advice to Update in Hosts or updating this computer; align the local
    no-supervisor state with stopped-host status and remedy-first layout; replace removed-duplicate host numbers with
    Retry advice for SSH and non-SSH hosts alike; and surface missing `ssh`, broken `~/.ssh/config`, offline Tailscale
    peer hints, and dropped-connection reasons. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/host-connection-and-ssh-diagnostics.md`.

- - **Hosts panel diagnostics, upload progress, and menu states.** Stop repeating identical connection errors inside
    Hosts details, explain connected Too new hosts in details for keyboard and mouse users, clean up failed-deletion
    lines and menu Retry advice, drop frozen tunnel retry countdowns, disambiguate hosts sharing a short name in
    attention rows and session filters, explain why busy host menu commands are unavailable, show Saving… and held-close
    feedback during Host settings saves, report live received/total bytes during remote binary uploads, and list
    concrete Linux and macOS service-stop commands on separate numbered lines when a host is too old to update in place.
    Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/hosts-panel-status-and-actions.md`.

- - **Container and sandbox settings progress, failure times, and missing recipe names.** Name container hosts by
    display name and list blocking containers when recipe deletion is refused, show Deleting… on the confirmed leftover
    container or sandbox row during deletion, show Checking…, last-checked times, and a local Refresh beside leftover
    containers, add timestamps to failed preparation and snapshot build lines, and show the missing recipe's name in the
    launcher and template editor without misreporting loading or unreadable catalogs. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/container-and-sandbox-settings-ux.md`.

- **Container host and base checks, preparation name clashes, and Tensorlake capacity waits.** Report container images
  that lack systemd clearly and use "container" in container readiness checks, add actionable next steps to container
  host check failures, name the blocking sandbox when a Tensorlake snapshot preparation hits a name clash, and explain
  Tensorlake busy waits, capacity codes, and termination reasons across host creation, snapshot builds, and snapshot
  preparations. Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/environment-provider-diagnostics.md`.

- **Direct-agent chat scrollbar, drag stability, table controls, headings, thoughts, and drawer notices** — Add a
  vertical scrollbar and Jump-to-latest button to overflowing direct-agent conversations, pause tail-following while
  dragging a selection, show timed Copy table confirmation and make wide-table scroll arrows clickable, distinguish
  Markdown heading levels, skip blank lines and format inline emphasis and code in thoughts, explain when earlier
  transcript history was omitted for size, and show accurate empty tool drawer notes and unshown ACP part counts.
  Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/chat-transcript-layout-and-copy.md`.

- - **Plain direct-agent supervisor errors, permission-cancel notices, and setting refusals.** Rewrite direct-agent
    startup-failure errors and closed-stream notices in plain wording with Restart/Replace advice, update the
    lost-connection status line to name Restart where offered or Replace otherwise, replace ACP protocol-jargon notices
    with plain per-part and once-per-run notices and treat pre-initialize non-protocol stdout as startup output, name
    the action and next step in supervisor-cancelled permission warnings, show human setting and choice labels in
    refused or retired setting warnings, and keep refused or unconfirmed model/effort changes visible beside the editor
    (refusing submitted setting values locally while a blocking form waits). Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/chat-supervisor-notices-copy.md`.

- - **Direct-agent prompt refusals, permission waits, slash command help, and question forms.** Name the refused
    prompt's approximate size, limit, and platform paste-as-file shortcut when a prompt is too long; say nothing was
    attached and why when dropping files onto a closed session; explain below queued prompts when they wait on a
    main-agent permission request; make long agent slash-command names and descriptions readable via paragraph hover
    help and bounded wrapping on the highlighted row; place the caret at the end when a question-form text box opens
    with text; and trim leading and trailing whitespace on formatted question-form text fields while leaving plain text
    untouched. Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/chat-prompt-and-form-polish.md`.

- - **Terminal file-path linking, cursor/text-size chrome, reconnect/tab feedback, and file/tunnel errors.** Link
    bracketed, table-bordered, option-assigned, and line-ranged terminal file paths; swap the theme's cursor colors for
    contrast over light backgrounds and disable text-size buttons at 9 and 28 with limit tooltips; explain signal exits
    and stop annotations, show a neutral Reconnecting… band during manual Reconnect, make tab-close refusal and waiting
    lines dismissible, and rewrite New terminal failures without internal IDs or terminal-host jargon; and fix
    direct-agent interrupted attachment wording, show the file name on failed contents copies, identify this computer's
    Downloads folder on local save failures, and name the port and host on failed tunnel opens without helm jargon.
    Effort: `efforts/user-experience-tweaks.md`. Plan: `plans/queue/terminal-links-and-chrome-polish.md`.

- - **Settings refusal scrolling, error reasons, search targets, editor focus, and ntfy guidance.** Keep refused
    Settings controls scrolled into view after departing-page focus recovery, show the helm's actual refusal reason
    beside failed Settings switches and pickers (keeping the session-confirmation warning intact), jump Settings search
    results for choice groups and catalog/leftover lists to their controls or groups (and reveal the Credentials
    overview when an editor is open), return focus cleanly when closing a credential or recipe editor, and add visible
    ntfy app subscription guidance and Send test wording. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/settings-navigation-and-validation.md`.

- - **Clarify offline credential saves, endpoint URL errors, SSH agent forwarding, and second sign-ins.** Report offline
    SSH host credential saves distinctly from unconfirmed deliveries (while avoiding any future-delivery promise after
    an identity change), name the actual host, port, or whitespace fault in endpoint base URL validation refusals
    without relaxing accepted URLs, explain in Add host and Host settings → Credentials that Farhelm disables SSH agent
    forwarding and how to authenticate Git, and clarify in the SSH sign-in popover that Farhelm signs in separately for
    setup/updates and sessions. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/credentials-and-signin-clarity.md`.

- **Uninstall retained-spares note, clearer Mac installer outcomes/failures, and update-check failure causes:** Mention
  hidden .farhelm-spares checkout folders in local and remote uninstall output without deleting them, distinguish
  same-version Mac reinstalls from real updates, make failed Mac installer runs say honestly whether Farhelm still opens
  and what to fix next, and include the concrete cause and next step when a desktop update check fails. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/uninstall-and-updater-diagnostics.md`.

- **Prompt-file line endings, duplicate-supervisor refusal, and listing timeout advice.** Normalize Windows (`\r\n`) and
  bare `\r` line endings when reading `--prompt-file` input so saved files are not rejected as control characters,
  refuse a second `farhelm supervisor run` in one plain line without read-only noise or an obsolete spec-file citation,
  and give timed-out read-only agent listings retry-safe advice instead of warning about repeating the request. Effort:
  `efforts/user-experience-tweaks.md`. Plan: `plans/queue/agent-cli-errors-and-help.md`.

- - **Support Home, End, and type-ahead navigation in menus and dropdowns**: Make unmodified Home and End work
    consistently across all standard open menus and choice dropdowns (keeping End on the last tab row rather than its
    Close button in the all-tabs list and keeping explanation scrolling in prompt setting menus), and let keyboard users
    jump to choice dropdown options by typing their leading characters. Effort: `efforts/user-experience-tweaks.md`.
    Plan: `plans/queue/shared-menu-keyboard-nav.md`.

- - **Distinguish waiting approval headers and show friendly environment names.** Include the asking session and a short
    labelled target alongside the action and host on collapsed waiting approval headers (with complete session IDs in
    accessible text), and name session-owned sandboxes and containers with their friendly environment labels on hover
    cards and unavailable-host card explanations — and alongside their exact resource name or alias on approval
    requesting hosts (restarting the 700 ms answer pause if the displayed host label changes), bulk confirmations,
    Replace/Replace with/Restart with skip-permissions questions, and Notifications. Effort:
    `efforts/user-experience-tweaks.md`. Plan: `plans/queue/approval-waiting-headers.md`.

- - **Name the default microphone and warn before the ten-minute dictation cap.** Show the active macOS default
    microphone's name in the dictation pill (reflecting the input opened after permission), microphone menu, and
    Settings while keeping the device separately pinnable; highlight elapsed time in amber with the 10:00 limit during
    the final minute (keeping Cancel and Send stationary and preserving the narrow compact layout); and note the
    ten-minute limit in Settings help. Effort: `efforts/user-experience-tweaks.md`. Plan:
    `plans/queue/voice-dictation-cap-and-mic.md`.

## Linux support

- **Tunnels from remote sessions on Linux.** The desktop app opens Cmd/Ctrl-click tunnels (and approval cards' Tunnel
  and open) only in the Mac app; on Linux the pill, the consent switch and the card's Tunnel and open are not offered.
  Port them to the Linux desktop app: the tunnel consent switch in Settings → Terminal, Ctrl-click to tunnel a loopback
  link, the tunnel pill, and the approval card's Tunnel and open, with the same consent and refusal rules as the Mac.

- **Linux installation and updates for the desktop app.** The GPUI desktop app runs on Linux but has no install story:
  no package (tarball, .deb, AppImage or Flatpak not chosen), no desktop entry or icon install beyond what a build
  provides, and no auto-update (the updater runs only in the installed Mac app, so Linux shows no update UI). Decide the
  package form and architectures, how updates arrive (a self-updater, the package manager, or manual), and write the
  install docs and SPEC "Installation and updates"' Linux sentences to match. Known Linux issues to settle with it:
  - No desktop entry or icon is installed, so there is no menu launcher. The app id the entry must match is
    `org.scode.farhelm.desktop`, the Mac bundle id, reused on Linux until decided otherwise. A second launch brings the
    open window forward by forwarding its `XDG_ACTIVATION_TOKEN`, so the launcher must pass one for the compositor to
    allow focus.
  - A launch without a Wayland display refuses with a line on stderr only (Linux has no native alert on that path), so a
    launch from a desktop menu in an X11-only session shows nothing. X11 is not supported at all.
  - No updater and no update UI on Linux: the updater runs only in the installed Mac bundle.
  - The local supervisor is started detached and outlives the app, as on the Mac; whether an installed Linux app should
    run it some other way (a systemd user unit, say) is open. SPEC "Topology"'s Linux NOTE says how the Linux app runs
    and keeps its local supervisor is not specified yet; it needs replacing once this is decided.
  - Under KDE (KWin draws the title bar) the app is untested: no drawn bar, no GPUI Kit frame margin, the 722 by 596
    minimum, and drag, resize and close by KWin's own bar.
  - In a real GNOME session the drawn title bar's drag, double-click maximize and Minimize are untested (headless Mutter
    has no pointer drag and no visible minimize), and a close the compositor asks for (Alt+F4) reaches the app by
    another path than the drawn Close button, also untested.

- **Select-all key for Linux text fields.** Since the emacs-text-field-keys plan, Ctrl+A in a Linux text field moves to
  the start of the line, as on macOS, so Linux text fields have no select-all key (no Edit menu, and fields have no
  context menu). Decide how and whether to have one.

## Tensorlake

### v1

- **Investigate Tensorlake's ssh gateway leaving forwarded channels open, and report it if it is a bug.** Through the
  gateway, an ssh client holding a remote-forwarded connection never learned that the sandbox side was gone: the sandbox
  side was torn down within half a second, but the local ssh and its connection to the local service were still up 185
  seconds later, with keep-alives on or off, while an ordinary OpenSSH server ended the same setup in about 1.3 seconds
  and the gateway did end a connection with no forwarded channel open. Confirm what the gateway does (including whether
  it relays a forwarded channel's close in the ordinary case where only the sandbox-side client hangs up), and if it is
  a gateway bug, send Tensorlake a report with the minimal reproduction. Everything known so far, measured and inferred
  kept apart, is in `lore/2026-11-07-tensorlake-gateway-forwarded-channels.md`.

### v2

- **Agent-requested Tensorlake hosts.** Let an agent request a host by naming an existing recipe, behind the user's
  approval.

- **Live resize of Tensorlake hosts.** A host is created at its recipe's size, and a recipe's size change affects only
  hosts created afterwards. Tensorlake can resize a running sandbox in place (CAS image format only): it takes one to
  two seconds and keeps processes running; CPUs go up and down, but memory never shrinks below what the sandbox booted
  with, so a sandbox meant to flex has to boot small. Let the user resize a Tensorlake host (or apply its recipe's
  current size) without recreating it. Phase 1 left this out deliberately.

- **Live resize for sandbox sessions.** Let a session's sandbox boot small and grow on demand, preserving its running
  processes. Build on "Live resize of Tensorlake hosts" above; expose it from the session's controls. The first version
  launches at the recipe's size and offers no resize control.

- **Per-repository warm snapshots for sandbox sessions.** Build on a recipe's prepared snapshot, then refresh each
  checkout with an incremental `git fetch` when a session starts. Decide how these snapshots are refreshed. Keep using
  the recipe's GitHub token delivery to each sandbox for private repositories. Design records:
  `lore/2026-11-03-tensorlake-sandbox-hosts-design.md` ("Phase 2, as far as it was thought through", plus the measured
  platform facts) and `lore/2026-09-29-per-session-sandboxes-as-the-remote-host-goal.md`.

- **Possibly: shared scratch volumes for sandbox sessions.** Explore Tensorlake cloud volumes as scratch space shared by
  sandbox sessions.

- **Possibly: fork a warm sandbox session.** Explore a memory checkpoint or live copy that preserves running processes.
  A copied supervisor retains its identity and the sandbox's boot ID, so an independent fork needs an explicit answer to
  that ownership problem. Ordinary Clone starts a fresh sandbox from the recipe instead.

## Mid term

- **Migrate Antigravity (ACP) system instructions to standard ACP `systemPrompt` once Antigravity supports it.** Gated
  on Antigravity advertising standard `sessionCapabilities.systemPrompt` append support. Keep sending
  `_meta.antigravity.systemPrompt.append` until then so instruction delivery never breaks; once Antigravity supports the
  standard top-level `systemPrompt` append field, prefer it over the undocumented `_meta` key (and drop the `_meta`
  fallback once all supported CLI versions advertise standard support). From plan `antigravity-acp-interface-audit`.

- **Show an Antigravity (ACP) turn held only by background commands as idle.** Once the
  `antigravity-acp-mid-turn-prompts` plan lands, prompts reach Antigravity while a background command holds its turn
  open, but the session still shows the turn as working and Running, and no turn-finished sound or alert fires, until
  every such command exits. The maintainer accepted that gap for the plan and asked for this entry (2026-12-10). Probed
  against live `agy acp` 1.5.30 and checked against T3 Code (`pingdotgg/t3code`, MIT, clean-room architectural review)
  on 2026-12-13, and **deferred for now** to wait for ACP v2 (`state_update` + `background` list; see the Mid term entry
  "Adopt ACP v2's prompt lifecycle and background work once harnesses ship it"):
  - What already works: persistent daemons (`run_command` with `IsDaemon: true`) already return `stopReason: "end_turn"`
    immediately in `agy acp` 1.5.30 (~48 ms after `usage_update`, well before the daemon exits), so they already go Idle
    without holding the turn open. `IsDaemon` is therefore not a signal for the remaining problem.
  - What does not work in ACP v1: `agy acp` 1.5.30 still negotiates `protocolVersion: 1`. Non-daemon background tasks
    (`IsDaemon: false`, e.g., backgrounded `run_command`s, subagents, `schedule` timers) hold `session/prompt` open
    until they exit and Antigravity wakes up to report their result. `usage_update` fires at the end of every
    intermediate LLM step (5–18 ms before each `tool_call`), not only at end-of-reply, so `usage_update` alone cannot
    distinguish idle from a multi-step tool loop. A pure ACP v1 timing heuristic (`agent_message_chunk` + `usage_update`
    - quiet window) would be non-deterministic across supervisor restarts, fragile on slow tool launches or silent
      turns, and still force protocol/GUI/`/clear`/Restart-consent churn that ACP v2 replaces.
  - T3 Code precedent: T3 Code hit the same ACP v1 wall and had to build a five-layer workaround — per-reply
    `usage_update` tracking, tool classification (`IsDaemon` / `schedule`), a ~10 s post-reply grace followed by reading
    Antigravity's private on-disk session files/inbox to confirm no pending tools or unread wake messages, detaching
    background commands while pinning the `agy` process, and four overlapping watchdogs (3 s / 10 s / 2 min / 15 min /
    30 min) — and still has residual parallel-wake races, private disk-format fragility, and stuck-running bugs.

- **Idle CPU of the GPUI desktop app.** Accepted for now on 2026-11-16: an idle window with one running session uses
  about 3.05-3.09% CPU on the test Mac (Apple silicon), against 1.61-1.62% for the last browser-UI build in the same
  session. Frames are back to the old app's rate (3.0 changed frames a second, after the cursor blink was aligned with
  the running pulse); the whole gap is cost per frame, about 4.4 ms against 1.8 ms, spread over the session list (+0.86
  ms), the session header and tabs (+0.76 ms), whole-tree layout (+0.74 ms) and the shared buttons. Most of it is GPUI's
  own per-element work. Levers looked at and not taken: lighter Button and IconButton (about 1% of a frame), repainting
  only the pulsing dot (a vendored GPUI patch; helps only pulse frames), and caching the session list and header behind
  the cache wrapper, the one large lever, which drops a cached view's screen-reader information unless GPUI is patched
  to replay it. Look into caching with that patch, or another way to cut per-element cost.

- **Cut the new desktop app's idle CPU with a large running fleet.** The helm's part is done (#5111 to #5120): a running
  fleet used to make the embedded helm refresh a host and recompute everything the window shows about once a second, and
  now does so about once every ten seconds. Measured on 2026-11-26 on the shared test Mac's VM, with 500 sessions on one
  remote host, before and after that stack (VM numbers, not comparable with the older figures from the physical test
  Mac): running fleet, window in front, 6.7% to 5.3%; running, window in the background, 4.1% to 2.5%; idle fleet in
  front, 3.7% to 3.1%; idle in the background, 1.1% to 0.7%. With the fleet running and the window in the background,
  the helm went from about 64% of the app's samples to about 9%. Nearly all of what is left is whole-window redraws:
  about one frame a second in the background (the open session's terminal kept printing), about 3.5 a second in front
  with a running fleet (the running pulse) and about 3 with an idle one (the cursor blink). A frame costs about the same
  at any fleet size, except the session list's per-frame pass over every session, which the investigation measured at
  about 1.75 ms per frame with 12 sessions and 3 ms with 500. With nothing drawn, most of what remains was GPUI's
  display link waking the app on every display refresh. `lore/2026-11-26-desktop-idle-cpu.md` has the investigation's
  measurements and ranks the remaining fixes; the Maybe later entry "Revisit the desktop app idle CPU findings" tracks
  the same fixes, and cheaper frames overlap with "Idle CPU of the GPUI desktop app". Asked for on 2026-11-14; narrowed
  to what remains on 2026-11-26.

- **Adopt ACP v2's prompt lifecycle and background work once harnesses ship it.** ACP v1, which Farhelm and every
  integrated agent speak today, ends a turn only when the agent answers `session/prompt` and leaves a prompt sent
  mid-turn undefined, which is why Antigravity's mid-turn prompts (R-7SXR6) are per harness. ACP v2 fixes this in the
  protocol. Its prompt lifecycle (https://agentclientprotocol.com/rfds/v2/prompt.md) lets a client send `session/prompt`
  while the agent works, answers it once the message is inserted rather than when the turn ends, and reports `running` /
  `requires_action` / `idle` (with the stop reason) as a `state_update`. Its background work
  (https://agentclientprotocol.com/rfds/v2/background-work.md) says `idle` means ready for a new prompt even while
  background terminals, tool calls and subagents run, listed in a `background` field. Both moved to Preview on
  2026-11-20, behind the `unstable_protocol_v2` feature, and can only stabilize in protocol version 2; explicit queueing
  and steering are left to a later RFD. As of 2026-11-18, `claude-agent-acp` and `codex-acp` implemented the prompt
  lifecycle and `claude-agent-acp` and Zed the background list. To check a harness: send `initialize` with
  `protocolVersion: 2` and see which version it answers (`agy acp` 1.5.28 answered 1 on 2026-12-10), then look for
  `state_update` and `background` in its session updates. Once an integrated harness speaks v2, implement v2 in
  Farhelm's ACP client and drop that harness's v1 per-harness workaround.

- **Built-in questions tool.** A built-in questions tool in the style of the interactive artifacts: how an agent asks
  the user a structured question (multiple choice, say), presented like those artifacts rather than as plain text.

- Initial version of agent2agent comms.

- **Re-assess letting agents prompt running sessions.** `farhelm agent prompt` (an agent sending a message into another
  session's running Claude or Codex agent) landed and was turned off before any release: the helm refuses every such
  request, and the command is hidden from agents. One gap remains where a delivered message could do something the user
  never agreed to. The "is it waiting on a question?" check uses a status reading up to about two seconds old, so a
  permission or trust question that appears in that window, or right after the agent starts, can receive the message and
  its Enter as its answer. Re-enabling means fixing that gap or deciding to accept it, then setting
  `AGENT_PROMPTS_ENABLED` in `crates/farhelm-helm/src/agent_requests.rs` to true, unhiding the CLI verb, restoring its
  agent instructions and docs, un-ignoring the end-to-end delivery tests, and writing a new changelog fragment. The
  design is kept as history in `spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md` (R-FYSVC).

- **Search sessions by content or action.** Let the user find a session by what happened in it — which session ran a
  certain task, command, or produced a given output — rather than only by name. What gets indexed and how the search is
  exposed are TBD.

- **Make auto-tunneling safe.** Figure out how to make auto-tunneling properly safe: can we use some hostname trick so
  the service does not present as localhost? TBD. Pinggy? TBD.

- **Release stable from the approved RC without rebuilding.** When an RC has been built and declared correct, releasing
  stable should default to promoting that RC's artifacts, not rebuilding everything for the stable tag. Today a stable
  is cut from main and the tag-triggered workflow builds every target afresh, so stable binaries differ from the
  approved RC's even when nothing changed. First find out what prevents reusing the RC builds: whether cargo-dist (the
  generated `release.yml`, driven by `dist-workspace.toml`) can publish the RC's artifacts under the stable version, and
  what the release commit, version settlement, curated notes and the maintainer's signing of the six payloads demand of
  the build.

- **Revisit drawing inactive windows at full frame rate.** The new desktop app draws a window at full rate even when
  another app is in front, matching the old app, instead of GPUI's default cap of 30 frames a second. That keeps output
  scrolling smoothly in a window you are watching but not using, at the cost of more drawing (and battery) while output
  scrolls in a background window, which is common while agents work. Decided on 2026-11-13 to match today; revisit the
  tradeoff.

- **Command and control drop-down on Command-backtick.** command and control bound to `` command-` `` (drops down)

- **Agent-operable config through command and control.** agent operable config through command and control

## Doc todo

## Tricky bugs

## Deflake

- **Farhelm's check for systemd can kill its throwaway scope too early and decide that systemd isn't answering.** The
  check in `crates/farhelm-supervisor/src/scope.rs` (`probe_once`) kills the scope as soon as systemd lists it, which
  can be before the process is in it. The kill then reaches nothing and the check gives up after 15 seconds. Tests that
  need systemd skip themselves without failing, as
  `scoped_podman::failed_podman_stop_warns_on_restart_and_in_the_delete_reply` in
  `crates/farhelm/tests/e2e/scoped_podman.rs` and its neighbors did on two machines. A user's first session could be
  refused the same way, and work on the next try. Waiting until the scope is active before the kill looks like the fix:
  in a script with the same steps, 82 of 100 scopes survived the early kill and none of 100 the later one. Evidence and
  run ids are in `FLAKES.md`, 2026-12-25.
- **A test about a user's own tmux inside a session can check its setup before tmux has finished it.**
  `session_lifecycle::a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server` in
  `crates/farhelm/tests/e2e/session_lifecycle.rs` expects tmux to have moved its pane into a systemd scope of its own,
  but looks as soon as the pane's program runs. tmux makes that move a few milliseconds later. It failed once in a large
  run. Waiting for the pane's new scope, with a limit, before the check looks like the fix. Farhelm itself isn't
  affected. Evidence and run ids are in `FLAKES.md`, 2026-12-25.

- **A test of the tool with which agents drive the desktop app can find a stopped process before the system has cleared
  it away.** `ProcessTreeTest.test_a_compositor_that_never_comes_up_is_stopped` in `scripts/test-gui-agent.py` checks
  that a killed child is gone with a call that still answers for a process nobody has reaped yet. It failed once on a
  loaded machine. The last check of `test_stop_tree_stops_every_process_under_a_matching_root` beside it has the same
  gap. Using the tool's own `running` check instead looks like the fix. The tool itself isn't affected. Evidence and run
  ids are in `FLAKES.md`, 2026-12-26.

### Difficult deflake

- **A test about a session whose terminal program refuses to start can get another reason than the refusal.**
  `service::handlers::tests::github_checkout_dispatch_paths_preserve_authority_and_require_configuration` in
  `crates/farhelm-supervisor/src/service/handlers.rs` starts a stand-in that refuses and exits at once. Farhelm
  sometimes finds it gone when it looks up the new process, and reports that instead. It failed 164 of 400 times on an
  x86-64 machine. Making the stand-in (`refusable_host_program` in `crates/farhelm-supervisor/src/service/core.rs`) read
  its input to the end before it refuses fixes it: 0 of 400. Evidence is in `FLAKES.md`, 2026-12-26.

## Broken tests

## Code cleanup

### Turning rules into structure

A 2026-10-19 assessment of about 530 recent product fixes found that most were an agent missing a rule, written as prose
or per-call-site discipline, at one place when a sibling path already followed it. The five refactors chosen from it
landed on 2026-10-21. A second assessment that day found that recurring fixes had since moved mostly to UI state and
interaction. After an adversarial review, the maintainer chose the five behavior-preserving refactors below, each of
which makes one such rule something a type, a single owner or a default enforces. A behavior change aligned with the
problem a refactor targets (making drifted copies consistent, say) is allowed in its own `fix:` PR; unrelated changes
are not.

## Maybe later

- **Decide how terminal snapshots are supposed to work.** Every checkpoint of a terminal in a terminal host encodes the
  whole terminal (screen, up to 12,000 lines of scrollback, modes) into one self-contained blob, even though most of the
  scrollback has not changed since the previous snapshot. That repeated work is what makes typing pause during a
  checkpoint and what makes the burst at an orderly supervisor stop expensive. The plans `faster-snapshot-encoder` and
  `stop-checkpoint-burst` only make today's whole-terminal encode cheaper and rarer. The maintainer takes a position
  first, in particular on whether snapshots should be maintained incrementally, and implementation follows. Two shapes
  came up while planning those plans: incremental on the host (a base snapshot plus a chain of changes, which needs a
  new snapshot format and a protocol change for hosts that outlive every release), or incremental in the supervisor
  (cache the encoded bytes of history rows and re-encode only the screen and new rows, producing the same v1 blob as
  today). The repository records no reason for the original choice of whole snapshots.

- **Revisit the desktop app idle CPU findings.** `lore/2026-11-26-desktop-idle-cpu.md` records where the desktop app's
  idle CPU goes and how it grows with the number of running sessions, with fixes ranked by improvement per unit of added
  complexity. The first two were taken up at once; revisit the rest (pausing GPUI's display link when nothing needs
  drawing, fewer or cheaper frames in front, and the ones not recommended then) and whether the numbers still hold.

- **Reconsider terminal-native as a style for the app.** Direction 8 in
  [the dialog directions mockup](https://snippets.scode.org/s/farhelm-dialog-directions/) (everything in the terminal
  font, a prompt and block caret, fzf-style counts, dashed rules) was well liked, but the launcher's look won for the
  Cmd+K, Cmd+J and Cmd+L dialogs because it is consistent with what the launcher and Settings already have. Reconsider
  it as a general style.

- **Restore deleted sessions.** Support undeleting a session that is in the trash. Consider supporting undelete for
  sessions without a managed checkout too, by retaining their metadata. Don't forget name recycling: we probably want
  some kind of quarantine on names so that they aren't immediately recycled, so that restoring a session can be done
  without changing the absolute path to its checkout.

- **Crappy model warning.** Let the user pick a list of models they never want to run. Warn when an agent's TUI
  indicates that one of those models is being used anyway.

- **Let an agent delete its own session.** `farhelm agent delete` refuses a session's own id (plan
  `agent-delete-and-prompt`), because the request holds a lock keyed by the asking session that the delete would wait
  on, and the session's credential is revoked mid-request; R-RAFEN declines `farhelm agent replace` for the same reason.
  Allowing it needs a shape where the helm answers first and deletes afterwards. Decided 2026-10-16 while planning agent
  deletion.

- **Guard the website's install command against a rogue change.** Add automated protection so that an agent cannot
  replace the `curl … | sh` install command on the docs website without the maintainer noticing. The command is what new
  users paste into a shell unread, and it appears in three places (the site header, the Install page, and the README)
  that nothing checks today. Agents land changes to main without the maintainer reviewing each one (the plans monitor
  does, for one) and can trigger a website deploy, so a changed command could reach the live site unseen. What the
  protection checks, and where (the website build, a check against the live site, an alert to the maintainer), is to be
  decided when the entry is planned.

- **Decide what the process sweep still has to do on Linux.** Every new launch, Restart and terminal tab on Linux runs
  in its own systemd scope. The walk down from the process numbers of a session's terminals has one job left there:
  sessions and tabs an earlier release started without a scope, until they are restarted or closed. Decide when it can
  go, which would also remove on Linux the short process-number reuse race R-AZJV7 accepts for now. Decide too whether
  the environment-marker sweep stays as a backstop for a process that left the scope but kept the session marker (an
  agent running `systemd-run --user --scope`, say). R-YQ043 already accepts that such a process can survive when the
  scope is confirmed gone, so the sweep is no dependable backstop today. Settle it together with what process cleanup
  promises on macOS. From plan `require-systemd-linux`.

- **Decide what process cleanup promises on macOS.** macOS offers Farhelm no equivalent of a cgroup scope. launchd
  tracks a job by its process group, which `setsid` escapes, and the kernel's coalitions, the closest analogue, are as
  far as we know private API (not verified). So Stop and Delete there rely on the walk down from the terminal's process
  and the environment marker, with the residuals R-VWAAM and R-EWWP0 list. Work out what Farhelm should promise and do
  on macOS, and how much of that machinery earns its keep: for example whether the walk from the terminals' process
  numbers is worth it, and whether the short process-number reuse races R-AZJV7 accepted on 2026-10-05 as an interim
  measure should stay accepted for good.

- Close the read side of what attached hosts can learn about the fleet. Acting across hosts already needs the user's
  approval (or the requesting host's "run farhelm commands without asking" setting), but any attached host can still
  read the fleet-wide session and host listings and, through an approved spawn that applies a template, any template's
  full contents including command lines, and through an approved clone any session's command line; R-18NTD and R-R09QX
  accept that only until this lands. The end state: only explicitly trusted environments may interrogate other hosts'
  session and template data. Preserve the eventual ability for agents to orchestrate sessions across hosts through an
  explicitly authorized launch policy, potentially trusted templates, without a card for every step.

- Support agents' native voice modes by piping audio through the helm to the supervisor and onward to the agent. Assess
  feasibility later, including how agents accept audio and what transport or audio-device integration would be needed;
  this entry does not commit to a design.

- Take a pre-upgrade backup of the on-disk state so a release can be rolled back. Rerunning the installer pinned to an
  older `FARHELM_VERSION` swaps the binaries back cleanly, but it does not make a downgrade work: both stores refuse to
  open a database whose `user_version` is above what the binary understands (deliberately — misreading is worse than
  refusing), so any release that bumps a schema (0.3.0 takes both the helm and the supervisor from 14 to 15) leaves the
  older binary unable to open the state it finds. Today the only rollback is a state-directory backup taken by hand
  before upgrading (the 2026-08-31 upgrade kept one next to the old binary), and remote hosts updated by the helm have
  the same problem for their own supervisor state with nobody taking a backup at all. Wanted: the upgrade paths — the
  installer for the local machine, and the helm's host update for remote ones — snapshot the state directory (a copy, or
  SQLite's backup API, taken while the old version is stopped) before the new version first opens it, keep a bounded
  number of such snapshots, and document the restore. Noted 2026-09-03 while cutting 0.3.0-rc.1.

- **Pluggable host creation.** Let users plug in their own scripts that spawn and destroy hosts for sessions to run on,
  rather than Farhelm knowing each provider itself. Related to Tensorlake hosts, which build one specific provider in.

- Sandboxed agents with scoped GitLab credentials, especially on Tensorlake hosts: give an agent a token that reaches
  only the repositories it works on, minted per sandbox. GitLab rather than GitHub because GitLab lets the token
  creation be automated, while GitHub's scoped tokens have to be created by hand in a browser.

- Extend container sessions to macOS container hosts, help users prepare or obtain images, and consider stronger
  isolation beyond the experimental Linux rootless Podman support.

- **"Learn more" links from the GUI to the docs.** Once the official documentation lives at a stable URL, add direct
  "Learn more…" style links in various places in the GUI that point at the relevant documentation page. Which places get
  one is to be decided when this is picked up.

- **In-app intro guide.** Build an introductory guide into the app itself, so a new user can learn Farhelm's core
  concepts and first steps without leaving it. Form and content are to be decided when this is picked up.

- **Let the Mac's supervisor outlive the desktop app.** The local supervisor now keeps running after the app quits, but
  the helm lives in the app, so until the app is reopened the agents' `farhelm` commands that need it (`farhelm spawn`,
  and the `farhelm agent` verbs) fail inside those sessions, and nothing restarts a supervisor that crashes while the
  app is closed or starts one at login. Consider a launchd agent like the Linux systemd units, so that those commands,
  and the skills and command-line features built on them, keep working with the app closed. Deferred 2026-10-04 while
  planning `plans/queue/hook-report-files.md`, which keeps conversation tracking working without a supervisor and states
  this gap in the spec as expected for now.

- **Investigate harness-native notifications.** Claude Code and Codex can raise desktop notifications themselves, by
  writing terminal escape codes that a supporting terminal turns into a system notification. Claude Code picks the
  channel with its `preferredNotifChannel` setting (in `/config`; values such as `iterm2`, `ghostty`, `kitty` or
  `terminal_bell`) and fires when it needs the user: a permission prompt, or sitting idle waiting for input. Codex does
  it with `notifications = true` under `[tui]` in `~/.codex/config.toml`, and fires when a turn finishes and on approval
  requests. Inside Farhelm those codes reach the supervisor's own terminal emulator, which does nothing with them, so
  they end in Farhelm's terminal rather than a native terminal app. Investigate what Farhelm could do with them: surface
  them as client notifications, use them as a status signal, or nothing. Related to the ntfy.sh entry under Near term.

- **"Phone home" supervisors.** Allow supervisors to come up and register themselves with the helm, instead of being set
  up or pushed from the helm, so hosts show up dynamically as they come and go.

- **Tagging/capabilities for hosts and sessions.** Add tagging/capabilities so an agent can say "do X on a session on a
  host with capabilities Y" rather than naming specific hosts or sessions.

- **Trust zones.** A trust zone is scoped to a project and carries certain credentials; a session in a trust zone may
  spawn other sessions in the same zone, on hosts that allow that zone.

- **Consider a "project" concept that is not a session or a repo.** A project would be an object that lives across
  sessions and can span repositories, owning things that belong to the work rather than to any one session or checkout:
  its own identity, context, skills, a favicon, memory, and similar. Whether Farhelm has such a concept, what it owns,
  and how it is created and selected are all TBD.

- **Make the session list scale past its 500-session ceiling.** Each host lists at most 500 sessions and the helm's list
  across hosts at most 500, by design (R-H5R6G, R-39S32), and the `session-limit-notice` plan only tells the user
  through the rail bell when a ceiling is hit. If people do run that many sessions, make the list scale instead.
  Recorded by the maintainer on 2026-11-18 while planning that notice.

- **Restore automatic recovery from a withdrawn waiting update.** On 2026-10-14 the signed release advisories plan was
  narrowed to warning about a withdrawn running version and refusing to install a withdrawn release; a withdrawn release
  that is already installed and waiting for a restart now needs manual recovery, and an ordinary relaunch may still open
  it. The plan, with the blocked question and the decision, is
  https://github.com/scode/farhelm/blob/d8f02862ce4014255d02d4383910999b61c85dbb/plans/queue/release-advisories.md.
  Automatic replacement was blocked by what execution found about supervisor startup: a supervisor claims its state and
  migrates its session database before it checks tmux and before it records its running version. If startup fails or
  stops in that window, the database is newer than the record says (or there is no record), so an update check that
  trusts the record could install an older release that then refuses the database. The ordering exists in shipped
  releases (v0.28.2 included) and was reproduced with a migration from schema 30 to 31 followed by a tmux refusal while
  the record still named 0.23.0. The follow-up: have a supervisor durably record the version it is about to run before
  it can migrate any state, handle compatibility conservatively when it cannot be established (existing installations
  and interrupted startups included, without treating old records as trustworthy retroactively), check how commands
  inside sessions select a binary under the new meaning of the record, and then restore the automatic replacement. Start
  with a focused review of supervisor startup and interruption before implementing.

- **A UI activity log that feedback can include.** Keep a timestamped log of what the UI did (dialogs, focus, shortcuts,
  requests to the helm and how long they took), and add an "Include application logs" checkbox to Send feedback. The
  point is general: whenever "I did X and something odd happened" or "I did X and it took about 5 seconds" comes up, the
  maintainer files feedback right after noticing, and the log says what actually happened and where the time went,
  instead of an agent guessing from code. The motivating example: a launch typed as `gh:owner/repo` sometimes ended up
  as a session named exactly that in the wrong repository, and code reading could only speculate that the "Rename
  session" prompt after a quick launch took the typing. A log reading "shortcut ⌘P → quick launch; dialog opened: Rename
  session (after quick launch); focus → rename field; typed 11 characters; Enter → submitted" would have settled it in
  one report.

  What to log: semantic events, not raw input. Which shortcut matched and which action it dispatched; dialogs opening
  and closing, with their kind and why they opened where that differs (the post-quick-launch naming prompt versus an
  ordinary Rename); focus moving between named controls; submit, cancel and Escape; launches and other operations
  starting and completing; and every request to the helm with its start, end, outcome and duration. Timing is a
  first-class requirement, not a nicety: every event carries a monotonic timestamp with millisecond resolution (not only
  wall clock), and anything with a duration logs both ends, so "it took like 5 seconds" can be broken down into which
  request, wait or render was slow. Ideally the helm logs the same requests with its own timing under a request id the
  UI log also records, so a slow step can be split into UI, network, helm and host time; how far that correlation goes
  is a design question.

  Privacy, by construction rather than by care: never log typed characters, only counts ("typed 11 characters into
  Name"), since fields hold prompts, paths, repository and host names, and secrets such as API keys. Model events as a
  closed set of typed kinds rather than free-form strings, so a later edit cannot leak a session title or path by
  accident, and name controls by Farhelm's own labels, never by page content or peer-supplied values. Requests are
  logged by route shape, not by the ids, paths or names inside them. The checkbox reveals the exact log text that will
  be sent before Send, keeping the dialog's existing contract that what it shows is the whole submission. An update to
  the feedback rules (`CONTRACT/feedback-announcements-help.md`) has to state this promise.

  Shape: an in-memory ring buffer per window (last few hundred events or about 10 to 15 minutes, to be tuned), never
  written to disk and never sent anywhere until the box is ticked. This covers the "only noticed afterwards" case as
  long as feedback is filed soon after. Most events can come from a few shared places rather than per-call-site logging:
  the shared modal dialog component, the shortcut dispatcher, one page-wide focus listener, and the API client for
  request timing.

  Caveats:
  - Size. Feedback is capped today at a 4000-character message (shared by the UI, the helm and the farhelm.io endpoint)
    and a 64 KiB request body (the helm and the endpoint); the maintainer plans to raise those limits. Compress the log
    in the client before sending. The dialog still shows the uncompressed text.
  - Where the log lands. The endpoint files each submission as an issue in a private GitHub repository, and an issue
    body is limited to roughly 65,000 characters and is not a place for a compressed blob. The endpoint will need to
    decompress and split the log across comments, or store it elsewhere and link it; decide before building the client
    half.
  - Who can read it. Whoever can see that private repository can read every included log, which is one more reason the
    privacy rules above must hold without exception.
  - The helm side has no file logging yet (stderr only, per R-AC1JV and R-R9AQJ), so helm-side timing for a report would
    have to come from an in-memory buffer as well, or wait for file logging.

## Unbucketized
