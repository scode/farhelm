# Keep permission requests complete and answers deliberate

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/permission-request-integrity` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Keep the full action through reconnects and make sure a key or click answers exactly what was shown.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Distinguish commands that share a label

`trailing-carried-tool-identity.md` · Implementation and regression coverage

When a direct agent keeps commands running across prompts, one command’s details or completion can appear under another,
including while you approve it. Confirmed for accepted agent input. The supervisor gives some IDs substitute names that
ordinary IDs can also use. It tracks one open call per name and the desktop picks the newest match. Ordinary vendor
incidence is unknown.

Keep separate identities for the commands even when their displayed labels match.

**Acceptance criteria**

Give distinct calls separate identities through updates, answers, cancellation and recovery. Test that carried commands
retain their own details and endings under R-N40W8 and R-S4ME6.

**Approach**

Disambiguate overlapping tool IDs by call instance through the existing call lifecycle. Use a disjoint bounded identity
for tool references, preserving old references on adoption. Keep this independent of visible labels.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Start with `crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/direct-agents.md`.

### PR 02 — Keep the complete action visible before Allow

`trailing-direct-agent-ask-bar-truncation-and-update-loss.md` · Implementation and regression coverage

When a direct agent asks to run a command or edit a file, the approval can cut off the change, omit paths or show an
earlier diff, even across turns. Confirmed. The supervisor cuts titles at 1 KiB and single diffs at 16 KiB per side. It
skips revised details for open calls and paths without content. Reconnect can trim the only copy. Vendor use of rawInput
alone is unknown.

Keep the complete request through reconnects. If it’s too large, cancel it and explain why.

**Acceptance criteria**

Keep exact details with each request through reconnect. Cancel with a warning when they cannot fit R-2G0T3, so approval
never relies on partial history.

**Approach**

Keep the latest complete action on the live permission request, including file changes. Reuse bounded snapshots for
reconnect and reject oversize requests visibly. One pending request owns one complete action through updates, recovery
and display. Fit requests to the existing count and aggregate encoded-byte bounds. A partial history row cannot
authorize a request. Use only defined agent fields.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Merge supplied changes with the current call before clipping. Distinguish omitted fields from replacements. Preserve
paths without content. Keep the existing cancellation warning for the encoded pending set, independent of individual
history limits.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Allow this change?
notes.txt
− Draft
+ Approved

[ Deny ]     [ Allow once ]
```

Start with `crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/direct-agents.md`,
`crates/farhelm-proto/src/direct_agent.rs`, `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
`crates/farhelm-supervisor/src/direct_agent/transcript.rs`.

Reuse the work from PR 01.

### PR 03 — Send an attachment without granting permission

`trailing-direct-agent-attachment-enter-approves-ask.md` · Implementation and regression coverage

With a direct agent waiting for permission, press Enter to send an attached file without text. After 400 ms this picks
the highlighted answer instead. Typing a shortcut letter can answer too. Confirmed. Enter, plain shortcuts, arrow
selection and key hints check text alone. R-1S9PD makes finished uploads part of the draft. R-N40W8 and R-P8XKC leave
“empty editor” ambiguous here.

Treat an attached file as a draft. Keep the explicit keyboard shortcut for answering.

**Acceptance criteria**

Count completed attachments as a draft in R-N40W8 and R-P8XKC and all four checks. Test queuing and retain Alt+digit for
deliberate answers.

**Approach**

Share the existing draft predicate across hints and answer keys.

Keep the attachment, fresh-press and timing changes additive as they land. Reconcile the session and keyboard shortcut
guides with the change this PR actually makes.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/direct-agents.md`, `CONTRACT/attachments.md`.

### PR 04 — Require a new keypress to grant permission

`trailing-direct-agent-held-key-approves-ask.md` · Implementation and regression coverage

When filtering a direct agent’s models, click a choice while still holding “a”. The next repeat can select Allow always
on a waiting question. Confirmed on the Wayland input path. The click clears text and leaves focus in the editor. After
400 ms the shortcut handler accepts repeats. Ordinary letters typed during the delay usually block plain shortcuts by
creating a draft. R-9K1CK covers Enter only.

Ignore repeated keys for permission choices. Require a new press.

**Acceptance criteria**

Require fresh presses in R-N40W8 and R-K1HWE. Test letters, digits and Alt+digits across a click while preserving normal
typing repeats.

**Approach**

Filter repeats at the permission shortcut handler. Keep the attachment rule when tightening keyboard handling.

Keep the attachment, fresh-press and timing changes additive as they land. Reconcile the session and keyboard shortcut
guides with the change this PR actually makes.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/direct-agents.md`,
`CONTRACT/helm-connection.md`, `crates/gui/farhelm-gui/src/actions.rs`.

Reuse the work from PR 03.

### PR 05 — Tie shortcuts to the question on screen

`trailing-direct-agent-ask-bar-stale-rendered-ask.md` · Implementation and regression coverage

After a direct agent reconnects, a rejection shortcut can approve a different request. A changed command or diff can
also stay immediately answerable. Confirmed. Recovery after lost output can reuse a request number. The bar redraws
current buttons and details but keeps the old shortcuts and timer by number alone. Existing R-N40W8 tests never reorder
choices. Live duplicate numbers from a normal supervisor are unverified.

Update shortcuts with the displayed choices. Restart the safety delay when the action or answers change.

**Acceptance criteria**

Tie keys and clicks to the same displayed request and connection. Specify in R-N40W8 and R-K1HWE when changes restart
the 400 ms delay. Test replacement, reordered options, duplicates and changed details.

**Approach**

Validate the answer against the presented permission and connection, reusing the current delay and rebuilding shortcuts
only when needed. Compare complete permission data. Bind both answer paths to its displayed identity. Preserve the
attachment and fresh-press requirements.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Keep the attachment, fresh-press and timing changes additive as they land. Reconcile the session and keyboard shortcut
guides with the change this PR actually makes.

An unchanged redraw or unrelated output must not reset the guard.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/global.md`, `CONTRACT/direct-agents.md`,
`CONTRACT/helm-connection.md`, `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`,
`crates/gui/farhelm-gui/src/direct_agent/tests.rs`, `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`,
`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `crates/agent-host/CONTRACT.md`.

Reuse the work from PR 02 and PR 04.

### PR 06 — Read commands that span multiple lines

`trailing-direct-agent-multiline-tool-title-truncated.md` · Implementation and regression coverage

A direct agent can put a command in a tool title and ask permission without repeating it. Opening the tool still leaves
the rest of the command hidden. Confirmed. The header takes one line, the drawer and approval details omit the title,
and a missing request title gets generic text. The header test checks only line one.

Make the full command readable before approval, including all lines.

**Acceptance criteria**

Include remaining title lines in the drawer under R-F20D9’s 12-line limit and count. Show the entire command in the
scrollable approval, even with a separate summary.

**Approach**

Use the existing clipped drawer plus full approval view for subsequent lines. Read approval text from the same full
request. Only the history drawer may clip it.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Run command   ▾
  printf 'first line'
  printf 'second line'

[ Deny ]     [ Allow once ]
```

