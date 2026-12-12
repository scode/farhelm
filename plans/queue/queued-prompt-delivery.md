# Deliver waiting prompts to the intended run

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/queued-prompt-delivery` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Preserve waiting messages when changing sessions and warn when delivery is uncertain.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

Requires `safe-session-replacement` on main before execution. Build on the work that landed.

## Stack in execution order

### PR 01 — Avoid interrupting a turn with Escape

`trailing-escape-draining-queue.md` · Implementation and regression coverage

In Antigravity (ACP), Escape meant to retract the last visible queued prompt can cancel the turn as that prompt leaves.
Confirmed in source. The previous prompt’s echo frees the next send before redraw. Escape checks the live queue and
cancels even before the turn appears. R-5NHH8 and R-XRNS6 permit early input but don’t explain accepting this switch.
Timing unmeasured.

If the message you saw has already gone, ignore that press. Keep a deliberate interrupt available.

**Acceptance criteria**

Make R-ATSYP and R-DBDAA explicitly protect the displayed action. Ignore a stale retraction and test Escape before
presentation, preserving intentional early interrupts.

**Approach**

Match the presented Escape operation and prompt to the active one before applying it.

Update the work-in-a-session guide, preserving the difference between reconnecting a stream and resetting the UI
session.

Keep the keyboard shortcut guide accurate about stale Escape.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/harness-antigravity.md`,
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `CONTRACT/helm-connection.md`, `CONTRACT/direct-agents.md`.

### PR 02 — Keep waiting prompts with the original run

`trailing-startup-queue-retarget.md` · Implementation and regression coverage

Before a direct agent finishes starting, Restart with can send queued instructions and file paths into another
conversation, potentially with different permissions. Confirmed. R-0B625 permits a named restart before capture. Restart
detaches without reporting exit. The pane keeps its queue and sends it when the new run becomes ready. The snapshot
lacks a run identifier, and a replay can erase the restart separator.

Keep waiting work tied to the original run. Warn on replacement and let ordinary reconnects continue safely.

**Acceptance criteria**

Specify in R-ATSYP and R-A70GF that waiting prompts belong to one run. Warn on replacement and test that ordinary
reconnects still work.

**Approach**

Validate the queued run identity at dispatch and warn on replacement, preserving ordinary reconnect. Use the same launch
identity in the stream. Distinguish reattachment from replacement even after history eviction. Never route a waiting
message by session ID alone.

Update the work-in-a-session guide, preserving the difference between reconnecting a stream and resetting the UI
session.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
The agent restarted. Your waiting message wasn’t sent to the new run.
```

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/sessions-lifecycle.md`,
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `crates/farhelm-helm-client/src/terminal.rs`,
`crates/gui/farhelm-gui/src/launcher/entry.rs`, `CONTRACT/destructive-consent.md`.

Reuse the work from `safe-session-replacement` (Avoid stopping a new run from an old error) and PR 01.

### PR 03 — Keep prompts when changing sessions

`trailing-startup-queue-unmount.md` · Implementation and regression coverage

Switching away while a direct agent starts can silently discard every prompt waiting for it, including attached file
references. Confirmed. Submit empties the saved draft and keeps the queue only in the open pane. Selecting another
session destroys that pane. Reopening starts with an empty queue. R-ATSYP promises delivery in order. R-F8PMQ currently
protects only drafts.

Keep the queue with the session. Deliver messages in order when ready, even while you’re looking elsewhere.

**Acceptance criteria**

Keep unsent work per session and run across selection changes. Test an actual session switch and ordered delivery once
ready, including while another session is selected. Never resend previously dispatched work.

**Approach**

Keep the existing unsent queue owned by the session and run while the view is unmounted. Keep the existing stream and
sender only while work needs them. A hidden session neither accepts keyboard input nor marks output read. Reuse the same
attachment on return. Release after settlement and respect full UI resets.

