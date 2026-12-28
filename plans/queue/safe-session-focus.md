# Return safely to unfinished answers

## Request

- Make the Sessions shortcut available across the session and return safely to unsent answers. Protect minimized answers
  from an accidental Stop turn after approval. From plan `safe-approval-return`.
- When you dismiss a warning opened from an approval request, keep Enter from deleting interrupted dictation or
  cancelling an editor with unsaved work. Return to a safe control in the editor or to the session. Keep the existing
  protections for confirmations and menus. From plan `card-dialog-safe-focus-return`.

### Agreed scope

Today Command+B or Ctrl+Shift+B can fail on the question frame, write-in box, transcript or header. Allow it throughout
the session unless a dialog, menu, approval or text composition holds the keyboard. Restore the same answer field or
safe frame when still relevant, avoiding Submit. Other buttons needn’t regain focus, and a withdrawn question can’t be
restored. Today Enter on return can stop the turn and withdraw a question containing your unsent answer. Return
somewhere safe even when the question is minimized. Deliberately stopping still takes effect without confirmation, after
you navigate back. Dismiss the warning from an agent’s Tunnel and open request and Enter can delete the audio you
dictated if you left the keyboard on Discard. Put the keyboard somewhere safe. You’d have to move back to Discard to
delete the audio. Paste a new token into Settings and Tab to Cancel. If you click Tunnel and open on an agent’s request
and dismiss its warning, Enter can now erase that unsaved token. Return to a safe field or neutral spot in editors.
Cancelling deliberately costs another step.

## Implementation outline and acceptance checks

Extend the current Sessions shortcut routing and focus return paths. Reuse the existing eligibility checks and neutral
targets. Respect modal layers, menus, composition and approval ownership. Test toggling back to a live write-in field, a
withdrawn or minimized question and returning after a warning to a draft in Settings or interrupted dictation. Exercise
Enter on return. Preserve deliberate actions, existing confirmation and menu behavior.

Preserve existing contracts except for explicit changes needed for this request. Update each affected rule with its
implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Extend MainView's existing toggle action within the displayed session pane. Keep composition and keyboard owners ahead
of it. Reuse question field and frame handles only while that question is current. Preserve deliberate selection of
another session. Include unfinished choices as well as writing when marking Stop turn unsafe, even when the question
frame is minimized. Reuse the existing safe return path for the warning opened from a card when it exposes an unsafe
target. Keep a surviving focused card, prior safe targets, confirmations and menus working. No blanket Enter
suppression. Exercise a fresh Enter in each case.

