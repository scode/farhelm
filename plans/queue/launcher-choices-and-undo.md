# Choosing an agent in New and Replace with…

- **Switch launcher tabs before launching.** Enter on an inactive Agent or Command tab selects it. Wait until the user
  can see it and require a fresh launch press, even when the host normally skips YOLO confirmation. Leave other ways of
  choosing agents alone. From plan `visible-yolo`.
- **Prefer real launcher matches.** In New and Replace with…, prefer the agent over a recent setup matching only the
  “(Farhelm)” suffix. Keep stronger matches, explicit recent searches and history order. When history wins, highlight
  the first usable genuine match. From plan `rank-usable-launcher-results`.
- **Explain which session Replace deletes.** Keep the existing warning conditions. Say that replacing deletes this
  session, so you can’t use Restart on it to reopen the conversation. Keep the warning even with an ID. From plan
  `replace-history`.
- **Restore unanswered setup questions after Undo.** When Undo restores Grok or Antigravity after choosing another agent
  directly, through search or with a template, restore its unanswered Restart setup question. Check again when the tab
  becomes visible, including if the answer was still loading. Never repeat a cancelled or answered question. Leave how
  Undo treats later edits alone. From plan `warn-on-command-tab-escalation`.

## Maintainer choice

Today Enter on the inactive tab can launch a YOLO agent immediately. Enter on the inactive Agent or Command tab should
only reveal it. Wait for the new view to appear and require a fresh launch press. The extra press is intentional.

Today a recent setup can win solely because its name ends in “(Farhelm)”. Prefer the agent over suffix-only matches in
both fixed and editable folders. Preserve stronger matches, recency order and explicit recent searches. Highlight the
first usable genuine match when recent setups win. It may sit below a weaker match and a real folder match can still
change destination.

Keep the rest. A disabled result can still need an arrow key to skip, a minor avoidable inconvenience.

Replace with… warns below the buttons that deleting the old session removes your way back to the chat via Restart. Keep
that line only when ordinary Restart is available. If only Restart with… could reopen the chat, you still get no warning
and may need to find the conversation ID yourself.

The warning now suggests you can’t return to the chat even if you reopen it in the new session. Change the sentence to
say that replacing deletes this session, so you can’t restart it to return to the chat. Keep showing it if you supply a
conversation ID.

Leave other warnings alone, including those about stopping live work.

Undo can currently bring back an agent without its unanswered Restart setup question. Restore only unanswered or pending
Grok and Antigravity setup offers after search, template or agent changes. Recheck the setting when the tab becomes
visible. A brief wait avoids repeating a cancelled or settled question.

## Enter

A command template can leave focus on Agent while Command is selected. On a host that skips YOLO confirmation, Enter
could start the hidden YOLO agent. Enter now shows Agent. Once the frame appears, a fresh Enter can launch. The extra
press applies in both directions even for safe choices.

Keep TabStrip and its shared choose-before-action contract (R-XBXJ6, R-FD7CR, R-PPBCM, R-YPT41). In launcher/view.rs
compare the tab captured by the rendered strip with the resulting draft tab in its on_enter callback. On change advance
launch_revision as the higher-permission chip already does, request redraw and return before press_after_choice. Reuse
the existing launch_frame and source_frame presentation checks, including mouse-down, Replace with and the keyboard
path. No delay timer, global change to tab keys, new confirmation, or change to Space, click, arrows or agent selection.
Keep pending-template and setup-read cancellation and warning presentation. Test both directions with focus left on the
inactive tab after applying a template, a host skipping YOLO, a rapid second key before presentation, held Enter after
presentation, then exactly one launch on fresh Enter. Include a valid Command and replacement. Keep the existing arrow
then Enter on already shown Agent test and chip tests.

CONTRACT/launcher-composer.md R-YPHS5 summary currently starts “Enter on a choice button applies it then launches
through the ordinary path (or shows the refusal).” Add immediately after it “Enter on an inactive Agent or Command tab
only selects it. Wait for the new tab to appear and a fresh launch action, even on a host that skips YOLO confirmation.”
In detail after “or shows its refusal beside Launch.” add “When Enter changes the launch kind, show that tab and wait
for a fresh launch action after it appears. Enter on the already selected tab keeps the ordinary rule.” Keep the
component rule as written since it specifies invoking the owner's callback and applying the option first. The adopted
choice explicitly covers this safeguard.

