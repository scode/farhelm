# Make tunnel settings easier to edit

- **Explain tunnel fields in Host settings and recipes.** Keep direction and field labels visible after typing. Identify
  and reveal the row and field that failed validation. Focus newly added rows and explain the 32-tunnel limit beside Add
  in recipes. Leave routing alone. Effort: `efforts/user-experience-tweaks.md`.

## Maintainer choice

The maintainer chose this task separately from the other two in the effort brief. Limit this plan to the request above.

## Implementation and acceptance criteria

### Shared tunnel rows

- A user reopening a populated row should still see “Remote port 8080 → Host localhost, Port 3000” and know that the app
  reaches that Host and Port from this computer. Show that direction on the row with visible field captions, using
  “Inside port” in recipes. Preserve the named fields under R-35CEX, accessible Tunnel N grouping, key-based Remove and
  input identities, hover help, and both editors’ access warnings. One scrolling header can vanish on long lists. Use
  the existing shared TunnelRow and Location in components/tunnel.rs. Check narrow layouts with real text. More height
  per row is the cost. No sticky header or second row component.
- Press Add tunnel and type into the new listener field. Request focus only in the two Add actions via
  focus::focus_in_layer with the press mark and input focus_handle. Host append is also used to load and refresh stored
  rows. Moving focus there would steal it. Leave recipe opening focus alone. No frame callbacks to move focus. Host
  settings already explains the cap and busy state. Recipes currently permit drafting more than 32 but refuse saving.
  Show “Up to 32 tunnels per recipe” beside Add even below the limit, from TUNNELS_CAP, also accessible. The decision
  asks for explanation. Keep the draft behavior unless the maintainer wants a new Add restriction. A list over the cap
  needs a list remedy (remove excess rows), not a bogus port error.
- Save with the third destination port empty should say e.g. “Tunnel 3 — enter the destination Port (1–65535)” and bring
  that box into view, retaining the draft and sending nothing. Give the row a visible number or unmistakable invalid
  field indication using TextInput::invalid. Keep the existing pinned failure lines. Distinguish missing, malformed or
  out-of-range fields, reserved listener 22, duplicates (target later listener), and bad destinations. No need to
  collect all errors or introduce live validation. Never silently drop a blank row.
- TunnelDraft::parse currently loses which port failed. Enumerate rows at parse time and retain field plus position. The
  shared proto checks lose the same information for semantic errors. Have one typed result behind check_tunnels and
  check_recipe, with existing String entry points formatting the same result for other consumers. A tunnel issue can be
  list-wide or identify a row, field and reason. Other recipe failures can stay plain words. Keep recipe non-tunnel
  checks in their existing order, with the structured tunnel check last, and keep parsing at its current earlier point
  in Draft::to_save. No duplicated grammar, comparing error strings, bypassing recipe checks or changing wire types. No
  new saved state.
- Keep failure location with the existing error and draft. Resolve its position against that same draft to find the
  input. Host changed/reload already clear the error. Recipe Editor::error already filters against the draft. Use
  ordinary focus and reveal for an explicit visible Save or the editor’s leave-question Save after dismissal. Ensure the
  box remains visible after the pinned message changes layout. Cover both recipe mounts, including Add host. The
  Settings closing sequence calls Editor::save separately via Edit::Recipe in settings/editing.rs. Its form_scroll
  currently returns None for recipes. Reuse CloseScroll and Reveal::Control for the bad field when the existing
  show_or_report/may_reveal path shows that failure. Never grab focus in the common save routine irrespective of origin.
  If the user has moved on, preserve search, page, focus and text and report the problem as today. No new scheduling or
  modal state. Validation and Add are local, normal saves keep existing busy, close and section-switch contracts. Leave
  helm refusals and live connectivity failures alone.
- Keep the unrelated New recipe opening issue in added-form-rows-start-unfocused.md when reviewing effort records. Host
  limit feedback already landed. Preserve the separate desktop link tunnels and all identity, launch, draft, consent and
  exposure constraints.

