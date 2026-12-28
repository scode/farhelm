# Use the session list from the keyboard

- **Use the session list from the keyboard.** Let me move from a terminal to the current session in the list and back,
  mark and unmark sessions without opening them, and keep my marks. Give Settings a Mac menu item and Command-comma.
  Effort: `efforts/user-experience-tweaks.md`.

## Maintainer choice

The maintainer chose this task separately from the other two in the effort brief. Limit this plan to the request above.

## Approved keyboard behavior

You are typing in session A. Press Command+B on Mac or Ctrl+Shift+B on Linux. A scrolls into view and its open button
gets focus. Press M, Tab (Option+Tab on Mac with Keyboard navigation off) through the existing controls to B, press M,
then use the same shortcut to type in A again. Both marks remain. A second fresh M on the same button removes its mark.
Enter and Space still open the session and clear marks. Escape in the list still clears marks. Tab in a terminal still
reaches the program.

On 2026-12-28 the maintainer chose the proposed keys and fallback, accepting the following tradeoffs. A Linux program
using Ctrl+Shift+B loses it. Plain Ctrl+B stays available. Choosing a different chord changes which program bindings
lose out. Command+comma is already requested. All three chords can currently be saved for Mac dictation. Reserve all
three in the existing shared RESERVED_VOICE_SHORTCUTS, following the precedent in spec-lore/HISTORY.md around line 2331.
A saved collision falls back to Right Option, and an old settings bundle containing one is refused. Users can choose
another trigger and export again before upgrading. Letting dictation win would leave the new shortcuts unavailable to
those users. No migration, new preference or wire format is needed. Explain the consequence in the changelog fragment.
Preserve R-AM5N4, R-D864S, R-CTAZT and existing invalid-setting handling.

Preserve host filters and collapsed groups. If A is hidden, focus All without activating it. Users can then choose a
host or expand a group. Automatically revealing A in that case would change what the user chose to show. From the
session with Hosts showing, return to Sessions first. An offscreen row in the current list must actually scroll into
view.

## Smallest design

- Extend actions.rs and main_view.rs with the two actions, using existing binding, ONCE_PER_PRESS and TERMINAL_KEYS
  handling. Keep the focus toggle local to an available session home and the Sessions sidebar. Use the existing focus
  ownership and keyboard_held_elsewhere checks. Respect modal/menu ownership, composition, dictation cancellation,
  repeats, approval isolation and hidden or inert surfaces. Return to the drawn session home via focus.rs (drawn_home),
  including the direct-agent equivalent. No saved previous-session stack, switch, visit or seen side effect. No target
  means no move.
- Use hide_hosts on the list already held by MainView (avoid re-entry via show_sessions) and the current displayed order
  by full session identity. The row_focus entry is a container. Focusing it alone misses the real open button. ListRow
  currently obtains a handle when rendered, which cannot target an unmounted row reliably. Give it the same narrow
  optional caller-supplied focus handle pattern as Button. Keep the open control's tab stop alongside row_focus, with
  the same pruning. Reveal and focus together using the existing reveal_row/scroll_to_reveal_item and focus_control
  machinery. Keep reveal_focused and splice_focusable. No delayed focus theft (R-RW94D), separate traversal model or
  virtualization rewrite.
- Handle fresh unmodified M only when the row's open control itself owns focus. Follow existing row key handling,
  including reveal before acting on an obscured control (R-G9KB0), drag and sweep exclusions. Call row_clicked with
  Gesture::Toggle. This preserves hidden marks and the pointer anchor rules. Keep mark state discoverable in the row's
  accessible description. Use existing Tab traversal, including the Mac keyboard navigation convention. No global M,
  range gesture, arrow-mode changes, second selection store or new tab stop.
- Mac Settings… in the application menu and Command+comma use one main-window action. Install bindings before menu
  construction. Have the gear dispatch the same action. Preserve the actual prior focus and existing settings::open
  arguments. Do not enable it globally in Notices or behind another dialog. No new settings window. Focus and marking
  are synchronous. Settings keeps its current modal behavior. No new async overlap.
- Extend shortcuts.rs with platform-specific actions and a clearly row-local M hint. Keep
  every_chord_the_table_shows_runs_the_action_its_row_names meaningful by exercising M in the proper context. The only
  new state justified here is the stable open-control handle.

## Approved product text

Quoted fragments replace only those fragments. Leave other text intact. No new IDs assigned.

