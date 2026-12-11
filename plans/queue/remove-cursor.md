# Remove the Cursor agent type

## Goal

**Remove Cursor support.** Remove the Cursor agent type (launched as `cursor-agent`). Cursor's agent harness now ships
inside the unified Grok Build CLI (see the entry above).

The entry above is the separate request to replace Grok support. This plan (`remove-cursor`) has no dependency on it.
Make no change to Grok or OpenCode behavior, even if those plans land first. Do not infer a relationship between saved
commands, credentials, conversations or permission flags of different programs.

## Approved behavior and acceptance criteria

- The upgraded helm offers no Cursor agent type, even as an optional declaration on a command. Remove it from the
  launcher, search, Settings, template choices, prompts, selectors, model catalog and inference (including older
  models), CLI discovery, instructions and advertised capabilities. The helm refuses new Cursor launches through old
  clients, templates, shortcuts, API, agent create or spawn, Clone, Replace, Restart, managed checkouts and environments
  alike. Recognize the old `--agent cursor` spelling and refuse the retired choice with a remedy, even for agents that
  learned it earlier. Keep `cursor` reserved against a new custom ID. User-supplied programs, literal model names on
  another type and ordinary commands follow their usual rules, including commands that happen to invoke `cursor-agent`.
- Existing installations keep their sessions across updates, including running, exited, interrupted and cached rows. The
  stored launch and its original permission classification survive. Keep terminal access, generic activity and the
  existing one-way YOLO warning, ordinary session controls and history, without adding tracking or resumption. No
  automatic substitute. Keep any saved wrapper and folder history. Hide Cursor setups from recent launch choices. Saved
  templates and bindings remain readable. The incompatible agent field stays visible and blocks save and application,
  including quick launch, until corrected or removed. Permit ordinary template correction and deletion. A failed attempt
  changes nothing.
- For an existing Cursor source (structured agent or declared command), refuse plain Replace including bulk, agent clone
  and inherited spawn with a reason pointing to Replace with or a new launch. Use the ordinary disabled or refusal
  states on the row and header. An interrupted card offers Replace with in place of Replace. Clone and Replace with keep
  the ordinary title, destination and mode-specific constraints. Pre-fill the recorded launch for editing, with Cursor
  shown as an incompatible saved value. Require a different agent, a new launch choice or clearing the command's
  declaration to proceed. Apply the usual field reconciliation, permission, confirmation, trust, prompt and source
  guards. Preserve an authored command. Never infer a new launch by parsing a stored command.
- Reconciliation of creates accepted before the upgrade keeps its original contract. An otherwise eligible request may
  recover the previous checkout reservation including the original resolved Cursor launch and prompt. Refuse a retry
  that no longer resolves under the existing rules. Preserve fingerprint, deletion and key reuse semantics. Never
  redirect a retry to Grok or create a duplicate because a choice was retired.

## Implementation outline

Keep the serialized harness tag readable. The current tag is also a member of the list used by pickers and the CLI.
Separate supported choices from stored identities in `crates/farhelm-proto/src/launch.rs` and audit every `ALL` and
`BUILT_INS` consumer. Follow `AGENTS.md`, "Code rules", and the supervisor's `agent_kind/mod.rs` map. Put the admission
decision in the exhaustive harness methods. Use the shared launcher fold, validation and incompatibility reporting for
templates and drafts. Remove active compiler branches, offers and vendor launch arguments in the helm's `launches.rs`
and proto, retaining only what old records and already accepted work require. Keep the saved-command and session paths
distinct from new admission. Use the helm's existing refusal points in sessions, templates and agent requests including
direct copies, before any launch or destructive effect. Check CLI parsing and old agent instructions. Keep the current
wire shape and avoid new supervisor requirements by enforcing policy in the helm. Check peer compatibility explicitly.
No database migration, new registry or recovery mechanism.

Keep old sessions' actual kind and fields. Reuse the missing-terminal card's existing choice of primary action without
applying the legacy Delete-only flag. Respect `AGENTS.md`, "Frozen material". Do not upgrade or run vendor programs.

### Where to make the change

The user asked to remove the type. These are implementation suggestions, constrained by the storage, lifecycle and
compatibility promises below.

- `LaunchHarness::BUILT_INS` currently drops only the Custom marker. Keep exhaustive coverage in `ALL`, including
  history, and check consumers that reach straight into it. In particular `templates/fields.rs` initializes a new Agent
  field from the first element, currently Cursor. `agent_instructions.rs`, `main.rs`'s `parse_agent_type`, and the
  helm's `custom_agents.rs` listing are separate paths. Keep the ID reserved through the existing decoder. No changes to
  the public custom-agent protocol.
- Stop publishing the `auto` and `composer-2.5` Cursor rows or inferring Cursor from family names. Check the GUI's
  pre-catalog family list too. Use the ordinary literal-ID rules for other agents. A template that sets just a model is
  still a partial template. Do not strip a user-entered command, transfer a Cursor wrapper to another harness or carry
  over Custom approval words after an agent change.
- Keep command edits explicit. Clearing a declaration alone may leave a resume command or `{farhelm_args}` inapplicable.
  Ask for the ordinary corrections and the required YOLO assertion through the existing validation path. Never rewrite
  authored commands.
- Use `SessionLaunch::agent_type()` for both forms in launch checks. Keep the shared `validate_new` shape compatible
  with stored data and same-protocol peers. Enforce admission separately. In particular, leave the supervisor's initial
  prompt validation and encoding for existing resolved launches and approved recovery intact. Keep
  `refuse_retired_source` for old containers separate, as it also gates terminal and metadata access.
- Enforce retirement in the new helm, including selection by old clients. `sessions::mode_from_source` is the common
  copy point for plain Replace and agent clone. Inherited spawns reach `agent_requests::inherited_spawn_resolution`
  independently. Preserve authority, identity, idempotency and reconciliation order. Keep the mixed-version supervisor's
  validation and execution of already composed payloads compatible, including prompt handling. No promise to constrain
  an old helm that still offers Cursor.
- Keep template save, applicability and eligibility separate. Use the editor's existing “Cursor (not offered)” fallback
  in `templates/editor/rows.rs`. Name the agent field and say to change or remove it. Saving is unavailable until valid.
  Keep the permanent deletion label and lack of undo when incompatible. A lit shortcut can be cleared. A refused
  template sequence changes none of the draft, even with a later valid override. Omit Cursor from recent choices at
  presentation so the folder, checkout and recipe histories retain their own semantics.
- Preserve keyed retry resolution in `create_for_agent`. The CLI can recognize `--agent cursor` without offering it.
  Refuse this choice when resolving new launch intent. A blanket parsing failure must not preempt applicable recovery.
  An unresolvable retry fails under R-WAKXR. If the same request still resolves after a template edit, preserve
  reconciliation at the existing lookup point, including the accepted prompt and launch on a managed checkout. Do not
  recompile those as new launches. Keep existing source, approval, fingerprint and YOLO checks.
