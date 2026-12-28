# Make Settings imports and exports modal

- **Keep Settings on Export & import until the operation finishes.** Make both configuration transfers modal in Farhelm.
  Remove the code, rules and tests needed only because other Settings actions could overlap them. From plan
  `order-configuration-transfer-results` (#7097).

The maintainer requested “the entire operation of importing and exporting settings should simply be modal” and “Anything
that is no longer needed after we make it simple and modal, we need that complexity to be removed.” A single operation
removes the need to arbitrate between unrelated results.

## Reviewed outline and acceptance criteria

Proposed outline for one focused GUI change. Reuse Settings' existing transfer phases, modal layer, progress and
confirmation controls. No second coordinator, database, transport, file format or general switch error policy change. No
new persistent state. Prevent starting a transfer when a save or other operation that holds Settings open or a closing
save would overlap it. Explain why and allow retry. Preserve existing import blockers, including recheck on
confirmation. Do not save or discard unsaved drafts just to export.

From activating either button through file selection, work and outcome, leave no gap for other Settings actions. No
navigating, search, editing, competing transfer, shortcuts or closing Settings underneath. Use existing modal focus,
input and accessibility mechanisms including for queued clicks, Escape and keyboard activation. No queued close. Native
cancellation returns to the page with previous result intact. Keep the UI responsive, visible progress and outcome.
Import stays modal through inspection, existing Cancel-first confirmation and replacement. No replacement without fresh
explicit confirmation of the inspected file, including existing version, loss, blocker and secret protections. Cancel
before confirmation changes nothing. Preserve import success and uncertain-outcome reload and reporting, reset safety
and real external changes. Do not claim an in-progress write was cancelled.

A refusal before replacement keeps the question open with the reason, Cancel and existing fresh retry. If replacement is
uncertain, close the question, reload and report possible changes without offering automatic retry. Show this and other
terminal failures in the active modal with scrollable detail until a fresh OK, also retaining the result on the page.
Preflight refusals explain why at the button. Preserve notices and panel waits through reset. Keep the existing
inspection input check even for a blocked Escape. After intervening input show why the import stopped, with no late
question or focus steal. Handle another layer over the transfer separately from the transfer's own dialog. On success
return to the same page showing the result. Restore interaction and focus reliably after cancellation, completion or
dismissal. No new confirmation on success. Preserve accessible feedback, privacy, long messages, reset/disconnection
behavior, and safe handling of late answers. No unrelated app-wide lock.

Deletion is required in the same work. Inventory overlap handling before editing. Delete all branches, states,
callbacks, flags, comments, spec text, references, obsolete allowances, fixtures and tests made redundant. In particular
audit transfer participation in pending Close, transfer refusal retirement on repeated Close, off-page return and input
checks, waiting for a transfer under Discard or a closing Save, unseen export tracking, paint/occlusion checks,
scrolling and red marks used solely for that purpose. Do not replace those with another tracking system. Keep shared
form logic and protection for reachable events such as resets, other layers, independent writes and blocked imports. In
the report name deletions and give a reachable case for any retained overlap defense.

Update governing summaries, detail, enforcement links, history and affected goldens in the same change. Replace
impossible overlap tests with realistic delayed GUI tests of blocked input in each phase, failure acknowledgement, no
early dismissal, retry, cancellation, focus restoration, existing save first, unsaved drafts, modal interruption, late
response and successful import/export. Keep tests for independently reachable failures. Remove TODO in last PR. Ordinary
no-workhorse plan execution, draft PRs and whole-stack spec review. No website edits.

Reuse forms_busy and existing Dialog dismissal control with the Cancel-first fallible question. No new modal framework.
Cover these details with targeted tests, including older overlap fixtures in other Settings editors, preserving
independent assertions. Remove the old export failure tooltip and reassess any size allowances based on removed
machinery. Keep all nontransfer behavior.

Use the existing progress dialog for terminal failures so intervening input cannot cause a new dialog to steal focus.
Preserve the independent editor assertions when retiring old overlap tests.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/modal-configuration-transfers`.
Follow `plans/.agents/outside-files.md` for record ownership and pushes. Start fresh only if absent. Otherwise read the
whole log, reconcile it with VCS, open PRs and the latest Decisions and resume at the first unfinished step. Decisions
override earlier instructions.

Start the watchdog below immediately after resume and before delegation. Use no-workhorse mode. Never load, invoke or
follow scode-galaxy-brain or scode-model-routing. If already active, block before dependent work. Never assign your own
work to a weaker model or lower effort. Consider same-model, same-effort subagents when they save time without
sacrificing quality. Separate conflicting writers in worktrees or jj workspaces and integrate their work yourself.
Launch natively when available, otherwise via `scode-harness-shellout`. The independent PR gate and required checks in
`plans/AGENTS.md`, "Sub-agents this file requires" are exempt, including resume, question and report cold reads, spec
compliance, landing and user-facing text reviews. Keep their assigned models.

Build a linear stack of small coherent draft PRs with jjstack from main@origin or this plan's open PRs per steps 6–9.
Use `plan/modal-configuration-transfers/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open
PRs, including resumed ones, instead of stacking corrections. Check claim ownership and push records before every
bookmark push. Never mark ready, merge or edit plans/. Only the queue script moves state. Follow root AGENTS.md for
commits, fragments and validation. Leave website docs and screenshots alone.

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
`farhelm-plan-modal-configuration-transfers-watchdog.json` in the executing checkout's parent, outside records. Sample
every 60 seconds with one `--path` each for checkout, home, system temp, status directory and session scratch. Restart
to include any new worktree or build directory on another filesystem. Keep defaults. Alert below 5 GiB free (a quarter
on filesystems smaller than 20 GiB) or below both 10% and 20 GiB, and for available memory including cgroups below both
10% and 4 GiB. The sampler reports first shortage, each further quarter lost and recovery.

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

The maintainer explicitly chose modality in both directions and removal of obsolete behavior. These text changes follow
from that choice. The OK acknowledgement is the proposed way to surface failures without tracking unseen exports.
Preserve all other obligations.

In CONTRACT/settings-and-preferences.md

- R-2KR14. “an export opt-in locked under R-5YFKT” and “A locked export opt-in doesn't.” Remove both examples and the
  associated comma. Search cannot run under the transfer. Summary stands.
- R-NR1D5. Replace “or Delete, or a configuration export or import inspection” with “or Delete” in the summary. In
  detail end the first sentence at “a switch's save included.” Add to both “During a configuration transfer (R-5YFKT), a
  request to close Settings does nothing.” Keep all unrelated exceptions and cancellation by input.
- R-NS0X3. Replace the summary's failure language with “A refused Save nobody has seen can take precedence and can keep
  Settings open after Discard (detail, including a recipe being deleted).” Preserve naming, three answers, page
  selection and asking again if Discard waits for other work. Replace “Two failures come before the question” through
  “as usual” with “If a Save from a page or the close question failed after the user moved on, left no unsaved edit and
  its page hasn't been on screen since, show that page with its error first. The next close goes on as usual once the
  page has been shown.” Replace “If **Discard** is pressed while an export” through “the refused Save first” with “If
  work that holds a close starts under the question, Discard waits for it and asks again after success (R-NR1D5). A
  reload can match a refused checkout edit while the question is open (R-8YPQ2). If that failure is still unseen on
  Discard, with no work out and no new or changed draft (R-7HPJ6), discard the listed edits and stay open on the
  failure.” Independent preference writes still count. Keep the recipe exception.
- R-MBG7X. Delete “or failed export” in the summary and “or a failed export (R-5YFKT)” and “, the refused Save first,”
  in detail (keep the space before “unless”). Replace “Either failure, still unseen,” with “An unseen refusal that left
  no edit”. Preserve order, the moved-on rule and every nontransfer stop.
- R-5YFKT. Replace “Each card shows its own progress ... (R-NS0X3, R-MBG7X)” in summary and “An export's progress ...
  closes it” in detail with “Refuse either transfer with a reason while work a close waits for or a closing Save is
  running. From the press through the native panel, work, import question and outcome, keep Export & import modal. Block
  all other Settings input, including queued input and closing, without replay. Show progress. Cancelling the picker
  keeps the prior result. Starting a new check clears the old Import result. Export leaves drafts alone. Show terminal
  failures, including uncertainty after closing the import question, until acknowledged with OK. Keep definite
  replacement refusals in the question (R-D49ES). Return to the same page with each card's own result in view when it
  changes. Keep long messages readable by scrolling. Restore focus under R-DK175 and R-EN4P4. Reset and covered or
  interrupted imports follow R-YBFYG and R-818J3.” Retain the existing notice, security, loss, version, preload and
  post-import requirements. Deduplicate the picker sentences in the first detail paragraph. For the existing tall-line
  constraint add “When a result and button won't fit, show the result, or its top if even that won't fit.” to detail. No
  new result tracking.
- R-818J3. Replace “Choosing the file otherwise shows Export & import again and takes back a close of Settings still
  under way” with “During inspection, moving on (R-8E0C9) prevents the question opening and the page says so.” Qualify
  “over Settings” in both places with “above the transfer itself”. Replace “Settings can stay usable behind the Open
  panel” through “those saves go on” with “If another question, dialog or menu covers the transfer when the file is
  chosen, import nothing and post a notice.” Retain all live blocker checks at activation and confirmation, UTF-8, the
  existing moved-on line, deletes, local identity and launch guard. Do not classify the new modal itself as an
  interruption.

In crates/gui/farhelm-gui/src/settings/INTERNALS.md

- R-4EZSC. Drop “or a configuration export or import inspection” in summary and detail, using “or” before the final
  remaining item. End the detail after “that follow-up.” No transfer completion resumes a close.
- R-YBFYG. Replace “so closing Settings drops it” with “so a reset drops it” and “after Settings closed or the window
  reset” with “after a reset”. Replace “Settings cannot close during the import itself” with “Settings cannot close
  throughout either transfer (R-5YFKT), including during import”. Keep the actual panel owner, operation key and
  definite vs possible commit text and all resets. Summary remains accurate for involuntary retirement.
- R-FCTN5. In detail end the ntfy sentence at “page's bottom.” Delete through “(R-5YFKT).” The long-line constraint goes
  with transfer results above. Summary stands.
- R-6EQWQ. Replace summary with “A page Save refused after the user moved on leaves page, search and focus alone unless
  a close shows it. A clean form's refusal marks its page until seen. A close shows it first (Discard and Save in
  detail).” Delete the paragraph beginning “A failed export is remembered apart”. The clean checkout reload remains
  independently reachable.

