# Browse folders in New

- **Browse folders beside Folder in New.** Show progress, errors and results there. Open parent and child folders until
  I choose Use. Put hidden folders last, restore focus safely and leave completion while typing for another decision.
  Effort: `efforts/user-experience-tweaks.md`.

## Maintainer choice

The maintainer chose this task separately from the other two in the effort brief. Limit this plan to the request above.

## Implementation and acceptance criteria

Suppose Folder says `~`. Open Browse, then work, then api. Each press reads one level on the chosen host. Parent takes
you back to work. Only Use changes Folder to the current resolved directory, without launching. Cancel leaves Folder as
it was on entry. A link to a directory opens its target, so Parent follows the resolved directory and Use picks the
resolved path. That's a difference from today's click on a child, which picks the child's spelling immediately. An
unreadable child can no longer be picked that way. A user who knows an executable but unreadable directory can still
type it. Keep the last successful level usable on a refused navigation and identify which path failed. The first read
can fail with only the error and a way back. No history stack is needed.

## Smallest implementation

- Keep both entry points and the shared New and Clone form. Preserve `offers_browse` and its held-folder, checkout and
  new-environment exclusions. Search's **Browse this path** already applies its typed path before browsing
  (view/search.rs, Row::BrowsePath). Keep that choice on Cancel, clear search and leave focus there on acceptance per
  R-17G3N. Do not move focus asynchronously to the listing. Reveal the inline controls in the form scroll region on the
  initiating action, including search and navigation from the bottom of a long list.
