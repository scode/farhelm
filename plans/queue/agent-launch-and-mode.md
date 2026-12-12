# Show what will launch and enforce Guarded mode

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/agent-launch-and-mode` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Show the conversation and command, verify the agent’s mode and keep a busy session recoverable.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

## Stack in execution order

### PR 01 — Show the conversation on a launch request

`trailing-acp-approval-cards-hide-conversation.md` · Implementation and regression coverage

When an agent asks to create or spawn an Antigravity (ACP) session, a named conversation looks like a fresh start. Allow
can send the first prompt into existing history. Confirmed. The supervisor gets the ID separately (R-JE2Q9). The helm
copies only the unchanged command into all three launch cards, omitting a choice covered by R-PQBQ7.

Identify the conversation on every approval, including when another agent starts it. Older apps that can’t show the
choice should decline.

**Acceptance criteria**

Require a labelled, escaped ID under R-PQBQ7. Extend R-Q6W9B so older windows cannot approve unseen targets. Test
ordinary, prompt and wrapper requests without saving the selector.

**Approach**

Add the escaped target to the existing card model. Disallow approval from clients that cannot show it. Cover a wrapper
with a first message as well as the ordinary cases. Use the existing incompatible-card refusal behavior.

Keep the existing launch digest, remembered-choice policy and direct wrapper approval. Test an old decoder against
prompt, wrapper and combined cards.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Start Antigravity (ACP)   ·   Guarded
Conversation    design-review
First message   Check the changes

[ Decline ]     [ Allow ]
```

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- Add agent-cli-launch to the proto gui_api implements list for the launch approval discriminator.
- The GUI approvals module reads SessionLaunch and launch choices directly. Include crates/farhelm-proto/src/launch in
  its dependencies.

Start with `crates/farhelm-proto/src/approvals.rs`, `crates/farhelm-helm/src/agent_requests.rs`,
`crates/gui/farhelm-gui/src/approvals/model.rs`, `CONTRACT/agent-cli-launch.md`, `CONTRACT/harness-antigravity.md`,
`crates/farhelm-proto/src/launch/CONTRACT.md`, `crates/farhelm-helm/src/launches.rs`, `CONTRACT/agent-cli-approvals.md`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`.

### PR 02 — Show the command on a restart request

`trailing-acp-approval-cards-hide-restart-command.md` · Implementation and regression coverage

Antigravity (ACP) Launch and Restart approvals say there’s no resume command. Restart omits the command, wrapper and any
YOLO flag. Partly correct. ACP resumes through its protocol, so there is no separate resume command (R-Q5K2X). Restart
reuses the start command, but the card shows that command only on Launch.

Show the full command and explain how Antigravity resumes the conversation.

**Acceptance criteria**

Show the full stored command on Restart and explain protocol resume on both cards. Test wrapped and YOLO launches.

**Approach**

Reuse the normal command display with the saved launch and an explanation of how resume works. Reuse the card’s
conversation display and existing command rows.

Use the resolved start command. Do not synthesize a resume command.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Restart Antigravity (ACP)
Start command   agy acp
The agent resumes this conversation after it starts.

[ Decline ]     [ Allow ]
```

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- The GUI approvals module reads SessionLaunch and launch choices directly. Include crates/farhelm-proto/src/launch in
  its dependencies.

Start with `crates/farhelm-proto/src/session_launch.rs`, `crates/gui/farhelm-gui/src/approvals/model.rs`,
`crates/farhelm-proto/src/launch/CONTRACT.md`, `CONTRACT/session-creation.md`, `CONTRACT/agent-cli-approvals.md`,
`crates/farhelm-proto/src/approvals.rs`, `crates/farhelm-helm/src/launches.rs`.

Reuse the work from PR 01.

### PR 03 — Check Guarded mode before sending work

`trailing-direct-agent-mode-update-bypasses-guarded.md` · Implementation and regression coverage

A mode change during Antigravity (ACP) startup, Restart or /clear can let a prompt run without asking. Confirmed in the
driver. Startup trusts replayed mode and skips a final check. Clear checks only the last mode against 64 retained
entries. Repeated reports no longer set YOLO, but changes after a failed start can. Vendor timing is unverified.

Check the latest permission setting before releasing work. Stop setup if protection has been lost.

**Acceptance criteria**

Require fresh Guarded evidence before work. Fail on loss during setup, including replay and interrupted clears. Preserve
earlier valid YOLO observations (R-3CZP5).

**Approach**

Check the latest mode from the existing setup event stream at the point work can run.

