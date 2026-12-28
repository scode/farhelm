# Return safely from an approval request

- **Keep Enter from discarding edits after an approval request.** When you leave a request with Escape or it disappears,
  skip Cancel and Back in credential editing and any other controls that immediately erase writing. Return to a field or
  neutral control where Enter neither submits nor discards. Keep safe cancellation available. Test each existing Discard
  button and exercise new cases and shared behavior from the keyboard. From plan `skip-discard-on-card-return`.

## Maintainer choice

Today pressing Escape on an approval card or having the card disappear means focus can return to Cancel in the
credential editor, where Enter erases your writing. Skip controls that immediately discard writing, including credential
Cancel and Back and equivalent exits elsewhere. Return to a field or neutral control where Enter neither submits nor
discards. Keep deliberate cancellation and safe dialog Cancel available. It can take extra navigation to cancel.

Add short checks for existing Discard buttons alongside the focus change. Keep full keyboard tests for shared behavior
and new destinations. This adds no separate user-visible change.

## Implementation and acceptance criteria

Paths below are relative to crates/gui/farhelm-gui/src/. Reuse components/button.rs Button::discards, prompt.rs
Answer::discard and the existing registration consumed by focus.rs return_from_card. Forward the same property through
IconButton and components/dialog.rs DialogFrame's header Close when it has the same effect. Use the drawn form's
existing edited state, including name-only new credentials and replacement text in settings/credentials/editor.rs. Judge
by actual loss on activation. Keep confirmation-only exits, safe cancellation, a sent feedback receipt and live voice
cancellation distinct.

Use layers.rs set_safe_return for the current editor. The opening start is captured once. Changing sections or opening a
nested editor can leave it undrawn. Refresh the target as the visible form changes, or use an equivalent current drawn
registration if the layer cannot know its child's lifetime. For credentials Editor::start already names Name or Token.
Test the actual Enter effect. Pick neutral fallbacks in Settings and Host settings including page Discard. Geometry is
insufficient (settings/tests.rs::a_card_skips_discard_in_settings positions its card beside Close). The same eligibility
constraint applies to named replacements and nearest fallback. Keep ordinary recovery, genuinely safe prior controls,
focus trapping and the next-card rule. No independent focus moves from feature code.

Audit feedback.rs, hosts/add.rs and its variants, hosts/settings.rs (including leaving Connection via section buttons),
session_list/rename.rs (session, group, New group), launcher/view.rs (including Restart with and header Close),
templates/save_panel.rs and sign_in_form.rs. Check equivalent exits, including inline removal of typed rows and exits
that actually ask first or keep typing. Do not equate all form controls with exits. Enter in Rename's field or container
saves, Add host can probe, and Save as template's name field saves. An empty Rename body is absent. Where no existing
harmless control remains, reuse shared ring and focus tracking for a visible named neutral resting place reachable on
recovery without inserting an ordinary Tab stop. components/mod.rs focus_stop currently assumes a tab stop, and R-SA17S
fixes Rename's order. Share only that small extension across actual users. Preserve existing short-operation busy and
dismissal rules, especially R-PEX44. The existing coordinator is the clear choice for every return.

## Spec inputs

components/CONTRACT.md R-XY93X current summary “Danger-tier buttons, danger menu items and Discard buttons that throw
away a kept recording or unsaved edits register as destructive for focus return from an approval card (R-EN4P4),
regardless of how Discard is styled.” Replace with “Danger-tier buttons, danger menu items, Discard buttons that throw
away a kept recording or unsaved edits, and any other control that immediately throws away unsaved writing register as
destructive for focus return from an approval card (R-EN4P4), regardless of label or style.” Keep the existing detail
and add “This includes Cancel, ‹ Credentials and header Close when they immediately drop writing. A Cancel that
preserves the draft, or an exit that first asks whether to discard it, does not count on that basis.”

layers/CONTRACT.md R-EN4P4 summary currently ends “never to a destructive control (detail).” Append “When a return skips
an editor’s discard action, focus lands on a field or neutral control where Enter neither submits nor discards edits.”
Detail currently “Only controls still drawn inside it and not marked destructive (R-XY93X) qualify.” Append “When
skipping an editor’s discard action, only fields or neutral controls where Enter neither submits nor discards edits
qualify, including for a named replacement or the nearest control. The editor must supply such a control.” Keep existing
order, page home and no-target fallback elsewhere. Pin new tests.

## Evidence to require during execution