- Move the one view/browse.rs listing into the Destination card under the address in view.rs. Include ordinary pending
  text, escaped warning/alert, explicit truncation, “No folders to show” only for uncut empty results, “Only part of
  this folder was checked or shown. You can type the full path in Folder.” whenever cut, and accessible actions with
  accurate help. Use the existing buttons, beside-list help edge, host text and dialog focus coordinator. Give child
  controls path-based identities (today's launcher-browse-{index} is unsafe when levels replace each other, R-SAMRN).
  Use HostText on decode. Keep exact host strings for requests and picks. Let Use call take_browsed, including
  folder_picked, edit_folder, sync_fields and changed. Parent and children call the existing browse request with their
  returned paths.
- Keep BrowseKey as the original draft anchor (host, incarnation and draft folder). Pass the requested path separately,
  renewing the existing Rc identity each read even for a repeated path. Otherwise follow_browse drops a child as soon as
  the unchanged draft is redrawn. Check the current anchor and listing identity at activation as well as reply. Preserve
  invalidation on reconnect, edits, changed destination and Undo (R-VWK8B, including same-path pending vs completed). A
  dismissed read's late reply cannot reopen the list. Reuse operations::send and POST /api/browse-directory with
  expected_incarnation and membership_only false. The helm already refines history on successful explicit reads. Cancel
  discards the provisional choice only, with no rollback. Keep the separate automatic membership check and its Latest
  debounce untouched. No new API, timeout, cache, traversal, completion, persistence, or filesystem access in the app.
- Treat a level read as a short operation. Keep New open, with progress and deliberate cancellation. While waiting,
  prevent repeat Browse/navigation/Use, competing launch or save and inadvertent dismissal by keyboard and pointer.
  Guard the reverse order as well, including a launch already waiting on a prerequisite or a settings write. Preserve
  specified cancellations, including Undo, and template actions required by R-Y78T9 and R-ESBSE. Retire the pending read
  before changing its destination. Do not freeze unrelated work or turn the whole browsing session into a second modal
  dialog. Once answered, the form remains editable. Use the existing dismissal hook to cancel browsing on Escape after
  higher-priority consumers and guard held Escape. Distinguish the local Cancel from the launcher's own Cancel. Return
  focus on Use or local Cancel to Browse, which has a harmless Enter. Folder and empty search both launch on Enter. On
  navigation keep a surviving safe control available near the listing, e.g. local Cancel, and use the existing focus
  recovery for disappearing controls, respecting an intervening focus move or covering layer (R-RW94D). Update stale
  comments including view/latest.rs if press behavior changes.
- In Supervisor::select_directory_browse_children order the scanned candidates by whether the final component starts
  with a dot, then existing byte order, before both the 200-item and 64 KiB encoded reply caps. Keep the 1,024-entry
  scan limit. In the GUI stable-partition returned children on that same literal basename test once on receipt,
  including truncated replies. This gives older compatible supervisors the same display order among returned names. It
  cannot recover a visible folder an older host omitted. The supervisor owns selection and the GUI owns presentation of
  older results. A local boolean key in each avoids introducing a new public protocol helper or dependency for a single
  predicate. No receiver relies on the prefix being complete or on a new wire meaning (R-EF62Q, R-BHMV9). Case folding,
  new labels for basenames, filtering and pagination were not adopted.

## Product rules and scope

Keep R-BMT37 (one bounded level), R-EJQPF (Browse picks unbound, history stays bound until a pick), R-17G3N, R-GRJYD,
R-E3V4R, R-YPHS5, R-9RDJC, R-QXVGM, R-G9KB0, R-07RYQ, R-KR9GC, R-NE0C2 and the separate folder check rules. Update
enforcement for R-YAFBF and R-BMT37 if renaming browse_lists_one_level_and_taking_a_folder_chooses_it.

Proposed addition under The working directory in CONTRACT/launcher-flow.md. No current rule for this interaction. “In
New and Clone, Browse shows progress, failures and the current level beside Folder on an existing host with an editable
folder. Search’s Browse this path applies the typed path before browsing. Opening a parent or child leaves Folder alone.
If that read fails, identify the failed path and keep the previous level available. Use picks the current resolved
directory. Cancel discards only the browsing choice. Both return focus to Browse without launching. Show folders whose
names start with a dot last. The supervisor gives other folders priority among scanned entries before cutting the reply.
An older supervisor may have omitted them.” Tie enforcement to the GUI and supervisor tests.

R-YAFBF currently reads “The create form provides a directory picker and completer against the target host's
filesystem.” Its detail only names the picker test. The implementation filters history while typing and checks an exact
path. The maintainer explicitly deferred completion. Preserve the existing promise and outstanding finding for separate
decision, without claiming the picker fulfills the completer or silently removing it. Avoid changing search focus or
granting overlap while waiting without a decision.

## Checks to plan

Use the real launcher over FakeHelm. Hold a reply and inspect actual viewport placement, including a narrow form and a
scrolled search invocation. Exercise Parent, child, resolved symlink target, Use, local Cancel and Escape by keyboard
and pointer. Check untouched and history-bound drafts until Use, safe focus, no accidental launch or stale row action,
and no duplicate request during the wait. Include a failed child, empty root, misleading truncation, escaped peer path,
mixed dot names from an older host, and a stale reply after cancellation and reopening the same path. Preserve existing
reconnect, Undo, search, hidden-control and automatic-check cases. Adapt edit-during-wait tests to explicitly cancel
first if editing is gated. The browse_request helper currently answers extra requests silently, so count them when
asserting no overlap. Extend sorted_scanned_candidates_apply_item_and_byte_limits with dot names that would crowd out
ordinary names under each cap, reversed enumeration and a dot-prefixed parent.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/browse-launch-folders`. Follow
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
Use `plan/browse-launch-folders/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use
`farhelm-plan-browse-launch-folders-watchdog.json` in the executing checkout's parent, outside records. Sample every 60
seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart to include
any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter on
filesystems smaller than 20 GiB) or below both 10% and 20 GiB, and for available memory including cgroups below both 10%
and 4 GiB. The sampler reports first shortage, each further quarter lost and recovery.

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

