# Run only the command the user chose

## Start and resume

First check that the nearest Git worktree or jj workspace containing the session (a Git file counts) has a remote for
the Farhelm repository on GitHub. Compare the host, owner and repository to the queue's GitHub project by SSH or HTTPS,
ignoring a trailing `.git`. The planning checkout has root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If the
remote check fails, write nothing, including the log. Report that the goal needs a Farhelm checkout. Never try an
enclosing checkout. All project paths are relative to this checkout.

Use `plans/AGENTS.md` and the executor reading list. This goal runs in the checkout the executing session runs in, under
the claim protocol in `plans/.agents/executing.md`, steps 1–12. After claim, resolve `log.md` under the directory
printed by `cargo xtask records path plan/slash-command-selection` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` with that absolute log path. If there is prior work, read the entire log, notes and Decisions,
reconcile the record against the working copy and open PRs and complete the step 7 resume check before continuing. No
prior work means a fresh start. Log every consequential choice as DECISION with its reason and alternatives.

## Goal and settled scope

Distinguish typed text from selected commands and keep menu choices tied to the displayed row.

Execute only the listed headings in `TRIAGE_OUTCOMES.md` under `review_feedback_queue/.agents/execute-outcomes.md`. Read
the matching reports in `review_feedback_queue/`. State the order below before starting. The latest Decisions govern
revisions.

Requires `permission-request-integrity` on main before execution. Build on the work that landed.

## Stack in execution order

### PR 01 — Remember a command completed with Tab

`trailing-slash-tab-clear.md` · Implementation and regression coverage

In a direct session, completing an agent command named clear with trailing whitespace and pressing Enter can discard
queued prompts. Confirmed in code. The supervisor accepts trailing spaces. Tab compares exact names, closes the menu and
forgets the selection. Enter trims spaces and runs Farhelm’s /clear. Actual vendor use is unverified.

Make Tab followed by Enter do what clicking that command does.

**Acceptance criteria**

Clarify R-P8XKC and R-51AQN so completion keeps the agent command’s identity until edited. Test that Tab then Enter
sends the same prompt as clicking the row and preserves queued work.

**Approach**

Retain selected command identity on Tab in the existing draft until edited. Keep the selected name, its boundary and the
source of the spelling in the existing editor state. Editing the command invalidates that selection.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`,
`crates/farhelm-proto/src/direct_agent.rs`, `CONTRACT/direct-agents.md`,
`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/global.md`, `crates/farhelm-proto/src/text.rs`.

Reuse the work from `permission-request-integrity` (Send an attachment without granting permission).

### PR 02 — Send pasted commands exactly as written

`trailing-slash-pasted-command.md` · Implementation and regression coverage

Pasting a slash prompt into a direct agent can turn literal notation into hidden characters on Enter, even across
multiple lines without selecting a command. Confirmed. Multiline text closes the menu, but slash.rs still matches the
first word against advertised spellings and substitutes the raw name before sending. R-P8XKC promises typed text.
R-3K9DF covers completions and restored commands.

Send pasted and typed text exactly. Translate a displayed command back only when you actually chose it.

**Acceptance criteria**

Track which name Farhelm inserted. Decode only that intact name while advertised. Compare paste and Tab with arguments,
edits and newlines.

**Approach**