Reuse layers_tests.rs install_card, take_focus and disappear plus the real approval shortcut and GPUI key dispatch for
shared behavior and each new fallback. Cover Escape and disappearance, fresh Enter, retained drafts and zero
answer/save/send/probe/launch requests, deliberate cancellation afterwards, clean state and ask-first controls, vanished
starting target, proximity to Save, redraw, and unchanged #7131. Include both credential exits for new and replacement,
Delete question Cancel, header equivalents, empty-body Rename and Enter-submitting forms. Check restricted Tab order as
well.

Keep the existing Settings and session_pane/tests.rs recording checks. Add short rendered registration checks from
existing fixtures for each uncovered Discard in settings/checkout_field.rs, settings/custom_agents.rs,
settings/recipes/editor/leaving.rs, templates/dialog.rs, hosts/settings.rs (Checkouts and danger-tier question),
hosts/settings/credentials.rs and hosts/settings/tunnels.rs. settings/editing.rs has both the page and question covered.
A test-only reader of focus.rs control_kind suffices where the test already reaches the control. Avoid a separate new
window scenario per old mark. Amend releasing/changelog.d/discard-focus.md while unreleased.

Include masked SSH answers and optional direct-agent answers. Mark Skip if it would clear typed input, including
unfinished input. Test both ways back from Skip and verify Enter retains input, nothing sent. Keep deliberate Skip and
ordinary navigation. Include vanished controls, non-Tab geometry and named recovery in short windows.

## Maintainer decisions on 2026-12-28

Keep immediate dismissal for Rename. Protect both new-host confirmations after Continue, including the sandbox name and
SSH destination and alias. Back on the sandbox offer can restore the name. SSH has no Back but a refused operation can
restore those fields. Keep initial Cancel, Back, the existing setup guards, and what deliberately cancelling or
accepting does. Mark Cancel and equivalent exits as destructive return targets when they drop this writing. Return to a
visible neutral control instead, even if Cancel was previously focused. Enter must neither cancel nor start setup. Keep
ordinary reruns unaffected.

In New make the header Close follow Escape per R-KB711. Today it can cancel the entire launcher while Escape would only
close Save as template or command results. Use the existing dismissal hook and test both cases, including first-message
preservation, deliberate dismissal and pending writes. Exercise the full click. Losing focus on mouse-down can dismiss
results before release, so check that one click dismisses only one layer. No new confirmation. Classify by actual loss.

For SSH answers avoid Show as a fallback. Include Clear selection on a valid single-screen optional write-in even if no
bundled agent currently sends that form. Mark it when it clears writing. Enter at home can submit after the guard
expires. Use a neutral return and test both routes after the guard expires. Keep ordinary home and Enter elsewhere.

## Additional spec edits

Record decisions under the affected rules in their histories. No new authorization or change to credential handling.

- R-DBKX9 summary ends “an unsaved draft stays (an unsaved draft asks first).” Detail ends “an editor leaving an unsaved
  draft stays and asks first, then closes itself if the answer says to leave.” Append to both “Rename, including group
  and quick-launch naming, can dismiss an unsaved name without asking when no save is in flight.”
- R-BTVHC in prompt/CONTRACT.md. Replace “Centered and anchored questions register Cancel as their layer's safe-return
  control, so returning focus from an approval card never lands on an answer marked destructive.” with “Centered and
  anchored questions register Cancel for return from an approval card unless it drops unsaved writing, in which case
  they supply a neutral destination (R-EN4P4).” Replace “goes to Cancel if the question's prior control is gone or
  destructive.” with “uses the question’s safe-return control if its prior control is gone or destructive. Use Cancel
  unless it discards unsaved writing, in which case use a neutral destination where Enter neither submits nor discards
  it.” Keep Cancel focusable. Pin R-1QBY8 and R-V6G9Y in the same manifest for existing inline confirmation presentation
  and answer order.
- R-EN4P4 replace “(Cancel for a question, R-BTVHC)” with “(R-BTVHC for questions)”. After “or home when that control is
  gone or destructive.” add “When skipping a control that discards writing, use a neutral control in the same editor if
  Enter at home would submit or discard the writing.” Apply that qualification to the summary as well.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/safe-approval-return`. Follow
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
Use `plan/safe-approval-return/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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
`farhelm-plan-safe-approval-return-watchdog.json` in the executing checkout's parent, outside records. Sample every 60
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

## Spec compliance

