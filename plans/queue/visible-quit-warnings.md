# Warn only about unfinished input the user can find

## Goal

Only warn about unfinished messages on Quit, main-window close, Restart to update or Replace when opening the session
would show unfinished input that the action would lose. Keep Up history usable without counting history alone as
unfinished work.

The report concerns a clean-looking chat named by Restart to update. Do not assume a particular cause or require access
to that chat. Today's tests intentionally warn even after a later send cleared the last sign of an earlier failure.

## Decisions for the desktop

- Use the state the user would see on returning to that session. A draft, a question with a partial answer, an active
  local send or a recovery notice offering the affected message counts even offscreen. Neither focus, scrolling, a
  filter, an unmounted editor nor a minimized form makes real work disposable. No new badges, storage, or general
  warning preferences.
- On app exit count meaningful draft text (including Copy draft after exit), draft attachments or recordings and partial
  answers. Ignore whitespace alone without changing the stored input. A temporary trip through history still protects
  the original draft restored on return. Just browsing an old prompt does not create work. Editing it into a real draft
  does.
- Once a displaced draft or failed message is only available via Up, it cannot force a warning, even if that was the
  last copy. Keep recall during the existing lifetime. While the session still points to that particular return as
  recoverable, protect it. A generic hint or unrelated notice cannot revive older history.
- Keep protection for current unconfirmed work whose local copy would be lost. A normal saved queue or successful send
  does not count. A known interruption offering the first message or queued text for copying counts. Absence of a row
  alone is not evidence of a loss. Keep real unresolved recovery visible across transient disconnects.
- Use the same boundary for the text Replace strands, including single, marked and Replace with, retries and Skip
  session confirmations. Preserve the attachment-only exemption, existing ended-form behavior and every independent
  confirmation about replacing the old session, conversation, running tasks or tabs. Restarting a session in place is
  unchanged.

## One fix PR

1. Trace the retained draft, history walk, outbox, questions and last queue through send, refusal, acknowledgement,
   remount and conversation change. Start with `drafts.rs` in `crates/gui/farhelm-gui/src` and `direct_agent/view.rs`.
   Reconcile the landed attachment recall work before touching history. Capture the failures below first.
2. Have `unfinished` and `replacement_loss` share the same test for stranded text and current recovery. Use existing
   draft and presentation state, independent of widget lifetime. Factor the conditions used by the editor and recovery
   affordances where needed. Do not match strings, require a mounted view, scan transcript contents or infer trouble
   from a nonempty list of old recovery indices. Retire obsolete bookkeeping only if no recall or notice consumer needs
   it. Keep the app-only checks separate. Preserve UI and session identity, deletion cleanup and existing safeguards for
   launches without a session name.
3. Audit the exit dialog's fresh loss check before relaunch, the launcher and session list callers including bulk and
   YOLO retries. Preserve stale-consent checks, Cancel, session naming without input, and prompt exit without waiting
   for requests. Change callers only where necessary. Align the rules below with their tests in this PR. Remove only
   this TODO and include the required fix fragment.
4. Exercise the existing GPUI harnesses under `direct_agent/tests.rs`, `direct_agent/tests/undelivered.rs`,
   `desktop/tests.rs`, `session_list/{lifecycle_tests,bulk_start_tests}.rs` and `launcher/replace_with_tests.rs`. Assert
   both what the user can retrieve or see and the actual warning or action, not only a helper result.
   - Type a draft, press Up, send a different prompt, acknowledge it and switch away and back. The editor is empty, Up
     still works and no unfinished warning appears. Repeat after refusal of A while typing B, then send B successfully.
     Reverse the existing history-only expectation, keeping a positive check before the notice clears. Cover whitespace,
     unedited recall, edited recall, files and a draft temporarily set aside.
   - Pair a clean session with one holding real input. Check exact affected names across all three exits, cancellation,
     changing input while a dialog is open, and update eligibility before relaunch. Include a minimized partial answer,
     attachment-only draft, closed Copy draft, current send, ordinary queue, unreliable listing, genuine interrupted
     queue, recovery resolving, deletion and a new conversation. Verify unrelated notices and other UI sessions cannot
     leak into the result.
   - With confirmation skipping enabled, history alone must not force a Replace prompt or extra warning. A real draft or
     current recovery still must. Test mixed marked sessions, Replace with and newly arriving work during confirmation.
     Keep independent reasons to ask even for clean sessions.