- keyboard-focus, no current rule → “A fresh Command+B on Mac or Ctrl+Shift+B on Linux from the displayed session home
  shows Sessions, reveals the open session's row and focuses its open button. If the row is absent, focus All hosts in
  the rail without activating it. From the Sessions sidebar, including that rail, the same shortcut returns focus to the
  displayed session home. Do nothing without a displayed session home, during composition or while a layer or approval
  card owns the keyboard. Respect capture and dictation cancellation. Neither direction opens a session, changes filters
  or group expansion, or clears marks.” Confirmed.
- keyboard-focus R-Y35VV, summary “the approval-card shortcut (R-54J4H),” → “the approval-card shortcut (R-54J4H), the
  Sessions focus shortcut, the Mac Settings shortcut,”. After “The chord never reaches the program, whether or not a
  card waits.” append “Farhelm also takes the Sessions focus shortcut and, on Mac, Command+comma from the terminal or
  prompt editor. Neither goes to the program.” Confirmed. Keep all approval protections. Record in spec-lore/HISTORY.md
  with the new rule IDs and R-Y35VV, R-1W0T8, R-AM5N4 “The maintainer chose Command+B on Mac and Ctrl+Shift+B on Linux
  to move focus between Sessions and the session home, and Command+comma for Mac Settings. They accepted losing
  Ctrl+Shift+B in Linux programs and reserving all three chords for Farhelm. A stored dictation shortcut on one falls
  back to Right Option. A configuration using one for dictation is refused on import.” Cite actual decision and date
  then, following the 2026-12-26 precedent.
- session-list R-XMZWD, after “Shift wins when both modifiers are held.” append “A fresh plain M on the focused session
  open button toggles the same mark without opening the session, moving focus or clearing other marks. During a drag or
  sweep it does nothing. If the button is out of view, reveal it and wait for another press.” No approval beyond
  requested marking.
- session-list R-H7KEC “Quick switching and shortcuts keep their meaning: session shortcuts act only on the open
  session, whatever is marked.” → “Quick switching keeps its meaning. Session shortcuts (R-SSWX3) act only on the open
  session, whatever is marked. M acts only on the focused session open button (R-XMZWD).” Title “Shortcuts act on the
  open session” → “Session shortcuts and row marking”. No further approval.
- hosts-ui R-84SW3 summary “All, a host avatar, an accepted” → “The Sessions focus shortcut from a session home, All, a
  host avatar, an accepted”. Detail “All or a host avatar returns to Sessions” → “The Sessions focus shortcut from a
  session home, All or a host avatar returns to Sessions”. Covered by focus decision.
- desktop-chrome-and-ui, no current rule → “In the Mac main window, Settings… in the application menu and Command+comma
  open Settings as the gear does (R-7GS15, R-JAXZF). Neither opens it behind another dialog or menu. The shortcut
  ignores repeats and composition and yields to capture and dictation cancellation.” Requested. Confirmed with R-Y35VV.
- desktop-chrome-and-ui R-1W0T8 detail “focusing a waiting approval card, terminal text size” → “focusing a waiting
  approval card, switching focus between the session and list, terminal text size”. Append “Only Mac shows Command+comma
  for Settings. Both platforms show M as local to the focused session open button.” R-8SP9C summary “every app-wide
  shortcut, paste via file upload” → “every app-wide shortcut, M on a focused session open button, paste via file
  upload”. No separate approval. “Focused session row” alone misleadingly includes the row's menu button.

## Checks

Use real dispatched keyboard events from a focused terminal and direct prompt. Check exact control and visible scroll
position on a long list, hidden row fallback, Hosts, round trip with independent marks, unmark, repeated presses, other
controls, typing M in the terminal or a field, Enter/Space opening and Escape clearing. Verify no shortcut bytes or
prompt edits (preserve mode 1004 focus reports) or unintended session switch, and modal, dictation and approval
precedence. Check Mac menu and key invoke the gear destination once with focus restoration and Linux lacks that binding.
Exercise shortcut help, reservation validation, old saved collisions and bundle refusal. Use existing GUI and proto
tests. No new harness.

Count a fresh shortcut press in the active waiting pane once via intercepted_interaction using the original context
before focus moves, preserving throttling. Exclude swallowed repeats, menu clicks and sidebar keys. Exclude Welcome from
session home. Preserve direct agent forwarding to editor, form or transcript. Exercise independent invalid preference
fallback, effective export and rejection in existing helm checks. Include mechanical routing fixes in CONTRACT/index.md.
Add crates/farhelm-proto/src/voice.rs to persisted-state.paths, plus

```toml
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
```

