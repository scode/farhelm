# Keep download errors available

- **Keep undismissed download errors through a disconnect.** Move failures from terminal and chat tabs, including hidden
  tabs, into Downloads once. Leave dismissed results, quitting and unknown outcomes alone. From plan
  `retain-covered-download-results`.
- **Keep results in the chat you're reading.** Use its status line for download results and copy errors even when an
  agent is rewriting its reply. Preserve background notices for chats you aren't reading. From plan
  `retain-covered-download-results`.

## Maintainer choice

Today a disconnect can erase an error you were reading. Move undismissed download failures from terminal and chat tabs
to Downloads once, even on hidden tabs. Don’t revive dismissed errors. Quitting still clears results, and a disconnect
can leave an unfinished save’s outcome unknown.

When an agent rewrites a reply, a download result or copy failure can show as a background notice at the top of the
window even though you’re reading that chat. Nothing is lost. Use the normal status line in the chat instead.

## Implementation and acceptance criteria

Click a link to report.txt in a chat. If the agent corrects its reply while the save fails, the chat's file status line
should name report.txt and say why the save failed. Today the correction can send that error to a window notice. If you
then switch to a shell tab and lose the connection to the helm, you'll find the error once in Downloads on reconnect.
Today it can disappear. An error you read without dismissing can appear there again. A copy failure uses that same chat
line during a correction but does not go to Downloads.

## Implementation

- In terminal/attached.rs and direct_agent/view.rs use the existing sidebar failure handoff in both retire paths, even
  for hidden tabs. Keep the existing visibility gate on covered for fading saves. In terminal/files/download.rs adjust
  the handoff's name or docs for both callers. FileLinks::leave_session already consumes Status.if_replaced once,
  removes pending download notices and preserves displaced copy failures. Never rebuild results from the failures
  vector. It can still contain notices for results cleared from Downloads. Reuse store/downloads.rs Waiting unchanged.
  Key by occurrence even for identical files. No new history, retention after Quit, replay, retry, transfer owner or
  reset-specific sweep.
- Exercise the real pane dropping views on reset before relying on the retirement observer alone. The existing
  terminal/files/copy.rs owner_released comment explains how release can precede retirement. If reproduced, use the same
  handoff there on reset as well. Keep an ordinary tab close separate. A window reset includes displacement. A stream
  reconnect alone leaves the failure on the surface. The unreachable-host card keeps its window notices and removes
  matching waiting rows. Extending covered indiscriminately would change both behaviors.
- In direct_agent/links.rs TranscriptLinks::new use the existing !view.is_hidden() && !view.is_inert() for on_screen.
  FileLinks::shown still checks selected session and the closure still requires the owner. The view withdraws link
  probes on a replacement or snapshot before repaint. Leave is_drawn and that withdrawal intact for input. Using is_live
  would confuse connection state with visibility. Preserve inactive-window/dialog handling separately. No change to
  progress, precedence, selection, focus, click admission, clipboard or timing. Downloads can take minutes and contents
  copies seconds. Their existing overlap is specified by R-GJ3JZ and R-1JGRX.

## Spec and tests

CONTRACT/file-links.md R-9XT34 summary and detail currently say “Leaving a session in the sidebar moves undismissed
download failures there, including those on hidden tabs.” Replace both with “Leaving a session in the sidebar or a
window reset moves undismissed download failures to Downloads, including those on hidden tabs.” In the summary add “or
the window resets” to the end of the failure lifetime list. In detail replace “On sidebar departure remove those
failures” with “On sidebar departure or a window reset remove those failures”. Keep the rest, including the narrower
success rule. These follow the adopted request. R-9XT34 and R-NY7J3 already route by the shown surface. Add enforcement
references to both for the rewrite case and to R-9XT34 for reset. R-XWERQ, R-TQH4R, R-BN1BE and R-PFA82 already allow
finished waiting data. R-EYM56 and R-2N7QS still cover unfinished work. Preserve escaped names and reasons (R-KBW56),
link invalidation (R-Z6HX9 and R-NFHM0), and existing background notices.

- Reuse terminal/set/tests.rs finish_shown_save and waiting_saves. Start with an empty list and failures on chat and
  shell, alternate the tab hidden before break_channel. Release strong view handles, reconnect and assert both
  occurrences once with titles, file and reason and no extra notices beyond connection loss. Repeat reset, clear
  presented rows and reset again. Include pressed-away and previously cleared or replaced results, success fade and
  copy-only exclusions. Reuse existing terminal/files/tests.rs and direct_agent/tests.rs coverage for card, copy,
  pending, dimmed and parked cases.
- Complete a fake save (success and failure) and failing contents copy between an actual reply replacement and repaint
  in a selected shown chat. Prove link probes were withdrawn at completion. Assert the line after repaint and no
  spurious banner. Compare with a hidden same-session tab, parked chat and dimmed chat. A completion after redraw alone
  misses the bug.

## Execution

First confirm the nearest Git worktree or jj workspace containing your working directory (a .git file counts) has a
remote for `github.com/scode/farhelm` by SSH or HTTPS, with or without the .git suffix. Otherwise stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Resolve
project paths from that root.

After claiming per `plans/.agents/executing.md`, "Executing one plan", immediately use `agent-resumeable` with the
absolute path of log.md in the directory printed by `cargo xtask records path plan/preserve-download-errors`. Follow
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
Use `plan/preserve-download-errors/<nn>-<short-name>`. Stay on the step 6 base. Restructure any of your own open PRs,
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
`farhelm-plan-preserve-download-errors-watchdog.json` in the executing checkout's parent, outside records. Sample every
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

