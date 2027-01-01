# Show agents how each session is set up

## Goal

An agent that lists sessions can see what each one was launched with: agent, model, effort and permissions. Today the
list gives only a label for the agent. An agent asked to "replace every Codex executor with Claude Code on low effort"
can't tell which model, effort or permissions a session has, or keep the ones the user didn't mention.

The maintainer asked for this on 2026-12-31 as the second of two plans, "more detail in the agent's session list (model,
effort, permissions)", to follow `agent-replace`.

This plan runs after `agent-replace` is on main. Both edit the manual and some of the same rules, and the manual's
advice here is about `farhelm agent replace`.

Accepted when:

- `farhelm agent sessions --json` gives each session started as an agent or shell launch a `launch` object with its
  saved agent, model, effort and permissions, in the launch flags' spelling.
- Nothing in the listing contains a command, an argument, wrapper text or custom permission flags.
- A session whose saved launch is in dispute, or was a plain command, has no `launch` object.
- The manual tells agents to read these values before a Replace that should keep some of them, and names what the values
  can't tell them.
- OpenCode, Bash, Zsh and Cursor sessions show their own word as `agent` in the list, not "custom".

## Decisions already made

Settled with the maintainer:

- This is its own plan, after `agent-replace`.
- No release note.
- Each PR is reviewed by one fresh Opus agent at high effort.
- Model, effort, permissions, a custom agent's ID and whether a wrapper is set are readable by agents on every attached
  host, like the rest of the listing. Model, effort and custom agent ID are shown as typed. A wrapper's words and custom
  permission flags are not shown.
- The `agent` word changes from `custom` to the session's own type for OpenCode, Bash, Zsh and Cursor, and the JSON
  stays at schema version 8.

Planner's choices:

- JSON only. The table already has seven columns. The manual sends agents to `--json` for this.
- The values are the saved launch. That is what Clone, and Replace without launch flags, copy. They aren't a reading of
  what the session uses now.
- A wrapper prefix shows only as `"wrapper": true`. Without it, an agent that restates the other four settings would
  drop a wrapper with no sign that one existed. The words typed for one session stay out of the list, although a
  template's wrapper is shown (R-2634H).

## Implementation outline

- **The field.** Add one optional, defaulted `launch` to `AgentSession` in `crates/farhelm-proto/src/lib.rs`, as its own
  small type: `agent`, and optional `custom_agent`, `model`, `effort`, `permissions` and `wrapper`. Use plain strings
  and a bool, no `deny_unknown_fields`, and don't embed `LaunchSelection`, which decodes strictly. It is additive on a
  type that decodes tolerantly, so the protocol version stays (R-GHG95). An older helm omits it, and an older supervisor
  or CLI in between drops it. Say so in the field's doc comment.
- **Filling it.** `agent_session` in `crates/farhelm-helm/src/agent_requests.rs` is the one projection for the listing
  and for every mutating reply. Fill `launch` there from the stored `LaunchSelection`, never from a command line.
  - Shells are included: `{"agent": "bash"}`.
  - A registered custom agent is `"agent": "custom", "custom_agent": "<ID>"`, as the templates JSON writes it, because
    its ID can equal a built-in type's word.
  - Custom permission flags give `"permissions": "custom"` and never the flags. Leave `permissions` out when the agent
    type doesn't offer the stored mode (`LaunchHarness::offers_permission`). Such a launch counts as YOLO, like one with
    none (R-6PJ1J).
  - Use the words the types already have (the harness's serialized name, `LaunchEffortValue::as_cli_arg`,
    `LaunchPermission::wire_word`) and add no table of them.
  - Leave `launch` out for command and legacy launches and while `launch_order` is `LaunchOrder::Disputed(_)`. A stale
    row keeps its last known settings.
