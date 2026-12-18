# Skip Codex home probe for custom command launches

This goal runs unattended in the checkout the executing session runs in. Every project path below is relative to that
checkout's root.

## Checkout

Confirm first that the nearest Git worktree (`.git` file or directory) or jj workspace containing the session's working
directory belongs to `scode/farhelm` on GitHub (any remote matching host, owner, and name, SSH or HTTPS, with or without
`.git`). Do not walk up to an enclosing checkout if the nearest one fails. If it does not match, stop before the resume
protocol, write nothing (including no log), and tell the user to start the goal from a checkout of `scode/farhelm`.

## Resume protocol

Right after confirming the checkout, follow `plans/.agents/executing.md`, "Executing one plan", and
`plans/.agents/outside-files.md`, "Files outside the repository", to open the plan's working log in the
`plan/codex-profile-custom-commands` record (`cargo xtask records path plan/codex-profile-custom-commands`, file
`log.md`). Invoke the `agent-resumeable` skill anchored at that `log.md`. If `log.md` already exists, read all of it and
resume where the previous holder left off after cross-checking against VCS state and GitHub PRs; if it does not exist,
treat this as a fresh start.

## Execution mode

This goal uses explicit **no-workhorse mode**. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point;
if `scode-galaxy-brain` is already active, stop it immediately.

Sub-agents at your own model and effort are allowed and worth considering when they finish work sooner without costing
quality, at your judgment. If concurrent agents might conflict, run them in separate worktrees or jj workspaces and
merge the results back while keeping ownership of the `jjstack` stack and every PR. Any sub-agent whose model is not
available as a native sub-agent type, including reviewers, is launched through `$scode-harness-shellout`.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked
questions and reports, the spec-compliance review, and the user-facing text review) are exempt from any delegation
restriction and are not routed through galaxy-brain. The per-PR review gate below keeps the exact model and effort
demanded, and scope reassessment runs at your own model and effort.

## Resource watchdog

Right after the resume protocol and before your first delegation, start the `scode-build-goal` skill's
`scripts/watchdog` (located next to that skill's `SKILL.md`, resolved via `realpath` at runtime). Follow
`scode-build-goal`, "Resource watchdog", for verification, monitoring, alert handling, fallback, and shutdown.

Keep the watchdog status file at `farhelm-plan-codex-profile-custom-commands-watchdog.json` in the parent directory of
the executing checkout — never inside the `plan/codex-profile-custom-commands` record directory. Watch the checkout
root, the user's home directory, the system temporary directory, the parent directory holding the status file, your own
scratch directory, and any additional filesystem hosting a worktree or build directory you create. Use a 60-second
sampling interval and the script's default alert levels.

## Goal

Stop running the `codex app-server --listen stdio://` home probe for custom command launches declared as Codex
(`ShellSource::Command`), so they reuse the shim's existing unprobed path (`resolve_profile_path`: login shell's
`$CODEX_HOME`, or `$HOME/.codex` when unset or empty) and no longer fail when plain `codex` is absent from `PATH` (for
example `/opt/codex/bin/codex {farhelm_args}` or `npx @openai/codex {farhelm_args}`). Keep structured Codex launches
(`ShellSource::Agent`, unwrapped and wrapped) probing their own program and failing visibly when unanswered.

Note: `Supervisor::prepare_launch` sets `selection = None` for `ShellSource::Command`, so a custom command's profile
carries only conversation hooks and any optional custom API endpoint (`codex_endpoint`), never Guarded approval/sandbox
settings, effort, or workspace trust.

### Acceptance criteria

1. In `crates/farhelm-supervisor/src/service/core.rs`, `home_probe_argv`:
   - Change `Some(ShellSource::Command(_))` to return `Ok(None)`.
   - Keep `Some(ShellSource::Agent(_))` (unwrapped and wrapped) probing its own composed program (and wrapper prefix)
     with `recipe.arguments`.
   - Update `home_probe_argv`'s doc comment (citing `R-3E2NR`, `R-T7RS3`, `R-V7NRR`) to match.