Apply R-9XT34 and the enforcement updates under Spec and tests above.

### Must honor

Keep these obligations except where the explicit edits above supersede them.

- R-07RYQ — Host text is escaped
- R-0GZCQ — Failed operations surface
- R-1AA63 — Only the user moves focus
- R-1ASHS — Operation stores outlive views
- R-1CA9Z — One owner per app-wide concern
- R-1JGRX — The newer copy wins
- R-1ZM6T — Dropping a waiter cancels nothing but an attachment upload or a contents copy
- R-2K6VH — The helm saves and opens downloads
- R-2N7QS — No per-action fate
- R-30C28 — Displacement reuses the reset's inert state
- R-3FK26 — Clipboard failures are silent
- R-48FS7 — The notice center decides
- R-48MNQ — A dropped window-helm stream
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4K6V3 — Nothing detaches
- R-51X61 — Completions ask whether the user moved on
- R-53H0K — These banners survive resets
- R-569FE — Threat scope and deliberate setups
- R-5Q508 — "Copy failed" covers only Farhelm's side
- R-67S0N — Agent text goes through host text
- R-6A4K7 — A notify during prepaint is dropped
- R-6HJWY — Task handles belong to operations
- R-6V6DF — Input after a dismissal is ordinary
- R-75PZX — What decides what the pane mounts
- R-7KPFS — Host text is a type
- R-7NVTN — No start-up sweeps or inter-process locking without approval
- R-8MRC4 — No threads, sleeps or clock reads
- R-97RYH — No action is lost silently
- R-9XT34 — Download status
- R-AMCX3 — What is announced as it appears
- R-B37QE — Same bare ID on two entries
- R-B403W — No lost-reply machinery in the GUI
- R-BGYHC — A displaced window goes inert
- R-BHA03 — One element escapes and isolates
- R-BN1BE — Each download has its own entry
- R-BN9KY — Directional trust
- R-CZFGC — The set's main surface for a direct agent
- R-D7EJM — A displaced window
- R-EDXZZ — Cmd-click opens listed file types
- R-ESSR9 — Saving into Downloads
- R-EYM56 — Transfers in flight at a reset
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F6GJV — Terminals recover by themselves
- R-FVFVW — Helm-only file reads
- R-G645K — No unwrap or expect where callbacks reach
- R-G9KB0 — Input acts on the frame shown
- R-GB343 — The main surface and its shell tabs
- R-GJ3JZ — One status line, failures first
- R-HNHN8 — One banner per event
- R-HSMRA — Nothing parks under the deterministic scheduler
- R-HTCR3 — Streams and transfers break on their own
- R-J5DDH — Rebuilt from what the helm reports now
- R-J76YW — What does not survive a reset
- R-KB6F9 — Every app clipboard write is counted
- R-KBW56 — Unsafe characters in file names are shown
- R-KD04V — Everything else starts over
- R-KJ5VF — Same operation, same behavior
- R-M10FN — Saving into Downloads
- R-M5XPE — The press and release that authorize a transfer
- R-M97AP — Existing surfaces, existing styles
- R-N05K3 — Seeded scheduling in-process
- R-N9C6S — No other concatenation
- R-NFHM0 — How a row's links are found and followed
- R-NQW57 — Opening never fails a save
- R-NY4Y2 — Changes notify
- R-NY7J3 — Copy status
- R-PFA82 — The reset drops async owners
- R-PT9X1 — One reset for every break
- R-PWNQC — Animation tests drive the executor clock
- R-PZMVY — A file click needs a presented display at press
- R-R6TZG — Consent, warning and status text and unavailable controls reach assistive technology
- R-RQX27 — No cfg(test) branches in production code
- R-S4T8H — What the recovery card replaces
- R-S6GA7 — The server owns accepted work
- R-SMCM7 — What a maintainer-confirmed decision is
- R-SWM7Z — The generic notice
- R-SXBM3 — Opening a session attaches it
- R-T2TN6 — Agents verify the GUI without a human
- R-T7BJX — Effects flush after the outermost update
- R-TQH4R — What survives a reset
- R-TS3PM — Latest wins only when declared
- R-TVR0D — Escaping
- R-V4P1S — A result the user moved on from waits
- R-V5WP6 — Notices carry data
- R-V8FA7 — Progress and the outcome of a save into Downloads
- R-W5BYY — Quit interrupts transfers
- R-WHJ9X — The terminal under the unreachable card
- R-X2Z4P — Recovery is visible
- R-X7G70 — File checks and contents copies end with their terminal, saves don't
- R-XBJDM — Displacement tears down attachments
- R-XC6EG — One failure path
- R-XWERQ — The downloads list
- R-YT23K — Named guards still hold
- R-Z6HX9 — Markdown and copy

### Concerns

- R-3BX7G no wire, version, stream, hello, fixture or field change.
- R-6D400 no adoption, host frame, replay or checkpoint change.
- R-RDJKN no site or feedback change.
- R-ZM4W8 no persisted state, default or restart change. Window reconnection retains only in-memory results. Quit still
  clears them.
- R-QMPWJ no change for older sessions, resumed conversations, paths or updates.
- R-C5698 no installer, updater, bundle or release layout change.
- No CLI or in-terminal agent change. No new connection, credential, trust, destructive action, per-harness or
  per-provider branch.
- Short UI operations: no added overlap. Downloads can take minutes. R-GJ3JZ and R-1JGRX already require overlapping
  operations and cancellation of superseded copies. Only routing of a completed outcome changes.

## Release note

No release note needed.