- **The label.** `agent_label` uses the recorded launch type's word when there is one. Otherwise it uses the integrated
  agent kind's word. It stays `custom` for an undeclared command, any custom agent, and an older session with neither. A
  disputed launch keeps its recorded type's word, because every launch of a session has the same type (R-VE4WN). Only a
  recorded unified choice gives `grok-build`, as today. Update the note about `agent_label` in
  `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Delete
  `review_feedback_queue/agent-list-calls-many-agents-custom.md` and its `INDEX.md` line.
- **The manual** (`crates/farhelm/src/agent_instructions.rs`) explains, briefly:
  - read `launch` before replacing a session with launch flags, and restate every setting that the user didn't ask to
    change and that the new agent takes, because launch flags describe the whole new launch;
  - this replaces `agent-replace`'s advice to ask whenever the request doesn't say which permissions to use. Pass the
    listed `permissions` instead. Still ask when none are listed (no `launch`, a shell, or an agent session without
    them), when they are `custom`, or when the new agent doesn't offer that mode. A new shell has no permission mode, so
    neither ask nor pass one. For an agent, never pick a weaker mode or just leave the flag out. The advice after a YOLO
    refusal stays;
  - to keep everything, use Replace without launch flags, or Clone;
  - launch flags don't carry over a wrapper (`wrapper: true`) or `permissions: custom`. Ask the user for the wrapper's
    words and pass them with `--wrapper`. No flag takes custom permission flags, so ask for the name of a launch
    template that sets them and pass it with `--template`, or which other mode to use;
  - a missing `model` or `effort` was left to the agent, and missing `permissions` on an agent session counts as YOLO;
  - pass `custom_agent` to `--agent`, unless `farhelm agent agents` lists a built-in under the same ID;
  - a listed `agent` other than `custom` that `farhelm agent agents` doesn't offer is retired: it can't start a new
    session, and Clone or Replace without launch flags refuses it. Don't name Cursor:
    `cursor_is_absent_from_launch_guidance` forbids it;
  - changes made inside a session don't show, and Restart of a Farhelm-integrated agent keeps the model and effort
    picked there;
  - a missing `launch` proves nothing.

  Extend its warning about untrusted text in listings to launch settings.
- The JSON stays at schema version 8.

Not wanted: live model readings, table columns, filters on the listing, a new verb, or the text of wrappers or flags.

### Suggested PRs

1. The label fix, with its rule edits, its tests and the feedback item's removal.
2. The `launch` object, the manual and the remaining spec edits. This one removes the TODO entry "Show agents each
   session's model, effort and permissions".

### Tests

- Each `LaunchHarness` word, each effort word and each permission word except `custom` goes from the listing back
  through the CLI's parser to the same value. `custom` is reported, and `--permissions custom` is still refused.
- A custom agent whose ID equals a built-in word stays distinguishable from that built-in.
- Command and legacy launches and a disputed row have no `launch`; a later confirmed launch brings it back; a stale row
  keeps its own.
- An agent launch with no recorded permission shows none, and so does one whose agent type doesn't offer the recorded
  mode.
- Secrets placed in a wrapper, a command and custom permission flags appear nowhere in the encoded listing, and the
  wrapper shows only as set.
- A reply without the field, and one with an unknown extra field inside `launch`, both decode.
- A session inside an environment sees `launch` only for that environment's sessions.
- The label for OpenCode, Bash, Zsh, Cursor, a declared command, an undeclared command, a custom agent, both Groks,
  disputed Grok Build and OpenCode rows, which keep their words, and a legacy row.
  `a_sessions_agent_is_its_agent_kind_or_custom` builds a kind that disagrees with its fixture's launch, so give it
  matching launches. `checkout_retry_recovers_the_accepted_cursor_launch_after_a_template_edit` expects `custom` for a
  Cursor launch, which becomes `cursor`.
- The JSON envelope, and that the manual names the wrapper, `custom` (with `--template` as the way to give custom flags)
  and missing-permission cases, says to keep listed permissions that the user didn't mention, and no longer says to ask
  whenever the request leaves them out.

The existing test of the listing's byte allowance measures the encoded row and needs no copy.

## Running this plan

### The checkout

The plan runs inside a checkout of the GitHub repository `scode/farhelm`. The checkout is the nearest Git worktree or jj
workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory); never try an
enclosing one after the nearest fails. First confirm that one of its remotes points at that repository. If none does,
stop before the resume protocol, write nothing, and say that the plan must be started from a checkout of the project.
Every project path in this file is relative to the checkout's root.

### Resume protocol

The working log is the record `plan/agent-session-launch-settings`. After claiming the plan, run
`cargo xtask records path plan/agent-session-launch-settings` from the checkout root and use `log.md` in the directory
it prints (`plans/.agents/outside-files.md`, "Files outside the repository"). Right after the checkout check, invoke the
`agent-resumeable` skill with that file's absolute path. If the log exists, read it and resume where the previous holder
stopped, checking its claims against the repository and the plan's open PRs, which win. If it doesn't exist, this is a
fresh start. `plans/.agents/executing.md`, "Executing one plan", governs claiming, pushing, blocking, delivering and
closing.

### Execution mode

No-workhorse. Never send a unit of your own decomposition to a weaker model or a lower effort than your own. Never
invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this file is
the maintainer's instruction to stop it. Sub-agents at your own model and effort are fine and worth considering where
they finish the work sooner at the same quality. Agents that could conflict may use separate worktrees or jj workspaces
whose results you merge back. You own the stack and every PR.

Exempt from the rule against delegating: the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", lists (the
resume check, the cold reads, the whole-stack spec-compliance review and the user-facing text review), the per-PR review
gate and the scope reassessment review. A model with no native sub-agent type is launched through
`scode-harness-shellout`.

### PRs

Build one linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open PRs when it resumes, never
on another plan's. Bookmarks are `plan/agent-session-launch-settings/<nn>-<short-name>`. Keep PRs bite-sized without
churn: code added in one and deleted in a later one means the stack should have been shaped differently. Correct a PR by
restructuring it, not by stacking a correction on top; that covers all of this plan's open PRs, including ones an
earlier run built. PRs stay drafts. Never mark one ready and never merge.

Follow `AGENTS.md` for commit messages, changelog fragments and validation, and `.agents/test-authoring.md` for tests.
The release note section below doesn't replace the fragments. Never edit `plans/`, the docs pages under
`website/src/content/docs/` or `scripts/docs-shots/`. A pointer note in `website/docs-notes.d/` is allowed for a gotcha
that a docs writer could miss.

### Review gate for each PR

Before finishing any PR, have one fresh-context agent on **Opus at high effort** review it. That model and effort are
the maintainer's explicit demand. "Fresh context" means that it starts with none of this session's conversation. Give it
the root of this checkout, the commit range, this plan file, the findings file to write in your scratch directory, and
this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> plan's acceptance criteria), design (whether the shape of the change fits the codebase and the plan, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no version-control
> state.

Resolve what it finds before moving on. The spec-compliance review is separate and runs once on the whole stack.

### Scope reassessment

Before building a substantial departure from the outline (a new subsystem, a new persistent state, a mechanism that does
the job of an existing one, or a generalization the outline doesn't plan), have a fresh-context agent at your own model
and effort review it. Repeated corrective reviews of one component also call for it before another repair round. Give it
the request, the decisions, the outline, the current diff, and the proposed departure with why it is needed and which
simpler alternative you ruled out, plus this charter:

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

Sub-agents get bounded units within the outline. One that finds it needs an unplanned mechanism leaves that part out and
reports it. A close reuse-or-duplicate call within the agreed scope is yours to make after the reassessment, logged as
DECISION.

### Resource watchdog

Mandatory. Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's
`scripts/watchdog` (resolve its symlinks; its module docs describe each subcommand) and keep it running for the whole
run.

- **Watch.** The status file is `farhelm-plan-agent-session-launch-settings-watchdog.json` in the parent directory of
  this checkout. Pass each of these to `sample` as `--path`: the checkout root, the home directory, the system temp
  directory, the status file's directory, your scratch directory, and any worktree or build directory you later create
  on another filesystem (restart the sampler with it added). Keep the 60 second interval and the default alert levels.
- **Claude Code.** Run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. Whenever either is
  re-armed, stop the other and arm both again, observer first, then run `check`. An expiry notice is routine; a monitor
  exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and then the sampler, as two separate runs
  through the `skillette-codex-wake-on-exit` mechanism, then run `check`. The observer exits with status 10 on an event;
  acknowledge it and arm a fresh one. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any
  alert in its `stdout.log`, and arm a new one. Stop only this session's own runs, through their handles.
- **Act.** On `ALERT`, `WORSE` or a failed resource `check`: launch nothing new, remove worktrees and build caches this
  run owns, wait for or kill the sub-agent most likely responsible, and resume once `check` passes. If nothing you own
  frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a `check` that
  fails on heartbeat age: pause launches, restart the sampler (after stopping a hung one, so two never write one status
  file) and run `check`. A sampler that dies again before its first sample is logged as a blocker and not retried before
  the next natural boundary. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Prove it first.** In each session, before the real monitors, use throwaway status files in scratch with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; one killed through the `pid` in its status
  file is reported as an exit; one with `--stall-after 2`, watched by an observer armed first, gives `STALE` within two
  intervals. Stop them afterwards.
- **Fallback.** If the harness has neither mechanism or it fails that proof, log it, run the sampler as a background
  process and rely on `check`. Don't poll on a timer. Without `deno` there is no watchdog, and launches pause.
- **Lifecycle.** Log the handles, the status and watched paths and the delivery mechanism, and carry them in every
  handoff. If the heartbeat is still fresh when a session starts, stop the earlier monitors through their handles, or
  else the `pid` in the status file, before arming your own. Run `check` before the first launch after a resume. Stop
  your monitors when the plan closes.

### Decisions and questions while running

Log each major design decision as it happens, labeled DECISION, with the alternatives. Resolve ordinary forks within the
agreed scope yourself and log them. Remove planner-invented machinery that the requested behavior doesn't need.

Nobody watches the conversation. Never ask the maintainer anything there, not even an optional question or an offer.
Every fork is decided and logged, or it is a block. Things to know and possible follow-ups go in the report. Block, as
`plans/.agents/executing.md`, "Executing one plan", step 10, describes, when the remaining work needs a wider scope, a
weaker guarantee, leaving out something required here, or a rule change that needs the maintainer and isn't confirmed in
this file or its `## Decisions`. Finish independent work first.