Start with `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`.

Reuse the work from PR 02.

### PR 07 — Keep the action visible during long conversations

`trailing-direct-agent-trim-evicts-pending-ask-tool.md` · Implementation and regression coverage

While a direct agent waits for permission, more output can remove the command, path or diff before the question first
appears or while you read it. Confirmed. The desktop drops old rows past 8,192 items or 2 MiB under R-9AFFA. It keeps
the request but looks up details in those rows on each draw. The buttons stay active.

Keep the relevant details until the question is answered, even if earlier messages are gone.

**Acceptance criteria**

Keep an independent copy with each pending request before first draw, release it on resolution and test both limits.
Preserve history trimming without changing what you can approve.

**Approach**

Retain the pending action independently of trimmed history using the request detail path. Use the same pending request
as the source of the displayed action. Do not create a second store. If retention already follows, prove it at both
limits in this item's PR.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Start with `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`.

Reuse the work from PR 02.

### PR 08 — Restore complete permission details

`trailing-checkpoint-permission-details.md` · Implementation and regression coverage

After a supervisor restart a direct agent can still ask for permission, but its saved command or diff may disappear or
revert to an earlier version. Confirmed. Many paths can put a tool event above 128 KiB while it fits the 1 MiB stream.
Saving shrinks only body text. Recovery silently skips the readable event, contrary to R-PS4ZX and R-HADPJ.

Save approval details in a form Farhelm can restore. If an older save lacks them, don’t allow a blind approval.

**Acceptance criteria**

Enforce encoded event limits before saving and preserve exact approval details separately. Check large starts and
updates across recovery, including older checkpoints under R-AE47K.

**Approach**

Check encoded event size when checkpointing. Keep pending approval information lossless even when history must shrink.
Share the pending request representation. Independently enforce encoded history limits. A legacy request missing details
must not allow blind approval.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Check the whole encoded history event, locations included. An ambiguous old permission must not invalidate an otherwise
readable checkpoint.

Start with `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/direct-agents.md`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs`.

Reuse the work from PR 02.

### PR 09 — Keep old commands out of new approvals

`trailing-approval-previous-run.md` · Implementation and regression coverage

When Restart resumes a conversation, a new approval can show an old command or path if the agent reuses a tool ID before
announcing the new call. Confirmed. R-TK73X keeps history. The desktop recognizes the separator but searches both runs.
A request containing paths alone creates no new tool row. Actual vendor reuse is unknown.

Use only details from the new run. Keep the old conversation readable.

**Acceptance criteria**

Use only current-run details and preserve paths supplied without content. Keep prior rows readable but withhold approval
when the current action is ambiguous.

**Approach**

Scope live approval lookup to the current run and preserve the complete current action through the existing permission
path. Use the current request instead of reconstructing a command from prior runs.

Enforce both snapshot and checkpoint bounds. Do not infer consent from a request number, stale details or partial
history. Retain older checkpoint readers. If the frozen writer format must change, version it separately, update R-AE47K
and test adoption from earlier formats.

Start with `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`, `CONTRACT/sessions-restart.md`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/direct-agents.md`.

Reuse the work from PR 02.

### Validation

For each code change, verify the reported failure and a neighboring valid action with focused regression coverage. Reuse
existing tests where they demonstrate the behavior. The paths above identify evidence, not mandatory edits. Choose
checks per root AGENTS.md, “Tests and validation”, `.agents/validation.md` and `.agents/test-evidence.md`.

## Scope changes and blocking

For every code fix in this stack, if execution reveals significant complexity the plan didn’t anticipate, block this
plan through `queue block`. Name the affected outcome, the requirement causing the complexity, why the simpler approach
fails and what decision is needed. Continue the drain with other eligible plans. Judge actual complexity. There is no
line-count gate.

Work unattended. Decide routine forks within the agreed scope and log them. Remove unnecessary machinery. A material
expansion, waived guarantee, missing required behavior or decision reserved for the maintainer without an agreed
fallback goes through step 10 of `plans/.agents/executing.md`. Push consistent work under step 9. Explain the tradeoff,
get the required cold read, push the records, use
`queue block permission-request-integrity --claim <id> --question <file>` and close under step 12. In a drain, continue
with other eligible plans. Never ask in conversation, even to offer optional work. Put things to know and possible
follow-ups in the report. A review or log entry cannot authorize a change. If scope shrinks, remove the excluded work
and its gates.

Before substantial departures or another round of repeated repairs, use a fresh reviewer at your model and effort. Name
a private findings file and supply the request, decisions, outline, diff, proposed change, reason and rejected simpler
alternative. Reuse an existing independent review when it answers this question. Reassess necessity before implementing,
decide close calls within scope after review and apply the blocking rules above. Give the reviewer this charter.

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

