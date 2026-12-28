# Explain Stop and session permissions

## Request

- Explain why Stop refused, remove the reload advice and tell agents to ask the user about tabs before retrying. Explain
  at both grants that Always allow survives refusal and later attempts may close tabs without asking. From plan
  `agent-stop-card-live-tabs`.
- Explain exactly which permissions already cover session management on a host, including broader grants and exceptions.
  From plan `settings-switch-clicks`.

### Agreed scope

Today a refusal can tell the agent to reload a window it lacks. Say nothing stopped and why. Update agent instructions
to ask the user to check tabs before retrying. Agents can’t see them in their listing or judge what’s safe to interrupt.
Today the zero-tab promise can sound permanent. Explain beside both grants that it applies to this request only,
permission survives refusal and a later Stop can close tabs without asking. This wording alone cannot prevent a blind
retry. Today “Already covered” leaves the scope implicit. Say that running commands covers session management on that
host. Broader grants can reach other hosts and launch templates. Host changes and Codex resumes with an active or
uncertain goal still require approval. Permissions stay the same.

## Implementation outline and acceptance checks

Reuse the current refusal reason and grant descriptions. Cover the Stop request and both places offering persistent
permission, the agent's instructions and Settings. Separate this request's tab check from later permission. Test the
wording against effective permission combinations and refusal paths. Keep all authorization, protocol, structured
output, and destructive guards unchanged. Address only the overlapping Stop reload feedback in the same work.

Preserve existing contracts except for explicit changes needed for this request. Update each affected rule with its
implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Change guidance only. Limit the shared, audience-neutral refusal to the affected session. Include the unknown tab case.
Leave partial cleanup, lost replies and unread folders distinct. Put agent advice in the manual. Narrow the feedback
entry to its separate ended-agent concern if still open. Use the existing per-grant card notes, including when only the
broader grant appears. Describe a successfully saved grant, its scope and revocation, and distinguish already waiting
requests. Extend the existing Settings help. Retain confinement, wrappers and new environment caveats. Check both grants
and all switch combinations.

