# Copy unfinished messages while a host is offline

## Request

- Identify filtered sessions at Quit and let users copy local drafts and interrupted or unconfirmed messages with
  delivery status from Session unavailable. From plan `visible-quit-warnings`. Effort:
  `efforts/direct-agent-experience.md`.

### Agreed scope

Today a filter can leave only an ID in the warning. Include the last known title and host alongside it. A rename may
leave an old title, and an unknown title still means relying on the ID. Today Session unavailable can hide local drafts
and interrupted or unconfirmed messages. Offer read-only Copy there with delivery status. Files held only on the host
and proof of delivery still need a connection. History alone stays excluded.

## Implementation outline and acceptance checks

Extend existing quit loss reporting with last known title and host beside the ID, only in memory. Reuse the recoverable
text and delivery states under Session unavailable. Show a read-only row per item with status and Copy for local text
only, using the current clipboard path with existing error behavior. No resend, new storage, history browsing, partial
answers, remote file retrieval or proof of delivery. Test filtering, rename, unknown labels, reconnection and isolation.
Narrow overlapping unreachable-host feedback only to the extent resolved.

Follow the linked effort brief. Preserve existing contracts except for explicit changes needed for this request. Update
each affected rule with its implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Prefer current data. Extend remember_hidden and existing recovery metadata for loss labels only, respecting full
identity, removal and reset. Keep all existing loss eligibility and confirmation behavior. Cover the unreachable-host
view even without a mounted editor. Use existing draft lookup and outbox recovery eligibility, deduplicating returned
and interrupted messages and preserving existing first-message access. Reuse the existing text and copy controls. Only
application refusals before handoff can surface. System clipboard failures stay silent. Leave retry, ownership, history
and eligibility unchanged. Test exact text and status, duplicate sources, unavailable files, switching and reconnecting.

Scope the additional rows to the host-unavailable overlay that hides the editor. Preserve the separate stream retry
card. Cover an identified failed first message even without a mounted editor. Leave pending and unidentified launch
copies in the launcher. Show a check-before-resending reminder for uncertain delivery. Reuse existing text and copy
controls separately from reboot advice. Discard fallback labels with the input or on UI reset.