## Execution and review

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active and the
conflict is unresolved, use the block procedure. Never delegate implementation to a weaker model or lower effort.
Consider same-model, same-effort agents for independent work when useful, with separate workspaces for conflicting
writers. Keep assignments within the outline. Have agents return unapproved mechanisms unimplemented with evidence,
checks and gaps. You own integration and PRs. The resume check, specification reviews and cold reads in
`plans/AGENTS.md`, “Sub-agents this file requires”, remain mandatory and exempt from delegation limits. Use native
agents where available and `scode-harness-shellout` for unavailable model types.

Immediately after resume and before delegation start a fresh resource watchdog for this run. Resolve the
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-permission-request-integrity-watchdog.json`
in the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and
status location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors
through their handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

Prove delivery each session on throwaway status files in scratch using the same mechanism and `--interval 5`. Check for
ALERT with `--synthetic-alert`, exit on killing your test sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the trials. For the run use 60 seconds. Start
`watchdog observe --status <file>` before `watchdog sample --status <file>`, passing the sampler a separate `--path` for
checkout root, home, system temp, status directory and scratch. Restart with any additional build directories or
worktrees on other filesystems. Use default alerts for disk below 5 GiB (a quarter on disks smaller than 20 GiB) or
below both 10% and 20 GiB, and memory including cgroups below both 10% and 4 GiB. Expect one alert, another for each
further quarter lost and one on recovery.

In Claude Code use paired 30-minute Monitors. Treat output as notifications, rearm both on expiry or restart, observer
first, and check. An exit is a failure. In interactive Codex use separate `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on the observer. Callbacks arrive at turn ends. Acknowledge observer exit 10 and rearm. On STALE also
stop your sampler by its wake-on-exit handle, inspect its output for missed alerts and restart. Check after arming.
Without working delivery, including noninteractive Codex, log the limitation and use a background sampler with explicit
checks. Never poll on a timer or rely on exit to relay intermediate events.

Run `watchdog check --status <file>` before launches and at natural boundaries including handoffs and after rearming. On
ALERT, WORSE or shortage pause launches, reclaim owned finished workspaces and caches, wait for or halt the responsible
owned work, and resume only on a passing check. Recheck RECOVERED and FRESH. On STALE, ERROR, monitor exit, missing Deno
or failed check pause launches until restored and checked. Stop a hung sampler before replacing it. Log unresolved
shortages or repeated startup or source failures as blockers, defer further retries to the next boundary and use the
executor's inability-to-continue procedure as applicable. Stop your own monitors by their recorded handles on close.

Use `jjstack` for one linear stack on `main@origin`, resuming only this plan’s own open work under step 6. Give each
outcome one commit and one draft PR. Use `plan/permission-request-integrity/<nn>-<short-name>` with the two-digit number
below and base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume.
Follow root AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note.
In each outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final
Execution, change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans
directory, mark ready or merge. Before each push verify the claim and push records under step 9.

Require Opus 5.5 at high effort for each PR’s independent review. Start the reviewer with no prior context. Give the
reviewer the checkout root, commit range or bookmark, goal and criteria, a private findings file and this charter.
Review correctness, bugs, missed cases, broken invariants, compliance with acceptance criteria, design fit,
simplifications and idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write
only findings and touch no version-control state. Address findings before moving to the next PR. The goal is met when
all drafts are open, every PR has passed review and validation, and the stack delivers all outcomes and satisfies the
latest Decisions. Include the outcome-to-PR mapping in the report. Delivery and close follow under steps 11 and 12.

## Spec compliance

Run `scripts/spec-for` for actual paths and affected parts and read all required material. Run the independent review in
`.agents/spec-compliance-review.md` before each PR’s first push carrying a spec edit and on the whole stack before
delivery under steps 8 and 11. Fix findings and repeat as required. Never deliver on incomplete coverage. Block on any
unlisted change needing approval, quoting the current and proposed rule.

### Must honor

Numbers refer to the PRs above. Apply each requirement to its listed steps, including amendments made earlier in this
stack.

- 01, 02, 05, 06, 07, 08, 09 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent
  unauthorized execution or secret delivery.
- 01, 02, 06, 08, 09 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 01, 02, 08, 09 · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss
  leave the session intact.
- 01, 09 · R-CD77R — Bind session-specific state to its own entry and session.
- 01, 02, 03, 04, 05, 07, 08, 09 · R-E7RV8 — Direct-agent Waiting follows an actual outstanding protocol question.
- 01, 02, 03, 04, 05, 07, 08, 09 · R-5TEBF — Keep protocol waiting evidence exact.
- 01, 03, 04, 05, 08, 09 · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session.
  Mode and setting changes alone do not clear blocked.
- 01, 03, 04, 05, 06, 07, 08, 09 · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent
  surface.
- 01, 02, 06, 07, 08 · R-569FE — Protect against ordinary mistakes and keep the remote trust boundary intact.
- 01, 02, 05, 08, 09 · R-JS9B1 — Peers on the same protocol must interoperate. Gate incompatible wire changes by
  version.
- 01, 02, 05, 08, 09 · R-HECB1 — After a protocol bump, require an update for older supervisors.
- 01, 02, 05, 08, 09 · R-7H7DZ — Explain any incompatibility at connection clearly.
- 01, 02, 05, 08, 09 · R-5V0X2 — Do not decode or shim other supervisor protocol versions, including in tests.
- 01, 02, 05, 08, 09 · R-8F135 — Keep helm and supervisor data exchange in the proto seam.
- 01, 02, 05, 08, 09 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 01, 02, 08, 09 · R-5519D — A supervisor restart must leave running sessions intact.
- 01, 02, 08, 09 · R-4EKRW — Reattach intact sessions when the supervisor returns.
- 01, 02, 08 · R-7J8AC — Do not lose ordinary persisted data as a side effect of a compatibility change.
- 01, 02, 05, 07, 08, 09 · R-4DZA6 — Keep relay messages whole, unchanged, at most 1 MiB outbound and 64 KiB inbound.
  Helm does not inspect content.