2. In `crates/farhelm-supervisor/src/agent_kind/mod.rs` and `crates/farhelm-supervisor/src/agent_kind/codex.rs`:
   - Remove the unused `command_program` field from `HomeProbeRecipe`.
   - In `codex::home_probe` (`codex.rs`), trim the now-stale parenthetical "(for a custom command, the `codex` on the
     login shell's PATH) " from the user-visible `advice` string. (Because this modifies user-visible in-app wording,
     run the holistic user-facing text review at step 11 per `plans/.agents/executing.md` and
     `.agents/user-facing-text-review.md`.)
   - Update the doc comments in `codex::home_probe` (preserving the maintainer-required rationale comments) and
     `codex::HOME_ENV` (`codex.rs`), and `LaunchProfile::home_probe` (`crates/farhelm-supervisor/src/launch.rs`), so
     none claims only a development build omits `home_probe`.
   - Do not change `launch_profile_path`'s runtime fallback semantics in `crates/farhelm-supervisor/src/launch.rs` (it
     already handles `home_probe: None` via `resolve_profile_path` and hard-fails when `home_probe` is `Some` and
     unanswered).
3. Update `crates/farhelm-supervisor/src/launch/CONTRACT.md` manifest: add
   `"crates/farhelm-supervisor/src/service/sweep"` to `depends` (fixing the pre-existing undeclared dependency on
   `crate::container::RETIRED_MESSAGE` at `launch.rs:1524`, owned by `service/sweep`).
4. Update the specs listed under `## Spec compliance` below and append a dated entry to `spec-lore/HISTORY.md`
   recording:
   - The maintainer's 2026-12-17 decision superseding the 2026-12-14 hard-failure probe for command launches only
     (structured launches unchanged).
   - Accepting the new silent-loss gap for a custom command invoking a `codex` wrapper script on `PATH` that changes
     `CODEX_HOME` (noting command launches have `selection = None`, so only hooks and optional `R-V0VJX` custom API
     endpoint are in the profile, not Guarded, effort, or workspace trust).
   - Directly confirming the two silent gaps originally accepted by the landing monitor on 2026-12-13 (inline
     `CODEX_HOME=` in custom commands, and container/sandbox wrappers with an unmounted Codex folder; noting only the
     Guarded container-wrapper sub-case had been directly confirmed on 2026-12-13).
5. Update and add tests (following `.agents/test-authoring.md`):
   - `crates/farhelm-supervisor/src/service/core.rs`: update
     `codex_profiles_carry_a_home_probe_of_the_launchs_own_program` and `home_probe_argv_runs_the_composed_program_word`
     (and verify `ShellSource::Command` returns `spec.profile.is_some()` with `home_probe.is_none()`, while
     `ShellSource::Agent` unwrapped and wrapped still carry probes).
   - `crates/farhelm-supervisor/src/agent_kind/mod.rs`: remove the `probe.command_program` assertion in
     `codex_profile_carries_each_override_only_when_present` and check that `codex::home_probe().advice` does not
     reference custom commands.
   - Update the three existing declared-command e2e tests asserting `codex_home_probes() >= 1`
     (`crates/farhelm/tests/e2e/hook_identity.rs`, `crates/farhelm/tests/e2e/prompt_running_agent.rs`, and
     `crates/farhelm/tests/e2e/codex_identity.rs`) to assert `codex_home_probes() == 0`.
   - Add an e2e test in `crates/farhelm/tests/e2e/structured_launches.rs` (or `command_shell.rs`) verifying: (a) a
     custom command declared as Codex invoked by full path without plain `codex` on `PATH` launches and receives its
     profile in login-shell `$CODEX_HOME`, (b) a missing program inside a Codex command line exits `127` (`Exited`)
     rather than `Error` from a failed probe, and (c) an unwritable login-shell `$CODEX_HOME` still fails visibly
     (`Error`). Record the new test in `R-T7RS3`'s `enforced_by`.
