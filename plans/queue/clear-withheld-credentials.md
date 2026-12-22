# Keep naming the agent whose old settings block a host

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended, inside a checkout of `scode/farhelm`.

**Runs after** `recipe-claude-legacy-credential-cleanup.md`.

## Goal

On sandbox and container hosts, older versions of Farhelm wrote settings into Claude's and Codex's own files. Farhelm
clears those once before it writes new launch credentials. If that clearing fails (the settings file is malformed, say),
the host shows a warning that names the agent, so the user knows which settings to repair. Farhelm then rewrites the
launch credentials file without that agent's entry. The plan this one runs after makes sure of that, whatever Farhelm
knew about the old file.

If that rewrite fails too, the host shows only the rewrite's failure. The user no longer learns which agent's old
settings need repair. That can happen today, and it becomes more likely once the rewrite runs on every pass while
clearing keeps failing.

After this work:

- When clearing an agent's old settings and rewriting the launch credentials file both fail in one pass, the host shows
  both problems: which agent's old settings couldn't be cleared, and that the file couldn't be written.
- Replacing a credential that such an agent uses reports both problems too.
- A pass that runs out of time still shows only the timeout, as today.
- What is written to the host, removed from it or recorded about it doesn't change.

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Always clear old agent credentials from a host.** When removing settings left by an older version fails, Farhelm
  > can skip the write that would have replaced the old credentials, so they stay on the host. Item 1.

  `recipe-claude-legacy-credential-cleanup.md` does the clearing. This plan does the rest and removes the entry.
- **The maintainer's decision** (2026-12-22, second planning page): narrow this plan to "the warning that names the
  agent when both the clearing and the rewrite fail".
- **Repository rules**: see `## Spec compliance`.
- **Planner's choice**: carry the cleanup warnings in the failed write's error, the way the GitHub step's error already
  carries earlier warnings.

Background: `lore/2026-12-22-structural-improvement-assessment.md`, item 1. That file is a dated record. Where it and
this file differ, this file wins.

## Out of scope

- When the launch credentials file is written or removed. The plan this one runs after decides that.
- Changing how Claude's or Codex's own settings files are cleaned, or what happens when a credential lookup fails.
- Keeping cleanup warnings when the whole delivery pass times out. Host details then show only the timeout, as for every
  other step, and the next connection retries.

## Implementation outline

Everything is in `crates/farhelm-helm/src/provisioning/credential_delivery.rs`.

`CredentialDelivery::apply_agent_environment` collects the cleanup warnings in a `DeliveryReport` that it returns on
success. When `sync_file` fails it returns only the write's `StepError`, and `apply` builds a `DeliveryError` with the
first-run setup warning and no cleanup warning.

Have `apply` own the `DeliveryReport` and pass it in as `&mut`. Put it in the `DeliveryError` with
`UnfinishedFrom::LaunchEnvironment`, as the GitHub step's error already does with its own value.
`DeliveryError::message` and `push_failure` then join the reasons without further change.

A comment at the error path should say why the report travels with the error: the user has to repair the named agent's
settings, and a failed write doesn't change that (R-5QXB1, R-RACCN).

## Expected complexity

The cleanup warnings carried through one step's error, one comment, one rule wording, one new test and one changed test
expectation. It extends the way the GitHub step's error already carries earlier warnings. New types, state, messages and
saved fields: none. Modules touched: `credential_delivery.rs`, its test file, the credentials CONTRACT and one
`enforced_by` list in `CONTRACT/environments-credentials.md`. The part most likely to grow is the test setup, and the
existing `Fixture` already has what it needs.

Signs that this has exceeded the plan: a new error type or a second path for warnings, a change to when the file is
written, a new stamp variant or record field, a change to `forget_before_send`, `retire_legacy_settings` or `sync_file`,
or any change to the supervisor.

## PRs