- 01, 02, 08, 09 · R-9Z1BY — Preserve helm-owned stream flow control.
- 01, 02, 08, 09 · R-G31KT — Retain events across pauses or recover through reattachment and snapshot when backlog is
  exceeded.
- 01, 09 · R-TK73X — Carry the previous transcript with a separator or use the agent's own replay instead.
- 01 · R-0GZCQ — Surface actionable failures and keep failed dialogs from appearing successful. Preserve explicit
  best-effort exceptions, including local cleanup logging.
- 01, 02, 08, 09 · R-CR9TC — Keep vendor choices in the adapter, protocol decisions in the driver and host lifecycle in
  the runtime.
- 01, 02, 05, 07, 08, 09 · R-AE47K — Read and adopt all older checkpoint formats. A frozen body change needs a new
  number and permanent golden fixtures beside the old ones.
- 01, 02, 08, 09 · R-HADPJ — An unreadable checkpoint leaves the host untouched. An unreadable event yields a notice
  without losing the other events.
- 01, 02, 08, 09 · R-FTVTY — Keep runtime and driver fields frozen and strict. Read embedded stream content tolerantly
  where specified.
- 01, 02, 06, 07, 08, 09 · R-PS4ZX — Fit a 12 MiB checkpoint in the 16 MiB slot. Bound all producers of pending input by
  count and bytes, preserving held-prompt and reply room. Shed bounded history first.
- 01, 02, 03, 05, 07, 08, 09 · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted
  bytes. Warn for each missing input and never replay a discard on a guess.
- 01, 03, 04, 05, 06, 07, 09 · R-2G0T3 — Answer the displayed option only. Preserve whole pending asks across recovery
  within eight requests and 256 KiB encoded. Withdraw on gaps with notice, retaining the first whole post-gap line.
- 01, 03, 05, 07, 08 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep
  counts, preserve later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- 01, 02, 05, 06, 07, 08, 09 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on
  replacement. Never trim pending asks or held prompts to fit a snapshot.
- 01, 02, 03, 04, 05, 07, 08, 09 · R-HCKBW — Hold attachment ownership through input. Cancel acts once per current turn,
  safely doing nothing if none is open.
- 01, 02, 03, 09 · R-S4ME6 — Release held prompts in order only when eligible. Respect permission, cancel and clear
  holds. Preserve running tools across a mid-turn prompt and ignore the old answer.
- 01, 02, 08, 09 · R-QNCX4 — Maintain checkpoint order, immediate input checkpoint requests and existing cadence. Keep
  encoding off async workers.
- 01, 02, 05, 07, 08, 09 · R-05KGH — Take snapshot and receiver together. Re-adoption or transcript replacement ends old
  receivers, including the required clear and discard cases.
- All · R-R6TZG — Expose all consent, warning and status text to assistive technology.
- 01, 02, 05, 06, 07, 08, 09 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY
  output.
- 01, 02, 05, 06, 07, 08, 09 · R-BHA03 — Use the shared host-text rendering and direction isolation, including
  accessible names and links.
- 01, 02, 06, 07, 08, 09 · R-7KPFS — Keep decoded host values typed as HostText.
- 01, 02, 06, 07, 08, 09 · R-N9C6S — Compose host values with app wording through HostSentence.
- 01, 02, 06, 07, 08, 09 · R-N40W8 — Show each pending request's exact complete action and bind the answer to the
  displayed option.
- 01, 02, 05, 06, 07, 08, 09 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and
  accessible text.
- 01, 06, 07, 08, 09 · R-0HQSX — Keep the transcript after exit, Stop or protocol failure and replace the prompt editor
  with status.
- 01, 08, 09 · R-RRTQ6 — A supervisor restart does not interrupt a live turn.
- 01, 02, 06, 07, 08, 09 · R-VVYHG — Keep the transcript bounded in memory and show gaps.
- 01, 06, 07, 09 · R-P2FZ3 — Keep transcript operations local and preserve each user-controlled fold.
- 01, 02, 03, 04, 05, 06, 07, 09 · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time
  and host text.
- 01, 02, 03, 04, 05, 06, 07, 09 · R-T2TN6 — Verify GUI behavior without manual interaction.
- 01, 02, 03, 04, 05, 06, 07, 09 · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 02, 05, 07, 09 · R-SAMRN — Key repeated elements by component and domain identity.
- 01, 02, 05, 08, 09 · R-BHMV9 — Treat new relied-on supervisor behavior and fields as incompatible even if an older
  decoder would ignore them.
- 01, 02, 05, 08, 09 · R-62WE3 — Once shipped, a protocol version takes only harmless additive changes.
- 01, 02, 05, 08, 09 · R-GHG95 — An additive field must have a harmless decode default and be safe to ignore.
- 01, 02, 05, 08, 09 · R-AF6SM — Refuse incompatible supervisor protocols at handshake before transfer. Build skew alone
  is allowed.
- All · R-CGZ9J — A pending protocol permission request means Waiting until answered or withdrawn.
- 01, 03 · R-7SXR6 — Mid-turn prompts wait for permission answers. Commands carry across turns and cancel with the turn.
- 01, 02, 08, 09 · R-D5JYH — Preserve all shipped agent-host wire, journal and process guarantees and golden fixtures.
  Use the existing host.
- 01, 08 · R-G7KCV — A bounded host journal may trim unread output. Recognize gaps and preserve accepted checkpoints.
- 01, 02, 08 · R-7ZG3F — A checkpoint is committed only on acceptance and identified by its sequence, even at repeated
  offsets.
- 01, 02, 08 · R-00SKY — Adopt by Info then Read at checkpoint offset, processing retained output and any gap.
- 01, 02, 08 · R-44FSA — Stay within the host's fixed ceilings including the 16 MiB checkpoint and 1 MiB Input bounds.
- 01, 02, 08 · R-1RGP7 — Do not drop agent output to relieve backpressure. Preserve attachment pause and recovery
  semantics.
- 01, 02, 03, 05, 07, 08, 09 · R-MG4R6 — Keep stream fields vendor-neutral, phase distinct from activity and the Restart
  separator unchanged.
