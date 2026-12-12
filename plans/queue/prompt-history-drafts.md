# Restore commands, drafts and uploads correctly

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/prompt-history-drafts` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Keep the original spelling, draft and files while moving through history.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

Requires `slash-command-selection` on main before execution. Build on the work that landed.

## Stack in execution order

### PR 01 — Show the entire recalled command name

`trailing-slash-hidden-recall.md` · Implementation and regression coverage

Direct agents can offer multiword commands. After a click, recalling the prompt or recovering it on reconnect can put
invisible or direction-changing characters in the editor. Confirmed. ACP accepts spaces and Unicode formatting
characters. The menu sends the whole name, but slash.rs escapes only the first word on both return paths, even after
withdrawal. R-07RYQ and R-3K9DF cover the whole name.

Show hidden characters throughout the whole command when it returns to the editor.

**Acceptance criteria**

Keep the full command name separate from arguments. Test both return paths after withdrawal and handle older history
safely when the boundary is unknown.

**Approach**

Retain command name boundaries with restored draft data. If ambiguous, leave literal. Restore the complete command name
with the same prompt metadata. Treat uncertain old text as literal and show escapes safely.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
`crates/farhelm-proto/src/direct_agent.rs`, `CONTRACT/security.md`, `crates/farhelm-proto/src/text.rs`.

Reuse the work from `slash-command-selection` (Retry a message without clearing the queue).

### PR 02 — Distinguish commands that look alike

`trailing-slash-literal-escape.md` · Implementation and regression coverage

A direct agent can offer both a name containing an invisible character and one containing its literal escape notation.
Recalling the literal one and pressing Enter sends the other. Confirmed. The menu distinguishes both, but view.rs mixes
raw prompts with already escaped Ctrl+C drafts. To avoid double escaping, slash.rs leaves the literal opener unchanged
and then matches the other name. R-51AQN protects already escaped entries only.

Remember which text was original and which was added for display.

**Acceptance criteria**

Distinguish raw and displayed history. Escape once and test both names through recall, reconnect and Ctrl+C under
R-3K9DF.

**Approach**

Distinguish display spelling from raw name at recall, reconnect and copy-back. Use the same name boundary and text
source on each return path.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `crates/farhelm-proto/src/text.rs`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `CONTRACT/security.md`.

Reuse the work from PR 01.

### PR 03 — Keep the original draft while recalling settings

`trailing-recalled-command-draft.md` · Implementation and regression coverage

Recall a bare /model or /effort, press Enter, then Down. Your text returns, but switching sessions can bring back the
command instead. Confirmed. Completing a recalled setting saves it while history browsing continues. Down restores only
the display. In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ says “A history walk shows entries without
touching the kept draft, so leaving the walk restores what the user had typed.”

**Acceptance criteria**

Keep the original draft while browsing, including during command completion. Test Down and reopening without another
edit.

**Approach**

Separate the saved draft from completion while browsing history. Preserve ordinary editing of recalled unsent settings
drafts.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Keep the text being edited before the history walk together with its current chips.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `crates/gui/farhelm-gui/src/drafts.rs`.

Reuse the work from `slash-command-selection` (Retry a message without clearing the queue).

### PR 04 — Keep the original draft when an upload finishes

`trailing-startup-history-upload.md` · Implementation and regression coverage

While a direct agent starts, look back at a queued prompt. If setup fails and a file finishes uploading, switching
sessions can lose your separate draft. Confirmed. Setup failure hides the editor. The upload saves the recalled text
with the file. In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ says “A history walk shows entries
without touching the kept draft, so leaving the walk restores what the user had typed.”

**Acceptance criteria**

Save the chip with the original draft while browsing. Test late success after failure and reopening.

**Approach**

Route the late upload result to the underlying draft while browsing. Use the existing original draft as the target for
an upload completion.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Keep the text being edited before the history walk together with its current chips.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`.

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
get the required cold read, push the records, use `queue block prompt-history-drafts --claim <id> --question <file>` and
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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-prompt-history-drafts-watchdog.json` in the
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
outcome one commit and one draft PR. Use `plan/prompt-history-drafts/<nn>-<short-name>` with the two-digit number below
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

- 01, 02 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution
  or secret delivery.
- 01, 02 · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives
  specific remote-host safeguards.
- All · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and setting
  changes alone do not clear blocked.
- All · R-8XZ82 — Preserve session-specific attention evidence and the existing active-window rules.
- All · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent surface.
- 01, 02 · R-A2BX8 — Keep old direct checkpoints readable under their permanent compatibility contract.
- 01, 02 · R-4DZA6 — Keep relay messages whole, unchanged, at most 1 MiB outbound and 64 KiB inbound. Helm does not
  inspect content.
- All · R-E29QB — Keep direct prompt editor behavior separate from raw terminals and shell tabs.
- All · R-KD04V — A whole UI reset drops unsaved state without replay.
- 01, 02 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 01, 02 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and links.
- 01, 02 · R-7KPFS — Keep decoded host values typed as HostText.
- 01, 02 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and accessible text.
- All · R-QHC43 — Keep menu, command and clear semantics. A dispatched built-in clear discards locally, a processed one
  discards at the host, and each reports its own counts. Retain chips and do not resend on a guess.
- 01, 02, 03 · R-X9JFN — Use the slash menu's never-focus popover.
- All · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- All · R-T2TN6 — Verify GUI behavior without manual interaction.
- All · R-T7BJX — For in-process tests flush outside updates and render before querying.
- All · R-PFA82 — Bind callbacks, workers and transient state to one UI session. Reset drops them before the new
  snapshot.
- All · R-J76YW — A UI reset closes layers and discards unsaved drafts.
- 01, 02, 04 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related uncertainty
  exception and name the first unsent prompt on failure.
- 01, 02, 03 · R-P8XKC — Keep Enter's context-dependent behavior and Shift+Enter line breaks. Preserve literal prompts
  and the dedicated choice protections.
- All · R-F8PMQ — Keep drafts and chips per UI session and session key. Browsing history leaves the underlying draft
  intact.
- 01, 02, 03 · R-V21EK — Isolate each host value from adjacent words.
- 01, 02 · R-RBT5F — A refresh preserves text, caret and focus.
- 02 · R-3K9DF — Use only untouched plain stretches for links. Keep escaped editor display separate from raw operations
  and decode a genuine completion only as the exception permits.
- 02, 03 · R-67S0N — Escape agent values in all visible and accessible text. Insert only escaped command and choice
  names into the editor.
- 02, 03 · R-51AQN — Only user edits open the menu. Preserve identity through choices, refuse unsafe clear substitution,
  keep chips and disclose actual discards.
- 03, 04 · R-CD77R — Bind session-specific state to its own entry and session.
- 03, 04 · R-7P4ZT — Use the host and session pair. Identical bare IDs on different entries are independent.
- 03, 04 · R-KAMR0 — Direct prompt, answer, cancel and clear count as attention. Draft changes and mode changes alone do
  not.
- 03 · R-Y35VV — Keep editor keys with the surface apart from the defined ask and slash-menu handling.
- 03, 04 · R-RBT5F — Refreshes leave the user's draft, caret and focus intact.
- 03 · R-JARBF — Preserve the menu's room above the editor and ask bar and withhold it if too little fits.
- 03 · R-1A6DV — Drive option rows from the editor without taking focus.
- 03 · R-8GH0R — Retain a single drawn focus target after each test step under the existing modal rules.
- 03 · R-07RYQ — Escape hidden and direction controls across non-terminal display and accessibility surfaces.
- 03 · R-BHA03 — Keep untrusted values in the single shared escaped, isolated renderer.
- 03 · R-3K9DF — Separate escaped display from raw values or plain stretches used for actions.
- 03 · R-MQ6EB — Keep attachment count, path and prompt constraints.
- 03 · R-A70GF — Never silently resend. Preserve the distinction between local queues, held work and an uncertain
  dispatched send.
- 03 · R-TVR0D — Escape all agent and host text on the direct surface.
- 03, 04 · R-67WK1 — Pushed changes must leave touched draft fields alone.
- 03, 04 · R-EKDXV — Keep transfers independent and report failure without automatic retry.
- 04 · R-0GZCQ — Show actionable failures and keep failed dialogs from appearing successful. Preserve the narrow local
  log-only exception.
- 04 · R-KNJ10 — A re-added host has a different UUID. Retarget and adoption keep the entry.
- 04 · R-N0Z5E — Use runtime status. A failed direct run stays Error even after exit, an unfinished clear stays Idle,
  and an unadopted run is Unknown.
- 04 · R-ZE9PQ — Use coherent snapshot then live events, correct phase ordering and reattach on replacement. Never trim
  pending asks or held prompts to fit a snapshot.
- 04 · R-0STE1 — Keep readiness tied to this run's actual setup and expose failed setup.
- 04 · R-0HQSX — Keep the transcript after exit, Stop or protocol failure and replace the prompt editor with status.
- 04 · R-PGWZB — A completed upload is a removable chip carried by its intended prompt.
- 04 · R-FSQB0 — Allow typing while uploading. Add the chip when upload succeeds.
- 04 · R-EDBS2 — Never lose a failed upload silently.
- 04 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 04 · R-MQ6EB — Carry at most 32 absolute host paths, each at most 4096 bytes without controls.
- 04 · R-F20D9 — Keep drawer bodies capped at 12 lines with the hidden count. Preserve queue states and separate
  discard, delivery and upload notices.
- 04 · R-1S9PD — Count uploads and chips once, send only completed chip paths and leave outstanding uploads for the next
  draft. Keep failures visible.
- 04 · R-P8XKC — Respect Enter semantics and selection exceptions, literal prompt text and Shift+Enter.
- 04 · R-69QAJ — Do not publish or attach truncated upload results.
- 04 · R-YWXPG — Keep published files atomic and non-clobbering.
- 04 · R-3K9DF — Preserve raw values and safe plain stretches. Translate intact completed or restored names only with
  known provenance and current advertisement.
- 04 · R-ATSYP — Preserve ordered local delivery and the exception for mid-turn prompts. Retract only waiting work.
- 04 · R-X9JFN — A slash menu remains a never-focus popover.
- 04 · R-DYVZK — Keep notices for uploads cut off by leaving the session.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-3K9DF in `crates/gui/farhelm-gui/src/components/CONTRACT.md`

Current wording at planning

> an escaped spelling never becomes a saved value.

Planned wording for this case

> an escaped spelling never becomes a saved value. A direct agent's prompt editor shows completed and restored command
> names escaped and sends them under the exception in detail.

#### PR 01 · R-67S0N in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> a leading `/word` holding an invisible or direction-changing character

Planned wording for this case

> the entire leading command name, including words after spaces, with invisible or direction-changing characters

#### PR 01 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> a leading `/word` that holds an invisible or direction-changing character escaped, as Tab writes a command's name,
> whether or not the agent still advertises it; an entry already in that spelling stays as it is, since escaping is not
> idempotent.

Planned wording for this case

> the complete command name escaped once, including after withdrawal. Distinguish raw names from already displayed
> drafts and keep arguments separate. If older history cannot prove the boundary, display hidden characters safely
> without guessing a command identity.

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- All · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 01, 02 · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority
  limited to the intended target under the security and agent integration contracts.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 03, 04 · No new outbound service, credential flow, trust decision or destructive action. No additional authority is
  required.

## Release note

No release note needed.