Cover a loss and restoration of Guarded during setup. A later mode switch cannot erase the earlier evidence. Leave the
per-run YOLO indication intact.

Start with `crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/launch-agent-options.md`.

### PR 04 — Keep busy sessions recoverable

`trailing-direct-agent-unbounded-intents-brick-checkpoint.md` · Implementation and regression coverage

A direct agent that falls behind on input can leave Farhelm unable to reconnect or restart the session. Confirmed. The
supervisor reserves 64 slots for automatic replies but only checks viewer input. It can save over 4,096 messages or
exceed the byte limit. The reader refuses that sole checkpoint under R-HADPJ. A smaller save before reconnect avoids
this.

Slow down incoming work before the saved session gets too big. Preserve messages already accepted.

**Acceptance criteria**

Enforce R-PS4ZX across all producers. Keep accepted input and test recovery under both limits. Bound outstanding replies
while honoring R-GB1W8.

**Approach**

Charge generated replies against existing pending count and byte limits before adding them. Backpressure without
dropping accepted input. Keep processing acknowledgments while throttling to avoid deadlock. Do not move overflow to
another queue.

Account for batches released from holds as well as automatic replies. Acknowledgments can share the same connection. A
new transport or replay protocol would trigger the complexity gate.

Start with `crates/farhelm-supervisor/src/direct_agent/runtime.rs`,
`crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, `CONTRACT/global.md`, `crates/agent-host/src/journal.rs`.

### PR 05 — Show when the agent switches to YOLO

`trailing-acp-gui-ignores-screen-yolo-latch.md` · Implementation and regression coverage

When Antigravity (ACP) reports switching out of Guarded, the session row and hover can still suggest protection. Partly
correct. The supervisor reports the switch, but the desktop ignores it for ACP (R-X3YRS). The claimed prompt approval
card cannot appear. The helm refuses those requests before routing (R-JWP00).

Show the unrestricted warning in the list, help text and screen reader description. Keep the original launch settings
available separately.

**Acceptance criteria**

Show the YOLO shield and summary, and identify protocol evidence in hover and accessible text while preserving launch
facts. Keep agent prompts disabled.

**Approach**

Use the existing observed mode in shield, label, hover and accessibility text.

Use the existing direct-agent display policy for screen evidence. Do not add another detector.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
⚠ YOLO    Antigravity (ACP)
The agent reports it can act without asking. Started in Guarded mode.
```

Check the following manifest edits against the landed declarations. Include each one where this change touches the
corresponding boundary.

- Add direct-agents to the GUI harness manifest when choosing how direct protocol evidence affects the shield.

Start with `crates/gui/farhelm-gui/src/harness.rs`, `CONTRACT/session-status-row.md`,
`crates/gui/farhelm-gui/src/harness/CONTRACT.md`, `crates/farhelm-supervisor/src/direct_agent/antigravity.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `crates/farhelm-supervisor/src/service/status.rs`,
`crates/farhelm-helm/src/agent_requests.rs`, `crates/gui/farhelm-gui/src/permission.rs`.

### PR 06 — Wait for a complete answer about Guarded mode

`trailing-clear-mode-reply.md` · Implementation and regression coverage

At Antigravity (ACP) startup or after /clear, an incomplete reply can release prompts before Guarded is confirmed.
Confirmed at startup and after a clear. The driver treats a matching ID without result or error as success. Actual
vendor occurrence is unverified. R-GB1W8 in crates/farhelm-supervisor/src/direct_agent/CONTRACT.md says “Output on the
protocol stream that is not a protocol message is noticed a few times and otherwise skipped.”

**Acceptance criteria**

Skip the incomplete reply and leave the switch pending under R-3CZP5. Use existing warnings and test both paths with a
later valid reply.

**Approach**

Validate the reply shape before acknowledging a mode change. Use the same setup evidence checks on startup and after a
clear.

Start with `crates/farhelm-supervisor/src/direct_agent/acp.rs`.

Reuse the work from PR 03.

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
get the required cold read, push the records, use `queue block agent-launch-and-mode --claim <id> --question <file>` and
close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer optional
work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a change. If
scope shrinks, remove the excluded work and its gates.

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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-agent-launch-and-mode-watchdog.json` in the
executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
location and keep them in handoffs. Reconcile an earlier fresh heartbeat by stopping the recorded monitors through their
handles or the verified sampler pid before starting yours. Ignore other sessions' callbacks.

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
outcome one commit and one draft PR. Use `plan/agent-launch-and-mode/<nn>-<short-name>` with the two-digit number below
and base each PR on the preceding bookmark. Restructure corrections in the affected commit, including on resume. Follow
root AGENTS.md for commits, changelog fragments, documentation and validation, and step 8 for the release note. In each
outcome’s own PR remove the finding and its index line, move the outcome to the end of the archive with final Execution,
change ID and bookmark, then amend it with the PR URL. Follow the queue lifecycle. Never edit the plans directory, mark
ready or merge. Before each push verify the claim and push records under step 9.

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