5. Run targeted recorded GUI tests including neighboring recall, return, update and replacement cases plus the
   applicable static, spec and changelog checks. Follow the repository's test authoring and evidence rules. No live
   install, vendor calls, protocol, host or terminal changes. Stop at the shared desktop behavior across harnesses.

### Cases to pin down in that PR

- Keep the scope to the desktop copy. Host history alone stays outside the warning even if Replace removes the session.
  A host record with an ID but no text may still leave a local copy. Count it while the session indicates recovery,
  including group counts when a form or ended session hides Up. After that indication is gone, history alone never
  qualifies. A return to the editor follows the editor after subsequent edits or clearing. Preserve pending returns
  awaiting their first draw. For Steer, check actual outstanding local loss independently of whether an entry still
  exists.
- Reuse the predicates for the first message and interrupted queue. Distinguish an authoritative unknown status from a
  missing row. Test ordinary then filtered versus interrupted then filtered and a later authoritative resolution. Prefer
  retained session evidence. If needed, retain only the last known recovery eligibility with the existing LastQueue,
  refreshing on authoritative changes even offscreen and clearing with the corresponding queue, run or UI reset. Never
  treat absence as proof of recovery or resolution.
- Keep history insertion when removing obsolete warning indices in direct_agent/outbox.rs and view.rs. Check the pending
  state with a raw queue update before the test harness adds the saved acknowledgement. Preserve Copy verbatim, form
  input detection and separately kept recordings that survive exit. Include the ended draft card regression.
- Recheck from the header and interruption card, before and after permanent YOLO save, and across hook setup, wake and
  launch checks. Align the Skip help in environment_ui.rs and its assertion in settings/transfer_tests.rs. Explain that
  Replace still asks about unfinished text the session shows, excluding history alone. Keep all other exclusions. Review
  actual warning copy for accuracy, including the retry note. No new dialog or layout. Follow the step 11 Gemini wording
  review.

## Execution

The maintainer asked for no unfinished-message warning when there is “nothing indicating on screen that there is
anything half-finished, unfinished, queued” on return and added “same thing when you're replacing a session.” Those
decisions and the loss boundary below bind. The helper layout above is a proposal. Use the same desktop behavior with
Antigravity, Codex app-server and equivalent future Claude Agent SDK state. No interface, mode, version or provider
dependency changes. Start after `recall-prompt-attachments.md` lands.

First confirm the nearest enclosing Git worktree (.git file or directory) or jj workspace is scode/farhelm by remote.
Never try an outer checkout. On mismatch stop before writing anything, even the log, and report the checkout needed
through the plan flow. All repository paths are relative to that checkout. After claiming, resolve
`cargo xtask records path plan/visible-quit-warnings` and immediately invoke agent-resumeable with the absolute path of
its log.md. If present, resume after checking the log against the claim, workspace and open PRs. Otherwise start fresh.

Before delegation run the scode-build-goal resource watchdog per that skill's “Resource watchdog” instructions, binding
throughout. Resolve its scripts/watchdog with realpath. Use `farhelm-plan-visible-quit-warnings-watchdog.json` in the
checkout's parent. Reconcile prior handles before starting. In scratch verify synthetic alert, killed sampler and
stalled heartbeat at five-second intervals, then stop the probes. Watch checkout, home, system temporary directory,
status directory, scratch and any additional build or workspace filesystem with sample every 60 seconds and default
thresholds. Arm observe first, then sample with separate --path arguments, both with --status. Use paired
maximum-duration Claude Monitors or separate interactive Codex wake-on-exit runs with --exit-on-event for observe.
Acknowledge owned callbacks and rearm observers. Replace stalled or dead samplers without overlapping writers. If
unsupported or verification fails, log and use background sampling with check before each launch and at boundaries,
never timed polling. Run check on start, rearm and resume too. Pause launches on shortage or monitoring failure, free
only owned resources or repair monitoring and require a passing check before continuing. Block if unresolved, including
missing Deno. Log handles, paths and handoff state. Stop owned monitors at finish.