6. In the same PR (the last code PR):
   - Remove both source entries from `TODO.md`: "Fix Codex profile launching for custom commands and wrappers." (under
     `## Plan follow-ups`) and "Revisit accepting that two kinds of Codex launch silently run without Farhelm's
     profile." (under `## Plan decisions to revisit`).
   - Add a `fix` changelog fragment under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".
   - Optionally add a brief factual pointer note in `website/docs-notes.d/` noting that
     `website/src/content/docs/docs/agents/codex.md` (lines 64–68 and 106–109) still states custom commands probe plain
     `codex` on `PATH` (do not edit `website/src/content/docs/docs/agents/codex.md` directly).

## Requirement sources

- **Original TODO entries (verbatim, `TODO.md`):**
  > **Fix Codex profile launching for custom commands and wrappers.** After `codex-profile-launches` (#5402, #5406,
  > #5411) started probing plain `codex` on the login shell's `PATH` via `app-server` to locate Codex's config
  > directory, custom commands declared as Codex sessions fail to launch when Codex is invoked by full path or through a
  > runner like `npx` (for example `/opt/codex/bin/codex {farhelm_args}`) without a plain `codex` on `PATH`. Also
  > revisit wrapped launches (containers/sandboxes with their own Codex folder) and inline `CODEX_HOME` custom commands
  > that silently run without Farhelm's profile (see the matching entry under "Plan decisions to revisit"). (From
  > `codex-profile-launches` review, 2026-12-15.)
  >
  > **Revisit accepting that two kinds of Codex launch silently run without Farhelm's profile.** On 2026-12-13 the
  > landing monitor answered the `codex-profile-launches` plan's landing block on your behalf. Farhelm now hands Codex
  > its per-launch settings (conversation hooks, effort, trust, custom endpoint, Guarded's settings for later
  > conversations) in a profile file written into Codex's folder. A wrapper that runs Codex in a container or sandbox
  > with its own Codex folder, and a custom command that sets `CODEX_HOME` inline or runs another program with a
  > different folder, get none of it and no warning; the container case worked before. The monitor accepted both gaps,
  > documented in the docs and the release note. The alternatives were warning when a session's conversation hooks never
  > report, or keeping the deprecated `-c` overrides for every wrapped and custom command launch until Codex removes
  > them.
- **Maintainer planning decisions (2026-12-17):**
  - Custom commands: "Option C: Skip probe for custom commands" (do not probe custom commands; write directly to
    login-shell `$CODEX_HOME` or `$HOME/.codex`).
  - Two silent gaps: "Accept & document them; close the revisit TODO" (confirm accepting container/sandbox wrapper gap,
    inline `CODEX_HOME=` gap, and new `PATH`-wrapper-in-custom-command gap; close the revisit TODO entry).
  - Rule changes: "Approve rule changes for Option C" (confirming `R-T7RS3`, `R-V0VJX`, `R-VPWKV`, `R-EM332`, `R-Q6EV7`,
    and `R-AHMF8`).
  - Review gate: "Astra 6.3 Medium" (single fresh-context agent with the general review charter on `gpt-6.3-astra` at
    `medium` effort).
  - Release note: "No release note needed".
- **Binding repository constraints:** `INTERNALS.md` (`R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-48XTJ`, `R-7NVTN`),
  `CONTRACT/global.md` (`R-0GZCQ`, `R-EF0DR`, `R-039HR`, `R-3EAYV`, `R-569FE`, `R-X654M`), `CONTRACT/harness-codex.md`,
  `CONTRACT/agent-integration.md`, `CONTRACT/session-creation.md`, `CONTRACT/sessions-restart.md`,
  `CONTRACT/launch-agent-options.md`, `crates/farhelm-supervisor/src/agent_kind/{CONTRACT,INTERNALS}.md`,
  `crates/farhelm-supervisor/src/launch/CONTRACT.md`, `crates/farhelm-supervisor/src/service/capture/CONTRACT.md`,
  `SHARED/running-sessions.md`, `website/AGENTS.md`.