- 01, 02, 05 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- 01, 02, 03, 05 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized
  execution or secret delivery.
- 01, 02 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives
  specific remote-host safeguards.
- 01, 02, 03, 05, 06 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 01 · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are distinct from accepted
  work.
- 01, 02 · R-KT45S — Treat authority beyond the reporting host as limited to the existing grants.
- 01, 02 · R-6P0SX — Keep the full displayed target through waiting cards and confirmations.
- 01, 02 · R-1QASV — Maintain the common agent and REST operation and shared refusal vocabulary.
- 01, 02 · R-KC3RE — Keep agent approval and launch-only YOLO checks around the shared operation.
- 01, 02 · R-MBTTZ — Do not label a lost or malformed mutation result as a retry-safe refusal.
- 01, 02 · R-RS4TZ — Keep existing authorization requirements and exceptions.
- 01, 02 · R-050NV — Same-host permission covers eligible resolved session actions only, preserving direct Allow and
  YOLO rules.
- 01, 02 · R-TV19V — Keep aligned, labelled facts in the shared responsive layout.
- 01, 02 · R-NXJE0 — Identifiers scroll sideways. Full commands, wrappers and prompts remain keyboard-scrollable.
- 01, 02 · R-FAE6X — Keep the asking session, host, action and target explicit.
- 01, 02 · R-V4DS0 — Render all agent-controlled choices as visibly separate labelled data.
- 01, 02 · R-AWCHE — Keep the single Permissions row and the launch classification, including the shell exception.
- 01, 02 · R-BT402 — Retain the actual permission chip, including YOLO and unknown modes.
- 01, 02 · R-HMFAM — Keep workspace trust and its consequences distinct on Launch and Restart.
- 01, 02 · R-KFTC9 — Keep permission flags separate and fully wrapped.
- 01, 02 · R-HFCDH — The operation carried out matches the card even after CLI loss.
- 01, 02 · R-YB868 — Refuse approvals after connection replacement or re-identification.
- 01, 02 · R-8TVE4 — Keep plain Restart exempt from the launch YOLO refusal. Preserve wrapper approval.
- 01, 02 · R-H87KX — Agent-chosen wrappers on guarded hosts need their own Allow, with full command and labelled prefix.
- 01 · R-HQ0R3 — Named starts remain one-time create or ordinary spawn choices for eligible launches.
- 01 · R-Q83K2 — A new environment cannot receive a conversation selector.
- 01 · R-2Q33Z — Show the entire escaped initial prompt even beside a named conversation.
- 01 · R-1K3Z6 — Keep older clients from approving an unseen prompt.
- 01 · R-EA1D2 — Do not persist or replay a one-time initial prompt as part of the launch.
- 01 · R-791W0 — Preserve the serialized request digest and its versioned identity.
- 01 · R-H61H7 — Refuse a different request under the same key.
- 01 · R-3FF5Q — Publish pushed-state changes through the existing shared invalidation boundary.
- 01 · R-HHDYN — No host can compromise the helm or another host's security or data.
- 01, 02 · R-6CE4M — Resolve once before the card and dispatch exactly the launch it showed.
- 01, 02 · R-XC261 — Recheck the origin connection after approval.
- 01, 02 · R-VRPSF — Preserve the approved target connection through dispatch.
- 01, 02, 03, 05 · R-TW6AZ — Keep the ACP command, wrapper and YOLO argument distinct from saved protocol choices and
  later runtime observations.