A full UI reset still retires the connection. Test switching back during a send, disconnection, reset and a late
callback. Avoid a durable outbox or any competing attachment.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/direct-agents.md`.

Reuse the work from PR 02.

### PR 04 — Keep a missing message readable

`trailing-slash-recovery-notice.md` · Implementation and regression coverage

After reconnecting with another draft open, a direct agent’s unconfirmed prompt appears in a warning. Trying an
unavailable model or effort removes it. Confirmed. In view.rs the missing send leaves history. The pinned warning shows
up to two wrapped lines and exposes the full first line to accessibility tools. Local refusal deletes it. R-A70GF
requires the warning but leaves its lifetime open.

Show the two warnings separately so the message stays available.

**Acceptance criteria**

Show both notices independently beside the editor. Test refusal with a new draft and scrolled transcript so neither
message hides the other.

**Approach**

Keep recovery and refusal notices independent of scrolling near the editor. Keep the delivery warning separate from
temporary settings feedback in the existing area beside the editor.

Use the existing controls and layout. The example below illustrates the agreed information and placement.

```text
Delivery uncertain   “Check the release notes”
Couldn’t change the model.
› Continue editing this draft
```

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`.

### PR 05 — Protect queued work from a held key

`trailing-held-escape-retracts.md` · Implementation and regression coverage

In the direct-agent editor one held Escape can remove several prompts, then cancel a turn. Held Ctrl+C can clear a draft
and then interrupt. Confirmed in source. Wayland emits repeats. Neither editor shortcut filters them, and the dialog
dismissal guard doesn’t apply. R-DBDAA says one prompt per Escape press. Extending that protection to Ctrl+C needs a
scope decision.

Require a fresh press for each removal or interruption. Keep ordinary copying and typing unchanged.

**Acceptance criteria**

Ignore repeats for these two editor actions. Test both held and fresh presses, keeping ordinary copy and menu behavior
intact.

**Approach**

Ignore repeated keys only for the two destructive editor operations. Keep intentional fresh interruptions available.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/harness-antigravity.md`,
`CONTRACT/keyboard-focus.md`.

Reuse the work from PR 01.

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
get the required cold read, push the records, use `queue block queued-prompt-delivery --claim <id> --question <file>`
and close under step 12. In a drain, continue with other eligible plans. Never ask in conversation, even to offer
optional work. Put things to know and possible follow-ups in the report. A review or log entry cannot authorize a
change. If scope shrinks, remove the excluded work and its gates.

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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-queued-prompt-delivery-watchdog.json` in
the executing checkout's parent directory, outside records. Log the handles, delivery method, watched paths and status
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
outcome one commit and one draft PR. Use `plan/queued-prompt-delivery/<nn>-<short-name>` with the two-digit number below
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

- 01, 05 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- 01, 02, 05 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives
  specific remote-host safeguards.
- 01, 02, 03, 05 · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and
  setting changes alone do not clear blocked.
- 01, 02, 03, 05 · R-8XZ82 — Preserve session-specific attention evidence and the existing active-window rules.
- All · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent surface.
- All · R-E29QB — Keep direct prompt editor behavior separate from raw terminals and shell tabs.
- All · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted bytes. Warn for each missing
  input and never replay a discard on a guess.
- 01, 02, 03, 04 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on replacement.
  Never trim pending asks or held prompts to fit a snapshot.
- 01, 02, 03, 05 · R-HCKBW — Hold attachment ownership through input. Cancel acts once per current turn, safely doing
  nothing if none is open.
- 01, 02, 03 · R-S4ME6 — Release held prompts in order only when eligible. Respect permission, cancel and clear holds.
  Preserve running tools across a mid-turn prompt and ignore the old answer.
- 01, 02, 03, 05 · R-KAMR0 — Direct prompt, answer, cancel and clear count as attention. Draft changes and mode changes
  alone do not.
- 01 · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named exceptions.
- 01 · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve specific
  protections.