### Done

Every PR of the stack exists as an open draft and has passed its review gate, together they meet the acceptance
criteria, and the latest `## Decisions` entry, if any, is satisfied. Then run the closing steps of
`plans/.agents/executing.md`, "Executing one plan", step 11.

## Spec compliance

Planning baseline: `9d8742a69`. The whole-stack review before delivery is `plans/.agents/executing.md`, "Executing one
plan", step 11, run once for the stack. `.agents/spec-compliance-review.md`, "Repeating a review", decides whether
anything is reviewed again. A rule change that needs the maintainer and isn't listed here is a block.

### Must honor

- R-GHG95, R-62WE3, R-BHMV9: `launch` is optional, defaulted and tolerantly decoded at every level, and absence proves
  nothing.
- R-Q543M, R-Z3TQ4: read the stored selection. Never derive a setting from a command line.
- R-Q190K, R-6PJ1J, R-MH24P, R-4W7XQ: a missing stored permission, or one the agent type doesn't offer, counts as YOLO.
  Never present it as the default, and add no second table of defaults.
- R-2NW45, R-RRFDG: `custom` permissions stand for flags that aren't shown, and count as YOLO.
- R-86HKJ, R-YXP5M: disputed launch settings are withheld. The agent's name isn't (R-VE4WN, R-2YBBH).
- R-QHC43, R-CMP9H, R-ZRWZT, R-A6JEC: plain Restart of a directly integrated agent keeps its accepted model and effort
  picks. Replace and Clone use the launch settings.
