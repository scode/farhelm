# Warn before losing a first message

- **Protect first messages in the launcher.** Include edited first messages in the existing exit and update warnings,
  including while waiting for a launch result and after failure, even when hidden behind a notice. Count once, allow
  cancellation and leave unchanged template text alone. From plan `quit-drafts`.

## Maintainer choice

Today quitting can discard a first message you typed in New without warning. Include edited first messages in exit and
update warnings while open, awaiting a reply or returned after a failure, even behind a notice. Count each once, exclude
untouched template text and allow cancellation. A warning just before success is a small cost of not waiting.

## Implementation and acceptance criteria

I type an Initial prompt in New, press Launch, switch sessions and choose Restart to update just as the host refuses.
Today the only copy can be behind a notice and the app can quit immediately. The existing “Discard unfinished messages
and restart?” question should say how many first messages the launcher holds and where to find them, without quoting
them. Start on Cancel. I can cancel, reopen New and copy or edit my words. Discard and restart can lose them. While a
launch is pending, say that the app is waiting for the result. Don't promise Copy is available yet or imply that
quitting cancels the launch. Asking just before success is the accepted cost of quitting promptly.

## Smallest change

- Use launcher/launch.rs to extend the information now exposed by unidentified_count to desktop/quit.rs. Count edited
  nonblank drafts from the current open form, LaunchSlot.held through all waits including wake and environment
  admission, and each current returned form even after notice dismissal. Use the actual draft, including while Command
  or an unsupported agent hides the field. New, Clone and Replace with can have it. Restart with has no first message.
  Keep this separate from drafts::unfinished and replacement_loss. No fabricated session, registry of drafts, duplicate
  prompt contents, template tracking, persistence, new prompt or wait.
- Reuse origins.prompt == TextOrigin::Edited. Loaded and Undone exclude untouched template values and Undo to the loaded
  text. Clear, replacing via template, Redo and permission Undo already have semantics (R-YQCPT, R-C4JRZ, R-WZ9QD,
  R-01R5P). A hand edit back to identical text can count as edited. Comparing displayed strings would miss raw edits
  with identical spellings.
- Reuse view::Shown with actual dialog lifetime. entry::open_launcher intentionally only finds the top dialog for
  shortcuts (R-0QTCA). It would lose the draft under Settings or the exit prompt itself, which immediately refreshes.
  Weak upgrade alone can see a closed form. One option is to bind the weak record to the dialog's lifetime using
  layers::when_closed, replacing that subscription on each show. Leave shortcut behavior alone. Check all three sources
  independently because a previously returned form can be reopened alongside another held launch.
- Count by launcher identity through transitions. Keep R-P62NG recovery intact. An identified creation hands off to
  existing session recovery. Unidentified creation or a partial Replace with keeps both a form and an immutable copy.
  Suppress the duplicate of that submission using Unidentified.owner and matching raw text inside the launcher. Keep the
  copy after the form changes or closes. A changed draft is separate. Equal text on unrelated forms is never a
  deduplication key. Preserve existing Copy and loss checks for completed, uncertain submissions independent of draft
  origin.
- Pass only identities, status and counts to Loss. Include in empty(), equality, question and existing
  refresh_on_change. Reuse the presentation guard and recheck on answer. The existing prompt observes store changes and
  answer presses, so verify a reply arriving without a further store push updates the warning. Use the existing launch
  slot notification if needed, with no polling. Preserve eligibility and failed-restart behavior, one modal question,
  cancellation, UI reset and immediate confirmed exit. Pending launch overlap is required under R-S5F31 and R-G2CDR. No
  new overlap or subsystem.

## Tests

In desktop/tests.rs and launcher/launch_tests.rs exercise real edits via the GPUI harness. A bare edit_prompt setter
simulates loading, so it misses this case. Check Quit, main close, restart, one warning with a session plus launcher
input, Cancel and fresh confirmation. Cover untouched, edit, Undo, Redo, Clear, hidden field and covered dialog,
deliberate dismissal, pending to ordinary failure with notice dismissed then reopened, another pending form alongside
it, success to session recovery or settled, unidentified copy with same then changed draft, two distinct equal drafts,
and UI reset. Check private words absent, exact counts, and a stale press as a reply changes the offer. Preserve Copy
and ensure Cancel causes no launch or restart.

## Spec and interaction

CONTRACT/attachments.md R-WP6AH current summary reads “Before Quit, main-window close or Restart to update discards
drafts, partial answers or the only locally recoverable copies of failed or uncertain messages, name the affected
sessions and allow cancellation. Apply the same protection to those copies as to drafts when replacing a session. Once
confirmed, quit promptly without waiting for uploads or requests.”

R-WP6AH, current text above. Append to the current approved summary “On those three exits, include in the same
cancellable warning each nonblank first message the user edited in the launcher, even in a hidden field, during a
pending launch or behind a dismissed notice. Exclude untouched template drafts. Count each message once across drafts
and recovery. Without quoting input, say how many first messages the launcher holds, where to find them and which are
still awaiting a launch result.”