- Keep normal precedence for unavailable hosts, busy environments and the former container model's Delete-only sessions.
  Retain split menus and disable plain Replace in the row and header. Bulk dispatch follows ordinary guards and refusal
  display. A refusal points to Replace with. Whenever a reachable host reports no agent terminal, including outside
  Interrupted, use the existing recovery card. Explain that Cursor cannot restart, offer Replace with and ask for
  another agent or command through the existing form.
- Keep the old docs link as an upgrade explanation, out of active agent discovery. Under
  `website/src/content/docs/docs/` cover `agents/cursor.md`, `agents/index.mdx`, `agents/custom-commands.md`,
  `how-it-works/agent-hook-injection.md`, and under `using/` cover `start-a-session.mdx`, `stop-restart-resume.mdx`,
  `session-list.mdx`, `approve-agent-requests.md`, `launch-templates.mdx` and `new-terminals.md`. Account for users
  upgrading past both the terminal change and this one.
- Keep historical fixtures and marks used by old sessions. Split the live drift matrix from coverage of stored variants,
  so no harness upgrade recipe, live case or staging step requires Cursor. Preserve coverage of the remaining harnesses,
  including model selection, approvals, named starts and permission warnings. Review the executable examples and
  inventories in active instructions, including `.agents/real-agent-tui.md` and `docs/harness-drift-tests.md`. Do not
  change frozen release material.

## PR shape and checks

Make the removal one coordinated breaking PR across selection, admission, lifecycle, help and affected contracts so no
intermediate commit strands old records or advertises a dead action. Remove this TODO entry in the last code PR. Follow
`AGENTS.md`, "Changelog fragments" and "Tests and validation".

Use isolated, targeted tests for old JSON in a mixed database and cache, vendor-free adoption across restart, intact old
permissions, status and history, visible repairable templates and bindings, refusal through GUI, CLI and API including
stale payloads, copied commands and batch actions, user-chosen replacement, pre-upgrade keyed work and ordinary launches
of remaining types. Check no request refused for Cursor retirement creates, deletes, prompts for approval, mutates
defaults or provisions a host. Exercise generic commands that spell the executable, retained OpenCode and Muse behavior
and any grandfathered custom IDs. Cover command repair, inactive tabs, permanent template deletion, an omitted stored
permission and escalation from a non-YOLO assertion, missing terminals outside Interrupted, Cursor-only and mixed marked
sessions under both confirmation settings, same-protocol peers in both directions and a still-resolvable checkout retry
with an old prompt. Check CLI help and discovery, affected drift and staging script self-tests without a vendor run,
docs links and spec routing.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/remove-cursor` (`plans/.agents/outside-files.md`, "Files outside the repository").
Continue the same record if already opened during claim setup. If it exists, read it all and reconcile earlier work with
the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's "When records are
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
`farhelm-plan-remove-cursor-watchdog.json` in the parent of the executing checkout as the status file, outside the
record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories. Carry
the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their logged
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
per step 6. Use `plan/remove-cursor/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections into the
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

Apply all must-change entries below in the PR that removes the launch choice. Check each changed rule against its
history, retire the IDs of removed rules in `spec-lore/HISTORY.md`, update headings and the Cursor part's introduction
and scope to cover retained data, replace dead test citations and keep every affected summary conservative on its own.
Keep the rule for old status readings, the absence of conversation tracking and Restart for existing launches, and all
OpenCode and Muse promises. Keep declarations for modules and docs still responsible for these promises. Add
`harness-cursor` to the implements lists of modules directly responsible for honoring or refusing the old choice,
including affected CLI, helm session and agent requests, launcher, template and recovery surfaces. Map the affected
website pages to the promises they actually document. Check participant lists, claims and dependents with
`scripts/spec-for` on the final paths and both sides of changed mappings. Run the mandatory independent spec reviews in
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, before pushing any PR carrying spec edits and on the
whole stack. An unlisted change requiring the maintainer is a block under step 10 unless a later Decision covers its
wording.

For routing, keep the existing proto launch, helm launches, supervisor agent kind and GUI harness edges. Check and fill
the following gaps in the same PR.

- Add `harness-cursor` for GUI launcher, templates, session list and session pane, helm sessions and agent requests and
  CLI agent. Add `agent-cli-launch` and `harness-cursor` to the parts in `SHARED/running-sessions.md`.
- Include `launch-agent-options` for GUI templates, `sessions-lifecycle` for session pane, `launcher-flow` for helm
  sessions and `session-creation` for CLI agent. Trace shown-frame consent and host handoff, adding `helm-connection`
  and `hosts-ui` respectively where the decision is made. Omit passive callers.
- Keep R-9BQA6, R-K14V2, R-XAP08 and R-X3YRS for existing launches. Rename the selector warning heading (R-CY72P).
  R-GGZXH changes the confirmed eleven-agent decision under R-F64VS. Update `enforced_by` when replacing
  `cursor_launches_preserve_intent_without_conversation_integration`,
  `a_saved_cursor_template_can_reset_to_explicit_yolo` and
  `an_older_astra_keeps_its_efforts_and_custom_cursor_spelling`. Preserve independent coverage of R-79PS0, R-XB084,
  R-DHX8N and R-TQZ9Q.

### Concern answers

The Codex Guarded plan independently identifies the same clarification to R-N7W3Q. If that exact summary is already on
main, keep it. The rule governing which launches can be inherited remains R-89YGK.

- R-3BX7G. Yes. A newer helm refuses a previously valid selection. Check `crates/farhelm-proto/CONTRACT.md`, its launch,
  grid and direct-agent contracts, `crates/SHARED/agent-relay.md`, `crates/SHARED/agent-credentials.md` and
  `CONTRACT/durability-and-upgrades.md`. No new message, schema, enum spelling, grid fixture or required peer behavior.
  Keep same-version supervisors able to handle already compiled launches from older helms. If that is infeasible, apply
  the protocol rules and surface any change of scope.
- R-6D400. No change to terminal or agent host wire, adoption, replay, client tags, snapshots or checkpoints.
- R-RDJKN. No change to release or update payloads, site requests or feedback. Only live documentation changes.
- R-ZM4W8. Yes. Stored Cursor intent becomes ineligible for new launches. The helm and supervisor store contracts and
  `CONTRACT/durability-and-upgrades.md` and `CONTRACT/settings-and-preferences.md` govern the unchanged bytes. Restarts
  keep sessions, templates, bindings and stored history. Never filter an entire record collection or erase state to
  retire a choice.
- R-QMPWJ. Yes. Older agents can still request Cursor. `SHARED/running-sessions.md`, the terminal and agent host
  contracts, durability rules and `crates/farhelm/src/agent/CONTRACT.md` govern this exception. Keep command names,
  paths, flags, parsed output formats and terminal behavior. Update help and discovery. Refuse only the removed choice,
  including requests made by already running agents.
- R-C5698. No change to installer, updater, bundle or release layout.
- No new connections, credentials, trust decisions or destructive actions. Keep the existing source protections and
  confirmation paths. No new harness or provider comparisons outside the exhaustive decisions named in `AGENTS.md`,
  "Code rules".

