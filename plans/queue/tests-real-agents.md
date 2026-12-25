# Tests: real agents

The opt-in checks that run the installed agents stop passing, failing or typing into the wrong screen for reasons of
their own. Nothing changes in the app. A release is checked against the current agents more reliably, and one
specification rule stops naming a test that proves nothing.

"Drift checks" below means the ignored Rust tests under `crates/farhelm/tests/e2e/real_agent_capture/drift/`, started by
`scripts/run-harness-drift.py`. A drift check ends in PASSED, COULD NOT RUN or FAILED.

## Goal

- The Grok base check fails when the version check Farhelm runs before a Restart would refuse the installed Grok Build.
- The two Codex checks that use a private folder use it even when the login shell's startup files export `CODEX_HOME`.
- When Antigravity (Farhelm) does not become ready, the check says which step was reached and keeps the reason, instead
  of a bare "timed out".
- The Antigravity (Farhelm) check asks for the mode menu Farhelm reads, and no longer for the deprecated one it ignores.
- A login or usage refusal that comes after a successful turn of the same case is FAILED, never COULD NOT RUN.
- While Codex asks about a retiring model, or Claude asks whether to accept running without permission checks, no check
  types anything. Before the case's first successful turn it reports COULD NOT RUN and names the question.
- The four checks that press Stop right after a reply first wait until the agent is at rest. OpenCode's base check,
  which stops a running command on purpose, stays as it is.
- The permission check says "confirmed" only for a mode the agent itself showed. For Goose it also proves that the
  running process received the chosen mode.
- An approval mode Farhelm offers for an agent in the `permission_modes` category fails an ordinary test when it has no
  live check, unless it is the agent's default.
- The check that Codex honors "trust this folder" runs in a new git project.
- Opening Codex's model menu sends Enter once, so an unrecognized menu is never answered.
- R-Z7D9B names only tests that run Farhelm's launch code, and the helper that expected OMP's wrong default is gone.

## Outcomes

No entry states a size gate. Line counts in the entries are estimates.

- `codex-retirement-notice-read-as-composer.md` (`fix code`), PR 1. The shared readiness step returns COULD NOT RUN
  while a known vendor question is up before the first turn, and `model_selection` uses it. The Claude question below
  fits the same step. About 50 lines.
- `claude-bypass-question-typed-into.md` (`fix code`), PR 1. Recognize the question in the shared readiness step and
  report COULD NOT RUN, together with the previous one. About 20 lines.
- `trailing-drift-codex-home-login-shell-escape.md` (`fix code`), PR 2. Pass the private folder through the wrapper too,
  as for Grok, in both cases, and drop the caveat from the docs. About 35 lines.
- `codex-trust-drift-outside-git.md` (`fix code`), PR 2. Run the trusted launch in a new git project, as the other
  checks do. Correct the comment in `screen_status.rs` if it is wrong. About 15 lines.
- `codex-status-drift-answers-model-menu.md` (`fix code`), PR 2. Open the menu with the single-press helper. About 5
  lines.
- `drift-refusal-after-turn-could-not-run.md` (`fix code`), PR 3. Pass true throughout the Codex probe, and pass whether
  the hooks-on half completed a turn into the hooks-off half. About 30 lines.
- `drift-stops-agent-mid-turn.md` (`fix code`), PR 4. Call the existing wait before Stop in the four files. About 20
  lines.
- `goose-permission-drift-unverified.md` (`fix code`), PR 5. Smallest: check the assignment in the running process, and
  stop calling the mode confirmed when the agent itself showed nothing. Better, if Goose shows its mode: require that
  text. This plan does the smallest. About 30 lines.
- `new-permission-mode-guard-test-gap.md` (`fix code`), PR 5. For every offered mode, require a listed case unless it is
  the agent's default mode. About 12 lines.
- `trailing-acp-drift-outer-timeout-preempts-inner.md` (`fix code`), PR 6. Compute one deadline at entry and pass the
  time that remains to each inner wait, instead of the outer timeout. About 20 lines.
- `trailing-acp-drift-test-requires-deprecated-modes.md` (`fix code`), PR 6. Require a `configOptions` entry with ID
  `mode` that has options, and drop the check of the old field. Adjust the message and the sentence about modes in
  `docs/harness-drift-tests.md` if needed. About 20 lines.