- 01, 02 · R-DHX8N — A directly integrated launch has no separate resume command or Farhelm argument slot.
- 01 · R-0BF8P — The raw named selector stays out of stored choices, history and templates.
- 01 · R-5JQT6 — Validate named selectors and leave ACP start argv unchanged.
- 01 · R-GYDYA — Only a direct Allow satisfies the agent-supplied wrapper condition.
- 01 · R-5V5T8 — Preserve grant eligibility and the mandatory direct-Allow exception.
- 01 · R-P9FQE — Keep YOLO checks before and after approval and at dispatch.
- 01 · R-98CDX — Preserve pending-card delivery and expired-request refusal.
- 01, 02 · R-2KP80 — Changing card contents does not change which new requests sound.
- 01, 02 · R-1R3C6 — Show wrappers as part of the actual launch.
- 01, 02 · R-DMGBE — Use the composed stored command for an existing launch.
- 01 · R-TGTSF — Never store the selector with a reusable launch or defaults.
- 01 · R-EKYNT — ACP takes the literal conversation through its protocol.
- 01 · R-C7SQB — The selector is a one-time target and never proof of capture.
- 01 · R-FKKYZ — A named direct start keeps its unchanged start command.
- 01 · R-K2W85 — A named create saves the ordinary launch.
- 01 · R-K6R66 — Preserve the supervisor protocol gate on named selectors.
- 01 · R-KY4QV — The exact initial prompt remains part of retry identity.
- 01, 03, 06 · R-Y27QW — The initial ACP prompt is the first protocol turn.
- 01, 02 · R-P62NG — Never repeat the initial prompt on Restart, Clone or Replace.
- 01 · R-JR4XM — Never seed capture from request data.
- 01 · R-H4XZZ — Only accepted reports establish a conversation.
- 01, 02 · R-PKF9T — The owning helm retains credential and approval policy. A takeover changes the owner for the whole
  host.
- 01 · R-0GZCQ — Surface actionable failures and keep failed dialogs from appearing successful. Preserve explicit
  best-effort exceptions, including local cleanup logging.
- 01, 02 · R-GWC6B — Display the raw wrapper prefix and quoted literal agent words.
- 01, 02 · R-BP4V9 — Derive the invocation and integration from the stored launch.
- 01 · R-MD34X — Keep the named create identity separate from ordinary launch fingerprints.
- 01 · R-W1XCE — Do not change existing create fingerprint encodings or matchers.
- 01, 02, 03, 06 · R-A6JEC — Named starts and Restarts continue via supported protocol resume or load, never fall back
  to fresh. Guarded precedes other settings. A clear carries the applicable model and effort.
- 01, 02, 03, 05 · R-9K96Q — Use observed permission only for display, never host policy, inheritance or approval
  admission.
- 01, 02 · R-YT23K — Enforce named guards even against early input.
- 01, 02 · R-HCTK3 — Only the connected window holding the seat receives approval work.
- 01, 02, 05 · R-R6TZG — Expose all consent, warning and status text to assistive technology.
- 01, 02 · R-GF2M4 — Unsolicited requests or notices never take focus or open over the user's work.
- 01, 02, 05 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 01 · R-ZTSHZ — Compared identities must also expose spaces.
- 01, 02, 05 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and
  links.
- 01, 02, 05 · R-7KPFS — Keep decoded host values typed as HostText.
- 01 · R-9KBGZ — Show compared identifiers in strict identity spelling and name them in full.
- 01, 02, 05 · R-N9C6S — Compose host values with app wording through HostSentence.
- 01, 02, 05 · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- 01, 02, 05 · R-T2TN6 — Verify GUI behavior without manual interaction.
- 01, 02, 05 · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 02 · R-5MTN3 — Keep a single shared definition for GUI and helm message shapes.
- 01, 02 · R-43VDK — The embedded window and helm have no version hello. Use the existing action decoder boundary.
- 01, 02 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its
  initiating control.
- 01, 02 · R-B9RH8 — Keep raw target references separate from display spellings and answer by approval ID.
- 01, 02 · R-4VRJV — Preserve the 700 ms agent approval pause when the waiting list or expanded request changes.
- 01, 02, 05 · R-XCBG6 — Share the shield classification and keep recorded trust and flags as separate facts.
- 01, 02, 05 · R-Q543M — Read the stored resolved launch for later operations and preserve its meaning.
- 01, 02 · R-CWSC0 — Direct agents resume by protocol, with no resume command or CLI placeholder.
- 01, 02 · R-JE2Q9 — Conversation ID and initial prompt go over the protocol separately from argv.
- 01, 02, 03, 05, 06 · R-X38P6 — Preserve the wrapper, Guarded protocol mode and explicit YOLO flag without introducing
  custom ACP permission flags.