- **Planner-proposed implementation choices:** Reuse `launch.rs`'s existing `home_probe: None` -> `resolve_profile_path`
  path; delete the unused `HomeProbeRecipe::command_program` field rather than leaving dead code. Do not modify
  `R-R2YMX` (already compliant).

## Implementation outline

One PR (`plan/codex-profile-custom-commands/01-skip-probe-for-commands`): net deletion in `service/core.rs` and
`agent_kind/`, plus trimming the `advice` parenthetical, updating specs/history/manifest/tests, removing both `TODO.md`
entries, adding a changelog fragment, and leaving an optional `website/docs-notes.d/` note. No wire protocol or database
schema changes.

## Scope reassessment

Before implementing a substantial departure from the outline (or after repeated corrective reviews of the same
component), run a fresh-context review at your own model and effort with this charter verbatim, supplying the original
request, decisions, outline, current diff, and proposed departure (what changed, why it is necessary, and which simpler
alternative was ruled out):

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

## Stack and PR discipline

Set up the stack on `main@origin` (or the plan's own open PRs when resuming), never another plan's PRs, per
`plans/.agents/executing.md`, "Executing one plan". Use the `jjstack` skill with bookmark
`plan/codex-profile-custom-commands/01-skip-probe-for-commands`. Keep every PR a draft; never mark one ready and never
merge. Restructure a PR that needs correcting rather than stacking a correction on top (including open PRs from an
earlier run).

Never edit `plans/` (plan state moves only through the queue script). Never edit user-facing docs pages under
`website/src/content/docs/` (other than `custom-agent-contract.md` if applicable) or `scripts/docs-shots/`, per
`website/AGENTS.md`, "Regular changes do not edit docs pages". Follow `AGENTS.md` for commit messages, changelog
fragments, and validation (including `python -B scripts/check-test-sleeps.py` for Rust tests and
`python3 -B scripts/spec-for check` for spec edits).

## Review gate

Before finishing any PR, delegate a review of its changes to a single fresh-context agent on **`gpt-6.3-astra` at
`medium` effort** (an explicit demand; launch natively or through `$scode-harness-shellout`). Supply the checkout root,
the commit range or bookmark to review, the private findings file path in your scratch directory, and this charter
verbatim:

> review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what it finds before moving on. Because this PR modifies Rust tests, also supply `.agents/test-authoring.md`
verbatim to the reviewer per `AGENTS.md`, "Tests and validation".

## Decision logging and unattended fallback

Log consequential design decisions in `log.md` with a scannable `DECISION` label and the alternatives considered.
Resolve routine implementation forks within the agreed scope. Do not authorize a material scope expansion, weakened
guarantee, or omitted required behavior by logging it.

Never ask the maintainer anything in conversation — not even an optional question, offer, or prompt. Every fork is
either decided within scope and logged as `DECISION`, or escalated as a block per `plans/.agents/executing.md`,
"Executing one plan" (Blocking). Things the maintainer should know and possible follow-ups go into the delivery report
as statements.

## Done criterion

This goal is done when the PR exists as a draft, has passed its review gate (and the execution-time spec-compliance
review and user-facing text review), and the latest `## Decisions` entry, if any, is satisfied. Delivering the report is
the executor's closing step, not part of this goal.

## Spec compliance

During execution, run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11,
and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed below that needs the
maintainer under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text
and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-V7NRR` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`): expand `{farhelm_args}` without inspecting command
  text.