Enforcement only, unchanged obligations. Update R-4ZHP5 in settings/INTERNALS.md and R-2805S in
CONTRACT/keyboard-focus.md as well as all the entries above. Remove references to deleted scenarios, point retained
assertions at replacement tests. In particular keep Discard's treatment of each editor and key question under a matching
checkout reload. No ID retired. Append to spec-lore/HISTORY.md under Settings “R-5YFKT, R-818J3, R-NR1D5, R-NS0X3,
R-MBG7X. The maintainer asked for both transfers to be modal from the file picker on. A terminal failure stays up for
acknowledgement, so closing no longer has to find an unseen export failure. A refused Save whose reload matches the
draft can still leave an unseen failure.” Cite the resulting plan. Keep older records.

### Must honor

- R-0GZCQ — surface concrete failures where the user can act.
- R-039HR — refuse unsupported paths before sending.
- R-07RYQ — escape untrusted text including accessible names.
- R-GTD84 — retain both opt-ins, warnings, privacy and desktop-only transport.
- R-CC2S1 — retain version, identity, replacement and migration limits.
- R-D49ES — require the exact file, all warnings and fresh consent, distinguishing refusal from uncertainty.
- R-1PRZX — reset affected switch errors on possible replacement.
- R-Q69SB — preserve the same boundary for Always update.
- R-0762X — keep launch exclusion through replacement.
- R-457RG — a running clear blocks import independently.
- R-4ZHP5 — preserve ordered form saves and refusal handling.
- R-5QYXT — keep unowned preference writes in the wait.
- R-8YPQ2 — a matching reload can leave a clean form.
- R-7HPJ6 — close answers apply to their listed drafts.
- R-56SP9 — a subsequent question or independent work can still hold Settings open.
- R-T2QB1 — keep footer Delete exceptions.
- R-2805S — respect other layers and the editor-specific discard and replacement exceptions.
- R-V4FJX — no machinery for moving on early.
- R-32JTB — ordinary round trips can hold Settings open.
- R-8E0C9 — intervening input includes blocked Escape.
- R-V4P1S — no new dialog or focus theft after moving on.
- R-4PAGG — start on Cancel.
- R-9K1CK — ignore held and composing Enter.
- R-1Q5TH — keep the background inert and cards usable.
- R-FSJA7 — keep Tab inside.
- R-DK175 — return to prior focus.
- R-EN4P4 — preserve independent card focus.
- R-R6TZG — expose unavailable states and status.
- R-AMCX3 — announce banners and repeated answer refusals.
- R-W4PPP — keyboard access to long messages.
- R-G9KB0 — act on what the user saw.
- R-45WFZ — wait for presentation before confirmation and retry.
- R-GYPW2 — freeze attempts, preserve definite refusals.
- R-51X61 — check the inspection mark.
- R-PFA82 — retain the panel wait across reset.
- R-6HJWY — preserve task ownership.
- R-B403W — no lost-reply recovery machinery.
- R-KD04V — reset retires dialogs.
- R-EYM56 — use the generic report on a session reset.
- R-BX66A — preserve local file and transfer semantics.
- R-TV26A — preserve inspection and commit boundaries.
- R-F8C4B — use the existing GUI owners.
- R-T2TN6 — verify through automated GUI tests.
- R-BD379, R-X1F3D, R-JTDBW. Keep ordinary search and Escape outside the transfer.
- R-7HPJ6, R-56SP9, R-T2QB1. Keep draft identity and nontransfer closing exceptions.
- R-V4FJX, R-32JTB. Wait in Settings for ordinary work.
- R-JAXZF, R-EV4ZQ, R-4YYYY, R-N04HD. Preserve frame, drafts and focus.
- R-A39SS, R-EJJ1R, R-C4076, R-ZAXXN, R-9VCZC, R-GP73S, R-2743Q, R-68T9A. Preserve external writes, guarded saves and
  independent failure handling.