Only translate a command token with intact completion provenance. Leave pasted text literal. Only an explicit, intact
selected command may map back to a raw name. Preserve literal typed or pasted tokens and their arguments.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs`, `crates/farhelm-proto/src/text.rs`,
`crates/gui/farhelm-gui/src/components/CONTRACT.md`, `CONTRACT/security.md`.

Reuse the work from PR 01.

### PR 03 — Retry a message without clearing the queue

`trailing-slash-retry-clear.md` · Implementation and regression coverage

A direct agent can advertise its own /clear. Pressing Enter after recovering that prompt on reconnect or recalling it
from history can discard unrelated prompts. Confirmed in code. Both paths restore plain text with the menu closed.
R-P8XKC then treats it as Farhelm’s command, despite R-A70GF offering a resend. A pending permission request can keep
other work queued.

Keep a recovered message as a message until you edit it. Still allow deliberately typing Farhelm’s /clear.

**Acceptance criteria**

Amend R-P8XKC and R-51AQN to keep recovered or recalled prompts as prompts until edited. Test both routes and keep
explicitly typed /clear working.

**Approach**

Keep prompt intent in the existing retry and recall draft restoration paths. Preserve the same distinction in recovery
and prompt history. A recalled unsent draft is different from a previously sent prompt.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `crates/farhelm-supervisor/src/direct_agent/acp.rs`.

Reuse the work from PR 02.

### PR 04 — Keep command choices safe across reconnects

`trailing-slash-inert-clear.md` · Implementation and regression coverage

After you Tab-complete a direct agent’s own /clear, losing and regaining the host can turn Enter into a discard of
queued prompts. Confirmed in code. The unavailable session hides the editor. Its menu treats automatic closure like
dismissal, forgetting the selection while keeping the text. A pending permission request can still hold the queue after
reconnect.

Require a fresh choice if reconnecting lost the selection. Keep the draft and attachments.

**Acceptance criteria**

Clarify R-51AQN and R-P8XKC so automatic closure retains the protection against substituting Farhelm’s /clear. Require a
fresh choice and test that draft, attachments and queue survive.

**Approach**

Preserve the existing explicit-choice protection on automatic menu closure. Keep the draft's explicit-choice requirement
across involuntary closure without changing ordinary dismissal.

Keep sent prompts distinct from unsent drafts recalled after Ctrl+C. Reuse the editor's existing history and draft path.
Preserve command boundaries, spelling and intent where the action needs them.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`.

Reuse the work from PR 03.

### PR 05 — Navigate the commands you saw

`trailing-slash-arrow-clear.md` · Implementation and regression coverage

When a direct agent removes the command below your highlight, quick Down then Enter can discard queued prompts.
Confirmed in code. Down uses the shortened list and wraps to Farhelm’s /clear. Enter trusts that selection before the
screen updates. R-5NHH8 allows early input generally. R-51AQN protects an existing pick but leaves this navigation case
unclear.

Use the rows you saw. If your intended choice has gone away, leave the queue alone.

**Acceptance criteria**

Make R-51AQN explicitly bind navigation to the displayed rows. If the intended row disappeared, refuse the pick and
preserve the queue. Test withdrawal between display and Down.

**Approach**

Bind menu cursor movement to displayed command identity, invalidating a missing choice. Apply the menu's existing row
identity to arrow navigation.

Use the same displayed row identity where available. Preserve deliberate arrow choices without imposing a redraw after
every key.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/helm-connection.md`.

Reuse the work from PR 04.

### PR 06 — Keep an unseen default from clearing work

`trailing-slash-scrolled-clear.md` · Implementation and regression coverage

In a direct session, type / and scroll a long command menu with the wheel. Enter can still clear waiting prompts after
the warning leaves view. Confirmed. The menu scrolls without moving the default highlight. Enter checks room for the
menu as a whole. R-G9KB0 requires ignoring an unseen target. R-P2EH0 exempts only explicit arrow choices.

Require a visible default. Keep Enter working for a choice you explicitly highlighted with the arrow keys.

**Acceptance criteria**

Check the displayed row’s visibility before accepting an automatic highlight. Test wheel scrolling without arrow keys
and preserve explicit arrow choices. The menu needs to distinguish both kinds of highlight.

**Approach**

Consult the displayed viewport for automatic choices. Preserve explicit selections. Track only whether the active choice
is automatic or explicit. Reuse visibility and highlight state.

Use the same displayed row identity where available. Preserve deliberate arrow choices without imposing a redraw after
every key.

Start with `crates/gui/farhelm-gui/src/direct_agent/slash.rs`, `CONTRACT/helm-connection.md`,
`crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `CONTRACT/direct-agents.md`.

Reuse the work from PR 05.

### PR 07 — Cancel a command click after Undo