- 01, 02 · R-YM73E — Agents cannot approve a YOLO launch through a CLI flag.
- 01, 02 · R-ZZXEG — Keep taught verbs, options and parsed output compatible with running and resumed agents.
- 01 · R-Q5K2X — Explain protocol resume for direct agents.
- 01, 02, 05 · R-3K9DF — Use plain stretches for actions, raw values for identity and escaped text for display.
- 01, 02 · R-50PZM — Use the existing Guarded source, with no invented flags.
- 01, 02 · R-95RYK — Escape host data in hover help and accessible descriptions.
- 02 · R-B9YFG — The supervisor revalidates resume eligibility and runs only the stored launch.
- 02 · R-CRBR1 — A working target needs explicit stop permission. Keep restart preflight distinct from that permission.
- 02 · R-QK3AE — Use the cached stored launch as the Restart precondition before stopping anything.
- 02 · R-JB7V7 — Never derive a resume command from the start command.
- 02 · R-Q5K2X — ACP restarts its start command and resumes by protocol without a separate resume command.
- 02 · R-JB9SF — Ordinary Restart targets the session's own conversation.
- 02 · R-S6GA7 — An accepted mutation stays server-owned if the caller disconnects.
- 02 · R-K9R36 — Agent Restart resumes and forwards explicit stop consent unchanged. The supervisor rechecks.
- 02 · R-57JZH — Agent lifecycle verbs keep explicit targets.
- 02 · R-MQNF3 — Preserve the escaped one-line lifecycle confirmation on success.
- 02 · R-GYDYA — Keep direct Allow for agent-supplied wrappers on guarded hosts.
- 02 · R-0BF8P — Named selectors stay out of launch selection, templates and history.
- 03, 04, 06 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow
  local log-only exception.
- 03, 05, 06 · R-569FE — Protect against ordinary mistakes and keep the remote trust boundary intact.
- 03, 06 · R-158VX — Keep protocol failure visible as Error even after process exit.
- 03, 05 · R-MQYER — Hint actual listed changes, including offer, status and lifecycle updates.
- 03, 04, 06 · R-CR9TC — Keep vendor choices in the adapter, protocol decisions in the driver and host lifecycle in the
  runtime.
- 03, 05, 06 · R-3CZP5 — Require valid Guarded evidence through setup. Refuse work after failure. Preserve the run's
  observed unrestricted switch subject to supervisor restart rules.
- 03, 04, 06 · R-GB1W8 — Skip malformed protocol output with bounded notices, refuse unknown requests, and keep the
  overlong-ID exceptions.
- 03, 06 · R-N0Z5E — Use runtime status. A failed direct run stays Error even after exit, an unfinished clear stays
  Idle, and an unadopted run is Unknown.
- 03, 04, 06 · R-AE47K — Read and adopt all older checkpoint formats. A frozen body change needs a new number and
  permanent golden fixtures beside the old ones.
- 03, 04, 06 · R-HADPJ — An unreadable checkpoint leaves the host untouched. An unreadable event yields a notice without
  losing the other events.
- 03, 04, 06 · R-FTVTY — Keep runtime and driver fields frozen and strict. Read embedded stream content tolerantly where
  specified.
- 03, 04, 06 · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted bytes. Warn for each
  missing input and never replay a discard on a guess.
- 03, 04, 06 · R-2G0T3 — Answer the displayed option only. Preserve whole pending asks across recovery within eight
  requests and 256 KiB encoded. Withdraw on gaps with notice, retaining the first whole post-gap line.
- 03, 05, 06 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep counts,
  preserve later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- 03, 04, 06 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on replacement.
  Never trim pending asks or held prompts to fit a snapshot.
- 03, 04, 06 · R-S4ME6 — Release held prompts in order only when eligible. Respect permission, cancel and clear holds.
  Preserve running tools across a mid-turn prompt and ignore the old answer.
- 03, 04, 06 · R-QNCX4 — Maintain checkpoint order, immediate input checkpoint requests and existing cadence. Keep
  encoding off async workers.
- 03 · R-05KGH — Take snapshot and receiver together. Re-adoption or transcript replacement ends old receivers,
  including the required clear and discard cases.
- 03, 06 · R-NDD3T — A direct protocol Error may coexist with a live process. Do not infer exit or the user's
  authorization to end a replacement.
- 03, 06 · R-BDDCN — Apply launch error, failed protocol, Stop and exit precedence to the published run. Clearing stays
  Idle.
- 03, 05 · R-FFRWB — A switch to an unrestricted protocol mode supplies the same run-scoped YOLO evidence as a definite
  footer.
- 03, 05 · R-30RW7 — Preserve the explicit supervisor-restart exception for a saved unrestricted current mode. An actual
  Restart begins a new latch.