- R-PFA82, R-J76YW, R-B403W, R-1ASHS, R-6HJWY, R-1ZM6T. Keep panel and request ownership, reset and uncertain outcomes.
- R-NFHE1, R-V608W, R-XTSRJ. Keep refusal reasons and launch exclusion.
- R-3G09N, R-X7RG1, R-DBKX9, R-KB711, R-H223C, R-9B0KF. Use layer ownership and dismissal hooks.
- R-YNWCW, R-EN4P4, R-P1QYF, R-YXHDK, R-48FS7. Keep approvals usable and notices with their owner.
- R-J71VR, R-XBPQ5, R-V4D20, R-895Y0, R-FZ5CF, R-RW94D, R-MGT79, R-60DWB, R-8GH0R. Use coordinator focus, confinement
  and restoration.
- R-51X61, R-35JH4. No late focus or dialog after intervening input.
- R-4XB1H, R-3ZXYP. Reveal without stealing focus.
- R-2JEE1, R-CYFE7, R-DT3YT, R-TS3VJ, R-2TZ5M. Freeze shown consent and recheck blockers.
- R-QBE86, R-45WFZ, R-BTVHC, R-GYPW2, R-VMEW7, R-HJR7J, R-53Q3V, R-X70QV, R-PT006. Preserve centered prompt, guarded
  retries, Cancel and reset.
- R-TV26A, R-YQD2C, R-BX66A, R-X423Y. Keep file and route contracts.
- R-4ARKZ, R-2JC9M, R-JT9J7. Keep nontransfer receipts and errors visible. Preserve the existing keyboard,
  accessibility, store, client and server boundaries throughout.

### Concerns

- Short UI operations — yes, the modal and dismissal hook exclude all Settings input through outcome and forms_busy
  excludes the reverse order. Existing approval cards and independent work stay usable. No exception requested.
- R-3BX7G — no wire change.
- R-6D400 — no host or replay change.
- R-RDJKN — no website or endpoint change.
- R-ZM4W8 — no restart, persisted format, meaning or default change.
- R-QMPWJ — no session or resumed conversation compatibility change.
- R-C5698 — no release, installer, updater or bundle layout change.
- Agent CLI and terminal — unchanged. No new outbound, credential, trust or destructive action. Existing import consent
  checked against R-D49ES and R-GTD84. No per-provider or per-harness branch.

## Release note

No release note needed.
