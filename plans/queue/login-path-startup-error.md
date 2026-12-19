# Explain login shell failures at startup

## Goal

After a reboot, the Mac app could spend the entire run unable to find tools on the user's login PATH. Retrying a host
used the same environment. The old notice established a failed lookup but did not establish a timeout. Make startup fail
clearly on a missing login PATH.

## Settled choices

The maintainer replaced the TODO's request for recovery during the same run with “If we are going to have a timeout at
all, let's raise it, and let's show a proper error. No stupid fallback behavior that adds complexity.” On 2026-12-19
they approved 30 seconds on macOS and Linux and the exact R-0Q0JE and R-H3HCV wording below. Recovery is a new launch.

## Implementation outline and acceptance

Use one desktop startup PR. Give the existing interactive login shell 30 seconds on the shared Mac and Linux path,
preserving process group timeout cleanup and asynchronous reap. Before bootstrap, on Start, NoPath or timeout, explain
which failure, give the limit for timeout and an actionable remedy, and exit unsuccessfully through the existing refusal
path (native alert and logger on Mac, stderr on both). No launch with inherited or guessed PATH on probe failure, no
retry, delayed update or recovery service. Preserve the successful handoff, including the original session start PATH
policy, adopted supervisors and restart behavior. Do not log shell output or environment contents. Retain readable
historical notices, resolve old failures on next successful desktop launch, leave non-desktop startup alone. Stop
creating the obsolete fallback notice. Keep existing formats. Update affected desktop, session creation and notice rules
and history with the change, including the timeout and refusal behavior. Exercise slow success with injected deadlines,
all three failures, no bootstrap on failure, process group cleanup, success handoff and historical notices. The separate
plan `host-connection-diagnostics` owns the non-JSON Tailscale diagnostic, independently of this plan. Keep the Linux
second-launch and display checks before the probe. Preserve the choice of shell, original PATH for session children,
default session PATH only when the original is absent, and relaunch handoff. The shell timer is separate from shell
selection, filesystem work and later waits. Give an accurate safe OS reason for probe setup or wait failures, since
Start includes both. Keep the existing notice encoding and optional embedded helm observation. Only successful desktop
startup sends Some(true), no new failure producer. Seed historical rows for tests, retain Send feedback and clearing
resolved history.

The same PR corrects the desktop manifest's existing `launch`, `service` and `service/core/host_launch` dependencies and
GUI layers' `gui_api` and helm-client dependencies for the handoff and historical notice. Pin R-WYD8B in the desktop
manifest for the embedded helm requirement. No new Rust dependency. Clarify the scope of app bundle discovery without
changing Tailscale behavior. Record the confirmed limit and superseded design once in desktop spec history.

For a timeout, the alert should explain that Farhelm waited 30 seconds for the login shell to return PATH and suggest
checking shell startup files for commands that wait for input, then reopening Farhelm.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/login-path-startup-error` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-login-path-startup-error-watchdog.json` in
the executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via
recorded handles where possible or its verified status PID before starting your own. Never run two against one file.
Record paths, handles, delivery method and running state in the log and each handoff. Ignore unrelated callbacks.

Run `observe --status <file>` first and `sample --status <file>` second. Sample every 60 seconds with one `--path` each
for checkout root, home, system temporary directory, status directory, session scratch and any additional worktree or
build on another filesystem (restart to add it). Keep default thresholds. Disk alerts below 5 GiB (a quarter on disks
smaller than 20 GiB) or below both 10% and 20 GiB. Memory including cgroup alerts below both 10% and 4 GiB. Expect
another alert at each further quarter lost and one on recovery.

- In Claude Code use paired 30-minute Monitors. Treat every line as a notification. Rearm both on expiry or restart,
  observer first, then check. Unexpected exit is a failure.
- In connected Codex use separate `skillette-codex-wake-on-exit` runs, observer with `--exit-on-event`, then sampler.
  Check and keep working. Acknowledge each matching callback at turn boundaries. Rearm an observer on exit 10. On STALE
  also stop the hung sampler by handle, inspect its output for alerts and restart sampling. Sampler exit is a failure.
  Use owned handles to stop both on close.
- Before real monitoring each session verify with fresh scratch files and `--interval 5` through the same mechanism.
  Prove `--synthetic-alert` delivers ALERT, killing a test sampler by its recorded PID reports exit, and an observer
  started before a `--stall-after 2` sampler reports STALE within two intervals of the missed sample. Stop the test
  runs. If verification fails or neither method is available (including one-shot Codex), log why and use a plain
  background sampler with boundary checks. No timed polling or longer interval.