- `R-46AQ9` (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`): keep Codex profile contents and argv shape
  unchanged, omitting the profile when empty; effort, trust, and Guarded overrides come solely from the stored
  selection.
- `R-7PZ55` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): read only a structured launch's composed program
  word for Codex's home probe.
- `R-R2YMX` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): for unprobed profiles, resolve `$CODEX_HOME` (relative
  to `cwd`) or `$HOME/.codex`, refusing non-UTF-8 or missing/relative `HOME`, non-regular destinations, and unwritable
  paths/records; write `0600` atomically and record path first.
- `R-9GVWJ` (`crates/farhelm-supervisor/src/launch/CONTRACT.md`): only `LaunchSpec.argv` and a wrapped launch's probe
  get `bash -c`.
- `R-1C96D`, `R-SSCZG`, `R-1N0VC` (`crates/farhelm-supervisor/src/launch/INTERNALS.md`): keep `.codex-profile` records
  across startup sweep, unlink best-effort on unwind/Restart/Delete, and keep `LaunchSpec` and profiles free of bearer
  tokens.
- `R-ERPMS`, `R-ANTM3` (`CONTRACT/launch-agent-options.md`): keep probing structured Codex launches (unwrapped and
  wrapped) and keep Guarded settings out of command-launch profiles.
- `R-Z3TQ4`, `R-4Y697`, `R-SRHNS`, `R-06JRG`, `R-G7PC5`, `R-0WZW2` (`CONTRACT/session-creation.md`): never inspect
  command lines for meaning; keep `{farhelm_args}` placement, per-launch login-shell evaluation, `Error` for unanswered
  structured probes, and `Exited` (127) for missing programs inside command lines.
- `R-TMZS8`, `R-75ND8`, `R-3XDE5` (`CONTRACT/sessions-restart.md`): never touch `$CODEX_HOME/config.toml`; keep accepted
  tracking gaps scoped to `R-T7RS3`.
- `R-MDMWV`, `R-07Q6M`, `R-SDCTZ`, `R-AFG7P`, `R-ZED3J`, `R-QRTWV` (`CONTRACT/harness-codex.md`): never scan for custom
  Codex homes; keep `--no-daemon`, trust markers, trust-per-launch, and bearer env delivery.
- `R-Z5CJW`, `R-YD5T9`, `R-89EZQ` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) and `R-ANJE2`
  (`CONTRACT/agent-integration.md`) and `R-6K6BY` (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`): keep
  provider selection, hook injection, `--no-daemon` ordering, and extra instructions unchanged.
- `R-A2BX8`, `R-PR8CE` (`SHARED/running-sessions.md`) and `R-AM8G7` (`crates/farhelm-proto/CONTRACT.md`): keep
  cross-version session surface and protocol 106 compatibility unchanged.
- `R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-48XTJ`, `R-7NVTN` (`INTERNALS.md`) and `R-0GZCQ`, `R-EF0DR`, `R-039HR`, `R-3EAYV`,
  `R-569FE`, `R-X654M` (`CONTRACT/global.md`): no harness branch in shared code, no new startup sweep or outbound
  connection, keep visible refusals for unusable/non-UTF-8/unwritable homes.