1. `plan/clear-withheld-credentials/01-keep-cleanup-warning`:
   `fix: name the agent when its host's credentials can't be written`.
   - The change above.
   - New test in `crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`, using `Fixture`:
     `a_failed_launch_write_keeps_the_cleanup_warning`. Use `Fixture::new(true)`: with a Codex endpoint, the pass writes
     the file instead of removing it. Leave Claude's settings file unparsable under an `Absent` stamp, with Codex's
     launch stamp settled and `claude_environment` `None`, and fail `wrote-agent-credentials`. Connect. Expect host
     details to show both the Claude cleanup warning and the write's failure, and Claude's settings stamp and both
     launch stamps to be unchanged. Replace the token Claude uses: the reported failure carries both too. This fails
     without the change.
   - One existing test changes: `backend_failures_leave_saved_values_and_safe_warnings`, its `create-directories` case
     only. There Codex's cleanup and the launch write fail in the same pass, and the test pins today's loss of the
     cleanup warning. The replacement's reason becomes "Codex recipe credential cleanup is pending (could not prepare
     the agent settings folder — <diagnostic>). could not prepare the folder for launch credentials — <diagnostic>". The
     host warning is the first-run setup warning followed by that same text. Every other case and assertion stays.
   - Every other test in that file passes unedited, including those the plan this one runs after added.
   - Spec edits, as `### Must change` gives them.
   - Changelog fragment `releasing/changelog.d/keep-cleanup-warning.md`, `kind: fixed`: when Farhelm can neither clear
     an agent's old settings on a sandbox or container host nor write the new launch credentials there, Host details now
     also says which agent's settings need repair, where before it showed only the failed write.
   - Removes the TODO entry.

## Validation

Run through the recorder, as `.agents/test-evidence.md` describes:

- `cargo nextest run -p farhelm-helm --lib -E 'test(credential_delivery)'`
- `cargo fmt --check`, and clippy for `farhelm-helm` as `.agents/validation.md` gives it
- `python3 -B scripts/spec-for check` and `python3 releasing/check-changelog.py format`

Don't run e2e, GUI, installer or provisioning container tests. Nothing here reaches them. Never touch the machine's own
Farhelm install.

## How to run this goal

- **Checkout.** Confirm that the nearest checkout is one of `scode/farhelm`. If not, stop and write nothing. Paths here
  are relative to its root.
- **Resuming.** Your working log is the record `plan/clear-withheld-credentials`: find its `log.md` with
  `cargo xtask records path plan/clear-withheld-credentials` once you hold the claim. If it exists, read it, check it
  against the open PRs and resume. Follow the `agent-resumeable` skill with that file.
- **Setup, blocking and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Do the work at your own model and effort. Don't send any of it to a weaker model or a lower
  effort, and don't load `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is active, stop it. Sub-agents
  at your own model and effort are fine where they save time. The sub-agents in `plans/AGENTS.md`, "Sub-agents this file
  requires" are exempt from this rule, the spec-compliance review among them.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin`, or on this plan's own open PRs when resuming,
  never on another plan's. PRs stay drafts, and you never merge. Reshape a PR that needs correcting instead of adding a
  correction on top.
- **Review gate.** Before finishing a PR, have it reviewed by an Opus agent at high reasoning effort, in a fresh
  context, with this charter: review the PR's changes for correctness (bugs, unhandled cases, broken invariants, wrong
  behavior against this goal's acceptance criteria), design (whether the shape fits the codebase and the goal, and
  whether a simpler one would) and idiomatic code; report findings to a named file, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix; edit nothing and touch no version control. Give it the
  checkout root, the commit range, this file and the findings path. For test changes also give it
  `.agents/test-authoring.md` verbatim. Launch it natively or with the `scode-harness-shellout` skill. Address the
  findings before moving on.
- **Complexity gate.** `## Expected complexity` says what this work should take. When finishing it appears to need
  significant complexity beyond that, stop building that part and block for the maintainer's assessment. Judge by kind,
  never by line count: a new mechanism or persistent state, a new protocol or saved-format change, a compatibility
  layer, a second copy of something that exists, a rule that every caller now has to remember, a change spreading into
  modules the outline doesn't name, or repeated review findings on the same part. More code of the expected kind isn't a
  reason to block, and neither is a small helper. Before blocking, have a fresh-context sub-agent at your own model
  check that the need is real and that no existing facility or simpler design would do; if one would, use it and log a
  DECISION. The block says what the plan expected, what turned out to be needed and why, the simplest way to do it, what
  a smaller version would leave out, and your recommendation. Finish independent parts first. **This block needs the
  maintainer's own authorization** (`AGENTS.md`, "Unattended runs"). Say so in its first line. The landing monitor must
  leave it for the maintainer (`plans/.agents/landing.md`, "Answering blocks").
- **Resource watchdog.** Before the first delegation or build, start the `scode-build-goal` skill's `scripts/watchdog`
  as that skill's "Resource watchdog" section describes. Put its status file at
  `farhelm-plan-clear-withheld-credentials-watchdog.json` in the parent directory of the checkout. Run its `check`
  before each heavy launch, act on shortages, and stop it at the end.