- 01, 02, 05, 08, 09 · R-W3HK1 — Use one tagged JSON object per data frame, retaining versioned decode semantics.
- 01, 03, 05, 07, 08, 09 · R-6A50T — Begin each attach with one bounded snapshot. Keep phase, pending permissions, held
  prompts, prompt and turn adjacency, and load-replay distinctions.
- 01, 02, 05, 08, 09 · R-77XBE — Bound IDs, labels and lists before use and reject malformed direct-stream messages.
- 01, 02, 03, 05, 06, 07, 08, 09 · R-7KWMV — Keep output at most 1 MiB, input 64 KiB and each encoded prompt 60 KiB at
  both ends.
- 01, 02, 05, 08, 09 · R-BXCXR — Preserve exhaustive variant coverage, samples and pinned round trips for changed stream
  shapes.
- 01, 02, 05, 08, 09 · R-48NJ4 — Enforce a single initial snapshot, retaining existing protocol-fault handling.
- All · R-67S0N — Escape agent values in all visible and accessible text. Insert only escaped command and choice names
  into the editor.
- 01, 02, 03, 06, 07, 08, 09 · R-F20D9 — Keep drawer bodies capped at 12 lines with the hidden count. Preserve queue
  states and separate discard, delivery and upload notices.
- 01, 02, 03, 05, 06, 07, 08, 09 · R-7Q1B1 — Let keyboard users scroll the full permission title and details with
  answers in place. Keep transcript and editor navigation.
- 01, 02, 06, 07, 08, 09 · R-9AFFA — Retain the transcript's 8192-item and 2 MiB budgets and invalidate changed row and
  link caches.
- 01, 06, 07, 09 · R-W4Y0S — Preserve per-call fold choices through updates and snapshot rebuilds.
- 01, 03, 06, 07, 08, 09 · R-K1HWE — Use the existing permission listener and editor hooks, guard with the executor
  clock and check composition before acting.
- 01, 08 · R-GQR9N — Keep one UI. Losing the client cannot end a session.
- 01, 02, 05, 06, 07, 08, 09 · R-3K9DF — Use plain stretches for actions, raw values for identity and escaped text for
  display.
- 01, 02, 05, 06, 07, 08, 09 · R-V21EK — Isolate each host value from adjacent words.
- 01, 02, 08 · R-2EFTN — Respect host-lifetime input positions and ordering across connections.
- 01, 05, 07, 09 · R-GB1W8 — Warn once on unhandled updates and refuse unsupported requests within the existing bounds.
- 01, 02, 05, 08, 09 · R-KT45S — Remote data alone authorizes no effects outside that supervisor's host.
- 02, 05, 08, 09 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the
  narrow local log-only exception.
- 02, 08 · R-GB1W8 — Skip malformed protocol output with bounded notices, refuse unknown requests, and keep the
  overlong-ID exceptions.
- 02, 05, 07 · R-GF2M4 — Unsolicited requests or notices never take focus or open over the user's work.
- 02, 06, 07, 08, 09 · R-W4PPP — Preserve keyboard scrolling of long permission details, warnings and menu choices.
- 02, 06, 07, 08, 09 · R-A06TZ — Give scrollable nonfocusable content a named keyboard stop.
- 02, 06, 07, 08, 09 · R-KNSJK — Use the shared named scroll stop for permission details.
- 02, 06, 07, 08, 09 · R-2ZY9Q — Keep permission details keyboard-scrollable on both platforms.
- 02, 06 · R-VE9DD — Use real text layout when testing clipping, wrapping, truncation or grid geometry.
- 02, 03, 08 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty
  exception and name the first unsent prompt on failure.
- 02 · R-B9WN9 — Keep the structured editor and protocol behavior confined to direct agents.
- 02 · R-A6JEC — Apply the required settings before work, keep the named conversation exact and preserve
  capability-based restart offers.
- 02, 05, 07 · R-7SXR6 — Antigravity ACP takes mid-turn prompts except during a pending ask and keeps carried calls
  until they end or are cancelled.
- 03, 04, 05 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- 03, 04, 05, 09 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never
  waives specific remote-host safeguards.
- 03, 04 · R-BN9KY — Treat remote and agent text as untrusted. Preserve redaction, user authority and protection of
  local and other-host secrets.
- 03, 04, 05 · R-8XZ82 — Preserve session-specific attention evidence and the existing active-window rules.
- 03, 04, 05 · R-E29QB — Keep direct prompt editor behavior separate from raw terminals and shell tabs.
- 03, 04, 05 · R-KAMR0 — Direct prompt, answer, cancel and clear count as attention. Draft changes and mode changes
  alone do not.
- 03, 04, 05 · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named
  exceptions.
- 03, 04, 05 · R-YT23K — Enforce named guards even against early input.
- 03, 04, 05 · R-Y35VV — Keep editor keys with the surface apart from the defined ask and slash-menu handling.
- 03 · R-ATSYP — Keep prompt order, startup waiting, the harness-specific mid-turn rule and the existing clear and
  uncertain-send boundaries.
- 03 · R-PGWZB — A completed upload is a removable chip carried by its intended prompt.
- 03 · R-FSQB0 — Allow typing while uploading. Add the chip when upload succeeds.
- 03 · R-EDBS2 — Never lose a failed upload silently.
- 03, 04, 05 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 03, 04, 05 · R-9CBSD — Test focus-listener reactions in an activated in-process window.
- 03 · R-48XTJ — Use the mapped exhaustive harness and provider decisions. Keep shared behavior independent of named
  harnesses.
- 03, 05 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its
  initiating control.
- 03, 04, 05 · R-8GH0R — Retain a single drawn focus target after each test step under the existing modal rules.
- 03, 04, 05 · R-AMSNJ — Read permission keys through the listener with composition guards. Never bind bare printable
  keys in a text field.
