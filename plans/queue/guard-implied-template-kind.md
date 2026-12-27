# Reject command edits to implicit agent templates

## Settled request

- **Reject command edits to implicit agent templates.** Enforce the launch-kind check in R-4BFBR regardless of field
  order or age. When the saved choices imply an agent, tell the caller to delete and recreate the template to add start
  or resume commands. Align the refusal advice in the rule and agent instructions. Leave application unchanged, allow
  host or folder alone to take either kind and keep mixed legacy commands repairable. From plan
  `template-validation-and-stacking`.

## Implementation and acceptance

In `crates/farhelm-helm/src/agent_requests.rs`, check the saved fields in `write_template_for_agent` before clears or
merge. Use `old.kind.or(old.implied_kind())` without requiring an agent-only field as well. An agent type alone
suffices. Keep the explicit switch check and command-field check, including resume edits lacking explicit kind. Command
fields can make an agent type a declaration. Keep post-merge validation, placement-only neutrality and repair of old
mixed command rows.

Give the specific remedy below only for adding a command to an implied agent with no hidden command to lose. Preserve
in-place guidance for removing unsupported fields or preserving commands, and explain shortcut loss where relevant.
Align `crates/farhelm/src/agent_instructions.rs`. Never perform deletion or bypass approval. Leave template application,
creation, stored kinds and CLI spellings alone.

Use the existing template fleet and refusal helpers. Seed old kindless rows and build equivalent rows by successive
edits in either order. Cover agent alone, clears in the same request, both commands independently with YOLO supplied,
absence of a card and unchanged storage. Exercise a neutral template taking either kind, adding a declaration to a
command and clearing stray legacy fields. Split manual assertions by remedy, retaining the hidden-command negative test.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/guard-implied-template-kind` with
`cargo xtask records path plan/guard-implied-template-kind`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-guard-implied-template-kind-watchdog.json` in the executing checkout's parent directory, outside the
record. Reconcile old handles and prove alert, death and stale detection on disposable five-second runs each session.
Arm observer before sampler using the harness mechanism, or log the prescribed background fallback. Sample every 60
seconds at default thresholds across checkout, home, system temporary directory, status directory, session workspace and
any additional build or worktree filesystems. Log handles, paths and delivery method and carry them through handoffs.
Check before each launch and at boundaries. Pause launches on shortages or failed monitoring until restored and checked,
reclaim only owned resources, log unresolved blockers and stop owned monitors at close.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider same-model, same-effort help when
useful, isolating concurrent writers in separate workspaces. Own integration and all PRs. Use native agents or
`scode-harness-shellout` when needed. The specified PR gate and `plans/AGENTS.md`, “Sub-agents this file requires”
(resume check, blocked-question and report cold reads, spec compliance and applicable final wording review) retain their
prescribed assignments.

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/guard-implied-template-kind/<nn>-<short-name>`. Restructure the
owning PR for corrections, including earlier runs. Verify the claim with `queue status` and push records before every
bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs and
screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open `review_feedback_queue/`
item explicitly fixed in the PR fixing it, following its instructions.

Apply `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Run the focused regressions
and applicable structural checks. Before finishing each PR commission one fresh-context **Opus high** review with no
author conversation. Supply the actual root, bookmark or range, request, acceptance criteria, named findings file and,
for tests, `.agents/test-authoring.md` verbatim. Require a read-only review for correctness, omissions, broken
invariants, design fit, simpler alternatives and idiomatic code. Write only findings, most severe first with file,
quoted code, problem and smallest fix. Touch no VCS state. Resolve findings before proceeding.

Before a substantial departure or another round of repeated repairs, get a fresh review at your own model and effort.
Supply the request, decisions, outline, diff, proposed departure, need and rejected simpler option. Use this charter,
also bounding any delegates to the agreed outline.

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