- `trailing-grok-drift-wrapper-bypasses-version-gate.md` (`fix code`), PR 7. In Grok's base case, run Farhelm's own
  version check against the installed program through a small test seam. The alternative, making the runner's probe as
  strict as the product's, is not taken. About 45 lines.
- `omp-permission-test-checks-helper.md` (`fix spec+code`; R-Z7D9B), PR 8. Drop the citation, and correct the helper's
  default and Guarded cases or remove its unused OMP parts with the self-test. This plan removes them. The larger
  alternative, launching a fake OMP per mode, is not taken. About 25 lines. The rule states the behavior.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

**The maintainer's, of 2026-12-24:**

- For faults in the maintainer's own tools: "Fix what gives a wrong result, touches your own settings or gets stuck,
  drop the rest". This settles all findings here except the next two.
- For tests that can't catch what they claim to: "Fix the ones with an obvious repair that guard real behavior, drop the
  rest". This settles `new-permission-mode-guard-test-gap.md` and `omp-permission-test-checks-helper.md`.
- "May the live checks run against your installed agents to prove these changes?" Answer: "Not in this plan; I ask for a
  run later". The PRs say which parts are unproven. The next live run the maintainer requests checks them, and a fault
  found then is fixed separately.

**The planner's:**

- The executor never starts a drift check or an installed agent, `--no-upgrade` and `--upgrade-only` included. Such a
  run spends vendor turns or changes installed programs, and `docs/harness-drift-tests.md` keeps it opt-in. `--list`
  starts no agent and is allowed.
- PR 1 holds one fix a little over the 40-line guide, because both entries say to settle the two questions together.
- A vendor question after a successful turn is FAILED. COULD NOT RUN is reserved for the time before one.
- `model_selection` keeps failing when Codex's notice names another model than the one launched. Otherwise a launch
  whose model Farhelm failed to pass would be excused as a missing prerequisite.
- Grok's check uses the product's code instead of a stricter copy in the runner. A copy would have to follow every later
  change of the product's check, `restart-finds-the-conversation` among them.
- OMP's helper parts are removed rather than corrected. No test launches OMP through them, and the two compiler tests
  R-Z7D9B keeps already check the real words.
- `launch_env` keeps carrying the private Codex folder beside the wrapper. The outcome says "through the wrapper too",
  and keeping it costs no code.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-Z7D9B.

## Implementation outline

Except where a PR names an ordinary test, only a drift run can show that a changed live step works against the installed
agents. Each PR description says which part is unproven. The new code still has to compile and pass
`cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'`, which starts no vendor program.

### PR 1: vendor questions in the readiness step

In `drift/mod.rs`, add a function beside `trust_prompt` that names a known vendor question in the lowercased screen text
or returns `None`. Like `trust_prompt` and `auth_block` it looks only at text, not at the agent (R-48XTJ):

- Codex: "try new model", "use existing model" and "enter/esc confirm" together, as in the notice text the
  `model_selection` unit test already holds.
- Claude: "yes, i accept" together with "bypass permissions mode". The finding records both strings in 2.1.357.

`Terminal::ready` asks it after `check` and before the trust and composer cues. With `turned` false the result is COULD
NOT RUN with the question's name; with `turned` true it is an error with diagnostics. Nothing is typed. Remove "use
existing model" and its comment from Codex's composer cues.

In `drift/model_selection.rs`, remove `startup_interruption`. Keep the part of `codex_retirement_prompt` that reads the
model from the "retires on" line, and use it when `ready` stops at the notice: another model than the launched one is
FAILED.

In `docs/harness-drift-tests.md`, "Reading the result" names Claude's question beside Codex's.

**Tests:** the new function on the notice text, on the Claude strings, and on an ordinary Claude footer with "bypass
permissions on", which must not match; Codex's composer cues no longer match the notice; the model comparison keeps its
test.

**Uncertain:** whether Claude shows the question for this launch, how it lays it out, and whether its banner can be
drawn first. If the banner came first, `ready` could still return early.

### PR 2: Codex's private folder, trust and model menu