- 03 · R-MQ6EB — Carry at most 32 absolute host paths, each at most 4096 bytes without controls.
- 03, 05 · R-89Q4W — Keep FIFO sending gated by a live usable attachment, agent readiness, pending asks, held sends,
  turn eligibility and one outstanding prompt.
- 03 · R-DBDAA — Preserve menu and selection priority, deliberate early interruption, and at most one startup interrupt
  on the next qualifying event.
- 03 · R-1S9PD — Count uploads and chips once, send only completed chip paths and leave outstanding uploads for the next
  draft. Keep failures visible.
- 03 · R-F8PMQ — Keep drafts and chips per UI session and session key. Browsing history leaves the underlying draft
  intact.
- 03, 04, 05, 06 · R-NJES0 — Keep controls labelled, with roles and hover help.
- 03 · R-TS3VJ — Presentation must have happened for the snapshot used to admit a press.
- 03 · R-2TZ5M — Live state can veto a shown action but cannot supply a different one.
- 03, 04 · R-5NHH8 — Preserve ordinary early input exceptions outside the named guards.
- 03 · R-BHA03 — Use escaped, direction-isolated host text, including accessible names.
- 03, 04, 05 · R-DBRVK — Preserve template number chords and held-key behavior.
- 03, 05 · R-17VXP — Keep the repeat-filtering declaration central for shortcut actions.
- 03, 04, 05 · R-R94TA — Consume ignored repeats without passing them to another action.
- 03, 04, 05 · R-BKMZE — Equivalent buttons and keys share the same action.
- 04 · R-9K1CK — Held or composing Enter cannot confirm a dialog or answer a newly shown question.
- 04, 05 · R-CEG08 — Do not let a synthetic click answer again after a key.
- 04, 05 · R-8MRC4 — GUI work uses GPUI's executor and shared time without new threads or clock reads.
- 04 · R-TJPYT — Keep the existing cross-focus repeat guard independent of same-focus shortcut checks.
- 04 · R-17VXP — Keep repeat-ignoring bound actions in the one actions list and unbound editor checks in their
  listeners.
- 04, 05 · R-P8XKC — Keep Enter's context-dependent behavior and Shift+Enter line breaks. Preserve literal prompts and
  the dedicated choice protections.
- 04 · R-650Q4 — Checkpoint input positions before sending. Replay only input the host never accepted and warn per lost
  input.
- 04 · R-F20D9 — Keep tool drawer and queue status semantics, discard counts and separate delivery and upload warnings.
- 05 · R-QRXHP — Reconnect overlap must preserve distinct per-connection state and authority.
- 05 · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve specific
  protections.
- 05 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user saw an
  action.
- 05 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 05 · R-GTBE3 — Keep one independently reconnecting stream per direct-agent surface.
- 05 · R-PFA82 — Bind callbacks, workers and transient state to one UI session. Reset drops them before the new
  snapshot.
- 05 · R-CZFGC — Keep one stream per surface and shared session tunnels. An inert surface sends nothing.
- 05, 07, 09 · R-1RGP7 — Use pause and resume, never shed agent events to fit.
- 05 · R-7KPFS — Keep raw host text typed from decode onward.
- 05 · R-F20D9 — Preserve drawer limits, distinct pending and warning states, readiness and closed-surface behavior.
- 05 · R-A70GF — Never auto-resend. Settle one outstanding send from the snapshot and preserve recovery notices.
- 05 · R-PS4ZX — Keep checkpoint headroom and count and encoded-byte limits. Shed transcript history before pending
  input.
- 05, 06, 07 · R-G31KT — Retain pause and resume or require a fresh snapshot when a viewer falls too far behind.
- 05, 06 · R-S4ME6 — Carried calls stay live across mid-turn prompts. Hold prompts during permission or after cancel.
- 05, 07 · R-48XTJ — Put ACP behavior in its harness and protocol seam. Keep common code exhaustive.
- 05 · R-N9C6S — Use host sentences to combine the app's words with supplied text.
- 06, 07, 09 · R-Q76YA — Preserve follow mode, reader position and the new-line count across folds, trims and
  reconnects.
- 06 · R-AE47K — Read every previous checkpoint version and test adoption of permanent golden blobs. Add fixtures beside
  the originals for a new format.
- 06, 07 · R-77XBE — Check identifiers and bounds at decode. Do not trust persisted display strings.
- 06 · R-MG4R6 — Keep events protocol-neutral and preserve the fixed Restart separator.
- 06 · R-6A50T — Preserve the snapshot and live phase ordering and prompt-turn adjacency.
- 06 · R-4DZA6 — Keep relay frames intact and within attachment limits.
- 06 · R-1RGP7 — Use existing stream backpressure. Never silently discard agent events.
- 06 · R-HCKBW — Check ownership through input delivery. Cancel at most once on the turn open when handled.
- 07, 08 · R-S4ME6 — Preserve mid-turn carry and holds on permission or cancellation.
- 07 · R-A2BX8 — New supervisors must continue to accept everything handed to running sessions.
- 07 · R-BHMV9 — Gate incompatible supervisor wire or relied-on behavior changes, including load-bearing optional
  fields.
- 07 · R-62WE3 — Give new required fields or tagged variants a new protocol version after shipment.
- 07 · R-GHG95 — Defaulted fields count as additive only if an older peer can harmlessly ignore them.
- 07 · R-HADPJ — Leave an irrecoverably unreadable checkpoint's host running and the session Unknown.
- 08 · R-RVEBF — Update materialized database representations together in one transaction.
- 08 · R-2FVZK — Recover direct-agent status from checkpoint and journal, not screen samples.
- 08, 09 · R-RSRBF — Reconnect replays the bounded direct transcript.
- 08 · R-K6TGZ — Preserve adoption of existing sessions through supervisor replacement after an app update.
- 09 · R-VVQ91 — Session metadata including captured conversation identity lives durably with its supervisor.
- 09 · R-BQ832 — Preserve matched restart target and carried transcript, refusal on uncertainty, settlement of all
  unheld launches before replacement, rollback behavior and surviving tabs.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-Q76YA in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> with every drawer an agent gave the same tool call ID