Replace “Ask once for all affected sessions, including those out of view.” with “Ask once for all affected sessions and
launcher drafts, including those out of view. Undo to the loaded text leaves it untouched. A submitted recovery copy
still counts regardless of draft origin. Count the same submission and its unchanged form once, a changed draft
separately. A pending launch can succeed just after the warning. Don't promise Copy while waiting or imply that quitting
cancels the launch.” Preserve any other approved detail. The maintainer confirmed this wording on 2026-12-28. Ignore
whitespace alone and test it. Add enforcement in the same PR. Keep R-R5MY8's reference, R-P62NG, R-1ZYR9, R-VR614,
R-KD04V, R-45WFZ and R-4PAGG. Record the approved extension in spec-lore/HISTORY.md against the December 26 R-WP6AH
entry.

visible-quit-warnings is pending at this base and replaces the same summary and part of the detail, changes R-R5MY8 and
covers session history, Replace and session-level recovery. Reconcile its edits without introducing a queue dependency.
No functional dependency on those changes. Reconcile additively either way. No change to which sessions or Replace
actions qualify.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/launcher-draft-exit-warning`. Follow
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
Use `plan/launcher-draft-exit-warning/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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
`farhelm-plan-launcher-draft-exit-warning-watchdog.json` in the executing checkout's parent, outside records. Sample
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

Apply the confirmed R-WP6AH summary and detail under Spec and interaction above. Add R-MSEN9 and R-G9KB0 to
`implements_rules` in crates/gui/farhelm-gui/src/desktop/CONTRACT.md. The desktop decides what loss the user has seen
and confirmed. A review of quit.rs alone needs both existing rules even when it doesn't touch the launcher.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-01R5P — Template edits are hand edits
- R-04C7G — Confirmations stay modal until submission
- R-04NHW — A dormant prompt stays in the draft
- R-07RYQ — Host text is escaped
- R-0GZCQ — Failed operations surface
- R-0QTCA — Presses in the launcher apply to its draft
- R-0WP18 — Three presentations, one set of rules
- R-0Z8G0 — Where there is no Initial prompt box
- R-1ASHS — Operation stores outlive views
- R-1ZM6T — Dropping a waiter cancels nothing but an attachment upload or a contents copy
- R-1ZYR9 — A failure brings the launcher back
- R-2JEE1 — One way to ask
- R-2KSKJ — The initial prompt field
- R-2N1JJ — A slow host is slow
- R-2PHC8 — Replace with's launch button is the delete's confirmation
- R-2S4A6 — What Restart may and may not change
- R-2TZ5M — Live state may still refuse
- R-35JH4 — Only what the user started opens a layer
- R-3G09N — One owner of overlays
- R-3K9DF — Escaped to show, raw to edit
- R-45WFZ — Answers wait until the question is on screen
- R-48FS7 — The notice center decides
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4PAGG — Unexpected risk, disposable host or credential deletion, configuration import and Forget this host start on
  Cancel
