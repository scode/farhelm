# Check scrolling and explain how to reach the next session

## Request

- Check idle scrolling for Replace permission answers and host attention jumps, fixing confirmed failures only. Explain
  how to reach the next session in Keyboard shortcuts. From plan `session-list-keys`. Effort:
  `efforts/user-experience-tweaks.md`.

### Agreed scope

Check whether Replace hides the YOLO answers or the attention list fails to reveal the chosen host without another
input. Fix only reproduced failures. Tall questions and diagnostics will still require scrolling. Today Keyboard
shortcuts describes M without saying how to reach the next session. Mention Tab and, on Mac with Keyboard navigation
off, Option+Tab. Keys stay unchanged. Passing row menus costs extra presses, and Hosts still requires switching back to
Sessions.

## Implementation outline and acceptance checks

Use existing window tests to check both jumps after layout without a further user event. Fix only proven failures
through the existing reveal and scroll paths. Keep manual scrolling for tall content. Update the M entry in Keyboard
shortcuts, test the help and preserve all bindings. Record findings in the linked effort. Stop short of unrelated
changes.

Follow the linked effort brief. Preserve existing contracts except for explicit changes needed for this request. Update
each affected rule with its implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

For plain Replace test the remeasured session row. For attention test the targeted host diagnostic. Use existing driver
recording before the action and compare the last drawn bounds with the viewport after settling, before focused_id, frame
or any forced redraw. Start with the answer or host below the fold. Keep the separate row and Hosts reveal paths and
their moved-on checks. Test both platform versions of the M entry. Do not change keys, answer guards or permission
behavior.