Run `check --status <file>` after arming, before each workload launch including on resume, on delegate returns, at PR
boundaries and at handoff. ALERT, WORSE or shortage pauses launches. Free owned gated workspaces and caches, wait for or
stop the responsible delegate, and check again. STALE, ERROR, unexpected exit, missing Deno or unreadable data also
pause launches until monitoring works and check passes. Stop hung samplers before restarting. Log unresolved shortages
or repeated startup or read failures as blockers and leave launches paused until the next natural boundary. RECOVERED
and FRESH need only a check. Stop owned monitors at close.

### Scope and delegation

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active, stop
that mode under the repository's explicit no-workhorse instruction. Never send your work to a weaker model or lower
effort. Consider same-model, same-effort agents for independent work where useful, isolating conflicting writes in
separate worktrees or jj workspaces and integrating yourself. Use native agents or `scode-harness-shellout` when the
demanded model is unavailable natively. You own the stack. The required resume check, cold reads of blocks and reports,
spec-compliance and user-facing text reviews in `plans/AGENTS.md`, "Sub-agents this file requires", and the review gate
below retain their own requirements.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with a
fresh reader at your own model and effort. Reuse a suitable independent checkpoint. Give the request, decisions,
outline, current diff, proposed change, reason, simpler alternative ruled out and a private findings path. Use this
charter.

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

Keep delegated tasks within the outline. Have agents report new dependencies, checks and incomplete work without
building unapproved mechanisms. Decide in-scope forks including close reuse decisions after reassessment. Remove
unnecessary machinery. Follow the agreed scope if narrowed and remove excluded work and gates. A scope increase,
weakened guarantee or omitted requirement needs an agreed fallback or explicit decision. Neither a review nor the log
grants approval. Continue independent work, then block under step 10 when required. Never ask questions or offer
optional work in conversation. Decide and log or block. Report caveats and possible follow-ups.

### PRs and review

Use `jjstack` and steps 6–11 of "Executing one plan". Build a linear stack of small coherent draft PRs on the step 6
base from `main@origin` or this plan's own resumed PRs only. Stay on that base through delivery. Use
`plan/login-path-startup-error/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work.
Avoid temporary churn. Follow root `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation"
and the instructions for touched paths. Give test reviewers the full test-authoring checklist. Keep tests from changing
the runner's environment. Leave the live installation, website docs and screenshot specs alone. Never edit `plans/` by
hand. Remove the covered TODO in the last PR.

Before finishing each PR require one fresh-context **Opus 5.5 at high effort** reviewer. Supply the actual checkout
root, range or bookmark, acceptance criteria and private findings file. Give this charter. Review correctness including
bugs, missed cases, invariant breaks and wrong behavior against acceptance criteria. Assess design fit, simpler
alternatives and idiomatic code in each language. Write findings to the named file, most severe first, with path, quoted
code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before moving on.

Check claim and push records before each bookmark push. Never mark ready or merge. Done means the open PRs together meet
the goal and latest decision, each through its review gate. Follow step 11 for the whole stack, required wording review
and report, then close per step 12.

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-GNYSX — Same shell, private result, null streams, lookup before runtimes.
- R-RAW9Z, R-KGYTX, R-XQ4XS — Handoff, then display check, before lookup.
- R-8A7GJ — One prefixed stderr line, exit 1, Console and critical alert on Mac.
- R-SY6RS, R-XX1P7 — No supervisor stop on lookup failure.
- R-V1563, R-C6XH1, R-S96Z9, R-2CT9W, R-8E43S — Preserve lock, local discovery and start policy.
- R-6DCDH — Reuse preserves the old environment.
- R-FG4ZV — Only PATH while single-threaded, including by-name tools.
- R-NGYT5, R-QN65Y, R-2GE82 — Preserve original PATH through relaunch and reopen.
- R-76AVN, R-01SVB, R-BXZMA, R-VZAZZ — Keep embedded helm and local supervisor on both platforms.
- R-4B4CD, R-B9B3D, R-FQ3VN, R-SKG2F, R-6DKB4, R-R70J7 — Preserve Tailscale discovery, key checks and SSH access.
- R-JHPB3, R-DEVQF, R-WK3VG, R-BBQ36 — Same durable row and ID, resolved implies read.
- R-GFYXA, R-K4XZ4, R-Q48J6, R-J9MZ8, R-3K871 — Preserve last-drawn marks and guarded clearing.
- R-3FF5Q, R-Q2CWP, R-SHJD9, R-ZE775, R-9V3WW, R-PQZHY, R-H800G — Initial snapshot and normal pushed state by ID.
- R-MQG5A, R-HN20X, R-ZHGRB, R-91YA1, R-7GGBZ, R-M97AP, R-85PA5 — Same rail, quiet resolved history.
- R-6M9NX, R-F22Q7, R-964CS — Existing feedback dialog, no automatic transmission or extra data.
- R-R6TZG, R-DK175, R-NJES0, R-4J7VJ, R-J71VR, R-35JH4 — Accessible text and button, user-initiated focus handling.
- R-C3KTG, R-07KG1, R-9ET1B, R-PYF94, R-8F135, R-WKWRY — Preserve layering and lints.
- R-EFNDQ, R-T2TN6, R-N05K3, R-HSMRA, R-T7BJX, R-RQX27 — Automate beyond native glue, exercise real rendering with
  injected dependencies.