- 01 · R-YT23K — Enforce named guards even against early input.
- 01, 05 · R-Y35VV — Keep editor keys with the surface apart from the defined ask and slash-menu handling.
- 01, 05 · R-REG31 — Keep the post-dialog Escape guard.
- All · R-QHC43 — Keep menu, command and clear semantics. A dispatched built-in clear discards locally, a processed one
  discards at the host, and each reports its own counts. Retain chips and do not resend on a guess.
- All · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- All · R-T2TN6 — Verify GUI behavior without manual interaction.
- All · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 02, 03 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 01 · R-BN9KY — Treat remote data and agent text as untrusted and preserve existing redaction.
- 01, 03 · R-48XTJ — Use the mapped exhaustive harness and provider decisions. Keep shared behavior independent of named
  harnesses.
- 01, 02 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its
  initiating control.
- 01 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user saw an
  action.
- 01 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 01, 02, 03, 05 · R-7SXR6 — Mid-turn prompts wait for permission answers. Commands carry across turns and cancel with
  the turn.
- 01, 05 · R-B6QNX — Preserve the 500 ms after-layer Escape guard and menu priority.
- 01, 02, 03 · R-MG4R6 — Keep stream fields vendor-neutral, phase distinct from activity and the Restart separator
  unchanged.
- 01, 03 · R-6A50T — Begin each attach with one bounded snapshot. Keep phase, pending permissions, held prompts, prompt
  and turn adjacency, and load-replay distinctions.
- 01, 03 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty
  exception and name the first unsent prompt on failure.
- 01, 02, 04, 05 · R-89Q4W — Keep FIFO sending gated by a live usable attachment, agent readiness, pending asks, held
  sends, turn eligibility and one outstanding prompt.
- 01, 04, 05 · R-51AQN — Only user edits open the menu. Preserve identity through choices, refuse unsafe clear
  substitution, keep chips and disclose actual discards.
- 01 · R-F20D9 — Preserve drawer limits, distinct pending and warning states, readiness and closed-surface behavior.
- 01, 05 · R-BWGME — Separate queue discard from fresh conversation. Preserve prompts held during setup and never replay
  the initial prompt.
- 01 · R-17VXP — Keep the repeat-filtering declaration central for shortcut actions.
- 01, 05 · R-R94TA — Consume ignored repeats without passing them to another action.
- 01, 05 · R-AMSNJ — Keep bare printable keys out of text-field key bindings.
- 01, 05 · R-BKMZE — Equivalent buttons and keys share the same action.
- 01 · R-XRNS6 — A key or click may act before a frame shows an arriving background update, but destructive
  confirmations and launches that retire a session act only on the action and consent already shown.
- 02, 04 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow
  local log-only exception.
- 02 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution or
  secret delivery.
- 02 · R-48XTJ — Keep any harness or provider decisions in exhaustive dispatch at the designated owners.
- 02, 03 · R-S6GA7 — Accepted mutations remain server-owned through client loss. Unsent prompts are distinct from
  accepted work.
- 02 · R-RVEBF — Update materialized database representations together in one transaction.
- 02, 03 · R-Y06B7 — The supervisor owns the session, terminals and direct-agent host. Client and helm loss leave the
  session intact.
- 02 · R-VVQ91 — Session metadata including captured conversation identity lives durably with its supervisor.
- 02, 03 · R-KNJ10 — A re-added host has a different UUID. Retarget and adoption keep the entry.
- 02, 03, 04 · R-CD77R — Bind session-specific state to its own entry and session.
- 02, 03 · R-7P4ZT — Use the host and session pair. Identical bare IDs on different entries are independent.
- 02, 03 · R-46MDH — Selecting another session does not itself withdraw this session's alerts.
- 02 · R-JS9B1 — Peers on the same protocol must interoperate. Gate incompatible wire changes by version.
- 02 · R-HECB1 — After a protocol bump, require an update for older supervisors.
- 02 · R-7H7DZ — Explain any incompatibility at connection clearly.
- 02 · R-5V0X2 — Do not decode or shim other supervisor protocol versions, including in tests.
- 02 · R-8F135 — Keep helm and supervisor data exchange in the proto seam.
- 02 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 02 · R-5519D — A supervisor restart must leave running sessions intact.
- 02 · R-4EKRW — Reattach intact sessions when the supervisor returns.
- 02, 03 · R-4DZA6 — Keep relay messages whole, unchanged, at most 1 MiB outbound and 64 KiB inbound. Helm does not
  inspect content.