## Proposed rule edits

Append to the existing summaries. Keep the full current details, including the exact field names and access warning in
R-35CEX. Add the relevant test references. No new ID or security-rule change.

- CONTRACT/hosts-connection.md R-35CEX currently “Only ordinary SSH hosts offer Tunnels after Credentials. Saving
  replaces that host's outbound mappings, separate from recipe tunnels and desktop localhost links. Warn prominently
  that any process on the remote host, including other users' processes, can reach those services while connected
  (fields and status in detail).” Append “Keep the direction and field labels visible on filled rows. Add tunnel focuses
  the new Remote port. When Save finds an invalid field, name its row and field and bring it into view.”
- CONTRACT/environments-recipes.md R-Q5RRJ currently “A recipe tunnel makes an environment loopback port reach a host
  and port as seen from the helm's machine.” Append “In both recipe editors keep the direction and field labels visible
  on filled rows. Show the 32-tunnel limit beside Add tunnel, which focuses the new Inside port. When Save finds an
  invalid field, name its row and field and bring it into view whenever showing the failed form (R-MBG7X).”

## Tests for execution

Exercise both port positions, blank and invalid host, zero, overflow, reserved and duplicate listeners, allowed repeated
destination and destination 22, bracketed IPv6, cap and over-cap, existing plain errors and recipe error precedence.
GPUI checks should type after Add, verify populated labels and accessible warnings/limit, remove an earlier row, fail
Save offscreen and verify current number, field visibility and corrected payload, including in short windows. Check the
recipe leave and Settings close paths with and without intervening input. Preserve untouched reload focus, existing host
busy and identity tests, and Add host’s embedded editor. Inspect affected goldens.

Pin R-Q5RRJ in settings/CONTRACT.md implements_rules. Update form_scroll comment. Reveal only for the actual field error
stopping this close.

- R-FCTN5, settings/INTERNALS.md. Replace summary sentence “Show that page scrolled to that refusal, question or
  missed-host lines only if the user waited (R-NR1D5, R-MBG7X).” with “Only if the user waited, show the page with the
  refusal, question or missed-host lines in view and reveal any recipe tunnel field that failed validation (R-NR1D5,
  R-MBG7X, R-Q5RRJ).” Replace “The recipe, credential and custom agent editors pin their refusals by the footer and
  scroll nothing.” with “The recipe, credential and custom agent editors pin their refusals by the footer. They scroll
  only to reveal a recipe tunnel field whose validation stopped the close (R-Q5RRJ).” Keep the rest, add a closing Save
  test reference. The same decision requires revealing that field, and R-MBG7X and the 2026-12-27 Settings history
  preserve the latest close press across the sequence.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/tunnel-field-labels`. Follow
`plans/.agents/outside-files.md` for record ownership and pushes. Start fresh only if absent. Otherwise read the whole
log, reconcile it with VCS, open PRs and the latest Decisions and resume at the first unfinished step. Decisions
override earlier instructions.

Start the watchdog below immediately after resume and before delegation. Use no-workhorse mode. Never load, invoke or
follow scode-galaxy-brain or scode-model-routing. If already active, block before dependent work. Never assign your own
work to a weaker model or lower effort. Consider same-model, same-effort subagents when they save time without
sacrificing quality. Separate conflicting writers in worktrees or jj workspaces and integrate their work yourself.
Launch natively when available, otherwise via `scode-harness-shellout`. The independent PR gate and required checks in
`plans/AGENTS.md`, "Sub-agents this file requires" are exempt, including resume, question and report cold reads, spec
compliance, landing and user-facing text reviews. Keep their assigned models.

Build a linear stack of small coherent draft PRs with jjstack from main@origin or this plan's open PRs per steps 6–9.
Use `plan/tunnel-field-labels/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
including resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark
push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits,
fragments and validation. Leave website docs and screenshots alone.