- **Decisions.** Log each consequential choice in the working log as DECISION, with the alternatives.
- **No questions.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide
  and log a fork that stays within this goal. When something needs a decision only the maintainer can make (a wider
  scope, a weaker guarantee, a rule change not listed below), block as `plans/.agents/executing.md` describes. Things
  worth knowing and possible follow-ups go in the report.
- **Conventions.** Commit messages, changelog fragments, code rules and documentation follow `AGENTS.md`. Don't edit
  user docs pages. Leave a pointer in `website/docs-notes.d/` only for something a docs writer could miss.

## Done

Every PR above exists as a draft, has passed its review gate, and together they meet the acceptance criteria. The latest
`## Decisions` entry, if any, is satisfied. Delivering the report is your closing step, not part of the goal.

## Spec compliance

Checked again during execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). Follow-ups to a
review go by `.agents/spec-compliance-review.md`, "Repeating a review". A rule change that isn't listed here and needs
the maintainer is a block.

### Must honor

- R-5QXB1, R-RACCN: the warning names the agent, also when the launch write fails in the same pass.
- R-0FYHC: each file's stamp is committed before the next step. Sandbox and container hosts keep their earlier stamps
  until a write succeeds, so a failed write changes neither launch stamp. Settings stamps committed before it stay
  committed (R-RW2DS).
- R-NKVFJ, R-JGYNP: when a credential lookup fails, the file, both launch stamps and both agents' settings stay as they
  are, and GitHub still proceeds.
- R-VRQS8: after an upgrade, the refresh removes the old Claude token from the launch credentials file.
- R-VFXDK: after Take over, the pass writes or removes the file whatever the record said.
- R-T15QW: which saves report a cleanup failure or an earlier failure that kept their slot from running.
- R-JP9V3: retries happen only at the next connection or credential replacement, with no timer.
- R-QK8V7: a failed Claude first-run setup still warns, also beside a failed launch write.
- R-JS8RW: settings failures never quote file content or secret values.

Routing:
`python3 -B scripts/spec-for crates/farhelm-helm/src/provisioning/credential_delivery.rs crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs`,
and the same script with `--part environments-credentials`.

### Must change

- R-5QXB1, `crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 1. This needs no maintainer decision. The rewrite with
  unknown contents is already required by R-VRQS8 (after an upgrade) and R-VFXDK (after Take over), and was approved
  with the first planning page and the triage outcome `trailing-claude-legacy-cleanup-skips-agent-credentials.md`.
  Naming the agent when the write also fails is the maintainer's decision on the second page. "Unless that write fails"
  and the timeout exception record what happens today (R-T15QW) and weaken no guarantee. The plan this one runs after
  builds the rewriting without editing this rule, so the current text below is still the one to replace.
  - Current summary: "A failed legacy cleanup keeps its stamp for retry and withholds that agent's entry; the other
    agent and GitHub still proceed, and the warning names the agent."
  - New summary: "A failed legacy cleanup keeps its stamp for retry and withholds that agent's entry, rewriting or
    removing the launch credentials file even when its contents are unknown; the other agent and GitHub still proceed
    unless that write fails. The warning names the agent even then, except that a pass that times out reports only the
    timeout."
  - The detail text doesn't change. Add `a_failed_launch_write_keeps_the_cleanup_warning` to `enforced_by`, and the two
    regression tests that `recipe-claude-legacy-credential-cleanup.md` added: the one where Claude's cleanup fails with
    Codex already settled, and the one where both cleanups fail after Take over. Use the names they landed with, and
    skip any that is there already.
- R-RACCN, same file, PR 1. The text doesn't change. Add `a_failed_launch_write_keeps_the_cleanup_warning` to
  `enforced_by`.
- R-VRQS8, `CONTRACT/environments-credentials.md`, PR 1. The text doesn't change. Add the landed test where Claude's
  cleanup fails with Codex already settled to `enforced_by`, unless it is there already.

### Concern checklist

- Does an older or newer component see something different? No. The file and record formats are unchanged.
- Does it change what survives a restart, or what a running session needs? No.
- Installer, updater, Mac bundle or release site? No.
- The CLI agents are taught, or what an agent sees in its terminal? No.
- An outbound connection, credential flow, trust decision or destructive action? No. Only what is reported about a
  failed credential delivery changes, and the report still carries no secret value (R-JS8RW). Opened the credentials
  CONTRACT and INTERNALS, and `CONTRACT/environments-credentials.md`.
- A per-harness or per-provider branch outside the named places? No.

## Release note

No release note needed.