### Must honor

Keep each of these rules in force, subject to the explicit exceptions below.

- R-G9KB0 — Input acts on the frame shown
- R-XRNS6 — Early input before a background update
- R-84SW3 — What returns from Hosts to Sessions
- R-STXSN — Product parts govern observable behavior
- R-F64VS — Conflicts with maintainer-confirmed decisions are raised first
- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-JF35D — The command-line surface changes together with its mentions
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-PKF9T — One owning helm per supervisor
- R-RVEBF — Materialized representations stay transactionally consistent
- R-973H7 — Ported code carries its license notice
- R-765KA — General statements describe ordinary operation
- R-T9XA9 — Published release notes stay as published
- R-Y06B7 — The supervisor
- R-D81RN — The helm
- R-VVQ91 — Sessions
- R-KJ5VF — Same operation, same behavior
- R-0GZCQ — Failed operations surface
- R-EF0DR — Unsupported configurations are refused
- R-AF6SM — The hello settles protocol compatibility
- R-GHG95 — The additive rule
- R-BHMV9 — When the protocol bumps
- R-62WE3 — Shipped versions take only additive fields
- R-89FMC — One launch type
- R-Q543M — Resolved once, read everywhere
- R-CDEEH — The launch snapshot is provenance
- R-1JE66 — The snapshot is kept so old peers refuse
- R-5XAQR — Stored container choices stay readable
- R-4W7XQ — One source of default permissions
- R-MH24P — Omissions are filled, explicit choices checked
- R-Q190K — Stored omissions classify as YOLO
- R-MWNX1 — Remembering a permission
- R-05AM3 — Harness switching applies the same boundary
- R-S9TBB — Older remembered words
- R-2NW45 — Custom and its words go together
- R-KXF2K — Absent flags keep old digests
- R-XTVNJ — Templates keep custom words with Custom
- R-JY8JV — Custom is never remembered
- R-AZKKN — One template application function
- R-53JY9 — One reconciliation
- R-TZYXB — Reconciling model and effort
- R-M72RW — The eligibility fold
- R-5EZHH — Model-only templates are judged when applied
- R-0MJYJ — Catalog families
- R-HX6HR — Family words wait for the catalog
- R-YMH1Y — The effective YOLO answer
- R-7K330 — The ID reservation guards new IDs only
- R-RCSSY — New opens on the Agent tab
- R-89C82 — The form's order
- R-169ME — Messages stay beside the actions
- R-EYQVX — What search matches
- R-ZVB57 — Enter on an empty search
- R-WHFSN — A vanished choice
- R-KRCHY — Invalid combinations cannot launch
- R-EK891 — Raw words are kept
- R-P2C21 — Where Custom words go
- R-N4N6K — The helm owns the catalog
- R-79PS0 — Catalog policy
- R-58YZZ — A typed model keeps the harness
- R-98DHP — A model can choose its harness
- R-PZTP9 — Family words in the model field
- R-0WA5C — Model offered only by other agents
- R-XB084 — Older IDs as custom models
- R-SBTHP — Older models
- R-8RFZD — A harness switch clears what does not fit
- R-2456G — The danger banner
- R-RMC2Y — Permission memory
- R-XTM9M — Prefix memory
- R-KQFHG — A switch loads the new agent's prefix
- R-6PJ1J — What counts as YOLO
- R-YA7TT — The helm enforces the confirmation
- R-B42JS — Agents cannot start YOLO or command launches there
- R-JW1F1 — Copies of the stored command
- R-MHZA5 — New choices for a missing mode
- R-ZTZX0 — The destination's policy
- R-Q301Y — Retries and trust
- R-VBXRE — A template is hand edits
- R-BHA7C — Sessions do not remember templates
- R-GGHZ4 — Templates stack
- R-DSP39 — Application order and effects
- R-CM2KA — Quick launch applies templates the same way
- R-94924 — Refused templates apply nothing
- R-0ZDVS — What Save as template stores
- R-TPMHP — The editor shows what the template sets
- R-2AMC4 — Editor choices and the agent type
- R-BKGDB — Incompatible fields block saving
- R-ZMCGP — A refused save
- R-F116A — Delete and its undo
- R-NNAQK — Delete permanently
- R-RDBA3 — Template edits are last-write-wins
- R-M92Q2 — Command launches
- R-TG9PR — Declared types are agents
- R-RH97X — Built-in and undeclared agent types
- R-DMGBE — Composed commands are stored
- R-8P0EV — The conversation selector
- R-ZHT0B — The selector clears on a type change
- R-TGTSF — The selector is one-time
- R-EJHF8 — The Initial prompt box
- R-0Z8G0 — Where there is no Initial prompt box
- R-VR614 — The prompt draft
- R-KY4QV — The prompt in the create request
- R-Y27QW — The prompt in the start argv
- R-P62NG — The prompt is not stored
- R-9811D — Bash meaning is kept
- R-TFMRJ — Command-launch YOLO
- R-Z3TQ4 — Command lines are never read for meaning
- R-4Y697 — {farhelm_args}
- R-2XND9 — Opting into Resume
- R-VQ08N — One intended create
- R-J2SY6 — How long a retry key lasts
- R-WN0VK — Precondition failures
- R-Q8HQG — The refused-launch alert
- R-EZ7S8 — The plain warning line
- R-3XDE5 — Restart is offered only when it can resume
- R-2S4A6 — What Restart may and may not change
- R-9H18Q — Replace and the marked bar
- R-DYVAN — Declining resume keeps a session Interrupted
- R-C5FE4 — What an interrupted session offers
- R-C7SQB — A selector is a one-time start argument
- R-XAP08 — Cursor and OpenCode named starts
- R-S249S — No captured identity means no Restart
- R-SMPC8 — Stored identities stay usable
- R-NWSAY — Resume is never faked, and history never looks proven
- R-M69AZ — Launch flags
- R-T0VGE — Command launches
- R-HVVWM — Templates first, then flags
- R-64YSH — Validated like a GUI launch
- R-CYK8Y — A model can choose the agent type
- R-4R0NA — Custom agents in `--agent`
- R-9XRNS — A keyed retry is matched as sent
- R-WAKXR — A retry that no longer resolves
- R-ND66R — Managed-checkout retries reconcile first
- R-WS66A — Other keyed creates are judged afresh
- R-3VCPS — Inherited spawn retries
- R-EA1D2 — A prompt is sent once
- R-452P4 — Prompts and keyed retries
- R-FVC4K — Template edit
- R-WVMVV — No unsetting a field
- R-4BFBR — No switching launch kind by edit
- R-EAS4J — A write lands only on what the card showed
- R-M2T0G — Binding changes are all or nothing
- R-XXCZZ — Deleting a template clears its bindings
- R-9BQA6 — What Cursor does not integrate
- R-K14V2 — No stored resume command
- R-ZMSBZ — What OpenCode does not integrate
- R-8TTK1 — Custom agent IDs
- R-VAHF4 — The registered command
- R-XR5J9 — Declaring a custom agent in a Command launch
- R-W7W3F — What may be marked or launched directly
- R-12PKE — Refusals reveal New
- R-KANNM — Sequence refusals outside the launcher
- R-5519D — A supervisor restart never interrupts sessions
- R-4EKRW — Sessions reattach when the supervisor returns
- R-T1RQ1 — Sessions persist across app restarts
- R-RATX7 — Interrupted is a lost-track state
- R-CZ0W6 — Known exits keep their status
- R-W0R12 — Nothing respawns unattended
- R-5CAC5 — Lasting damage is never accepted
- R-0776A — Mixed versions are normal
- R-7H7DZ — Incompatible versions refuse to connect
- R-HECB1 — No compatibility across protocol versions
- R-JS9B1 — Only the greeting crosses protocol versions
- R-5V0X2 — No cross-version message handling
- R-FZ8NX — Persisted data is decided per feature
- R-7J8AC — Per-feature compatibility is not permission to lose data
- R-W79B6 — Surface potential data loss to the maintainer
- R-JPMV3 — The floor governs update mechanics
- R-H7DBX — Sessions from before launch kinds keep working
- R-XAK2B — Legacy sessions
- R-EY4Z6 — What a legacy session refuses
- R-92RSQ — Clone and Replace with of a legacy session
- R-C6P0Z — An interrupted legacy session's card
- R-VZZNA — Shared handlers serve the relay too
- R-NZB2S — Compilation depends only on the selection
- R-JB7V7 — Nothing derives a resume command
- R-0BF8P — Named starts are transient input
- R-X51GJ — The release model catalog
- R-128QJ — The custom agent catalog routes
- R-HQ281 — Template routes
- R-TQZ9Q — Absent, set and null template fields
- R-4X5BZ — Template fields are strict
- R-QWZHF — Agent template writes
- R-7D4TV — A fresh checkout freezes its whole launch
- R-BW4QS — What Farhelm does not claim for OpenCode
- R-EQPCN — Grok's agent kind
- R-JXPGW — Older Muse launches
- R-XZ82Q — Named-start facts per harness
- R-KPES3 — Adding a model to the catalog
- R-T25SQ — Folding models against the whole catalog
- R-ZRHPM — How templates are stored
- R-6AHDZ — One bounded create window
- R-SDCQG — Grouping recent setups
- R-WK3VG — Where helm state lives and what it holds
- R-V7NRR — What `{farhelm_args}` becomes
- R-FB2G4 — The prefilled folder
- R-5QZ93 — Recent history per installation
- R-Q6GC6 — Using a recent setup
- R-0S4WZ — Only the user's own selections teach defaults
- R-DA72H — Recorded only on success
- R-H041Z — The generic reader
- R-GK71Z — Readers never create lifecycle state
- R-J5SR4 — The harness support window
- R-V10HW — No hook, no pointer
- R-KEN4X — Clone of a checkout session
- R-J31VM — Replace with and a checkout
- R-T6ZVQ — Failed creates keep the session
- R-9MZ90 — No automatic repetition
- R-QE606 — Retrying an accepted create
- R-RAZTM — Reconciliation and its refusal
- R-A2BX8 — A newer farhelm accepts what sessions hold
- R-SNEXS — What is outside the surface
- R-ZD671 — Add beside, never replace
- R-V6CP2 — Old spellings stay accepted
- R-6TQQR — Changes to the surface are reviewed against it
- R-4VQPH — History records the explicit selection
- R-9X5HR — The list is served from records
- R-DS2K6 — The list is served whole
- R-2VW0Z — The missing-terminal fact
- R-PR742 — The helm keeps the prior status for `unknown`
- R-PWQWX — Where supervisor state lives
- R-BP4V9 — Derived `SessionInfo` fields
- R-MD34X — The ordinary create fingerprint
- R-W1XCE — Frozen fingerprint encodings
- R-J3J0B — Plain equality, and key reuse across an upgrade
- R-C5NQ2 — What a fresh-checkout fingerprint binds
- R-G2DD6 — Fresh-checkout recovery
- R-3DX2F — The fresh-checkout snapshot version
- R-TWG51 — An undecodable create mode is refused
- R-NCDCD — How a prompt is bound
- R-KF45V — Agent prompt reservations
- R-C9BZJ — Known pending attempts
- R-FBGS0 — Old encodings follow ordinary retention
- R-78B0E — The stored YOLO classification
- R-QYFNR — Matching a reservation from before the classification
- R-K205G — Agent requests across the classification
- R-AP3N5 — The Settings sections
- R-MYHGM — Unreachable hosts' sessions stay listed
- R-N7VQZ — Single-session actions
- R-87FAP — Bulk failures stay on their rows
- R-3V5KZ — When Restart/Replace is offered
- R-CH7N8 — Restart when possible, Replace when not
- R-HEN3Y — Rows whose Replace would end something running
- R-QJK5S — Rows Restart/Replace leaves out
- R-T6SEX — When Restart/Replace waits or is unavailable
- R-E517W — Restart/Replace progress and focus
- R-MSEN9 — Consent covers only what the prompt said
- R-9BG71 — The supervisor refuses more than was shown
- R-SBZ3E — What a refusal does
- R-HXPNJ — What the switch never skips
- R-7BF1B — An ended session's terminal stays viewable
- R-XSEK7 — Every terminal runs in a terminal host
- R-KBCWJ — Switcher rows
- R-DQXPF — Marks explain themselves
- R-TSY1J — The welcome pane's agent marks
- R-3TSBX — Split buttons
- R-46TP5 — Why Restart is unavailable
- R-CTR2H — Restart with stays reachable
- R-7PZ55 — The only command-line readers
- R-4RG51 — Permission-footer fixtures
- R-VX57K — Who may recover an unstarted preparation
- R-EMBB6 — The launch environment is a cross-version surface
- R-T7E3N — Every terminal is found again
- R-D7JN9 — The row's first line
- R-SEM24 — Abbreviations are never the only record
- R-Q8MNT — What the summary card names
- R-XJB4D — Observed YOLO on the card, not in the menu
- R-B7Q33 — One permission mark per row
- R-PE5YE — What the permission mark says
- R-DH80T — The custom-mode hover
- R-X3YRS — Observed YOLO escalates the shield
- R-P951M — Observed YOLO latches for the run
- R-9K96Q — Observed permission mode is display only
- R-KZ1EX — Agent identity colors
- R-2FVZK — Cached status after a supervisor restart
- R-311YB — Mute in the row menu
- R-W4NAV — Schema 26 converts each row
- R-0FPGP — Schema 26 does not guess
- R-MCT2Z — Retired containerized sessions offer only Delete
- R-5EYGS — Acting on marked sessions together
- R-B6ZV0 — What Stop ends
- R-0B625 — Restart with without a captured conversation
- R-19H3A — Validation before anything stops
- R-GAJC1 — When a command launch offers Restart with
- R-EFS5P — Clone is a pre-filled create
- R-4M5QD — Where a clone starts
- R-33S1Z — Clone is an independent create
- R-YXP5M — Clone carries the stored launch verbatim
- R-QK6P5 — What Replace launches
- R-5ET5A — Create first, then delete
- R-VXX1F — Replace with changes what runs in place
- R-8885F — Replace keeps the host and destination
- R-FZD2N — Replace with is a Replace
- R-2PHC8 — Replace with's launch button is the delete's confirmation
- R-Q8H6E — Spawn's failures
- R-115XT — The helm resolves spawn's launch
- R-ZEPEX — Safe spawn retries
- R-CRBR1 — What agent restart needs
- R-B9YFG — Agent restart runs only the stored launch
- R-C5WEG — Naming the program on Stop and Delete cards
- R-7K4D5 — Create and clone
- R-WF3TF — The agents listing
- R-Z7720 — An unknown agent ID lists both sets
- R-W5QJT — The templates listing
- R-G98D3 — JSON discovery
- R-TFNEP — The manual
- R-41NWD — The manual reaches nothing
- R-B77ZX — The verb list comes from the CLI
- R-SM6K2 — Recent setups
- R-QFTN1 — Clone creates a new sandbox
- R-NNPK9 — These stay in the sandbox
- R-9XTR3 — Replace never destroys the sandbox
- R-HE14H — Controls while suspended
- R-K3WPG — Delete removes the session in any state
- R-KC3RE — How far agent verbs equal REST routes
- R-MT5QX — The relay only bounds-checks a create
- R-6DFVM — Refusals printed to a terminal
- R-T2TN6 — Agents verify the GUI without a human
- R-WTHDF — Ported-code notices travel with the GUI crates
- R-XK5ZE — The observed-YOLO latch drives the shield
- R-Z7K9Q — Template write and delete cards
- R-2SP52 — Permissions on template cards
- R-CZKAR — An approved checkout retry
- R-HNG9K — A completed checkout attempt
- R-8C1PK — The agent YOLO rule
- R-KMZV5 — The YOLO rule at approval
- R-6HYAQ — Only an exactly composed launch is non-YOLO
- R-811C1 — A retried checkout create with an agent prefix
- R-397JH — Guards travel with the launch
- R-EY9J7 — The prompt stays out of the stored launch
- R-GJ2XP — One conversation-selector check
- R-RH01T — Quick launch is New's path
- R-AQDRR — Applied recents keep their installation
- R-6S398 — Model row order
- R-BE3BQ — The host's default folder
- R-56NCB — Which prefix a switch loads
- R-NTGC2 — The declared agent type offers only declarable types
- R-WZ9QD — What keeps or clears the prompt
- R-DT3YT — Acting on what was shown starts at the control
- R-68T9A — Failed saves
- R-9H90D — Every template shortcut ends in one dispatcher
- R-95N90 — Delete judges the stored template
- R-FW585 — Where an unusable reference sends the user
- R-QR5S8 — A refused batch changes nothing and says so in the launcher
- R-E3M68 — Save as template validates like the editor
- R-9E7MH — Recent setups for containers
- R-AZ03K — Clone of a container session
- R-ZKWC6 — Restart and Replace in a container
- R-6BR2C — Retired containerized sessions support Delete only
- R-TS670 — Stored retired configurations still load
- R-R6TZG — Consent, warning and status text reaches assistive technology
- R-KE5VJ — A stopped session's card is home
- R-07RYQ — Host text is escaped
- R-P14BV — A batch applies all or nothing through hand edits
- R-1V9GY — The editor draft holds the wire fields
- R-72V1B — Editor choices use the shared capability answers
- R-GFBK1 — A Command template offers only declarable types
- R-J8PDG — Drift tests leave the real vendor configuration alone
- R-TX2BM — A private mirror per drift case
- R-7241Y — The persistent-hooks guard
- R-25XFK — The spawn grammar
- R-583WC — The asking CLI
- R-RMDS0 — The listing JSON envelope
- R-4WHFW — The templates listing
- R-7XYR0 — A session's agent label
- R-NW1CY — The OFFER cell
- R-FTJJ4 — The creating CLI
- R-9FN1W — The template write grammar
- R-RH61W — Closed and well-formed launch choices
- R-0M53W — The manual is generated
- R-1QASV — One path with REST
- R-8W6MT — Clone reads its source live
- R-Y95TV — The `agent` field is a closed vocabulary
- R-V03Z5 — The agents listing
- R-PNGFN — The helm composes an agent's launch
- R-H2DPE — What a create sends
- R-D4D9C — Resetting a template's choices
- R-5Z9R4 — Inheriting spawns
- R-SCFE9 — The request digest
- R-791W0 — The digest is frozen
- R-0Z7AZ — The fingerprint replaces the resolved fields
- R-A0RYG — Inheriting spawns keep the launch fingerprint
- R-DWH4Q — The managed-checkout identity
- R-P0J9P — Confinement per verb
- R-4M20R — Cloning an environment session
- R-TQM8X — Environment launches are checked before the card
- R-V36Z3 — The card shows the whole template
- R-6FCWV — Launch choices from inside an environment
- R-YJGVF — No clone from inside an environment
- R-S521F — The one refusal sentence
- R-CPHK4 — Recipe templates are the GUI's
- R-PQX7A — Cloning an environment session
- R-KEW1Q — No keyed environment launches
- R-4DZPF — Every new environment asks
- R-1F0W7 — A keyed retry relaunches only what it agrees with
- R-F9K19 — What a restart offer says
- R-8J5JV — A restart without a `resume` offer is refused first
- R-VE4WN — Validating the replacement launch
- R-E8RX5 — A session's launch is otherwise immutable
- R-RG0ME — What a named Restart with bypasses
- R-XC261 — Resolve, ask, recheck
- R-6CE4M — The card is the approval
- R-QK3AE — A plain restart is held to the launch its card showed
- R-P9FQE — The agent YOLO rule
- R-183AG — Helm-written fields
- R-KG4WS — Deleting a template clears its shortcuts
- R-5KF5P — Remembered wrapper prefixes
- R-E37RX — Status comes from sampled screens
- R-XBHY2 — The generic reader counts samples
- R-GPJJR — Before the first comparison
- R-FFRWB — The YOLO latch
- R-30RW7 — The latch lives in the run's sample cell
- R-CB51Q — `screen_yolo` on the wire
- R-M29V6 — Plain Replace's guarded answer
- R-GX1XF — Replace with sends no intent key
- R-CA47T — The interrupted card's Replace
- R-Y7NHS — Restart with is resolved at the helm
- R-58387 — Retries reconcile their original snapshot
- R-43TD4 — Replace with reuses the replace endpoint
- R-ENS24 — Replace with stays on the source's host
- R-VG5KV — Replace with keeps the folder
- R-JBGB5 — A retry that finds the host starts nothing
- R-K6TGZ — The supervisor handover after Restart to update
- R-K532M — A new binary accepts what running sessions hold
- R-06A3M — Tab hosts across a restart