Leave the brief to plan review. Leave status, direction, existing decisions, review sections and new TODOs to plan
review. Reassess the effort in the report and recommend how much to do next or whether to stop. Stay within the agreed
follow-up.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record
`plan/copy-unavailable-drafts` returned after claiming by `cargo xtask records path plan/copy-unavailable-drafts`.
Follow `plans/.agents/outside-files.md`, "Files outside the repository". Start fresh if absent. Otherwise read the
entire log, check the actual checkout, GitHub PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-copy-unavailable-drafts-watchdog.json` in the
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
open stack on resume. Stay on the step 6 base. Use `plan/copy-unavailable-drafts/<nn>-<short-name>` bookmarks.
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

`efforts/direct-agent-experience.md`

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-B37QE Keep every label, message and Copy action keyed by the full session ID.
- R-3WZXD Look up the selected row by key even outside the query.
- R-269TH Never infer removal from filtering alone. Respect the answered open-session query exception and cut lists.
- R-9V7NV Prefer current pushed values, including renames.
- R-KFDYW Filtering preserves selection and pane.
- R-PFA82 Reject stale UI-session callbacks.
- R-J76YW Drop transient drafts and open questions on reset.
- R-XC6EG Use the one reset path for every UI-channel break.
- R-KD04V Never restore unsaved input across a UI reset.
- R-J5DDH Rebuild from current helm state.
- R-NY4Y2 Notify on shared changes that affect the drawn recovery rows.
- R-R5MY8 Recheck loss before relaunch and leave the app running on cancellation.
- R-W5BYY Never wait for transfers on confirmed quit.
- R-KJ9BA Leave sessions running.
- R-MSEN9 Authorize only consequences shown.
- R-CR7XB Keep all existing Replace exceptions to Skip.
- R-BTHWQ Preserve mandatory bulk replacement warnings.
- R-2PHC8 Keep Replace with loss checks against current source state.
- R-9H18Q Identify at-risk text in single and marked replacements.
- R-4B1FS Preserve marked replacement admission and rechecks.
- R-3VXG8 Keep header and recovery-card guards.
- R-WCVME Reject a stale Replace answer on newly at-risk text.
- R-2JEE1 Use the existing prompt.
- R-CYFE7 Bind each answer to the consequences presented.
- R-45WFZ Re-arm only after the current wording appears.
- R-GYPW2 Keep a failed restart question open with its reason.
- R-PT006 Drop the question on UI reset.
- R-9B0KF Keep the exit question when the underlying dialog closes.
- R-4PAGG Start the loss warning on Cancel.
- R-1Q5TH Keep the underlying page inert.
- R-8E0C9 Count a warning-opening exit request as moving on.
- R-DK175 Restore focus on cancellation.
- R-G9KB0 Act on the presented item.
- R-YT23K Preserve explicit input guards.
- R-XRNS6 Never apply unseen destructive consequences.
- R-SWD0C Keep destructive exit answers danger-tier.
- R-75PZX Read local input without mounting a terminal or disturbing parked owners.
- R-WHJ9X Keep any existing surface dim and inert, none on unavailable entry.
- R-58N4A Preserve automatic retries on host return.
- R-48MNQ Preserve independent stream failures and recovery.
- R-SXBM3 Leave attachment retention and visit order alone.
- R-ZW3YM Preserve the reachable recovery card.
- R-S4T8H Keep shell tabs available on reachable recovery.
- R-2ASCV Retain the interruption explanation.
- R-JPHQX Keep confirmed missing-environment advice and remedy priorities.
- R-CZFGC Leave leases and settlement ownership alone.
- R-40VYY An inert chat keeps no focus.
- R-7Q1B1 Keep inert chat controls out of Tab order.
- R-F8PMQ Copy the kept draft, including one set aside during a history walk.
- R-1S9PD Leave attachment slots and chips alone.
- R-F20D9 Keep interrupted queue counts, file advice and uncertainty. Exclude returned IDs from that queue.
- R-A70GF Keep outbox settlement by ID. Never resend.
- R-ATSYP Distinguish unknown delivery from known non-delivery. Keep the normal saved queue separate.
- R-0HQSX Keep closed drafts copyable and restore on Restart without sending.
- R-YC4WY Protect partial answers on exit without exposing them on the card.
- R-80P3Q Promise no file recovery or permanent storage.
- R-3J7J9 Leave kept recordings and notices alone.
- R-P62NG Preserve original first-message text and delivery evidence. Never bind an unidentified launch to a guessed
  session.
- R-1ZYR9 Keep unidentified copies in the launcher and access on identified failed sessions.
- R-7KPFS Treat supplied labels as host text.
- R-BHA03 Use shared escaping and isolation.
- R-3K9DF Preserve original text for Copy, escaped spelling for display.
- R-9KBGZ Use strict identity spelling for session IDs.
- R-N9C6S Combine host and app words only through HostSentence.
- R-V21EK Isolate each host value.
- R-RAYAX Use host-text elements in the warning.
- R-07RYQ Escape invisible and directional host characters in output and accessible names.
- R-ZTSHZ Show spaces in compared IDs.
- R-TVR0D Escape agent-supplied text.
- R-67S0N Retain draft and returned-message spelling rules.
- R-NJES0 Label, help and role each control.
- R-4J7VJ Give Copy hover help.
- R-R6TZG Expose labels, statuses, warnings and unavailable states to assistive technology.
- R-RVVD7 Keep the unavailable card as scrollable home.
- R-W4PPP Keep every scrolling region keyboard reachable.
- R-KNSJK Use shared named scroll stops.
- R-2ZY9Q Preserve region role and scroll keys.
- R-4QMTF Preserve scrolling from controls inside enabled regions.
- R-S0XCJ Restore home when a focused Copy control disappears.
- R-QTNR6 Preserve other controls' focus on reconnect.
- R-8GH0R Keep exactly one drawn focus target.
- R-J71VR Move focus only through the coordinator.
- R-4XB1H Reveal focused controls in opted-in scroll regions.
- R-KB6F9 Count every Copy through the shared clipboard writer.
- R-1JGRX A newer copy supersedes pending file contents.
- R-3FK26 Keep system clipboard failures silent.
- R-SPM3V Do not promise OS clipboard success.
- R-4YZ96 Keep the app responsive during Copy.
- R-1CA9Z Use shared GUI owners.
- R-07KG1 Do not use helm internals.
- R-F8C4B Keep foundation responsibilities with existing owners.
- R-SAMRN Use stable domain IDs for rows and controls.
- R-A9CWW Give shrinking children zero minima.
- R-6A4K7 Notify from updates rather than prepaint.
- R-T2TN6 Verify UI behavior without manual intervention.
- R-N05K3 Use seeded GPUI scheduling for ordering tests.
- R-HSMRA Use fake ordered channels and executor timers.
- R-T7BJX Flush outside updates and draw before queries.
- R-RQX27 Inject test dependencies without changing render behavior.
- R-9CBSD Test focus in activated in-process windows.
- R-SD8RV Use the current host display name including any alias for the same entry before a fallback.
- R-C8037 Keep the opaque full session reference intact.
- R-7P4ZT Never merge sessions with the same bare ID across entries.
- R-4J40Y Find an open session carried outside the list by key.
- R-YAEY1 Failed reads do not establish deletion.
- R-G9MQX Filtering or a cut alone must not deselect or discard work.
- R-51HMW Do not use a pending rename as a committed name.
- R-5Z5D9 Queue no new work while unreachable.
- R-PKGSY Leave the stale session status in one band.
- R-HD5JQ Preserve pane tab order and normal terminal height.
- R-N6RSX Keep suspension advice and Resume.
- R-1DB87 Keep Sign in available when applicable.
- R-BPR6W Preserve confirmed absence advice and uncertainty otherwise.
- R-QEZRK Use prompt identity for deduplication, including an identified first message.
- R-ACCKR Respect the existing host evidence of read, non-delivery or uncertainty.
- R-KJ5VF Keep equivalent controls consistent and share confirmation state.
- R-0GZCQ Surface actionable application failures and keep system clipboard failures silent.
- R-BN9KY Treat host text as untrusted and keep secrets out of other sessions.
- R-KT45S Never give labels authority over another host.
- R-48XTJ Add no shared per-harness or per-provider branches.
- R-VZAZZ Offer the same controls on Linux and macOS.
- R-W8J6F Preserve main close and Cmd+Q routes.
- R-3WZ1J Fit the overlay at the 320px pane floor.
- R-RKT1Z Prefer help below status actions and confirmation answers.
- R-7WYCK Preserve shared hover and keyboard help timing.
- R-QTZK0 Anchor keyboard help to the visible control.
- R-8AQQD Preserve the focused control’s own keys and scroll only its nearest eligible region.
- R-XBPQ5 Keep focus in the question or permitted overlying controls.
- R-DAVT7 Refresh changed wording and its frozen value together without moving focus.
- R-TS3VJ Judge input against what reached the screen.
- R-CEG08 Use shared activation to prevent double handling.
- R-8XZ82 Preserve ordinary waiting-pane attention handling.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-WP6AH summary after “find there and would lose, and allow cancellation.” insert “Show each full session ID with the
  last known title and host name when available, even under a filter.” Detail after “The question identifies the
  sessions without quoting the user's input.” insert “Use the current listing first. A remembered title may predate a
  rename. Keep the ID even when both names are known.”
- R-H800G summary replace “state (exceptions in detail).” with “state (exceptions in detail, including labels for the
  exit warning).” Detail after “That status comes from its last listed row or, for a new session, from the create reply
  or host lookup that identified it.” insert “For the exit warning alone it may also keep the last known title and host
  display name for that full session key. Use them only where current information is missing. Neither label decides
  whether a message is at risk.” The existing following sentences cover pending launches, live precedence and reset.
- R-08DR0 summary after “and last-known status stay available.” insert “Show the delivery status of each recoverable
  interrupted or unconfirmed message. Offer read-only Copy for the text held locally in those messages and in unsent
  drafts.” Detail after “and age in exactly one band.” insert “Use the text still held for that session on this desktop.
  Distinguish an unsent draft and known non-delivery from uncertain delivery. Copy only the text. Never resend, fetch
  files or infer delivery from the outage. Leave out history alone and partial answers.”
- R-SD8RV Pin in desktop/CONTRACT.md implements_rules. Use the current same-entry host display name including its alias
  whenever available. Never use remembered labels to decide ownership.

### Concerns

Copy hands local text to the clipboard synchronously. No new asynchronous work.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

**You can copy unfinished messages while a host is offline.** Session unavailable shows the text Farhelm still has and
whether delivery is uncertain. Quit warnings identify filtered sessions by their last known name and host when
available.
