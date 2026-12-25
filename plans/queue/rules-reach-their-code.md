# Rule routing: every rule reaches the code it governs

Nothing changes in the app. Someone who changes Farhelm's code asks `scripts/spec-for` which rules apply, and after this
plan it no longer leaves out rules that the files in question implement, so a change is less likely to break a promise
its author was never shown.

## Goal

- For each file the outcomes name, `scripts/spec-for <file>` lists the rules the outcome found missing: the parts,
  dependencies and shared files its module really uses.
- The prompt module no longer claims all of `CONTRACT/terminal-tabs.md`, only the one rule it follows.
- `scripts/spec-for` on the launcher's, Settings' and the supervisor core's own files lists the internal rules the two
  outcomes name, which a split had left in child modules.
- Introductions, manifest summaries and allowance reasons describe the files as they are after the moves.
- The six citations of R-KQHJK and R-4TBST give the file that holds the rule.
- R-9A5TQ says itself what a directly integrated agent's Restart does when its session is deleted meanwhile, and why
  that is accepted. It no longer cites R-BQ832 for it.
- `scripts/spec-for check` reports 0 errors after every PR. No code, test or product behavior changes.

## Outcomes

All are `fix spec`. Each says "No code change." No entry states a size gate.

- `trailing-manifests-omit-grok-and-delete-consent.md`: add `harness-grok`, `sessions-restart` and the launch dependency
  to the helm's session list, and `sessions-delete` to the terminal host and re-adoption modules. PR 1.
- `trailing-host-launch-manifest-omits-destructive-consent.md`: add R-SBZ3E to the rules the host launch module says it
  implements. PR 1.
- `trailing-service-core-manifest-omits-agent-credentials.md`: add `service/core` to the participants of the agent
  credentials contract, and the credentials part to its manifest. PR 1.
- `trailing-hosts-terminal-split-omits-depends-and-implements.md`: add the missing dependency, the missing implemented
  parts and the shared-file participant. PR 1.
- `trailing-hosts-terminal-split-breaks-grid-and-agent-kind-routing.md`: add the terminal host module to the
  dependencies of `grid` and `agent_kind`. PR 1.
- `trailing-5366-manifests-omit-direct-depends-edges.md`: add the remaining dependencies to three manifests. PR 2.
- `trailing-launcher-split-underdeclares-and-breaks-routing.md`: add the missing entries to the listings of
  `launcher/launch` and `templates`. PR 2.
- `trailing-service-core-vendor-manifest-underdeclares.md`: add the missing dependencies and agent parts, and correct
  the parent module's summary. PR 2.
- `trailing-prompt-contract-manifest-overdeclare.md`: replace the claim on the whole terminal tabs part with the
  individual rule. PR 2.
- `trailing-proto-direct-agent-manifest-omits-r-mc1dx.md`: add `implements_rules = ["R-MC1DX"]` and run the check. PR 2.
- `trailing-service-core-vendor-internals-unrouted-for-core-rs.md`: move the rules the parent implements back to
  `service/core/INTERNALS.md`, or promote the few others rely on to `vendor/CONTRACT.md`. PR 3.
- `trailing-gui-split-internals-unrouted-for-parent-files.md`: move the rules implemented by parent files back to the
  parent's internals, or add dependency edges, and correct the launcher introduction. PR 4.
- `trailing-hosts-terminal-split-leaves-stale-path-citations.md`: correct the six paths. PR 5.
- `trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md`: drop the citation and state in R-9A5TQ itself why direct agents
  are exempt. PR 5.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer (2026-12-24):

- "Correct them all": the places where the written rules are wrong or contradict each other are corrected, in the rules
  only. A rule that disagrees with an app that looks wrong would come back as a question; none here does.
- "Fix what gives a wrong result, touches your own settings or gets stuck, drop the rest" covers the launcher finding.
- Small fixes in the same code share a PR; larger ones keep their own.

By the planner:

- Rules move; the two entries' other options are not used. For the launcher and Settings, dependency edges already exist
  and do not help: `scripts/spec-for` follows a dependency to the other module's `CONTRACT.md` only, never to its
  `INTERNALS.md`. A parent's `INTERNALS.md` reaches the parent and every child.
- All seven rules the vendor entry names move together. `service/core.rs` implements R-NNE7T, R-RJK57, R-PHNHV and
  R-7YANS. R-9KS5Z, R-DAA2M and R-ARM0G describe the stored pin, whose code is mostly in the store; the finding's own
  fix lists them with the other four, and `vendor` still gets them from its parent.