### Must change

The maintainer approved the product changes below, including the exceptions for previously taught commands. Replace the
quoted text in each rule, preserving unquoted details. For a removal, retire the ID.

#### R-WQSFF in `CONTRACT/harness-cursor.md`

Current

> Cursor is an agent type launched as `cursor-agent`, distinct from other tools that install `agent`. The command name
> `cursor-agent` is distinct from other tools that install a command called `agent`.

Approved

> Farhelm no longer offers Cursor as an agent type or command declaration. Its `cursor` ID stays reserved. Existing
> Cursor sessions and saved choices remain readable without conversion. Recent setups for Cursor are hidden, and
> templates that select or declare it keep their bindings but cannot be saved or applied until the choice is changed or
> removed. Recovery of previously accepted work is unchanged.

#### R-HPYP7 in `CONTRACT/harness-cursor.md`

Current

> The launcher states that Cursor tracking and Resume are unsupported; a Cursor session cannot be restarted, Replace
> starts it over, and Clone preserves its launch intent.

Approved

> Existing sessions that selected or declared Cursor cannot use Restart, Restart with, plain Replace, `agent clone` or
> `spawn --inherit-agent`. Clone and Replace with keep the saved launch editable and require changing or clearing the
> Cursor choice. An interrupted session offers Replace with. Retired containerized sessions still support only Delete
> (R-6BR2C).

