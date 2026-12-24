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

## Immediate

- **Answer Antigravity questions in the Farhelm interface.** Implement the
  [question plan](efforts/direct-agent-experience.md#answer-questions-in-the-farhelm-interface) using documented ACP
  forms. Match the [approved mockup](https://snippets.scode.org/s/farhelm-questions/) with idle opening, one step at a
  time, review and compact answers. Protect drafts, approvals and reconnects. Keep plain chat unchanged. Compare the
  real pane to the frozen scenes and exercise the live probe shapes with fixtures. Effort:
  `efforts/direct-agent-experience.md`. Plan: `plans/queue/direct-agent-antigravity-questions.md`.

- **Cancel permission requests with possibly outdated details during `/clear`, start and resume too.** In an Antigravity
  (Farhelm) session, Farhelm cancels a permission request when an earlier message that may have described the command or
  edit was damaged, over 4 MiB, or forgotten because more than 256 tools were running. None of the three starts that
  protection while `/clear` is running, or while a session is starting or being resumed, so a later request can still
  show an outdated command and offer Allow. Cover both in one small change, with one rule for every live conversation.
  Keep an old conversation that is replayed on resume exempt. Leave updates about tools Farhelm never saw start, and
  updates sent in the form of a request, as they are. The go-ahead assumes that the fix is as small as the product
  council judged it to be, so come back if it isn't. It doesn't wait for the redesign in
  `efforts/direct-agent-slash-and-clear.md`. From plan `lost-tool-details`. Plan:
  `plans/queue/clear-start-lost-details.md`.

- **Explain why a permission request can't be answered yet.** While a Farhelm approval dialog is open, an Antigravity
  (Farhelm) permission request takes no answer, but nothing says why, and `y` types into the prompt. Where the line of
  answer keys was, show a short text such as "Answer the approval above first", and let keys keep typing. Make the
  dimmed buttons' hover text and spoken name say the same (the hover text still says "Send this answer to the agent"),
  keeping each option's own name. Also keep the buttons dimmed and the answer keys hidden until the 0.4-second pause is
  over, whenever a request appears or can be answered again, as Farhelm's own approval dialogs already do for their
  pause. Look at the result to make sure that new requests don't feel sluggish. From plan
  `approval-cards-cover-ask-bar`. Plan: `plans/queue/permission-request-blocked-reason.md`.

## Plan follow-ups

- **Reword the five launcher and template-editor messages that produce nested parentheses or `)'s` with
  `Antigravity (Farhelm)`.** Five older patterns wrap the agent name in parentheses or append `'s`, giving awkward text
  such as `"Model: gemini-… (Antigravity (Farhelm), past launch)"`, `"… (Antigravity (Farhelm) doesn't support …)"`,
  `"Antigravity (Farhelm) (not supported)"`, and `"sent once, as Antigravity (Farhelm)'s first message"` (across
  launcher search model rows, multi-agent launcher model rows, the permission-change notice when switching agents, the
  template editor's unsupported mark, and the launcher prompt note). Reword all five cleanly across every agent—for
  example using `·` separators (`"Model: gemini-… · Antigravity (Farhelm) · past launch"`), a dash in the permissions
  notice, and `"sent once as the first message to Antigravity (Farhelm)"`. From plan `rename-antigravity-farhelm`. Plan:
  `plans/queue/agent-name-parentheses.md`.

- **Close remaining configuration-import generation-guard gaps on Add sandbox offers, recipe Delete, and custom-agent
  launches.** Three small gaps remain outside the recipe-build import counter: an Add host sandbox offer can outlive a
  configuration import and build from the pre-import recipe (and record its snapshot on an imported recipe of the same
  name; also queued in `review_feedback_queue/trailing-add-sandbox-answer-survives-import.md`), a recipe Delete that
  passed its initial check right before an import commits can delete an imported recipe of the same name, and launching
  a custom agent in a new sandbox or container reads the custom agent definition just before recording the import
  counter. Close these together (settling whether open Add sandbox offers should be discarded on import). From plan
  `config-import-recipe-build-generation`. Plan: `plans/queue/config-import-remaining-guards.md`.

- **Adjust the refusal message when a link click arrives before its preview was shown whole.** Clicking a link whose
  destination preview was covered by an approval card or clicked a frame too early currently shows
  `"Can't open link: the full link preview isn't visible. Enlarge the window and hover again."` Enlarging the window
  does not help when an overlay covered the preview or the click was simply too early; hovering again is enough. Give
  the covered or too-early case wording that does not tell the user to enlarge the window, while keeping the
  enlarge-window advice when the window really is too small to fit the preview. From plan
  `tunnel-hint-covered-presentation-wait`. Plan: `plans/queue/link-preview-refusal-advice.md`.

- **Put the additional-prompt count before the quoted prompt in two-line returned-prompt notes.** In the direct-agent
  Restart note and the notes for prompts that could not return to the editor because the user was already typing, the
  quoted first line currently precedes the count of additional prompts saved to prompt history, and two-line truncation
  can hide the count completely when the first line is long. Reorder those notes so the count appears before the quoted
  prompt (and consider counting all dropped in-flight prompts when a direct agent exits, matching the Restart note).
  From plan `direct-agent-prompt-ids`. Plan: `plans/queue/returned-prompt-count-first.md`.

- **Fail a guarded `/clear` on lost output even before the model/effort request is sent.** After a guarded direct-agent
  `/clear` opens a new conversation and confirms guarded mode, losing agent output in the split second before Farhelm
  hands the follow-up model or effort request to the agent still lets `/clear` continue and deliver waiting prompts,
  because `R-BWGME` exempts an unsent setup request. An unsolicited notice in the lost output that the agent left
  guarded mode would then be missed. Fail the session unconditionally on any lost output after the new conversation
  opens in a guarded `/clear` (dropping waiting prompts with a warning, matching the rest of `/clear`) and update
  `R-BWGME` and `R-3CZP5`. From plan `guarded-clear-gap-fail-closed`. Plan: `plans/queue/guarded-clear-any-loss.md`.

- **Wave 3: session launcher polish.** Remove the permanent `tl sbx ssh keys add` registration command block from the
  session launcher in favor of a Settings/setup link (preserving the registration-failure remedy), restore
  `Save as template` in the launcher footer for sandbox launches saving `(recipe, place)`, and surface Tensorlake
  sandboxes in the session launcher before setup is complete. From plan `recipe-maintenance`. Effort:
  `efforts/disposable-environments-and-tensorlake-v1.md`. Plan: `plans/queue/sandbox-launcher-polish.md`.

- **Wave 3: provider-neutral template placement, CLI defaults, and latent launch cleanup.** Replace binary
  `container_hosts` vs. `TensorlakeAccount` placement in templates (`apply_template`),
  `Preferences::last_container_host`, and the agent CLI's `--container-host` default (coordinating with v2
  agent-requested hosts so the CLI changes once), and clean up the remaining latent admission/launch leaks
  (`ProviderHandle::preflight_agent_launch`, `remove_host_for_agent` wording, and `probe_owned`'s synthetic-destination
  / copied-state guard). From plan `recipe-maintenance`. Effort: `efforts/disposable-environments-and-tensorlake-v1.md`.
  Plan: `plans/queue/sandbox-template-places.md`.

- **Migrate Antigravity (ACP) system instructions to standard ACP `systemPrompt` once Antigravity supports it.** Gated
  on Antigravity advertising standard `sessionCapabilities.systemPrompt` append support. Keep sending
  `_meta.antigravity.systemPrompt.append` until then so instruction delivery never breaks; once Antigravity supports the
  standard top-level `systemPrompt` append field, prefer it over the undocumented `_meta` key (and drop the `_meta`
  fallback once all supported CLI versions advertise standard support). From plan `antigravity-acp-interface-audit`.

- **Review the two-lane desktop channel before moving more commands.** Check how the shared queue limit, per-lane
  watchdog and operation keys interact, and verify the boundaries in `Work::lane()`. Connecting N hosts and opening
  Checkout Trash can send up to 2N reads in quick succession. Revisit the choice to wait for the pushed epoch after a
  delete times out. If a post-delete read reports that removal is finished, another read is pending when the old delete
  reply arrives, and that pending read fails, the can shows removal that already ended for one more recheck interval
  (three seconds). If the first refresh fails before the delete reply arrives, Trash may show the read failure without
  showing the accepted removal.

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

- **Keep prompts an Antigravity (Farhelm) agent never got, on the host.** When the agent ends, fails or loses its
  session, the prompts it had not received are lost: those waiting in the host's queue get a warning that quotes only
  their start, and those the app was still sending are at most counted. Have the host keep the full text with the
  session, so that Up brings all of them back after a Restart, also after switching sessions or closing the app. Never
  resend them on their own, don't bring back prompts that were delivered, taken back or discarded by `/clear`, and say
  how many files to attach again. Don't keep the text in the chat view instead: the maintainer rejected that on
  2026-12-23 (`product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`). Settle in planning what
  happens to a prompt that never reached the host because the connection was down. Also queued in
  `review_feedback_queue/trailing-closed-run-discards-later-in-flight-prompts.md`. From plan
  `returned-prompt-count-first`.

## Near term

- **Make the main agent tab closeable like any other terminal tab.** Allow closing the main agent tab on its own while
  keeping the session and any open shell tabs alive, with Restart/Replace recreating the agent tab and its only special
  status being that it always sits left-most when present. Deferred from `terminal-tab-shortcuts` because it spans the
  protocol, supervisor, helm, desktop UI, and product spec and needs decisions on two design tensions: Replace currently
  deletes the session (killing all shell tabs) while Restart is only available for resumable conversations, and closing
  the last tab needs clear session-deletion vs. recovery-card semantics (including managed checkouts and disposable
  sandboxes).

- **Let an agent that adds a host start YOLO sessions on it.** We need to make it practical for an agent that adds a
  host to be granted permissions to then start YOLO sessions on it. Details TBD. Circumstances that prompted this: an
  agent was asked to add four new worker hosts and start a Claude Code session in YOLO mode, with a fresh checkout of
  the Farhelm repository, on each. It added the first host (Farhelm accepted it through the host-add dialog, installed
  it, and the agent waited for it to connect), then tried to create the session. Farhelm refused the YOLO launch and
  started nothing: the new host "asks before YOLO launches, so an agent may not start a YOLO launch … To let agents do
  this, turn on 'Start YOLO sessions without asking' in [the host]'s settings". The agent noted this is a per-host
  setting it cannot override, so it had to stop and ask the user to turn the setting on for that host and then tell it
  to retry, and to do the same for each of the other three hosts once added, or it would hit the same refusal on each.
  Its only other option was guarded mode (Claude's auto mode), which it can start without the setting, but the user had
  asked for YOLO and the existing executors run that way, so it waited.

- **A slow host still delays ordered desktop actions.** The desktop app keeps live updates flowing during host waits.
  Session Stop and Delete, environment Suspend, Resume, Stop and suspend, Delete and Retry-delete, and Checkout Trash
  listing and deletion now run independently of ordered commands. Credential replacement is the next candidate. It waits
  at most 20 seconds total for delivery across hosts, with up to four deliveries in parallel. The remaining ordered work
  includes launcher reads and Launch, session Rename, Restart, Replace, tabs and tunnels, and host management and
  settings, including Delete sandbox or container from the Hosts panel. Review the two-lane channel and the operation
  boundaries before converting more of them. From plan `slow-host-async-actions`.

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

- **Configure `gh` Git credential helper on ordinary SSH hosts.** Support opting into configuring `gh` as the Git
  credential helper on ordinary SSH hosts (beyond `ssh-host-credentials`'s `GH_TOKEN`-only delivery), taking care not to
  clobber user-owned `~/.gitconfig` unexpectedly. Asked for by the maintainer while planning `ssh-host-credentials`.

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

- **Cap the Mac app's own localhost tunnels.** Recipe tunnels are capped at 64 tunneled connections per host, but the
  relays the helm opens for the desktop app's localhost tunnels take no permit, so their number is unbounded
  (`crates/farhelm-supervisor/src/service/tcp_relays.rs`, around the relay start). Asked for by the maintainer on
  2026-11-08 while planning the chunk-size change.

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

### Difficult deflake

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

- **Require a systemd user manager on Linux, with no fallback.** Decided 2026-10-02: on Linux, a usable `systemd --user`
  is simply required, and Farhelm has no fallback for working without one; macOS has no systemd and keeps the portable
  process sweep. A Linux host whose user manager is missing, hung or broken is a broken host, like one with an I/O error
  or a full disk, not a mode Farhelm adapts to. What is left is the implementation, not the decision.

  Today there are two fallbacks. A Linux supervisor that finds no usable user manager uses the same sweep macOS uses,
  with the weaker cleanup guarantee R-VWAAM and R-EWWP0 describe; a definite "no usable manager" answer is cached for
  the supervisor's lifetime, while a probe that times out is retried a minute later. And since #1279, a launch that
  meets a slow user manager still starts, just without a scope, so that session relies on the sweep for good while later
  launches check again. Both go. A launch or tab open on Linux that cannot get its scope fails visibly instead of
  starting unscoped, and a supervisor that once found the manager unusable checks again rather than keeping that
  verdict. The code saving is small, since the sweep itself is shared with macOS and only the `/proc` reader is
  Linux-specific. The real gain is that a Linux host stops flip-flopping between systemd and no systemd: scope use is
  decided per launch and per tab against a cached verdict, so one session can mix scoped and unscoped processes, and a
  stale "no usable manager" verdict can make cleanup skip a scope that does exist. That mixing breeds edge cases like
  these two, found in review-feedback triage on 2026-10-02 and folded into this entry rather than fixed separately:
  - Delete skips a tab's scope (`delete-skips-scoped-tab-on-stale-verdict.md`). An agent launched without a scope
    because systemd was briefly unreachable, a terminal tab later opened inside one, and a supervisor whose first
    systemd check after a restart failed: Delete then never checks the tab's scope and reports success, and a process
    the sweep cannot see (such as an `ssh-agent` started by the tab's shell startup files) outlives the session with
    nothing left that can find it.
  - A failed create orphans its scope (`create-rollback-orphans-unconfirmed-scope.md`). When a create fails after the
    agent started and systemd does not confirm the scope's kill, the rollback still removes the half-created session if
    the sweep came up clean, so a daemon the sweep cannot see keeps running with no session to Delete. Dropping the
    fallback does not change this by itself, because the trigger is a hung manager at rollback time. Make the rollback
    behave like every other cleanup Farhelm cannot confirm: the create fails visibly and the session is kept, so a later
    Delete can retry once the host is healthy.

  A related case was folded into this entry on 2026-10-11 for the shared rollback site and remedy, rather than scoped
  and unscoped process mixing:
  - A failed database confirmation discards cleanup ownership
    (`failed-confirmation-discard-session-despite-failed-process.md`). When a create's database confirmation fails and
    its process sweep also fails, a confirmed end of the session's terminal host still drops the session record. A
    surviving detached process then keeps running with no session left to Delete. The trigger is a local storage
    failure. Keep the session when cleanup cannot be confirmed, so a later Delete can retry.

  When executing, check that all three cases are actually gone.

  Once the fallback is gone, also assess what the process sweep still has to do on Linux (to look into, not decided,
  2026-10-05). With every launch and tab in a scope, the walk from the process numbers of a session's terminals (their
  hosts' children) has no Linux reason left, since its stated purpose is hosts without tab scopes, and dropping it there
  removes the short process-number reuse race R-AZJV7 currently accepts as an interim measure. Whether the
  environment-marker sweep should stay as a backstop, for processes that left the scope but kept the session marker (an
  agent running `systemd-run --user --scope`, say), is part of the assessment.

- **Decide what process cleanup promises on macOS.** macOS offers Farhelm no equivalent of a cgroup scope. launchd
  tracks a job by its process group, which `setsid` escapes, and the kernel's coalitions, the closest analogue, are as
  far as we know private API (not verified). So Stop and Delete there rely on the walk down from the terminal's process
  and the environment marker, with the residuals R-VWAAM and R-EWWP0 list. Work out what Farhelm should promise and do
  on macOS, and how much of that machinery earns its keep: for example whether the walk from the terminals' process
  numbers is worth it, and whether the short process-number reuse races R-AZJV7 accepted on 2026-10-05 as an interim
  measure should stay accepted for good.

- Reconsider the first-use configuration experience for `gh:` launches when no working-copy root is configured. The
  first version refuses the launch and points to the CLI command; consider an inline GUI flow on initial use or another
  improvement that makes setup easier. Keep the general preference for CLI configuration of rarely changed settings.

- Reconsider agent parent/child relationships: either remove them or make them useful. Current parent tracking is
  optional, and fleet `agent create`/`clone` do not record the asking session, so the parent filter cannot reliably
  answer which sessions an agent created. This is largely unused complexity today; assess whether useful tracking is
  worth keeping before extending it. The current limitation is explicitly accepted in R-TD0NZ.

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