- PR 4 moves exactly the twelve rules the GUI entry lists. `launcher/view.rs` puts the whole dialog together, so it also
  has a part in further rules of the children, such as R-RJ347, R-SSYB3, R-N11WK and R-GCKJP. Moving every rule it
  touches would undo the split and take the parent's file past its 20 KB. Those rules stay where their main code is, and
  the report names them as a possible follow-up.
- PRs 1 and 2 count the manifests as one body of code: they are the data `scripts/spec-for` reads, and one command
  checks them.
- The vendor module does not claim the whole `durability-and-upgrades` part. The outcome asks for dependencies and agent
  parts, and its own rules on upgrades (R-BBZDZ, R-X3NJF) already reach it.
- It pins R-H13YT, R-VFKDN and R-EZETZ instead of claiming all of `notifications-notices`, as the queued plan
  `restart-finds-the-conversation` does.
- Where a move takes a summary over its budget, record an allowance. Shortening rules to fit would change texts no
  outcome names.

## Implementation outline

Every edit is in a manifest, a rule file or a history file. An entry that another plan has added by then is left as it
is, and the PR says so. A rule is found by its ID (`scripts/spec-for expand <ID>`), and a moved rule is moved with the
text it has at that time, summary and detail, unchanged.

There are no tests to write. The evidence for each PR is `python3 -B scripts/spec-for check --warnings <changed files>`:
0 errors, no new warning, and the warnings about undeclared dependencies and unrouted files that the PR addresses gone.
The check does not see every gap, so each PR also runs `scripts/spec-for` on the few files listed with it. A trial of
all edits on main at `3f43f9422` gave 0 errors, and 357 warnings instead of 377. One reviewer's share of a listing is
180,000 bytes: `service/core.rs` came to 174,897 in the trial. If other plans have grown it past the limit, it splits
into two shares, which is acceptable.

Paths are shortened: `SV` is `crates/farhelm-supervisor/src`, `GUI` is `crates/gui/farhelm-gui/src`.

**PR 1, supervisor and session list manifests.**

- `crates/farhelm-helm/src/session_list/CONTRACT.md`: `implements` gains `harness-grok` and `sessions-restart`,
  `depends` gains `crates/farhelm-proto/src/launch` (R-BW23J).
- `SV/hosts/terminal/CONTRACT.md`: `implements` gains `sessions-delete`, `sessions-restart`, `session-creation` and
  `direct-agents` (R-NNGTQ, R-KQHJK, R-8570K, R-T7E3N).
- `SV/service/core/host_handover/CONTRACT.md`: `implements` gains `sessions-delete` (R-6EKEX).
- `SV/service/core/host_launch/CONTRACT.md`: `implements_rules` gains `R-SBZ3E` (R-BB0YW).
- `crates/SHARED/agent-credentials.md`: `participants` gains `SV/service/core`; `SV/service/core/CONTRACT.md`:
  `implements` gains `environments-credentials`.
- `SV/hosts/CONTRACT.md`, `SV/grid/CONTRACT.md` and `SV/agent_kind/CONTRACT.md`: `depends` gains `SV/hosts/terminal`.
- `SHARED/running-sessions.md`: `participants` gains `SV/hosts/terminal`.

Route `crates/farhelm-helm/src/aggregate.rs`, `SV/terminal_process.rs`, `SV/service/core.rs`,
`SV/service/grid_stream.rs` and `SV/agent_screen.rs`, one at a time.

**PR 2, the other manifests.**

- `SV/service/core/host_launch/CONTRACT.md` and `SV/procs/CONTRACT.md`: `depends` gains
  `crates/farhelm-proto/src/launch`. It owns the launch types and the `conversation` module that `procs/positional.rs`
  uses.
- `GUI/layers/CONTRACT.md`: `depends` gains `crates/farhelm-proto` and `GUI/session_list`.
- `GUI/launcher/launch/CONTRACT.md`: `depends` gains `GUI/launcher/recents` (R-AQDRR) and `GUI/launcher/search`
  (`view/escalation.rs` uses its `SetupSource`), `implements` gains `session-identity`. `GUI/templates/CONTRACT.md`:
  `depends` gains `GUI/launcher/launch`.