Record findings and open questions under a dedicated heading naming this plan in the linked brief in one PR. Run
`python3 -B scripts/todo-picker.py check`. Leave status, direction, existing decisions, review sections and new TODOs to
plan review. Reassess the effort in the report and recommend how much to do next or whether to stop. Stay within the
agreed follow-up.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record
`plan/session-jump-visibility` returned after claiming by `cargo xtask records path plan/session-jump-visibility`.
Follow `plans/.agents/outside-files.md`, "Files outside the repository". Start fresh if absent. Otherwise read the
entire log, check the actual checkout, GitHub PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-session-jump-visibility-watchdog.json` in the
executing checkout's parent, outside the record. Follow that skill's “Resource watchdog” procedure throughout. Log
handles, delivery method, status and watched paths, and preserve running state across handoffs. On resume reconcile a
fresh heartbeat first. Stop the old sampler by recorded handles where possible, otherwise by its recorded pid, before
starting yours. Ignore callbacks you didn't arm.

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
open stack on resume. Stay on the step 6 base. Use `plan/session-jump-visibility/<nn>-<short-name>` bookmarks.
Restructure earlier PRs, including inherited ones, to avoid churn and corrections on top. Never mark ready or merge.
Never edit plans/ directly. Use the queue script for transitions. Follow root AGENTS.md for commit wording, changelog
fragments, documentation and validation. Leave website documentation and screenshot scripts alone. Remove all covered
TODOs in the last PR.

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

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-1QBY8 Keep the existing surface choices, reveal the focused YOLO question and keep its focused answer visible across
  moves.
- R-V6G9Y Keep inline answer order and start on Cancel only if the user waited for plain Replace.
- R-8E0C9 Keep the original input mark and moved-on exclusions, including wheel scrolling.
- R-1AA63 Never steal focus from later user activity.
- R-V4P1S Leave a moved-on result waiting without taking focus.
- R-DJG9G Focus Cancel on a plain Replace question the user waited for.
- R-4PAGG Start unexpected risk warnings on Cancel.
- R-ZQ9X6 Follow the session through row movement.
- R-W4PPP Keep tall content keyboard-scrollable.
- R-9K1CK Held or composing Enter cannot answer a new question.
- R-R6TZG Keep warnings, status and consent accessible.
- R-QSNZS Reveal the chosen host and its failure and undismissed warning by either attention route. Focus the toggle,
  preserve filters and details setting, and retain diagnostic disclosure through retries.
- R-NBDPZ Preserve Copy and warning access with details off.
- R-Q4HRN Preserve query, sort, selection and details choice through Hosts.
- R-TK8NV Open Hosts only on request.
- R-JPHQX Keep Details on problem rows.
- R-6V03Q Preserve the distinction between acknowledging failures and dismissing warnings.
- R-8SP9C Keep M beside its chip in Sessions as local to a focused session open button.
- R-1W0T8 Show only the client's own forms.
- R-HHRNV Mention Option+Tab for ordinary Mac buttons with Keyboard navigation off.
- R-59R82 Preserve the session-home shortcut and its return path.
- R-A06TZ Keep a named stop for the scrollable help body.
- R-H7KEC M acts only on the focused open button.
- R-XMZWD Keep fresh plain M's single mark toggle, focus, drag exclusions and reveal-first behavior.
- R-84SW3 The session-home shortcut itself can return from Hosts.
- R-MSEN9 Preserve displayed destructive consent.
- R-HXPNJ Skipping session confirmations never skips YOLO.
- R-G9KB0 Retain shown-frame input guards.
- R-YT23K Keep explicit guards even on early input.
- R-Y0FQK Refuse a changed launch and explain it.
- R-W7PNN Preserve guarded eligibility and Delete precondition.
- R-6P0SX Keep the original full session reference.
- R-M29V6 Keep the shared question and guarded Replace-with dispatch.
- R-GR8HA Use the current source title and directory for guarded Replace.
- R-WCVME Recheck source and warnings before approval or settings writes.
- R-SH1ET Keep every listed row reachable.
- R-FPE95 Driver presence alone cannot establish visibility.
- R-VBSGD Read attention and rail facts from the same frame source.
- R-DKCFE Preserve the attention list height cap and reachable header.
- R-WA74T Preserve virtualization.
- R-RXT95 Keep session state scoped to the current store.
- R-E517W Preserve row questions and relocation for marked actions.
- R-J71VR Move focus only through the coordinator.
- R-57V6P Use focus_control for late page moves.
- R-895Y0 Respect moved-on checks.
- R-MGT79 Defer redraw if needed, never a focus move.
- R-4XB1H Keep least-distance focus scrolling in opted-in regions.
- R-7XZJY The virtualized list owns its reveal.
- R-RQADB Do not rely on coordinator scrolling before first draw.
- R-8GH0R Keep a drawn focus target after each test step.
- R-51X61 Check for subsequent input before a completion moves focus.
- R-4QMTF Keep region scrolling from controls.
- R-8AQQD Keep control keys and nearest-region behavior.
- R-S3PJN No private timers or frame callbacks for reveal.
- R-KNSJK Keep the shared dialog scroll stop.
- R-2JEE1 Use the shared prompt.
- R-CYFE7 Preserve frozen answer targets and preconditions.
- R-4F46F Keep the question inline and respect later input.
- R-45WFZ Wait for presentation before non-Cancel answers.
- R-TS3VJ Measuring a draw does not establish presentation.
- R-930QX Keep the session-row exception. Enter or Space reveals a wholly hidden answer without activating it.
- R-QBE86 Preserve answer order.
- R-0G28N No extra answer starts focused or acts twice.
- R-T2TN6 Verify with automated window tests.
- R-1CA9Z Keep shared GUI concerns with their owners.
- R-8MRC4 No sleeps, external tasks or system clocks.
- R-F8C4B Keep focus and prompt ownership.
- R-6A4K7 Request needed redraws outside prepaint.
- R-T7BJX Drain outside window updates and inspect an actual rendered frame.
- R-VE9DD Use the real text system for wrapping-dependent geometry.
- R-9CBSD Use active in-process windows for focus reactions.
- R-HSMRA Keep channels and timers deterministic.
- R-RQX27 Test observations must not change render behavior.
- R-N05K3 Use seeded GPUI scheduling.
- R-KJ5VF Keep both attention entry points consistent for the same host.
- R-0GZCQ Keep failure evidence visible and actionable.
- R-72Z0W Retain the Hosts panel and existing details switch.
- R-FNM4N Keep the last failure available during retries.
- R-H3RQE Preserve the bounded, escaped command diagnostic and matching Copy.
- R-Y35VV Leave ordinary terminal keys with the terminal.
- R-H5R6G Keep all sessions scrollable while building only nearby rows.
- R-P7CB7 App switching alone does not count as moving on.
- R-YNKQ8 Retain ordinary Replace confirmation's own initial focus.
- R-FZ5CF Preserve immediate page focus and the single pending layer move.
- R-RW94D Newer focus moves win. Schedule no independent frame focus callback.
- R-8JZA6 Preserve existing keyboard landing help.
- R-6V6DF Keep fresh-input and double-click protections.
- R-2J825 Never allow an input race to authorize a destructive action.
- R-2ET33 Keep the destination trust policy and avoid remembering copied settings.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-1QBY8 in CONTRACT/launch-agent-options.md. In the summary after “explaining the classification.” add “Scroll the
  question into view when it takes focus (R-V6G9Y) and keep the focused answer in view when the question moves.” This
  matches the existing detail.

### Concerns

Existing focus and layout changes only. No extra operation or permission change.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

No release note needed.