Keep the existing refusal guards and distinguish desktop retries from new agent requests. Do not retry the refused
request without its guard. Leave the separate ended-agent wording for its own review.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record
`plan/explain-stop-permissions` returned after claiming by `cargo xtask records path plan/explain-stop-permissions`.
Follow `plans/.agents/outside-files.md`, "Files outside the repository". Start fresh if absent. Otherwise read the
entire log, check the actual checkout, GitHub PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-explain-stop-permissions-watchdog.json` in the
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
open stack on resume. Stay on the step 6 base. Use `plan/explain-stop-permissions/<nn>-<short-name>` bookmarks.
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

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-MSEN9 Keep the answer bound to what the user saw.
- R-9BG71 Refuse before teardown if a displayed zero cannot be verified. Agent Stop status does not pin a run.
- R-2SRFP Keep consent facts current.
- R-7KJS4 Preserve the distinction between zero and permission to close all tabs when some were shown.
- R-T55JR Keep warnings about the programs and tabs affected.
- R-A4QZ1 Preserve the warning about background jobs after exit.
- R-CR7XB Keep desktop confirmation skips separate from agent grants.
- R-HXPNJ Preserve independent questions including goal approval.
- R-B6ZV0 Describe Stop as ending the main program and closing terminal tabs.
- R-94YRK Keep the desktop Stop question and tab count.
- R-PHXYW Keep partial tab cleanup notices distinct from refusal.
- R-Y0HXW Preserve the separate unconfirmed-launch refusal and remedies.
- R-6PA0Z Use program-neutral wording for sessions that may run shells.
- R-R6TZG Expose consent and warning text to assistive technology.
- R-R42A3 Avoid extending the fixed-note accessibility gap.
- R-4J7VJ Preserve hover explanations.
- R-NJES0 Keep labels, help and roles on controls.
- R-4VRJV Preserve the 700 ms pause on changed facts or answer placement.
- R-P3E9Z Keep long body text scrollable while answers stay fixed within the cap.
- R-83KZX Preserve whole-window fallback without clipping answers.
- R-G9KB0 Keep consent tied to the presented frame.
- R-0M53W Preserve the local manual and generated verb list.
- R-57JZH Keep explicit Stop targets.
- R-MQNF3 Preserve the escaped success line.
- R-RMDS0 Keep listing JSON at schema 8 with its current fields.
- R-ZZXEG Preserve taught commands, flags and parsed output.
- R-K9R36 Keep the manual clear that standing permission cannot authorize resuming an active or unknown goal.
- R-JB4S7 Keep container agents under the sandbox restrictions.
- R-B42JS Preserve refusal of agent YOLO and command launches on asking hosts.
- R-XJ5AA Never imply the agent can override YOLO consent.
- R-T2TN6 Verify GUI behavior without human intervention.
- R-VE9DD Use real text for any wrapping or clipping checks.
- R-1QASV Preserve identical shared Stop refusal wording for desktop and agent.
- R-6DFVM Retain escaped and capped refusal output.
- R-MBTTZ Do not claim nothing happened for lost or unusable replies.
- R-KC3RE Keep approval separate from the shared operation.
- R-0GZCQ Name the reason and a usable next step.
- R-98CDX Preserve the displayed-zero guard on every eligible affirmative answer and never retry unguarded.
- R-YART0 Refuse if the target connection changed.
- R-399SH Displayed zero guards tabs only on an agent Stop card.
- R-B2QVC Leave desktop Stop guards and cleanup outcomes intact.
- R-C5WEG Keep the correct program category in the heading.
- R-41NWD Keep both manual spellings local.
- R-B77ZX Derive the verb list from the CLI.
- R-RS4TZ Acting requests keep ordinary approval rules.
- R-M77NW Explain command coverage subject to direct-Allow exceptions.
- R-050NV Same-host authority covers eligible session actions only, including both clone endpoints.
- R-0HEFD Exclude templates, host changes, other hosts, links and direct-Allow cases from same-host coverage.
- R-2AJ7R Explain fleet and template reach.
- R-1CB8C Link permissions remain separate.
- R-532BN Each switch shows and changes its own stored value.
- R-YTKRE Keep the narrower switch editable while redundant.
- R-J5RH7 Explain scope and revocation before granting. A failed save grants nothing and other pending requests still
  wait.
- R-Q0PSB Identify the requesting host, local limits and revocation before the choice.
- R-M9ZA5 Offer the extra grant only on eligible cards.
- R-8W504 Failed own-host saves leave the request answerable.
- R-KVKSP Bind grants to the requesting installation.
- R-FBNMB A stored grant can outlive a request that expired.
- R-5V5T8 A standing grant skips only eligible cards.
- R-PSRNR Keep launch YOLO checks separate.
- R-M5KBT Host changes still require direct approval.
- R-PQBQ7 Active or unknown Codex (Farhelm) goals need separate approval.
- R-H87KX Agent-supplied prefixes need approval on guarded hosts.
- R-XBBYS Template writes retaining a prefix always require approval.
- R-53E06 Confinement limits either grant.
- R-4DZPF New environments always ask.
- R-EQS6E Keep managed-checkout replay separate from ordinary retries.
- R-ZGZWJ Keep extra explanation reachable with overflow indicated.
- R-6DGH0 Retain the answer pause and double-click protection.
- R-WSGMQ Keep waiting cards reachable over dialogs without blocking ordinary work.
- R-KJ5VF Keep shared controls consistent.
- R-R73TB Preserve error classifications across layers.
- R-S6GA7 A lost answer does not imply that nothing stopped.
- R-PKF9T Keep permission policy in the owning helm.
- R-KT45S A supervisor cannot authorize actions beyond its host.
- R-X4PSX Apply the tab guard separately to each bulk target.
- R-D5TWK Active or unknown Codex (Farhelm) goals require separate explicit consent for resume.
- R-JGQCF Refuse before acting when even a hidden tab might be open.
- R-2ABHP Leave the unconfirmed terminal-less launch refusal distinct.
- R-R9KTJ Preserve cleanup and incomplete tab-check notices after Stop.
- R-E1ZBH Keep the lifecycle claim through cleanup.
- R-06A3M Distinguish unknown tabs during folder recovery.
- R-46B1R A permitted Stop closes tabs after stopping the program.
- R-9FSRY The own-host grant needs an eligible card and live origin before approval.
- R-P5Y0N Use actual grant offers and leave direct-Allow cards alone.
- R-Q6BTW Keep own-host permission separate and reset on adoption.
- R-E3PN2 Keep the command permission per host and reset on adoption.
- R-RH764 The helm decides from the arriving connection.
- R-XC261 Keep origin rechecks after approval.
- R-CPAAY Preserve neutral fallback when target information is absent.
- R-W22M9 Preserve program category and fallback wording.
- R-P0J9P Confinement still applies before approval.
- R-Q6W9B Preserve separate goal and wrapper authorization.
- R-GYDYA Keep direct Allow for agent-supplied wrappers.
- R-V6QWK Report failure according to the request that failed.
- R-R1PFW Do not imply that agent discovery exposes the target's tabs.
- R-G5ZC9 Suspend follows only clean Stops.
- R-H0WDZ Scope refusal to the affected session in grouped results.
- R-8SEYK Keep refusal distinct from incomplete cleanup and failed Suspend.
- R-W9SPS Keep late desktop outcomes distinct from agent replies.
- R-4NHYT Never derive outcome from human wording.
- R-5939G Preserve the guards from the displayed desktop snapshot.
- R-ZJ8DX Keep full guidance in the on-demand manual.
- R-A2BX8 Keep commands and parsed output usable by older sessions.
- R-ZD671 Preserve all taught spellings and meanings.
- R-6TQQR Check the taught surface against running-session compatibility.
- R-0776A Allow old refusal prose from an older supervisor.
- R-JS9B1 Preserve same-protocol interoperability.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-SBZ3E CONTRACT/destructive-consent.md summary replace “the next attempt asks afresh from the current state (or skips
  again while Skip session confirmations is on).” with “the next desktop attempt applies the ordinary confirmation rules
  to the current state, including the limits on Skip session confirmations (R-CR7XB). A saved Always allow survives an
  agent Stop refusal. A later Stop covered by that permission can close tabs without asking (R-1K60C).” Detail replace
  “The next attempt asks again from the current state, skipping its question again if the setting remains on.” with “The
  next desktop attempt applies the ordinary confirmation rules to the current state, including the limits on Skip
  session confirmations (R-CR7XB). For an agent Stop, the zero-tab check applies to that request alone. Either Always
  allow permission, once saved, survives a refusal. A new Stop covered by it can close tabs without asking (R-050NV,
  R-M77NW, R-1K60C).” No history edit.
- R-1K60C, CONTRACT/agent-cli-core.md. After summary “any tab is open at the check.” and detail “still match (R-YART0).”
  append “Explain beside each Always allow offer on a Stop card that the zero-tab check covers only this request. A
  saved permission survives a refused Stop and a later Stop can close tabs without asking.” R-98CDX, R-J5RH7, R-M9ZA5,
  R-5V5T8, R-9BG71. This keeps both existing grant explanations intact and only qualifies Stop.
- R-TFNEP, CONTRACT/agent-cli-core.md. After summary “the no-helm remedy, waits and refusals.” and detail “and what each
  refusal means.” append “After a refusal on the zero-tab check, tell the agent to ask the user to check the session's
  tabs before retrying. The agent's listing doesn't show them.” R-1K60C and the requested manual change. Shared
  supervisor error should identify the tab mismatch, say nothing in that session was stopped and advise checking the
  tabs, without suggesting reload.
- R-4WE27, CONTRACT/agent-cli-approvals.md. Replace summary “with help on what it covers.” with “with help explaining
  the covered actions, which requests still ask and how the commands switch already covers those actions when on.”
  Detail unchanged. Existing detail “Its help explains the covered session actions, the requests that still ask, and
  that the fleet-wide permission already covers these actions.” determines the repair. A help line naming only session
  management passes the old summary while omitting exceptions and overlap.
- R-MPB3Y, CONTRACT/agent-cli-approvals.md. Replace summary “Other retries are new requests that ask again” with “Other
  retries are new requests under the ordinary approval rules (R-RS4TZ)” and heading “Other retries ask again” with
  “Other retries follow ordinary approval rules”. Leave keyed replay text intact. R-050NV, R-M77NW and R-5V5T8 already
  waive the question for covered requests. Even if read narrowly for keyed creates, a fleet command grant can waive the
  ordinary card. No change to when the helm asks.

### Concerns

Only explanations change. Existing card and Settings save guards remain in force.

No supervisor message format or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site
changes (R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or
older checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows,
trust decisions, destructive actions or harness or provider branches. Agent-facing guidance and refusal prose change
under CONTRACT/agent-cli-core.md and CONTRACT/agent-cli-approvals.md. Keep the same command surface and structured
results. Older supervisors may still send the old text.

## Release note

No release note needed.