#### R-1F3HD in `CONTRACT/harness-cursor.md`

Current

> Cursor's model is optional; `auto`, `composer-2.5` and literal custom model IDs are supported. There is no effort
> selector.

Approved

> remove this promise

#### R-0TFT7 in `CONTRACT/harness-cursor.md`

Current

> Cursor offers YOLO (default) and Custom permissions; YOLO adds `--force` and preserves explicit Cursor denies.

Approved

> remove this promise

#### R-GGZXH in `CONTRACT/launch-agent-options.md`

Current

> Agent launches for the eleven built-in agent types (list in detail, one experimental) carry the agent type plus
> supported model, effort and permission choices and an optional wrapper prefix. The eleven built-in agent types are
> Codex, Claude, Antigravity (TUI), the experimental Antigravity (ACP) (part `direct-agents`), Muse, Cursor, Grok,
> Goose, Pi, OpenCode and OMP. Model, effort and permission are carried where that agent type supports them.

Approved

> Agent launches for the ten built-in agent types (list in detail, one experimental) carry the agent type plus supported
> model, effort and permission choices and an optional wrapper prefix. The ten built-in agent types are Codex, Claude,
> Antigravity (TUI), the experimental Antigravity (ACP) (part `direct-agents`), Muse, Grok, Goose, Pi, OpenCode and OMP.
> Model, effort and permission are carried where that agent type supports them.

