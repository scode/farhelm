# Fail Closed When Lost Output Interrupts a Guarded /clear

Make AcpDriver::clear_cut_short fail closed unconditionally on lost output after session/new opens a new conversation
for a Guarded launch, and update R-BWGME and R-3CZP5.

## Goal

Execute the recorded triage outcome `## trailing-guarded-clear-gap-releases-prompts.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/guarded-clear-gap-fail-closed/01-guarded-clear-fail-closed`, and draft PR on
`scode/farhelm`.

`AcpDriver::clear_cut_short` currently moves to `Ready` and releases held prompts after an output gap during a Guarded
`/clear` whenever a pre-gap `current_mode_is_guarded()` report existed, unlike initial startup which fails closed on any
output gap. Remove that escape hatch so any Guarded `/clear` cut short by lost output after `session/new` opened the new
conversation fails closed unconditionally, and update `R-BWGME` and `R-3CZP5`.

### Acceptance criteria

- Update `AcpDriver::clear_cut_short` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) so whenever
  `opened && plan.guarded`, lost output (an output gap or a dropped `>4 MiB` non-notification reply) fails directly via
  `self.fail(...)` stating that output was lost while the new conversation's Guarded setup was unconfirmed (rather than
  calling `guard_not_applied`, which early-returns on `current_mode_is_guarded()` or formats a pre-gap `auto` mode as
  unrestricted) and releases no held prompts — even if an asking mode was reported before the gap.
- Keep pre-`session/new` gaps (`opened == false`, continuing on the old conversation with a warning), non-Guarded
  `/clear` gaps (moving to `Ready` with a warning), and broken-stdin handling (`R-650Q4`) unchanged, and never update
  saved model/effort overrides (`R-A6JEC`).
- Update `R-BWGME` and `R-3CZP5` (detail paragraphs 6 and 9, plus `enforced_by`) in
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` and add a dated `R-SMCM7` entry in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
- Replace `a_guarded_clear_keeps_an_asking_mode_reported_before_a_gap` in
  `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs` with tests proving fail-closed behavior both while Guarded's
  switch is pending (even with a pre-gap asking mode) and while a carried model/effort step is pending, plus preserving
  `opened == false` and non-Guarded `/clear` tests.
- Remove `review_feedback_queue/trailing-guarded-clear-gap-releases-prompts.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-guarded-clear-gap-releases-prompts.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-guarded-clear-gap-releases-prompts.md` (Q7, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-BWGME`, `R-3CZP5`, `R-A6JEC`, `R-N0Z5E`, `R-650Q4`) &
  `CONTRACT/direct-agents.md` (`R-QHC43`).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Remove the pre-gap `current_mode_is_guarded()` escape hatch in `clear_cut_short` directly to mirror startup's
  `on_gap`; no new state.

## Implementation outline

Remove the `current_mode_is_guarded()` escape hatch in `AcpDriver::clear_cut_short` (`acp.rs:2995-3018`), update
`R-BWGME` and `R-3CZP5` in `direct_agent/CONTRACT.md` + `direct_agent/HISTORY.md`, and update/add unit tests in
`acp/tests.rs`.

### Planned paths