Planned wording for this case

> with the drawers for that same call instance, independent of any other call sharing its agent-supplied label

#### PR 02 · R-2G0T3 in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

Current wording at planning

> A pending permission request survives viewers leaving and supervisor restarts, and is answered by the option shown
> (bounds in detail).

Planned wording for this case

> A pending permission request survives viewers leaving and supervisor restarts with the exact current action and
> options, independent of trimmed history. Answer only the option shown for that action. Cancel with a warning if the
> complete request exceeds the bounds in detail.

#### PR 02 · R-6A50T in `crates/farhelm-proto/src/direct_agent/CONTRACT.md`

Current wording at planning

> every pending permission request

Planned wording for this case

> every pending permission request with its exact current action independent of the retained transcript, withholding
> approval if an older checkpoint cannot establish it

#### PR 03 · R-N40W8 in `CONTRACT/direct-agents.md`

Current wording at planning

> A pending permission request is pinned in an ask bar above the prompt editor, showing the exact command, path or diff
> untruncated and the agent's options, and a choice acts on the option the bar showed; single keys answer it only while
> the editor is empty, after a 400 ms guard, and `Alt+1/2/3` answer it with a draft typed.

Wording approved by the maintainer for this case

> For permission shortcuts and option navigation, an empty editor has neither text nor completed attachments. Alt plus a
> digit can still answer with either in the draft.

#### PR 03 · R-P8XKC in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> in an empty editor answers a waiting request with the picked option

Planned wording for this case

> only with neither draft text nor completed attachments answers a waiting request with the picked option. A completed
> attachment alone is a prompt for Enter

#### PR 04 · R-N40W8 in `CONTRACT/direct-agents.md`

Current wording at planning

> A pending permission request is pinned in an ask bar above the prompt editor, showing the exact command, path or diff
> untruncated and the agent's options, and a choice acts on the option the bar showed; single keys answer it only while
> the editor is empty, after a 400 ms guard, and `Alt+1/2/3` answer it with a draft typed.

Wording approved by the maintainer for this case

> Answering by keyboard requires a fresh keypress, including for Alt plus a digit. Holding a key never selects an
> answer.

#### PR 04 · R-K1HWE in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> A permission request is answered by key only through the surface's capture-phase key listener and the editor's arrow
> and Enter hooks

Planned wording for this case

> A permission answer needs a fresh key press through the surface's capture-phase key listener or the editor's arrow and
> Enter hooks. Repeats never answer, even with Alt, and ordinary typing still repeats

#### PR 05 · R-N40W8 in `CONTRACT/direct-agents.md`

Current wording at planning

> A pending permission request is pinned in an ask bar above the prompt editor, showing the exact command, path or diff
> untruncated and the agent's options, and a choice acts on the option the bar showed; single keys answer it only while
> the editor is empty, after a 400 ms guard, and `Alt+1/2/3` answer it with a draft typed.

Wording approved by the maintainer for this case

> Keys and clicks apply only to the displayed request and option on the same connection. An ambiguous or stale choice
> does nothing. The 400 ms guard applies to both keys and clicks. It starts again when the request is presented on a new
> connection or a new request, changed action, changed details or changed or reordered answers appear. An unchanged
> redraw leaves the guard alone.

#### PR 05 · R-K1HWE in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> from when the bar first drew the request, and asks the editor whether an input method is composing. The options a key
> answers with are recorded as the bar first drew them and kept for that request, so a key acts on the ID the user saw.

Planned wording for this case

> from presentation of the current request and checks composition. Keys and clicks act only on that same connection,
> request, action details and ordered choices. Rebuild the option mapping and restart the 400 ms guard on any change to
> them. Identical redraws keep the guard. Refuse ambiguous or stale answers.

#### PR 08 · R-2G0T3 in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`

Current wording at planning

> Every snapshot lists the pending requests whole beside the queued prompts (R-D4659)

Planned wording for this case

> Keep the exact action with each pending request across checkpoints, independent of transcript trimming. If an older
> checkpoint cannot establish the action, withhold approval and explain why. Every snapshot lists the pending requests
> whole beside the queued prompts (R-D4659)

### Concern checks

- 01, 05, 06, 07, 08, 09 · R-3BX7G — Depends on the implementation. Resolve before choosing a representation. The
  supervisor must carry or enforce the relevant evidence. Check the protocol, grid, direct_agent and launch contracts,
  agent-relay, agent-credentials and durability-and-upgrades. Update affected fixtures and version incompatible changes.
- 01, 02, 08 · R-6D400 — Yes. Host evidence, replay or adoption can involve earlier state. Read the terminal host SPEC
  and contract, agent host, supervisor hosts, terminal emulator, running-sessions and durability-and-upgrades. Keep old
  data readable and respect existing ownership.
- 01, 02, 08, 09 · R-ZM4W8 — Depends on the implementation. Resolve before choosing a representation. Recovery or stored
  state matters. Compare old and new readers, writes and defaults against both store contracts, settings-and-preferences
  and durability-and-upgrades. Keep independent old data intact.
- 01, 02, 08, 09 · R-QMPWJ — Yes. Check older live sessions against running-sessions, the terminal and agent host
  contracts, supervisor direct_agent and durability-and-upgrades. Missing evidence cannot authorize an action.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- 01, 02, 08, 09 · No change to taught CLI commands or terminal input and output. The affected integration uses the
  direct agent protocol.
- All · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority limited
  to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02 · R-3BX7G — Yes. The supervisor must carry or enforce the relevant evidence. Check the protocol, grid, direct_agent
  and launch contracts, agent-relay, agent-credentials and durability-and-upgrades. Update affected fixtures and version
  incompatible changes.
- 03, 04 · R-3BX7G — No. The plan adds no supervisor wire requirement.
- 03, 04, 05, 06, 07 · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- 03, 04, 05, 06, 07 · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains
  transient.
