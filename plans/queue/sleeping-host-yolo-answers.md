# Plan: Sleeping-host YOLO answers in Restart with… / Replace with… and waiting templates

## Goal

Fix two pre-existing sleeping-host YOLO confirmation bugs in the desktop session launcher
(`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`) on managed hosts (Tensorlake sandboxes and Podman
containers):

1. **Unseen sleep before YOLO confirmation in Restart with… and Replace with…:** When a Tensorlake sandbox or Podman
   container was shown connected in the launcher's inline **Confirm YOLO launch** prompt and falls asleep right before
   the user clicks a one-time YOLO or Guarded answer (**Restart YOLO session anyway**, **Restart guarded instead**,
   **Replace as YOLO anyway**, or **Replace as guarded instead**), or a permanent YOLO answer, before the form redraws
   to show the host asleep, Farhelm must stop without waking the host, refresh the form to show the sleeping host with
   the wake explanation (`"Launching would have woken the host. Review the current setup and press {button} again."`),
   and wait for a fresh press. When the host is already shown asleep, one click must continue to wake and run as before.
2. **Guarded answer on a sleeping host while a picked template waits for the model list:** When a picked template is
   waiting for the host's model list on a sleeping managed host (in New, Clone, Restart with…, or Replace with…) and the
   user clicks the Guarded button (**Start guarded session instead**, **Restart guarded instead**, or **Replace as
   guarded instead**), Farhelm must switch Permissions to **Guarded**, drop the waiting template with
   `"Template not applied because you changed the setup."`, refresh the form, and neither wake the host nor launch
   anything — matching connected hosts (`R-4VP47`).

### Acceptance criteria

- In `Restart with…` and `Replace with…` on both Tensorlake sandboxes and Podman containers, an unseen
  connected-to-sleeping transition before clicking a one-time YOLO, Guarded, or permanent YOLO answer does not wake the
  host or launch; the form refreshes to show the sleeping host with `StaleAnswer::Wake` (preserving dynamic `{button}`
  per `R-V600X` and avoiding `"resuming"`/`"suspension"` per `R-ESEV3`/`R-0H0EZ`).
- In `Restart with…` and `Replace with…`, when the host was already shown asleep (`ShownYoloLaunch::Wake`), one click
  still wakes and launches as before.
- On a sleeping host (whether already shown asleep or transitioning connected-to-sleeping unseen) while a template is
  waiting for the model list (`!self.waiting_batches.is_empty()`), clicking the Guarded button switches Permissions to
  Guarded, drops the waiting template with `"Template not applied because you changed the setup."`, and neither wakes
  nor launches.
- The last code PR removes the covered entry from `TODO.md` (`## Plan follow-ups`).

## Requirement sources and settled decisions

### User request and later decisions

- Originated from the landed-plan review of `claude-conversation` (2026-12-31): the maintainer adopted both confident
  council recommendations (`product-council/decisions/2026-12-31-claude-conversation-landed-review.md`, Q2 and Q3):
  > "For the sleeping host and YOLO restart and replace question, go with the council. For the guarded answer on a
  > sleeping host issue, go with the council."
- **Unseen connected-to-sleeping transition while a template waits (settled 2026-12-31):** Switch Permissions to Guarded
  right away (allow plain `edit_only` on sleeping hosts without requiring `ask.shown_connection.is_none()`), drop the
  waiting template with the usual message, and neither wake nor launch. Update the `shown_connection` inline comment to
  match.
- **Wake warning wording (settled 2026-12-31):** Keep the existing `StaleAnswer::Wake` wording
  (`"Launching would have woken the host. Review the current setup and press {button} again."`) rather than adding
  mode-specific verbs.
- **Per-PR review gate (settled 2026-12-31):** Option 1 — single fresh-context reviewer on `opus` at `high` effort.
- **Execution mode (settled 2026-12-31):** Explicit no-workhorse mode (authorizes stopping `scode-galaxy-brain` if
  active).

### Binding repository constraints

- Module spec tree routed by `scripts/spec-for crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs` and separate
  `--part` checks (`--part helm-connection`, `--part launch-agent-options`, `--part templates`,
  `--part tensorlake-hosts`, `--part environments-containers`) (`CONTRACT/helm-connection.md` `R-XRNS6`,
  `CONTRACT/launch-agent-options.md` `R-M95NG`, `R-Y0FQK`, `R-F8ZQN`, `CONTRACT/templates.md` `R-4VP47`,
  `CONTRACT/tensorlake-hosts.md` `R-6J06Y`, `R-ESEV3`, `R-0H0EZ`, `R-V600X`).