No workhorse. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. No implementation units on weaker
models or lower effort. Optional bounded parallel work at your model and effort may use isolated workspaces merged back
by you. Leave departures undone and report incomplete checks at handoff. Keep the mandatory fresh native resume, spec,
blocked-question and report reads in plans/AGENTS.md, “Sub-agents this file requires”, and the specified reviews. Use
scode-harness-shellout for unavailable native models.

Before a substantial departure or another round of repeated repairs to one component, get fresh same-model, same-effort
scope review. Supply request, decisions, outline, diff, proposed change, why needed, simpler alternative ruled out and a
private findings path.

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

Resolve routine forks locally. Log consequential choices and alternatives as DECISION. Follow plans/.agents/executing.md
“Executing one plan” for claims, base, push checks, validation, delivery and blocking. Use jjstack on main@origin or
resume this plan's own open stack. Use `plan/visible-quit-warnings/<nn>-<short-name>`, restructure existing commits for
corrections, keep PRs drafts, never mark ready or merge. Never edit plans directly or change website docs or shots. For
each PR require one fresh **Opus High** adversarial review. Give the reviewer the runtime checkout root, exact range,
private output path and test-authoring instructions verbatim. Review read-only for correctness, loss, stale state,
design, idiom and missing tests. Rank concrete findings by severity with file, quoted evidence, consequence and smallest
fix. Address findings before advancing. No substitution.

Never ask the maintainer anything in conversation. Block per the execution flow on unresolved authorization, unavailable
required review, material ambiguity or scope change. Surface information and follow-ups in the report. Done when every
PR exists, passed its gates and meets the latest Decisions entry if any. Leave the effort brief, Status, direction,
decisions, review section and new TODOs for plan review. In the delivery report reassess whether every warning has a
discoverable cause and every real draft remains protected even away from its session. Recommend stopping or identify the
next small gap.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

Preserve these obligations except for the specific narrowing below. For references to draft or recovery loss, apply the
new R-WP6AH definition consistently.

