# Withhold Forget when an unrecorded container host answered

## Settled request

- **Withhold Forget when an unrecorded container host answered.** At offer and confirmation a command start
  acknowledgment remains an answer after timeout or disconnect (R-S6JK2). On a broken greeting, session limit or drop,
  advise repairing SSH or the remote shell before cleanup. Preserve recorded identity checks. From plan
  `ignore-remote-shell-startup-banners`.

## Implementation and acceptance

In `crates/farhelm-helm/src/environment/podman_probe.rs`, trace the shell's command-start acknowledgment through command
capture to `PodmanPlaces::identify`. Keep that evidence per attempt across cancellation by either deadline, a lost
connection or exit 255, including misleading sign-in text. An acknowledged command counts even with no greeting. Use the
existing task-local startup reader's matched marker on SSH routes without a claim. A local spawn, partial marker or
stderr alone proves nothing. Keep unmarked local routes separate. Preserve proof precedence and the existing
classification of real sign-in and host-key refusals.

Use the common `gone` check in `forget_host.rs` for both offer and confirmation. For an answering host without recorded
identity, refuse with actionable SSH or remote shell repair advice for startup noise, session limits and interrupted
commands, then direct the user to retry cleanup. The GUI ignores failed offer checks. Include conditional advice in
`crates/farhelm-helm/src/hosts.rs` at `removal_refusal` so it is already visible if the check fails. Do not delay
Remove. At confirmation distinguish `SessionRefused` from normal cleanup. Keep private output out of the refusal.
Preserve normal cleanup advice for a healthy answer. Leave recorded identity, busy and changed-resource checks intact.

Exercise both stages with a controlled command that acknowledges then stalls or drops. Include an initial genuine
no-answer offer followed by an answering recheck. Verify refusal leaves every record and remote resource alone. Contrast
genuine silence, refused sign-in, ordinary success, broken greeting, session refusal and recorded proof match, mismatch
and unreadable identity.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/respect-container-probe-answers` with
`cargo xtask records path plan/respect-container-probe-answers`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-respect-container-probe-answers-watchdog.json` in the executing checkout's parent directory, outside the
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
step 6. Stay on that base through delivery. Use `plan/respect-container-probe-answers/<nn>-<short-name>`. Restructure
the owning PR for corrections, including earlier runs. Verify the claim with `queue status` and push records before
every bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website
docs and screenshot specs alone. In the last code PR remove the covered `TODO.md` entry. Remove any open
`review_feedback_queue/` item explicitly fixed in the PR fixing it, following its instructions.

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

- R-S6JK2 — Recheck at both stages and retain the recorded and unrecorded distinction.
- R-A4AXM — Preserve identity checks on moved aliases.
- R-KWVGX — Require verified absence or authorized Forget.
- R-H69T6 — Keep claims while resources need them.
- R-APDPJ — Preserve remote images on Forget.
- R-G12EN — Protect referenced routes.
- R-MXNY1 — Recheck recorded identity at confirmation.
- R-NJ35R — Forget leaves remote resources alone.
- R-MSEN9 — Keep confirmation within what was shown.
- R-M94MJ — Keep proof precedence.
- R-PZCF1 — A marker cannot prove absence.
- R-B0FVE — Keep the base route.
- R-HMJBJ — Forget claims no destruction.
- R-SQ5AE — Keep the separate atomic Forget path.
- R-09A25 — Refuse Remove and busy work promptly.
- R-AHFM9 — Other hosts stay independent.
- R-6MRBP — Keep lock order, rechecks and the full-sync write.
- R-A7P8K — Preserve bounded replies and late failure visibility.
- R-Q0EWA — Publish only the latest attempt's failure.
- R-YFS7C — Keep reply-bound markers helm-owned.
- R-0GZCQ — Give visible, actionable refusal guidance.
- R-AXJCJ — Keep ordinary cleanup in the app.
- R-XTWEW — Preserve SSH and timeout precedence.
- R-H3RQE — Keep command details private.
- R-Q0BDK — Preserve masking and excerpt limits.
- R-D97SY — Separate matched SSH markers from unmarked routes and fragments.
- R-3WMEJ — Preserve session-limit diagnosis.
- R-R73TB — Explain classification at the translation boundary.
- R-48XTJ — Keep provider decisions in their exhaustive homes.
- R-0GR9Q — Keep place behavior at the provider boundary.
- R-H9ZJQ — No shared provider comparisons.
- R-S6GA7 — Preserve helm ownership of confirmation.
- R-97TAW — Leave authenticated mutation ownership intact.
- R-MBRDM — Keep host timeout separate from UI transport failure.
- R-BN9KY — Keep redaction and ordinary operational evidence.
- R-2N1JJ — Preserve responsiveness on a slow host.
- R-CZJE4 — Contain failures to the affected host.
- R-FMHRZ — Exclude the local row.
- R-YFKMM — Resolve the route per attempt.
- R-4NHYT — Dispatch on status and markers.
- R-YYTPX — Keep the independent check unordered.
- R-TRBNN — Retain timely refusals and late-result handling.

### Must change

In the fix PR clarify `crates/farhelm-helm/src/environment/INTERNALS.md` R-F96FM from the settled request. In the
summary replace “when a greeting rules out Forget even on a timeout or SSH failure (R-S6JK2).” with “when a greeting or
command start marker rules out Forget even on a timeout or SSH failure (R-S6JK2). When a host without a recorded machine
and account answers but a broken greeting, session limit or dropped connection prevents the check, advise fixing SSH or
the remote shell before cleanup.” In detail replace “Without a recorded machine and account, that rules out Forget
(R-S6JK2).” with “Without a recorded machine and account, either that greeting or the SSH command's start marker rules
out Forget at both checks, even on timeout or SSH failure (R-S6JK2). If the host answers but a broken greeting, session
limit or dropped connection prevents that check, advise fixing SSH or the remote shell before cleanup.” Keep R-S6JK2's
existing definition of an answering host.

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. The existing destructive
guard applies under `CONTRACT/environments-containers.md` R-S6JK2. Preserve its authorization boundary. No new action,
connection, credential, trust decision, agent surface or shared provider or harness branch.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