“Use the list's own reveal. For an unmeasured far row use the top-of-row ListOffset fallback as in reveal_yolo_question.
For a partly visible row check the open button itself and scroll it into view. Keep focus synchronous. An M that first
reveals a hidden button changes no mark.”

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/session-list-keys`. Follow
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
Use `plan/session-list-keys/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs, including
resumed ones, instead of stacking corrections. Check claim ownership and push records before every bookmark push. Never
mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for commits, fragments and
validation. Leave website docs and screenshots alone.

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

Resolve the scode-build-goal skill's scripts/watchdog via realpath. Use `farhelm-plan-session-list-keys-watchdog.json`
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

Apply the exact replacements and additions in Approved product text, plus the routing changes in Checks. The maintainer
confirmed the new keys, fallback, terminal exceptions and loss of conflicting dictation choices. Other edits follow
directly.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-01W00 — One meaning for hover and assistive technology
- R-08A13 — Consumed or cancel
- R-093R3 — Selection writes
- R-0GZCQ — Failed operations surface
- R-0M22M — Children emit events
- R-0SDB4 — One shared row
- R-0SXN6 — Shift+F10 opens the menu beside the row
- R-0Y33Y — Where the interaction signal comes from
- R-11XY6 — Interaction signals are throttled on a trailing edge
- R-14JB5 — Escape clears marks in the list
- R-174A5 — No interface zoom
- R-17VXP — Repeat-ignoring shortcuts are listed
- R-1AA63 — Only the user moves focus
- R-1CA9Z — One owner per app-wide concern
- R-1Q5TH — The page behind a modal dialog is inert
- R-1VJTC — The grip
- R-2743Q — How Settings saves
- R-27FD6 — A directly integrated agent's prompt
- R-2805S — Nothing closes what it did not open
- R-2J825 — Races between input means are accepted within a firm bound
- R-2K9Y4 — Full references choose the entry
- R-2P4J5 — Stopping, keeping and discarding
- R-30C28 — Displacement reuses the reset's inert state
- R-35JH4 — Only what the user started opens a layer
- R-39AY2 — One list across hosts, with a host rail
- R-3G09N — One owner of overlays
- R-3VDST — The combined marked menu
- R-3WZXD — The open session outside the list
- R-40VYY — Focus goes on to the editor
- R-46MDH — Only attention to that session counts
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4J40Y — The open session rides outside the query
- R-4J7VJ — Every control has hover text
- R-4QMTF — Scrolling from a control inside
- R-4VTQM — How open and marked rows look
- R-4WMYZ — When the hold ends
- R-4XB1H — Reveal by the least distance
- R-51HMW — Values held ahead of the store
- R-54985 — Modes that take every key arm the slot
- R-54J4H — Reaching a waiting item
- R-5H8MK — Each session's tab choice is remembered
- R-5HAG9 — No non-Rust runtime code in the desktop app
- R-5MTN3 — Wire types exist once
- R-5NHH8 — Sub-second early input
- R-5YFKT — Export & import
- R-60DWB — Where focus returns to an opening button
- R-613A0 — Choosing a waiting request keeps the keyboard on it
- R-691HH — Rows during a hold
- R-6R5W6 — No per-client copies
- R-6V6DF — Input after a dismissal is ordinary
- R-6VHWT — Hold or tap
- R-72Z0W — The Hosts surface
- R-75PZX — What decides what the pane mounts
- R-765KA — General statements describe ordinary operation
- R-7GS15 — Where Settings opens
- R-7H6BW — A binding's action can ask whether its key was held
- R-7J8AC — Per-feature compatibility is not permission to lose data
- R-7MAKJ — The attention route
- R-7MSZ7 — Focus handles block Tab by default
- R-7P4ZT — Session ids are unique per entry
- R-7PYY6 — Cancelling a drag
- R-7Q1B1 — Keyboard scrolling
- R-7VQSH — Accepted work is neither cancelled nor widened
- R-7WYCK — When hover text appears
- R-7XZJY — Virtualized lists reveal themselves
- R-834EB — No chord prefixes over a terminal
- R-83Z5B — Only a complete listing prunes marks
- R-869QJ — Shift+Enter is ESC CR
- R-895Y0 — Late moves respect the user
- R-8AQQD — The control keeps its arrows and Space
- R-8E0C9 — The moved-on test
- R-8GH0R — The per-step focus invariant
- R-8JZA6 — No quiet focus landings
- R-8NA14 — Notch and ring
- R-8XZ82 — The grace period
- R-91S3P — A manual unread on the open session sticks
- R-9CBSD — Focus reactions are tested in-process
- R-9K1CK — A held or composing Enter answers nothing new
- R-9ZHBH — One keystroke interceptor
- R-A39SS — Changes reach the open window live
- R-AE8SZ — Shift+drag sweeps a range
- R-AM5N4 — Changing the shortcut
- R-AMSNJ — No bare printable keys in text fields
- R-AP3N5 — The Settings sections
- R-APRGK — What cancels a sequence
- R-AVK7G — Marks on a selected row
- R-AXZPT — Help on keyboard focus
- R-B37QE — Same bare ID on two entries
- R-B6QNX — The after-close guard
- R-B7W3Y — When the switch signal is sent
- R-BGYHC — A displaced window goes inert
- R-BKMZE — One action per thing done
- R-BP6YV — Voice preferences in a configuration bundle
- R-C65ZF — Mac menu items follow the focused dispatch path
- R-C6Q1P — Where focus rests
- R-C8037 — SessionKey and SessionRef
- R-CAC7H — Choosing a session focuses its terminal
- R-CAP7W — Full fidelity
- R-CC2S1 — Moving a configuration between machines
- R-CEG08 — Clicks ignore the keyboard's click
- R-CTAZT — What goes with the audio
- R-CTQCG — The open session on a cut host
- R-CZFGC — The set's main surface for a direct agent
- R-D2GV0 — The overlay invariant
- R-D30DP — A terminal prompt
- R-D864S — Voice dictation preferences
- R-DCX45 — Unavailable and removed hosts in the filter
- R-DJ60X — The display hold projects from the captured layout
- R-DK175 — Closing returns focus
- R-DQE7Y — Focusable virtualized rows
- R-DYCFS — Rows run before bindings
- R-EF0DR — Unsupported configurations are refused
- R-EKCCH — The selected session survives by ID
- R-EN4P4 — Cards over dialogs
- R-F15FJ — The window and settings across a reset
- R-F1PHB — The collapsed rail never widens
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F7X9C — The binary references every crate that declares actions
- R-F8C4B — The foundation map
- R-FF3JB — No per-client persistence
- R-FPE95 — What assistive technology and the test bridge see
- R-FSJA7 — A modal dialog keeps Tab inside
- R-FVEH4 — Visit history
- R-FZ5CF — The one move waiting for a frame
- R-FZ8NX — Persisted data is decided per feature
- R-G2PSX — Where the summary card opens from
- R-G6GBH — When a session is marked seen automatically
- R-G77EW — The real TUI is the interface
- R-G9KB0 — Input acts on the frame shown
- R-GP73S — Failed saves that revert and say so
- R-GTEKC — Tracking focus goes through the coordinator
- R-H5R6G — The whole list at every layer
- R-H800G — No private copies of shared state
- R-HHRNV — Button-only regions on macOS
- R-HMNHB — An armed sequence takes typing
- R-HW2AY — Tab-through popovers hold the keyboard
- R-J71VR — One code path moves focus
- R-J76YW — What does not survive a reset
- R-JAXZF — Focus after Settings closes
- R-JB20V — What keeps running behind Hosts
- R-JB2D0 — Pending rows block nothing else
- R-JPMV3 — The floor governs update mechanics
- R-K1HWE — Where the answer keys are read
- R-KAMR0 — When the blocked mark clears
- R-KD04V — Everything else starts over
- R-KE5VJ — A stopped session's card is home
- R-KFDYW — Filtering is not deselecting
- R-KJ5VF — Same operation, same behavior
- R-KR9GC — Focus stays inside a dialog or menu
- R-M35J3 — Shift+click marks a range
- R-M95F6 — The visit history
- R-MC09V — Tab reach per platform
- R-MGT79 — No deferred focus moves
- R-MQ0PF — A narrowed list keeps its count
- R-MX3GK — An unsaved choice applies nowhere else
- R-N004A — Keys only while focused
- R-N3XYY — The order hold
- R-N40W8 — The ask bar
- R-NG7SP — Group context for assistive technology
- R-NHE74 — The Open-Source Notices window
- R-NJES0 — Every control is labelled, helped and roled
- R-NR1D5 — Closing waits for outstanding work
- R-P1QYF — Escape on a card
- R-P8XKC — Enter sends, Shift+Enter breaks the line
- R-PB3GC — Which sessions are marked seen automatically
- R-PC5WR — What keeps the hold
- R-PT2FR — Where fidelity stops
- R-PTEYX — Only displayed marks count
- R-Q2579 — Collapse is shared
- R-Q43TG — When attention counts
- R-Q4DVY — When a finished batch clears its marks
- R-Q4HRN — The Hosts control
- R-Q56DY — Resting places own their handle
- R-Q9DND — Hiding Hosts stops nothing
- R-QA2VK — The ring follows the latest press
- R-QDBET — Rust, tokio, one workspace
- R-QG05J — Dropping held repeats
- R-QHKAV — Switcher and template chords stay Farhelm's
- R-QSAZ4 — The roster of shared preferences
- R-QSGV2 — A modifier used in a chord
- R-QSX65 — Hidden quick-launch preparation isolates the page
- R-QTNR6 — Home never takes focus from a control
- R-QTZK0 — Help for keyboard focus
- R-R3HZT — Open and marked are separate
- R-R3P45 — The terminal pass-through table
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-R94TA — Listed handlers consume their keys
- R-R9CNH — Home over an empty fleet
- R-RAXFJ — The rail scrolls; its foot stays
- R-RBXFM — Displayed rows only
- R-REG31 — A double Escape cannot reach the terminal
- R-RP3S2 — Bindings beat listeners
- R-RQADB — Not-yet-drawn controls are not revealed
- R-RSZ8T — Emacs-style keys in text fields
- R-RVVD7 — An unreachable session's card is home
- R-RW94D — Newer moves win
- R-RXT95 — Who follows the current store
- R-S0XCJ — The selected terminal is home
- R-S1EJY — The app bar in the title band
- R-S2A5M — Menus install after the key bindings
- R-SAMRN — Ids name the thing, not the position
- R-SDZDW — Reveal from the last drawn positions
- R-SH1ET — Every row stays reachable
- R-SMCM7 — What a maintainer-confirmed decision is
- R-SSWX3 — Session shortcuts from a terminal
- R-STXSN — Product parts govern observable behavior
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-TH1N5 — A plain click opens and clears
- R-TJPYT — Held keys never cross a handoff
- R-TNE41 — One bootstrap
- R-TQE7R — Only a drawn home counts
- R-TQJ0F — Voice preferences
- R-V16F1 — Filters keep the stored order
- R-V4FJX — The helm is a nearby remote for Settings
- R-V4P1S — A result the user moved on from waits
- R-VDCN9 — Delete and Rename refuse during composition
- R-VWZ6A — Actions in one place
- R-VZAZZ — One set of capabilities
- R-W4PPP — Every scrollable region is keyboard-reachable
- R-W79B6 — Surface potential data loss to the maintainer
- R-W8J6F — No Close Window item
- R-WA74T — Only the rows near the view are built
- R-WDPFA — Presses are recorded first
- R-WHJ9X — The terminal under the unreachable card
- R-WQ1JJ — The text size shortcut
- R-WRNKE — Which presses focus a button
- R-WSGMQ — The app stays usable
- R-X3YRT — Every key counts as moving on
- R-X423Y — Configuration bundle shapes
- R-X6MVG — The ring
- R-X7RG1 — What Escape closes
- R-XBPQ5 — Focus stays in the open dialog, menu or question
- R-XDAA9 — The marked bar
- R-XQSR9 — Loading an untrusted bundle
- R-Y45SE — Choosing a host
- R-Y811D — Marks are the window's
- R-YC4WY — Forms the agent asks the user to fill in
- R-YDKKK — What a configuration bundle holds
- R-YQD2C — Importing replaces the configuration
- R-Z0QZC — A collapsed group with the open session
- R-ZD3T1 — Desktop integration hangs off the bootstrap
- R-ZM4W8 — Concern trigger: persisted state
- R-ZQ9X6 — Focus follows the thing
- R-ZRV3J — Entry-bound selection
- R-ZTWH0 — The armed slot sees keys first
- R-ZV6NH — Sparse per-field writes
- R-ZX8CM — Settings are helm preferences

- R-R42A3 — The rules lead and the UI is behind

### Concerns

- R-3BX7G — No supervisor wire change. The embedded GUI and helm share the predicate.
- R-6D400 — No host frames, adoption or checkpoint change.
- R-RDJKN — No release-site fetch or feedback change.
- R-ZM4W8 — Yes. Checked both helm and supervisor stores, helm preferences, durability-and-upgrades,
  settings-and-preferences and voice-dictation. Only the helm stores the shortcut. Three formerly valid strings become
  invalid. Existing live fallback, effective export and strict import cover the result without migration or fixture
  change. Surface the lost choice and bundle refusal under R-W79B6. No new persistence of marks or selection.
- R-QMPWJ — No old session input or path becomes unusable.
- R-C5698 — No installer, updater, bundle layout or release-site change.
- Terminal input changes as described in the confirmed decision. Preserve plain Ctrl+B, ordinary Tab and mode 1004
  reports. No CLI, new network, credential, trust, destructive, per-harness or provider change.
- Short operations — Synchronous reveal/focus and marking, existing modal Settings and existing close guards prevent
  overlap. No new async work.

## Release note

No release note needed.