- R-0CP42: Where the switch lives
- R-JTDBW: Settings search
- R-C2J4H: One UI home for provider wording
- R-48XTJ: Exhaustive per-harness and per-provider dispatch
- R-T2TN6: Agents verify the GUI without a human
- R-K9N6P: Direct agent integrations use documented interfaces only
- R-SMCM7: What a maintainer-confirmed decision is
- R-F64VS: Conflicts with maintainer-confirmed decisions are raised first
- R-4DGJ9: Changing a confirmed decision reconciles its detailed contracts
- R-KJ5VF: Same operation, same behavior
- R-0GZCQ: Failed operations surface
- R-1CA9Z: One owner per app-wide concern
- R-N05K3: Seeded scheduling in-process
- R-T7BJX: Effects flush after the outermost update
- R-HSMRA: Nothing parks under the deterministic scheduler
- R-RQX27: No cfg(test) branches in production code
- R-PHJV3: Nothing waits for quit
- R-W8J6F: No Close Window item
- R-ZNCTS: A withdrawn waiting update
- R-W5BYY: Quit interrupts transfers
- R-KJ9BA: Sessions outlive the desktop app
- R-80P3Q: Attachments are temporary prompt inputs
- R-A24HN: Delete removes attachments
- R-ATSYP: The prompt queue
- R-YC4WY: Forms the agent asks the user to fill in
- R-A70GF: A prompt is never resent
- R-CZFGC: The set's main surface for a direct agent
- R-F20D9: What the transcript shows by default
- R-1S9PD: Attachments become chips
- R-3J7J9: Keeping a recording
- R-27FD6: A directly integrated agent's prompt
- R-PFA82: The reset drops async owners
- R-J76YW: What does not survive a reset
- R-3WZXD: The open session outside the list
- R-KD04V: Everything else starts over
- R-TQH4R: What survives a reset
- R-G9KB0: Input acts on the frame shown
- R-B37QE: Same bare ID on two entries
- R-07RYQ: Host text is escaped
- R-R6TZG: Consent, warning and status text and unavailable controls reach assistive technology
- R-9K1CK: A held or composing Enter answers nothing new
- R-MSEN9: Consent covers only what the prompt said
- R-9BG71: The supervisor refuses more than was shown
- R-T55JR: A destructive prompt says what it would stop
- R-2SRFP: What has to be current
- R-BTHWQ: When bulk actions ask
- R-MVW5B: The bulk question's rows
- R-G7ACS: A bulk answer authorizes only what it listed
- R-3VXG8: Skipped questions in the session view
- R-GG433: Replace's confirmation
- R-S4T8H: What the recovery card replaces
- R-ZW3YM: The recovery card
- R-P1BHA: Replace from the row menu
- R-2PHC8: Replace with's launch button is the delete's confirmation
- R-4B1FS: When Restart/Replace asks
- R-HEN3Y: Rows whose Replace would end a running agent
- R-08Z5Q: One availability decision per session action
- R-5939G: Stop derives its guards from the displayed snapshot
- R-397JH: Guards travel with the launch
- R-EY9J7: The prompt stays out of the stored launch
- R-SK9D8: Answers act after their source warning
- R-0N5E1: Keep the submission through goal inspection
- R-Y0FQK: A launch that changed under the answer
- R-W7PNN: Replace as guarded instead
- R-9H18Q: Replace and the marked bar
- R-W79B6: Surface potential data loss to the maintainer
- R-X1JQC: Clients and the helm are disposable
- R-2DFP2: The interrupted card
- R-P62NG: The prompt is not stored
- R-MEVRJ: The captured success
- R-82M7N: Restart rechecks eligibility
- R-SQDGV: Restart to update quits normally
- R-2JEE1: One way to ask
- R-CYFE7: Answers act on what the question showed
- R-6DWQA: Live source warnings
- R-45WFZ: Answers wait until the question is on screen
- R-2TZ5M: Live state may still refuse
- R-2GRVD: Replace carries a rename
- R-930QX: A key answers only what is wholly in view
- R-RAYAX: Host values in a body
- R-CA47T: The interrupted card's Replace
- R-37E83: The holder and its files
- R-6A50T: The catch-up snapshot
- R-QEZRK: A prompt's ID
- R-ACCKR: The prompt queue
- R-M429Y: Restart/Replace on marked sessions
- R-S6GA7: The server owns accepted work
- R-GQR9N: Clients
- R-SY6RS: Nothing stops the supervisor with the app
- R-569FE: Threat scope and deliberate setups
- R-BN9KY: Directional trust
- R-7KPFS: Host text is a type
- R-BHA03: One element escapes and isolates
- R-9KBGZ: Identities never look alike
- R-67S0N: Agent text goes through host text
- R-3K9DF: Escaped to show, raw to edit
- R-FSQB0: Uploads never block typing
- R-DYVZK: A cut-off upload is reported
- R-ZBSXP: Cleanup after Quit
- R-1ZM6T: Dropping a waiter cancels nothing but an attachment upload or a contents copy
- R-8JGY2: Updates are never forced
- R-K6TGZ: The supervisor handover after Restart to update
- R-48NJ4: The catch-up's shape is enforced
- R-P8XKC: Enter sends, Shift+Enter breaks the line
- R-H800G: No private copies of shared state
- R-M29V6: Plain Replace's guarded answer
- R-GR8HA: The guarded Replace reads the session's current entry
- R-QHC43: The slash-command menu
- R-12H9H: Status surfaces read effective waiting; lifecycle guards read the raw status
- R-5HAG9: No non-Rust runtime code in the desktop app
- R-SBZ3E: What a refusal does
- R-HXPNJ: What the switch never skips
- R-WDCMN: Dismissing and confirming the bulk question
- R-DT3YT: Acting on what was shown starts at the control
- R-TS3VJ: Shown, not drawn
- R-BW9DK: Rewording in place
- R-DAVT7: What a reword replaces
- R-2ZPSB: The YOLO answer's dispatch
- R-5EYGS: Acting on marked sessions together
- R-1ASHS: Operation stores outlive views
- R-4J40Y: The open session rides outside the query
- R-GX1XF: Replace with sends no intent key
- R-2ET33: The guarded replacement

- R-4J7VJ Keep hover help on the switch.
- R-NJES0 Preserve the switch's accessible label, help and role.
- R-XWXS5 Keep the description available as help.
- R-6PA0Z Keep the wording independent of the shell.

### Must change

On December 28, 2026 the maintainer approved the proposed wording below for R-WP6AH, R-CR7XB, R-0HQSX, R-WCVME and
R-R5MY8 on the planning page. Exit and Replace may discard the last copy of a message available only through Up without
an unfinished-message warning. With Skip session confirmations on, Replace can then proceed on the first click if no
other safeguard applies.