- `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "Code rules"),
  `.agents/validation.md`, `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/spec-compliance-review.md`,
  and `.agents/user-facing-text-review.md`.

### Planner-proposed implementation choices

- Keep the change in one small PR (`plan/sleeping-host-yolo-answers/01-sleeping-host-yolo-guards`) because both fixes
  modify the exact same guard expression in `Launcher::accepts_yolo_destination` and the matching branch in
  `stale_launcher_answer`.

## Implementation outline

Single PR (`plan/sleeping-host-yolo-answers/01-sleeping-host-yolo-guards`), reusing existing `edit_only` and
`ShownYoloLaunch::Wake` with no new persistent state, wire changes, or UI surfaces:

1. **`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`:**
   - In `Launcher::accepts_yolo_destination`, remove the `self.ends_a_run()` exemption on the sleeping-host wake check
     and allow `edit_only` (`guarded && !self.waiting_batches.is_empty()`), so sleeping hosts enforce the wake check for
     `RestartWith` and `ReplaceWith` just like `New`/`Clone`, while Guarded clicks during a waiting template still
     switch to Guarded and cancel the waiting template without waking or launching. Update the `shown_connection`
     comment accordingly.
   - In `stale_launcher_answer`, remove `!launcher.ends_a_run() &&` so a refused YOLO or Guarded answer caused by an
     unseen wake in `RestartWith` or `ReplaceWith` shows `StaleAnswer::Wake` rather than `StaleAnswer::Launch`.
2. **Tests (`crates/gui/farhelm-gui/src/launcher/wake_tests.rs` and `restart_with_tests.rs`):**
   - Add tests for `RestartWith` and `ReplaceWith` covering unseen connected-to-sleeping transitions before one-time
     YOLO, Guarded, and permanent YOLO answers across both Tensorlake sandbox and Podman container sleeping phases,
     verifying nothing wakes or launches and `StaleAnswer::Wake` appears, and confirming that shown-asleep `RestartWith`
     / `ReplaceWith` wakes still succeed in one click.
   - Add tests for clicking Guarded on a sleeping host (both already shown asleep and unseen connected-to-sleeping)
     while a template waits for the model list in `New`/`Clone` and `RestartWith`/`ReplaceWith`, verifying Permissions
     becomes Guarded, the waiting template drops with `"Template not applied because you changed the setup."`, and
     nothing wakes or launches.
   - Add the new test names to `R-XRNS6` (`CONTRACT/helm-connection.md`) and `R-4VP47` (`CONTRACT/templates.md`)
     `enforced_by` lists.
3. **Bookkeeping:** Add the PR's changelog fragment under `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments")
   and remove the covered entry from `TODO.md`.

## Scope reassessment

Before implementing any substantial departure from the outline above (such as new persistent state, a new launcher
confirmation flow, or duplicating existing wake/template guards), run a fresh-context review at the executing session's
own model and effort with this charter:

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

Supply the original request, decisions, outline, current diff, and proposed departure. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round.

## Checkout, resume, execution mode, and watchdog