Add the rule quoted under Product rules and scope. Preserve R-YAFBF.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-039HR — Paths must be valid UTF-8
- R-04C7G — Confirmations stay modal until submission
- R-06PFW — Launcher host reads are bounded
- R-0776A — Mixed versions are normal
- R-07KG1 — The GUI learns about the helm only over the wire
- R-07RYQ — Host text is escaped
- R-0ASCM — Folder labels
- R-0GZCQ — Failed operations surface
- R-0QTCA — Presses in the launcher apply to its draft
- R-0S4WZ — Only the user's own selections teach defaults
- R-0XVZ2 — Choosing a folder entry
- R-169ME — Messages stay beside the actions
- R-17G3N — Accepting a result
- R-17MA0 — Ordered by default
- R-1AA63 — Only the user moves focus
- R-1CA9Z — One owner per app-wide concern
- R-1ZM6T — Dropping a waiter cancels nothing but an attachment upload or a contents copy
- R-2456G — The danger banner
- R-28N2Z — History re-reads and the checkout revision
- R-2N1JJ — A slow host is slow
- R-2S4A6 — What Restart may and may not change
- R-2YBBH — What Restart with holds
- R-392EN — Folder checks are serial
- R-3K9DF — Escaped to show, raw to edit
- R-3MP7K — The checkout Folder line
- R-44AXK — Layout costs show only at scale
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4J7VJ — Every control has hover text
- R-4K6V3 — Nothing detaches
- R-4KRJE — No folder row starts highlighted
- R-4M5QD — Where a clone starts
- R-4QMTF — Scrolling from a control inside
- R-4S0VS — `~` is expanded once
- R-4VP47 — Templates picked before the model list is read
- R-4XB1H — Reveal by the least distance
- R-505C2 — The New dialog stays with the install
- R-51X61 — Completions ask whether the user moved on
- R-5HAG9 — No non-Rust runtime code in the desktop app
- R-5QZ93 — Recent history per installation
- R-5V0X2 — No cross-version message handling
- R-62WE3 — Shipped versions take only additive fields
- R-66QX4 — Membership is advisory
- R-6A4K7 — A notify during prepaint is dropped
- R-6E7NY — Inline questions take Escape first
- R-6F1W6 — Folder refusals mark the field
- R-6F4V1 — The default seeds once
- R-6HJWY — Task handles belong to operations
- R-6S59J — The automatic folder check
- R-79819 — Where membership comes from
- R-7DQPY — The permission check is point-in-time
- R-7KPFS — Host text is a type
- R-7WYCK — When hover text appears
- R-7Y3X4 — The side column
- R-8885F — Replace keeps the host and destination
- R-895Y0 — Late moves respect the user
- R-89C82 — The form's order
- R-8AQQD — The control keeps its arrows and Space
- R-8E0C9 — The moved-on test
- R-8EQFY — Lists with help edges
- R-8F135 — The helm and the supervisor meet over the wire
- R-8GH0R — The per-step focus invariant
- R-8MRC4 — No threads, sleeps or clock reads
- R-8X47Y — Keyless sends
- R-95RYK — Host values in hover help, and what a menu item's description says
- R-97TAW — The router owns accepted work
- R-9K1CK — A held or composing Enter answers nothing new
- R-9K7JW — Browse refusals
- R-9RDJC — A held Enter
- R-9TKH5 — Spaces, Escape and closed results
- R-9XP79 — Enter in the folder field
- R-A280D — Membership-only browse
- R-A646P — The footer
- R-A9CWW — Shrinking needs a zero minimum
- R-A9P49 — How `~` resolves
- R-AHFM9 — Other hosts never wait
- R-APDH7 — The helm client owns the GUI's network I/O
- R-AQDRR — Applied recents keep their installation
- R-BHA03 — One element escapes and isolates
- R-BHMV9 — When the protocol bumps
- R-BMT37 — No recursive folder search
- R-BN9KY — Directional trust
- R-CEG08 — Clicks ignore the keyboard's click
- R-CK99T — History picks carry their installation
- R-CPPQK — Back to a folder
- R-CS7NM — Other reads are ordinary commands
- R-CZJE4 — Remote host failures stay contained
- R-D243J — One path builder
- R-D5KC3 — Host picker keys
- R-DA72H — Recorded only on success
- R-DBKX9 — The dismissal hook
- R-DJG9G — A result the user waited for lands somewhere safe
- R-DRAAD — The launcher holds still around a template save
- R-E2B4V — Where the folder check does not run
- R-E2H8W — An infallible, ordered stream
- R-E3V4R — Tab order and starting focus
- R-E830M — No per-request deadline
- R-EF62Q — Browsing happens on the target host
- R-EFS5P — Clone is a pre-filled create
- R-EJQPF — A history folder stays on its installation
- R-ESBSE — Focus when a shortcut applies a template
- R-EYQVX — What search matches
- R-F7JYD — The boundary of the slow-host allowance
- R-F8C4B — The foundation map
- R-FB2G4 — The prefilled folder
- R-FD7CR — What Enter applies
- R-FECK4 — Ordered commands wait only on bounded replies
- R-FSJA7 — A modal dialog keeps Tab inside
- R-FZ5CF — The one move waiting for a frame
- R-G2CDR — An unopened launch notice comes back
- R-G5A4N — Folder and checkout in a new sandbox
- R-G645K — No unwrap or expect where callbacks reach
- R-G9KB0 — Input acts on the frame shown
- R-GESSP — What Save as template offers checked
- R-GHG95 — The additive rule
- R-GKP1N — Filesystem aliasing is unsupported
- R-GMYWK — Checkout and folder inside a container
- R-GN61V — One dialog frame
- R-GRJYD — The Destination card
- R-GTEKC — Tracking focus goes through the coordinator
- R-GTHSB — Recent folders keep their installation
- R-GZH60 — A launch never overtakes an earlier template save
- R-H223C — Veil presses
- R-H68JG — Typing never changes the destination kind
- R-HHRNV — Button-only regions on macOS
- R-HQQK0 — Focus after the notice
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-J71VR — One code path moves focus
- R-J76YW — What does not survive a reset
- R-JDHR5 — The waiting default is part of the draft
- R-JGR7C — Owners stay open during an attempt
- R-JH3ZF — An existing directory, named absolutely
- R-JM7S7 — Enter on a dialog container presses its main action
- R-JS9B1 — Only the greeting crosses protocol versions
- R-K306Y — Shared browse workers
- R-K8WN2 — A click on empty space keeps focus in the listed dialogs
- R-KAVJ2 — One launcher
- R-KB711 — Close goes through the hook
- R-KB8RG — Escape on an inline question
- R-KBF6F — The read-only Folder line
- R-KD04V — Everything else starts over
- R-KEJ14 — A reset drops reads and keyless sends
- R-KJ5VF — Same operation, same behavior
- R-KNSJK — One scroll stop
- R-KR9GC — Focus stays inside a dialog or menu
- R-KT45S — Trust in a supervisor is scoped by effect
- R-MC5FK — No template press during the YOLO host write
- R-MGT79 — No deferred focus moves
- R-MH2DV — Long lists give a text width
- R-MQ2SJ — The launcher stays hidden through a wake
- R-N05K3 — Seeded scheduling in-process
- R-N11FS — No folder dropdown for managed checkouts
- R-N11WK — Dismissal order in the command pane
- R-N9C6S — No other concatenation
- R-NE0C2 — Closing the folder dropdown
- R-NJES0 — Every control is labelled, helped and roled
- R-NK265 — Supervisor ids cannot retarget a request
- R-NPQ44 — Help beside lists
- R-P2EH0 — Enter on an arrow-key highlight
- R-P8CTX — A launch pressed while the setup setting is read
- R-PFA82 — The reset drops async owners
- R-PPBCM — The Enter rule for choice controls
- R-PQZPJ — One snapshot reader
- R-PZ31S — Why a scoped query found nothing
- R-Q6GC6 — Using a recent setup
- R-QH32R — Scrolling changes nothing else
- R-QNDMB — Re-seeding the folder
- R-QRM58 — The membership-only browse
- R-QTZK0 — Help for keyboard focus
- R-QXVGM — Message colors
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-RASGT — Working-directory admission
- R-RBT5F — A refresh never changes what the user is typing
- R-RJXW9 — One action, not a wizard
- R-RPNXY — Escape closes one layer at a time
- R-RQX27 — No cfg(test) branches in production code
- R-RW94D — Newer moves win
- R-S5F31 — The pending launcher hides and stays busy
- R-S6GA7 — The server owns accepted work
- R-S6TPM — Query notices have their own area
- R-SAMRN — Ids name the thing, not the position
- R-SFGWP — Features build commands
- R-SK9D8 — Answers act after their source warning
- R-SSYB3 — The wide command pane
- R-SWD0C — Button tiers
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-THAT6 — Search results and recent setups against held fields
- R-TS3PM — Latest wins only when declared
- R-TZDNA — Each press is its own batch, in order
- R-V21EK — Direction isolation
- R-V3TH6 — The folder dropdown floats
- R-V4D20 — Moves inside the open dialog
- R-V4P1S — A result the user moved on from waits
- R-VE9DD — The test text system is fake
- R-VWK8B — Undo retires in-flight authority
- R-VYHXV — Applying a batch leaves focus where it is
- R-W091R — Results take over the column
- R-W4PPP — Every scrollable region is keyboard-reachable
- R-WEB5Y — The folder warning is advisory
- R-WHFSN — A vanished choice
- R-WRWWN — Background updates and the next frame
- R-X1DWV — Inconclusive and stale answers
- R-X617Z — Keyboard in the side column
- R-X7RG1 — What Escape closes
- R-XAFRE — One destination control
- R-XBPQ5 — Focus stays in the open dialog, menu or question
- R-XENXN — A banner lasts until the draft is edited
- R-XH3G1 — Launch waits for the default
- R-Y0FQK — A launch that changed under the answer
- R-Y78T9 — The chord in an open launcher
- R-Y8JWQ — Protocol bumps are not a design downside
- R-YAFBF — A directory picker on the target host
- R-YE8RH — A remembered folder that is gone
- R-YPHS5 — Enter on the form's controls
- R-YPT41 — Held, modified and other keys
- R-YQCPT — Spelled-out invisible characters
- R-YT23K — Named guards still hold
- R-YX48Z — Why folders are bound to installations
- R-YYTPX — The unordered lane
- R-ZN25R — What invalidates a checkout preview
- R-ZVB57 — Enter on an empty search
- R-ZW3TV — The folder dropdown
- R-ZXHK1 — Theme tokens only

### Concerns

- R-3BX7G. Only the order and subset of values visible in a bounded listing change. No change to what messages, values
  or meanings a peer accepts. Reviewed proto, grid, direct-agent and launch boundaries, relay and credentials, and
  durability rules. No affected snapshot or version trigger. A comparator's effect on selected values is semantic and
  the protocol dependency already routes.
- R-6D400. No host stream, replay or checkpoint change.
- R-RDJKN. No release site or feedback effect.
- R-ZM4W8. No change to persistence, restart behavior or defaults. Existing history refinement may still finish after
  dismissal.
- R-QMPWJ. No paths or input to a running or resumed session move.
- R-C5698. No install, Mac bundle, update or publication change.
- No CLI or terminal changes, outbound connection, credential, trust decision, destructive action or per-provider or
  per-harness branch.
- Short UI operation, yes. Each async read keeps the launcher open and visibly busy. Guard both entry points,
  navigation, Use, launching and saving in both orders for keyboard and pointer. Retain deliberate cancellation, Undo
  and required template transitions. No background exception. Cancel only retires the local identity. A late host
  operation can finish without reopening the browser.

## Release note

No release note needed.