- `GUI/prompt/CONTRACT.md`: `implements` loses `terminal-tabs`, `implements_rules` gains `R-M0DN7`.
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: gains `implements_rules = ["R-MC1DX"]`.
- `SV/service/core/vendor/CONTRACT.md`: `depends` gains `crates/farhelm-proto/src/launch` and `SV/service/status`;
  `implements` gains `harness-antigravity`, `harness-custom` and `sessions-restart`; it gains
  `implements_rules = ["R-H13YT","R-VFKDN","R-EZETZ"]`. `SHARED/running-sessions.md`: `participants` gains
  `SV/service/core/vendor`.
- The manifest `summary` lines of `SV/service/core/CONTRACT.md` and `SV/service/core/vendor/CONTRACT.md`, as given under
  Must change.

Route `SV/service/core/host_launch.rs`, `GUI/launcher/request.rs`, `GUI/prompt.rs`,
`crates/farhelm-proto/src/direct_agent.rs` and `SV/service/core/vendor/positional.rs`.

**PR 3, shared report admission.** Move R-NNE7T, R-9KS5Z, R-DAA2M, R-ARM0G, R-RJK57, R-PHNHV and R-7YANS from
`SV/service/core/vendor/INTERNALS.md` to the end of the summary and of the rules in `SV/service/core/INTERNALS.md`,
under the summary heading "Report admission". Remove the heading "Shared report admission" from the vendor summary,
where the move leaves it empty. Correct both introductions, the contract introductions that say where the admission
rules are, and the two allowance reasons. In the trial the parent came to 18.4 KB of its 20 KB. If others have filled
that room, add an allowance of kind `size`. Route `SV/service/core.rs`: the seven IDs must be in what it routes.

**PR 4, launcher and Settings.** Move to `GUI/launcher/INTERNALS.md`:

- under "Footer and Command tab": R-84YN8 and R-NTGC2, from `launcher/search`;
- under "Older models in search": R-KT8B8, from `launcher/model`;
- under "Launch answers, permission escalation and Restart with": R-SK9D8, R-TBNWK, R-T7TEN, R-T0FGA and R-AVXBQ, from
  `launcher/launch`.

Move to `GUI/settings/INTERNALS.md`: R-82HQS (from `settings/ntfy`) and R-0SXH8 (from `settings/credentials`) under
"Closing Settings", and R-6Z0H7 and R-PWD01 (from `settings/tensorlake`) under "Tensorlake key". `settings/ntfy` then
has no internal rule; it keeps the file with "No rules yet.", as `settings/containers` does. Correct the introductions,
remove summary headings left empty, correct the launcher's allowance reason, and give Settings an allowance: its summary
comes to 3.4 KB against 3.0 KB. In the trial the launcher's file came to 18.6 KB of its 20 KB; if others have filled the
rest, add an allowance of kind `size`. Route `GUI/launcher/view.rs`, `GUI/launcher/search.rs`, `GUI/settings/editing.rs`
and `GUI/settings/credentials.rs`; each must list the moved rules.

**PR 5, citations and R-9A5TQ.** Correct the six paths and rewrap those paragraphs. Rewrite R-9A5TQ and add its history
entry, as given under Must change. The code already does what the new text says: `restart_direct_session`'s failed-start
and confirmation branches in `SV/service/core/direct_agents.rs`, and the lifecycle claim, which Restart takes in
`SV/service/core.rs` and Delete in `SV/service/handlers.rs`. Reread them before writing the text, since queued plans
touch this code. If a path has appeared that can delete a session's row without that claim after a Restart has opened
its generation, the reason no longer holds and the outcome is a block. `delete_untouched_retry` in `SV/store.rs` is not
one: it deletes only a row still at generation zero. Neither are the rollbacks of a failed create
(`abandon_launching_record`, `abandon_fresh_pre_mkdir`): Restart cannot find a session whose create is still in
progress.

Not built: any change to `scripts/spec-for` or its checks, and any edit to a rule beyond the ones quoted below.

## PR stack

| # | Bookmark               | Findings                                                                                                   | Rough size | Rule files edited                                                                                    |
| - | ---------------------- | ---------------------------------------------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------- |
| 1 | `supervisor-manifests` | grok and delete consent, host launch consent, agent credentials, hosts/terminal split, grid and agent kind | 25 lines   | manifests of eight modules, two shared contracts                                                     |
| 2 | `other-manifests`      | direct dependencies, launcher split, vendor manifest, prompt, voice recording limit                        | 30 lines   | manifests of nine modules, `SHARED/running-sessions.md`                                              |
| 3 | `report-admission`     | vendor internals                                                                                           | 170 lines  | `INTERNALS.md` and `CONTRACT.md` of `service/core` and `service/core/vendor`                         |
| 4 | `launcher-settings`    | GUI split internals                                                                                        | 290 lines  | `INTERNALS.md` of `launcher`, `settings` and six children; `CONTRACT.md` of the two parents          |
| 5 | `citations`            | stale citations, R-9A5TQ                                                                                   | 40 lines   | `CONTRACT/process-cleanup.md`, three supervisor `INTERNALS.md`, `host_launch/CONTRACT.md`, a history |