- `R-BZABV` (`CONTRACT/tensorlake-hosts.md`), `R-MQEMM`, `R-4Z3DG` (`CONTRACT/environments-credentials.md`), `R-T0VGE`
  (`CONTRACT/agent-cli-launch.md`), `R-NQHRB` (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-KNZ9K`, `R-C7QWK`,
  `R-QCJFR`, `R-TPNTJ`, `R-MN1BR`, `R-H13YT` (`CONTRACT/notifications-notices.md`), `R-66XZH`
  (`crates/terminal-host/CONTRACT.md`) / `crates/agent-host/CONTRACT.md`: untouched.

### Must change

Each edit below goes in `01-skip-probe-for-commands`, alongside the dated entry in `spec-lore/HISTORY.md`.

- **`R-T7RS3`** (`CONTRACT/harness-codex.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current summary (tail):** "(precedence exceptions, and homes the probe cannot see such as a container wrapper's,
    in detail). The home is the one Codex reports when the launch asks it (a command launch asks plain `codex` on the
    session's PATH); a launch whose Codex does not answer fails visibly (detail)."
  - **Planned new summary (tail):** "(precedence exceptions, and homes Farhelm cannot reach such as a container
    wrapper's or a command launch that moves `CODEX_HOME`, in detail). For a structured launch, the home is the one
    Codex reports when asked, and an unanswered probe fails visibly; a command launch is not probed and uses the login
    shell's `$CODEX_HOME` (`$HOME/.codex` when unset or empty), so a command, `PATH` wrapper, or runner that changes
    `CODEX_HOME` runs silently without the profile (detail)."
  - **Current detail (lines 160–178):** Scopes probing to every Codex launch, states command launches probe plain
    `codex` on `PATH` and fail when absent, and says only a development build writes a profile without a probe.
  - **Planned new detail:** "For a structured launch, the home is the one Codex itself resolves, asked right before
    Codex starts: the launch runs its own program, behind its own wrapper prefix if it has one, as
    `app-server --listen stdio://`, sends one `initialize` request and reads `codexHome` from the reply (launch module,
    R-JNRYZ). So a wrapper prefix such as `env CODEX_HOME=…`, or a `codex` wrapper earlier on the session's `PATH`, gets
    the profile in the home it chose. A wrapper or `codex` script that changes its behavior or `CODEX_HOME` between the
    probe and the launch right after it can leave the profile in a home that launch does not read; the maintainer
    accepted that race (`spec-lore/HISTORY.md`). The probe starts no model and needs no login to answer, though Codex
    may start network requests of its own while it runs (0.177.4 runs `git ls-remote` against GitHub for its plugin
    list, as a session start does too); it runs a separate app server, so a running background one is unaffected; it
    costs about a second, runs any wrapper a second time, and lets Codex create its own state files in that home, as the
    session then does anyway. When Codex cannot be asked on a structured launch (no answer within its time limit, a
    wrapper that does not pass the subcommand through, a missing program), the launch fails before Codex starts, writes
    no profile, and the session's error names the reason and what to check (R-EM332; the maintainer's call,
    `spec-lore/HISTORY.md`). For a structured launch, the login shell's `$CODEX_HOME` would be right only when the
    command does not move the home, which Farhelm cannot tell, and a profile written there otherwise would start a
    session, Guarded or not, silently without its settings. A command launch's text is never read (R-V7NRR) and it
    carries no effort, trust, or Guarded overrides (only hooks and any optional custom endpoint), so it is not probed;
    like a legacy development-build profile without a probe, its profile goes into the login shell's `$CODEX_HOME`
    (resolved against the working directory when relative), or `$HOME/.codex` when `$CODEX_HOME` is unset or empty,
    creating an absent home `0700` (R-R2YMX). A command launch that changes `$CODEX_HOME` after the login shell — inline
    (`CODEX_HOME=…`), through a `codex` wrapper on `PATH`, or through another program or runner — therefore runs
    silently without the profile (accepted; `spec-lore/HISTORY.md`). A resolved home that is unusable (for an unprobed
    profile, not UTF-8 or unset with no absolute UTF-8 `HOME`) or cannot be written fails the launch (R-EM332,
    R-R2YMX)." (Update `enforced_by` with the new e2e test.)