- 02, 03 · R-9Z1BY — Preserve helm-owned stream flow control.
- 02, 03 · R-G31KT — Retain events across pauses or recover through reattachment and snapshot when backlog is exceeded.
- 02, 03 · R-QFYPG — Only ordinary displacing attaches under the view lease are available.
- 02, 03 · R-CQ5K5 — Keep one viewer per session.
- 02, 03 · R-BGYHC — A displaced window cannot send or reattach.
- 02 · R-TK73X — Carry the previous transcript with a separator or use the agent's own replay instead.
- 02 · R-RG0ME — Named Restart with still checks stop permission and lifecycle.
- 02 · R-VYRDE — Restart launches a fresh agent host.
- 02, 03 · R-D81RN — The helm owns host registration and cached views. The supervisor is authoritative for live runs.
- 02, 03 · R-GQR9N — Client or helm loss does not end the session. Preserve the single-UI model.
- 02, 03 · R-CZJE4 — Keep ordinary failures local to the affected host or session.
- 02, 03 · R-N7GHQ — Do not stall terminals, status, listing, host removal or other hosts behind slow work.
- 02, 03 · R-QRXHP — Reconnect overlap must preserve distinct per-connection state and authority.
- 02, 03 · R-VRJGZ — Keep the existing per-view lease and displacement semantics when draining a queue in the
  background.
- 02 · R-D2PVJ — An aborted relaunch restores kind and address together. Do not conflate the row's generation with the
  host actually running.
- 02 · R-AE47K — Read and adopt all older checkpoint formats. A frozen body change needs a new number and permanent
  golden fixtures beside the old ones.
- 02, 03 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep counts,
  preserve later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- 02 · R-KMFRF — Validate Info, host role, session, permissible generation and a real checkpoint. A definitive rollback
  can retain an older host.
- 02, 03 · R-05KGH — Take snapshot and receiver together. Re-adoption or transcript replacement ends old receivers,
  including the required clear and discard cases.
- 02 · R-BQ832 — Preserve matched restart target and carried transcript, refusal on uncertainty, settlement of all
  unheld launches before replacement, rollback behavior and surviving tabs.
- 02, 03 · R-KD04V — A whole UI reset drops unsaved state without replay.
- 02, 03 · R-2N7QS — A whole UI reset has only the generic report, with no per-action reconciliation.
- 02, 03 · R-D7EJM — An unselected session in an active UI differs from a displaced UI, which goes wholly inert.
- 02, 04 · R-R6TZG — Expose all consent, warning and status text to assistive technology.
- 02, 03, 04 · R-V4P1S — After the user moves on a late result moves no focus and opens nothing, subject to the Replace
  exception.
- 02, 03, 04 · R-GF2M4 — Unsolicited requests or notices never take focus or open over the user's work.
- 02 · R-9V7NV — Show external session changes automatically.
- 02 · R-0B625 — Keep named Restart with available for resumable direct launches without a captured ID.
- 02, 04 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and accessible text.
- 02, 03 · R-0STE1 — Keep readiness tied to this run's actual setup and expose failed setup.
- 02, 03 · R-PGWZB — A completed upload is a removable chip carried by its intended prompt.
- 02, 03, 04 · R-EDBS2 — Never lose a failed upload silently.
- 02, 03, 04 · R-M97AP — Keep warnings in existing styles and surfaces.
- 02, 03 · R-9CBSD — Test focus-listener reactions in an activated in-process window.
- 02, 03 · R-4K6V3 — Keep handles for pending work. Feature tasks cannot detach.
- 02, 03 · R-8MRC4 — GUI work uses GPUI's executor and shared time without new threads or clock reads.
- 02, 03 · R-S6WTM — Keep runtime network I/O in the helm client.
- 02, 03 · R-BHMV9 — Treat new relied-on supervisor behavior and fields as incompatible even if an older decoder would
  ignore them.