## Search

In New, typing farhelm should not cause Enter to fill yesterday's unrelated project solely because the agent was Codex
(Farhelm). A genuine matching folder can still win. If a newer suffix-only setup precedes a usable project match, leave
both in place and highlight the latter when the setup group wins.

Extend launcher/search.rs where recent rows are matched and ranked. Reuse matches_only_in_parentheses and the existing
matches for destination, model, custom ID and display name and combined text. Distinguish suffix-only from genuine
there, without parsing rendered labels, excluding matches that also hit real fields, or changing row identity. Keep the
stable whole-group sort and default_index exact and family priorities. In the existing unscoped parenthetical contest
use existence of a usable genuine setup to promote the whole group even with an editable folder, and use that same
predicate to choose its first genuine usable row if the default falls in that group. Keep fixed folders behind agents,
explicit recent: and harness: unchanged, other disabled results as today. Replace with cannot apply any recent setup
(R-8885F), even a genuine match. Clone shares New (R-KAVJ2). Test editable folder, fixed new environment, held Replace
with, mixed and all weak setups, retired first, destination or model also matching, actual folder, scoped and stronger
matches, and actual Enter filling the intended draft without launching in wide and narrow results.

CONTRACT/launcher-composer.md R-EYQVX summary currently says “When all matching built-in agents match only in
parentheses, folders and recent setups rank ahead of them. With a fixed folder, put folders behind them and rank the
recent group ahead of them only if it has a usable match. Keep setup order and prefer the first usable setup for
preselection.” Replace that span and the corresponding detail from “When every matching” through “for the default.” with
“In an unlabelled search where all matching built-in agents match only in parentheses, rank editable folders ahead of
those agents and fixed folders behind them. Rank recent setups ahead of those agents only if a usable setup matches
beyond the parenthesized suffix of its agent name. Otherwise put the group behind them. Keep setup order. When that
group wins, highlight the first usable match beyond the suffix.” Retain scope and disabled-row qualifications. Record
the adopted refinement to the December 24 and 27 decisions in root history.

## Replace with

Change only session_list/replace.rs launcher_warning's NothingAlive branch when restart::offered. Suggested sentence
“Replacing deletes this session. You won’t be able to use Restart on it to reopen this conversation.” Keep it below the
buttons even with a conversation ID supplied. The new session might reopen that conversation. Leave the live program and
tabs, draft warnings, Restart with-only case, consent guard and confirming Launch unchanged. R-2PHC8 describes precisely
this loss and needs no meaning change. Update both literal assertions in replace_with_tests.rs, cover supplying the same
ID and retain the late Restart offer and composed draft-warning tests.

## Undo

Choose Grok, switch to OpenCode before answering the setup question, then Undo. Recheck setup when Grok is visible. A
previous Cancel must stick. Returning a hidden choice can defer the new read until its tab returns.

Extend EscalationBanner's parked_agent and the existing hook_offer_on_return path to remember only which tab and agent
still had an open or pending offer. Hand edits call follow_edit_escalation before changed retires the offer. Template
batches call follow_escalation afterwards, so collect that information before the edit retires it and transfer it only
to the resulting banner. Only restore displaced offers. A choice surviving a permission reset can be answered or
cancelled while the banner is still visible, so a blind snapshot of both slots would resurrect it. Preserve independent
offers on the other tab. Reuse retire_hook_answer's unanswered criteria and check_hook_question's fresh read, dismissal
check and pick generation. Recheck a restored visible offer even on same-tab Undo (recheck_hook_on_return currently
requires different tabs). Keep the generation, focus, write and edit guards. Never restore a prior reply, answer, launch
press, failed-run pin or write. Avoid rechecking every Grok or Antigravity draft, which would repeat cancelled questions
and turn prefills into explicit choices.