- `crates/farhelm-supervisor/src/direct_agent/acp.rs`
- `crates/farhelm-supervisor/src/direct_agent/acp/tests.rs`
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`

### Planned PR

1. **`plan/guarded-clear-gap-fail-closed/01-guarded-clear-fail-closed`** — implements
   `## trailing-guarded-clear-gap-releases-prompts.md` (`fix spec+code`), including any listed spec/manifest/history
   updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to `TRIAGE_OUTCOMES_ARCHIVE.md`, and
   changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-supervisor` (`direct_agent::acp::tests`) via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/guarded-clear-gap-fail-closed` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/guarded-clear-gap-fail-closed/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-guarded-clear-gap-fail-closed-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files" — never inside the `plan/guarded-clear-gap-fail-closed` record directory).
Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second
interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor
pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/guarded-clear-gap-fail-closed/01-guarded-clear-fail-closed`. Keep the PR
a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits on
top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/guarded-clear-gap-fail-closed` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/guarded-clear-gap-fail-closed`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/guarded-clear-gap-fail-closed/01-guarded-clear-fail-closed` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md
```

### Must honor

- `R-A6JEC` (`direct_agent/CONTRACT.md`): Failed Guarded clear never updates saved model/effort overrides.
- `R-N0Z5E` (`direct_agent/CONTRACT.md`): Failed Guarded clear reports `Error` with the session already opened.
- `R-650Q4` (`direct_agent/CONTRACT.md`): Broken-stdin handling (`clear_undelivered`) stays unchanged.
- `R-ACCKR` (`direct_agent/CONTRACT.md`): Failed Guarded clear drops held prompts with a warning each, never silently.
- `R-QHC43` (`CONTRACT/direct-agents.md`): `/clear` atomic discard/checkpoint ordering stays intact.

### Must change

**`R-BWGME`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer on Q7
(`TRIAGE_OUTCOMES.md`)_:

- **Current detail (para 6, sentence 1):**
  `Output lost while a clear runs (R-2G0T3) ends it where it stood, unless the request the clear waits for had not yet been handed to the agent, whose answer the lost output cannot have held: before the agent named a conversation, the old one goes on, with a warning; after, the new one goes on with a warning that its model or effort may not be the old ones, unless Guarded was not yet confirmed and the new conversation is not already in an asking mode, or the agent reported it switched to a mode that does not ask, either of which fails the run (R-3CZP5).`
- **Proposed detail (para 6, sentence 1):**
  `Output lost while a clear runs (R-2G0T3) ends it where it stood, unless the request the clear waits for had not yet been handed to the agent, whose answer the lost output cannot have held: before the agent named a conversation, the old one goes on, with a warning; after, a Guarded launch fails the run unconditionally (R-3CZP5) and sends no held prompt, while a non-Guarded launch goes on with a warning that its model or effort may not be the old ones.`

**`R-3CZP5`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) — _confirmed with the maintainer on Q7
(`TRIAGE_OUTCOMES.md`)_:

- **Current detail (para 6, sentences 4–5):**
  `If lost output cuts a clear short before the reply arrives, R-BWGME applies. An asking mode reported at opening still counts unless a later report displaced it.`
- **Proposed detail (para 6, sentence 4):**
  `If lost output cuts a Guarded clear short after the new conversation opened, the run fails unconditionally (R-BWGME), even if an asking mode was reported before the gap.`
- **Current detail (para 9, sentence 3):**
  `So does a Guarded clear whose new conversation the agent reports switched to a mode that does not ask while its model or effort were being set, whether that setup ends or lost output cuts it short: no prompt held for it is sent.`
- **Proposed detail (para 9, sentence 3 -> two sentences):**
  `So does a Guarded clear whose new conversation the agent reports switched to a mode that does not ask while its model or effort were being set: no prompt held for it is sent. A Guarded clear whose setup after opening is cut short by lost output (whether during Guarded's switch or while carried model or effort are being set, even if an asking mode was reported before the gap) also fails the run with no held prompt sent, with an error stating that output was lost while Guarded setup was unconfirmed.`
- Plus `direct_agent/HISTORY.md` (`R-SMCM7`) and `enforced_by`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (strengthens Guarded `/clear` fail-closed safety; opened
  `direct_agent/CONTRACT.md`, `CONTRACT/direct-agents.md`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.

## Decisions

### 2026-12-22: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-22 (claim e9e77b).
>
> ### What this is about
>
> In a Guarded Antigravity (ACP) session, `/clear` opens a new conversation and puts it into a mode that asks before
> acting. If some of the agent's output is lost after the new conversation opens but before that setup finishes, Farhelm
> trusts the last mode the agent had reported and sends the prompts waiting for the new conversation. The lost output
> could have said that the switch was refused, or that the agent had left that mode, so a prompt could run without
> approvals in a session started as Guarded. This stays so until the fix lands. It is rare, and no real agent is known
> to have hit it. At triage you decided that the session should fail instead, as it already does when output is lost
> while it starts.
>
> ### Where it stands
>
> That is built, reviewed and pushed as a draft PR (#5964), and nothing about the behavior is open. With the change, the
> session shows this new error and takes no more prompts, and each waiting prompt is dropped with a warning. The user
> can go on with Replace, or with Restart where the session offers it, which the error does not mention:
>
>> Some of the agent's output was lost while the new conversation was set up, so Farhelm could not confirm that it is
>> Guarded. No prompts will be sent to it.
>
> Because that is new text for users, the plan has to pass the user-facing wording review before delivery. That review
> may only run on Gemini 4 Neon through the Antigravity command-line tool, and the tool is not signed in on the machine
> this executor runs on. Signing it in needs your account, and the review's rules forbid using another model instead. So
> this one check has not run.
>
> ### The question
>
> May this plan be delivered without the wording review, with you accepting the error text above as it is or giving
> different words? The first and third options below are exceptions to a required review, so they need your own answer.
>
> - **Accept the text, or reword it here (recommended).** It is two short sentences, quoted in full above, and this lets
>   the fix go ahead without the sign-in. The cost is that nobody checks them against the written wording rules unless
>   you do, and this plan becomes an exception to a required review.
> - **Keep the review, and sign the Antigravity tool in on the executor machines first.** The next executor then runs it
>   and delivers. This also helps later plans: any plan that adds or changes text in the app stops at the same point on
>   a machine without that sign-in. The cost is that this fix, for a rare case, waits for it.
> - **Allow another model for this one review.** The text still gets an independent check against the wording rules,
>   with no sign-in needed. The cost is an exception to the rule that no other model may do this review.
>
> If you accept the text, all that remains is to write the report and deliver the plan. If you give different words, the
> next executor first puts them in the PR and reruns the affected tests.

The maintainer's answer:

The landing monitor answered this on the maintainer's behalf (`plans/.agents/landing.md`, "Answering blocks").

None of the three options is needed. The required wording review has now run, on Gemini 4 Neon at high effort through
Antigravity, on a machine where that tool is signed in. It covered the whole of #5964 at commit `49f256fb`. So nothing
was waived and no other model was used.

It had two findings. Take both, in the plan's PR:

1. **The new error.** Use this text: "Some of the agent's output was lost while the new conversation was being set up,
   so Farhelm could not confirm that it is in guarded mode. No prompts will be sent." This says that the setup was still
   going on. The reviewer wrote "Guarded mode". Use lower case, as the app does elsewhere.
2. **The warning for each dropped prompt.** When `/clear` fails this way, it says "the agent's session failed to start",
   which is wrong for a session that was already running. When the failure happens during `/clear`, say "the new
   conversation could not be set up" instead. Failures while a session starts keep their text. If this turns out to need
   more than choosing between the two texts where the run fails, leave it out and say so in the report.

Then update and run the affected tests, check that no spec text quotes the old wording, and handle the spec review's
repeat rule as for any wording fix. The wording review doesn't need to run again for these two texts. If other
user-visible text changes, it does. In the report, say that the landing monitor ran the review, and what it found. Then
deliver.

If the maintainer later prefers other words, that is a follow-up, not a reason to stop the plan.