#### R-65SFS in `CONTRACT/launch-agent-options.md`

Current

> Model is optional for every harness and omitted models/efforts leave their flags out; OpenCode, Cursor and Grok offer
> no effort choice, and Grok accepts no model choice.

Approved

> Model is optional for every harness and omitted models and efforts leave their flags out. OpenCode and Grok offer no
> effort choice, and Grok accepts no model choice.

#### R-BFYED in `CONTRACT/launch-agent-options.md`

Current

> Cursor, Pi, OpenCode and Goose default to YOLO.

Approved

> Pi, OpenCode and Goose default to YOLO.

#### R-QTED7 in `CONTRACT/launch-agent-options.md`

Current

> Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse, Cursor, OMP) takes user permission flags, split into literal
> previewed words with no expansion; empty lists and incomplete quotes are refused. Custom is offered for Claude,
> Antigravity (TUI), Codex, Grok, Muse, Cursor and OMP: the user supplies permission flags instead of Farhelm's own. The
> launcher splits quotes and escapes into literal words and previews those words; it evaluates no expansions.

Approved

> Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP) takes user permission flags, split into literal
> previewed words with no expansion. Empty lists and incomplete quotes are refused. Custom is offered for Claude,
> Antigravity (TUI), Codex, Grok, Muse and OMP. The user supplies permission flags instead of Farhelm's own. The
> launcher splits quotes and escapes into literal words and previews those words. It evaluates no expansions.

#### R-84Y3C in `CONTRACT/launch-agent-options.md`

Current

> Without an override, Codex, Muse, Claude and Cursor may still ask for directory trust (Cursor even with --force);
> Farhelm sends no answers to their terminal prompts.

Approved

> Without an override, Codex, Muse and Claude may still ask for directory trust. Farhelm sends no answers to their
> terminal prompts.

#### R-QD59H in `CONTRACT/session-creation.md`

Current

> The selector's label is per harness: conversation id, session id, chat id or session file (list in detail). Claude,
> Antigravity (TUI), Antigravity (ACP), Codex, Grok and Muse label it **conversation id**; Goose and OpenCode **session
> id**; Cursor **chat id**; Pi and OMP **session file**.

Approved

> The selector's label is per harness (conversation id, session id or session file, list in detail). Claude, Antigravity
> (TUI), Antigravity (ACP), Codex, Grok and Muse label it **conversation id**, Goose and OpenCode **session id**, Pi and
> OMP **session file**.

#### R-CY72P in `CONTRACT/session-creation.md`

Current

> For Cursor and OpenCode the selector says Farhelm will not capture the named conversation and a later Restart will be
> unavailable.

Approved

> For OpenCode the selector says Farhelm will not capture the named conversation and a later Restart will be
> unavailable.

#### R-26DT9 in `CONTRACT/agent-cli-launch.md`

Current

> Initial prompts work for Claude, Antigravity (TUI), Antigravity (ACP), Codex, Cursor, Grok, Muse, OMP and OpenCode;
> Goose, Pi and custom agents refuse them (Muse limit in detail).

Approved

> Initial prompts work for Claude, Antigravity (TUI), Antigravity (ACP), Codex, Grok, Muse, OMP and OpenCode. Goose, Pi
> and custom agents refuse them (Muse limit in detail).

#### R-BA5NJ in `CONTRACT/agent-cli-launch.md`

Current

> Removed selectors (`--profile`, `--profile-id`, `agent restart --mode`) are refused naming their replacement; an
> unknown `--agent` lists the agent types.

Approved

> Removed selectors (`--profile`, `--profile-id`, `agent restart --mode`) are refused naming their replacement.
> `--agent cursor` is refused with a remedy even for agents taught the old choice. An unknown `--agent` lists the agent
> types.

#### R-P3M2C in `CONTRACT/agent-cli-launch.md`

Current

> `agent clone` copies the selected source's stored launch onto the named host, changing only workspace trust
> (destination policy); a source from before launch kinds is refused with a remedy. The source and the host are both
> named explicitly. A legacy source, a session from before launch kinds, is refused with a remedy.

Approved

> `agent clone` refuses a source from before launch kinds or one that selected or declared Cursor, with a remedy.
> Otherwise it copies the selected source's stored launch, changing only workspace trust (destination policy). Name the
> source explicitly, and the destination host too for an ordinary source. For an environment source R-PQX7A applies.

#### R-89YGK in `CONTRACT/agent-cli-core.md`

Current

> `--inherit-agent` reuses the asking session's stored launch, supplied by its own supervisor; the helm recomputes
> workspace trust for the destination.