Before finishing each PR, require one fresh independent **opus high** reviewer (maintainer choice 1), with no author
conversation. Give the checkout root, range or bookmark, goal, relevant instructions including the full test checklist
when applicable, and a private findings file. Review for correctness (bugs, missed cases, invariants and acceptance
criteria), design fit and simpler alternatives, and idiomatic code. Report most severe first with file, quoted code,
problem and smallest fix. Edit nothing else and touch no VCS state. Address findings before moving on.

## Scope and decisions

Before a substantial departure or another repair round on a repeatedly corrected component, have a fresh reviewer at
your own model and effort reassess necessity. Supply the request, choices, outline, constraints, implementation paths,
diff, proposed departure, reason and rejected simpler option. Name a private output file. Reuse a suitable independent
checkpoint. Include this charter.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Bound delegates to the outline. Have them leave unexpected mechanisms unbuilt and report dependencies, checks and
omissions. Decide routine forks including close reuse calls within scope after reassessment. Remove needless machinery.
Log major choices and alternatives as DECISION when made. Never ask anything in conversation, even an optional question.
If an expansion, weaker guarantee, omission or required decision lacks an agreed fallback, continue independent work and
block per step 10. Neither review nor logging grants approval. Remove excluded work and checks when scope shrinks. Put
remaining facts and follow-ups in the report.

Done when all acceptance criteria and latest Decisions hold across open, independently reviewed PRs, with the assigned
TODOs removed in the last PR. Then follow steps 11–12 for final checks, report, delivery and close.

## Resource watchdog

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use `farhelm-plan-tunnel-field-labels-watchdog.json`
in the executing checkout's parent, outside records. Sample every 60 seconds with one `--path` each for checkout, home,
system temp, status directory and session scratch. Restart to include any new worktree or build directory on another
filesystem. Keep defaults. Alert below 5 GiB free (a quarter on filesystems smaller than 20 GiB) or below both 10% and
20 GiB, and for available memory including cgroups below both 10% and 4 GiB. The sampler reports first shortage, each
further quarter lost and recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

Leave the brief to plan review. Reassess in the delivery report and recommend what to take on next or whether to stop.
Leave status, direction, existing decisions, review sections and new TODOs to plan review.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