- **Checkout:** This goal runs in the checkout the executing session runs in, identified by the GitHub repository
  `scode/farhelm` (the nearest Git worktree or jj workspace containing the session's working directory). Confirm that
  the nearest checkout belongs to `scode/farhelm` first; if not, stop before the resume protocol, write nothing, and
  report the mismatch. All project paths in this file are relative to that checkout root.
- **Resume protocol:** Immediately after confirming the checkout, invoke the `agent-resumeable` skill using `log.md` in
  the plan's record `plan/sleeping-host-yolo-answers`, resolved via
  `cargo xtask records path plan/sleeping-host-yolo-answers` (`plans/.agents/outside-files.md`, "Files outside the
  repository"). If `log.md` already exists, read all of it and cross-check against GitHub PRs and VCS state before
  continuing (`plans/.agents/executing.md`, step 7); otherwise start fresh.
- **Execution mode:** Explicit **no-workhorse mode**. Do not send any unit of decomposition to a weaker model or lower
  effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing`
  at any point (if `scode-galaxy-brain` is already active, this explicit no-workhorse choice instructs you to stop it).
  Same-model sub-agents at your own effort are allowed at your judgment (using separate worktrees or jj workspaces if
  concurrent writes would conflict). The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires"
  (resume check, cold reads of Blocked questions and reports, whole-stack spec-compliance review, and step-11
  user-facing text review hard-coded to `gemini-4-neon` at `high` effort via Antigravity) are exempt from any
  no-delegation rule and never routed through galaxy-brain. Launch any sub-agent whose demanded model is unavailable
  natively through `scode-harness-shellout`.
- **Resource watchdog:** Start the `scripts/watchdog` script bundled next to the `scode-build-goal` skill's `SKILL.md`
  (resolved with symlinks expanded at run time) right after the resume protocol and before any delegation. Put its
  status file at `farhelm-plan-sleeping-host-yolo-answers-watchdog.json` in the parent directory of the executing
  checkout (never inside the plan record directory). Watch the executing checkout root, `$HOME`, `/tmp`, the status
  file's directory, the session's scratch directory, and any worktree/build directory on another filesystem at a 60s
  interval, verifying the delivery mechanism on throwaway status files first and acting on `ALERT`/`WORSE`/`STALE` per
  `scode-build-goal`, "Resource watchdog" (stopping the watchdog when the plan closes).

## Stack, PR discipline, and review gate

- Set up the base on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) per
  `plans/.agents/executing.md`, step 6. Stay on that base for the rest of the run; do not rebase onto `main@origin`
  mid-stack or before delivery.
- Use `jjstack` with bookmark `plan/sleeping-host-yolo-answers/01-sleeping-host-yolo-guards`. Keep PRs as drafts; never
  mark a PR ready and never merge. Restructure a PR in place rather than stacking fixups. Never edit `plans/`,
  `website/src/content/docs/`, or `scripts/docs-shots/`.
- **Per-PR review gate (explicit demand):** Before finishing each PR, run a single fresh-context reviewer on **`opus`**
  at **`high`** effort (natively or via `scode-harness-shellout`, never pasting a launch command) with this charter:
  review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
  goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
  smaller or clearer shape would), and idiomatic Rust; write findings to the named private scratch file, most severe
  first, with file, quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address all
  valid findings before moving on.
- **Validation & decision logging:** Follow `AGENTS.md`, "Tests and validation", `.agents/validation.md`,
  `.agents/test-authoring.md`, and `.agents/test-evidence.md` (including `scripts/check-test-sleeps.py` and focused
  `farhelm-gui` launcher tests via `scripts/record-test-run.py`). Log major choices with `DECISION` in the plan's
  working log.

## Unattended fallback and done criterion

- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Resolve routine implementation forks within the agreed scope and log them as
  `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
  needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per
  `plans/.agents/executing.md`, step 10 (`queue block` after cold read). Put things to know and possible follow-ups in
  the delivery report.
- **Done criterion:** Every PR in the stack exists as a draft on GitHub, passes validation and its `opus` `high` review
  gate, satisfies the latest `## Decisions` entry (if any), and completes step 11 of `plans/.agents/executing.md`
  (whole-stack spec-compliance review, plus user-facing text review if any user-visible wording changed). Delivering the
  report is the closing step.

## Spec compliance

### Must honor

- `R-XRNS6` (`CONTRACT/helm-connection.md`): Do not wake a sleeping managed host from a YOLO prompt shown while the host
  was connected; refresh and require a fresh press.
- `R-M95NG`, `R-Y0FQK`, `R-F8ZQN` (`CONTRACT/launch-agent-options.md`): Preserve YOLO confirmation semantics,
  one-time/permanent consent boundaries, and explicit confirmation on Restart with… / Replace with….
- `R-4VP47` (`CONTRACT/templates.md`): Changing setup (such as switching to Guarded) while a template waits for models
  cancels the waiting template with `"Template not applied because you changed the setup."` and does not launch.
- `R-6J06Y` (`CONTRACT/tensorlake-hosts.md`), `R-ESEV3`, `R-0H0EZ`, `R-V600X`: Keep sleeping-host wake wording accurate
  (avoid `"resuming"`/`"suspension"`, keep dynamic `{button}`).
- `R-G9KB0` (`CONTRACT/helm-connection.md`): Clicks act on the frame shown.

### Must change

- Routine `enforced_by` additions only (no rule behavior or text changes): add the new regression test names to
  `R-XRNS6` (`CONTRACT/helm-connection.md`) and `R-4VP47` (`CONTRACT/templates.md`) in PR 1.

### Planning concern answers

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No. Pure GUI launcher guard with no wire, storage,
  restart, installer, or CLI changes.
- Outbound connection / credential / trust / destructive action: Yes — opened `CONTRACT/helm-connection.md`,
  `CONTRACT/launch-agent-options.md`, `CONTRACT/templates.md`, and `CONTRACT/tensorlake-hosts.md`. Tightens existing
  sleeping-host wake and template guards; weakens no guarantee.
- Per-harness / per-provider branches outside maps: No.
- Short UI operations: Prevents an unintended wake before it starts; introduces no new overlapping async UI operations.

At execution, run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one
plan", step 11) and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
needs the maintainer is a block. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