- 02, 03 · R-62WE3 — Once shipped, a protocol version takes only harmless additive changes.
- 02, 03 · R-GHG95 — An additive field must have a harmless decode default and be safe to ignore.
- 02, 03 · R-AF6SM — Refuse incompatible supervisor protocols at handshake before transfer. Build skew alone is allowed.
- 02, 03 · R-C8037 — Scope sessions to host entry plus bare ID and keep public references qualified.
- 02 · R-DRQ71 — Keep checks specific to the affected operations. Avoid a generic server precondition protocol.
- 02, 03 · R-W3HK1 — Use one tagged JSON object per data frame, retaining versioned decode semantics.
- 02, 03 · R-77XBE — Bound IDs, labels and lists before use and reject malformed direct-stream messages.
- 02, 03 · R-7KWMV — Keep output at most 1 MiB, input 64 KiB and each encoded prompt 60 KiB at both ends.
- 02, 03 · R-MQ6EB — Carry at most 32 absolute host paths, each at most 4096 bytes without controls.
- 02, 03 · R-BXCXR — Preserve exhaustive variant coverage, samples and pinned round trips for changed stream shapes.
- 02, 03 · R-APDH7 — Keep network I/O and its runtime in the helm client.
- 02, 03 · R-GTBE3 — Keep one independently reconnecting stream per direct-agent surface.
- 02, 03 · R-FCWQN — Preserve the existing reconnect ladder and its refusal and fault exceptions.
- 02, 03 · R-PFA82 — Bind callbacks, workers and transient state to one UI session. Reset drops them before the new
  snapshot.
- 02, 03 · R-XBJDM — Displacement tears down even an offscreen stream and its reconnect worker.
- 02, 03 · R-J76YW — A UI reset closes layers and discards unsaved drafts.
- 02, 03 · R-WZMRH — Keep the direct-agent stream model out of the shared pushed-state store and view cache.
- 02 · R-CZFGC — Keep one stream per surface and shared session tunnels. An inert surface sends nothing.
- 02, 03 · R-48NJ4 — Enforce a single initial snapshot, retaining existing protocol-fault handling.
- 02, 04 · R-67S0N — Escape agent values in all visible and accessible text. Insert only escaped command and choice
  names into the editor.
- 02, 03, 04 · R-F20D9 — Keep drawer bodies capped at 12 lines with the hidden count. Preserve queue states and separate
  discard, delivery and upload notices.
- 02, 03, 04 · R-1S9PD — Count uploads and chips once, send only completed chip paths and leave outstanding uploads for
  the next draft. Keep failures visible.
- 02, 03 · R-F8PMQ — Keep drafts and chips per UI session and session key. Browsing history leaves the underlying draft
  intact.
- 02 · R-1RGP7 — Use pause and resume, never shed agent events to fit.
- 02 · R-BHA03 — Escape and isolate all host text through one element.
- 02 · R-7KPFS — Keep raw host text typed from decode onward.
- 02, 04 · R-3K9DF — Use plain stretches for actions, raw values for identity and escaped text for display.
- 02 · R-07RYQ — Escape hidden and direction controls across non-terminal display and accessibility surfaces.
- 02, 04 · R-V21EK — Isolate each host value from adjacent words.
- 02, 03 · R-2EFTN — Respect host-lifetime input positions and ordering across connections.
- 02, 03 · R-97RYH — Report every action or cover it with the generic reset notice.
- 02, 03 · R-HTCR3 — Ordinary direct stream reconnect does not reset the UI.
- 03 · R-7NVTN — No new startup sweep, interprocess lock or ownership marker.
- 03 · R-0GZCQ — Surface actionable failures and keep failed dialogs from appearing successful. Preserve explicit
  best-effort exceptions, including local cleanup logging.