- 03, 05 · R-P951M — Observed escalation never makes a shield safer and belongs only to the run.
- 03, 05, 06 · R-QJB3P — Guarded still means a safety check can refuse or escalate.
- 03, 05, 06 · R-ANTM3 — Antigravity ACP Guarded is a protocol mode retained on resume.
- 03 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and accessible text.
- 03, 06 · R-0STE1 — Keep readiness tied to this run's actual setup and expose failed setup.
- 03, 06 · R-0HQSX — Keep the transcript after exit, Stop or protocol failure and replace the prompt editor with status.
- 03, 04 · R-ATSYP — Keep prompt order, startup waiting, the harness-specific mid-turn rule and the existing clear and
  uncertain-send boundaries.
- 03, 06 · R-QHC43 — Keep menu, command and clear semantics. A dispatched built-in clear discards locally, a processed
  one discards at the host, and each reports its own counts. Retain chips and do not resend on a guess.
- 03, 04, 06 · R-MG4R6 — Keep stream fields vendor-neutral, phase distinct from activity and the Restart separator
  unchanged.
- 03, 06 · R-Y06B7 — Supervisor authority over sessions and their hosts survives a client or helm restart.
- 03, 04, 05 · R-B9WN9 — Keep the structured editor and protocol behavior confined to direct agents.
- 03 · R-CB51Q — Accept the actual incoming display latch, including false.
- 03, 06 · R-50PZM — Direct Guarded is a protocol mode.
- 03, 06 · R-PS4ZX — Bound the encoded checkpoint and every producer of pending input. Shed bounded oldest transcript
  evidence first without losing accepted input.
- 03, 06 · R-JE2Q9 — Only the protocol carries the selector and the first prompt.
- 04 · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss leave the
  session intact.
- 04 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 04 · R-5519D — A supervisor restart must leave running sessions intact.
- 04 · R-4EKRW — Reattach intact sessions when the supervisor returns.
- 04 · R-7J8AC — Do not lose ordinary persisted data as a side effect of a compatibility change.
- 04 · R-4DZA6 — Keep relay messages whole, unchanged, at most 1 MiB outbound and 64 KiB inbound. Helm does not inspect
  content.
- 04 · R-9Z1BY — Preserve helm-owned stream flow control.
- 04 · R-G31KT — Retain events across pauses or recover through reattachment and snapshot when backlog is exceeded.
- 04 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 04 · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- 04 · R-PS4ZX — Fit a 12 MiB checkpoint in the 16 MiB slot. Bound all producers of pending input by count and bytes,
  preserving held-prompt and reply room. Shed bounded history first.
- 04 · R-HCKBW — Hold attachment ownership through input. Cancel acts once per current turn, safely doing nothing if
  none is open.
- 04 · R-RRTQ6 — A supervisor restart does not interrupt a live turn.
- 04 · R-VVYHG — Keep the transcript bounded in memory and show gaps.
- 04 · R-7SXR6 — Mid-turn prompts wait for permission answers. Commands carry across turns and cancel with the turn.
- 04 · R-D5JYH — Preserve all shipped agent-host wire, journal and process guarantees and golden fixtures. Use the
  existing host.
- 04 · R-G7KCV — A bounded host journal may trim unread output. Recognize gaps and preserve accepted checkpoints.
- 04 · R-7ZG3F — A checkpoint is committed only on acceptance and identified by its sequence, even at repeated offsets.
- 04 · R-00SKY — Adopt by Info then Read at checkpoint offset, processing retained output and any gap.
- 04 · R-2EFTN — Accepted input survives disconnect. Reconcile accepted and written positions before any retry and keep
  reading control traffic under backpressure.
- 04 · R-44FSA — Stay within the host's fixed ceilings including the 16 MiB checkpoint and 1 MiB Input bounds.
- 04 · R-1RGP7 — Do not drop agent output to relieve backpressure. Preserve attachment pause and recovery semantics.
- 04, 06 · R-6A50T — Begin each attach with one bounded snapshot. Keep phase, pending permissions, held prompts, prompt
  and turn adjacency, and load-replay distinctions.
- 04 · R-GQR9N — Keep one UI. Losing the client cannot end a session.
- 04 · R-BHMV9 — Gate incompatible supervisor wire or relied-on behavior changes, including load-bearing optional
  fields.
- 04 · R-7KWMV — Keep encoded outputs within 1 MiB, inputs 64 KiB and prompts 60 KiB.
- 04 · R-77XBE — Check identifiers and bounds at decode. Do not trust persisted display strings.
- 04 · R-BWGME — Apply clear only to an idle ready run, preserve its queue/discard semantics and never revert a reported
  new conversation.
