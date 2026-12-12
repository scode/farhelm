# Give Grok Build 2.x its own agent type

## Request

**Replace Grok support with the unified Grok Build CLI.** Build support for the new Grok Build CLI (2.x, announced
2026-11-30: the Grok Build TUI's interface running Cursor's agent harness) as a replacement for the existing Grok
support, which was built against the 1.x CLI. Do not support both. Existing installs move with
`grok update --channel unified`, and a `grok --version` starting with `2.` is the new CLI
(https://docs.grok.com/build/whats-new).

## What the maintainer settled

“Add a separate Grok>2.0 agent type instead.” This supersedes replacing Grok in place. New sessions use 2.x only. Keep
existing sessions. An old launch choice, including one in a script, must never silently become the new one. Restart an
old session under 2.x only when Farhelm can verify the exact conversation and preserve its permissions. Never silently
turn Guarded into YOLO. No conversion of stored commands or conversations. Use separate checks for the old and new
conversation files if needed.

The executor may spend real Grok turns on focused terminal checks and Grok cases for launch, permissions, prompts,
loading, new conversations, hooks and subagents against an available 2.x. Use disposable workspaces and isolated
configuration. Leave the installed version and channel, login, real hooks, trust settings and live Farhelm alone. No
other vendor turns. If the setup is unavailable, equivalent evidence for a specific 2.x from the maintainer is needed to
finish. Finish independent work and block for missing evidence if necessary.

## Approved behavior and acceptance criteria

This plan (`grok-build`) depends on `remove-cursor.md` landing first. Reuse its handling of a retired agent type. Keep
the separate Codex edit to R-ANTM3 if present, applying only the approved Grok clause. Preserve unrelated changes to
other agents and their rules.

- Offer **Grok Build 2.x** for new sessions, including a command's optional declaration. Show **Grok (old)** for saved
  Grok choices. Use `--agent grok-build` for the new type. Use an explicit serialized name as for `antigravity-acp`. The
  maintainer chose the hyphen. Apply the existing rule for a custom agent whose ID becomes a built-in word (R-8TTK1,
  R-7K330). The old `grok` stays reserved and gets a refusal with a remedy for new launches, even from agents taught to
  use it. In launcher search keep the bare word `grok` finding the Grok agent when none is selected, with the result
  clearly labelled Grok Build 2.x. Keep `model:grok` and existing family precedence. Free-form commands and custom
  agents stay user-controlled. Never infer the agent from a program name.
- Keep Grok's existing hook setup preference and dismissal for the same file and scope, off by default. Keep the
  optional prompt, exact conversation tracking, Restart, Guarded by default, YOLO and Custom. No new model, effort,
  direct protocol, activity reader, trust setting or installer. No Cursor conversion. No support for launching Grok 1.x.
- An old Grok session keeps its type, commands, recorded permissions, conversation, terminal, ordinary controls and
  history through updates, even if it exited or was interrupted. Keep running sessions attached and continue accepting
  their callbacks under their existing checks. Never relabel them as Grok Build 2.x. An old template keeps its bindings
  and incompatible agent field. Explain that the user must change or clear it before saving or applying, including quick
  launch. Allow ordinary editing, unbinding and deletion. Omit old Grok setups from recent choices without losing other
  history or saved wrappers.
- For a source that selected or declared old Grok, refuse plain Replace, agent clone and inherited spawn with a remedy.
  Clone and Replace with open the ordinary editable launcher with the old field marked unavailable. Require a new
  selection or a cleared command declaration before submission. Preserve authored command text, apply normal validation
  and permission rules, and never silently copy old permission words or wrappers to a different agent. No Restart with
  for old Grok, even with a named conversation. A new choice in Clone or Replace with is a new launch, with all the
  ordinary confirmations. Show Replace with instead of Replace on recovery cards. Retain higher-priority restrictions,
  including legacy container sessions that only allow Delete.
- Plain Restart of old Grok uses the stored resume command unchanged or refuses. Require evidence that 2.x accepts that
  invocation and can reopen that specific conversation with those permissions, including a working session-local
  backend. Preserve every normal ownership, evidence, permission and consent check. A saved ID and readable files alone
  don't establish compatibility. When the saved invocation, version, permissions or ability to load are in doubt,
  explain why Restart is unavailable before stopping anything. Don't guess at custom arguments, wrappers or authored
  commands. Apply this equally to interrupted sessions, agent requests, marked sessions and stale clients. Never
  substitute a fresh launch, another conversation or another agent, even on failure.

## Implementation outline

### Verify the actual 2.x contract first

Check that the version number reported by `grok --version` starts with `2.`, then check its help and use
`.agents/real-agent-tui.md` and `docs/harness-drift-tests.md`. The
[migration guide](https://docs.grok.com/build/whats-new) describes the user's channel switch. The
[CLI reference](https://docs.grok.com/build/cli/reference) and
[session guide](https://docs.grok.com/build/features/sessions) give a starting point for `--resume <ID>` and
`--always-approve`. The [permissions guide](https://docs.grok.com/build/features/permissions) distinguishes Auto from
Always approve. The [hook guide](https://docs.grok.com/build/features/hooks) shows `SessionStart`, `hookEventName` and
`sessionId`. Neither these examples nor another CLI's behavior establish the actual permission override, process tree,
start source, timestamp, child markers or exact saved records in the running version.

Record the tested version, command lines, directory state and relevant redacted observations. Verify the vendor home
override and isolation before allowing any writes. The drift setup normally links back to real files and can copy
changes back. Run it against an isolated test profile and verify where 2.x actually writes. Exercise clean launches,
named starts, `/new`, loading and restarting a conversation, nested processes and two sessions in the same directory.
Check the saved files and reports alongside the actual terminal and process tree. Don't invent missing evidence. Block
on an incompatibility that forces a weaker product promise, a different configuration boundary or a new product rule.
Bring the evidence and the exact rule changes needed to the block.

Check versions on the host that will run Grok. A 2.x-only invocation guaranteed to reject 1.x before starting work can
suffice for a new structured launch. Otherwise use a bounded version check of the actual executable in the launch
context. Never probe a user command or run a wrapper speculatively. Document that user wrappers and declared commands
are responsible for invoking unified Grok. Keep the normal execution model, direct exec without a wrapper and the usual
shell boundary for authored commands. Block if the verified CLI cannot support a required behavior within those
constraints.

### Reuse the existing agent and upgrade paths

Follow the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Add a distinct durable `LaunchHarness` tag
in `crates/farhelm-proto/src/launch.rs`, keeping `grok` readable. Share the existing Grok integration, hook setting and
vendor discriminator where they refer to the same Grok program. Use the stored launch to distinguish policies. Require
independent evidence of which invocation reported. An old command, pin or file must never acquire a weaker check by
being mistaken for 2.x. Bump the helm–supervisor protocol for the new tag and relied-on behavior (R-BHMV9). Preserve old
rows, locators, captures, prompt and request fingerprints, setup consent, pending reports and hook invocations through
the forwarder. Check both older-peer directions, protocol pins and persisted examples. No database rewrite or second
registry.

Use the existing supported choices and retired-value checks from Cursor removal in the proto launcher fold, CLI, helm
and GUI. Audit `ALL` and `BUILT_INS` consumers including Settings, templates, shortcuts, CLI discovery and agent
instructions. Keep refusal of an old choice distinct from decoding it. Check both launch forms through
`SessionLaunch::agent_type()`, the helm's `sessions::mode_from_source` and `agent_requests::inherited_spawn_resolution`,
and enforce eligibility at every entry including agents, API, environments and managed checkouts. Reject a new request
before approval, provisioning, session creation or destructive work. Keep the whole draft unchanged on an incompatible
template sequence. Show repair guidance in the field, row, header and missing-terminal card. Use existing batch and
confirmation semantics. A failed Restart never triggers automatic replacement.

Keep ordinary key matching, approval, replay, reconciliation and deletion rules. Refuse a key whose request no longer
resolves. Reconcile an otherwise valid earlier checkout reservation using its original allocation, launch, prompt and
consent. A completed result can replay. If completion would start old Grok, return a visible refusal through existing
failure and retention paths. Don't send a 1.x start, redirect or allocate a second session.

Use the stored launch or declaration to tell `grok-build` and `grok` apart for session labels, listings and eligibility,
even where both have the same integration kind. Keep the closed vocabulary for other labels. Preserve the legacy case
where only a recorded Grok kind remains. It can never stand for the new choice.

Use the existing supervisor offer and pre-stop checks. Offer Restart only for a proven compatible stored command and
usable capture. Carry that distinction into the existing integration snapshot. Keep the public offer words. A stored
command that cannot use the identity gives `not_captured`, even after a callback, without clearing the capture. A
missing command still gives `no_resume_command`. Never run probes or open vendor records on list, replay or status
paths. Recheck mutable host and record facts at dispatch before stopping anything. If no 1.x invocation qualifies,
document the evidence. Never translate an old invocation or try a weaker path after a failed check.

When compatibility prevents Restart, show “Restart unavailable. Farhelm can’t verify that Grok Build 2.x can reopen this
conversation with the saved command and permissions. If you expected Restart, please send feedback.” Where Replace with
is available, add “Use Replace with… to start over.” before the feedback invitation. Keep ordinary setup guidance when
waiting for a callback is the issue. Give agents the same compatibility reason without the feedback invitation. Keep
Restart with greyed out with an accessible explanation. Show Replace with where plain Replace would have been. A marked
eligible row can restart. An incompatible one needs individual repair. Never use batch Replace on old Grok, even when
confirmations are skipped. In the correction notice avoid claiming an earlier target could have opened if compatibility
was unknown.

Check an incompatible old launch with an open silent-hook warning (R-TPNTJ). Keep the warning's usual report timing and
feedback invitation. Explain that a report is required without implying it would fix an incompatible saved command. The
Restart refusal itself explains the incompatibility without a timing claim. A late capture prevents further hook
warnings but can resolve an existing warning only when the launch actually offers Resume (R-W6C2T, R-WBQ3F).

### Launch and status

Follow the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Use the existing compiler in
`crates/farhelm-helm/src/launches.rs`, argument and capability methods in `crates/farhelm-proto/src/launch.rs`, GUI
harness wording and supervisor footer reader. Replace the direct Grok-specific option check with exhaustive dispatch
where an option is needed. Apply the same Grok behavior to structured launches, templates, agent requests and Restart
with. Keep Guarded as the default with checks active even under a permissive Grok default. YOLO allows unchecked
actions. Custom passes literal permission words and counts as YOLO for approval. Check preview, approval cards, actual
mode, help and the observed YOLO shield together. Keep generic running/idle and no model or effort choices.

Deliver the initial prompt once, including text that looks like options. A named start accepts a literal selector as a
one-time input. It does not prove a capture. Save the ordinary launch and let the normal report establish identity. For
Restart use the verified UUID as one argument after `--resume`, keeping the permission flags ahead of it. Never use a
newest conversation, allocate a new ID in place of resuming, or silently start fresh.

### Hooks, capture and Restart

Reuse `agent_kind/persistent_hooks.rs`, `crates/farhelm/src/hook.rs`, the positional process check and pin,
`agent_kind/grok.rs`, `service/core/vendor/grok.rs`, and the existing bounded readers and capture lifecycle. Keep opt-in
setup off by default. Preserve `hooks/farhelm.json` with `SessionStart`, `UserPromptSubmit` and `Stop`, supervisor home
overrides, manual hooks, quiet operation outside Farhelm, hints and warnings, and launch without successful setup. Check
first-prompt reporting against both the warning and Restart explanation. Block on an incompatible timing change.

Keep the backend local to the session. Use the private backend option if required. Admit reports only from a proven
emitter under this terminal, even on dead-pin replacement. Preserve resident wrappers, rejection of child reports,
ancestor correction and its notification. Keep the two report slots, require agreement between snake_case and camelCase
callback spellings and select only an explicit top-level `SessionStart` with source `new` or `load` and an RFC3339
timestamp. Preserve monotonic ordering across reload, the recorded ancestor exception, enrichment only of the selected
UUID and pending state on a new conversation. Never substitute a receipt timestamp or infer the ID from a file search.

Verify the exact reported saved conversation with bounded no-follow reads at admission and immediately before Restart.
Require a matching UUID in all required records and a complete bounded metadata document when present. Keep the existing
two-file checks for the existing locator. If 2.x uses the same format, leave the locator and verifier alone. Otherwise
keep one Grok admission and Restart path, sharing bounded reads and outcomes and separating only the checks that
actually differ. Determine the format unambiguously before reading. A missing or malformed record must never fall
through to another verifier. Preserve generation and ownership fences. No vendor history scan, polling admitted files or
writes to vendor records. Keep the distinct missing, mismatched and I/O error outcomes. Keep the existing Grok-specific
admission policy because generic positional admission allows Stop to select a conversation and stores ownership version
zero.

### PR and checks

Keep the switch together in one breaking PR with tests, specs, docs and TODO removal. Split an independent preparatory
change only if substantial and useful before and after the switch. Update the Grok guide, agent matrix, hook guide,
custom commands page, versioned verification notes and any examples tied to the old flags. Verify trust prompt claims.
Correct the Grok guide's claim that starting with hook setup off prevents Restart. Previously installed or manual hooks
can still report. Add `harness-grok` to the custom commands page's mapping in `website/CONTRACT.md`. Explain the
user-run upgrade, prerequisites and verified limitations. Make the Grok drift case check unified 2.x. Leave the user's
choice of channel alone.

Cover fresh and resume arguments across all modes, prompts and named selectors, legacy stored data, consent and opt-out,
malformed, child and nested reports, delayed and reordered events, same-folder isolation, valid and invalid records,
Restart failures and reload with focused deterministic unit and integration tests. Include setup turned off with working
hooks, a delayed old report that still needs the emitter's own `--no-leader` before any `--`, a keyed retry under the
original setup choice, the old agent clone and inherited spawn refusals, the distinction between an emitter's and a
wrapper's option, dead-pin replacement and refusal at hello on a protocol bump.

Keep the existing drift runner key and recipe. Point the Grok cases to the new launch type. Use the runner's version
result before spending turns. Mark an unknown version or 1.x unavailable. Run
`python3 -B scripts/run-harness-drift.py --no-upgrade --harness grok` for base and select the relevant existing cases
with `--category` (permission_modes, initial_prompt, named_conversation, capture_timing_hooks, conversation_rotation,
persistent_hooks, subagent_rejection). Update their old assumptions about options, trust prompts and nested or outside
invocations. Use separate terminal observations only for remaining gaps under the agreed constraints. Follow
`AGENTS.md`, "Tests and validation", "Agent screens" and "Changelog fragments", and the website instructions for
incidental docs.

### Upgrade and launch coverage

Test launch discovery and denial using the app, stale requests, the agent CLI, templates, shortcut-only unbinding,
settings, clone, inheritance, old reservations and mixed marked rows, including with confirmations skipped. Include
declared commands and an existing custom agent called `grok-build`. Verify that both entries are listed, the saved
custom agent stays editable and launchable from the app, and saved custom launches and templates keep their identity.
New custom registrations cannot take that ID. The CLI selector `--agent grok-build` now reaches the built-in agent even
in a script that previously selected the custom agent. Document this in the guides and changelog fragment. Check the
recovery card's compatibility reason and available remedy in its accessible text too. Verify recovery cards, the
missing-terminal state outside Interrupted, old Guarded settings under permissive defaults, no stopped process on
refusal, no accidental change of agent, no new allocation and no silent start after an incompatible or unknown version.
Verify old-command refusals with intact captures. Include a positive old-command case only where a safe invocation is
verified. Always cover successful 2.x Restart and bad evidence. Verify independent cleanup when stopping one of two
sessions in the same directory. Keep mixed older data loading and existing sessions attachable. Check agent instructions
and active guides for starting, copying and recovering sessions, permission and hook setup, CLI choice, templates, agent
approvals and batch actions.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/grok-build` (`plans/.agents/outside-files.md`, "Files outside the repository"). Continue
the same record if already opened during claim setup. If it exists, read it all and reconcile earlier work with the
checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's "When records are
pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

Use no-workhorse mode. Stop any active galaxy-brain orchestration. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Do not delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
sub-agents when they save time without costing quality. Isolate concurrent writers in separate worktrees or jj
workspaces and integrate their work yourself. Give each a bounded task inside the outline. If it needs a new mechanism,
have it leave that part unbuilt and report the dependency, incomplete work and checks. You own the stack. The resume
check, cold reads and spec reviews under `plans/AGENTS.md`, "Sub-agents this file requires", are mandatory and exempt
from delegation restrictions. Use native fresh contexts for those. For other reviewers use a native fresh context or
`scode-harness-shellout` when the demanded model is unavailable natively.

### Resource watchdog

Immediately after resume setup and before any delegation, including the resume check, start the Deno watchdog. Resolve
`scripts/watchdog` next to the installed `scode-build-goal` skill with `realpath`. Use
`farhelm-plan-grok-build-watchdog.json` in the parent of the executing checkout as the status file, outside the record.
Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories. Carry the
running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their logged
handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before starting your own.
Ignore callbacks for runs you did not arm.

Run `sample --status <file>` every 60 seconds using one continuous sampler. Give it a `--path` each for the checkout
root, home, system temporary directory, status file directory and your scratch directory. Restart with any worktree or
build directory on another filesystem added. Missing paths count at the nearest existing parent. Use default alerts for
disk below 5 GiB (a quarter of capacity below 20 GiB) or below both 10% and 20 GiB, and available memory including
cgroup limits below both 10% and 4 GiB. Expect one alert, another per further quarter lost and one on recovery.

- In Claude Code arm `observe --status <file>` first and the sampler second under separate 30-minute Monitors. Treat
  each output line as a notification. Expiry is routine, early exit is failure. Whenever either needs rearming, stop the
  other and rearm both in that order, then check.
- In interactive Codex use the `skillette` skill's `skillette-codex-wake-on-exit` entry for two separate runs. Arm
  `observe --status <file> --exit-on-event` before the sampler since it relays only new events. Then check and continue.
  Callbacks arrive at turn boundaries. The sampler should never exit. Acknowledge callbacks, rearm the observer after
  its exit 10 on an event or newly stale heartbeat (two sample intervals), then check and act. For STALE first stop the
  hung sampler through its own wake-on-exit stop handle, inspect its stdout log for missed alerts and restart it after
  the observer. Use only owned handles.
- Prove delivery each session before the real monitors. Use fresh scratch status files and the same mechanism with
  `--interval 5`. Confirm `--synthetic-alert` delivers ALERT, killing a throwaway sampler by its status pid reports
  exit, and an observer armed before a sampler with `--stall-after 2` reports STALE within two intervals of the missed
  sample. Stop the throwaways. If unavailable (including one-shot Codex) or verification fails, log why and use a plain
  background sampler with boundary checks. Do not poll or lengthen the interval. Process exit alone cannot deliver
  intermediate alerts. Without Deno pause launches until available.
- Run `check --status <file>` before every workload launch including the first on resume, after arming, at delegate
  returns, PR completion and handoffs. On ALERT, WORSE or a shortage pause launches. Free only your gated worktrees and
  owned build leftovers, wait for or stop the responsible delegate. Log a blocker if still short. On STALE, ERROR,
  monitor death, stale heartbeat or unreadable source, pause launches and restore monitoring, stopping a hung sampler
  before replacing it. If a replacement dies before sampling or a source remains unreadable, log a blocker and wait
  until the next natural boundary to retry. FRESH and RECOVERED need only the check. Resume launches only on a passing
  check. Stop owned monitors at close using TaskStop, wake-on-exit stop or the owned fallback process.

### Scope and decisions

Before a substantial departure from the outline, or before another round of repairs to a repeatedly corrected component,
reassess its necessity. Use a fresh reviewer at your own model and effort, reusing a suitable independent checkpoint
where possible. Give it the request, decisions, outline, repository constraints, implementation paths, current diff,
proposed change, why it is needed, the simpler alternative ruled out and a private findings file. Use this charter in
full.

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

Decide routine forks within scope, including close reuse decisions after reassessment. Remove unnecessary machinery
while preserving the agreed behavior. A review or a log entry cannot authorize wider scope, a weaker guarantee or
omitted behavior. Use an agreed fallback or pause dependent work, finish independent work and block under
`plans/.agents/executing.md`, "Executing one plan", step 10. Never ask anything in conversation, even an optional
question or offer. Put useful caveats and possible follow-ups in the report. Later Decisions win. When they narrow
scope, remove the excluded work and its gates.

### Stack and review

Use `jjstack` to build a linear stack of small reviewable draft PRs on `main@origin` or resume this plan's own open PRs
per step 6. Use `plan/grok-build/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections into the
right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never merge. Follow
`AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the "Instructions by path"
reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code PR. Never edit
`plans/` as part of the stack. Only queue commands move its state.

Before finishing each PR, require a single independent fresh-context reviewer on **Opus 5.5 at high effort**. Pin that
model and effort. Supply the executing checkout's root, the PR's exact commit range or bookmark, the acceptance
criteria, the rules that apply, a private findings file and this charter. For changes to tests or fixtures, also supply
the full text of `.agents/test-authoring.md` verbatim.

> Check the PR for correctness (bugs, missed cases, broken invariants and behavior against the acceptance criteria),
> design (fit with the codebase and goal, and whether a simpler design would do) and idiomatic use of each language.
> Write findings to the named file, most severe first. For each, give the file, quote the code, explain what's wrong and
> suggest the smallest fix. Change nothing else and touch no version-control state.

Address the findings before moving on. This gate is separate from the required spec reviews.

The goal is met when the open PRs together meet the acceptance criteria and latest Decisions and each has passed its
gate. Then complete the whole-stack spec review and delivery under steps 11 and 12, including the report and close. The
release note is for release curation only.

## Spec compliance

Run the independent review required by `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, on each PR
that edits specs and on the whole stack. A rule change needing maintainer approval that this section and later Decisions
don't authorize is a block. Recheck rule history, other implementers, mapped docs and affected consumers. Keep each
summary, detail and enforcement reference consistent in the PR that changes behavior.

### Must honor

- R-01W00 — One meaning for hover and assistive technology
- R-039HR — Paths must be valid UTF-8
- R-04NHW — A dormant prompt stays in the draft
- R-050NV — The same-host permission
- R-05AM3 — Harness switching applies the same boundary
- R-06JRG — The SSH-and-type test
- R-06X43 — `farhelm agent clone` and checkouts
- R-0776A — Mixed versions are normal
- R-07RYQ — Host text is escaped
- R-09180 — Error sessions are not refusals
- R-0ASFV — A valid Resume is never faked
- R-0BF8P — Named starts are transient input
- R-0FF8E — Why `-i`
- R-0GZCQ — Failed operations surface
- R-0M53W — The manual is generated
- R-0NA9G — Refreshing after the agent stops
- R-0S4WZ — Only the user's own selections teach defaults
- R-0T985 — The Unix account is the security boundary
- R-0WA5C — Model offered only by other agents
- R-0WHNW — The offer explains the lasting change
- R-0WZW2 — The short form
- R-0X06T — Lifecycle and group membership
- R-0Y1C2 — Set up and launch waits for the save
- R-0Z7AZ — The fingerprint replaces the resolved fields
- R-0ZDVS — What Save as template stores
- R-0ZHE4 — The slot race
- R-115XT — The helm resolves spawn's launch
- R-128QJ — The custom agent catalog routes
- R-12H9H — Status surfaces read effective waiting; lifecycle guards read the raw status
- R-12PKE — Refusals reveal New
- R-14MQV — Placeholder placement
- R-158VX — Error and Exited
- R-169ME — Messages stay beside the actions
- R-183AG — Helm-written fields
- R-18PXT — Fleet metadata is data
- R-18QQW — Local failures keep the key retryable
- R-19H3A — Validation before anything stops
- R-1A9YK — Persistent hook files arm the warning
- R-1CA9Z — One owner per app-wide concern
- R-1CJPZ — What never asks
- R-1F0W7 — A keyed retry relaunches only what it agrees with
- R-1JE66 — The snapshot is kept so old peers refuse
- R-1K3Z6 — An older UI cannot approve an unseen prompt
- R-1MZQ5 — Hook-setup switches
- R-1Q22S — The closed discriminator
- R-1QASV — One path with REST
- R-1QBY8 — The YOLO question
- R-1QVQG — Status and the list never wait on management
- R-1R3C6 — Wrapper prefixes
- R-1V5XT — A custom agent's remembered wrapper prefix
- R-1V9GY — The editor draft holds the wire fields
- R-1W173 — One stand-in in relay tests
- R-1ZYR9 — A failure brings the launcher back
- R-2456G — The danger banner
- R-24QZG — Position plus pin
- R-25XFK — The spawn grammar
- R-26DT9 — Which agents take an initial prompt
- R-2743Q — How Settings saves
- R-28TJF — The `resume` spelling is fixed
- R-2AB7P — Quick-launch and number keys
- R-2AHS7 — The supervisor re-checks the working status
- R-2AMC4 — Editor choices and the agent type
- R-2ASCV — Interrupted sessions keep their explanation
- R-2C6C4 — What a template edit changes
- R-2CBD0 — The prepared draft takes the batch all or none
- R-2CQ24 — Permission practice
- R-2DHS2 — Retry keys
- R-2ECM7 — Starting from the list
- R-2EJVX — What the wrapper editor refuses
- R-2ET33 — The guarded replacement
- R-2FVZK — Cached status after a supervisor restart
- R-2J498 — How recent setups group
- R-2KR14 — Opening a search result
- R-2KSKJ — The initial prompt field
- R-2MM5W — The initial prompt's path
- R-2NW45 — Custom and its words go together
- R-2PHC8 — Replace with's launch button is the delete's confirmation
- R-2Q33Z — The card shows the whole prompt
- R-2RD14 — Locators parse by the expected vendor
- R-2S0ZX — How long session notifications last
- R-2S4A6 — What Restart may and may not change
- R-2SP52 — Permissions on template cards
- R-2SRFP — What has to be current
- R-2VF7V — The replacement launch is in the row before the process starts
- R-2XND9 — Opting into Resume
- R-2YBBH — What Restart with holds
- R-2ZPSB — The YOLO answer's dispatch
- R-30RW7 — The latch lives in the run's sample cell
- R-3374B — Prompt-free encodings are unchanged
- R-33B77 — Hook-setup consent on create and Restart
- R-33S1Z — Clone is an independent create
- R-34SJ0 — The 64 KiB bound
- R-397JH — Guards travel with the launch
- R-3CS6X — What never sends an ntfy alert
- R-3D40R — Don't ask again
- R-3DX2F — The fresh-checkout snapshot version
- R-3EAYV — Supported shells; no tmux
- R-3FF5Q — Every pushed-collection mutation bumps the feed
- R-3G11V — No prefix gate on a YOLO-allowed host
- R-3J0VK — Where the seal is checked
- R-3M9FH — Collection budgets
- R-3N5WK — Blocked is not a supervisor status
- R-3QHX9 — The contract page
- R-3R2PJ — Where the YOLO answer comes from
- R-3S0KP — A failed install and a host policy
- R-3SF5E — Hello order and version skew
- R-3TSBX — Split buttons
- R-3V5KZ — When Restart/Replace is offered
- R-3VCPS — Inherited spawn retries
- R-3VMY2 — Restart resumes the session's own conversation
- R-3XDE5 — Restart is offered only when it can resume
- R-3ZMF0 — Rejection changes nothing
- R-41NWD — The manual reaches nothing
- R-43G42 — Template create records the launch kind
- R-43TD4 — Replace with reuses the replace endpoint
- R-452P4 — Prompts and keyed retries
- R-46TP5 — Why Restart is unavailable
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-4ANQM — Status decides whether Restart asks
- R-4AVYG — The Agent tab keeps its registration
- R-4B1FS — Restart/Replace asks nothing
- R-4BFBR — No switching launch kind by edit
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-4DWBD — One launch validation
- R-4DZPF — Every new environment asks
- R-4EKRW — Sessions reattach when the supervisor returns
- R-4JAN2 — Which harnesses must integrate
- R-4JYT3 — A missing report cannot take away Restart with Resume off
- R-4M20R — Cloning an environment session
- R-4MQ7F — Wrong status is cosmetic
- R-4MRGE — Trusted values in copyable commands
- R-4R0NA — Custom agents in `--agent`
- R-4RG51 — Permission-footer fixtures
- R-4RW2Y — Where the persistent hook files live
- R-4VQPH — History records the explicit selection
- R-4W7XQ — One source of default permissions
- R-4WHFW — The templates listing
- R-4WQD3 — What last active means
- R-4WRGJ — The silent-hook kind
- R-4X5BZ — Template fields are strict
- R-4XYRN — The escalation banner is judged once per batch
- R-4Y697 — {farhelm_args}
- R-4YZGR — Direct exec
- R-4Z1DT — The literal splitter
- R-4Z3DG — What Farhelm never does with credentials
- R-50PZM — Guarded flags have one source
- R-53A55 — Guarded is the default
- R-53E06 — Agents act only within their environment
- R-53JY9 — One reconciliation
- R-5519D — A supervisor restart never interrupts sessions
- R-55JHY — Recipe launches never fall through
- R-569FE — Threat scope and deliberate setups
- R-56DNJ — Grok's ownership version
- R-56NCB — Which prefix a switch loads
- R-58387 — Retries reconcile their original snapshot
- R-583WC — The asking CLI
- R-58YZZ — A typed model keeps the harness
- R-5AK0E — The forwarder is a cross-version surface
- R-5BEXS — The launch answers act on what was displayed
- R-5CS5T — Local and remote parity
- R-5ET5A — Create first, then delete
- R-5EYGS — Acting on marked sessions together
- R-5JQT6 — Validating and filling a named selector
- R-5JTFV — Capture is read-only on vendor records
- R-5JY58 — Grok's pin and ancestor correction
- R-5KF5P — Remembered wrapper prefixes
- R-5N5HH — Family words in search
- R-5QZ93 — Recent history per installation
- R-5RZZ4 — The danger order
- R-5TBDD — The launcher's permission help
- R-5TEBF — Waiting detection from screens is heuristic
- R-5TZVK — A known key and the wrapper guard
- R-5V0X2 — No cross-version message handling
- R-5Y3MN — Suggested models
- R-5Z9R4 — Inheriting spawns
- R-617YW — A child first
- R-62JFN — Template create's fields
- R-62WE3 — Shipped versions take only additive fields
- R-63DTB — One splitter for custom words
- R-64K90 — Outcome of hook-file setup
- R-64YSH — Validated like a GUI launch
- R-65SFS — Omitted and unavailable choices
- R-690V3 — Teardown covers background servers
- R-6AHDZ — One bounded create window
- R-6BR2C — Retired containerized sessions support Delete only
- R-6CE4M — The card is the approval
- R-6DWQA — Live source warnings
- R-6EGPM — A prefix Allow across retries
- R-6EZDQ — Ownership is session-wide
- R-6FCWV — Launch choices from inside an environment
- R-6FZ3Q — A command launch's claim
- R-6G6MQ — Command text runs under plain Bash
- R-6H6E6 — A template's prefix stays user-configured
- R-6HGQG — Reports wait while the supervisor is down
- R-6HS4Y — Permission actions by tab
- R-6HYAQ — Only an exactly composed launch is non-YOLO
- R-6PJ1J — What counts as YOLO
- R-6QGPK — Acting across hosts needs the user
- R-6R5W6 — No per-client copies
- R-6S5D7 — When Restart with asks before stopping
- R-6TQQR — Changes to the surface are reviewed against it
- R-7241Y — The persistent-hooks guard
- R-72V1B — Editor choices use the shared capability answers
- R-73PH3 — No automatic retries
- R-75ND8 — Restart preserves the conversation
- R-765KA — General statements describe ordinary operation
- R-76B1T — Key scope and lifetime
- R-78B0E — The stored YOLO classification
- R-791W0 — The digest is frozen
- R-7BV4B — Relaunch and provenance
- R-7D4TV — A fresh checkout freezes its whole launch
- R-7D4YH — Trust revocations are written at FULL
- R-7H7DZ — Incompatible versions refuse to connect
- R-7J8AC — Per-feature compatibility is not permission to lose data
- R-7K330 — The ID reservation guards new IDs only
- R-7K4D5 — Create and clone
- R-7KPFS — Host text is a type
- R-7KVGS — Prefix and agent type are chosen together
- R-7NVTN — No start-up sweeps or inter-process locking without approval
- R-7SH56 — Restart after a container comes back
- R-7SHMM — A returning problem reopens its notification
- R-7ST9B — A named Restart with that cannot report clears the capture
- R-7TM3J — The Templates dialog
- R-7WX44 — One notification per problem per launch
- R-7XW7R — The agent flag and spawn's profile ID
- R-811C1 — A retried checkout create with an agent prefix
- R-83CE3 — Where prompt flags are refused
- R-8570K — Restart and hosts
- R-85Y2P — The wrapper's behavior is the user's assertion
- R-8637G — Who may opt in to hook files
- R-867CZ — What a template switches the launcher to
- R-86HKJ — Mutations record before answering
- R-86WE2 — No sub-agent reports
- R-87FAP — Bulk failures stay on their rows
- R-8885F — Replace keeps the host and destination
- R-89C82 — The form's order
- R-89FMC — One launch type
- R-89R2Z — Transitions within one run
- R-8C1PK — The agent YOLO rule
- R-8D35C — Terminal contents are gone, the conversation is not
- R-8F135 — The helm and the supervisor meet over the wire
- R-8G7M0 — The relaunch comparison fences racing reports
- R-8J5JV — A restart without a `resume` offer is refused first
- R-8NVQA — One relaunch mechanism
- R-8P0EV — The conversation selector
- R-8R2J8 — Markers are hints
- R-8REE2 — Listing output
- R-8RFZD — A harness switch clears what does not fit
- R-8TTK1 — Custom agent IDs
- R-8TVE4 — What passes the YOLO rule
- R-8W6MT — Clone reads its source live
- R-8X42V — The instruction follows the choice alone
- R-8XGJP — A refused report changes nothing
- R-91B8Y — Any teardown ends what the agent or tab started first
- R-92FCZ — Only docs links are clickable
- R-92RSQ — Clone and Replace with of a legacy session
- R-94924 — Refused templates apply nothing
- R-95N90 — Delete judges the stored template
- R-96QQ9 — What spawn needs
- R-9811D — Bash meaning is kept
- R-98DHP — A model can choose its harness
- R-9BG71 — The supervisor refuses more than was shown
- R-9C0RS — The YOLO rule and new environments
- R-9C8NF — Custom flags stay as typed
- R-9E7MH — Recent setups for containers
- R-9FN1W — The template write grammar
- R-9GJ9F — Injected hook command lines outlive their writer
- R-9GVWJ — Where `bash -c` applies
- R-9H18Q — Replace and the marked bar
- R-9H90D — Every template shortcut ends in one dispatcher
- R-9J7NV — Filled values are single-quoted
- R-9K96Q — Observed permission mode is display only
- R-9KS5Z — Where the pin is stored
- R-9MZ90 — No automatic repetition
- R-9WBEC — No template from templates
- R-9X5HR — The list is served from records
- R-9XRNS — A keyed retry is matched as sent
- R-9XTR3 — Replace never destroys the sandbox
- R-A01NM — The vendor discriminator
- R-A0RYG — Inheriting spawns keep the launch fingerprint
- R-A0TVB — Ordinary rules inside the environment
- R-A2100 — How the prefix runs
- R-A2BX8 — A newer farhelm accepts what sessions hold
- R-A2RY0 — Unconfirmed cleanup fails the operation
- R-A39SS — Changes reach the open window live
- R-A3JGM — Old version and Needs update
- R-A5AER — What declaring an agent type gives
- R-A6DQV — Template prefixes are the user's
- R-A8JR4 — The interrupted card's Restart
- R-AB6EZ — Resume commands carry `{conversation}`
- R-ABQ1B — In-memory capture state
- R-ACPZM — Only `--command` sets the launch kind
- R-ADKGZ — The sandbox contract applies
- R-AF6SM — The hello settles protocol compatibility
- R-AFV1Z — Start unseen or show, and the launcher keeps its authority
- R-AGESK — The 24-hour refusal window
- R-AHFM9 — Other hosts never wait
- R-AHMF8 — The agent configuration Farhelm changes
- R-ANCKG — Where the selector is refused
- R-ANJE2 — The instructions pointer line
- R-AP3N5 — The Settings sections
- R-AR07K — How the create bound counts
- R-ARM0G — One compare-and-swap for pin and conversation
- R-ATHWC — The wrapper prefix's three states
- R-AVVY5 — Mute across lifecycle operations
- R-AWCHE — The Permissions row
- R-AWEB0 — A stranded row's refusal
- R-AX2Y8 — The silent-hook clock across a supervisor restart
- R-AZ03K — Clone of a container session
- R-AZJV7 — Process-number reuse inside a short window
- R-AZKKN — One template application function
- R-B42JS — Agents cannot start YOLO or command launches there
- R-B77ZX — The verb list comes from the CLI
- R-B7AM8 — The contract changelog moves with the contract
- R-B7Q33 — One permission mark per row
- R-B7TTN — Persistent hooks carry no pointer
- R-B9WN9 — Non-goals for v1
- R-B9YFG — Agent restart runs only the stored launch
- R-BB0YW — Consent is checked again after the settle
- R-BCYZQ — The permission words
- R-BD3SZ — Taking and checking a report
- R-BDDCN — One stored reading, below the lifecycle rules
- R-BDF3S — Drains never overlap
- R-BE7NZ — Every spawn is a relayed create
- R-BHA03 — One element escapes and isolates
- R-BHA7C — Sessions do not remember templates
- R-BHMV9 — When the protocol bumps
- R-BKGDB — Incompatible fields block saving
- R-BN9KY — Directional trust
- R-BP4V9 — Derived `SessionInfo` fields
- R-BPK4S — No garbled resume
- R-BPTZ2 — A brief window after a replaced conversation
- R-BT402 — Permission chips
- R-BT97N — The five admission steps
- R-C0AHZ — Which launch survives a failed Restart with
- R-C1G84 — Template encoding changes
- R-C1SZ9 — Command resume commands
- R-C35HY — Bash parses commands and wrappers
- R-C5FE4 — What an interrupted session offers
- R-C5NQ2 — What a fresh-checkout fingerprint binds
- R-C6P0Z — An interrupted legacy session's card
- R-C7QWK — The silent-hook notification
- R-C7SQB — A selector is a one-time start argument
- R-C9BZJ — Known pending attempts
- R-CA47T — The interrupted card's Replace
- R-CB51Q — `screen_yolo` on the wire
- R-CDEEH — The launch snapshot is provenance
- R-CEJ97 — Ordinary supervisor paths inside the container
- R-CH7N8 — Restart when possible, Replace when not
- R-CJ1T5 — Prompt flags
- R-CJJP4 — Outside the layout
- R-CM2KA — Quick launch applies templates the same way
- R-CMP9H — What an ordinary restart keeps
- R-CPW3S — Lifecycle and pins
- R-CR7XB — What Skip session confirmations skips
- R-CRBR1 — What agent restart needs
- R-CSH0B — The pin-corrected kinds
- R-CTR2H — Restart with stays reachable
- R-CX011 — Resolved session notifications
- R-CYFE7 — Answers act on what the question showed
- R-CYK8Y — A model can choose the agent type
- R-CZKAR — An approved checkout retry
- R-D1NGW — Pickup lag and mid-update misses
- R-D4D9C — Resetting a template's choices
- R-D5BQ2 — Inherited spawns take no launch flags
- R-D7JN9 — The row's first line
- R-D81RN — The helm
- R-DA72H — Recorded only on success
- R-DBAH9 — Unbound and incomplete number keys
- R-DDMCR — Notifications on the wire
- R-DG1QC — The launcher's Custom group
- R-DGSFQ — No model or effort choice
- R-DGW4M — Frozen choices survive setting changes
- R-DH80T — The custom-mode hover
- R-DHX8N — Composed start and resume commands
- R-DMGBE — Composed commands are stored
- R-DQXPF — Marks explain themselves
- R-DSP39 — Application order and effects
- R-DT3YT — Acting on what was shown starts at the control
- R-DTKM4 — A launch
- R-DWH4Q — The managed-checkout identity
- R-DWXAQ — The hint's actions
- R-DYVAN — Declining resume keeps a session Interrupted
- R-DZ94T — What the persistent hook files hold
- R-E37RX — Status comes from sampled screens
- R-E3M68 — Save as template validates like the editor
- R-E424H — Where collection stops, and the re-read
- R-E517W — Restart/Replace progress and focus
- R-E7RV8 — Which agents can trigger the waiting sound
- R-E8RX5 — A session's launch is otherwise immutable
- R-EA1D2 — A prompt is sent once
- R-EAS4J — A write lands only on what the card showed
- R-EC7RJ — Where custom words go
- R-EDK1T — Installing the persistent hook files
- R-EF0DR — Unsupported configurations are refused
- R-EFS5P — Clone is a pre-filled create
- R-EJHF8 — The Initial prompt box
- R-EK891 — Raw words are kept
- R-EKKH5 — The vendor flag
- R-EKYNT — Passed literally
- R-EM332 — Launch-attached integration is invisible
- R-EMBB6 — The launch environment is a cross-version surface
- R-ENS24 — Replace with stays on the source's host
- R-EPJHB — What a resolved launch needs
- R-EQPCN — Grok's agent kind
- R-EQS6E — A retried create is a new request
- R-EQTSB — Permission flags precede the resume selector
- R-ERPMS — The prefix is a word list
- R-ERVXQ — The mark through rename and delete
- R-ESFX7 — Outer hook timeouts
- R-ESR6G — Custom command flags are the user's
- R-EV9NR — Untagged senders fail closed
- R-EVMXY — Refusals replay for a day
- R-EVPRA — Agents enter the directory after startup files
- R-EY4Z6 — What a legacy session refuses
- R-EY9J7 — The prompt stays out of the stored launch
- R-EYQVX — What search matches
- R-EZ7S8 — The plain warning line
- R-EZETZ — Other refused reports never notify
- R-F1MV9 — Agent credentials stay on the agent's host
- R-F2SRF — The approved trust choice is kept
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-F7JYD — The boundary of the slow-host allowance
- R-F8ZQN — The guarded alternative
- R-FBGS0 — Old encodings follow ordinary retention
- R-FE9CH — Clone does not translate between hosts
- R-FEZ5T — Where report files live
- R-FFRWB — The YOLO latch
- R-FFS9P — The editor's initial prompt
- R-FG5PA — Template number keys
- R-FG7RX — Replace refuses its own source back
- R-FGV3A — Replies only read
- R-FHFW5 — What Replace does
- R-FJ0Y4 — What spawning starts
- R-FKKYZ — Validating a named start
- R-FMHBT — Existing sessions gain the flag at their next spawn
- R-FN3KM — No dedicated reader for OMP and Grok
- R-FQ8HD — What ⚡ needs
- R-FRD6K — A Ready restart
- R-FSB7V — Who reconciles, and the busy claim
- R-FTJJ4 — The creating CLI
- R-FVC4K — Template edit
- R-FW951 — Discovery is not a guardrail
- R-FXNS8 — The spawn credential
- R-FYSQJ — Grok and Antigravity start the timer only on verified hook files
- R-FZ2CQ — A declared type on a command launch
- R-FZ48T — Bindings travel apart from template fields
- R-FZ8NX — Persisted data is decided per feature
- R-FZD2N — Replace with is a Replace
- R-G0SAA — Command launches that cannot restart
- R-G1VV8 — Record readers verify, never discover
- R-G7PC5 — Evaluated at each launch
- R-G8JK3 — The prompt is appended after expansion
- R-G98D3 — JSON discovery
- R-GAA80 — Table cells
- R-GCNBH — The shortcut-changing card
- R-GFBK1 — A Command template offers only declarable types
- R-GFN9V — Hooks without `--vendor`
- R-GGHZ4 — Templates stack
- R-GHG95 — The additive rule
- R-GJ2XP — One conversation-selector check
- R-GJKXH — How the session row bell draws its list
- R-GK71Z — Readers never create lifecycle state
- R-GPJJR — Before the first comparison
- R-GQ3YZ — A failed create keeps its deletion handle
- R-GX1XF — Replace with sends no intent key
- R-GY219 — The waiting switch names what it covers
- R-GYDYA — Agent-supplied wrappers need the direct Allow
- R-GYT7W — Delete frees every key of its session
- R-H03G0 — No layout repair
- R-H041Z — The generic reader
- R-H12VN — Fresh dispatch after approval
- R-H13YT — A missing Codex or Grok record found by Restart
- R-H2DPE — What a create sends
- R-H36J6 — The custom agent ID in selections and templates
- R-H4WEE — Registration changes and existing launches
- R-H4XZZ — Identity comes only from the harness's report
- R-H61H7 — Key reuse
- R-H7ARM — Nested runtimes and the slot
- R-H87KX — An agent-chosen prefix needs its own card
- R-H9FC0 — Spawn's success contract
- R-HB607 — No YOLO override for agents
- R-HBDE5 — Creates and the archive move
- R-HC4R4 — A command line needs a YOLO assertion
- R-HC5E9 — The internal namespace
- R-HECB1 — No compatibility across protocol versions
- R-HEN3Y — Rows whose Replace would end something running
- R-HGDWZ — Refusals before admission
- R-HJEGZ — An attachment carries its terminal's own stream
- R-HN4DH — Plain-ID paths refuse every locator
- R-HNG9K — A completed checkout attempt
- R-HP63B — Hooks run the installed binary
- R-HPYP7 — No Restart for Cursor
- R-HQ0R3 — A named conversation start
- R-HQ281 — Template routes
- R-HR0F4 — Hook files Farhelm owns
- R-HSP22 — Status is a heuristic
- R-HTJXG — The prompt's limits
- R-HV33S — Farhelm's own directory first on PATH
- R-HVVWM — Templates first, then flags
- R-HWJTJ — The shim sentinel
- R-HX6HR — Family words wait for the catalog
- R-HXPNJ — What the switch never skips
- R-J0AV3 — Tracking that silently stops
- R-J23JK — Session-owned hosts as destinations
- R-J2SY6 — How long a retry key lasts
- R-J31VM — Replace with and a checkout
- R-J3J0B — Plain equality, and key reuse across an upgrade
- R-J5W6K — bash -c
- R-J5WYD — What a Grok callback may select
- R-J8PDG — Drift tests leave the real vendor configuration alone
- R-JAC03 — Where a direct quick launch goes
- R-JB4S7 — Agents in containers
- R-JB7V7 — Nothing derives a resume command
- R-JB9SF — Plain Restart resumes the session's own conversation
- R-JBGB5 — A retry that finds the host starts nothing
- R-JC44E — Which commands answer "accepted"
- R-JCMPE — Templates against held fields
- R-JEEEJ — The host reply bound
- R-JERF1 — Grok images and wrappers
- R-JF35D — The command-line surface changes together with its mentions
- R-JJ44G — A resident Bash above the agent
- R-JKY2M — Guarded needs protocol 48
- R-JPCEW — One row per launch and kind
- R-JPMV3 — The floor governs update mechanics
- R-JQ4AM — The wrapper is not the agent
- R-JQWJZ — Agent creates carry a request
- R-JR4XM — Capture never comes from the request
- R-JRBR8 — Reused commands keep their trust
- R-JS9B1 — Only the greeting crosses protocol versions
- R-JTDBW — Settings search
- R-JW1F1 — Copies of the stored command
- R-JWRWJ — When the silent-hook clock starts
- R-JY2D3 — No unreliable heuristics
- R-JY8JV — Custom is never remembered
- R-JZAHN — The resolve is fenced by the exact conversation
- R-K205G — Agent requests across the classification
- R-K2W85 — A named create saves the ordinary launch
- R-K3WPG — Delete removes the session in any state
- R-K532M — A new binary accepts what running sessions hold
- R-K5YDV — Create and clone preconditions
- R-K6R66 — The named selector is protocol-gated
- R-K8HYX — Discovery's identity fields
- R-K9R36 — Restart's consent
- R-K9YVJ — A named Restart with keeps the old capture until reported
- R-KANNM — Sequence refusals outside the launcher
- R-KAVJ2 — One launcher
- R-KBCWJ — Switcher rows
- R-KC3RE — How far agent verbs equal REST routes
- R-KE5VJ — A stopped session's card is home
- R-KEN4X — Clone of a checkout session
- R-KF45V — Agent prompt reservations
- R-KFTC9 — Permission flags and prompt cards
- R-KG4WS — Deleting a template clears its shortcuts
- R-KGEXY — Held paths keep naming a working farhelm
- R-KJ5VF — Same operation, same behavior
- R-KMQPJ — A clear error at connect
- R-KMZV5 — The YOLO rule at approval
- R-KNZ9K — Lost conversation tracking is a session notification
- R-KP0KP — What Enter does
- R-KPMHA — Notification rows for the UI
- R-KPPX6 — Opt-in hook setup for Grok and Antigravity
- R-KQFHG — A switch loads the new agent's prefix
- R-KRCHY — Invalid combinations cannot launch
- R-KT45S — Trust in a supervisor is scoped by effect
- R-KT7XW — Which checks apply to which kind
- R-KXBBT — Where Farhelm's arguments go
- R-KXF2K — Absent flags keep old digests
- R-KY294 — Replays still answer when sealed
- R-KY4QV — The prompt in the create request
- R-KZ1EX — Agent identity colors
- R-M0BRM — Changes apply to new attempts
- R-M1C7C — Agent colors mean the agent
- R-M1HSH — No trust state in the launcher
- R-M29V6 — Plain Replace's guarded answer
- R-M2T0G — Binding changes are all or nothing
- R-M3MM8 — The managed-checkout create's first steps
- R-M5VE1 — Where a report goes
- R-M69AZ — Launch flags
- R-M72RW — The eligibility fold
- R-M92Q2 — Command launches
- R-MCT2Z — Retired containerized sessions offer only Delete
- R-MD34X — The ordinary create fingerprint
- R-MDAXG — Set up and launch, Launch without
- R-MENA7 — A baseline dates nothing
- R-MH24P — Omissions are filled, explicit choices checked
- R-MHZA5 — New choices for a missing mode
- R-MN1BR — A hook Farhelm could not add
- R-MN60Z — One setting route, written before launching
- R-MNKMN — Custom agent choices
- R-MPB3Y — Other retries ask again
- R-MQYER — When a hint is owed
- R-MSEN9 — Consent covers only what the prompt said
- R-MT5QX — The relay only bounds-checks a create
- R-MV2N4 — The shim enters the working directory
- R-MWNX1 — Remembering a permission
- R-N4N6K — The helm owns the catalog
- R-N4TKJ — What the scope leaves alone
- R-N7GHQ — The paths that never wait
- R-N7VQZ — Single-session actions
- R-N7W3Q — An inherited launch is the session's stored one
- R-NA2KE — Template writes land on what the card showed
- R-NCDCD — How a prompt is bound
- R-ND66R — Managed-checkout retries reconcile first
- R-ND8DR — What sessions keep names the forwarder
- R-NDD3T — The statuses
- R-NDFEJ — Asking hosts confirm YOLO
- R-NE523 — Keys through rename and delete
- R-NEFS8 — Cloning an environment session from outside
- R-NF1HM — The permission-footer reader
- R-NJES0 — Every control is labelled, helped and roled
- R-NMAB1 — Report slots
- R-NMG3V — `terminal_missing`
- R-NNAQK — Delete permanently
- R-NNE7T — The capture claim
- R-NNGTQ — An unreadable host
- R-NNPK9 — These stay in the sandbox
- R-NQHRB — The wrapper prefix
- R-NRZ7M — The conversation capability
- R-NRZS2 — Fresh reads on every use
- R-NSEAG — The card's snapshot is the one reconciled
- R-NTGC2 — The declared agent type offers only declarable types
- R-NVQND — The hook stays out of the supervisor's way
- R-NW1CY — The OFFER cell
- R-NWSAY — Resume is never faked, and history never looks proven
- R-NZB2S — Compilation depends only on the selection
- R-P0J9P — Confinement per verb
- R-P14BV — A batch applies all or nothing through hand edits
- R-P2C21 — Where Custom words go
- R-P5SW6 — Grok ancestor correction and ordering
- R-P62NG — The prompt is not stored
- R-P6AC4 — Hook command lines are a cross-version surface
- R-P845M — No new managed checkout on Replace with
- R-P951M — Observed YOLO latches for the run
- R-P9FQE — The agent YOLO rule
- R-PE5YE — What the permission mark says
- R-PGWQ6 — Filling {cwd}
- R-PHAQ3 — Restart with publishes the replacement
- R-PHNHV — Where Grok finds its reporter
- R-PHRDP — Supervisors are host-kind blind
- R-PKF9T — One owning helm per supervisor
- R-PNGFN — The helm composes an agent's launch
- R-PQBQ7 — The launch card
- R-PQX7A — Cloning an environment session
- R-PR742 — The helm keeps the prior status for `unknown`
- R-PSRNR — The YOLO rule under the same-host permission
- R-PWQWX — Where supervisor state lives
- R-PZTP9 — Family words in the model field
- R-Q190K — Stored omissions classify as YOLO
- R-Q21HW — Retired restart offers
- R-Q301Y — Retries and trust
- R-Q4M6Z — Sampling stays off the input path
- R-Q543M — Resolved once, read everywhere
- R-Q5V18 — Refused selector values
- R-Q6GC6 — Using a recent setup
- R-Q6W9B — The prompt-bearing card kind
- R-Q83K2 — No conversation in a new environment
- R-Q8HQG — The refused-launch alert
- R-Q8MNT — What the summary card names
- R-QCJFR — Only a launch with a resume command gets the silent-hook warning
- R-QD59H — Selector labels
- R-QE606 — Retrying an accepted create
- R-QFTN1 — Clone creates a new sandbox
- R-QGM1Z — Reset choices
- R-QGPGP — The hooks switch
- R-QH23V — Agent launches carry their type's choices
- R-QH4C2 — The spawn credential is an interface credential
- R-QJB3P — Guarded and YOLO
- R-QJK5S — Rows Restart/Replace leaves out
- R-QK3AE — A plain restart is held to the launch its card showed
- R-QK6P5 — What Replace launches
- R-QK7WW — Managed checkouts refuse named starts
- R-QN0AS — `RestartSession` carries the replacement launch
- R-QR5S8 — A refused batch changes nothing and says so in the launcher
- R-QSAZ4 — The roster of shared preferences
- R-QT4W7 — Replace is a composition
- R-QTED7 — Custom permission flags
- R-QV0F7 — Restart and resets keep their own fences
- R-QWZHF — Agent template writes
- R-QXVGM — Message colors
- R-QXVS1 — After creation, failures are ordinary
- R-QYFNR — Matching a reservation from before the classification
- R-R06S3 — Template writes are carded
- R-R1PFW — Discovery comes from the helm's listings
- R-R1Z4Y — Which samples date activity
- R-R6TZG — Consent, warning and status text reaches assistive technology
- R-R817Q — Generic status
- R-R9RPJ — Terminals never wait on management
- R-RAZTM — Reconciliation and its refusal
- R-RCF9H — No agent vendor OAuth or subscription credentials on hosts
- R-REJAN — A template prefix is approved by its write card
- R-RG0ME — What a named Restart with bypasses
- R-RH01T — Quick launch is New's path
- R-RH61W — Closed and well-formed launch choices
- R-RH764 — The helm decides, by connection
- R-RH97X — Built-in and undeclared agent types
- R-RJFDG — The name in the session list
- R-RJK57 — Reports before publication wait
- R-RJVZX — Session IDs in logs
- R-RMC2Y — Permission memory
- R-RMDS0 — The listing JSON envelope
- R-RNA6K — The hint ends with a captured conversation
- R-RP52A — The fields a template may set
- R-RRFDG — Custom counts as YOLO
- R-RS4TZ — Acting verbs ask first
- R-RS8MN — No general report epoch
- R-RSRBF — Reconnecting replays the terminal
- R-RT1AZ — The warning is diagnostic only
- R-RVEBF — Materialized representations stay transactionally consistent
- R-RW2D3 — Partial integration for other harnesses
- R-RXT95 — Who follows the current store
- R-RZ3CE — Restart settles newer starts first
- R-S25PS — Notifications say what to do or what is lost
- R-S4T8H — No attach behind the recovery card
- R-S6GA7 — The server owns accepted work
- R-SAH4H — Templates leave the same trace as hand edits
- R-SBZ3E — What a refusal does
- R-SCFE9 — The request digest
- R-SDCQG — Grouping recent setups
- R-SEM24 — Abbreviations are never the only record
- R-SF10P — The hint for a session without setup
- R-SG24V — The named-start fingerprint
- R-SGT28 — Permission reading is best effort
- R-SKATX — Every other path is refused
- R-SM6K2 — Recent setups
- R-SMCM7 — What a maintainer-confirmed decision is
- R-SQ4MM — Pastes and terminal replies
- R-SRHNS — Integration is not switched through the environment
- R-STXSN — Product parts govern observable behavior
- R-SV9JJ — Passes share the gate
- R-T0VGE — Command launches
- R-T25SQ — Folding models against the whole catalog
- R-T2GB1 — A report's chain is anchored at the terminal root
- R-T2TN6 — Agents verify the GUI without a human
- R-T55JR — A destructive prompt says what it would stop
- R-T6SEX — When Restart/Replace waits or is unavailable
- R-T6ZVQ — Failed creates keep the session
- R-T7A0N — Search labels
- R-T7E3N — Every terminal is found again
- R-T83JT — Replies read reconciled state
- R-T8V44 — Plain Restart does not ask again
- R-T9M0P — One HTTP client
- R-TBNWK — When escalation is checked
- R-TC9Y9 — A reused key after Delete or expiry
- R-TFMRJ — Command-launch YOLO
- R-TFNEP — The manual
- R-TG9PR — Declared types are agents
- R-TGTSF — The selector is one-time
- R-TM4A8 — Named starts and the request bounds
- R-TMYWJ — Spawn's usage errors
- R-TMZS8 — Per-launch hooks and the vendor-owned boundary
- R-TN3Y6 — Hook reports and the host's child
- R-TN5FC — Launches that leave the prefix memory alone
- R-TNJT3 — Restart after a completed preparation
- R-TP897 — One launch path
- R-TPMHP — The editor shows what the template sets
- R-TPNTJ — The silent-hook warning's wording
- R-TPVZ8 — Integration tests use real terminal hosts and framing golden cases
- R-TQM8X — Environment launches are checked before the card
- R-TQZ9Q — Absent, set and null template fields
- R-TS670 — Stored retired configurations still load
- R-TSY1J — The welcome pane's agent marks
- R-TWG51 — An undecodable create mode is refused
- R-TX2BM — A private mirror per drift case
- R-TXQH8 — Restarting a legacy session
- R-TZYXB — Reconciling model and effort
- R-V03Z5 — The agents listing
- R-V2D8N — No custom commands in the agents listing
- R-V36Z3 — The card shows the whole template
- R-V4DS0 — Agent text is data
- R-V6CP2 — Old spellings stay accepted
- R-V7BFG — Nothing stands between a session and its binary
- R-V7NRR — What `{farhelm_args}` becomes
- R-VAWDN — Shortcut writes are checked as one
- R-VB8K5 — Save as template's checklist defaults
- R-VBXRE — A template is hand edits
- R-VE4WN — Validating the replacement launch
- R-VFWW4 — The launch starts in the working directory
- R-VG5KV — Replace with keeps the folder
- R-VH2PB — Installed hooks outlive the setting
- R-VKBN0 — The prompt is bound to the create
- R-VP1QF — Inherited spawns
- R-VPWKV — Agents launch without Farhelm's configuration changes
- R-VQ08N — One intended create
- R-VR614 — The prompt draft
- R-VRGQ8 — Evidence before special cases
- R-VRPSF — An approval is for the machine the card named
- R-VVQ91 — Sessions
- R-VWAAM — Unscoped cleanup reaches what Farhelm can still identify
- R-VWVKA — Quick switcher rows reuse the sidebar's marks
- R-VXX1F — Replace with changes what runs in place
- R-VZFNF — The wrapper prefix is a raw draft
- R-VZZNA — Shared handlers serve the relay too
- R-W0R12 — Nothing respawns unattended
- R-W1MDY — Delete stops the process tree before the row goes
- R-W1XCE — Frozen fingerprint encodings
- R-W4EKP — Plain Restart uses the saved custom launch
- R-W5QJT — The templates listing
- R-W6C2T — Which warnings resolve
- R-W79B6 — Surface potential data loss to the maintainer
- R-W7G0Z — The box's wording
- R-W7PNN — Replace as guarded instead
- R-W7W3F — What may be marked or launched directly
- R-WACKN — Tracking limits apply to every harness
- R-WB4DB — A template's prompt
- R-WBQ3F — Resolution follows the Resume offer
- R-WCNA4 — Own sandboxes and containers trust automatically
- R-WCVME — A source that changed before the answer gets a note, not a Replace
- R-WF3TF — The agents listing
- R-WH6NC — Recognizing hook shapes
- R-WHFSN — A vanished choice
- R-WK3VG — Where helm state lives and what it holds
- R-WKNSN — One template application
- R-WN0VK — Precondition failures
- R-WQSFF — The `cursor-agent` program
- R-WS66A — Other keyed creates are judged afresh
- R-WVMVV — No unsetting a field
- R-WY4BR — The ownership version column
- R-WZ1M0 — Who gets the blocked-agent instruction
- R-WZ9QD — What keeps or clears the prompt
- R-X0VQ2 — Diagnostic logs
- R-X3NJF — Child-first Grok selections
- R-X3YRS — Observed YOLO escalates the shield
- R-X4A5H — Proofs per kind
- R-X4VC4 — Where workspace trust comes from
- R-X654M — Outbound connection inventory
- R-X68AF — The guarded hover
- R-XAD6J — Tombstones, refusals and Delete
- R-XAK2B — Legacy sessions
- R-XAPXM — Trust is resolved before compilation
- R-XBBYS — A template write that keeps a prefix
- R-XBHY2 — The generic reader counts samples
- R-XC261 — Resolve, ask, recheck
- R-XCQ5R — The launcher's setup offer
- R-XEDC6 — Shared per-user programs belong to whoever started them first
- R-XENXN — A banner lasts until the draft is edited
- R-XH7Z4 — Evidence after resumability is withdrawn
- R-XJ5AA — No YOLO override on the command line
- R-XJB4D — Observed YOLO on the card, not in the menu
- R-XK5ZE — The observed-YOLO latch drives the shield
- R-XNJQT — Template writes are approved
- R-XR5J9 — Declaring a custom agent in a Command launch
- R-XT5P6 — No downgrade from Custom
- R-XTM9M — Prefix memory
- R-XTVNJ — Templates keep custom words with Custom
- R-XWHTV — Assignments equal to held values are dropped before the fold
- R-XXCZZ — Deleting a template clears its bindings
- R-XZ82Q — Named-start facts per harness
- R-Y06B7 — The supervisor
- R-Y0FQK — A launch that changed under the answer
- R-Y27QW — The prompt in the start argv
- R-Y78T9 — The chord in an open launcher
- R-Y7NHS — Restart with is resolved at the helm
- R-YA6QK — A `/new` delivery race
- R-YA7TT — The helm enforces the confirmation
- R-YCK9P — Recording an Allow
- R-YJGJ9 — Recipe and host in templates
- R-YJGVF — No clone from inside an environment
- R-YM73E — No agent-confirmed YOLO
- R-YM7VK — When agent files are read
- R-YMH1Y — The effective YOLO answer
- R-YNEAA — Resume needs a proven binding
- R-YQ043 — Scope-only cleanup and what it lets go
- R-YT3VF — What a prefix Allow covers
- R-YV3H2 — What advances the work-start key
- R-YVY2M — Provider work stays in the helm
- R-YXP5M — Clone carries the stored launch verbatim
- R-Z29RZ — The fresh-create request identity
- R-Z3TQ4 — Command lines are never read for meaning
- R-Z4PSC — Delete removes the retry record
- R-Z7720 — An unknown agent ID lists both sets
- R-Z7K9Q — Template write and delete cards
- R-Z9SJZ — Custom permission flags
- R-Z9T8Q — A failing hook gives up silently
- R-ZBF29 — The launch command
- R-ZBF54 — Clone of other sessions
- R-ZD671 — Add beside, never replace
- R-ZEPEX — Safe spawn retries
- R-ZF624 — Sampling and the reap pass
- R-ZHT0B — The selector clears on a type change
- R-ZHVGQ — Restart asks only about a working agent
- R-ZKWC6 — Restart and Replace in a container
- R-ZMCGP — A refused save
- R-ZQ2KZ — Consent survives a keyed retry
- R-ZRHPM — How templates are stored
- R-ZS29Q — Launch without writes nothing
- R-ZTZX0 — The destination's policy
- R-ZVB57 — Enter on an empty search
- R-ZXHK1 — Theme tokens only
- R-ZXYFC — One row search for three surfaces
- R-ZZS4P — When the hook-setup answer continues

### Must change in the switch PR — approved wording

The maintainer approved the following nine replacements. Apply only Grok's clause of R-ANTM3, leaving the independently
approved Codex clause in place if present. Keep other agents' wording intact. Apply R-BJG3D and R-4D6R9 only if the
record layout changes.

#### R-J5SR4

Current

An agent harness version is supported until a newer release has been out for two weeks; no code or complexity supports
older versions.

Approved

An agent harness version is supported until a newer release has been out for two weeks. Grok Build 1.x is excluded. No
code or complexity supports older harness versions. Running sessions and saved identities keep their Farhelm
compatibility guarantees (R-A2BX8, R-SMPC8).

#### R-1HHAJ

Current

Grok runs the official `grok` CLI: Guarded is `grok --no-leader --permission-mode auto` (Grok's auto-review classifier);
YOLO is `grok --no-leader --always-approve`.

The flags are separate argv elements, and a resume keeps them before `--resume {conversation} {farhelm_args}` (R-VCH5M).

Approved

Grok runs the official unified Grok Build 2.x `grok` CLI. Guarded explicitly enables a check that can refuse an action
or ask for approval even if the user's default is unrestricted. YOLO explicitly disables approval checks.

The permission flags are separate argv elements and precede the resume selector (R-VCH5M).

#### R-ANTM3

Current

Claude and Grok use `--permission-mode auto`, Codex `-a on-request -s workspace-write`, Muse
`--permission-profile :auto-review`, Antigravity (TUI) `--mode auto`, and OMP `--approval-mode write`. Antigravity
(ACP)'s Guarded is a protocol mode the supervisor sets once the agent starts, with no flag (R-X38P6).

Approved

Claude uses `--permission-mode auto`, Grok uses the unified CLI's Guarded flags (R-1HHAJ), Codex
`-a on-request -s workspace-write`, Muse `--permission-profile :auto-review`, Antigravity (TUI) `--mode auto`, and OMP
`--approval-mode write`. Antigravity (ACP)'s Guarded is a protocol mode the supervisor sets once the agent starts, with
no flag (R-X38P6).

#### R-SJG9F

Current

Every generated Grok command, fresh and resume, keeps `--no-leader`.

Why: the shared leader is outside the tracked process's ownership boundary, while a private leader still permits Grok's
native subagents.

Approved

Every generated Grok command, fresh and resume, keeps the backend inside the session's tracked process tree, passing the
private backend option when required.

A backend shared across sessions can issue callbacks from outside the session's tracked process tree.

#### R-ZWC3B

Current

Grok uses the positional corridor, and its emitter, under the session's terminal, must carry a standalone `--no-leader`
in its option region (before any `--`).

Farhelm attributes a Grok report to the process that ran the hook, after skipping hook trampolines. Missing emitter
argv, or the option beyond the `--` boundary, cannot establish that the emitter uses an owned backend.

Approved

Grok uses positional attribution under the session's terminal. The emitter itself must establish session-local backend
ownership, including on pin replacement. Missing or ambiguous proof refuses the report (detail).

Farhelm attributes a Grok report to the process that ran the hook, after skipping hook trampolines. Where ownership
depends on an option, the emitter's own argv must show the standalone option before any `--`. A wrapper's option never
proves ownership. An optionless invocation qualifies only if the verified CLI contract guarantees a session-local
backend and the report establishes that this invocation uses it.

#### R-VCH5M

Current

A Grok resume keeps the permission flags before `--resume <conversation-id>`, but Resume is not offered until capture
has verified an exact conversation.

Approved

A generated Grok resume keeps the permission flags before the unified CLI's exact conversation selector. Resume requires
a verified capture and passes only its UUID as one literal selector value.

#### R-Q5K2X

Current

Grok `--no-leader --resume <verified-conversation-id>`;

Approved

Grok uses the unified CLI's exact conversation selector with the verified UUID (R-VCH5M);

#### R-BJG3D

Current

A Grok UUID is resumable only while its exact updates file starts with a matching record and its sibling summary is a
complete bounded document with the same UUID; a valid prefix is not enough.

Readiness requires the bounded no-follow first record of the exact reported absolute updates.jsonl to use the observed
`_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a complete,
bounded UTF-8 JSON document carrying the same UUID at `info.id`. Farhelm checks that pair at report admission and
immediately before Resume (R-WAVPT).

Approved

A Grok UUID is resumable only with matching evidence at the exact reported absolute path. At admission and immediately
before Resume, bounded no-follow reads must verify the UUID in every required record, including each required metadata
document in full. The existing locator still requires the updates and summary pair (detail).

For the existing locator, the first record of the exact reported absolute updates.jsonl must use the
`_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a complete,
bounded UTF-8 JSON document carrying the same UUID at `info.id`. If unified Grok uses a different layout, it must
establish the same binding between the reported UUID and the saved conversation. A prefix of a metadata document never
suffices. Never retry a failed verification under another layout (R-WAVPT).

#### R-4D6R9

Current

Capture passes, session lists and info, and replayed creates use an admitted Codex transcript's or Grok record pair's
stored binding without reading the files; later file changes are noticed at Restart, not by polling.

Approved

Capture passes, session lists and info, and replayed creates use the stored binding for an admitted Codex transcript or
Grok conversation record set without reading the files. Restart checks for subsequent file changes. Farhelm never polls
these files.

### Additional rule edits in the switch PR

These approved passages assume the approved Cursor removal has landed. Keep the rest of each rule. Assign IDs to
additions when implementing.

#### New rule in CONTRACT/harness-grok.md

Current

> No current rule.

Approved

> Grok means Grok Build 2.x for new launches. Farhelm offers it as a distinct agent type (`--agent grok-build`). The old
> Grok type (`grok`) stays reserved. New launches cannot select or declare it. Launcher search for Grok offers the new
> type by name. The existing hook setup preference still controls the same Grok hook file.

#### New rule in CONTRACT/harness-grok.md

Current

> No current rule.

Approved

> Old Grok sessions and saved choices remain readable without conversion. Recent setups for old Grok are hidden.
> Templates selecting or declaring it keep their bindings but must be edited to change or remove it before saving or
> applying. An earlier request may recover its original result but cannot start old Grok.

#### New rule in CONTRACT/harness-grok.md

Current

> No current rule.

Approved

> Sessions that selected or declared old Grok cannot use Restart with, plain Replace, `agent clone` or
> `spawn --inherit-agent`. Clone and Replace with require an explicit change or removal of the old choice. Where Replace
> would be offered, offer Replace with instead. A retired containerized session still supports only Delete.

#### New rule in CONTRACT/harness-grok.md

Current

> No current rule.

Approved

> Plain Restart of an old Grok session requires verification that unified Grok can use the unchanged stored resume
> command to reopen that exact conversation with the same permissions. Otherwise explain why Restart is unavailable
> before stopping the session. Keep the saved command and capture. Never substitute a new conversation or silently
> change Guarded to YOLO.

#### R-GGZXH in `CONTRACT/launch-agent-options.md`

Current

> The ten built-in agent types are Codex, Claude, Antigravity (TUI), the experimental Antigravity (ACP) (part
> `direct-agents`), Muse, Grok, Goose, Pi, OpenCode and OMP.

Approved

> The ten built-in agent types are Codex, Claude, Antigravity (TUI), the experimental Antigravity (ACP) (part
> `direct-agents`), Muse, Grok Build 2.x, Goose, Pi, OpenCode and OMP.

#### R-BA5NJ in `CONTRACT/agent-cli-launch.md`

Current

> `--agent cursor` is refused with a remedy even for agents taught the old choice.

Approved

> `--agent cursor` and `--agent grok` are refused with a remedy even for agents taught the old choices. For Grok Build
> 2.x use `--agent grok-build`.

#### R-P3M2C in `CONTRACT/agent-cli-launch.md`

Current

> `agent clone` refuses a source from before launch kinds or one that selected or declared Cursor, with a remedy.

Approved

> `agent clone` refuses a source from before launch kinds or one that selected or declared Cursor or old Grok (`grok`),
> with a remedy.

#### R-89YGK in `CONTRACT/agent-cli-core.md`

Current

> A session that selected or declared Cursor is refused with a remedy.

Approved

> A session that selected or declared Cursor or old Grok (`grok`) is refused with a remedy.

#### R-2RVX3 in `CONTRACT/sessions-lifecycle.md`

Current

> Replace is offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or declared
> Cursor (R-HPYP7) offers only Replace with.

Approved

> Replace is offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or declared
> Cursor (R-HPYP7) or old Grok offers only Replace with.

#### R-2DFP2 in `CONTRACT/durability-and-upgrades.md`

Current

> It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy and Cursor exceptions in
> detail). […] For a legacy session that cannot restart (R-C6P0Z) or a session that selected or declared Cursor
> (R-HPYP7), the card offers Replace with in place of Replace.

Approved

> It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy, Cursor and old Grok
> exceptions in detail). […] For a legacy session that cannot restart (R-C6P0Z) or a session that selected or declared
> Cursor (R-HPYP7) or old Grok, the card offers Replace with in place of Replace. An old Grok session can still offer
> Restart if resumable.

#### R-ZW3YM in `CONTRACT/session-view.md`

Current

> For a legacy launch or a session that selected or declared Cursor it offers Replace with in place of Replace.

Approved

> For a legacy launch or a session that selected or declared Cursor or old Grok it offers Replace with in place of
> Replace.

#### R-0B625 in `CONTRACT/sessions-lifecycle.md`

Current

> An agent launch with a stored resume command, or a protocol-resumable direct launch, offers Restart with even without
> a captured conversation, then requiring a conversation (registration rules in detail). […] For an agent launch with a
> stored resume command

Approved

> An agent launch with a stored resume command, or a protocol-resumable direct launch, offers Restart with even without
> a captured conversation, then requiring a conversation (registration rules in detail). A launch that selected old Grok
> never offers Restart with, even for a named conversation. […] For an agent launch other than old Grok with a stored
> resume command

#### R-GAJC1 in `CONTRACT/sessions-lifecycle.md`

Current

> A command launch offers Restart with exactly when it offers Restart; otherwise the Restart menu's Restart with entry
> stays visible, greyed, with a tooltip saying why.

Approved

> A command launch offers Restart with exactly when it offers Restart, except that a command declaring old Grok never
> offers Restart with. When unavailable, the Restart menu's Restart with entry stays visible, greyed, with a tooltip
> saying why.

#### R-S249S in `CONTRACT/sessions-restart.md`

Current

> A launch with no accepted report has no captured identity and cannot be restarted: Restart says why, and Replace
> starts the session over. That includes the run a fresh Claude start began, until it reports: the fresh start clears
> the old capture (R-XV9Y4). […] For Grok and Antigravity (TUI) the Restart explanation follows the reported setup
> result for that launch: it directs

Approved

> A launch with no accepted report has no captured identity and cannot be restarted. Restart says why. Replace starts
> the session over, or Replace with where plain Replace is unavailable (R-2RVX3). A fresh Claude start clears the old
> capture (R-XV9Y4), so the same rule applies until it reports. For Grok and Antigravity (TUI) see detail for the setup
> explanation and R-1DHJ0 for the old Grok exception. […] When the missing report is the obstacle, the Grok and
> Antigravity (TUI) explanation follows that launch's setup result. If an old Grok launch cannot be resumed with unified
> Grok, explain that incompatibility and point to Replace with instead. The setup explanation directs

#### R-1DHJ0 in `CONTRACT/session-view.md`

Current

> For conversation-reporting agents, the reason names the agent and when Restart normally becomes available, or says the
> conversation was never captured, and invites feedback; a directly integrated agent's reason instead says Farhelm has
> no conversation it can resume for the session, points to Restart with… in the Restart menu, and invites feedback. […]
> For an agent that reports conversations, a running session's explanation says

Approved

> For conversation-reporting agents, the reason names the agent and when Restart normally becomes available, or says the
> conversation was never captured, and invites feedback; a directly integrated agent's reason instead says Farhelm has
> no conversation it can resume for the session, points to Restart with… in the Restart menu, and invites feedback. When
> compatibility prevents restarting an old Grok session, explain instead that Farhelm cannot verify that Grok Build 2.x
> can reopen this conversation with its saved command and permissions. Point to Replace with where available and invite
> feedback. […] When compatibility prevents restarting an old Grok session, explain instead that Farhelm cannot verify
> that Grok Build 2.x can reopen this conversation with its saved command and permissions. Point to Replace with where
> available and invite feedback. Otherwise, for an agent that reports conversations a running session's explanation says

#### R-C34JG in `CONTRACT/session-view.md`

Current

> The supervisor's refusal of such a Restart and the agent instructions state the same timing, without the feedback
> invitation; a directly integrated agent's refusal names the conversation the session kept instead (R-A6JEC). […] For a
> conversation-reporting agent other than a directly integrated one, the timing is the same per-agent timing as the UI
> explanation of R-1DHJ0.

Approved

> The supervisor's refusal of such a Restart and the agent instructions state the same timing, without the feedback
> invitation; a directly integrated agent's refusal names the conversation the session kept instead (R-A6JEC). When 2.x
> compatibility prevents restarting old Grok, the supervisor and agent instructions explain the same restriction as the
> UI, without a timing claim or feedback invitation. […] When 2.x compatibility prevents restarting old Grok, the
> supervisor and agent instructions explain the same restriction as the UI, without a timing claim or feedback
> invitation. Otherwise, a conversation-reporting agent other than a directly integrated one uses the same timing as the
> UI explanation of R-1DHJ0.

#### R-SMPC8 in `CONTRACT/sessions-restart.md`

Current

> Identities stored by earlier versions remain usable under the same per-type Resume rules, whatever their source.

Approved

> Identities stored by earlier versions remain usable under the same per-type Resume rules, whatever their source. Old
> Grok additionally requires proof that unified Grok can reopen that conversation using the unchanged stored command and
> permissions.

#### R-6W088 in `SHARED/running-sessions.md`

Current

> Refusing new Cursor launches, copies and template selections is an explicit exception (R-BA5NJ, R-HPYP7, R-WQSFF). […]
> The refusal of Cursor selections also applies to agents taught how to select Cursor by an earlier release.

Approved

> Refusing new Cursor and old Grok launches, copies and template selections is an explicit exception (R-BA5NJ, R-HPYP7,
> R-WQSFF). Old Grok Restart also requires proof of compatibility (R-SMPC8). […] These refusals also apply to agents
> taught the old selections by an earlier release.

#### R-ZZXEG in `crates/farhelm/src/agent/CONTRACT.md`

Current

> The exceptions are the refusals above, R-8TTK1 and the Cursor refusals in R-6W088. […] An agent taught to choose
> Cursor gets a refusal with a remedy, including when it tries to save that choice in a template (R-6W088).

Approved

> The exceptions are the refusals above, R-8TTK1 and the Cursor and old Grok refusals in R-6W088. […] An agent taught to
> choose Cursor or old Grok gets a refusal with a remedy, including when it tries to save that choice in a template
> (R-6W088).

#### R-VFKDN in `CONTRACT/notifications-notices.md`

Current

> For Codex, Grok and custom agents, the notice says a Restart before now could have resumed the earlier conversation
> and that Farhelm now follows the conversation reported by one of that process's ancestors.

Approved

> For Codex, Grok and custom agents, the notice says a Restart before now could have resumed the earlier conversation
> and that Farhelm now follows the conversation reported by one of that process's ancestors. For old Grok, when
> compatibility of the earlier target was not established, the notice instead describes the corrected selection and the
> need to verify that Restart can resume it.

### Wording and internal rule edits in that PR

Keep these product obligations unchanged. Surface what their detail already requires by appending the stated sentences
to their summaries.

- R-AZTQ6. Current “Grok ordering: a different UUID needs a strictly newer timestamp; the same UUID may advance but not
  lower it; enrichment inherits the selection's timestamp; the order survives a supervisor restart (ancestor correction
  in R-P5SW6).” Append “An equal repeat of the same UUID preserves an established path and may fill an absent one.”
- R-816JY. Current “At Restart's exact-target check a missing file or a different conversation withdraws Resume, and a
  read failure refuses that Restart and keeps Resume; none of these launches an agent (Claude's transcript excepted:
  R-8DKG3).” Append “See detail for notification and retry wording.”

In R-Q6EV7 replace “the session-status-row part” with “the notifications-notices part” to point to the right
notification rules. If Grok's record layout changes, update the detail of R-T396D from “for Grok, the verified UUID, not
the `grok:` locator or either evidence path” to “for Grok, the verified UUID, never the `grok:` locator or any evidence
path”. The value remains the same.

Keep the existing internal rule where the verified command or evidence layout leaves it true. Align the Grok scope in
`CONTRACT/harness-grok.md`, the obsolete “Always `--no-leader`” heading, the attribution description in
`crates/farhelm-supervisor/src/procs/CONTRACT.md`, the harness map's old compiler example and the associated test
references. Retain the Grok guide's setup anchor linked by uninstall.

Map `harness-grok` in `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`, which owns the Grok-specific
attribution constraints. Map `security` in the supervisor's `agent_kind` manifest for private hook-file creation. Check
`scripts/spec-for crates/farhelm-supervisor/src/service/notifications.rs crates/farhelm-supervisor/src/store.rs`
explicitly. Keep their existing dependency edges. Move the cross-module obligations of R-8CRM9, R-CSH0B, R-QCJ51 and
R-WBQ3F in `service/status` and R-ZQ2KZ in `store` to their owners' CONTRACTs with the same IDs and wording after the
following corrections so consumers see them. Leave private mechanisms in INTERNALS. Preserve independently landed
corrections to the inheritance rule R-N7W3Q and the approvals module's dependency on the helm compiler.

In `service/status`, change the R-QCJ51 heading from “No "cannot resume" over a captured conversation” to “No
silent-hook or hook-not-added warning over a captured conversation”. Replace “a launch that still carries a captured
conversation is never told Restart cannot resume it” with “a launch carrying an earlier capture gets no silent-hook
warning”. Keep both notification checks in the insert statement. A refusal about the saved command says nothing about a
missing hook report.

Correct the stale description of background checks in R-8CRM9 and `service/notifications.rs`. Current “The Codex and
Grok resume-withdrawn kind is recorded only after the withdrawal commits and only on a clean verdict, by the background
refresh or Grok's check before a Restart.” Detail “Beyond R-H13YT (a withdrawn resume offer is told to the user): a
Codex or Grok record whose verification withdrew the resume offer is recorded only after the withdrawal is committed,
and only on a clean verdict, not a read error. Both the background refresh and Grok's final check before a Restart
record it.” Replace with “For Codex and Grok, Restart records a resume-withdrawn notification only when its exact-target
check finds missing evidence and commits the withdrawal. Mismatched evidence withdraws silently. A read error leaves the
offer intact.” Detail “R-4D6R9 rules out background verification of admitted files. Under R-816JY and R-GPBTV, only the
Restart that commits withdrawal for missing evidence may notify.”

In `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` adjust the following rules, preserving other agents'
clauses.

- R-S5SEF. Current “Claude, Codex, Muse, Grok and Antigravity use default positional attribution; Grok also needs
  `--no-leader`; custom agents use their own reporter and trampoline.” Proposed “Claude, Codex, Muse, Grok and
  Antigravity use default positional attribution. Grok also needs proof of backend ownership. Custom agents use their
  own reporter and trampoline.” In detail replace “Grok requires `--no-leader` on the emitter to establish an owned
  backend.” with “Grok requires proof of backend ownership on the emitter (R-ZWC3B).”
- R-Q7821. Current “A dead pin releases for a fresh emitter only when the incoming chain omits it, ancestor correction
  aside; Codex accepts a shell there, Grok still needs its backend option.” Proposed “A dead pin releases for a fresh
  emitter only when the incoming chain omits it, ancestor correction aside. Codex accepts a shell there. Grok still
  needs proof of backend ownership.” In detail replace “Grok requires the emitter's own `--no-leader` even when the
  process will exit after the hook.” with “Grok requires the emitter's own proof of backend ownership even when the
  process will exit after the hook.”
- R-JX26X. Current “Each capture refresh takes the per-session capture claim before reloading the durable row into its
  mirror, and verifies no Codex transcript or Grok record pair.” Proposed “Each capture refresh takes the per-session
  capture claim before reloading the durable row into its mirror, and verifies no Codex transcript or Grok records.” In
  detail change “Grok record pair's stored binding” to “Grok conversation's stored binding”.

In `crates/farhelm-supervisor/src/service/core/INTERNALS.md` update the record checks.

- R-GPBTV. Current “Restart verifies the Codex file, or Grok's record pair, once before mutating: missing withdraws
  (notifying only if its CAS wins), inconsistent withdraws silently, an I/O error refuses.” Proposed “Restart verifies
  the Codex file or Grok's required records once before mutating. Missing withdraws (notifying only if its CAS wins),
  inconsistent withdraws silently, an I/O error refuses.” In detail change “Grok uses the same verdict policy for its
  exact pair.” to “Grok uses the same verdict policy for its exact records.”
- R-WAVPT. Current “Grok's record pair is verified at admission (publishing only the matching generation) and again just
  before Resume, which substitutes the UUID, never a path.” Proposed “Grok's required records are verified at admission
  (publishing only the matching generation) and again just before Resume, which substitutes the UUID, never a path.” In
  detail replace “admission verifies the pair under the shared claim” with “admission verifies the required records
  under the shared claim” and “verdicts for the pair” with “verdicts for that evidence”.

In `crates/farhelm-supervisor/src/agent_kind/INTERNALS.md` adjust R-YXH2N. Current “A bounded `grok:` locator stores
UUID, optional absolute updates file, canonical event timestamp and readiness; transitions run under the claim after a
row reload.” Proposed “A bounded `grok:` locator stores UUID, optional absolute reported evidence path with unambiguous
format, canonical event timestamp and readiness. Transitions run under the claim after a row reload.” In detail replace
“The updates file is Grok's updates.jsonl; the event timestamp is kept in canonical arbitrary-precision form.” with “An
updates-file locator names Grok's updates.jsonl. Distinguish a new format before verification. Keep earlier locators
readable and the event timestamp in canonical arbitrary-precision form.”

### Other edits in the switch PR

Update the following passages with the new launch type. Retain unrelated text. Where a replacement names the old Grok
template rule, use the ID assigned to it in this PR.

- R-MDN9D. Replace “A retired Cursor agent field fails the save check (R-WQSFF).” with “A field selecting or declaring
  Cursor or old Grok fails the save check (R-WQSFF and the old Grok template rule).”
- R-Q9RWS. Replace “retired agent choices or declarations (R-WQSFF)” with “retired agent choices or declarations
  (R-WQSFF and the old Grok template rule)”. The fold already covers either tab.
- R-WAKXR. Replace “A template that no longer resolves was deleted or edited into something the CLI refuses.” with “A
  template can stop resolving because it was deleted, edited into something the CLI refuses or left unchanged when its
  agent type was retired.” Keep all retry requirements.
- R-G2DD6. Replace “A fresh-checkout reservation stores the serialized create mode, so recovery can relaunch the
  accepted request after a lost reply.” with “A fresh-checkout reservation stores the serialized create mode, so
  recovery can relaunch the accepted request after a lost reply. For old Grok, recover an existing result but refuse any
  new start.”
- R-7XYR0. Replace “A listed session's `agent` is its agent type's word (the one `--agent` takes, `antigravity-acp`
  included) or `custom`, never a profile name.” with “A listed session's `agent` is its agent type's word
  (`antigravity-acp` included) or `custom`, never a profile name. Unified Grok uses `grok-build`. Old Grok retains
  `grok`, which new launches refuse.”
- R-Y95TV. Replace “agent kind or `custom`” with “agent kind, distinguished for Grok by the recorded launch type, or
  `custom`”. After “never text derived from the invocation.” add “For Grok, use the stored selection or declaration to
  distinguish `grok-build` from `grok`. Only a recorded unified choice yields `grok-build`.”
- R-F9K19. Replace “when the captured conversation can fill the resume command” with “when the captured conversation can
  fill the resume command and, for old Grok, the stored launch passes the compatibility check (R-SMPC8)”. In the
  `not_captured` detail after “a Pi or OMP file that no longer matches” add “, or an old Grok identity whose compatible
  resumption is unproven”. After “with a captured conversation it accepts.” add “For old Grok, keep the capture on a
  compatibility refusal and explain the reason separately (R-1DHJ0, R-C34JG). Recheck compatibility before stopping
  anything.”
- R-CB872. Replace “a capture from an existing callback makes a launch with a resume command eligible for Restart at
  once” with “a capture from an existing callback makes a launch with a resume command eligible for Restart at once,
  subject to the old Grok compatibility check (R-F9K19)”. In detail replace “if it has a resume command” with “if it has
  a resume command and meets the old Grok check where applicable”.
- R-6GQX1. In detail replace “identities stored by earlier versions remain usable under the same per-type Resume rules,
  whatever their source” with “earlier identities stay recorded, with old Grok use subject to its compatibility check”.
- R-7PZ55. If comparing old structured argv, replace “Besides legacy injection, the only command-line reader is OMP's
  process attribution, which decides nothing about YOLO, agent type or resume.” with “Besides legacy injection and OMP's
  process attribution, the only check on a saved launch command is exact comparison of an old structured Grok invocation
  against verified compatible forms. It never derives YOLO, agent type or a resume command.” In detail replace “these
  two readers” with “legacy injection and OMP attribution”. Never parse a user command for this.
- R-B8WFP in `crates/farhelm/src/hook/CONTRACT.md`. Replace “The Grok hook parser accepts snake_case and camelCase field
  spellings, and duplicate spellings must agree after event-name normalization.” with “The Grok hook parser accepts
  snake_case and camelCase for session id, event name and transcript path, and duplicate spellings must agree after
  event-name normalization. See R-8JX2B for the child marker.” The detail already names those three fields.
- R-8JX2B. If both spellings apply, replace “Only Grok's `subagentType` maps to the shared child marker, so child-marked
  callbacks are refused at the common doorway before vendor I/O.” with “Grok's `subagentType` and `subagent_type` map to
  the same child marker. Conflicting spellings and child-marked callbacks are refused at the common doorway before
  vendor I/O.”
- R-X039V and R-Q9024. Replace “whether its argv received the hook” and “whether the launch's argv got Farhelm's hook”
  respectively with “whether the launch received the hook in argv or verified its persistent setup (R-1A9YK)”.
- R-MJ1HM. In the summary replace “keeps the selected UUID” with “keeps the selected UUID and timestamp” as the detail
  already requires.
- R-X8YP0. Clarify the silent-hook rule. Replace “A launch still carrying an earlier-captured conversation is never told
  Restart cannot resume it.” and the corresponding heading with “A launch carrying an earlier capture gets no
  silent-hook warning.” Replace “Why: Restart can resume it.” with “Silence alone does not invalidate the earlier
  capture.”

### Routing and documentation

Add missing `implements` entries in the respective module manifests. Map `harness-grok` to the GUI launcher, helm store
and the owner of the typed session label. Check GUI Settings and session views for independent Grok decisions and map
them if needed. In helm sessions include `agent-integration`, `launch-agent-options`, `launcher-flow`, `agent-cli-core`
and `agent-cli-environments`. In the helm store include `agent-cli-approvals`, `agent-cli-launch` and
`session-status-row`. In the supervisor store include `hosts-connection`. Keep any entries already added by the
prerequisite. Include new files in the owning module's claims where required.

In addition to the guides above, update affected passages in the website's `agents/agent-wrappers.md`,
`using/start-a-session.mdx`, `using/launch-templates.mdx`, `using/approve-agent-requests.md`,
`using/stop-restart-resume.mdx`, `using/session-list.mdx` and `using/settings.md`. Cover unbinding, permanent deletion
of incompatible templates, approval limits, batch exceptions, the same opt-in and the user's responsibility for wrapper
commands. Check `using/new-terminals.md` if its older sessions can include Grok. Preserve the reserved `grok:` prefix.

Test the listing in the table and JSON (schema 8), cached and fresh, including an integration-only row, a command
containing secret-looking text and each Grok declaration. Confirm that a late callback or ancestor correction for an
incompatible old launch preserves the selection, emits the correct notice and never enables Restart, stops a process or
causes a spurious missing-hook warning. Confirm that a retired choice fails even if a later template would override it.
Preserve template deletion without Undo when the stored fields cannot be saved. Keep the ordinary distinction between
eligibility failures and an admitted session whose program later fails to start.

### Planning concerns

- R-3BX7G. Yes. The new launch tag and required supervisor behavior need a protocol bump. Read the
  `crates/farhelm-proto` contract and its launch, grid and direct-agent contracts, the agent-relay and agent-credentials
  shared contracts and `CONTRACT/durability-and-upgrades.md`. Check mixed versions as above and update affected
  fixtures. Keep grid and direct streams intact.
- R-6D400. No. The terminal host, its frames, hello, adoption, replay and snapshot formats and direct-agent checkpoints
  stay unchanged.
- R-RDJKN. No. No site fetches or feedback endpoint changes.
- R-ZM4W8. Yes. The durable launch tag and commands for new launches change, and the reported evidence format might.
  Read both store contracts, `CONTRACT/durability-and-upgrades.md` and `CONTRACT/settings-and-preferences.md`. Keep old
  launch tags, commands, locators and settings readable, including defaults. Check pinned examples and upgrade fixtures
  against actual data.
- R-QMPWJ. Yes. Old launches, callbacks and pending reports can still reach the new build. Read
  `SHARED/running-sessions.md`, the terminal-host and agent-host contracts and `CONTRACT/durability-and-upgrades.md`.
  Preserve old callbacks and forwarders. The old CLI choice gets a specific refusal under R-6W088. No direct agent
  changes.
- R-C5698. No. No Farhelm installer, updater, Mac bundle or release artifact layout changes.

The first, fourth and fifth checks cover older components, persistence, restarts and live upgrades. The agent's
terminal, CLI choices, instructions, refusals and listings change (`CONTRACT/harness-grok.md`,
`CONTRACT/agent-cli-launch.md`, `CONTRACT/agent-cli-core.md`, `CONTRACT/launch-agent-options.md`,
`CONTRACT/session-status-row.md`, CLI agent and hook contracts). Existing approval requirements stay intact. No new
outbound connection, credential flow, trust grant or destructive action. Test turns use existing vendor access only
under the agreed limits. Accepting evidence is a trust decision. Check the Grok and capture contracts,
`CONTRACT/security.md` and `SHARED/running-sessions.md` and fix the security routing above. No new per-harness branches
outside the dispatch map and no provider behavior changes. The declared edges and the fixes above cover these effects.
No new trigger is needed.

## Release note

No release note needed.

## Decisions

### 2026-12-12: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-12 (claim 354802).
>
> ### How can we verify Restart with a signed-in Grok Build 2.x?
>
> Farhelm's current Grok choice targets 1.x. You chose a separate Grok Build 2.x choice, keeping old sessions and
> requiring Restart to reopen the exact conversation with the saved permissions. If Farhelm mistakes a subagent's report
> for the user's, Restart could open the wrong conversation. It must also refuse an incompatible old command before
> stopping anything.
>
> I verified a separate copy of unified Grok 2.0.15. In two signed-out sessions in one folder, each had its own backend.
> The backend ran the hook, but only its parent Grok command carried the option for a private backend. The reports I saw
> included a conversation ID but no saved conversation path, even after switching conversations and submitting a prompt
> offline. Opening a specific conversation required sign-in. These observations don't establish what a successful turn
> saves or reports. The installed CLI is 1.0.106. Using the existing login would require a refresh, outside the agreed
> limits. I left the installation and login alone.
>
> I recommend providing an isolated, already authenticated 2.x test profile for the executor. That lets us verify the
> command and flags, Guarded under permissive defaults, YOLO and Custom, hook timing and fields, the private process
> that sent each report, child rejection, the exact saved files, prompt delivery, named starts, `/new`, Restart and
> independent cleanup in a shared folder. Include old-command compatibility where it can be proved. Keep credentials out
> of the answer.
>
> Alternatively, supply equivalent redacted observations for a specific 2.x version covering those checks. That avoids
> giving the executor account access but takes a hands-on run. If neither is available, I recommend deferring the
> switch. That leaves the existing 1.x integration in place. I propose no relaxation of the checks on who sent a report
> or which conversation it identifies.

The maintainer's answer:

### Answer: use the maintainer's signed-in Grok Build 2.x and normal config

The maintainer answered this block themselves on 2026-12-12, in the landing monitor's conversation. They upgraded the
installed Grok CLI to Grok Build 2.x with `grok update --channel unified`, signed in, and said the agent is fine to just
use their config.

So the executor may run the real Grok checks the plan needs against the installed, signed-in Grok Build 2.x with the
maintainer's normal Grok configuration and login, instead of an isolated, separately authenticated profile. A refresh of
that login during the checks is acceptable. That covers launch, permissions (Guarded, YOLO and Custom), prompt delivery,
named starts, `/new`, hooks and subagents, which conversation files a turn saves and what its reports carry, and Restart
of a specific conversation, including whether old 1.x resume commands are compatible where that can be shown.

The plan's other limits stand. Confirm `grok --version` starts with `2.` before relying on it. Leave the installed
version and channel as they now are. Run checks in disposable project folders. Leave existing hook and trust settings as
found: anything a check has to add goes in its disposable folder or is removed afterwards. Spend no other vendor's
turns, and leave live Farhelm alone. Nothing about the checks on who sent a report or which conversation it names is
relaxed.

### 2026-12-12: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-12 (claim dd1252).
>
> ### What should count as proof that Grok Build can resume this conversation?
>
> You chose a separate Grok Build 2.x agent and required Restart to reopen exactly the session's own conversation. You
> also authorized signed-in checks. On 2.0.15 I reopened a new conversation by ID and got its code word back. That shows
> the CLI can do it. Farhelm still needs to verify the target **before stopping the running agent**. Getting this wrong
> could append work to another conversation.
>
> I recommend approving both changes below for 2.x. They let Farhelm check the saved conversation and the process that
> reported it. They require support for Grok's database and a specific process layout. A change to either can make
> Restart unavailable until Farhelm catches up. Keep refusing Restart if verification fails. Keep all old Grok checks
> and the separate compatibility requirement. This test establishes no 1.x compatibility.
>
> The alternative is to defer the switch until Grok supplies verifiable evidence under the approved rules. Shipping
> without Restart would drop a requirement. No code has shipped.
>
> #### Which files can Farhelm check?
>
> A fresh start reported the ID. After the first reply the hook gave the absolute path of a transcript. Its entries
> contained only role and message. The ID occurred in the path alone. Two files elsewhere in the same Grok store held
> the ID and agreed on which saved state to load. Neither path came from the hook. Checking the metadata alone could
> miss a deleted or replaced conversation database.
>
> **R-MJ1HM today** (the plan already approves adding “and timestamp”)
>
>> At Restart, missing or mismatched Grok evidence withdraws the offer but keeps the selected UUID; Farhelm never
>> derives a path, scans Grok history or picks another conversation.
>
> **Proposed R-MJ1HM**
>
>> At Restart, missing or mismatched Grok evidence withdraws the offer but keeps the selected UUID and timestamp.
>> Farhelm never scans Grok history, picks another conversation or derives a transcript path. Only the companion records
>> in R-BJG3D may be located relative to the exact reported path, solely to verify the reported UUID.
>
> **R-BJG3D today**
>
>> A Grok UUID is resumable only while its exact updates file starts with a matching record and its sibling summary is a
>> complete bounded document with the same UUID; a valid prefix is not enough.
>>
>> Readiness requires the bounded no-follow first record of the exact reported absolute updates.jsonl to use the
>> observed `_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a
>> complete, bounded UTF-8 JSON document carrying the same UUID at `info.id`. Farhelm checks that pair at report
>> admission and immediately before Resume (R-WAVPT).
>
> The approved replacement still requires “matching evidence at the exact reported absolute path” and verification of
> “the UUID in every required record”.
>
> **Proposed R-BJG3D**
>
>> At admission and immediately before Resume, bounded no-follow reads must verify the exact reported absolute path and
>> the selected UUID against the saved conversation. The existing locator requires the updates and summary pair. For
>> Grok Build 2.x the transcript lacks an embedded UUID, so the two saved session records must both verify it (detail).
>> A filename alone never suffices.
>>
>> For the existing locator, the first record of the exact reported absolute updates.jsonl must use the
>> `_x.ai/session/update` method and carry the UUID at `params.sessionId`. Its sibling summary.json must be a complete,
>> bounded UTF-8 JSON document carrying the same UUID at `info.id`.
>>
>> For Grok Build 2.x require a readable, nonempty transcript in the verified format at the exact reported absolute path
>> ending in `agent-host/projects/<project>/agent-transcripts/<UUID>/<UUID>.jsonl`. Both UUIDs must match the selected
>> UUID. Only then may Farhelm check `sessions/<UUID>/meta.json` and `sessions/<UUID>/session.sqlite` under that same
>> `agent-host` directory, including committed changes in the database's write-ahead log. The complete bounded metadata
>> and database manifest must both name that UUID and agree on the saved root, which must exist in the database. Never
>> modify vendor files, accept a prefix of a metadata document or retry a failed verification under another layout
>> (R-WAVPT).
>
> #### Which process owns the report?
>
> A nested Grok reported a new conversation without a child marker. The process check matters even when the report looks
> like the user's. On 2.0.15 the process that ran the hook was a Node backend. Only the Grok program launching it
> carried `--no-leader`. In a separate signed-out comparison the shared backend had the same apparent local-mode flags
> and survived both windows closing. The private backend listened on a socket named for the launching Grok process. I
> recommend requiring both pieces of evidence together and refusing any unverified layout.
>
> **R-ZWC3B today**
>
>> Grok uses the positional corridor, and its emitter, under the session's terminal, must carry a standalone
>> `--no-leader` in its option region (before any `--`).
>>
>> Farhelm attributes a Grok report to the process that ran the hook, after skipping hook trampolines. Missing emitter
>> argv, or the option beyond the `--` boundary, cannot establish that the emitter uses an owned backend.
>
> The approved replacement still requires an ownership option on the reporting process itself whenever an option is
> needed. It allows an optionless invocation only with a guarantee of a session-local backend.
>
> **Proposed R-ZWC3B**
>
>> Grok uses positional attribution under the session's terminal. Old Grok requires the emitter's own `--no-leader`.
>> Grok Build 2.x requires proof from both the emitter and its immediate Grok launcher (detail). Missing or ambiguous
>> proof refuses the report, including on pin replacement.
>>
>> Pin the process that ran the hook after skipping hook trampolines. For Grok Build 2.x require the emitter's own
>> verified private backend options and a `--listen` socket bound by the verified CLI layout to the process ID of the
>> Grok invocation that started it through its verified launcher. That invocation must itself carry `--no-leader`.
>> Require each option as a standalone argument before any `--` on its own process. A wrapper's option or a more distant
>> ancestor's option never counts. Never accept a shared backend.

The maintainer's answer:

### Answer: approve both proposed rule changes for Grok Build 2.x

The landing monitor answered this block on the maintainer's behalf, under the maintainer's standing instruction to make
a call on any block that is not a huge issue and record it for later review. A later change of mind is a follow-up, not
a reason to stop the plan.

Restart of a Grok Build 2.x session reopens its own conversation only after Farhelm has verified, before stopping the
running agent, that the saved conversation and the process that reported it are the session's own. Grok 2.x saves a
conversation and runs its hook differently from 1.x: the transcript the hook names carries the conversation's ID only in
its path, and the process that runs the hook is a backend whose ownership shows on the Grok program that started it, not
on itself. Deferring the switch would drop Restart, which the maintainer required, so the executor's recommendation is
taken:

- **Which files Farhelm checks (R-MJ1HM, R-BJG3D).** Approved as proposed. For Grok Build 2.x, Farhelm verifies the
  exact reported transcript path and its two UUIDs, then the two saved session records (the metadata and the session
  database, including committed changes in its write-ahead log) under the same `agent-host` directory, located only
  relative to that reported path and only to verify the reported UUID. Both must name the UUID and agree on the saved
  root. Farhelm still never scans Grok history, picks another conversation or modifies vendor files, and a failed check
  withdraws Restart rather than retrying under another layout. The old Grok locator keeps its current checks.
- **Which process owns the report (R-ZWC3B).** Approved as proposed. For Grok Build 2.x, a report counts only with both
  pieces of evidence: the reporting backend's own private-backend options with a `--listen` socket bound to the process
  ID of the Grok invocation that started it, and that immediate Grok invocation carrying a standalone `--no-leader`
  before any `--`. A wrapper's or more distant ancestor's option never counts, a shared backend is never accepted, and
  missing or ambiguous proof refuses the report. Old Grok keeps requiring the emitter's own `--no-leader`.

This does not relax who may report for a session or which conversation a report may name: it requires 2.x's evidence
where 2.x puts it, in addition to what was already required. Restart stays unavailable whenever verification fails, and
when Grok changes its database or process layout until Farhelm catches up; say so where the user sees Restart withheld.
Keep all old Grok checks and the separate requirement for proving 1.x compatibility, which this test did not establish.

### 2026-12-12: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-12 (claim 33d6db).
>
> ### May Farhelm follow a new conversation Grok opens after showing a Restart error?
>
> You chose a separate Grok Build 2.x agent. Restart must reopen the session's own conversation. You also approved
> checking the reporting process, the exact transcript and both saved session records before stopping the agent. The
> checks can all pass and Grok can still open a new conversation.
>
> On signed-in 2.0.15 I reopened a conversation by its exact ID, including from a clean profile with only those three
> conversation files. When I pointed Grok at a different data directory without that conversation, leaving the original
> files intact, the identical command in the same project showed a lookup error and a picker. Before I touched the
> picker, Grok reported a new conversation with a different ID. Switching back restored the original history. Grok also
> documents this behavior on a lookup timeout. I didn't reproduce a timeout.
>
> The error is visible in Grok. The surprising part is what happens to the **next** Restart. The new report looks just
> like starting a new conversation on purpose. Under the usual rules it displaces the previous target right away.
> Restart becomes unavailable until Grok reports a verifiable conversation again. If the user continues in the new
> conversation, Restart will follow that one. The original files stay on disk but the user may need to reopen the
> original conversation in Grok themselves. A caller restarting from an agent or a marked batch may never see the error
> in the terminal.
>
> I recommend accepting that narrow limitation and explaining it in the Grok guide. Keep every check before stopping the
> agent. Refuse if Farhelm knows the target is unavailable. Never run a fresh command or retry on a different target. An
> error inside Grok after it starts is the only case at issue. No change to old Grok compatibility. I verified that
> Guarded still asked before an edit on reopening a previously unrestricted conversation under a permissive default.
> That doesn't establish that any old 1.x command works.
>
> The alternative is to defer the switch until Grok has an interactive option that exits on lookup failure. I found
> none. Checking for a changed data directory alone can't prevent a timeout. Ignoring new reports would break tracking
> when a user deliberately changes conversations. No code has shipped.
>
> #### Proposed exception in the Grok rules
>
> No current rule covers this. Add the following, using its assigned ID for “Grok lookup failure” below.
>
>> After Farhelm checks the saved target and invokes Grok Build 2.x with its exact UUID, Grok may visibly report failure
>> and open a new conversation itself. Farhelm follows the usual accepted reports even then. A new selection supersedes
>> the previous target and stays pending until verified. Farhelm never retries with a fresh command or another target.
>> This exception does not apply to old Grok.
>
> #### Changes to the Restart promises
>
> Only the following clauses change. Keep the existing tracking gaps and the missing Claude transcript behavior.
>
> - R-75ND8 currently says “always preserves the conversation, except R-KFY26's missing Claude transcript”. Replace with
>   “always preserves the conversation, except R-KFY26's missing Claude transcript and Grok lookup failure”. In detail
>   replace “The one exception is a Claude session whose reported transcript does not exist, which has nothing to resume
>   and starts fresh (R-KFY26).” with “A Claude session whose reported transcript does not exist has nothing to resume
>   and starts fresh (R-KFY26). Grok Build 2.x itself can open a new conversation after a visible failure (Grok lookup
>   failure).”
> - R-3XDE5 currently says “the one fresh start is R-KFY26's” and “The only case in which Restart starts fresh is
>   R-KFY26's.” Replace with “only R-KFY26 runs a fresh command, see also Grok lookup failure” and “Only R-KFY26 runs a
>   fresh command. Grok Build 2.x may itself open a new conversation after a visible failure (Grok lookup failure).”
> - R-KFY26 currently says “this is the only case in which Restart starts fresh”. Replace with “this is the only case in
>   which Farhelm runs a fresh command on Restart (see also Grok lookup failure)”.
> - R-3VMY2 currently says “(Claude exception in R-KFY26)”. Replace with “(exceptions in R-KFY26 and Grok lookup
>   failure)”. After “Restart resumes exactly that conversation (for example `claude --resume <conversation-id>`).” add
>   “The exceptions are R-KFY26 and Grok lookup failure.”
> - R-NWSAY currently says “R-KFY26's missing Claude transcript is the only case in which Restart starts fresh.” Replace
>   with “Only R-KFY26's missing Claude transcript makes Farhelm run a fresh command. Grok lookup failure is visible.”
>   In detail replace “and that is the only case in which it does” with “and that is the only case in which Farhelm runs
>   a fresh command. Grok lookup failure is visible”.
>
> #### What the warning and Restart should say
>
> On fresh starts Grok reported the ID by the first prompt. The first submission still had no transcript path. The first
> report with the path arrived after the reply. A successful load included the path immediately. Keep the missing-report
> warning a minute after the first qualifying Enter when setup was verified and no ID arrived. A long turn with an ID
> already reported should never cause that warning.
>
> - R-S249S currently says “or says that an installed hook normally reports after the first prompt while the agent is
>   still running.” Replace with “or explains the normal timing while the agent is still running. Antigravity (TUI)
>   normally reports after the first prompt. Grok Build 2.x normally reports its ID at startup. Restart needs the saved
>   records too, normally after the first reply for a new conversation or on load for a saved one.” Keep the approved
>   old Grok exception.
> - R-TPNTJ currently says “The warning names the agent and when it normally reports its conversation, using the same
>   timing as Restart's explanation, and says Restart cannot resume until that report arrives.” Append “For Grok Build
>   2.x both explanations distinguish the ID from the saved records (R-S249S). Only a missing ID report triggers this
>   warning.”

The maintainer's answer:

### Answer: accept the Grok lookup failure exception and the timing wording as proposed

The landing monitor answered this block on the maintainer's behalf, under the maintainer's standing instruction to make
a call on any block that is not a huge issue and record it for later review. A later change of mind is a follow-up, not
a reason to stop the plan.

The case at issue is narrow: Farhelm has verified the saved conversation and asked Grok Build 2.x to reopen it by its
exact ID, and Grok itself, after showing a lookup error, opens a new conversation. Farhelm never runs a fresh command or
picks another target, the original conversation's files stay on disk, and the error is visible in Grok. Deferring the
switch until Grok offers an option that exits on a failed lookup would hold back Grok Build 2.x support with no such
option in sight, and ignoring new reports would break tracking when a user changes conversations on purpose. So the
executor's recommendation is taken:

- **New Grok rule ("Grok lookup failure").** Add it with the proposed text: after Farhelm checks the saved target and
  invokes Grok Build 2.x with its exact UUID, Grok may visibly report failure and open a new conversation itself.
  Farhelm follows the usual accepted reports even then; a new selection supersedes the previous target and stays pending
  until verified; Farhelm never retries with a fresh command or another target; the exception does not apply to old
  Grok.
- **Restart promises.** Approved as proposed, clause for clause: R-75ND8 (summary and detail), R-3XDE5, R-KFY26, R-3VMY2
  and R-NWSAY (summary and detail) name Grok lookup failure beside R-KFY26, and keep saying that only R-KFY26 makes
  Farhelm run a fresh command.
- **Missing-report warning and Restart's explanation.** Approved as proposed: R-S249S explains the normal timing per
  agent (Grok Build 2.x reports its ID at startup; the saved records come after the first reply for a new conversation,
  or on load for a saved one) and keeps the approved old Grok exception; R-TPNTJ gains the sentence that for Grok Build
  2.x both explanations distinguish the ID from the saved records and that only a missing ID report triggers the
  warning.

Keep every check before stopping the agent, refuse when Farhelm knows the target is unavailable, and explain in the Grok
guide that after a lookup error inside Grok, Restart follows the new conversation if the user continues in it, and that
the original can be reopened from Grok itself. Old Grok compatibility is unchanged, and this answer establishes nothing
about old 1.x commands.