- 03 · R-YDC47 — Work the helm already accepted continues through a reset.
- 03 · R-0HQSX — Keep the transcript after exit, Stop or protocol failure and replace the prompt editor with status.
- 03, 04, 05 · R-ATSYP — Keep prompt order, startup waiting, the harness-specific mid-turn rule and the existing clear
  and uncertain-send boundaries.
- 03 · R-FSQB0 — Allow typing while uploading. Add the chip when upload succeeds.
- 03 · R-RXT95 — Keep mounting and reachability keyed to the current session and connection. A hidden queue cannot make
  an inert pane active.
- 03 · R-1RGP7 — Do not drop agent output to relieve backpressure. Preserve attachment pause and recovery semantics.
- 03, 04 · R-Q76YA — Preserve follow mode, reader position and the new-line count across folds, trims and reconnects.
- 03 · R-2N1JJ — Keep waits local to the affected host and avoid extra machinery for slowness alone.
- 03 · R-DYVZK — Keep notices for uploads cut off by leaving the session.
- 04 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 04 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and links.
- 04 · R-7KPFS — Keep decoded host values typed as HostText.
- 04 · R-N9C6S — Compose host values with app wording through HostSentence.
- 04, 05 · R-X9JFN — Use the slash menu's never-focus popover.
- 04 · R-JARBF — Preserve the menu's room above the editor and ask bar and withhold it if too little fits.
- 04 · R-VE9DD — Use real text layout when testing clipping, wrapping, truncation or grid geometry.
- 04 · R-7Q1B1 — Let keyboard users scroll the full permission title and details with answers in place. Keep transcript
  and editor navigation.
- 04 · R-P8XKC — Keep Enter's context-dependent behavior and Shift+Enter line breaks. Preserve literal prompts and the
  dedicated choice protections.
- 04 · R-MQ6EB — Keep attachment count, path and prompt constraints.
- 04 · R-NJES0 — Keep controls labelled, with roles and hover help.
- 04 · R-BWGME — Keep deliberate clear semantics, refusal conditions and queue counts. No user message is sent twice.
- 05 · R-8GH0R — Retain a single drawn focus target after each test step under the existing modal rules.
- 05 · R-TJPYT — Keep the existing cross-focus repeat guard independent of same-focus shortcut checks.
- 05 · R-17VXP — Keep repeat-ignoring bound actions in the one actions list and unbound editor checks in their
  listeners.
- 05 · R-A70GF — Never auto-resend. Settle one outstanding send from the snapshot and preserve recovery notices.
- 05 · R-S4ME6 — Never send through a pending permission or prior cancel. Preserve carried tool calls across mid-turn
  sends.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-ATSYP in `CONTRACT/direct-agents.md`

Current wording at planning

> Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or the turn
> ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets each one typed while it
> works at once, in order, ending its open turn there (exception in detail); `Esc` in an empty editor drops the last
> queued prompt or cancels the running turn. The built-in `/clear` discards waiting prompts as described in R-QHC43.

Wording approved by the maintainer for this case

> With the editor empty, Escape retracts the last displayed waiting prompt only if it is still last. A stale retraction
> does nothing. When no local queue is shown or pending, Escape can still interrupt a turn before it appears.

#### PR 01 · R-DBDAA in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> Escape takes back one local prompt per press.

Planned wording for this case

> Escape retracts only the newest local prompt shown for that press and only while it remains the newest. If the
> displayed retraction has gone stale, ignore the press. Never reinterpret it as an interrupt. Preserve the early
> interrupt cases when no displayed retraction intervenes.