- Restore a small helper in `drift/mod.rs` that turns `codex_home_entry` into the words `env` and `CODEX_HOME=<path>`,
  quoted as one raw shell word. Set it as `wrapper_prefix` in `codex_command_tree_probe` (`base.rs`) and for
  `UntrustedLaunch::CodexPrivateHome` (`screen_status.rs`). Farhelm's question for Codex's folder runs behind the same
  prefix, so the profile lands there too (R-T7RS3, R-ERPMS). `codex_probe_selection` stays as it is; the caller adds the
  prefix. The negative control already names the folder in its own command. `credential_delivery` skips startup files
  and needs no change.
- `check_launch` in `workspace_trust.rs`: run the trusted Codex launch in a new `git_init` directory through
  `env.in_work`, and use that path as the key in `check_codex_trust_profile`. Select it by
  `TrustEvidence::CodexProfile`, which is already exhaustive. The untrusted launch and the other agents keep the plain
  directory.
- The comment in `screen_status.rs` says that Codex asks only about a git repository. The saved 0.159.0 screen
  (`crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0/waiting-trust.txt`) shows the question in a plain
  folder. Say only that Codex gets a new git project, as in its other checks, and drop the claim about when it asks.
- `command_overlay` calls `submit_once`. It serves Claude's menu too, also after a finished turn, so both change.
- Docs: remove "unless your shell startup files export `CODEX_HOME`; see below" from the Codex base paragraph. In "Hook
  setup in a private copy", say that `base` and `screen_status` give the private folder both in the launch environment
  and in an `env` wrapper that applies after the startup files, and that `credential_delivery` gives it in the launch
  environment alone because its shell skips those files. Remove the sentence that an exported `CODEX_HOME` wins. The
  `workspace_trust` paragraph names the git project. Update every comment that describes the old choice: the docstrings
  of `codex_home_launch_env`, `codex_home_entry`, `codex_command_tree_probe`, `guarded_profile`, `submit_once` and
  `the_private_codex_home_reaches_codex_as_one_exact_word`; the comment in the `CodexPrivateHome` arm of
  `check_untrusted`, which says "not a wrapper prefix"; and the one on `serving_supervisor` in `real_agent_capture.rs`,
  which tells a case to set the folder in `launch_env` alone.

**Tests:** extend `the_private_codex_home_reaches_codex_as_one_exact_word`: the prefix splits into exactly `env` and the
entry, with a space and `$` in the path, and a path that is not UTF-8 is refused (R-039HR).

### PR 3: refusals after a turn

- `codex_command_tree_probe` starts only after `base_session` succeeded. Pass `true` in both `Terminal::attach` calls,
  in `codex_probe_ready` and in `probe_shell_tree`.
- `disabled` in `capture_timing_hooks.rs` already receives the conversation captured with hooks on. Use its presence as
  `turned` in `attach`, `ready`, the first `early_capture`, `submit` (a new argument; `enabled` passes `false`) and
  `wait_for_disabled_reply`. When the hooks-on half failed, the case is FAILED whatever this half says, so a turn that
  completed there without a capture needs no second flag.

**Tests:** none. These are single arguments inside live steps, and a stand-in agent for them would be new machinery.

### PR 4: Stop after the turn

- Call `wait_until_settled` before Stop: in `rotate_session`'s loop right before `restart_and_recall`, with the
  rotation's own `busy` markers (`conversation_rotation.rs`); in `seed_capture` and `check_without_capture`
  (`named_conversation.rs`); in `check_fresh` before it drops the terminal (`initial_prompt.rs`); and in
  `check_custom_restart` (`permission_modes.rs`). All but the rotation pass no markers, as `check_tracked_restart` does.
- Each added wait can take 180 seconds, so recount the limits in `scripts/run-harness-drift.py` and its comments:

  | Case                                              | Sum now | Sum then | Limit now      | Limit then       |
  | ------------------------------------------------- | ------- | -------- | -------------- | ---------------- |
  | `conversation_rotation` (Claude is the longest)   | 1320    | 1500     | 1500           | 1680             |
  | `conversation_rotation` Codex, Muse               | 1960    | 2320     | 2160           | 2580             |
  | `conversation_rotation` Pi, OMP                   | 2850    | 3390     | 3120           | 3720             |
  | `named_conversation` (Goose, two seeds)           | 1280    | 1640     | 1440           | 1800             |
  | `initial_prompt`                                  | 900     | 1080     | 1000 (default) | 1200 (new entry) |
  | `permission_modes` Antigravity (two Custom modes) | 1000    | 1360     | 1140           | 1500             |

  The other `permission_modes` cases reach about 890 and keep the default. Remove `initial_prompt` from the default's
  comment. Update the same numbers in `docs/harness-drift-tests.md`: Antigravity 1500, `initial_prompt` in the list, and
  the range 1080 to 3720.