Carry every edit below in the PR that changes behavior. Run step 11's whole-stack review once before delivery and apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for unlisted changes needing maintainer approval.
Verified local text or spec corrections do not restart ordinary review, scope reassessment or unaffected runtime checks.

### Must change

R-XY93X and R-EN4P4 follow the protection against losing writing. Apply the confirmed exceptions and prompt edits under
Additional spec edits and Spec inputs above. Keep R-KB711 unchanged.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-0FVHQ — Installed once, never shown or hidden
- R-0G28N — Extra answers follow the same rules
- R-0GZCQ — Failed operations surface
- R-0SXH8 — A credential Delete outlives the dialog
- R-0WP18 — Three presentations, one set of rules
- R-0Y33Y — Where the interaction signal comes from
- R-1664T — When a sign-in question takes focus
- R-17698 — The setup connection's sign-in
- R-1AA63 — Only the user moves focus
- R-1CA9Z — One owner per app-wide concern
- R-1FQYB — The creation question
- R-1Q5TH — The page behind a modal dialog is inert
- R-1V053 — A waiting SSH question's row opens it
- R-2743Q — How Settings saves
- R-29D8Z — Naming reuses the rename editor
- R-2A0B1 — The startup SSH question may open
- R-2BNDN — Only the sandbox switch skips the confirmation
- R-2J825 — Races between input means are accepted within a firm bound
- R-2JC9M — Footer buttons act only on their own page
- R-2JEE1 — One way to ask
- R-2TX7X — A form's answers are judged apart from its drawing
- R-2TZ5M — Live state may still refuse
- R-2ZY9Q — What a scroll stop is
- R-35CEX — An ordinary SSH host's Tunnels section
- R-3J7J9 — Keeping a recording
- R-3YG60 — One operation key and one pause for card and dialog
- R-3ZXYP — Revealing part of a control
- R-40VYY — Focus goes on to the editor
- R-45V35 — Host dialogs in a short window
- R-45WFZ — Answers wait until the question is on screen
- R-46MDH — Only attention to that session counts
- R-48RSY — Switching host settings sections
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4C4KA — Where creation authority lives
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4EZSC — A close waits for work in flight
- R-4F46F — Inline questions
- R-4G1V6 — Secrets are write-only
- R-4J7VJ — Every control has hover text
- R-4PAGG — Unexpected risk, disposable host or credential deletion, configuration import and Forget this host start on
  Cancel