Apply R-35CEX, R-Q5RRJ and R-FCTN5 and the Settings manifest pin as quoted above.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-07KG1 — The GUI learns about the helm only over the wire
- R-07RYQ — Host text is escaped
- R-0GZCQ — Failed operations surface
- R-1AA63 — Only the user moves focus
- R-1CA9Z — One owner per app-wide concern
- R-1FPMZ — Recipe create and update routes
- R-1Q5TH — The page behind a modal dialog is inert
- R-1Q83D — Out-of-date and disk size warnings
- R-1Z8ZE — Ordinary SSH host outbound tunnels
- R-2743Q — How Settings saves
- R-2805S — Nothing closes what it did not open
- R-2JC9M — Footer buttons act only on their own page
- R-32JTB — Waiting for a round trip is accepted
- R-35CEX — An ordinary SSH host's Tunnels section
- R-37Z8X — The helm picks every tunnel destination
- R-3K9DF — Escaped to show, raw to edit
- R-3PHWN — Recipe labels
- R-3W8WF — Saves check their credentials transactionally
- R-44AXK — Layout costs show only at scale
- R-45V35 — Host dialogs in a short window
- R-48RSY — Switching host settings sections
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4EZSC — A close waits for work in flight
- R-4H0W7 — Cards in Settings
- R-4J7VJ — Every control has hover text
- R-4K6V3 — Nothing detaches
- R-4QMTF — Scrolling from a control inside
- R-4QT1V — Saving an ordinary SSH host's outbound tunnels
- R-4XB1H — Reveal by the least distance
- R-4YYYY — The Settings layout
- R-4ZHP5 — Closing saves every loaded draft in sequence
- R-51HMW — Values held ahead of the store
- R-51X61 — Completions ask whether the user moved on
- R-569FE — Threat scope and deliberate setups
- R-56SP9 — A newer dialog keeps Settings open
- R-595EX — Endpoint URLs
- R-5HAG9 — No non-Rust runtime code in the desktop app
- R-5MTN3 — Wire types exist once
- R-5S7YT — Recipe writes notify
- R-67WK1 — Touched fields
- R-68T9A — Failed saves
- R-6A4K7 — A notify during prepaint is dropped
- R-6EQWQ — A refused page Save does not pull the user back
- R-6V6DF — Input after a dismissal is ordinary
- R-6VNWV — Tunnel consent
- R-6XCCZ — Changes arrive before the reply
- R-73S9R — Keyboard access to dialog notices
- R-75NAZ — A refused save while Settings closes
- R-7D4YH — Trust revocations are written at FULL
- R-7HPJ6 — Answers apply to the drafts they started with
- R-7P3DR — A saving Save button is busy
- R-7RVP9 — How Farhelm's components connect
- R-80DKA — Where the recipe editor puts focus
- R-87W6Z — A failed save and closing Settings
- R-895Y0 — Late moves respect the user
- R-898GY — No optimistic updates
- R-8AQQD — The control keeps its arrows and Space
- R-8E0C9 — The moved-on test
- R-8GH0R — The per-step focus invariant
- R-8JZA6 — No quiet focus landings
- R-8MRC4 — No threads, sleeps or clock reads
- R-8STPK — Recipe names are sandbox name parts
- R-9CBSD — Focus reactions are tested in-process
- R-9HM01 — Size validation across recipe representations
- R-9K1CK — A held or composing Enter answers nothing new
- R-9VCZC — No automatic retry
- R-9XYC5 — Reconnecting settings saves are one-sided
- R-A0269 — Editor actions sit in the dialog footer
- R-A373P — The minimum window size
- R-A9CWW — Shrinking needs a zero minimum
- R-AMCX3 — What is announced as it appears
- R-AXZPT — Help on keyboard focus
- R-BDE4P — What a recipe holds
- R-BHA03 — One element escapes and isolates
- R-BN9KY — Directional trust
- R-BWV30 — Tunnels belong to their connection
- R-C3KTG — No path from the GUI to the helm
- R-CC2S1 — Moving a configuration between machines
- R-CC888 — Recipe labels
- R-CEG08 — Clicks ignore the keyboard's click
- R-CNNSD — The endpoint picker
- R-CYFE7 — Answers act on what the question showed
- R-D2FPQ — Outbound tunnel lifecycle
- R-D4YBF — Keeping the typing line in view
- R-DBKX9 — The dismissal hook
- R-DJG9G — A result the user waited for lands somewhere safe
- R-DK175 — Closing returns focus
- R-DP4DG — Outbound tunnels
- R-DT3YT — Acting on what was shown starts at the control
- R-EAETN — Tunnel hosts
- R-EB2EB — Package words
- R-EF0DR — Unsupported configurations are refused
- R-EJJ1R — GUI writes never undo agent or CLI changes
- R-EV4ZQ — Section switches keep work
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F8C4B — The foundation map
- R-FDMZZ — The settings dialog's fixed frame and section sidebar
- R-FSJA7 — A modal dialog keeps Tab inside
- R-FZ5CF — The one move waiting for a frame
- R-G645K — No unwrap or expect where callbacks reach
- R-G8CKR — The host settings dialog
- R-G9KB0 — Input acts on the frame shown
- R-GF2M4 — What the user did not start never takes focus
- R-GN61V — One dialog frame
- R-GRY51 — Outbound tunnels belong to one SSH installation
- R-GTEKC — Tracking focus goes through the coordinator
- R-H6N07 — Leaving the editor
- R-H800G — No private copies of shared state
- R-H8X3D — Recipe write bodies
- R-HHRNV — Button-only regions on macOS
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-J71VR — One code path moves focus
- R-JAXZF — Focus after Settings closes
- R-JS8ZS — Deferred focus never redirects typing
- R-JT9J7 — Pages hold their own card bodies
- R-K8WN2 — A click on empty space keeps focus in the listed dialogs
- R-KJ5VF — Same operation, same behavior
- R-KR9GC — Focus stays inside a dialog or menu
- R-KVEEM — The inline recipe editor
- R-M101V — Recipe names
- R-MBG7X — A close that saves
- R-MGT79 — No deferred focus moves
- R-MV2BV — One recipe vocabulary
- R-MXNY1 — One logical host
- R-N9C6S — No other concatenation
- R-NFSX3 — A very short window
- R-NHFCJ — Recipes hold credential names only
- R-NJES0 — Every control is labelled, helped and roled
- R-NQMYN — A new identity is asked about again
- R-NR1D5 — Closing waits for outstanding work
- R-NS0X3 — The unsaved-changes question
- R-P63VN — Saves keep the API's semantics
- R-PCB77 — Clicks on a dialog's empty space
- R-QA2VK — The ring follows the latest press
- R-QDBET — Rust, tokio, one workspace
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-R73TB — Error codes do not cross abstraction levels by default
- R-RBT5F — A refresh never changes what the user is typing
- R-RK2HF — The editor's cards
- R-RQADB — Not-yet-drawn controls are not revealed
- R-RW94D — Newer moves win
- R-S9FHB — The Software block
- R-SAMRN — Ids name the thing, not the position
- R-T2QB1 — A form's own Delete confirmation does not hold Settings open
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-T9NMW — A destination change keeps settings
- R-TCEW9 — Delete in the footer
- R-TTVXZ — The recipe editor embedded in Add host
- R-V1HRE — No network listeners but outbound tunnels
- R-V4D20 — Moves inside the open dialog
- R-V4FJX — The helm is a nearby remote for Settings
- R-V4P1S — A result the user moved on from waits
- R-VE9DD — The test text system is fake
- R-VJ0D4 — Host settings drafts and dismissal
- R-VZ0AB — text! in an iterator repeats its id
- R-VZESP — The editor in Settings
- R-W34RE — When recipe edits take effect
- R-W4PPP — Every scrollable region is keyboard-reachable
- R-W6A8Z — Claiming tunnel ports
- R-W991D — Undecodable recipe diagnostics
- R-WNTDZ — Input a refresh invalidates keeps focus
- R-X423Y — Configuration bundle shapes
- R-X654M — Outbound connection inventory
- R-X9EF2 — What proceeds and what waits during a pending launch
- R-XBPQ5 — Focus stays in the open dialog, menu or question
- R-XMES4 — One way to save
- R-XQSR9 — Loading an untrusted bundle
- R-XRPMG — The leave question and Tab order
- R-XTSRJ — Launches and registry changes exclude each other
- R-XWXS5 — A description is help
- R-Y7AMH — The editor in Add host
- R-Y8MF7 — The sandbox form
- R-YQD2C — Importing replaces the configuration
- R-Z0J91 — Tunnel consent
- R-ZAXXN — The default for a failed GUI save
- R-ZQNZD — This part is the focus rulebook
- R-ZXHK1 — Theme tokens only

### Concerns

- R-3BX7G no. Proto path triggered routing but error types are internal to local calls. No wire, version, fixture or
  acceptance change.
- R-6D400 no. No running host protocol or snapshots.
- R-RDJKN no. No site, fetch or feedback changes.
- R-ZM4W8 no. Same persistence, defaults, bundle and restart state. Location is draft-only.
- R-QMPWJ no. No running-session input or path changes.
- R-C5698 no. No installer, updater, Mac layout or releases.
- No CLI or terminal changes, outbound calls, trust, credential, destructive or per-harness/provider changes. No missed
  semantic trigger.
- Short UI operations yes. Add and local validation finish synchronously. Existing busy form, launch guard and close
  sequencing govern sent work. Existing permitted navigation during the sequence remains guarded by the latest close
  press. No new overlap.

## Release note

No release note needed.
