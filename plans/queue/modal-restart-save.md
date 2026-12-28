# Keep the launcher still during Restart setup

## Request

- Keep the launcher modal while it saves either Restart setup preference. Block edits, closing and another launch, pause
  the Undo timer, and show a failure before releasing the form. Preserve the confirmed launch on success when still
  valid. No additional Undo warning. From plan `launcher-choices-and-undo`.

### Agreed scope

Modal save only.

## Implementation outline and acceptance checks

Use the launcher's existing hook save state as a modal guard on the Restart setup question, from accepting either write
until its result. Guard input at dispatch as well as rendering. Keep the UI repainting. Freeze Undo with its remaining
time, resume where applicable. Show a failed save on that same question before releasing the form or admitting another
non-Cancel answer. Only Set up and launch resumes the already confirmed launch after success, with the existing validity
and disconnect checks. Leave Launch without, other writes and actual startup alone. Remove obsolete races. Test both
writes, failures and retries, keyboard and pointer bypasses and external changes.

Preserve existing contracts except for explicit changes needed for this request. Update each affected rule with its
implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Limit the extra guard to the Restart setup write and presentation of its failure. The existing shared answer_saving
guard also covers YOLO. Keep its current checks and leave YOLO alone. Use hook_write_in_flight and the question's
existing refusal presentation, including a write that fails to start. Block edits, dismissal, another attempt and
template commands from activation, even before repaint. Respect batches accepted first using the waiting-batch guard.
Stop the Undo countdown on acceptance and use the existing hover and focus hold to resume with the remaining time. No
new warning. Test both outcomes, keyboard, pointer, templates and Undo at the boundary. Retire tests for edits the guard
makes impossible while keeping tests of external changes.