In PRs 3 and 4 nearly every line is moved text, counted once where it leaves and once where it arrives.

## Dependencies

None. Every edit stands on its own and works before or after the others. These plans edit the same text; whoever lands
second keeps both changes:

- `restart-finds-the-conversation` adds most of the vendor manifest's entries and edits rules that stay in `vendor`.
- `folders-stay-with-their-machine`, `launch-answers-tell-the-truth`, `template-editor-refuses-bad-values` and
  `direct-composer-keys` add `GUI/launcher/launch` to the templates module's dependencies.
- `folders-stay-with-their-machine` also adds `GUI/launcher/search` to the dependencies of `launcher/launch`.
- `replaced-key-keeps-sandboxes` and `settings-pages-keep-edits` edit R-6Z0H7, `templates-apply-what-they-show` edits
  R-T0FGA, and `direct-agent-codex` edits R-AVXBQ. PR 4 moves whatever they say; if this plan lands first, those plans
  edit the rule in the parent file.
- `deletes-finish-or-say-why` edits other sentences of R-9A5TQ. Both sets of edits fit together (see Must change).
- `direct-history-survives-restart` and `agents-start-behind-wrappers` edit rules whose citations PR 5 corrects. The
  correction applies to every citation still there.

`tools-spec-lookup` changes the lookup tool and not what it reads, so either can land first.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/rules-reach-their-code`: after claiming the plan, find its directory with
`cargo xtask records path plan/rules-reach-their-code`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/rules-reach-their-code/<nn>-<short-name>`. Never mark
a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-rules-reach-their-code-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-SBZ3E, R-9BG71, R-M0DN7, R-MC1DX, R-H13YT, R-VFKDN, R-EZETZ: pinned by manifests, texts unchanged.
- R-KQHJK, R-4TBST: cited with the right file, texts unchanged.
- R-BQ832: keeps saying that a failed Restart records no pending cleanup while the session exists. Only a citation in it
  changes.
- R-SQ6T4, R-TTSY5: how a recorded cleanup is retried. R-9A5TQ stays the rule that says when one is recorded.
- R-45HRB, R-S3JXN, R-BJ60B: the startup cleanup leaves a live host that a launch record names, which R-9A5TQ's gap
  relies on.
- R-C0AHZ: only a definitive failure restores the previous launch.
- R-0GZCQ, R-A2RY0, R-765KA, R-XJFA6: a failed operation and an unconfirmed cleanup are reported. R-9A5TQ states an
  accepted gap for a state no known path reaches; the general rules stay.
- R-7NVTN: no start-up sweep is added.
- R-F64VS, R-SMCM7: no maintainer-confirmed rule changes meaning. The moved rules keep their IDs and texts.

### Must change

All of these follow from the outcomes; none needs the maintainer. Manifest lists change as the outline says.

**R-9A5TQ**, `SV/service/core/host_launch/CONTRACT.md`, PR 5.

- Current summary: "A terminal Restart that finds its row deleted at confirmation sweeps the replacement's tree, ends
  both hosts and reports unconfirmed cleanup. For either kind of Restart, record pending cleanup only for a proven
  deletion with a recorded replacement Linux scope. A failed lookup proves no deletion. Given both conditions, record it
  if the process-tree sweep fails or, for terminals only, if uncertainty about the host or launcher prevents the sweep.
  Keep any replacement launch record with the obligation."
- Proposed summary: the same, followed by "A directly integrated agent's Restart cleans up less for a deleted row
  (accepted gap in detail)."
- Current detail, last sentences: "A directly integrated agent's failed start still gets a sweep even if the launcher
  could still start a host. A successful sweep in that case leaves the outcome ambiguous without adding an obligation
  (R-BQ832)."