Keep a surviving safe card opener. Use a safe editor field or neutral control where Enter neither submits nor discards
the edits, or a safe session target on the page.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record `plan/safe-session-focus`
returned after claiming by `cargo xtask records path plan/safe-session-focus`. Follow `plans/.agents/outside-files.md`,
"Files outside the repository". Start fresh if absent. Otherwise read the entire log, check the actual checkout, GitHub
PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-safe-session-focus-watchdog.json` in the executing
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
open stack on resume. Stay on the step 6 base. Use `plan/safe-session-focus/<nn>-<short-name>` bookmarks. Restructure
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

- R-Y35VV Reserve the chord for Farhelm, respecting dictation, input methods and keyboard owners.
- R-6VHWT Give the key cancelling held dictation and its repeats to dictation first.
- R-ZTWH0 Keep armed capture first.
- R-17VXP Keep the shortcut in the shared repeat list.
- R-R94TA Consume the chord even when ineligible.
- R-TJPYT Keep held keys from crossing focus changes.
- R-1Q5TH Leave the page inert behind a modal.
- R-HW2AY Respect keyboard-owning panels even without a Tab trap.
- R-XBPQ5 Keep focus in the permitted layer or approval region.
- R-54J4H Preserve the separate approval shortcut and its exclusions.
- R-613A0 Keep keyboard handoff to the next waiting card.
- R-P1QYF Escape returns safely from cards without acting behind them.
- R-REG31 Preserve existing after-close guards without swallowing new Enter presses.
- R-6V6DF Route fresh input normally to the returned focus.
- R-9K1CK Never confirm with held or composing Enter.
- R-HHRNV Preserve Mac Tab reach independently of destructive return marks.
- R-BTVHC Use question owners’ safe destinations including inline questions.
- R-CJBKS Keep the warning modal through the consent save and preserve early retirement handling.
- R-RW94D Respect newer moves and require safe named replacements.
- R-J71VR Move focus through the coordinator.
- R-8GH0R Keep exactly one drawn focus target after each step.
- R-TQE7R Require a drawn home.
- R-7XZJY Leave row reveal to the virtualized list.
- R-ZQ9X6 Follow session identity through reorders.
- R-CAC7H Deliberate row selection still focuses that session.
- R-KFDYW Filtering never deselects.
- R-B7W3Y Focus alone sends no switch signal.
- R-0Y33Y Preserve pane attention accounting.
- R-40VYY Preserve ordinary home forwarding outside the shortcut.
- R-7Q1B1 Preserve question and review keyboard stops.
- R-YC4WY Keep partial answers tied to the current form and preserve explicit consequential review.
- R-F8PMQ Keep displaced answers and minimized drafts with their own forms only.
- R-N40W8 Keep permission selection, blur and presentation guards intact.
- R-K1HWE Preserve answer guard and explicit activation, separate from navigation.
- R-P8XKC Keep ordinary Enter behavior on the field or body.
- R-DBDAA Preserve deliberate immediate Stop turn and existing Escape and Ctrl+C semantics.
- R-3J7J9 Protect kept recordings on both the bar and notice without changing deliberate Discard.
- R-9CBSD Exercise focus reactions in activated in-process windows.
- R-4DGJ9 Reconcile the related focus rules together.
- R-KJ5VF Keep deliberate actions consistent across controls.
- R-569FE Protect against accidental loss of work.
- R-1AA63 Move focus by user action, preserving the listed exceptions.
- R-GF2M4 Do not let arriving cards or questions steal focus.
- R-2J825 Never activate destructive actions through accidental focus races.
- R-FSJA7 Retain modal and approval Tab containment.
- R-4PAGG Keep unexpected-risk warnings on Cancel initially.
- R-JM7S7 Treat a container with an enabled main action as capable of activating it.
- R-KR9GC Recover within the current layer.
- R-2805S Do not dismiss unrelated dialogs or menus.
- R-S0XCJ Use current home when nothing holds page focus, subject to card exceptions.
- R-QTNR6 Never let home take focus from another control on its own.
- R-RBT5F Preserve the draft, caret and focus on refresh.
- R-WSGMQ Keep the app usable while approvals wait, with covered answers still blocked.
- R-6DGH0 Preserve the approval answer pause and double-click protection.
- R-Z0J91 Require consent before the first tunnel.
- R-Q7TQ3 Leave the scope of Tunnel and open unchanged.
- R-RW2E7 Preserve deliberate credential editor exits and separate Delete confirmation.
- R-8XZ82 Count a fresh shortcut inside an active waiting session as interaction.
- R-46MDH Do not count the sidebar or mere focus as session attention.
- R-91S3P Preserve manual unread across a focus-only round trip.
- R-MGT79 Do not defer focus in area code.
- R-4PRNS Keep the tunnel warning above approvals.
- R-ATSYP Preserve Escape precedence and blocking versus optional prompt behavior.
- R-CZFGC Only target the displayed live surface, never a parked view.
- R-GTEKC Track handles through the coordinator.
- R-C6Q1P Preserve ordinary home when nothing else holds focus.
- R-57V6P Route late page moves through focus_control.
- R-895Y0 Never steal focus back after the user moves on.
- R-FZ5CF Move page focus immediately and leave pending dialog moves to the coordinator.
- R-4XB1H Reveal focused controls by the least distance.
- R-RQADB Account for undrawn controls lacking bounds.
- R-QA2VK Keep focus cues tied to the latest press.
- R-VWZ6A Keep action declarations centralized.
- R-BKMZE Reuse the same action for the same operation.
- R-R3P45 Preserve terminal pass-through and dictation priority.
- R-9ZHBH Keep one keystroke interceptor.
- R-7H6BW Use the coordinator's held-key record for binding actions.
- R-X7RG1 Preserve Escape precedence and the after-close guard.
- R-6E7NY Inline questions take Escape first while focused.
- R-DBKX9 Preserve dismissal hooks.
- R-KB711 Close follows the dismissal hook.
- R-JTDP4 Keep its veil below the cards.
- R-YNWCW Keep the approval region independently operable.
- R-AXZPT Preserve keyboard focus help.
- R-8JZA6 Retain ordinary focus landings.
- R-SH1ET Preserve reachability of virtualized rows.
- R-11XY6 Retain the existing trailing interaction throttle.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-59R82 summary replace “from the displayed session home” with “from anywhere in the displayed session pane, including
  the header, transcript and question controls,”. Replace “the same shortcut returns focus to the displayed session
  home.” with “the same shortcut returns focus to the displayed session home, except on an open question the user has
  taken up. There restore the same answer field or neutral question frame if still current, otherwise use the current
  question’s neutral frame. Never land on Submit or reopen a minimized or withdrawn question.” No prose detail
  currently.
- R-84SW3 summary and detail replace “The Sessions focus shortcut from a session home” with “The Sessions focus shortcut
  from the displayed session pane (R-59R82)”.
- R-DK175 summary replace “approval-card dialogs or warnings closing over confirmations or menus” with “approval-card
  dialogs or warnings closing over confirmations or menus, and approval-card warnings returning to a control that would
  discard edits, withdraw unsent answers or delete a kept recording”. In detail after “Never return to a destructive
  control.” append “Also follow R-EN4P4 when a warning opened from an approval card would return to a control that
  discards unsaved work, withdraws unsent answers or deletes a kept recording, even outside a confirmation or menu.”
- R-EN4P4 summary and detail after “however opened or closed (R-DK175).” append “Use the same safe order when a warning
  opened from a card would return to a control that discards unsaved work, withdraws unsent answers or deletes a kept
  recording, including in an editor or on the page.” Also replace “submit or discard the writing” with “submit or
  discard the writing or an unsent answer” in summary and detail and “When skipping a control that discards writing”
  with “When skipping a control that discards writing or withdraws an unsent answer” in detail. Include the Stop control
  group outside the form frame when providing a neutral return target, including a form with only a choice selected.
  Preserve safe openers, including a surviving card opener when ordinary return to it is safe.
- R-60DWB summary replace “including safe return from a card's dialog or warning over a confirmation or menu (R-EN4P4)”
  with “including safe returns under R-EN4P4”. Detail replace “For a card's dialog or warning closing over a
  confirmation or menu use R-EN4P4.” with “For the safe returns from a card's dialog or warning specified in R-DK175,
  use R-EN4P4.”
- R-XY93X summary replace “and any other control that immediately throws away unsaved writing” with “Stop turn when
  stopping would withdraw an unsent answer (even on a minimized form), and any other control that immediately throws
  away unsaved writing”. After “does not count on that basis.” in detail append “Count an unsent choice as well as text.
  The mark does not add a confirmation to Stop turn.”

### Concerns

Synchronous keyboard routing only. Keep existing modal ownership and approval guards.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

No release note needed.