- R-1CA9Z, R-F8C4B, R-4K6V3, R-8MRC4, R-G645K — Keep GUI owners and runtime restrictions.
- R-0GZCQ, R-EF0DR, R-AXJCJ, R-X0VQ2, R-YNDD0, R-AC1JV. Give a safe, actionable pre-window failure through the existing
  surface.
- R-3EAYV, R-039HR, R-0T985, R-569FE, R-BN9KY. Preserve supported shells, path handling, local trust and redaction.
- R-Y06B7, R-D81RN, R-GQR9N, R-S2AWK, R-AK428. No helmless GUI or effect on existing supervisors.
- R-2N1JJ, R-DCCV6, R-AZJV7, R-7NVTN. Bound the shell, signal while its group is safe to address, add no startup sweep
  or lock.
- R-06JRG, R-T38X6, R-HV33S, R-G7PC5, R-H0FBP, R-ZBF29, R-HV366, R-C1KZ2, R-XB5PP, R-C9ZH7. Preserve per-launch shell
  startup, session base PATH and adopted supervisor behavior.
- R-A2BX8, R-KGEXY, R-6TQQR, R-EMBB6, R-3SVDF. Preserve held paths and the launch environment across versions.
- R-X1JQC, R-T1RQ1, R-QG9WJ, R-5CS5T, R-5CAC5, R-0776A, R-FZ8NX, R-7J8AC. Keep running sessions and stored data intact.
- R-QDBET, R-5HAG9, R-48XTJ. Keep shared startup independent of harness and provider.
- R-SMCM7, R-F64VS, R-4DGJ9. Record the actual confirmation and reconcile every affected rule.
- R-N7N6P, R-2CT9W, R-8E43S. Keep direct connections and local start or reuse through discovery, with no panel install.
- R-HJNNB, R-SKZ9H, R-AGKEP. Keep host connection states and automatic and manual retry behavior separate from startup.
- R-WYD8B. Every running desktop embeds its helm. Pin this rule as proposed.
- R-X4HJ6, R-S8TNV, R-5CNBG. Keep local ownership checks, recording and stop authority.

### Must change

Make these edits in the one PR. R-0Q0JE and R-H3HCV were explicitly approved. The other edits follow from retiring the
fallback and preserving historical notices. The Applications directories below are described by role to keep this goal
portable. Preserve their existing literal names in the spec.

1. `CONTRACT/session-creation.md` R-0Q0JE. Current summary “The desktop app reads the login-shell PATH once at startup
   for the programs it, its helm and its local supervisor run by name (session shells keep the inherited PATH); on
   failure or after five seconds it logs a warning and uses its inherited PATH.” Replace with “On macOS and Linux the
   desktop reads its interactive login shell's PATH once at startup for tools the app, its helm and a local supervisor
   it starts run by name. Session shells keep the inherited starting PATH. If the lookup cannot run, returns no usable
   PATH or times out after 30 seconds, the app refuses to start, explains which happened and what to do, and gives the
   limit on timeout.” Keep the detail on ssh, pw-play, sessions and an already running supervisor. Add coverage for the
   refusal decision to enforced_by beside group cleanup.
2. `CONTRACT/notifications-notices.md` R-4XSVF. Current “A desktop launch that cannot read its interactive login shell's
   PATH raises one app-wide notice.” Replace with “The app-wide login PATH notice survives only in history. A failed
   lookup stops startup under R-0Q0JE without raising or reopening a notice.” Keep the heading. Cite the startup refusal
   test and review.
3. Same file, R-GX2M8. Current “The PATH notice explains tools like ssh use the app's starting PATH, says it should only
   happen if the shell takes over five seconds, and offers **Send feedback**.” Replace with “The PATH notice says tools
   such as ssh used the app's inherited PATH on an earlier launch and offers **Send feedback**. It does not claim to
   know why the lookup failed.” Retain and update the existing feedback test.
4. Same file, R-R41H3. Current “A later successful PATH lookup resolves the notice; repeats keep its identity and read
   state; a cleared notice is raised anew on the next failure.” Detail “A notice that reopens from retained resolved
   history stays quiet.” Replace summary with “The next desktop startup with a successful lookup resolves any old PATH
   notice and marks it read. Its ID stays the same until cleared. A helm started without a desktop result leaves it
   alone.” Change the heading to “Resolution of a historical PATH notice” and drop the obsolete recurrence sentence.
   Update the existing serving test and preserve or update all citations, including R-PH6ZJ in desktop INTERNALS.