Approved

> `--inherit-agent` reuses the asking session's stored launch, supplied by its own supervisor. The helm recomputes
> workspace trust for the destination. A session that selected or declared Cursor is refused with a remedy.

#### R-2DFP2 in `CONTRACT/durability-and-upgrades.md`

Current

> An interrupted session shows a centered neutral card explaining that a reboot or update ended the agent, with no
> terminal; it offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy exception in
> detail). Opening an interrupted session shows a centered neutral card in the empty terminal area explaining that a
> host reboot or a Farhelm update ended the agent and that it needs an intentional restart. The terminal stays absent
> until the user restarts the session or confirms Replace (Restart needs no confirmation there, R-W0R12). The card
> offers Restart when the session can resume its conversation (R-3XDE5), and Replace, which starts a fresh session under
> the same settings and keeps its inline destructive confirmation. A session that cannot resume offers only Replace and
> says why; an interrupted legacy session that cannot be restarted offers Replace with in place of Replace (R-C6P0Z).

Approved

> An interrupted session shows a centered neutral card explaining that a reboot or update ended the agent, with no
> terminal. It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy and Cursor
> exceptions in detail). Opening an interrupted session shows a centered neutral card in the empty terminal area
> explaining that a host reboot or a Farhelm update ended the agent and that it needs an intentional restart. The
> terminal stays absent until the user restarts the session or confirms replacement (Restart needs no confirmation
> there, R-W0R12). The card offers Restart when the session can resume its conversation (R-3XDE5), and Replace, which
> starts a fresh session under the same settings and keeps its inline destructive confirmation. A session that cannot
> resume offers only Replace and says why. For a legacy session that cannot restart (R-C6P0Z) or a session that selected
> or declared Cursor (R-HPYP7), the card offers Replace with in place of Replace.

#### R-2RVX3 in `CONTRACT/sessions-lifecycle.md`

Current

> Replace is offered wherever Clone is offered.

Approved

> Replace is offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or declared
> Cursor (R-HPYP7) offers only Replace with.

#### R-ZW3YM in `CONTRACT/session-view.md`

Current

> When a reachable host reports a session has no agent terminal, the pane shows its metadata and a recovery card
> offering Restart (if resumable) and Replace, or Replace with for a legacy launch. The card explains the missing
> terminal. It offers Restart when the session can resume, plus Replace, or Replace with for a legacy launch.

Approved

> When a reachable host reports a session has no agent terminal, the pane shows its metadata and a recovery card
> explaining the missing terminal. It offers Restart if resumable and Replace. For a legacy launch or a session that
> selected or declared Cursor it offers Replace with in place of Replace.

#### R-6W088 in `SHARED/running-sessions.md`

Current

> This file is the maintainer's compatibility decision for what sessions hold, applying from here on; breaks already
> decided stay as they were (list in detail). Beyond R-JPMV3 (the upgrade floor governs update mechanics; data
> compatibility is decided with the maintainer per feature): this file is that decision for what sessions hold, and it
> applies from here on. Breaks already decided before it stay as they were: R-GFN9V, R-ZZF7A, R-AZYTS, R-Q21HW, R-YD6ZS,
> R-97ZB5, R-EY4Z6, R-E1GAQ, R-NE68J, R-YM73E, R-FTXSA and R-K80C8. Entry-bound session identity is one further explicit
> exception (R-20Q1W, R-48TET, R-TR19B, R-HDD92, R-WYR92, R-DZJJT).

Approved

> This file is the maintainer's compatibility decision for what sessions hold. Earlier exceptions stand (list in
> detail). Refusing new Cursor launches, copies and template selections is an explicit exception (R-BA5NJ, R-HPYP7,
> R-WQSFF). Beyond R-JPMV3 (the upgrade floor governs update mechanics; data compatibility is decided with the
> maintainer per feature): this file is that decision for what sessions hold, and it applies from here on. Breaks
> already decided before it stay as they were: R-GFN9V, R-ZZF7A, R-AZYTS, R-Q21HW, R-YD6ZS, R-97ZB5, R-EY4Z6, R-E1GAQ,
> R-NE68J, R-YM73E, R-FTXSA and R-K80C8. Entry-bound session identity is one further explicit exception (R-20Q1W,
> R-48TET, R-TR19B, R-HDD92, R-WYR92, R-DZJJT). The refusal of Cursor selections also applies to agents taught how to
> select Cursor by an earlier release.

#### R-ZZXEG in `crates/farhelm/src/agent/CONTRACT.md`

Current