- R-4PRNS — The raised tunnel warning
- R-4QMTF — Scrolling from a control inside
- R-4S1GB — Bodies are built once
- R-4V48E — Options only centered questions take
- R-4XB1H — Reveal by the least distance
- R-4ZHP5 — Closing saves every loaded draft in sequence
- R-53Q3V — Presses on the question count as moving on
- R-54J4H — Reaching a waiting item
- R-569FE — Threat scope and deliberate setups
- R-57DWE — What only naming mode does
- R-60DWB — Where focus returns to an opening button
- R-613A0 — Choosing a waiting request keeps the keyboard on it
- R-67WK1 — Touched fields
- R-6A4K7 — A notify during prepaint is dropped
- R-6DGH0 — The answer pause
- R-6E7NY — Inline questions take Escape first
- R-6V6DF — Input after a dismissal is ordinary
- R-70PPJ — Cancel's wording
- R-73S9R — Keyboard access to dialog notices
- R-7FTA7 — Path chips and Copy plan
- R-7MSZ7 — Focus handles block Tab by default
- R-7P3DR — A saving Save button is busy
- R-7Q1B1 — Keyboard scrolling
- R-7QNC4 — Cancel retires the offer
- R-7W585 — Menus that close themselves over a session
- R-87W6Z — A failed save and closing Settings
- R-88MK0 — Copy plan copies the raw plan
- R-895Y0 — Late moves respect the user
- R-8AQQD — The control keeps its arrows and Space
- R-8GH0R — The per-step focus invariant
- R-8JZA6 — No quiet focus landings
- R-8XZ82 — The grace period
- R-930QX — A key answers only what is wholly in view
- R-9AFPY — Sign-in answers and SSH error text
- R-9CBSD — Focus reactions are tested in-process
- R-9K1CK — A held or composing Enter answers nothing new
- R-9XYC5 — Reconnecting settings saves are one-sided
- R-A0269 — Editor actions sit in the dialog footer
- R-A06TZ — A region with nothing focusable gets a tab stop
- R-A4B89 — Focus moves to Cancel once
- R-ADNGT — What Codex (Farhelm) can ask the user to decide
- R-AFB81 — Back from the confirmation
- R-AMC9A — Later SSH questions wait
- R-AXZPT — Help on keyboard focus
- R-B0KKN — One confirmed setup action
- R-BE9N5 — Enter edits the prompt
- R-BMVF5 — Only an accepted Allow adds the host
- R-BTVHC — Returning to a question from an approval card
- R-C6Q1P — Where focus rests
- R-CEG08 — Clicks ignore the keyboard's click
- R-CQFT2 — Delete while a recipe or host uses a credential
- R-CYFE7 — Answers act on what the question showed
- R-D1FSJ — The sign-in popover
- R-D2GV0 — The overlay invariant
- R-D7K2G — The sign-in answer form's lifetime
- R-DJG9G — A result the user waited for lands somewhere safe
- R-DJJX6 — What Add approves
- R-DK175 — Closing returns focus
- R-DT3YT — Acting on what was shown starts at the control
- R-E3M68 — Save as template validates like the editor
- R-E3V4R — Tab order and starting focus
- R-EK3W9 — Only the bodiless receipt continues the probe
- R-EQEC0 — Group naming dialogs
- R-EV4ZQ — Section switches keep work
- R-F21VA — The acknowledged setting decides
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F876Z — Naming dialogs share the control header
- R-F8C4B — The foundation map
- R-FCTN5 — A refusal met while closing keeps Settings open
- R-FD7CR — What Enter applies
- R-FDMZZ — The settings dialog's fixed frame and section sidebar
- R-FJKDA — A catalog read refreshes an open editor without its secret
- R-FSJA7 — A modal dialog keeps Tab inside
- R-FW5K0 — Forms the agent asks the user to fill in
- R-FZ5CF — The one move waiting for a frame
- R-G409B — An untouched alias or destination writes nothing
- R-G9KB0 — Input acts on the frame shown
- R-GAN9M — Cancel after acceptance
- R-GF2M4 — What the user did not start never takes focus
- R-GN61V — One dialog frame
- R-GSGD4 — The naming dialog
- R-GTEKC — Tracking focus goes through the coordinator
- R-GYPW2 — Fallible answers
- R-H6N07 — Leaving the editor
- R-H9ZJQ — No provider comparisons in shared code
- R-HHRNV — Button-only regions on macOS
- R-HJR7J — The move to Cancel respects a user who moved on
- R-HRGRZ — The confirmation is bound to its opening
- R-HT9A2 — Rename editor layout
- R-HW2HV — The sandbox setup confirmation
- R-J583P — Back retires only the shown offer
- R-J6JKN — The centered setup confirmation replaces Add host
- R-J71VR — One code path moves focus
- R-JGR7C — Owners stay open during an attempt
- R-JJ9F1 — Body controls are not answers
- R-JM7S7 — Enter on a dialog container presses its main action
- R-K0SBY — After a failed sign-in
- R-K1HWE — Where the answer keys are read
- R-K4QZE — An agent's add always asks before setup
- R-K8WN2 — A click on empty space keeps focus in the listed dialogs
- R-KB711 — Close goes through the hook
- R-KB8RG — Escape on an inline question
- R-KBJZH — Group menus, naming and collapse reuse the list's pieces
- R-KJ5VF — Same operation, same behavior
- R-KNSJK — One scroll stop
- R-KR9GC — Focus stays inside a dialog or menu
- R-KTTYS — Say exactly what setup will do
- R-KVBRQ — The Tensorlake callout and SSH defaults
- R-MC09V — Tab reach per platform
- R-MGT79 — No deferred focus moves
- R-MQYRV — The Checkouts section
- R-MSEN9 — Consent covers only what the prompt said
- R-N004A — Keys only while focused
- R-N11WK — Dismissal order in the command pane
- R-N40W8 — The ask bar
- R-N95H3 — The credential editor's card
- R-NJES0 — Every control is labelled, helped and roled
- R-NNG26 — A naming dialog's body is only for an escaped title, unavailability, left-out sessions, a refusal or a slow
  rename