**Tests:** `python3 -B scripts/test-run-harness-drift.py`. It checks how limits are chosen, not the sums. No ordinary
test covers the added waits, for the reason given in PR 3.

### PR 5: what the permission check claims

- In `check_mode`, after `ready`, look up each of the mode's words that is an assignment (`NAME=value`, not an option)
  in the running process with `check_child_words(…, "environ", …)`. Today that is Goose's `GOOSE_MODE` (R-K1R78).
- `execute` prints "permission mode confirmed" only where `footer_reading` returns a reading. Otherwise it says that the
  mode was passed and that the agent showed nothing about it. The verdict stays PASSED.
- Correct the docstring of `Mode` and the module docs. The `permission_modes` paragraph in the docs says which modes
  have evidence from the agent's screen, that Goose's assignment is read from its process, and that the rest shows only
  that the agent accepted the launch.
- `permission_modes_cover_agents_with_permission_choices` walks `LaunchPermission::ALL`. Every mode the agent offers
  (`offers_permission`) must be listed unless it equals `omitted_permission()`. Today the unlisted ones are exactly the
  defaults: Guarded for Codex, OMP and Antigravity, YOLO for Goose. The closing `assert_eq!` about Custom is then
  redundant and goes.

**Tests:** the guard test itself. Check once by hand that removing a listed mode makes it fail.

**Uncertain:** whether Goose shows its mode. If a later run shows that it does, requiring that text is a follow-up.

### PR 6: Antigravity (Farhelm)

- `attach` in `acp_base.rs`: compute one deadline from `START_LIMIT` and drop the outer `tokio::time::timeout`. Give
  `try_connect` the smaller of `LOOKUP_LIMIT` and the time left, and `try_attach_once_served` and `try_until` the time
  left. Their own errors name the stage, and `try_until`'s keeps going through `failure`, which recognizes a login or
  usage refusal. When no time is left at the top of the loop, return an error saying that the attachment kept being
  replaced, instead of letting `try_connect` fail after zero seconds. The total stays 90 seconds, so the limits of the
  two categories do not change.
- `Wire::record`: replace the check of `modes.availableModes` and of any `configOptions` with one for an entry whose
  `id` is `mode` and whose `options` hold at least one choice with a value, directly or inside a group. That is what
  Farhelm reads (R-3CZP5). `opened` says "session/new lacks a configOptions entry `mode` with options". The `acp_base`
  line in the docs says "its mode option" instead of "modes and configuration options".

**Tests:** beside `only_a_matching_reply_can_finish_a_prompt`, feed `Wire` a `session/new` reply with a usable `mode`
entry and no `modes` (accepted), with only the deprecated `modes`, with other options only, and with a `mode` entry that
is empty or holds only an empty group (all refused). A grouped choice is accepted. The deadline has no ordinary test: it
needs an agent that hangs through a 90-second constant.

### PR 7: Farhelm's own Grok version check

- Add a `cfg(any(test, feature = "test-seams"))` method on `Supervisor` in `service/core/host_launch.rs`, beside
  `check_restart_version`, that runs that function for a given launch and directory and returns its message on refusal.
  It returns an error when the check does not apply to the launch, so it cannot pass without checking.
- In `base_session`, when `harness.requires_unified_version_check()`, compile the same selection without the drift
  wrapper through `farhelm_helm::compile_agent_launch` and call the seam before the session starts. A refusal is FAILED
  with Farhelm's message. A missing or 1.x Grok never gets here from the runner, which reports COULD NOT RUN first.
- It only runs `grok --version`, as the runner already does, so Grok's real folder needs no mirror.