- 03, 04, 06 · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- 03, 04, 05, 06, 07 · No change to taught CLI commands or terminal input and output. Existing command and terminal
  contracts still apply.
- 05, 07 · R-QMPWJ — Depends on the implementation. Resolve before choosing a representation. Check older live sessions
  against running-sessions, the terminal and agent host contracts, supervisor direct_agent and durability-and-upgrades.
  Missing evidence cannot authorize an action.
- 09 · R-6D400 — Depends on the implementation. Resolve before choosing a representation. Host evidence, replay or
  adoption can involve earlier state. Read the terminal host SPEC and contract, agent host, supervisor hosts, terminal
  emulator, running-sessions and durability-and-upgrades. Keep old data readable and respect existing ownership.

## Release note

No release note needed.

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-13 (claim 1364a7).
>
> Blocked at landing by the landing monitor, round 454. None of the plan's nine PRs has merged; main holds nothing of
> it.
>
> ### Three small gaps the executor accepted on its own
>
> **Background.** When Antigravity asks permission to run a command or edit a file, Farhelm shows the question in a bar
> under the editor with Deny, Allow once and Allow always. A review found nine ways an answer there could approve
> something other than what the user saw, or something never shown at all: details of one command showing under another,
> a cut-off command or diff, Enter meant to send an attached file answering the question, a key still held down from
> earlier answering it, and more. You decided to fix all nine, and this plan does. The landing rebased it onto main,
> which meanwhile gained another plan's changes to the same supervisor code (the cleanup of finished agent runs). The
> rebase changed none of this plan's lines, the cross-plan review found no interaction, and the landing's checks passed.
>
> The spec-compliance review at landing found that the plan records three new accepted gaps (known limitations written
> into the spec as accepted) that neither the plan nor any decision of yours covers. The executor chose them itself, and
> its report says so for the first. A new accepted gap is a rule change only you can approve, so the plan cannot land
> until you do.
>
> **A. A folded or opened drawer can lose that choice, or pass it to another call, after lost output.** In an
> Antigravity transcript, a tool call's drawer you folded or opened can go back to its default, or pass its state to
> another call. This needs the process that keeps the agent running while the supervisor is down to discard output,
> because more arrived than it buffers while nothing was attached, and then the supervisor to stop twice within about
> two seconds of picking the run back up. Closing it means numbering calls by their position in the agent's output, a
> redesign for a cosmetic effect. (Rules R-W4Y0S, R-Q76YA, R-5B6V2.)
>
> **B. Rows can jump once under a reader who scrolled up, when a replayed conversation becomes ready.** When Restart, or
> starting a saved conversation by name, replays a conversation that ends with a read, search, fetch or thinking step
> the earlier run left running, Farhelm reports that call cancelled and folds its drawer in the same step that makes the
> agent ready. A reader scrolled up above it sees the rows under them move up by that drawer's height once. The same
> jump already happens today when a replayed update lands on a call that is not the newest. Closing it means making the
> transcript's scroll anchoring account for that drawer folding, or reporting the cancellation as a separate update.
> (Rule R-Q76YA.)
>
> **C. Calls in a session saved by an older build can lose their link to the agent's later messages after an update.**
> Older builds gave a call a made-up ID of Farhelm's own (`id-` followed by 24 hex digits) when the agent's own ID for
> it could not be passed on as it was. After an update, Farhelm cannot tell such a made-up ID from a real agent ID of
> the same form. So a call still running at the update, whose real ID happens to have exactly that form, loses its link
> to the agent's later messages about it. That needs a real ID to match the made-up format by coincidence. A permission
> request about that call is turned down, with a warning in the transcript, rather than shown without its command. And a
> call that had already ended in that saved session keeps its final state and ignores any late message the agent sends
> about it. (Rule R-AE47K.)
>
> Separately, the one-line summary of one new rule, about which key press counts when a held-back key that could start a
> multi-key shortcut is replayed, leaves out an exception that the rule's full text states (R-7H6BW). Fixing that
> wording needs no decision.
>
> **Options.**
>
> 1. Accept all three as accepted gaps (recommended). The spec text stays as the plan wrote it, and each module's spec
>    history records your decision as the source. The executor fixes that summary wording and delivers, and the plan
>    lands next round.
> 2. Refuse one or more. The plan goes back for the work each refusal needs: a redesign of call numbering for A, for a
>    cosmetic effect; a change to how the transcript keeps a scrolled-up reader in place, or to when the cancellation is
>    reported, for B; and a different matching rule for older saved sessions for C, which is a one-time case after an
>    update that already fails toward a turned-down request.
>
> **Recommendation: 1.** All three are rare. None of them changes what an approval approves: A and B are display
> glitches, and C turns a request down rather than approving it blind.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". A later change of mind is a follow-up, not a reason to stop the plan.

Decision: option 1, as recommended. Accept all three as accepted gaps:

- A: after lost output, a drawer's fold choice can reset or pass to another call (R-W4Y0S, R-Q76YA, R-5B6V2), as the
  plan's spec text states it.
- B: rows can move up once under a reader who scrolled up when a replayed conversation's left-running call is reported
  cancelled and folded in the step that makes the agent ready (R-Q76YA), as the plan's spec text states it.
- C: in a session saved by an older build, a running call whose agent ID has the shape of the older substitute IDs loses
  its link to later messages (a request about it is turned down), and calls already ended there ignore late messages
  (R-AE47K), as the plan's spec text states it.

What to do, then deliver as usual:

- Keep the spec text for A, B and C as the plan wrote it. In each module's spec history entry that records one of these
  gaps, name this answer as the decision (for B, replace "decided as an accepted gap" with that); add an entry where the
  gap has none.
- Fix R-7H6BW's summary so it names the exception its detail states. The landing review proposed: "Inside a key
  binding's action, `focus::key_held` says whether the key-down behind it was a held repeat, except in the action of a
  replayed held-back chord key, which reads the key-down before it (detail)."
- Nothing else changes. The stack needs no other work: its changed lines survived the landing rebase onto current main
  unchanged, and the landing's checks passed there.