- R-NS0X3 — The unsaved-changes question
- R-P1QYF — Escape on a card
- R-P8XKC — Enter sends, Shift+Enter breaks the line
- R-PCB77 — Clicks on a dialog's empty space
- R-PEB3G — Agent host add goes through Add host
- R-PEX44 — A credential editor waits for its answer
- R-PPBCM — The Enter rule for choice controls
- R-PQ114 — Built on the focus stop
- R-PT006 — Some closes cannot wait
- R-PW287 — A Tensorlake rerun
- R-Q2R2Z — Sign-in inside Add host
- R-Q56DY — Resting places own their handle
- R-QA2VK — The ring follows the latest press
- R-QBE86 — Answer order
- R-QDXYX — The bound text field
- R-QTNR6 — Home never takes focus from a control
- R-R42A3 — The rules lead and the UI is behind
- R-R7KJH — Switching modes keeps the endpoint draft
- R-RBT5F — A refresh never changes what the user is typing
- R-REG31 — A double Escape cannot reach the terminal
- R-RPNXY — Escape closes one layer at a time
- R-RQADB — Not-yet-drawn controls are not revealed
- R-RQX27 — No cfg(test) branches in production code
- R-RRYM6 — When the sign-in popover opens
- R-RW2E7 — The credential editor
- R-RW94D — Newer moves win
- R-S0XCJ — The selected terminal is home
- R-SA17S — Rename editor keyboard
- R-SMCM7 — What a maintainer-confirmed decision is
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-THAAP — Saving from the launcher
- R-TS3VJ — Shown, not drawn
- R-TTVXZ — The recipe editor embedded in Add host
- R-V116B — When the host-add dialog closes
- R-V4D20 — Moves inside the open dialog
- R-VHSJ2 — Restart with starts on Cancel
- R-VJ0D4 — Host settings drafts and dismissal
- R-VMEW7 — Focus during an attempt
- R-VR614 — The prompt draft
- R-W310D — Leaving with unsaved edits
- R-W4PPP — Every scrollable region is keyboard-reachable
- R-WSGMQ — The app stays usable
- R-WTKZZ — An ordinary SSH host's Credentials section
- R-X7RG1 — What Escape closes
- R-XBPQ5 — Focus stays in the open dialog, menu or question
- R-XRPMG — The leave question and Tab order
- R-XRY0V — Rename success and refusal
- R-XTJN0 — Close comes first for the keyboard
- R-Y35VV — A focused terminal keeps its keys
- R-Y88B9 — Naming returns to the terminal
- R-Y8MF7 — The sandbox form
- R-YC4WY — Forms the agent asks the user to fill in
- R-YC8V2 — A busy centered question holds
- R-YNKQ8 — Confirmations the user asked for start on the confirming button
- R-YNWCW — The approval region
- R-YPHS5 — Enter on the form's controls
- R-YPT41 — Held, modified and other keys
- R-Z9S77 — Whole-object editors
- R-ZQNZD — This part is the focus rulebook

- R-169ME — Messages stay beside the actions
- R-1AB5B — One departure question
- R-51X61 — Completions ask whether the user moved on
- R-964CS — Nothing leaves before Send
- R-9RDJC — A held Enter
- R-9TKH5 — Spaces, Escape and closed results
- R-9XP79 — Enter in the folder field
- R-ATSYP — The prompt queue
- R-B589R — Shortcuts are inert while Save as template is open
- R-B6QNX — The after-close guard
- R-BFTM7 — Custom model ids
- R-BKMZE — One action per thing done
- R-D5KC3 — Host picker keys
- R-DRAAD — The launcher holds still around a template save
- R-MFVYP — Editor writes are serialized
- R-MQZ1J — Success and failure
- R-P84NV — Send is disabled in flight
- R-PF3M9 — Agent origin survives setup submission and reopen
- R-QYKWR — A saved template opens in Templates
- R-RCSSY — New opens on the Agent tab
- R-SSYB3 — The wide command pane
- R-TJPYT — Held keys never cross a handoff
- R-W091R — Results take over the column
- R-X617Z — Keyboard in the side column
- R-XBXJ6 — The tab strip's Enter rule
- R-ZVB57 — Enter on an empty search

### Concerns

R-3BX7G no wire change. R-6D400 no host, tag, replay or checkpoint change. R-RDJKN no site or feedback endpoint change.
R-ZM4W8 no persisted representation, default or restart effect. R-QMPWJ no running-session or conversation compatibility
change. R-C5698 no install, bundle, update or release artifact change. No CLI or terminal change. No new outbound,
credential, trust, approval or destructive action. No per-provider or per-harness branch. Short UI action is synchronous
focus recovery inside the same trap. Credential, Host settings, Rename, template, feedback and busy prompt holds remain
in force. No new overlap.

## Release note

No release note needed.