5. `crates/farhelm-helm/src/notices/CONTRACT.md` R-359X4. Current “The login PATH notice has a fixed message and stores
   no path values; failure details stay in the desktop log.” Detail “The desktop's failed login PATH lookup raises one
   app-wide notice whose message is fixed: failure details stay in the desktop log and no path values are stored in the
   notice.” Replace with “Historical login PATH notices remain readable with a fixed message. The helm stores no PATH
   values or failure details in them and never creates a new one.” Delete the obsolete detail sentence. Keep the heading
   and review enforcement.
6. `CONTRACT/hosts-connection.md` R-8NGCK. Keep the summary and enforcement. Current detail “On macOS, a GUI-only
   `Tailscale.app` installation in the user's Applications directory or the system Applications directory (checking the
   user's Applications directory before the system Applications directory, matching Apple's user-before-local domain
   order) with no `tailscale` CLI binary or wrapper on `PATH` works without a terminal environment or login-shell `PATH`
   lookup.” Replace with “After desktop startup (R-0Q0JE), the helm can use a GUI-only `Tailscale.app` on macOS without
   a terminal environment, a `tailscale` binary or wrapper on PATH, or a login-shell lookup of its own. It checks the
   user's Applications directory before the system Applications directory, matching Apple's user-before-local domain
   order.”

In the same desktop history note, retain why the design changed. “R-0Q0JE, R-4XSVF, R-GX2M8, R-R41H3, R-359X4, R-H3HCV,
R-PH6ZJ. Earlier builds kept the inherited PATH on lookup failure or a five-second timeout. Tools outside it stayed
unavailable for that run. The old app-wide notice recorded neither the PATH nor the failure cause, so a retained row
cannot establish a timeout.” No retirement.

**R-H3HCV** in `crates/farhelm-desktop/INTERNALS.md`. Current summary “The login-shell lookup is bounded at five
seconds, then SIGKILL to its process group; a failed lookup keeps the inherited PATH and logs a warning.” Detail “After
five seconds the app sends SIGKILL to the shell's process group, and reaps the shell in the background if the kernel has
yet to report its exit.”

Approved summary “The app gives the interactive login shell 30 seconds. On timeout it sends SIGKILL to the shell's
process group and reaps the shell in the background if needed. A lookup error, unusable PATH or timeout refuses startup
before bootstrap through R-8A7GJ. The refusal gives the reason, remedy and, on timeout, the limit, without shell output
or environment contents.”

Approved detail “The timeout covers the shell wait after the shell selection in R-GNYSX. If the kernel has yet to report
the shell's exit after SIGKILL, reaping runs in the background. The refusal omits shell output and environment
contents.” Keep the process group test and refusal tests.

**R-PH6ZJ** in the same file. Current summary “The app hands its login PATH lookup result to the embedded helm before
the helm serves; it reconciles one app-wide notice, which a successful lookup resolves.” Detail “Beyond R-R41H3 (a later
successful lookup resolves the notice): the result reconciles the notice through the same condition lifecycle as the
session ceilings, and a helm started without a desktop result leaves the notice alone.”

Proposed summary “Before serving, the embedded helm resolves any login PATH notice left by an earlier desktop version. A
helm started without a desktop result leaves it alone. No launch creates or reopens one.” Proposed detail “The app
reaches the helm only on success (R-H3HCV). Resolution follows R-R41H3 and R-DEVQF.” Keep the current serving test
reference if its name is retained, otherwise update every reference to its replacement.

### Concerns

- R-3BX7G — No. No supervisor message, stream, hello or launch record changes.
- R-6D400 — No. No terminal or agent host, checkpoint, tag or replay change.
- R-RDJKN — No. Feedback still opens the existing dialog. No changed fetch or payload.
- R-ZM4W8 — No change to persisted meaning or default. A historical row still represents an earlier fallback and a
  successful lookup resolves it as before. Failure now exits before any write. Checked notice schema, helm store and
  notice readers. No snapshot fixture change.
- R-QMPWJ — No. A held path or value remains valid after update.
- R-C5698 — No. Installation, relaunch handoff, bundle and release layout stay the same.
- Other versions, restart survival and running sessions — No changed read format, accepted value or survival
  requirement. Existing sessions stay live even when the next app refuses startup.
- CLI and terminal output — No. Only a desktop pre-window refusal and historical notice text change.
- Network, credentials, trust and destruction — No new connection, credential flow, trust decision or destructive
  action. The timeout already kills the owned probe group.
- Harness or provider branches — None.

## Release note

No release note needed.