- 04 · R-62WE3 — A new variant or non-additive wire change needs a distinct protocol once shipped.
- 04 · R-GHG95 — Treat an optional wire addition as additive only if ignoring it is harmless.
- 04 · R-AF6SM — Fail incompatible supervisor connections before transfer.
- 04 · R-48XTJ — Put ACP behavior in its harness and protocol seam. Keep common code exhaustive.
- 04, 05 · R-N0Z5E — Use direct runtime status, preserving Unknown before adoption and Error for failed protocol setup.
- 04 · R-A6JEC — Apply the required settings before work, keep the named conversation exact and preserve
  capability-based restart offers.
- 05 · R-JWP00 — Agent prompt remains disabled before inspection or approval.
- 05 · R-J7ZD1 — Preserve the unconditional prompt refusal at the helm.
- 05 · R-6Z7RJ — Agent-requested prompts remain disabled at the helm.
- 05 · R-CB51Q — Take the published screen_yolo flag as supplied. An omitted false value clears old evidence.
- 05 · R-X3YRS — Escalate the shield, hover and accessible text on a direct unrestricted switch. Name the protocol
  evidence and retain the launch description.
- 05 · R-XJB4D — Show YOLO observed in the summary while the actions-menu header keeps launch facts only.
- 05 · R-B7Q33 — Use the same single amber slashed shield for observed YOLO.
- 05 · R-PE5YE — Preserve the recorded permission choice and command in the explanation.
- 05 · R-X68AF — Keep launch model, effort, mode and stored command distinct from live changes.
- 05 · R-AVK7G — Preserve shield shape and accessible meaning on a selected row.
- 05 · R-95RYK — Use escaped host sentences for both hover and accessible descriptions.
- 05 · R-DQXPF — Explain what the permission mark means.
- 05 · R-01W00 — Hover and assistive descriptions must agree about permissions.
- 05 · R-6PJ1J — Keep the saved launch's permission classification distinct from observed runtime evidence.
- 05 · R-9V7NV — Show external session changes automatically.
- 05 · R-XK5ZE — Use the current run's observed YOLO latch, naming the observed mode before the stored launch
  description.
- 05 · R-Q190K — Keep launch classification separate from runtime evidence.
- 05 · R-6XCCZ — Keep collection pushes before command replies. Replies do not establish presentation.
- 05 · R-F20D9 — Keep tool drawer and queue status semantics, discard counts and separate delivery and upload warnings.
- 05 · R-V21EK — Isolate each host value from adjacent words.
- 05 · R-67S0N — Keep agent text escaped up to and including prompt editing and accessible names.
- 05 · R-NJES0 — Keep controls labelled, with roles and hover help.
- 05 · R-S4ME6 — Keep running calls across turns. Hold prompts behind permission or cancellation and honor clear without
  reordering.
- 05 · R-7SXR6 — Antigravity ACP takes mid-turn prompts except during a pending ask and keeps carried calls until they
  end or are cancelled.
- 06 · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and setting
  changes alone do not clear blocked.
- 06 · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent surface.
- 06 · R-BN9KY — Remote input grants no local authority and must not defeat redaction.
- 06 · R-119V8 — Only dispatching the built-in sends the fieldless new-conversation request. Preserve held-prompt
  discard semantics.
- 06 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty exception
  and name the first unsent prompt on failure.
- 06 · R-89Q4W — Keep FIFO sending gated by a live usable attachment, agent readiness, pending asks, held sends, turn
  eligibility and one outstanding prompt.
- 06 · R-FFRWB — Honor the run's observed switch to unrestricted mode and invalidate on change.
- 06 · R-30RW7 — Follow run lifetime and existing restoration rules for the observed latch.
- 06 · R-HCKBW — Serialize viewer input with ownership. A deliberate cancel acts on the open turn when handled and goes
  out once.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-PQBQ7 in `CONTRACT/agent-cli-approvals.md`

Current wording at planning

> A launch card shows the target host, the folder (or the previewed checkout directory and repository), the agent and
> its choices or the full command and resume command, and whether it is YOLO.

Wording approved by the maintainer for this case

> Every approval for a launch naming a conversation, including a prompt or wrapper approval, shows the full, labelled,
> escaped conversation ID. A window that cannot show that target cannot approve the launch.

#### PR 01 · R-Q6W9B in `crates/farhelm-helm/src/agent_requests/CONTRACT.md`

Current wording at planning

> A prompt-bearing create's approval uses the `LaunchWithPrompt` kind, so an older UI refuses it rather than approving
> an unseen first message.

Planned wording for this case