The seam runs only the check made before a Restart, not the one made in the session's terminal; the PR description says
so. Add to the docs' Grok paragraph that `base` fails when Farhelm would refuse the installed Grok Build.

**Tests:** one end-to-end test beside the others that use `fake_harness` and `FakeHarness::login_shell_seams` in
`structured_launches.rs`, whose stand-in `grok` already answers `--version`. The seam accepts that answer, refuses after
the stand-in is rewritten to print a 1.x version, and returns an error for a wrapped launch. The version rules
themselves are already tested in `launch.rs` (R-XQKAZ).

### PR 8: OMP's stand-in in the end-to-end tests

- `CONTRACT/harness-omp.md`: remove the third test from R-Z7D9B's `enforced_by`.
- `crates/farhelm/tests/e2e/structured_launches.rs`: remove `omp_approval_mode_witness_rejects_wrong_shapes`, the two
  `if … == LaunchHarness::Omp` blocks about the approval mode, the one about `--provider`, and OMP's own arms in
  `invocation_with_script` and `assert_forwarded`. OMP joins the arms that already say the fixture does not cover a
  launch type, so the matches stay exhaustive. `fake_agent_launch`'s shared `--resume` arm is correct and stays.
- In `crates/farhelm-helm/src/launches.rs`, the comment in `omp_vocabulary_is_closed_and_model_optional` says OMP offers
  nothing beyond Approve and YOLO. Correct it to "OMP offers no smart approve or chat mode", as the rule and the code
  have it.

**Tests:** none new. `python3 -B scripts/spec-for check` confirms that the remaining citations resolve.

## PR stack

| # | Bookmark name              | Findings                                                                                                                 | Rough size         | Rule files                |
| - | -------------------------- | ------------------------------------------------------------------------------------------------------------------------ | ------------------ | ------------------------- |
| 1 | `01-vendor-questions`      | `codex-retirement-notice-read-as-composer`, `claude-bypass-question-typed-into`                                          | 70                 | none                      |
| 2 | `02-codex-cases`           | `trailing-drift-codex-home-login-shell-escape`, `codex-trust-drift-outside-git`, `codex-status-drift-answers-model-menu` | 55                 | none                      |
| 3 | `03-refusals-after-a-turn` | `drift-refusal-after-turn-could-not-run`                                                                                 | 30                 | none                      |
| 4 | `04-stop-after-the-turn`   | `drift-stops-agent-mid-turn`                                                                                             | 50                 | none                      |
| 5 | `05-permission-evidence`   | `goose-permission-drift-unverified`, `new-permission-mode-guard-test-gap`                                                | 45                 | none                      |
| 6 | `06-antigravity-protocol`  | `trailing-acp-drift-outer-timeout-preempts-inner`, `trailing-acp-drift-test-requires-deprecated-modes`                   | 45                 | none                      |
| 7 | `07-grok-version-check`    | `trailing-grok-drift-wrapper-bypasses-version-gate`                                                                      | 50                 | none                      |
| 8 | `08-omp-citation`          | `omp-permission-test-checks-helper`                                                                                      | 25, mostly removed | `CONTRACT/harness-omp.md` |

All are `test:` PRs without a changelog fragment.

## Dependencies

None.

Shared text only, in either order:

- `restart-finds-the-conversation` changes how Farhelm's Grok check reads slow shells and what it says. PR 7 calls
  `check_restart_version` and passes its message on, whatever it is. That plan also edits `subagent_rejection.rs`, which
  this one leaves alone.
- `require-systemd-linux` checks `docs/harness-drift-tests.md` and the supervisor in `base.rs` for assumptions about
  hosts without a systemd user manager.