Preserve immediate Cancel and Escape on the question once the write settles. Until then no dismissal. Do not start
either write while Save as template is open or an earlier template batch waits. Explain why and require a fresh press.
Exercise both orders. Use the shared busy reason with “Not saved: ” on a busy refusal (R-NFHE1). Keep the question’s
save error distinct from a later launch refusal (R-Q8HQG).

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record `plan/modal-restart-save`
returned after claiming by `cargo xtask records path plan/modal-restart-save`. Follow `plans/.agents/outside-files.md`,
"Files outside the repository". Start fresh if absent. Otherwise read the entire log, check the actual checkout, GitHub
PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-modal-restart-save-watchdog.json` in the executing
checkout's parent, outside the record. Follow that skill's “Resource watchdog” procedure throughout. Log handles,
delivery method, status and watched paths, and preserve running state across handoffs. On resume reconcile a fresh
heartbeat first. Stop the old sampler by recorded handles where possible, otherwise by its recorded pid, before starting
yours. Ignore callbacks you didn't arm.

Pass each watched directory to sample with --path. Include the checkout root, home, system temporary directory, status
directory and session scratch. Restart to include new build directories or worktrees on other filesystems. Sample every
60 seconds. Keep default alerts for disk under 5 GiB free (one quarter for volumes smaller than 20 GiB), or under both
10% and 20 GiB, and memory including cgroups under both 10% and 4 GiB. Expect one notice per shortage, further quarter
lost and recovery.

Prove delivery each session with separate disposable scratch status files and --interval 5. Verify ALERT with
--synthetic-alert, an exit after killing the test sampler by its recorded pid, and STALE within two missed intervals
using --stall-after 2 with observer armed first. Stop test runs. Use the same mechanisms for tests and real runs.

- Claude Code uses two 30-minute Monitors. Start `watchdog observe --status <file>` before
  `watchdog sample --status <file> --path <dir> ...`. Treat every line as a notice. On expiry or restart stop the pair
  and rearm together in that order, then check. Actual exit is failure.
- Interactive Codex uses the skillette skill's codex-wake-on-exit procedure for two separate runs, observer first with
  --exit-on-event, then sampler as above. Check and continue. Callbacks arrive at turn ends. Acknowledge and rearm the
  observer on exit 10. On STALE stop the hung sampler through wake-on-exit stop, handle any alert in its stdout.log and
  restart it. Sampler exit is failure. Check again. Use only owned handles.
- Without reliable delivery (including one-shot Codex or failed verification), log why and run the sampler in the
  background with explicit checks. Never poll on a timer or increase the interval. Without Deno pause launches pending
  installation.

Run `watchdog check --status <file>` before each launch including the first, after arming and on returns, PR completion
and handoffs. On ALERT, WORSE or shortage stop launches, remove only owned disposable caches and gated worktrees, wait
for or stop the responsible owned delegate. On ERROR, STALE, exit or failed monitoring pause launches and restore the
pair, stopping any hung sampler first. A second death before sampling or a source still unreadable after restart waits
until the next natural boundary. Log unresolved shortages or monitoring failures as blockers. Resume only on passing
check, including after FRESH or RECOVERED. Stop owned monitors at close using TaskStop or wake-on-exit stop as
applicable.

### Implementation and review

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. If galaxy-brain is
already running, block before dependent work. Never delegate your own work to a weaker model or lower effort. Consider
same-model, same-effort agents where faster without losing quality, in isolated worktrees or jj workspaces if necessary.
Own integration and the stack. Required independent reviews remain exempt, including the resume check, blocked question
and report cold reads, spec review and final wording review under `plans/AGENTS.md`, "Sub-agents this file requires".
Launch natively or use scode-harness-shellout when a requested model is unavailable natively.

Before a substantial departure from the outline or another round of repeated corrections to one component, reassess
necessity with a fresh reader at your model and effort. Reuse a suitable independent checkpoint. Supply request,
decisions, outline, diff, proposed departure, reason and simpler alternative ruled out. Give bounded assignments.
Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and omissions at handoff. Supply this
charter and a private findings path.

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

Follow `plans/.agents/executing.md`, "Executing one plan", including setup, claim checks, records pushes, tests,
delivery and close. Using jjstack, make a linear stack of small coherent draft PRs from main@origin or this plan's own
open stack on resume. Stay on the step 6 base. Use `plan/modal-restart-save/<nn>-<short-name>` bookmarks. Restructure
earlier PRs, including inherited ones, to avoid churn and corrections on top. Never mark ready or merge. Never edit
plans/ directly. Use the queue script for transitions. Follow root AGENTS.md for commit wording, changelog fragments,
documentation and validation. Leave website documentation and screenshot scripts alone. Remove all covered TODOs in the
last PR.

Before finishing each PR, require one fresh-context Opus high reader with none of your conversation. Give it the
checkout root, exact range or bookmark and a private findings file. Review general correctness, bugs, missed cases,
invariants, acceptance criteria, design fit and simpler alternatives, and idiomatic use of each language. Report most
severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS state. Address
findings before moving on.

Never ask the maintainer anything in conversation, including optional offers. Log consequential decisions as DECISION
with alternatives as they arise. Settle routine forks in scope, including close reuse choices after reassessment. Remove
needless machinery. For expanded scope, weakened guarantees or omitted requirements use only an agreed fallback.
Otherwise continue independent authorized work and block dependent work under step 10. Neither reviews nor logging
confer approval. On a reduction remove excluded work and its gates. Put caveats and possible follow-ups in the report.

Done when the open PRs collectively meet the acceptance criteria, each has passed review and the latest Decisions are
satisfied. Step 11 review and report delivery and step 12 close follow.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-MDAXG Launch without writes nothing. Only enablement can resume the launch after a successful write.
- R-3D40R Save shared dismissal alone and leave the draft open.
- R-XCQ5R Undo restores only unanswered offers, never a cancelled or settled answer.
- R-P8CTX Leave the earlier setup read and its cancellation rules alone.
- R-0WHNW Keep the lasting change visible.
- R-ZS29Q No write on the one-off path.
- R-0Y1C2 Keep the inline fallible answer.
- R-MN60Z Use the same setup route as Settings.
- R-NGHY8 A loading checkout preview needs a fresh press.
- R-SK9D8 Preserve the displayed source warning across the save.
- R-6F4V1 Seed untouched folders only once.
- R-XH3G1 Keep the existing default-folder wait and wake exception.
- R-04C7G Keep confirmations modal until submission.
- R-Q8HQG Keep the launch alert and saved-setup exceptions distinct from an inline write error.
- R-MSEN9 Consent covers only what was shown.
- R-2PHC8 Keep the source and failed-run preconditions.
- R-6DWQA Keep warnings live until answered, retaining the pinned run.
- R-2TZ5M A live check can refuse but cannot retarget.
- R-G9KB0 Use presented targets and preconditions.
- R-XRNS6 Keep early input bound to displayed consent.
- R-YT23K Enforce named guards before repaint.
- R-JGR7C Hold the launcher throughout the attempt.
- R-GYPW2 Freeze all answers while saving. Close the question on success and show refusal inside it on failure.
- R-45WFZ Non-Cancel answers need a fresh press after presentation, including pointer-down and double-click checks.
- R-4F46F Keep inline focus inside its owner.
- R-0G28N Only the first answer acts.
- R-KB8RG Escape on the question cancels only it.
- R-VMEW7 Retain inline focus and allow Cancel immediately after settlement.
- R-930QX Keep keyboard visibility checks, including a wholly hidden Cancel.
- R-53Q3V Busy clicks still count as moving on.
- R-DBKX9 Keep the dismissal hook authoritative.
- R-KB711 Close follows Escape through that hook.
- R-H223C Keep ordinary launcher veil presses inert.
- R-6E7NY Focused inline questions take Escape first.
- R-0GZCQ Report concrete failures, including inability to start.
- R-KJ5VF Equivalent controls share the hold.
- R-NFHE1 Use “Not saved: ” and the shared busy reason.
- R-7P3DR Preserve focus while busy.
- R-07RYQ Escape peer text in failures.
- R-R6TZG Expose reasons and unavailable states to assistive technology.
- R-AMCX3 Announce each refusal, even a repeated one.
- R-8E0C9 Count user input from the original press for late results.
- R-1Q5TH Keep independent approvals available.
- R-9K1CK Held and composing Enter never confirm.
- R-NJES0 Preserve help, labels and roles.
- R-ZAXXN Report and discard failed preference changes.
- R-9VCZC No automatic retry.
- R-KD04V Reset drops the launcher.
- R-2N7QS Do not track individual saves across reset.
- R-PFA82 Reject retired callbacks.
- R-1MZQ5 Keep the two settings distinct.
- R-33B77 Keep dispatch-time consent checks.
- R-6XCCZ Preserve pushed updates before replies.
- R-5RZZ4 Keep the existing escalation threshold.
- R-188T6 Fence stale expiry, Undo and dismiss by generation.
- R-HQQK0 Restore focus through the launcher helper.
- R-VBMRS Keep only draft and editor ownership for Undo.
- R-VWK8B Undo retires previous launch and browse authority.
- R-2HHWP Window inactivity alone does not stop a deadline.
- R-S3PJN Use the existing ticker and presentation helper.
- R-R7J8W Preserve slide and outline duration.
- R-5EKBR Respect reduced motion without replay.
- R-Q0EMW Number shortcuts follow the bolt.
- R-DBRVK Do not leak number chords to the terminal.
- R-22S0V No repeat activation after release.
- R-0QTCA Ordinary launcher shortcuts edit only the draft.
- R-66PF9 Preserve page refusal capture outside the launcher.
- R-V68XJ Preserve ordinary field selection and Cut semantics outside the hold.
- R-DRAAD Preserve the template panel's own busy guards.
- R-9H90D Retain the single template dispatcher.
- R-4VP47 Preserve accepted batches, ordering and waiting explanation.
- R-MC5FK Keep the YOLO question's distinct template hold.
- R-Y0FQK Preserve YOLO retirement and saved-setting reporting.
- R-YPHS5 Keep normal choice and tab Enter rules outside the hold.
- R-9RDJC No held Enter launch.
- R-52JBW Account for text commits without a key-down.
- R-8MRC4 Use GPUI time and execution.
- R-4K6V3 Keep tasks owned.
- R-N05K3 Use seeded GPUI scheduling.
- R-T7BJX Flush effects outside updates and render before querying.
- R-PWNQC Drive clock and frames deterministically.
- R-HSMRA Use ordered fake channel and executor timers.
- R-6A4K7 Request redraw outside prepaint.
- R-KPPX6 Preserve per-agent opt-in for Grok and Antigravity (TUI).
- R-W3WBW Preserve YOLO Stop asking and its independent failure handling.
- R-S5F31 Hide after submission and block duplicate launches while pending.
- R-MQ2SJ Wake only the installation shown to need it at the press.
- R-C6E1B Respect input since the last answer before opening a successful New or Clone.
- R-397JH Carry source and folder guards with the confirmed launch only.
- R-EPZTY Keep the setup answer bound to the recipe and place without changing skipped size confirmation.
- R-VQ08N Do not duplicate an intended create.
- R-169ME Keep refusals near the actions and preserve the Save as template panel's Escape order.
- R-QXVGM Use warning colors for errors and red for permission danger.
- R-GZH60 Do not overtake an earlier template save.
- R-CYFE7 Use the confirmation the user saw.
- R-68T9A Report failed saves and require a deliberate retry.
- R-XMES4 Keep both writes in the operation store.
- R-J76YW Reset still closes the launcher and drops its draft.
- R-1ZM6T Reset does not cancel an accepted write.
- R-51X61 Respect moved-on focus on completion.
- R-MWZE0 Keep the full outline for the banner's lifetime under reduced motion.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-5BEXS, CONTRACT/agent-integration.md. Append to the summary after “or that setup was saved if the answer saved it.”
  the following “While Save as template is open or a picked template waits for the model list (R-4VP47), keep Set up and
  launch and Don't ask again unavailable. Explain why and require a fresh press. While either saves, keep the launcher
  open, block edits and other launches, and pause Undo. Show a failure in the same question before releasing the form.
  Cancel works as soon as the attempt settles.” In detail replace “if the user edited the form while the setting was
  being saved, or if” with “or if”. Keep the other refusal cases. Replace the enforcement reference ending
  hook_setup_reports_the_save_after_the_user_edits_the_destination with
  hook_setup_does_not_launch_into_a_folder_that_arrived_during_the_save in the same file. Replace the final two
  dispatch_tests references (a_finished_setup_save_says_that_a_template_was_dropped_too and
  a_template_applied_during_a_setup_save_stops_the_launch) with a regression named
  template_shortcuts_do_nothing_during_either_setup_save in that file.
- R-ZZS4P, launcher/launch/INTERNALS.md. Same folder_default_tests reference substitution. Keep the rule itself.
- R-TZDNA, templates/INTERNALS.md. Remove
  “test:dispatch_tests.rs::a_template_applied_during_a_setup_save_stops_the_launch,”. Retain the adjacent
  before-presentation test and the rule. R-XCQ5R in CONTRACT/agent-integration.md can keep its existing reference by
  staging undo_after_setup_save_does_not_repeat_the_offer with a nonlaunchable draft and switching only after success.
- R-2456G, CONTRACT/launch-agent-options.md. Replace “(timing and motion in detail)” with “(pause Undo during either
  Restart setup save, timing and motion in detail)”. In detail replace “paused while hovered or focused” with “paused
  while hovered, focused or held by either Restart setup save (R-5BEXS)”. Preserve the initial warning and animation.
- R-V6FWR, launcher/launch/INTERNALS.md. Replace “8 s counted while neither hovered nor focused (still counting while
  window-inactive)” with “8 s, pausing while hovered, focused or held by either Restart setup save (R-5BEXS). Window
  inactivity alone never pauses it”. Detail already points to R-2456G. Keep the remaining duration, including across
  refusal presentation.
- R-Y78T9, CONTRACT/templates-quick-launch.md. In detail replace “While saving a template, the chord is consumed without
  changing the draft.” with “While saving a template or either Restart setup preference (R-5BEXS), consume the chord
  without changing the draft.” Summary already points at busy states.
- R-NJ651, CONTRACT/templates-quick-launch.md. Replace “(refusals in detail)” in its summary with “(also inactive during
  either Restart setup save, other refusals in detail)”. In detail replace “or while Save as template's panel is open
  (R-B589R)” with “or while Save as template's panel is open (R-B589R) or either Restart setup preference is saving
  (R-5BEXS)”.
- R-B589R, templates/INTERNALS.md. Replace “While Save as template is open,” with “While Save as template is open or
  either Restart setup preference is saving (R-5BEXS),” in the summary. Prepend to detail “During either Restart setup
  save, template picks and shortcuts do nothing and the sequence prefix arms nothing.” R-0QTCA remains the ordinary
  case, as for Save as template today. Keep R-MC5FK separate.

### Concerns

The question holds the launcher through the short save and presentation of any error, subject to the existing Cancel
rule. Startup is separate.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

No release note needed.