- **`R-V0VJX`** (`CONTRACT/harness-codex.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current summary parenthetical:** "(precedence exceptions in detail)" -> **Planned new:** "(precedence and
    unreached-profile exceptions in detail)".
  - **Current detail (tail):** "and so can a command that points Codex at a home its probe does not see (R-T7RS3: a
    command launch's inline `CODEX_HOME=` or other program, or a wrapper that runs Codex with its own home in a
    container or sandbox)."
  - **Planned new detail (tail):** "and a launch runs without it when Codex reads a home the profile did not go to
    (R-T7RS3: a structured launch's wrapper that runs Codex with its own home in a container or sandbox, or a command
    launch — which is not probed — that uses a home other than the login shell's `$CODEX_HOME` or `$HOME/.codex`, such
    as inline `CODEX_HOME=`, a `PATH` wrapper that changes `CODEX_HOME`, or another program)."
- **`R-VPWKV`** (`CONTRACT/agent-integration.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current summary (tail):** "requires Codex to answer when the launch asks it for its home (a command launch asks
    plain `codex` on the session's PATH), and that home to be writable."
  - **Planned new summary (tail):** "requires, for a structured launch, Codex to answer when asked for its home and that
    home to be writable, and for a command launch declared as Codex (hooks or custom API endpoint), a usable, writable
    login-shell Codex home (valid UTF-8 `$CODEX_HOME`, or when unset or empty a valid UTF-8 absolute `HOME`)."
  - **Current detail (tail):** "written into the home Codex reports when asked." -> **Planned new:** "written into the
    home Codex reports when asked for a structured launch, or the login shell's `$CODEX_HOME` (`$HOME/.codex` when unset
    or empty) for a command launch declared as Codex."
- **`R-EM332`** (`CONTRACT/agent-integration.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current detail:** "an unwritable Codex home (or, without a probe, a non-UTF-8 `$CODEX_HOME`)," ... "or Codex not
    answering when asked for its home."
  - **Planned new detail:** "an unwritable Codex home (or, for an unprobed launch such as a command launch declared as
    Codex, a non-UTF-8 `$CODEX_HOME` or an unset/empty `$CODEX_HOME` with `HOME` unset, empty, relative, or not valid
    UTF-8)," ... "or, for a structured launch, Codex not answering when asked for its home."
- **`R-Q6EV7`** (`CONTRACT/sessions-restart.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current detail:** "or its command points Codex at a home the profile's probe did not see (a command launch's
    inline `CODEX_HOME=` or other program, or a wrapper that runs Codex with its own home in a container or sandbox)."
  - **Planned new detail:** "or Codex reads a home the profile did not go to (a structured launch's wrapper that runs
    Codex with its own home in a container or sandbox, or a command launch — which is not probed — that uses a home
    other than the login shell's `$CODEX_HOME` or `$HOME/.codex`, such as inline `CODEX_HOME=`, a `PATH` wrapper that
    changes `CODEX_HOME`, or another program)."
- **`R-AHMF8`** (`CONTRACT/sessions-restart.md`) — _confirmed with maintainer (2026-12-17)_:
  - **Current detail:** "The file goes into the home Codex reports when the launch asks it (R-T7RS3); asking runs Codex
    itself, which may create its own state files in that home just as the session starting next does, and edits no
    configuration."
  - **Planned new detail:** "For a structured launch, the file goes into the home Codex reports when the launch asks it
    (R-T7RS3); asking runs Codex itself, which may create its own state files in that home just as the session starting
    next does, and edits no configuration. For a command launch declared as Codex, no probe runs and the file goes into
    the login shell's `$CODEX_HOME` (`$HOME/.codex` when unset or empty, created `0700` if absent)."
- **`R-158VX`** (`CONTRACT/session-creation.md`) — _follows directly from settled behavior_:
  - **Current detail (paragraph 2):** "A Codex launch that carries a per-session profile asks Codex for its home before
    exec (R-T7RS3, launch module R-JNRYZ). When that question goes unanswered, a missing `codex` included, the session
    shows Error with Farhelm's explanation instead of Bash's 127 or an exec failure."
  - **Planned new detail (paragraph 2):** "A structured Codex launch that carries a per-session profile asks Codex for
    its home before exec (R-T7RS3, launch module R-JNRYZ). When that question goes unanswered, a missing `codex`
    included, the session shows Error with Farhelm's explanation instead of Bash's 127 or an exec failure. A command
    launch declared as Codex is not probed, so a missing program inside its line exits with Bash's 127 (Exited), while
    an unusable or unwritable login-shell Codex home fails before exec as Error (R-T7RS3, launch module R-R2YMX)."