- Proposed instead of those two sentences:

  > Accepted gap: a directly integrated agent's Restart cleans up less for a deleted row. A failed start whose sweep
  > succeeds adds no obligation, even if the new agent host could not be confirmed ended or the launcher could still
  > start one, so an agent left or started there is not cleaned up. A failed start that keeps the replacement (R-C0AHZ)
  > also lists the deleted session again. At confirmation the Restart ends only the new agent host and leaves the old
  > one running. It does no sweep, reports no failure to end the new host and adds no obligation.
  >
  > Why accepted: a Restart holds the session's lifecycle claim until it finishes, and Delete waits for that claim. A
  > create that fails or is refused can delete its row without the claim, but never one a Restart has opened a
  > generation on: a create in progress is not a session Restart can find, and a refused retry deletes only a row whose
  > launch generation is still zero. A Restart opens a new generation before it starts anything. So no known path
  > deletes the row once the replacement can start.

The first two sentences of that paragraph ("During a failed terminal start, …" and "At terminal confirmation …") stay.
`deletes-finish-or-say-why` changes the summary's clause on terminals and adds a sentence after the first of them. Those
edits do not touch the text above.

New entry in `spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`, last under "Decisions":

> - 2026-12-24 (R-9A5TQ): the rule now states what a directly integrated agent's Restart leaves behind when its row is
>   deleted meanwhile, and why that is accepted. On 2026-12-19 #5732 had limited two parts to terminals without
>   recording a reason: the cleanup at confirmation, and the obligation when the host or launcher is uncertain. It cited
>   R-BQ832, which gives none; source: triage outcome `trailing-r-9a5tq-rewrite-and-r-bq832-miscitation.md`, plan
>   `rules-reach-their-code`.

**Six citations**, PR 5. In each, only the path changes:

- R-VWAAM (`CONTRACT/process-cleanup.md`), R-KMFRF, R-BQ832 and R-BYFGV (`SV/direct_agent/INTERNALS.md`) and R-4TBST
  (`SV/hosts/terminal/INTERNALS.md`): "`crates/farhelm-supervisor/src/hosts/CONTRACT.md`, R-KQHJK" becomes
  "`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`, R-KQHJK".
- R-E9QT5 (`SV/service/sweep/INTERNALS.md`): "`crates/farhelm-supervisor/src/hosts/INTERNALS.md`, R-4TBST" becomes
  "`crates/farhelm-supervisor/src/hosts/terminal/INTERNALS.md`, R-4TBST".

**Manifest summaries**, PR 2.

- `SV/service/core/CONTRACT.md`. Current: "The Supervisor state and its lifecycle verbs, plus report admission: create
  (bounds, seal, working-directory permission), plain Restart resumes (with exceptions), Restart with, named starts,
  custom-agent admission, prompt delivery, terminal_missing; per-harness stateful report admission (Codex, Grok, OMP),
  the shared positional admission and the process-pin judge." Proposed: "The Supervisor state and its lifecycle verbs,
  plus the shared part of conversation report admission: create (bounds, seal, working-directory permission), plain
  Restart resumes (with exceptions), Restart with, named starts, prompt delivery, terminal_missing; the capture claim,
  reports made before publication, the dispatch by agent kind, and Goose and Pi admission. Admission for Claude, Codex,
  Grok, Muse, OMP, Antigravity and custom agents, and the process-pin judge, are in vendor."
- `SV/service/core/vendor/CONTRACT.md`, unless it already names them. Current: "Per-harness conversation report
  admission (Codex, Grok, Muse, OMP)". Proposed: "Per-harness conversation report admission (Claude, Codex, Grok, Muse,
  OMP, Antigravity, custom agents)".

**Introductions and allowance reasons**, PR 3.

- `SV/service/core/INTERNALS.md`. Current: "and conversation report admission. Most of this file is report admission:
  the claim, pin and compare-and-swap discipline every pinned integration shares, then each harness's own corridor and
  record checks (Codex, Grok, Muse, OMP)." Proposed: "and the claim, pin and compare-and-swap discipline that
  conversation report admission shares. Each harness's own corridor and record checks (Codex, Grok, Muse, OMP) are in
  the child module `crates/farhelm-supervisor/src/service/core/vendor`."
- `SV/service/core/CONTRACT.md`. Current: "how report admission decides is in this module's `INTERNALS.md`." Proposed:
  "how report admission decides is in this module's `INTERNALS.md` and, per harness, in `vendor/INTERNALS.md`."
- `SV/service/core/vendor/INTERNALS.md`. Current: "Rules for changing shared process-pin admission and per-harness
  report admission for Codex, Grok, Muse and OMP." Proposed: "Rules for changing per-harness report admission for Codex,
  Grok, Muse and OMP. The rules admission shares, and those `crates/farhelm-supervisor/src/service/core.rs` itself
  implements, are in the parent's `INTERNALS.md`."