> A create with a prompt or named conversation uses a card kind that a window unable to show either supplied choice
> cannot decode. This includes wrapper cards, which still require a direct Allow.

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- 01, 02, 05 · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- 01, 02, 05 · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- 01, 02, 05 · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- 01, 02, 03, 04, 06 · No change to taught CLI commands or terminal input and output. The affected integration uses the
  direct agent protocol.
- 01, 02, 03, 04, 05 · No new outbound service, credential flow, trust decision or destructive action. Keep existing
  authority limited to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 03, 04, 06 · R-6D400 — Yes. Host evidence, replay or adoption can involve earlier state. Read the terminal host SPEC
  and contract, agent host, supervisor hosts, terminal emulator, running-sessions and durability-and-upgrades. Keep old
  data readable and respect existing ownership.
- 03, 04, 06 · R-ZM4W8 — Depends on the implementation. Resolve before choosing a representation. Recovery or stored
  state matters. Compare old and new readers, writes and defaults against both store contracts, settings-and-preferences
  and durability-and-upgrades. Keep independent old data intact.
- 03, 04, 06 · R-QMPWJ — Yes. Check older live sessions against running-sessions, the terminal and agent host contracts,
  supervisor direct_agent and durability-and-upgrades. Missing evidence cannot authorize an action.
- 05 · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 06 · No new outbound service, credential flow, trust decision or destructive action. No additional authority is
  required.

## Release note

No release note needed.

## Decisions

### 2026-12-12: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-12 (claim 30f523).
>
> ### How should Farhelm handle an Antigravity conversation ID too large for queued work?
>
> PR 04 is meant to keep a busy Antigravity (ACP) session recoverable. If the agent falls behind on input, automatic
> replies can pile up until Farhelm saves a session it can't reopen after a disconnect or supervisor restart. You asked
> to slow incoming work, preserve accepted messages and stop for a decision if that proved substantially more complex
> than expected.
>
> Waiting for earlier messages to drain works only if the next batch fits on its own. The agent can return a long
> conversation ID at startup or Restart. Farhelm repeats it in every prompt. With a 256 KiB ID, 16 one-character prompts
> held during startup produce over 4 MiB at once, even starting from an empty queue. Each fits separately, but the
> pending message budget is 2 MiB. With a 1 MiB ID even one prompt exceeds the host's limit. These are examples the code
> accepts. We haven't seen Antigravity do this in practice.
>
> Should Farhelm limit the IDs it accepts for work, or keep supporting every individually sendable prompt?
>
> - **Limit IDs.** Apply the 128-byte limit used by `/clear` when opening or resuming a conversation. Fail setup visibly
>   if the ID is unusable. Keep older saved sessions readable and their transcripts available. If an existing ID exceeds
>   the limit, refuse further work and show which prompts remain unsent. This can prevent continuing a session whose
>   shorter prompts used to work.
> - **Send in smaller batches.** Keep accepting long IDs when each message fits. Resume sending as the agent catches up,
>   including after reconnecting halfway through a batch. This preserves more sessions but requires new decisions about
>   prompt order, cancellation and `/clear` while part of a batch is still waiting. A message too large to send on its
>   own still needs a visible failure and an account of unsent work.
>
> I recommend limiting IDs, keeping already accepted messages intact and reporting any that cannot be sent. This keeps
> the same size limit across startup, Restart and `/clear` without adding a second way of scheduling prompts. The first
> three drafts are open. PRs 04 through 06 are waiting on this decision.

The maintainer's answer:

### Answer: limit Antigravity conversation IDs to the 128-byte `/clear` limit

The landing monitor answered this block on the maintainer's behalf, under the maintainer's standing instruction to make
a call on any block that is not a huge issue and record it for later review. A later change of mind is a follow-up, not
a reason to stop the plan.

The executor's recommendation is taken. When Farhelm opens or resumes an Antigravity (ACP) conversation, it applies the
same 128-byte limit to the conversation ID that `/clear` already uses:

- A new or restarted session whose agent returns a longer ID fails setup visibly instead of accepting work it could not
  deliver.
- Older saved sessions stay readable and keep their transcripts.
- A saved session whose ID is already over the limit refuses further work and shows which accepted prompts remain
  unsent. Accepted messages are never dropped silently.

This keeps one size limit across startup, Restart and `/clear`, and needs no second way of scheduling prompts. Such IDs
have not been seen from Antigravity in practice, so the sessions this could stop are hypothetical today. Sending in
smaller batches stays a possible follow-up if long IDs ever show up.

Module rules may change in the plan's PRs as usual. If the limit turns out to need a change to a product rule, block
again with the rule's ID, its current text and the proposed wording.