- R-QJB3P, R-9K96Q, R-XJB4D: launch intent isn't the current or observed mode.
- R-8TTK1, R-7K330, R-4R0NA, R-H4WEE: a custom ID can equal a built-in word, and a session keeps its custom ID after the
  registration is deleted.
- R-WQSFF, R-SN1KA, R-FYFY9, R-BA5NJ: retired types can be listed and never launched anew.
- R-6BR2C: a retired containerized session supports Delete only, whatever `launch` shows.
- R-P3M2C: Clone copies the stored launch.
- R-DQY5W, R-R09QX: the exposure sits under the open read side and ends with it.
- R-BBQHE, R-J62NK, R-53E06: a session in an environment sees only that environment's rows.
- R-MTH87, R-R1PFW, R-AG9QY, R-KC3RE: both listing cuts stay, and listings and mutation replies share one projection.
- R-P0WHH, R-W5QJT, R-4WHFW, R-NW1CY: no command text, resume template or conversation locator in discovery.
- R-GAA80, R-8REE2, R-P932B, R-G98D3, R-K8HYX, R-BN9KY: table, streams, IDs, envelope and schema version 8 stay, and
  hidden characters in the new strings are escaped.
- R-ZZXEG, R-ZD671, R-V6CP2: what the manual names becomes permanent output.
- R-48XTJ: exhaustive matches over agent types, no wildcard arm, no branch on one agent in shared code.
- R-TFNEP, R-0M53W: the manual covers the field, and the verb list stays generated.
- R-QTED7: custom permission flags replace Farhelm's own. A launch described on the command line gets them only from a
  template.