`trailing-slash-release-undo.md` · Implementation and regression coverage

Press a slash command, undo the edit that replaced your draft, then move slightly and release before redraw. The command
can run and erase the recovered text. Confirmed for that event order in Wayland source. The previous row’s click still
targets the editor after the menu closes. Sending clears both saved text and Undo. Frequency unknown. R-5NHH8 permits
early input, while R-2J825 addresses selection races.

Cancel the click if the menu closed or the draft changed before release.

**Acceptance criteria**

Require the same open menu and unchanged draft through release in R-51AQN. Test Undo during a press and an ordinary
click.

**Approach**

Bind press and release to one live menu choice and unchanged draft. Check the live menu and unchanged editor at release
before invoking the displayed choice.

Use the same displayed row identity where available. Preserve deliberate arrow choices without imposing a redraw after
every key.

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs`, `CONTRACT/helm-connection.md`,
`CONTRACT/keyboard-focus.md`.

Reuse the work from PR 05.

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
get the required cold read, push the records, use `queue block slash-command-selection --claim <id> --question <file>`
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
scode-build-goal skill's `scripts/watchdog` with realpath. Use `farhelm-plan-slash-command-selection-watchdog.json` in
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
outcome one commit and one draft PR. Use `plan/slash-command-selection/<nn>-<short-name>` with the two-digit number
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

- 01, 05, 07 · R-KJ5VF — Controls for the same target and operation share state and behavior, including any pending
  confirmation.
- All · R-569FE — Protect against plausible accidental actions and agent output. Deliberate setup never waives specific
  remote-host safeguards.
- All · R-X79PX — Credit actual prompt, answer, cancellation and clear input to the correct session. Mode and setting
  changes alone do not clear blocked.
- All · R-8XZ82 — Preserve session-specific attention evidence and the existing active-window rules.
- All · R-B9WN9 — Keep structured prompts and permission handling on the direct-agent surface.
- All · R-E29QB — Keep direct prompt editor behavior separate from raw terminals and shell tabs.
- 01, 03, 04, 05, 06 · R-BN9KY — Treat remote content as untrusted and preserve redaction. No unintended local action or
  access to credentials.
- 01, 03, 04, 05, 06, 07 · R-650Q4 — Checkpoint input positions before sending. Retry only provably unaccepted bytes.
  Warn for each missing input and never replay a discard on a guess.
- 01, 03, 04, 05, 06, 07 · R-BWGME — Only a genuine ready-run clear discards held prompts, even on refused opening. Keep
  counts, preserve later work and never repeat the initial prompt. Reset history only for a valid new conversation.
- All · R-KAMR0 — Direct prompt, answer, cancel and clear count as attention. Draft changes and mode changes alone do
  not.
- All · R-Y35VV — Keep editor keys with the surface apart from the defined ask and slash-menu handling.
- 01, 02, 03, 04 · R-07RYQ — Escape all host-controlled display text and accessible names outside raw PTY output.
- 01, 02, 03, 04 · R-BHA03 — Use the shared host-text rendering and direction isolation, including accessible names and
  links.
- 01, 02, 03, 04, 05 · R-TVR0D — Escape every agent-controlled value, including warnings, commands, details and
  accessible text.
- 01, 03, 04 · R-3K9DF — Use only untouched plain stretches for links. Keep escaped editor display separate from raw
  operations and decode a genuine completion only as the exception permits.
- 01, 03, 04, 05, 06, 07 · R-ATSYP — Keep prompt order, startup waiting, the harness-specific mid-turn rule and the
  existing clear and uncertain-send boundaries.
- All · R-QHC43 — Keep menu, command and clear semantics. A dispatched built-in clear discards locally, a processed one
  discards at the host, and each reports its own counts. Retain chips and do not resend on a guess.
- All · R-X9JFN — Use the slash menu's never-focus popover.
- 01, 03, 04, 05, 06, 07 · R-JARBF — Preserve the menu's room above the editor and ask bar and withhold it if too little
  fits.
- 01, 03, 04, 05, 06, 07 · R-1A6DV — Drive option rows from the editor without taking focus.
- All · R-F8C4B — Use the existing owners of focus, layers, questions, work, controls, time and host text.
- All · R-T2TN6 — Verify GUI behavior without manual interaction.
- All · R-T7BJX — For in-process tests flush outside updates and render before querying.
- 01, 03, 04, 05, 06, 07 · R-119V8 — Only dispatching the built-in sends the fieldless new-conversation request.
  Preserve held-prompt discard semantics.
- 01, 02, 03, 04 · R-PFA82 — Bind callbacks, workers and transient state to one UI session. Reset drops them before the
  new snapshot.
- 01, 02, 03, 04 · R-J76YW — A UI reset closes layers and discards unsaved drafts.
- 01, 02, 03, 04 · R-A70GF — Never resend. Settle a cut-off send from the snapshot, preserve the clear-related
  uncertainty exception and name the first unsent prompt on failure.
- 01, 03, 04, 05, 06, 07 · R-89Q4W — Keep FIFO sending gated by a live usable attachment, agent readiness, pending asks,
  held sends, turn eligibility and one outstanding prompt.
- All · R-67S0N — Escape agent values in all visible and accessible text. Insert only escaped command and choice names
  into the editor.
- 01, 03, 04 · R-1S9PD — Count uploads and chips once, send only completed chip paths and leave outstanding uploads for
  the next draft. Keep failures visible.
- 01, 02, 03, 04, 07 · R-F8PMQ — Keep drafts and chips per UI session and session key. Browsing history leaves the
  underlying draft intact.
- 01, 02, 03 · R-V21EK — Isolate each host value from adjacent words.
- 01, 03, 04, 07 · R-MQ6EB — Keep attachment count, path and prompt constraints.
- 01, 03, 04 · R-G9KB0 — Use the target, consent and preconditions of the presented frame, or ignore the input.
- 01, 03, 04, 05, 06, 07 · R-XRNS6 — A late update cannot silently change consent for a destructive operation.
- 01, 02, 03 · R-RBT5F — A refresh preserves text, caret and focus.
- 02 · R-BN9KY — Remote messages and agent text are untrusted. Preserve redaction and prevent unauthorized execution or
  secret delivery.
- 02 · R-DMFXM — Paste ordinary text into the editor as text.
- 02 · R-7KWMV — Keep output at most 1 MiB, input 64 KiB and each encoded prompt 60 KiB at both ends.
- 02, 05, 06, 07 · R-P8XKC — Keep Enter's context-dependent behavior and Shift+Enter line breaks. Preserve literal
  prompts and the dedicated choice protections.
- 02 · R-7KPFS — Keep raw host text typed from decode onward.
- 02 · R-BWGME — Clear discards only waiting prompts at each side, retains later work and switches conversations only
  after a valid reply. Preserve failed-opening, gap and guarding rules.
- 03, 04, 06 · R-KJ5VF — Give equivalent controls for one target the same action and confirmation state.
- 03, 04 · R-KD04V — A whole UI reset drops unsaved state without replay.
- 04 · R-0GZCQ — Explain failures concretely and preserve the distinction between an unsuccessful action and failure
  after it succeeded.
- 04, 07 · R-RBT5F — Refreshes leave the user's draft, caret and focus intact.
- 04 · R-PGWZB — A completed upload is a removable chip carried by its intended prompt.
- 04 · R-RXT95 — Keep mounting and reachability keyed to the current session and connection. A hidden queue cannot make
  an inert pane active.
- 04 · R-WHJ9X — An unreachable session remains inert.
- 04 · R-58N4A — Retained surfaces reattach when the host returns.
- 04, 05, 06, 07 · R-HSMRA — Use a fake ordered channel and executor time with deterministic GPUI scheduling.
- 04, 05, 06, 07 · R-DT3YT — Bind the action to the shown target, skip preference and command-determining state from its
  initiating control.
- 04 · R-CZFGC — Keep one stream per surface and shared session tunnels. An inert surface sends nothing.
- 04 · R-5NHH8 — Preserve ordinary early input exceptions outside the named guards.
- 04 · R-YT23K — Keep explicit safety delays and preconditions against early input.
- 04 · R-EDBS2 — Never lose an attachment silently.
- 05, 06, 07 · R-G9KB0 — Use the shown target, consent and preconditions, or ignore the gesture, subject to named
  exceptions.
- 05, 06, 07 · R-5NHH8 — Sub-second early input may act as delivered except where a specific guard applies. Preserve
  specific protections.
- 05, 06, 07 · R-YT23K — Enforce named guards even against early input.
- 05, 06 · R-P2EH0 — Enter may act on an explicit arrow-key highlight scrolled out of view.
- 05, 06 · R-QH32R — A stale, held or disabled choice stays unavailable after scrolling.
- 05, 07 · R-2J825 — A mixed-input race cannot run an unchosen command or destructive action.
- 05, 06 · R-9GM3R — Use one menu highlight and act on that choice.
- 05 · R-G9FHQ — Process early keyboard navigation in order.
- 05 · R-SAMRN — Key repeated elements by component and domain identity.
- 05 · R-0GZCQ — Surface actionable refusals and failures. Keep narrow log-only exceptions and distinguish a completed
  mutation from a later failure.
- 05, 06, 07 · R-TS3VJ — Use the existing presentation signal. A newly drawn frame alone cannot establish that a user
  saw an action.
- 05, 06, 07 · R-2TZ5M — Live state may refuse the shown action, never substitute a different one.
- 05, 06, 07 · R-3K9DF — Preserve raw values and safe plain stretches. Translate intact completed or restored names only
  with known provenance and current advertisement.
- 05, 06, 07 · R-BHA03 — Use escaped, direction-isolated host text, including accessible names.
- 05, 06 · R-A70GF — Never resend. Settle uncertain input against the next applicable snapshot and preserve the clear
  exception.
- 05, 06 · R-RSZ8T — Preserve equivalent Emacs navigation.
- 06 · R-W4PPP — Preserve keyboard scrolling of long permission details, warnings and menu choices.
- 06 · R-VE9DD — Use real text layout when testing clipping, wrapping, truncation or grid geometry.
- 06 · R-G9FHQ — Keep accepted navigation and selection keys in order.
- 07 · R-BN9KY — Treat remote and agent text as untrusted. Preserve redaction, user authority and protection of local
  and other-host secrets.
- 07 · R-CEG08 — Do not let a synthetic click answer again after a key.
- 07 · R-8GH0R — Retain a single drawn focus target after each test step under the existing modal rules.
- 07 · R-A70GF — Never silently resend. Preserve the distinction between local queues, held work and an uncertain
  dispatched send.
- 07 · R-NJES0 — Keep controls labelled, with roles and hover help.
- 07 · R-9GM3R — One highlight follows the last moving input.

### Must change

Apply each edit in the indicated outcome’s PR. Keep summaries and details accurate. The quotations identify the affected
cases at planning time. Preserve unrelated requirements and all earlier additions when another step touches the same
rule.

#### PR 01 · R-P8XKC in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> runs a built-in command typed with the menu closed

Planned wording for this case

> runs a built-in command typed with the menu closed, preserving a Tab-completed agent command as that agent's prompt
> until edited, even if trimming would produce a built-in name

#### PR 01 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> a completed choice or agent command stays the pick until the next edit or arrow

Planned wording for this case

> a completed choice or agent command keeps its identity across Tab and Enter until edited or another row is explicitly
> chosen. A completed agent command with trailing whitespace acts as a click on that command would

#### PR 02 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> sending reads it back to the raw value, R-TVR0D

Planned wording for this case

> sending reads back only an intact name inserted for the chosen command while still advertised. Typed or pasted
> lookalikes stay literal, R-TVR0D

#### PR 02 · R-3K9DF in `crates/gui/farhelm-gui/src/components/CONTRACT.md` (clause 1)

Current wording at planning

> Host text yields only its escaped spellings, its raw value and its plain stretches to act on; an escaped spelling
> never becomes a saved value.

Planned wording for this case

> Host text yields only its escaped spellings, its raw value and its plain stretches to act on; an escaped spelling
> never becomes a saved value. In the direct-agent editor restore the raw name only for an intact completion or restored
> selection Farhelm inserted that the agent still advertises. Typed and pasted text stays literal.

#### PR 02 · R-3K9DF in `crates/gui/farhelm-gui/src/components/CONTRACT.md` (clause 2)

Current wording at planning

> It is read back to the raw value when sent while the agent still advertises it, and otherwise sent as shown (R-51AQN,
> R-67S0N).

Planned wording for this case

> Use the raw name only for a still-advertised selection Farhelm inserted or restored and whose name remains intact.
> Otherwise send it as shown. Typing or pasting the same spelling is never such a selection (R-51AQN, R-67S0N).

#### PR 03 · R-P8XKC in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> with the menu closed, a one-line draft that starts with its slash

Planned wording for this case

> with the menu closed, a recovered or recalled submitted prompt stays a prompt until edited. For an ordinary typed
> command, a one-line draft that starts with its slash

#### PR 03 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> a prompt put back after a reattach and a history walk are not edits and never open it

Planned wording for this case

> a prompt put back after a reattach and a history walk are not edits and never open it. A recovered or recalled
> submitted prompt keeps prompt intent until edited, even when its text names a built-in

#### PR 04 · R-P8XKC in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

Current wording at planning

> or follows R-51AQN when the pick is hidden or nothing is highlighted

Planned wording for this case

> or follows R-51AQN when the pick is hidden, nothing is highlighted or automatic closure lost a pick. Losing the pick
> cannot authorize the built-in `/clear`

#### PR 04 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> It closes when the editor goes (an inert, failed, lost or ended surface).

Planned wording for this case

> It closes when the editor goes (an inert, failed, lost or ended surface). Automatic closure is no dismissal by the
> user. If a pick was lost, require a fresh choice before acting on a conflicting command and leave the draft, chips and
> queue alone.

#### PR 05 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> Up and Down move its highlight before the prompt history sees them

Planned wording for this case

> Up and Down navigate the displayed rows by identity before the prompt history sees them. If the intended row
> disappeared, refuse the pick without wrapping to a different command or discarding work

#### PR 06 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> and Enter or a click runs it.

Planned wording for this case

> and Enter or a click runs it. Enter on an automatic highlight requires that row to be visible in the presented
> viewport. Keep an explicit arrow choice subject to the existing hidden-menu and withdrawal checks.

#### PR 07 · R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

Current wording at planning

> a click on a row leaves focus in the editor (R-1A6DV).

Planned wording for this case

> A click leaves focus in the editor (R-1A6DV). Require the same open menu, row identity and unchanged draft from press
> through release. Closing or editing, including Undo, cancels the press.

### Concern checks

- All · R-3BX7G — No. The plan adds no supervisor wire requirement.
- All · R-6D400 — No change to host adoption, client tags, snapshots or replay.
- All · R-ZM4W8 — No new persistence, changed default or on-disk meaning. Transient state remains transient.
- All · R-QMPWJ — No earlier launch needs a retired path or a changed input.
- All · R-RDJKN — No. Release-site and feedback requests stay unchanged.
- All · R-C5698 — No install, update, bundle or published layout changes.
- All · No change to taught CLI commands or terminal input and output. Existing command and terminal contracts still
  apply.
- 01, 03, 04, 05, 06, 07 · No new outbound service, credential flow, trust decision or destructive action. This covers
  existing actions and their preconditions under the consent and interaction rules.
- All · No new harness or provider branch in shared code. Keep existing exhaustive dispatch under root AGENTS.md, “Code
  rules”.
- 02 · No new outbound service, credential flow, trust decision or destructive action. Keep existing authority limited
  to the intended target under the security and agent integration contracts.

## Release note

No release note needed.