- `SV/service/core/vendor/CONTRACT.md`. Current: "the admission invariants live in this module's `INTERNALS.md`."
  Proposed: "the per-harness admission invariants live in this module's `INTERNALS.md`, the shared ones in the
  parent's."
- Allowance reasons, without counts that go stale. Parent, current: "59 rule summaries come to 9.3 KB, over the 3.0 KB
  summary cap for a module INTERNALS; left for summary maintenance". Proposed: "the lifecycle and shared
  report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance".
  Vendor, current: "34 report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS". Proposed:
  "the per-harness report-admission rule summaries exceed the 3.0 KB summary cap for a module INTERNALS".

**Introductions and allowances**, PR 4.

- `GUI/launcher/INTERNALS.md`. Current: "Rules for changing the launcher itself: its questions, the permission
  escalation notice, recent setups, the folder, host and model fields, custom flags, More options, the command pane, the
  folder default, waking a host, the repository list and refused creates." Proposed: "Rules for changing the launcher
  shell: the folder field and its default, the host picker, More options, the wrapper prefix and custom flags, the
  initial prompt, the repository list, the footer, the Command tab's agent type, older models in search, and what the
  shell's own files do for launch answers, permission escalation and Restart with. The rest of launch dispatch, search,
  the model field and recent setups is in `launch/`, `search/`, `model/` and `recents/`." The rest of the introduction
  stays.
- `GUI/launcher/launch/INTERNALS.md`. Current: "Rules for changing launcher confirmation questions, permission
  escalation notices, waking a host, Restart with, and refused creates." Proposed: "Rules for changing launcher
  confirmation questions, permission escalation notices, waking a host and refused creates. When escalation is checked
  and what it compares, when a launch answer may act, and Restart with are in the parent's `INTERNALS.md`."
- `GUI/launcher/search/INTERNALS.md`. Current: "Rules for changing the launcher's Command field, search results pane,
  and Command tab." Proposed: "Rules for changing the launcher's Command field and search results pane. The footer and
  the Command tab's declared agent type are in the parent's `INTERNALS.md`."
- `GUI/settings/INTERNALS.md`. Current: "checkout fields, and agent trust. Section-specific internals live in
  `recipes/`, `credentials/`, `tensorlake/`, and `ntfy/`." Proposed: "checkout fields, agent trust, and the Tensorlake
  key both key forms share. Section-specific internals live in `recipes/`, `credentials/` and `tensorlake/`."
- `GUI/settings/tensorlake/INTERNALS.md`. Current: "Rules for changing the Tensorlake key account context, SSH key
  generation retry behavior, and leftover-sandbox list." Proposed: "Rules for changing SSH key generation retry behavior
  and the leftover-sandbox list. The key account context both key forms share, and what a key change does to that list,
  are in the parent's `INTERNALS.md`." Its summary heading "Tensorlake key and SSH key" becomes "SSH key".
- `GUI/settings/ntfy/INTERNALS.md`. Current: "Rules for changing the ntfy alerts and Blocked agents form lifecycle."
  Proposed: "How closing Settings waits for the ntfy form is in the parent's `INTERNALS.md`."
- `GUI/launcher/CONTRACT.md`, allowance reason: "29 folder, host-picker and options rule summaries exceed" becomes
  "folder, host-picker, options, footer, search and launch rule summaries exceed".
- `GUI/settings/CONTRACT.md` gains an allowance for `INTERNALS.md`, kind `summary`: "dialog, footer and shared-key rule
  summaries exceed the 3.0 KB summary cap for a module INTERNALS; some govern several of this module's children, which
  the parent's INTERNALS reaches without extra edges".

### Concerns

- R-3BX7G (supervisor wire): no. Two manifests of the wire contracts change, no message or meaning does.
- R-6D400 (terminal and agent host wire): no. Rule placement and citations only.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. R-9KS5Z, R-DAA2M and R-ARM0G move with their texts unchanged.
- R-QMPWJ (running sessions): no. `SHARED/running-sessions.md` gains two participants, no obligation changes.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no; no format, default or snapshot changes.
- What survives a restart or an update: no.
- Installer, updater, Mac bundle or release site: no.
- The CLI agents are taught, or what an agent sees: no.
- A connection, credential flow, trust decision or destructive action: no. The consent and credential rules are only
  linked to more modules. R-9A5TQ records what cleanup already does.
- A per-harness or per-provider branch: no code changes.

## Release note

No release note needed.