Extend escalation_tests.rs near undo_to_command_rechecks_unanswered_setup and undo_restores_the_offer_parked_on_agent.
Cover chip, search and template, visible and parked returns including same tab, both hook agents, old reply arriving
after Undo, fresh settings enabled or dismissed, Cancel and answered cases including a surviving choice, and no launch
or write from Undo. Keep whole-draft Undo including later edits. This remains synchronous editing with the existing
async setup check and modal confirmation behavior under R-P8CTX, R-5BEXS and R-04C7G.

CONTRACT/agent-integration.md R-XCQ5R currently says “Explicitly selecting Grok or Antigravity (TUI) offers Set up and
launch, Launch without, Don't ask again, once settings confirm setup off and the offer on.” Append “Picking another
agent's model from the full Model list counts. Recheck an unanswered offer, including a pending setup check, when its
tab returns with the same agent or permission Undo restores that choice. Wait until its tab is visible. Undo never
repeats a cancelled or answered offer.” Detail currently ends “Returning to a tab that restores the same agent rechecks
its unanswered offer.” Append “Undo after an agent choice, search pick or template does the same, immediately if the
restored tab is already visible.” R-VBMRS continues to exclude connection evidence, caches and retry intent.

- R-188T6 in launcher/launch/INTERNALS.md. Replace only “Undo also checks the live launcher opening generation, so a
  mounted Clone or Replace reseed cannot receive another source's saved draft.” with “A queued Undo belongs to the
  launcher opening that showed the notice. It cannot restore one source’s draft into another Clone or Replace with
  form.” The unchanged summary controls. No history change. Correct the comment in
  crates/gui/farhelm-gui/src/components/tests/tab_strip.rs:62 which says “R-YPHS5 has Enter on a launch-kind tab apply
  it and launch”. Replace the last rationale with “The launcher decides whether the chosen tab can launch (R-YPHS5). A
  held Enter must never run the callback again.” R-FD7CR and R-YPT41 govern this component. Keep its test behavior. The
  historical account in components/tab_strip.rs can retain the old behavior as history, dropping the current-rule
  quotation. Update launcher/view.rs comments on press_after_choice and shows_launch_revision to account for the new
  presentation wait.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/launcher-choices-and-undo`. Follow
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
Use `plan/launcher-choices-and-undo/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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
`farhelm-plan-launcher-choices-and-undo-watchdog.json` in the executing checkout's parent, outside records. Sample every
60 seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart to
include any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter on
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