> What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags and aliases, and the output agents
> are told to read) is part of the cross-version surface newer binaries keep accepting; breaks already decided stay as
> they were (the refusals above, and R-8TTK1's exception in detail), and a new retirement is a decision to surface
> (R-V6CP2). Beyond R-A2BX8 (a newer `farhelm` accepts everything a running or resumable session was handed): the output
> agents are told to read includes the `--json` fields and values the instructions name, the `*` that marks the agent's
> own session or host, the session id that spawn, create and clone print, and the flags a refusal tells them to add. One
> such decision was surfaced and taken: an agent told to pass a custom agent's ID to `--agent` reaches the built-in type
> once a later release makes that ID a built-in type's word (R-8TTK1). Why: the instructions pointer and
> `farhelm agent instructions` put that text in the agent's context, and in a resumed conversation's, so the agent keeps
> typing and parsing what it was told after the binary behind it has changed.

Approved

> What agents were taught (`farhelm spawn`, the `farhelm agent` verbs, their flags and aliases, and the output agents
> are told to read) is part of the cross-version surface newer binaries keep accepting. The exceptions are the refusals
> above, R-8TTK1 and the Cursor refusals in R-6W088. A new retirement is a decision to surface (R-V6CP2). Beyond R-A2BX8
> (a newer `farhelm` accepts everything a running or resumable session was handed): the output agents are told to read
> includes the `--json` fields and values the instructions name, the `*` that marks the agent's own session or host, the
> session id that spawn, create and clone print, and the flags a refusal tells them to add. One such decision was
> surfaced and taken: an agent told to pass a custom agent's ID to `--agent` reaches the built-in type once a later
> release makes that ID a built-in type's word (R-8TTK1). Why: the instructions pointer and `farhelm agent instructions`
> put that text in the agent's context, and in a resumed conversation's, so the agent keeps typing and parsing what it
> was told after the binary behind it has changed. An agent taught to choose Cursor gets a refusal with a remedy,
> including when it tries to save that choice in a template (R-6W088).

#### R-N7W3Q in `crates/SHARED/agent-relay.md`

Current

> With `--inherit-agent` the asking session's supervisor substitutes that session's exact stored launch, which the helm
> launches as is. Beyond R-89YGK (`--inherit-agent` reuses the asking session's stored launch, supplied by its own
> supervisor): the supervisor fills in that session's exact stored launch (`SpawnPlacement::inherited_launch`),
> overwriting whatever the CLI sent, before relaying it, and the helm launches that launch rather than resolving
> templates and flags.

Required

> With `--inherit-agent` the asking session's supervisor substitutes that session's exact stored launch. When the launch
> is eligible to be inherited, the helm reapplies destination workspace trust (R-89YGK), keeping the saved permission
> arguments. Beyond R-89YGK, the supervisor overwrites whatever launch the CLI sent with the asking session's exact
> stored launch before relay. The helm checks eligibility and applies destination trust to that launch without resolving
> templates and flags.

#### R-DTKM4 in `CONTRACT/session-creation.md`

Current

> A launch is what a session runs, as the user chose it in the launcher; the Agent tab starts a known agent type or a
> Bash or Zsh shell. The known agent types are Claude Code, Codex and the other harnesses the global part lists.

Required

> A launch is what a session runs, as the user chose it in the launcher; the Agent tab starts a known agent type or a
> Bash or Zsh shell. R-GGZXH lists the built-in agent types. R-X0YPF covers custom registrations.

#### R-JQWJZ in `crates/farhelm-proto/src/launch/CONTRACT.md`

Current

> An agent's create carries a `LaunchRequest`, which never holds composed argv. The agent's create travels through the
> agent relay and carries a `LaunchRequest` instead of a `SessionLaunch`.

Required

> For an agent create from launch flags, the helm resolves launcher edits (R-H2DPE) into a `LaunchRequest`. The agent
> never supplies composed argv. For inheritance the supervisor supplies the stored launch (R-N7W3Q).

#### R-HGDWZ in `crates/farhelm-helm/src/environment/CONTRACT.md`

Current

> What an environment create refuses before admission is an ordinary reply with nothing registered (list in detail).
> They are an unconfirmed billed create, a confirmed create that names no size or a size that differs from the recipe
> definition used for registration and creation (R-G1BPM, R-NHF77), a body the route cannot read, and a recipe or place
> that is missing or cannot run the launch.

Required

> What an environment create refuses before admission is an ordinary reply with nothing registered (list in detail).
> They include an unconfirmed billed create, a confirmed create that names no size or a size that differs from the
> recipe definition used for registration and creation (R-G1BPM, R-NHF77), a body the route cannot read, a launch that
> fails validation (including a retired agent selection or declaration), and a recipe or place that is missing or cannot
> run the launch.

#### R-MDN9D in `crates/farhelm-helm/src/launches/CONTRACT.md`

Current

> Every template save checks a non-empty name of at most 128 bytes without surrounding spaces or control characters,
> fields within 64 KiB, and standalone unquoted placeholders. Beyond R-1EEKC (placeholders in launch and resume commands
> must stand alone as unquoted words): the shared save check validates a non-empty name of at most 128 bytes with no
> surrounding spaces or control characters, fields within the 64 KiB a create is held to, and each Farhelm placeholder's
> placement, using the command launch's validator to refuse quoted placeholders or placeholders joined to other text.
> Whether a template's fields apply is decided when it is applied, not on save; placeholder counts and requirements that
> depend on the assembled launch belong to launch admission.

Required

> Every template save checks a non-empty name of at most 128 bytes without surrounding spaces or control characters,
> fields within 64 KiB, and standalone unquoted placeholders. A retired Cursor agent field fails the save check
> (R-WQSFF). Beyond R-1EEKC, the shared save check validates name, field size and placeholder placement. It refuses
> quoted placeholders or placeholders joined to other text. Whether the remaining fields fit the assembled launch is
> decided on application. Placeholder counts and requirements that depend on the assembled launch belong to launch
> admission.

#### R-Q9RWS in `crates/farhelm-proto/src/launch/CONTRACT.md`

Current

> The fold refuses inapplicable fields, ownerless agent choices, model IDs the catalog reserves, unsupported
> effort/permission, undeclarable command agents, fixed or unknown hosts; any refusal leaves the launcher unchanged
> (list in detail). Beyond R-94924: `apply_template` refuses a field that does not apply to the launch kind then active;
> an agent-launch choice with no agent type (other than the single-owner model case); an ID reserved by the model
> catalog; an effort or permission the agent type does not offer; on the command kind, an agent type no command launch
> may declare (a shell, or a directly integrated agent such as Antigravity (ACP), R-YHNGN); a host the caller holds
> fixed; and a host no known install has (a host row in the identity-mismatch phase does not count, exactly as for the
> create default).

Required

> The fold refuses inapplicable fields, retired agent choices or declarations (R-WQSFF), ownerless agent choices, model
> IDs the catalog reserves, unsupported effort/permission, undeclarable command agents, fixed or unknown hosts. Any
> refusal leaves the launcher unchanged (list in detail). Beyond R-94924, `apply_template` refuses a field that does not
> apply to the active launch kind, a retired agent type on either tab, an agent-launch choice with no agent type (except
> a single-owner model), an ID reserved by the model catalog, an effort or permission the agent type does not offer, a
> host the caller holds fixed, or a host no known install has (a host row in the identity-mismatch phase does not count,
> exactly as for the create default). On the Command tab it also refuses a shell or directly integrated agent such as
> Antigravity (ACP) as a declaration (R-YHNGN).

#### R-S701A in `crates/farhelm-helm/src/launches/INTERNALS.md`

Current

> Cursor maps to the Generic kind with no resume or capture, launches `cursor-agent` and uses `--model` only; the UI
> discloses the missing tracking and Resume. Beyond R-HPYP7 (Cursor launches without conversation tracking or Resume):
> the structured harness maps to the existing Generic integration kind, with no resume template or capture machinery,
> and has no separate effort flag. The UI keeps the Cursor harness in launch intent.

Required

> A saved Cursor launch retains the Generic integration with no resume or capture. The helm refuses new Cursor choices
> and declarations before compilation.

#### R-96WEK in `crates/farhelm-helm/src/launches/INTERNALS.md`

Current

> Cursor and OpenCode get one-time named-start suffixes in the helm only (`--resume`, `--session`); their ordinary
> resume stays absent. Cursor's suffix is `--resume` and OpenCode's `--session`.

Required

> OpenCode gets a one-time `--session` named-start suffix in the helm only. Its ordinary resume stays absent.

#### R-DHX8N in `crates/farhelm-helm/src/launches/CONTRACT.md`

Current

> The helm composes an agent start command with `{farhelm_args}` last and, for agent types with conversation reporting,
> a resume command of the start choices, the resume selector, then `{farhelm_args}`; Cursor and OpenCode get no resume
> command, and a directly integrated agent's start command has no `{farhelm_args}` and it gets no resume command
> (detail).

Required

> The helm composes an agent start command with `{farhelm_args}` last and, for agent types with conversation reporting,
> a resume command of the start choices, the resume selector, then `{farhelm_args}`. OpenCode gets no resume command. A
> directly integrated agent's start command has no `{farhelm_args}` and it gets no resume command (detail).

## Release note

**Farhelm no longer offers Cursor for new sessions because
[Cursor is part of Grok Build](https://grok.com/news/cursor-is-now-grok-build).** Running sessions stay open, but you’ll
need to choose another agent in “Replace with…”, in Cursor templates and in scripts that use `--agent cursor`.
