# Choosing a model in OpenCode 2.x

## Request

**Stop passing `--model` to OpenCode 2.x.** The `model_selection` drift case on opencode v2.5.1 (run
`e966e773-9e7d-4f50-9ef8-46e0d84439b8`) launches with `opencode/glm-5.3-flash`, and OpenCode exits at once with
`Unrecognized flag: --model in command opencode`. The 2.x interactive command takes only `--standalone`, `--server`,
`--auto`, `--continue`, `--session` and `--prompt`, so every OpenCode session launched with a chosen model fails to
start (1.19.6 took `--model`; `opencode run` still does). The TUI still honors a model from config: the drift tests pin
theirs with `OPENCODE_CONFIG_CONTENT='{"model": ...}'`, though an environment variable also reaches every process the
agent starts. The argument comes from `opencode_model_argument` in `crates/farhelm-helm/src/launches.rs`.

## Goal and agreed scope

Fix model selection in newly composed OpenCode launches. This plan (`opencode-model-choice`) depends on
`opencode-session-commands` landing first. Its `--standalone` keeps the service that reads the configuration with the
session. With both changes installed, keep its flag exactly once, including on named starts. Do not add a fallback for
supervisors predating that change. No separate server, version probe, 1.x mode, change to `opencode run`, or change to
Farhelm's own CLI.

When a user picks a model, supply just that model in `OPENCODE_CONFIG_CONTENT` for this launch. Processes OpenCode
starts can inherit it. If that variable is already set after the login shell and wrapper (even if empty), do not
overwrite it or run OpenCode. Replacing it could discard explicit denials on an auto-approving launch. Show a fixed
diagnostic in the terminal naming the variable and telling the user to leave Model blank. Mention unsetting the variable
only if the user has accounted for those settings elsewhere. This is a startup exit, after the session was created. With
no model, leave the user's environment alone. Change no user files.

A successful create can delete the source of a Replace with even if the guard prevents OpenCode from starting. Tell
users to try New or the launcher’s Clone when keeping the original matters.

The guard needs the environment _on the target host after the wrapper runs_. The proposed implementation uses a short
fixed POSIX shell command. The shim still directly executes the literal compiled program on unwrapped launches. With an
explicit model that program is the shell. If the shell runs but cannot find OpenCode, the session shows Exited with the
diagnostic. With no model the missing bare program still gives Error. A wrapper expecting the first program to be
`opencode` needs to forward the whole command.

## Implementation and acceptance

Make one small fix PR. Update the relevant rule text agreed at planning in the same PR. Keep the command compiler,
tests, docs, changelog fragment and removal of this TODO together.