- R-BCYZQ, R-65SFS: one permission vocabulary; an omitted model or effort stays omitted.
- R-2634H, R-W5QJT, R-18NTD: the templates listing keeps showing wrapper words and custom permission flags.
- R-NW17G, R-ZTZX0, R-N1E3P: launch flags lose neither the guarded reviewer nor folder trust. The manual doesn't say so.
- R-HPYP7, R-DMGBE, R-JW1F1, R-5F6PH, R-MNKMN, R-07RYQ: what Clone and Replace copy or refuse, shells have no permission
  mode, a custom agent is always YOLO, and new strings are escaped.
- R-6BT3F: after a restored backup the recorded launch may not be the running one.

### Must change

"Confirmed" marks wording the maintainer approved on the planning page. Everything else follows from the settled
behavior. Mint the new rule's ID when adding it. "R-NEW" stands for it below.

**R-Y95TV** (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), PR 1 for the label and PR 2 for `launch`. Confirmed.

- Current summary: "The listing's per-session `agent` field is a closed-vocabulary label (agent kind, distinguished for
  Grok by the recorded launch type, or `custom`). Nothing from the command line crosses to agents."
- New summary: "The listing's per-session `agent` field is a closed-vocabulary label: the recorded launch type's word,
  or without one the integrated agent kind's word. It is `custom` for an undeclared command, any custom agent and a
  session with neither. The separate `launch` field carries only the recorded agent type, custom agent ID, model, effort
  and permission word, and whether a wrapper is set. No session row carries a command, the composed command line,
  wrapper words or custom permission flags."
- New detail, replacing the first paragraph: "`agent` is the word of the recorded launch type (the selection or a
  command's declaration), else of the integrated agent kind the supervisor recorded, and never text derived from the
  invocation. A disputed launch (R-86HKJ) keeps this word, since Restart with can't change the agent type (R-VE4WN). For
  Grok, only a recorded unified choice yields `grok-build`. Even the program's basename is not safe, since a leading
  `NAME=secret` assignment is the first word." followed by "`launch` comes from the stored selection, never from the
  composed command. Model, effort and custom agent ID are text the user typed, accepted under R-51PNZ. Leave `launch`
  out while the launch is disputed (R-86HKJ)." Keep the "Why" paragraph. Add the new tests to `enforced_by`.

**R-51PNZ** (`CONTRACT/agent-cli-core.md`), PR 2. Confirmed.

- Current summary: "Fleet-wide session and host listings stay readable by every attached host except session-owned
  origins (accepted)."
- New summary: "Fleet-wide session and host listings, each session's launch settings included, stay readable by every
  attached host except session-owned origins (accepted)."
- Detail, added: "The settings are those R-NEW lists. Model, effort and custom agent ID are shown as typed."

**R-NEW**, added to `CONTRACT/agent-cli-core.md`, "Discovery", beside R-W5QJT, PR 2. No current rule.

- Summary: "In `farhelm agent sessions --json`, a session started from an agent or shell choice has a `launch` object
  with its recorded agent type, custom agent ID, model, effort and permissions, and whether a wrapper is set. Clone, and
  Replace without launch flags, copy this stored launch. It doesn't follow changes made inside the session. A missing
  object or `permissions` doesn't mean defaults (cases in detail)."