- `tests-restart-and-launch` edits other parts of `crates/farhelm/tests/e2e/structured_launches.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-real-agents`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-real-agents`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-real-agents/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-tests-real-agents-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-J8PDG: no drift check writes persistent hook files into the real vendor folders, and a case on the real Codex folder
  Deletes every session it creates. PR 2 narrows what reaches that folder.
- R-TX2BM, R-7241Y, R-HR0F4: Grok's and Antigravity's checks keep their private mirror. PR 7 starts no session.
- R-48XTJ: per-agent choices stay in exhaustive matches or methods. Vendor questions are recognized by text.
- R-039HR: a private folder whose path is not UTF-8 is refused.
- R-T7RS3, R-ERPMS, R-A2100, R-NQHRB, R-JNRYZ, R-R2YMX: Codex is asked for its folder behind the launch's own wrapper,
  and the profile is written where it answers. Bash interprets the prefix, so the entry is one quoted raw word.
- R-RA9ED, R-07Q6M, R-ZW5KV: the Codex probe and its control still differ only by `--no-daemon`.
- R-ZED3J, R-46AQ9, R-B4ZCE: Codex's trust stays in the per-session profile and names the session's own directory. The
  user's `config.toml` is not written.
- R-4W7XQ, R-53A55, R-BFYED, R-K1R78: Guarded is the default wherever it is offered, and Goose's default is YOLO. PR 5's
  test reads the default from `omitted_permission()` and keeps no list of its own.
- R-MH24P, R-ANTM3: an omitted permission is filled in, so the Codex probe stays Guarded with exactly Guarded's three
  profile settings.
- R-50PZM, R-QJB3P, R-RRFDG: Guarded's words come only from `guarded_flags()`, and no claim is made for Custom flags or
  a mode without evidence.
- R-3CZP5, R-X38P6, R-K9N6P: Antigravity (Farhelm)'s modes come only from the `configOptions` entry with ID `mode`.
- R-XQKAZ, R-1HHAJ, R-SJG9F: the version check applies only to an unwrapped Grok Build launch, no wrapper is run to find
  a version, and Grok's launch stays as it is.
- R-Z7D9B: OMP's modes, words, default and refusals stay as stated.
- PR 7's seam exists only under `cfg(any(test, feature = "test-seams"))`, as the existing seams do. No rule covers seams
  in general, so its docs cite none.
- No test changes its own process environment (the repository's test rules).

### Must change

- R-Z7D9B, `CONTRACT/harness-omp.md`, PR 8. Follows from the outcome ("Drop the citation … The rule states the
  behavior."). The summary and the prose do not change; no mode, default or approval behavior does.

  Current summary, which stays:

  > - R-Z7D9B: OMP offers seven thinking levels without `auto` and the modes yolo, guarded (preselected,
  >   `--approval-mode write`) and approve; smart approve and chat are refused.

  Current detail:

  > ### R-Z7D9B: OMP thinking and modes
  >
  > OMP requests `off`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max` thinking through `--thinking <effort>`;
  > OMP's own `auto` level is not offered. The modes compile to `--approval-mode`: `yolo` to `yolo`, `guarded`
  > (preselected; workspace edits are approved automatically and other actions ask) to `write`, and `approve` to
  > `always-ask`.
  >
  > enforced_by: test:crates/farhelm-helm/src/launches.rs::omp_vocabulary_is_closed_and_model_optional,
  > test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode,
  > test:crates/farhelm/tests/e2e/structured_launches.rs::omp_approval_mode_witness_rejects_wrong_shapes

  Proposed detail:

  > ### R-Z7D9B: OMP thinking and modes
  >
  > OMP requests `off`, `minimal`, `low`, `medium`, `high`, `xhigh` or `max` thinking through `--thinking <effort>`;
  > OMP's own `auto` level is not offered. The modes compile to `--approval-mode`: `yolo` to `yolo`, `guarded`
  > (preselected; workspace edits are approved automatically and other actions ask) to `write`, and `approve` to
  > `always-ask`.
  >
  > enforced_by: test:crates/farhelm-helm/src/launches.rs::omp_vocabulary_is_closed_and_model_optional,
  > test:crates/farhelm-helm/src/launches.rs::omp_compiles_its_native_openrouter_contract_with_an_explicit_approval_mode

### Concerns

- R-3BX7G (supervisor wire): no. No message, stream or stored launch changes.
- R-6D400 (terminal and agent host wire): no. The hosts are only read.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. No schema, file format or default changes.
- R-QMPWJ (running sessions): no. Only sessions the tests create are involved.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart or what a running session needs: no.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: no in the product. In the checks, a
  trust choice is made for a new temporary folder as before, and fewer keys reach vendor questions.
- A per-agent branch outside the named places: no.
- Contracts of changed public items: no contract changes for PR 7's seam, which shipped builds do not contain.

## Release note

No release note needed.