- Extend the existing model handling in `crates/farhelm-helm/src/launches.rs`. Follow the map in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs` and use exhaustive harness dispatch. Keep the raw wrapper words and
  their count untouched. Put the guard after them, like Goose's environment prefix. Use the system POSIX shell with a
  constant `-c` script, a fixed argument zero, then one literal JSON word, the program and all of its ordinary
  arguments. Check for presence without expanding the variable's contents. On success export the first positional
  argument as `OPENCODE_CONFIG_CONTENT`, shift, and `exec "$@"`. Never evaluate supplied data as shell source. The helm
  cannot see the target environment, and `env` alone cannot refuse a collision. No new helper binary, configuration
  loader, supervisor change, or external JSON tools.
- Use the existing model validation and qualification. Serialize the model-only object with serde_json, e.g.
  `{"model":"opencode/grok-4.6"}`. Escape literal opening braces in the value as JSON Unicode escapes to avoid
  introducing raw configuration substitution tokens from a custom name. Never put inherited configuration into a launch,
  log or diagnostic.
- Keep the user's original model spelling in the selection, catalog suggestions and custom bare or `opencode/` names
  including IDs shared with other agents. Refuse other providers, invalid IDs and effort as before. No compiler
  `--model` or `-m` for this harness. Keep the omitted-model path entirely unchanged. Keep YOLO and its checks,
  `--auto`, the final `{farhelm_args}` slot, generic status, no capture or Restart, transient `--session` and the
  initial prompt. Promise what Farhelm supplies to OpenCode, without trying to rewrite conversation state.
- Apply this to fresh composition (New, GUI Clone, Replace with, templates, agent create and non-inheriting spawn).
  Leave plain Replace, agent clone and inherited spawn copying stored commands. A saved command from before the fix can
  still fail on 2.x. Explain on the OpenCode docs page that a fresh launch or Replace with rebuilds it, and explain the
  inline setting, inheritance, wrapper behavior and missing-program caveat. Leave custom commands, other harnesses,
  permission approvals, create bounds, fingerprints and retry semantics alone. No new protocol, stored field or
  migration.

## Verification

Update the OpenCode assertions in `launches.rs`, keeping cited tests or updating their enforcement references. Test
omitted vs explicit, all suggestions, shared and custom spellings, refusals, one literal JSON assignment even with
quotes, backslashes, shell characters or substitution-like input, raw wrapper placement and one-time named starts. Check
the real compiler's output through the existing wrapper quoting path with a conflicting synthetic inline setting. With
an explicit choice the fake must never run on conflict. Check the diagnostic without revealing the test value. A launch
with no choice passes through the synthetic setting. Include a successful explicit choice through a wrapper that leaves
the variable unset. Cover empty and nonempty conflicts, an absent executable with and without a model, and wrapped and
unwrapped named launches with a prompt alongside the model choice. Never print or read uncontrolled configuration.

In `crates/farhelm/tests/e2e/structured_launches.rs`, switch the hand-built OpenCode case to
`farhelm_helm::compile_agent_launch`. Remove the stale model flag from the fake invocation and expected arguments. Use
the existing fake process for the selected, omitted and conflicting cases. Check the expected setting in the fake, keep
invocation counts, the literal forwarded arguments and the persistence and Restart checks. Reuse the fake harness’s
private login home and the shell setup in `wrapper_launch.rs`. Use only synthetic settings and child environments,
setting or unsetting that variable explicitly so the test never depends on the outer environment. In
`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs`, skip the OpenRouter wrapper pin only when OpenCode has a
selected model. Keep the pin for all other OpenCode cases. Correct the stale comment and `docs/harness-drift-tests.md`,
and test both prefix cases offline. Preserve the independent active-model check in `model_selection`.

Run focused recorded launcher and fake-process tests and the relevant formatting, lint, test-authoring, website,
changelog and spec checks per repository instructions. Real-agent runs and upgrades need separate authorization. Without
it, report the real TUI check as unrun and distinguish the process evidence from what a vendor displays.

## Execution

Work in the checkout the executing session runs in. First confirm the nearest enclosing Git worktree or jj workspace (a
Git file counts) has a remote for `github.com/scode/farhelm`. Never try an outer checkout if that fails. Stop without
writing anything, even a log, and report the checkout mismatch through the execution flow.

Follow `plans/AGENTS.md`, "Flows and reading lists", for the executor and `plans/.agents/executing.md`, "Executing one
plan", including the claim, resume check, push fences, delivery and close. Immediately after the checkout check, use
`agent-resumeable` with the absolute path of `log.md` in the directory printed after the claim by
`cargo xtask records path plan/opencode-model-choice` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Continue the same record if already opened during claim setup. If it exists, read it all and reconcile
earlier work with the checkout, open PRs and latest decisions before resuming. Otherwise start fresh. Follow that file's
"When records are pushed". Log consequential choices as **DECISION** when made, including alternatives and reasons.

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
`farhelm-plan-opencode-model-choice-watchdog.json` in the parent of the executing checkout as the status file, outside
the record. Log its resolved path, watched paths, delivery mechanism and handles, including run IDs and directories.
Carry the running state through handoffs. On resume reconcile a fresh heartbeat first. Stop earlier monitors by their
logged handles where possible, otherwise stop the confirmed earlier sampler by its recorded pid before starting your
own. Ignore callbacks for runs you did not arm.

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
per step 6. Use `plan/opencode-model-choice/<nn>-<short-name>` bookmarks. Never stack on another plan. Fold corrections
into the right PR, including earlier runs' PRs, and avoid intermediate churn. Leave every PR draft and never merge.
Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation". Apply the "Instructions by
path" reading list and the documentation pass. Remove the covered entry from `TODO.md` in the last code PR. Never edit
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

### Must honor

- R-4DGJ9 — Changing a confirmed decision reconciles its detailed contracts
- R-JF35D — The command-line surface changes together with its mentions
- R-48XTJ — Exhaustive per-harness and per-provider dispatch
- R-PKF9T — One owning helm per supervisor
- R-8F135 — The helm and the supervisor meet over the wire
- R-TPVZ8 — Integration tests use real terminal hosts and framing golden cases
- R-89PE4 — Tests use the embedded helm's credential
- R-43TD4 — Replace with reuses the replace endpoint
- R-PNGFN — The helm composes an agent's launch
- R-5Z9R4 — Inheriting spawns
- R-7D4TV — A fresh checkout freezes its whole launch
- R-YC8TH — OpenCode
- R-BW4QS — What Farhelm does not claim for OpenCode
- R-5JQT6 — Validating and filling a named selector
- R-96WEK — Cursor and OpenCode named starts
- R-T25SQ — Folding models against the whole catalog
- R-NZB2S — Compilation depends only on the selection
- R-JB7V7 — Nothing derives a resume command
- R-DHX8N — Composed start and resume commands
- R-KXBBT — Where Farhelm's arguments go
- R-0BF8P — Named starts are transient input
- R-X51GJ — The release model catalog
- R-6CE4M — The card is the approval
- R-P9FQE — The agent YOLO rule
- R-A2BX8 — A newer farhelm accepts what sessions hold
- R-SNEXS — What is outside the surface
- R-ZD671 — Add beside, never replace
- R-V7BFG — Nothing stands between a session and its binary
- R-6TQQR — Changes to the surface are reviewed against it
- R-89FMC — One launch type
- R-Q543M — Resolved once, read everywhere
- R-CDEEH — The launch snapshot is provenance
- R-4W7XQ — One source of default permissions
- R-MH24P — Omissions are filled, explicit choices checked
- R-Q190K — Stored omissions classify as YOLO
- R-KXF2K — Absent flags keep old digests
- R-GHG95 — The additive rule
- R-BHMV9 — When the protocol bumps
- R-62WE3 — Shipped versions take only additive fields
- R-N7W3Q — An inherited launch is the session's stored one
- R-J8PDG — Drift tests leave the real vendor configuration alone
- R-ZZXEG — What agents were taught
- R-ZBF29 — The launch command
- R-TP897 — One launch path
- R-HWJTJ — The shim sentinel
- R-EMBB6 — The launch environment is a cross-version surface
- R-AR07K — How the create bound counts
- R-1F0W7 — A keyed retry relaunches only what it agrees with
- R-F9K19 — What a restart offer says
- R-8J5JV — A restart without a `resume` offer is refused first
- R-FKKYZ — Validating a named start
- R-K2W85 — A named create saves the ordinary launch
- R-TM4A8 — Named starts and the request bounds
- R-V7NRR — What `{farhelm_args}` becomes
- R-MD34X — The ordinary create fingerprint
- R-W1XCE — Frozen fingerprint encodings
- R-J3J0B — Plain equality, and key reuse across an upgrade
- R-H9FC0 — Spawn's success contract
- R-89YGK — Inheriting the asking session's launch
- R-115XT — The helm resolves spawn's launch
- R-KJ5VF — Same operation, same behavior
- R-0GZCQ — Failed operations surface
- R-3EAYV — Supported shells and the tmux exclusion
- R-EF0DR — Unsupported configurations are refused
- R-569FE — Threat scope and deliberate setups
- R-BN9KY — Directional trust
- R-GGZXH — What an agent launch carries
- R-65SFS — Omitted and unavailable choices
- R-KRCHY — Invalid combinations cannot launch
- R-ERPMS — The prefix is a word list
- R-A2100 — How the prefix runs
- R-EK891 — Raw words are kept
- R-85Y2P — The wrapper's behavior is the user's assertion
- R-BFYED — The harnesses that default to YOLO
- R-N4N6K — The helm owns the catalog
- R-79PS0 — Catalog policy
- R-58YZZ — A typed model keeps the harness
- R-SBTHP — Older models
- R-6PJ1J — What counts as YOLO
- R-NDFEJ — Asking hosts confirm YOLO
- R-YA7TT — The helm enforces the confirmation
- R-B42JS — Agents cannot start YOLO or command launches there
- R-XJ5AA — No YOLO override on the command line
- R-JW1F1 — Copies of the stored command
- R-MHZA5 — New choices for a missing mode
- R-Q301Y — Retries and trust
- R-QE606 — Retrying an accepted create
- R-C7SQB — A selector is a one-time start argument
- R-XAP08 — Cursor and OpenCode named starts
- R-AHMF8 — The agent configuration Farhelm changes
- R-TMZS8 — Per-launch hooks and the vendor-owned boundary
- R-HZN54 — The default model
- R-5Y3MN — Suggested models
- R-DZD9X — Custom model spellings
- R-Y8VWY — No effort, YOLO only
- R-ZMSBZ — What OpenCode does not integrate
- R-H041Z — The generic reader
- R-RW2D3 — Partial integration for other harnesses
- R-J5SR4 — The harness support window
- R-V10HW — No hook, no pointer
- R-0776A — Mixed versions are normal
- R-JS9B1 — Only the greeting crosses protocol versions
- R-5V0X2 — No cross-version message handling
- R-FZ8NX — Persisted data is decided per feature
- R-7J8AC — Per-feature compatibility is not permission to lose data
- R-K14V2 — No stored resume command
- R-M69AZ — Launch flags
- R-64YSH — Validated like a GUI launch
- R-HQ0R3 — A named conversation start
- R-9XRNS — A keyed retry is matched as sent
- R-ND66R — Managed-checkout retries reconcile first
- R-WS66A — Other keyed creates are judged afresh
- R-3VCPS — Inherited spawn retries
- R-P3M2C — Clone copies the stored launch
- R-FE9CH — Clone does not translate between hosts
- R-26DT9 — Which agents take an initial prompt
- R-QH23V — Agent launches carry their type's choices
- R-1R3C6 — Wrapper prefixes
- R-DMGBE — Composed commands are stored
- R-34SJ0 — The 64 KiB bound
- R-TGTSF — The selector is one-time
- R-Q5V18 — Refused selector values
- R-CY72P — No capture for Cursor and OpenCode
- R-KY4QV — The prompt in the create request
- R-Y27QW — The prompt in the start argv
- R-P62NG — The prompt is not stored
- R-SRHNS — Integration is not switched through the environment
- R-C35HY — Bash parses commands and wrappers
- R-06JRG — The SSH-and-type test
- R-G7PC5 — Evaluated at each launch
- R-H0FBP — Local configuration is trusted
- R-158VX — Error and Exited
- R-0WZW2 — The short form

The counts in R-5Y3MN and the detail of R-YC8TH already differ from the catalog when older models are counted. Preserve
all rows. The model fix is independent of the count.

### Must change

The maintainer approved the five product changes below. Apply the following edits in the fix PR. Retain unchanged detail
and enforcement references where they still apply.

#### New rule in `CONTRACT/harness-opencode.md`

Current

> no current rule

Approved

> For a newly composed launch with a chosen model, Farhelm supplies only the qualified model in OPENCODE_CONFIG_CONTENT
> after any wrapper. OpenCode's children can inherit it. If that variable is already set, even empty, Farhelm leaves it
> alone and exits before starting OpenCode, telling the user to leave Model blank or unset the variable without printing
> its contents. Once the guard runs, a conflict or missing OpenCode leaves the created session Exited. With Model blank
> Farhelm leaves the setting alone and uses the ordinary launch path. Farhelm edits neither vendor files nor saved
> conversations. Copies keep the stored command, so an older one can still fail.

#### R-4YZGR in `CONTRACT/session-creation.md`

Current

> An agent launch without a wrapper, and a legacy session, keep direct exec instead of Bash parsing.

Approved

> An agent launch without a wrapper and a legacy session keep direct exec. For an explicit OpenCode model the compiled
> program may be a fixed shell command that checks the target environment and execs OpenCode. It never interprets launch
> data as shell source.

#### R-EKYNT in `CONTRACT/session-creation.md`

Current

> The selector's value is passed literally as one argument, or for a directly integrated agent as its protocol's session
> resume or load, with no shell and no check that the conversation exists.

Approved

> Farhelm passes the selector literally as one argument without a shell, except for the quoted wrapper path and the
> explicit OpenCode model guard, which both preserve it as one literal argument. A directly integrated agent uses its
> protocol's session resume or load. Farhelm never checks that the conversation exists.

#### R-VPWKV in `CONTRACT/agent-integration.md`

Current

> Farhelm-supplied integration must not make vendor configuration a condition of launching an agent.

Approved

> Farhelm-supplied integration must not make vendor configuration a condition of launching an agent, except that
> choosing an OpenCode model requires OPENCODE_CONFIG_CONTENT to be unset after any wrapper. Leaving Model blank imposes
> no such condition.

#### R-EM332 in `CONTRACT/agent-integration.md`

Current

> Anything Farhelm attaches to a launch is invisible inside the session whether it works or fails: no terminal output,
> no non-zero exit, no agent-visible error (exceptions in detail).

Existing detail

> Exceptions: a line the vendor prints because of a flag Farhelm passes (R-T520N); a custom Codex command that cannot
> accept `--no-daemon` (R-TYPC1); Codex before 0.156.0 refusing that flag (R-0VWHZ); and Farhelm's own instructions
> pointer for the agent (R-ANJE2).

Keep the summary and existing exceptions, including the standalone exception from `opencode-session-commands`.

Append this approved paragraph

> The OpenCode model guard is also an exception. It exits with a terminal diagnostic if OPENCODE_CONFIG_CONTENT is
> already set or it cannot run OpenCode.

#### R-NQHRB in `crates/farhelm-proto/src/launch/CONTRACT.md`

Correct only the detail for consistency with R-ERPMS and the compiler (no behavior change).

Current

> The words keep their quotes and escapes, and include Goose's leading `env` words.

Required

> The raw words keep their quotes and escapes. They precede all compiler-supplied words, including Goose's leading `env`
> words.

#### Routing and enforcement

In the same PR add `crates/farhelm-supervisor/src/launch` to the helm launches manifest’s `wire_depends` for the target
execution and failure-reporting assumptions. Extend the mapping for `website/src/content/docs/docs/agents/opencode.md`
in `website/CONTRACT.md` to the promises it describes in `session-creation`, `launch-agent-options`,
`agent-integration`, `sessions-lifecycle` and, where documenting agent copy paths, `agent-cli-launch`. Keep the harness
mapping. Assign the new rule its own ID at implementation. Keep the summary conservative and give the checks their
enforcement references. Track existing rules by ID if the separate Cursor removal moves them.

### Concerns

- R-3BX7G — No change to the supervisor protocol. The same launch fields carry different literal command words.
- R-6D400 — No change to terminal or agent host frames, tags, adoption, replay, checkpoints or snapshots.
- R-RDJKN — No change to site fetches or the feedback endpoint. Only the OpenCode docs page changes on the site.
- R-ZM4W8 — No schema, format, default or interpretation change. Stored commands and fingerprint encodings keep their
  meaning.
- R-QMPWJ — No old Farhelm input refused or path moved. A vendor rejecting an old stored command is the pre-existing
  problem.
- R-C5698 — No installer, updater, bundle or publication change.

For the separate checklist in `.agents/spec-compliance-review.md`, "Checks beyond the verdicts":

- Component compatibility — No. No field, protocol version, fixture or default change. A newly composed command can
  differ from a reservation across an update. Retain existing replay and conflict behavior.
- Survival — No. Leave running sessions and stored launches untouched.
- Layout and release site — No. Only user documentation.
- CLI or terminal — Yes. Opened `CONTRACT/harness-opencode.md`, `CONTRACT/agent-integration.md`,
  `CONTRACT/session-creation.md`, `CONTRACT/agent-cli-launch.md` and `crates/farhelm-supervisor/src/launch/CONTRACT.md`.
  OpenCode sees a model in inline configuration. A conflict or missing program can show a terminal diagnostic. The flags
  and output agents learn from Farhelm are unchanged.
- Outbound connections, credentials, trust decisions and destruction — No. Existing YOLO and Replace rules still apply.
  A collision exits before OpenCode runs, protecting inherited settings.
- Branch outside the named places — No. Extend exhaustive dispatch in the helm compiler. Test fixtures mirror the
  behavior.

Run the independent spec reviews per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, before pushing
a spec edit and over the whole stack before delivery. Resolve findings and repeat incomplete reviews. Block under step
10 for any unlisted rule change needing maintainer approval or any decision not covered by the approved wording.

## Release note

No release note needed.