- R-4XYRN — The escalation banner is judged once per batch
- R-51X61 — Completions ask whether the user moved on
- R-569FE — Threat scope and deliberate setups
- R-5BEXS — The launch answers act on what was displayed
- R-5HAG9 — No non-Rust runtime code in the desktop app
- R-70PPJ — Cancel's wording
- R-765KA — General statements describe ordinary operation
- R-82M7N — Restart rechecks eligibility
- R-8JGY2 — Updates are never forced
- R-8TXJ4 — A shell has no agent options
- R-97TAW — The router owns accepted work
- R-9B0KF — Closing takes descendants
- R-9H18Q — Replace and the marked bar
- R-A70GF — A prompt is never resent
- R-B37QE — Same bare ID on two entries
- R-B403W — No lost-reply machinery in the GUI
- R-C4JRZ — Hidden characters in an initial prompt
- R-C6E1B — When a new session opens
- R-CR7XB — What Skip session confirmations skips
- R-CYFE7 — Answers act on what the question showed
- R-DAVT7 — What a reword replaces
- R-DBKX9 — The dismissal hook
- R-DEQC2 — A duplicate around a lost connection
- R-DT3YT — Acting on what was shown starts at the control
- R-EJHF8 — The Initial prompt box
- R-EY9J7 — The prompt stays out of the stored launch
- R-F49YG — Finding the new session
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-G2CDR — An unopened launch notice comes back
- R-G9KB0 — Input acts on the frame shown
- R-GQR9N — Clients
- R-GYPW2 — Fallible answers
- R-H7CQF — An expired wait
- R-H800G — No private copies of shared state
- R-HJR7J — The move to Cancel respects a user who moved on
- R-J76YW — What does not survive a reset
- R-JEQ5E — A launch failure the user moved on from is a notice
- R-K6TGZ — The supervisor handover after Restart to update
- R-KAVJ2 — One launcher
- R-KB711 — Close goes through the hook
- R-KD04V — Everything else starts over
- R-KJ5VF — Same operation, same behavior
- R-KJ9BA — Sessions outlive the desktop app
- R-KY4QV — The prompt in the create request
- R-MND9D — When a reword does nothing
- R-MQ2SJ — The launcher stays hidden through a wake
- R-MSEN9 — Consent covers only what the prompt said
- R-NY4Y2 — Changes notify
- R-P62NG — The prompt is not stored
- R-P8CTX — A launch pressed while the setup setting is read
- R-PFA82 — The reset drops async owners
- R-PT006 — Some closes cannot wait
- R-PZA4M — A launch that does not navigate
- R-Q8HQG — The refused-launch alert
- R-QBE86 — Answer order
- R-QDBET — Rust, tokio, one workspace
- R-QH0VN — A create the helm proves unaccepted is settled
- R-R5MY8 — The update menu
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-RY0KN — A late create
- R-S5F31 — The pending launcher hides and stays busy
- R-S6GA7 — The server owns accepted work
- R-SMCM7 — What a maintainer-confirmed decision is
- R-SQDGV — Restart to update quits normally
- R-STXSN — Product parts govern observable behavior
- R-SY6RS — Nothing stops the supervisor with the app
- R-T1RQ1 — Sessions persist across app restarts
- R-T7BJX — Effects flush after the outermost update
- R-T99SW — Replace and Restart with navigation
- R-TA0MY — Following the current store
- R-TS3VJ — Shown, not drawn
- R-TZDNA — Each press is its own batch, in order
- R-V4P1S — A result the user moved on from waits
- R-V9SA6 — Identical sessions are sanctioned
- R-VBXRE — A template is hand edits
- R-VKBN0 — One body builder sends the prompt
- R-VMEW7 — Focus during an attempt
- R-VQ08N — One intended create
- R-VR614 — The prompt draft
- R-W5BYY — Quit interrupts transfers
- R-W79B6 — Surface potential data loss to the maintainer
- R-WBB7X — A delete failing after Replace's create
- R-WP6AH — Quit is prompt
- R-WZ9QD — What keeps or clears the prompt
- R-X1JQC — Clients and the helm are disposable
- R-X7RG1 — What Escape closes
- R-XBPQ5 — Focus stays in the open dialog, menu or question
- R-Y967T — Closing never cancels a started mutation
- R-YQCPT — Spelled-out invisible characters
- R-ZBSXP — Cleanup after Quit
- R-ZD7S5 — Outcomes beside a waiting update
- R-ZNCTS — A withdrawn waiting update

- R-0CP42 — Where the switch lives
- R-0N5E1 — Keep the submission through goal inspection
- R-0QNVS — The launch outlives the client
- R-1CA9Z — One owner per app-wide concern
- R-1Q5TH — The page behind a modal dialog is inert
- R-2805S — Nothing closes what it did not open
- R-3VXG8 — Skipped questions in the session view
- R-5TXJT — No recovery of an interrupted launch
- R-6A4K7 — A notify during prepaint is dropped
- R-80P3Q — Attachments are temporary prompt inputs
- R-8DCBW — The title bar Farhelm draws on Linux
- R-8E0C9 — The moved-on test
- R-9K1CK — A held or composing Enter answers nothing new
- R-BTHWQ — When bulk actions ask
- R-D30DP — A terminal prompt
- R-EDWSR — The helm owns the launch
- R-F8C4B — The foundation map
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-N05K3 — Seeded scheduling in-process
- R-NGYDM — Helm shutdown does not end sessions
- R-NHE74 — The Open-Source Notices window
- R-PHJV3 — Nothing waits for quit
- R-T2TN6 — Agents verify the GUI without a human
- R-VBMRS — What the notice keeps
- R-W8J6F — No Close Window item
- R-WG0N3 — A waiting confirmation becoming available
- R-YC4WY — Forms the agent asks the user to fill in
- R-ZTSHZ — Compared identities show spaces

### Concerns

- R-3BX7G and R-6D400 — no wire, handshake, terminal/agent host, stored launch, checkpoint or snapshot change.
- R-RDJKN and R-C5698 — no fetch, feedback, bundle, installer, updater layout, publication or uninstall change.
- R-ZM4W8 and R-QMPWJ — no persistence, default, restart survival, old-session or resume-path change. The choice to exit
  changes, the consequences of exiting stay the same.
- No CLI, agent terminal, outbound connection, credential, trust, per-harness or provider change. No new destructive
  action. Yes to a changed destructive guard, reviewed R-WP6AH, R-R5MY8, R-9H18Q, R-45WFZ and R-4PAGG.
- Short UI operation stays modal through the shared quit question. Repeated exits cannot switch its action. A changed
  offer waits for presentation. R-S5F31 and R-G2CDR require pending launch overlap. No new exception.

## Release note

No release note needed.