Apply the R-YPHS5, R-EYQVX, R-XCQ5R and R-188T6 edits above, recording the first two decisions in root history. These
follow the approved choices and existing detail.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-04C7G — Confirmations stay modal until submission
- R-05AM3 — Harness switching applies the same boundary
- R-08Z5Q — One availability decision per session action
- R-0GZCQ — Failed operations surface
- R-0MJYJ — Catalog families
- R-0WHNW — The offer explains the lasting change
- R-0WP18 — Three presentations, one set of rules
- R-0Y1C2 — Set up and launch waits for the save
- R-12H9H — Status surfaces read effective waiting; lifecycle guards read the raw status
- R-169ME — Messages stay beside the actions
- R-17G3N — Accepting a result
- R-19H3A — Validation before anything stops
- R-1A6DV — Options driven by their field
- R-1EK0W — The Shells group
- R-1MZQ5 — Hook-setup switches
- R-1ZM6T — Dropping a waiter cancels nothing but an attachment upload or a contents copy
- R-2456G — The danger banner
- R-28N2Z — History re-reads and the checkout revision
- R-2JEE1 — One way to ask
- R-2PHC8 — Replace with's launch button is the delete's confirmation
- R-2TZ5M — Live state may still refuse
- R-2YBBH — What Restart with holds
- R-2ZPSB — The YOLO answer's dispatch
- R-33B77 — Hook-setup consent on create and Restart
- R-33S1Z — Clone is an independent create
- R-397JH — Guards travel with the launch
- R-3D40R — Don't ask again
- R-3XDE5 — Restart is offered only when it can resume
- R-45WFZ — Answers wait until the question is on screen
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4AVYG — The Agent tab keeps its registration
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4F46F — Inline questions
- R-4K6V3 — Nothing detaches
- R-4MQ7F — Where status affects behavior
- R-4VP47 — Templates picked before the model list is read
- R-4WMR6 — Combining YOLO answers
- R-4XYRN — The escalation banner is judged once per batch
- R-505C2 — The New dialog stays with the install
- R-51X61 — Completions ask whether the user moved on
- R-53JY9 — One reconciliation
- R-569FE — Threat scope and deliberate setups
- R-5BEXS — The launch answers act on what was displayed
- R-5ET5A — Create first, then delete
- R-5HJ9N — Saved repository setups
- R-5N5HH — Family words in search
- R-5NHH8 — Sub-second early input
- R-5QZ93 — Recent history per installation
- R-5RZZ4 — The danger order
- R-6A4K7 — A notify during prepaint is dropped
- R-6DWQA — Live source warnings
- R-6E7NY — Inline questions take Escape first
- R-6HJWY — Task handles belong to operations
- R-6PJ1J — What counts as YOLO
- R-6S5D7 — When Restart with asks before stopping
- R-6W088 — The compatibility decision for what sessions hold
- R-73S9R — Keyboard access to dialog notices
- R-765KA — General statements describe ordinary operation
- R-7Y3X4 — The side column
- R-81NH1 — A goal answer applies to one submission
- R-8885F — Replace keeps the host and destination
- R-895Y0 — Late moves respect the user
- R-89C82 — The form's order
- R-8E0C9 — The moved-on test
- R-8MRC4 — No threads, sleeps or clock reads
- R-8P0EV — The conversation selector
- R-92RSQ — Clone and Replace with of a legacy session
- R-930QX — A key answers only what is wholly in view
- R-9BG71 — The supervisor refuses more than was shown
- R-9CBSD — Focus reactions are tested in-process
- R-9E7MH — Recent setups for containers
- R-9K1CK — A held or composing Enter answers nothing new
- R-9RDJC — A held Enter
- R-9TKH5 — Spaces, Escape and closed results
- R-AQDRR — Applied recents keep their installation
- R-AZKKN — One template application function
- R-B756T — Reads
- R-BW6CV — A recent setup's Custom flags and wrapper prefix
- R-C7SQB — A selector is a one-time start argument
- R-CEG08 — Clicks ignore the keyboard's click
- R-CK99T — History picks carry their installation
- R-CYFE7 — Answers act on what the question showed
- R-DG1QC — The launcher's Custom group
- R-DT3YT — Acting on what was shown starts at the control
- R-DTNEW — The pane's highlight follows identity
- R-DWXAQ — The hint's actions
- R-E3V4R — Tab order and starting focus
- R-EC8PY — Option rows leave focus on the field
- R-EFS5P — Clone is a pre-filled create
- R-ESBSE — Focus when a shortcut applies a template
- R-EZ7S8 — The plain warning line
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F9K19 — What a restart offer says
- R-FD7CR — What Enter applies
- R-FZD2N — Replace with is a Replace
- R-G5A4N — Folder and checkout in a new sandbox
- R-G9KB0 — Input acts on the frame shown
- R-GCKJP — The applied-template mark
- R-GJ2XP — One conversation-selector check
- R-GMYWK — Checkout and folder inside a container
- R-GV6GH — Search on the command tab
- R-GX1XF — Replace with sends no intent key
- R-HQQK0 — Focus after the notice
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-HVQ8T — Held-field reasons
- R-HX6HR — Family words wait for the catalog
- R-HXPNJ — What the switch never skips
- R-JCMPE — Templates against held fields
- R-JDHR5 — The waiting default is part of the draft
- R-JGR7C — Owners stay open during an attempt
- R-KAVJ2 — One launcher
- R-KB8RG — Escape on an inline question
- R-KEJ14 — A reset drops reads and keyless sends
- R-KJ5VF — Same operation, same behavior
- R-KPPX6 — Opt-in hook setup for Grok and Antigravity
- R-KT8B8 — Older models in search
- R-MC5FK — No template press during the YOLO host write
- R-MDAXG — Set up and launch, Launch without
- R-MN60Z — One setting route, written before launching
- R-MSEN9 — Consent covers only what the prompt said
- R-N05K3 — Seeded scheduling in-process
- R-N11WK — Dismissal order in the command pane
- R-NDFEJ — Asking hosts confirm YOLO
- R-NY78N — Recent setups under Replace with and Restart with
- R-P2EH0 — Enter on an arrow-key highlight
- R-P8CTX — A launch pressed while the setup setting is read
- R-PFA82 — The reset drops async owners
- R-PPBCM — The Enter rule for choice controls
- R-PZ31S — Why a scoped query found nothing
- R-Q6GC6 — Using a recent setup
- R-Q8HQG — The refused-launch alert
- R-QH32R — Scrolling changes nothing else
- R-QR5S8 — A refused batch applies nothing and says so in the launcher
- R-QXVGM — Message colors
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-RCSSY — New opens on the Agent tab
- R-RXD4A — Restart with starts from the current settings
- R-SK9D8 — Answers act after their source warning
- R-SM6K2 — Recent setups
- R-SMCM7 — What a maintainer-confirmed decision is
- R-SN1KA — Old Grok sessions, templates and saved choices
- R-SSYB3 — The wide command pane
- R-STXSN — Product parts govern observable behavior
- R-T0FGA — Shells skip escalation
- R-T2TN6 — Agents verify the GUI without a human
- R-T55JR — A destructive prompt says what it would stop
- R-T7A0N — Search labels
- R-T7BJX — Effects flush after the outermost update
- R-T7TEN — What the escalation check compares
- R-TBNWK — When escalation is checked
- R-THAT6 — Search results and recent setups against held fields
- R-TS3PM — Latest wins only when declared
- R-TS3VJ — Shown, not drawn
- R-TWC9W — Retired selections in a stored setup
- R-TZDNA — Each press is its own batch, in order
- R-V600X — Restart with's action and ordinary rules
- R-VBMRS — What the notice keeps
- R-VQ08N — One intended create
- R-VWK8B — Undo retires in-flight authority
- R-VXX1F — Replace with changes what runs in place
- R-VYHXV — Applying a batch leaves focus where it is
- R-W091R — Results take over the column
- R-WHFSN — A vanished choice
- R-WP6AH — Quit is prompt
- R-WQSFF — Saved Cursor choices and new launches
- R-WRWWN — Background updates and the next frame
- R-WZ9QD — What keeps or clears the prompt
- R-X617Z — Keyboard in the side column
- R-X7A0R — Experimental marking
- R-XBXJ6 — The tab strip's Enter rule
- R-XCQ5R — The launcher's setup offer
- R-XENXN — A banner lasts until the draft is edited
- R-Y78T9 — The chord in an open launcher
- R-YMH1Y — The effective YOLO answer
- R-YPT41 — Held, modified and other keys
- R-YT23K — Named guards still hold
- R-YXP5M — Clone prefills from stored choices or command fields
- R-ZHT0B — The selector clears on a type change
- R-ZN25R — What invalidates a checkout preview
- R-ZS29Q — Launch without writes nothing
- R-ZVB57 — Enter on an empty search
- R-ZZS4P — When the hook-setup answer continues

### Concerns

R-3BX7G no wire change. R-6D400 no host or snapshot change. R-RDJKN no web change. R-ZM4W8 no stored meaning, defaults
or restart persistence change. R-QMPWJ no running-session or resumed-conversation compatibility change. R-C5698 no
installer, Mac bundle, updater or release change. No agent CLI or terminal output, connection, credentials, trust
decision, new destructive action or new per-harness/provider branch. The extra press even on a host that skips YOLO is
expressly approved. Short UI operations are synchronous draft edits. The existing asynchronous settings read permits
edits under R-P8CTX and cancels stale presses. Required confirmations stay in the launcher under R-04C7G, and Undo is
guarded while an answer saves. No new overlap.

## Release note

No release note needed.