Log consequential decisions and alternatives as DECISION. Drop unnecessary machinery. Never ask questions or offer
extras in conversation. Decide routine forks within scope. For a new mechanism outside scope, weakened guarantee,
omitted requirement or missing authorization, leave dependent work undone, report the dependency and checks at handoff,
finish independent work and block per step 10 unless a settled fallback covers it. Put caveats and possible follow-ups
in the report. Done means all required PRs are open drafts, gated, jointly satisfy the goal and meet the latest
Decisions. Delivery and close follow under steps 11 and 12.

## Spec compliance

### Must honor

- R-43G42, R-62JFN — retain creation, kind inference and legacy storage.
- R-FVC4K, R-WVMVV, R-3YGV0, R-2C6C4, R-TQZ9Q — preserve omitted fields, clears and resets.
- R-CRWGR, R-HC4R4, R-D3VJ6 — reject switches before a card, retain YOLO and validation checks.
- R-QWZHF, R-MDN9D, R-A2R2Q, R-5EZHH — keep shared save checks and partial templates.
- R-AZKKN, R-Q9RWS, R-WKNSN — leave application alone.
- R-Y9CTY, R-XXCZZ, R-KG4WS — recreation follows new-name rules and does not restore bindings.
- R-XNJQT, R-EAS4J, R-R06S3, R-V36Z3, R-NA2KE — preserve approval, full result and conditional writes.
- R-RS4TZ, R-2AJ7R, R-0HEFD, R-Z7K9Q, R-XBBYS, R-5V5T8, R-REJAN — keep grant scope and card obligations.
- R-DFYFM, R-CPHK4 — preserve confinement and recipe restrictions.
- R-W5QJT, R-P0WHH, R-4WHFW — keep command text out of discovery.
- R-TFNEP, R-0M53W, R-6DFVM — align the local manual and bounded refusal.
- R-9FN1W, R-HD9FB, R-ZZXEG, R-A2BX8, R-ZD671, R-V6CP2, R-6TQQR, R-6W088 — preserve taught CLI usage.
- R-F64VS, R-4DGJ9, R-SMCM7. Limit and record the override.
- R-0GZCQ, R-JF35D, R-0M53W, R-ZZXEG, R-6DFVM, R-A2BX8. Give an actionable, bounded remedy in sync with the taught
  interface.
- R-V36Z3, R-QWZHF, R-A2R2Q, R-V8RAK, R-MDN9D. Validate the full result before approval.
- R-XNJQT, R-EAS4J, R-M2T0G, R-XXCZZ, R-KG4WS. Keep approval and binding semantics.
- R-DSP39, R-867CZ, R-AZKKN. Leave application of kindless templates unchanged.

### Must change

In the same PR apply this settled exception to the earlier in-place advice and record its narrow rationale alongside
R-4BFBR in `spec-lore/HISTORY.md`. The earlier reason still applies whenever the listing hides a command.

R-4BFBR in CONTRACT/agent-cli-launch.md currently says “Refuse an agent edit that switches between agent and command
launch. Tell the user to edit the existing template in Templates.” Replace with “Refuse an agent edit that switches
between agent and command launch, judging the saved kind before any clears and inferring it when absent. To add a start
or resume command where the saved choices imply an agent and hold no command, tell the caller to delete and recreate the
template. Otherwise direct the user to edit it in Templates.”

Detail now says “A template mixing the two could never apply. Both the refusal and the agent instructions point to
editing in Templates because the listing omits command text (R-WVMVV).” Replace with “Without a saved kind, command
choices take precedence over an agent type, which can declare the command’s agent. Otherwise an agent type alone or any
agent-only setting implies an agent launch. Host, destination and session name alone leave either kind open. An edit may
remove stray agent settings from an old command template. Give the same advice in the refusal and agent instructions.
Never suggest recreating a template holding command text the listing omits (R-WVMVV).”

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. Agent instructions and
refusal guidance change. Read `CONTRACT/agent-cli-launch.md`, the agent CLI CONTRACT and R-JF35D. Keep grammar and
approval gates. No new connection, credential, trust decision, destructive action or harness or provider branch.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