In the fix PR replace these passages in attachments, destructive consent, direct agents, GUI session list and app
updates respectively. The shared definition changes which text forces confirmation, including with Skip on. Keep other
exceptions intact. Record the decision in spec-lore/HISTORY.md against the December 26 quit-drafts decision, including
downstream R-9H18Q, R-4B1FS, R-2PHC8, R-BTHWQ, R-0CP42, R-3VXG8 and R-HEN3Y. Preserve their existing references.

- R-WP6AH summary. Current “Before Quit, main-window close or Restart to update discards drafts, partial answers or the
  only locally recoverable copies of failed or uncertain messages, name the affected sessions and allow cancellation.
  Apply the same protection to those copies as to drafts when replacing a session. Once confirmed, quit promptly without
  waiting for uploads or requests.” Proposed “Before Quit, main-window close or Restart to update, name the sessions
  with unfinished input the user can find there and would lose, and allow cancellation. Protect nonblank draft text and
  current local message recovery on exit and Replace, even with confirmations skipped. History alone never counts, even
  the last copy. On exit also protect draft attachments and partial answers. Once confirmed, quit promptly without
  waiting for uploads or requests.”
- R-WP6AH detail. Current “Recovery text here means the only locally recoverable copy of a message that failed or whose
  delivery is uncertain. It counts even with an empty editor.” Proposed “Judge each session as it would appear on
  return. Count unsent draft text with non-whitespace content, including a draft set aside while browsing history. Count
  a failed or unconfirmed message when the session indicates pending work or recovery, even in a group, and the action
  would strand the only recoverable copy on the desktop. A missing listing alone does not establish loss. Ignore
  ordinary saved queues and messages available only through prompt history. Minimized forms still count on app exit.”
- R-CR7XB detail. Current “A retained draft means unsent text.” Proposed “Count unsent text and recovery text as defined
  in R-WP6AH.”
- R-0HQSX summary. Current “Keep unsent draft text copyable in memory on that session, retain the draft on Restart and
  warn before Replace strands it.” Proposed “Keep unsent draft text copyable in memory on that session, retain the draft
  on Restart and warn before Replace strands text covered by R-WP6AH.”
- R-WCVME summary. Current “it gains an unsent draft or recovery text the user wasn't warned about” Proposed “it gains
  draft or recovery text covered by R-WP6AH that the user was not warned about”
- R-R5MY8 summary. Current “Before starting the restart, let the user cancel if the app would lose drafts, partial
  answers or the only recoverable copies of failed or uncertain messages (R-WP6AH) and name the affected sessions.”
  Proposed “Before starting the restart, let the user cancel if the app would lose unfinished input covered by R-WP6AH
  and name the affected sessions.”
- R-F8PMQ in direct_agent/INTERNALS.md follows mechanically. Replace “Include drafts and partial answers across sessions
  in the cancellable exit check (R-WP6AH).” with “Check all sessions for unfinished input under R-WP6AH, excluding
  history alone.” Replace “and the only copy of a failed or uncertain message can be outside the editor” with “and a
  current recovery offer can point outside the editor even though history alone never counts”.

### Concerns

- R-3BX7G and R-6D400 no. No supervisor or host wire, version, defaults, fixtures, CLI or terminal changes.
- R-ZM4W8 no. The same in-memory input disappears on exit. No format or persistence change. The consent boundary changes
  when that can happen silently.
- R-QMPWJ no. Running sessions and their upgrade needs are unchanged. Reviewed CONTRACT/attachments.md and
  CONTRACT/app-updates.md for the desktop handoff.
- R-C5698 and R-RDJKN no. Unchanged updater, installer, bundle, release site and web layout.
- Destructive consent yes. Reviewed CONTRACT/destructive-consent.md, CONTRACT/sessions-restart.md and
  CONTRACT/sessions-lifecycle.md for the narrower existing Replace guard. No new destructive action, outbound
  connection, credential, trust decision or provider or harness branch.
- Repeat stack spec review at step 11 under plans/.agents/executing.md and follow .agents/spec-compliance-review.md
  “Repeating a review”. Block for any unlisted change requiring maintainer approval. Verified local text or spec
  corrections do not restart ordinary code review, scope reassessment or unaffected checks.

## Release note

No release note needed.