#### PR 02 · R-ATSYP in `CONTRACT/direct-agents.md`

Current wording at planning

> Prompts typed while the agent is starting or working queue locally and are sent in order once it is ready or the turn
> ends, except that an agent that takes a prompt mid-turn (its harness part says which) gets each one typed while it
> works at once, in order, ending its open turn there (exception in detail); `Esc` in an empty editor drops the last
> queued prompt or cancels the running turn. The built-in `/clear` discards waiting prompts as described in R-QHC43.

Wording approved by the maintainer for this case

> Prompts and attachments waiting in the app belong to one run. They survive an ordinary reconnect to that run. If
> another run replaces it, Farhelm warns and never sends them to the replacement.

#### PR 02 · R-6A50T in `crates/farhelm-proto/src/direct_agent/CONTRACT.md`

Current wording at planning

> The snapshot holds the session's phase (R-MG4R6)

Planned wording for this case

> The snapshot identifies the run across reattachments and distinguishes a replacement even without transcript history.
> It holds the session's phase (R-MG4R6)

#### PR 02 · R-A70GF in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> A prompt still waiting when the agent ends, when its protocol session fails to set up, or when Farhelm loses its
> connection to it is dropped

Planned wording for this case

> Waiting prompts and their attachments belong to one run. Reattaching to that run keeps them eligible. A replacement
> drops the previous run's waiting prompts with a warning, even if history lacks a Restart separator. A prompt still
> waiting when the agent ends, fails to set up or loses its protocol session is likewise dropped

#### PR 03 · R-CZFGC in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> The view opens its stream at once and closes it when the session retires; nothing else opens a stream for it.

Planned wording for this case

> The surface uses one stream. Changing selection keeps its owner available to deliver and settle submitted work for
> that session and run even after the pane unmounts. Reopening reuses that owner. A UI-session reset or displacement
> still retires it.

#### PR 03 · R-89Q4W in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> a prompt typed then waits in the editor's queue, where the user sees it and `Esc` can take it back, rather than at the
> supervisor

Planned wording for this case

> a prompt typed then waits locally under its UI session, session key and run. The editor shows it and lets Escape take
> it back while selected. Selection changes alone do not suspend delivery when the ordinary send conditions are met

#### PR 04 · R-A70GF in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> when the editor holds a draft, and the user decides whether to send it again.

Planned wording for this case

> when the editor holds a draft, and the user decides whether to send it again. A later refusal and the recovery note
> remain independently readable beside the editor even with the transcript scrolled away.

#### PR 05 · R-DBDAA in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> Ctrl+C leaves that queue alone.

Planned wording for this case

> Ctrl+C leaves that queue alone. Each retraction, draft clear or interrupt needs a fresh press. Keep ordinary copying,
> menu handling and typing unchanged.

### Concern checks

- 01, 03, 04, 05 · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- 01, 04, 05 · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- 01, 04, 05 · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts
  still apply.
- 01, 02, 03, 05 · No new outbound service, credential flow, trust decision or destructive action. This covers existing
  actions and their preconditions under the consent and interaction rules.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02 · R-3BX7G — Yes. The supervisor must carry or enforce the relevant evidence. Check the protocol, grid, direct_agent
  and launch contracts, agent-relay, agent-credentials and durability-and-upgrades. Update affected fixtures and version
  incompatible changes.
- 02, 03 · R-QMPWJ — Depends on the implementation. Resolve before choosing a representation. Check older live sessions
  against running-sessions, the terminal and agent host contracts, supervisor direct_agent and durability-and-upgrades.
  Missing evidence cannot authorize an action.
- 02, 03 · No change to taught CLI commands or terminal input and output. The affected integration uses the direct agent
  protocol.
- 04 · No new outbound service, credential flow, trust decision or destructive action. No additional authority is
  required.

## Release note

No release note needed.