- Detail: "The words are the ones the launch flags take, except `custom` permissions, which only say that custom flags
  are set. A registered custom agent reads `agent: custom` with its ID in `custom_agent`, because the ID can equal a
  built-in type's word (R-8TTK1). Retired types can appear and are still refused for new launches (R-BA5NJ).

  A missing model or effort was left to the agent. Permissions are also missing when the agent type doesn't offer the
  recorded mode. On an agent launch, missing permissions count as YOLO (R-Q190K), while leaving out `--permissions` on a
  new launch takes today's default. Shells have no permission mode.

  There is no `launch` for a command launch, a session from before launch kinds that wasn't an agent launch, or a launch
  whose records disagree (R-86HKJ), or when an older helm, supervisor or CLI handled the reply.

  A wrapper shows only as set, and custom permissions only as `custom`. Describing a new launch with flags drops both. A
  wrapper can be given again with `--wrapper`, custom permission flags only through a launch template that sets them.
  Folder trust isn't shown, because a copied and a described launch both follow the host's current setting (R-ZTZX0).

  Restart of a directly integrated agent keeps the model and effort picked in it (R-CMP9H)."

**R-RMDS0** (`crates/farhelm/src/agent/CONTRACT.md`), PR 2. In the summary, "and omits invocation arguments,
credentials, resume templates and provider configuration" becomes "and omits command lines, credentials, resume
templates and provider configuration. A session row also omits custom permission flags and wrapper words. Its `launch`
(R-NEW) is additive within version 8."

**R-TFNEP** (`CONTRACT/agent-cli-core.md`), PR 2, which follows from the maintainer's answer on permissions. In the
detail that `agent-replace` added, "to ask the user when their request doesn't say which to use" becomes "to keep the
old session's listed permissions when the user's request doesn't say which to use, and to ask when they aren't listed,
are `custom` or aren't offered by the new agent (a new shell has none)".

**R-18PXT** (`CONTRACT/agent-cli-core.md`), PR 2. In the summary, "session titles, working directories and agent labels"
becomes "session titles, working directories, agent labels and launch settings". The manual's sentence changes to match.

**R-7XYR0** (`crates/farhelm/src/agent/CONTRACT.md`), PR 1. Confirmed.

- Current summary: "A listed session's `agent` is its agent type's word (including `claude-direct`, `codex-direct` and
  `antigravity-acp`) or `custom`, never a profile name. Unified Grok uses `grok-build`. Old Grok retains `grok`, which
  new launches refuse."
- New summary: "A listed session's `agent` is its agent type's word (including `claude-direct`, `codex-direct`,
  `antigravity-acp`, `open_code`, `bash` and `zsh`) or `custom` (R-Y95TV), never a profile name or a custom agent's ID.
  Unified Grok uses `grok-build`. Old Grok retains `grok` and Cursor `cursor`, which new launches refuse."

**Manifests**, PR 2: add R-YXP5M and R-8TTK1 to `implements_rules` in
`crates/farhelm-helm/src/agent_requests/CONTRACT.md` and R-QHC43 in `crates/farhelm/src/agent/CONTRACT.md`, unless
already there.

**History**: entries for R-51PNZ and R-NEW in `spec-lore/HISTORY.md`, for R-Y95TV in
`spec-lore/crates/farhelm-helm/src/agent_requests/HISTORY.md`, and for R-7XYR0 and the listing JSON (the `launch`
object, and the changed `agent` words kept within version 8 with the maintainer's approval) in
`spec-lore/crates/farhelm/src/agent/HISTORY.md`. Each cites the maintainer's 2026-12-31 answers.

**Code comments**: in PR 1, the docs of `AgentSession::agent`, `SessionInfo::agent_kind` and
`AgentKind::AntigravityAcp`, which say that the label is the kind's word, and the note on `schema_version` in
`crates/farhelm/src/main.rs`, which gains that these words changed within 8. In PR 2, `AgentSession`'s own doc comment,
which says such settings aren't exposed, and the one in `session_listing` describing what an `AgentSession` holds.

### Concerns

- Wire and versions: one additive optional field on a tolerant type. No protocol bump. Older peers drop it.
- Persisted state, restarts, installer, updater, Mac bundle, release site: no.
- Output that agents are taught: yes. `launch` is new and permanent once taught (R-ZZXEG). `agent` changes for OpenCode,
  Bash, Zsh and Cursor sessions; the manual never named the old value.
- Outbound connections, credentials, trust, destructive actions: no new action. More becomes readable fleet-wide, which
  the maintainer decided.
- Per-agent branches: only inside the existing exhaustive matches.
- Short UI operations: no UI action changes.

## Release note

No release note needed.