- **`R-32V9K`** (`crates/farhelm-supervisor/src/service/capture/CONTRACT.md`) — _follows directly from settled
  behavior_:
  - **Current detail parenthetical:** "Codex's active configuration home (the one Codex reports when the launch asks it,
    with no fallback: a launch Codex cannot be asked about fails (R-T7RS3); asking runs Codex, which keeps its own state
    files there as the session does)"
  - **Planned new detail parenthetical:** "Codex's configuration home (for a structured launch, the one Codex reports
    when the launch asks it, with no fallback so an unanswered probe fails; asking runs Codex, which keeps its own state
    files there as the session does; for a command launch declared as Codex, the login shell's `$CODEX_HOME` or
    `$HOME/.codex` when unset or empty, without probing; R-T7RS3)"
- **`R-3E2NR`** (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`) — _follows directly from settled behavior_:
  - **Current summary:** "A Codex profile comes with a home probe of the launch's own program and wrapper prefix (plain
    `codex` for a command launch, which fails when that `codex` does not answer) running only
    `app-server --listen stdio://`, never the agent's flags, prompt or `{farhelm_args}`."
  - **Planned new summary:** "A structured Codex launch's profile comes with a home probe of the launch's own program
    and wrapper prefix running only `app-server --listen stdio://`, never the agent's flags, prompt or `{farhelm_args}`;
    a command launch declared as Codex carries no probe and uses login-shell home resolution (R-T7RS3)."
  - **Current/planned detail:** Remove `` `codex` as a command launch's program, `` and replace the command-launch probe
    sentences with:
    `and a command launch returns no probe, since its text is never read (R-V7NRR) and the shim resolves its home from the login shell instead (R-R2YMX). No profile, or a command launch, means no probe.`
- **`R-JNRYZ`** (`crates/farhelm-supervisor/src/launch/CONTRACT.md`) — _follows directly from settled behavior_:
  - **Current detail parenthetical:** `(only a development build of the profile change writes one)` -> **Planned new:**
    `(such as a Codex command launch, or a spec written by a development build of the profile change)`.
- **`crates/farhelm-supervisor/src/launch/CONTRACT.md` manifest** — _follows directly from manifest honesty_:
  - Add `"crates/farhelm-supervisor/src/service/sweep"` to `depends` (matching `launch.rs:1524`).
- **`spec-lore/HISTORY.md`** — _confirmed with maintainer (2026-12-17)_: add dated entry per acceptance criterion 4.

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-C5698`: No.
- `R-ZM4W8` (persisted state / restart / default): Yes (minor; opened `crates/farhelm-supervisor/src/launch/CONTRACT.md`
  and `crates/farhelm-helm/src/store/CONTRACT.md`). `LaunchProfile.home_probe` is already
  `#[serde(default, skip_serializing_if = "Option::is_none")]` and transient per launch; stored `Command` sessions now
  receive `home_probe: None` on Restart.
- `R-QMPWJ` (older session compatibility): Yes (opened `CONTRACT/sessions-restart.md` `R-Q6EV7`,
  `SHARED/running-sessions.md`, `crates/terminal-host/CONTRACT.md`, `crates/agent-host/CONTRACT.md`). Running sessions
  are unaffected; Restart of an existing custom-command Codex session skips probing and uses login-shell `$CODEX_HOME` /
  `$HOME/.codex`.
- Outbound connection / credential / trust / destructive action: Yes (opened `CONTRACT/harness-codex.md` `R-T7RS3`,
  `R-V0VJX`, `CONTRACT/environments-credentials.md` `R-MQEMM`, `R-4Z3DG`, `CONTRACT/tensorlake-hosts.md` `R-BZABV`). A
  custom command using a `codex` `PATH` wrapper that moves `CODEX_HOME` silently misses `R-V0VJX`'s custom API endpoint
  provider; Guarded settings and workspace trust are unaffected (`selection = None`).
- Per-harness/per-provider branch: No (stays inside `HomeProbeRecipe` / `CodexIntegration` and `ShellSource` in
  `home_probe_argv`).

## Release note

No release note needed.
