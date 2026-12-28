# Require the YOLO answer to cover the retained resume command

## Settled request

- **Require the YOLO answer to cover the retained resume command.** After Resume was off and a start-only template
  replaced the answer, restoring Resume must restore the earlier warning or require a fresh answer covering both. Keep
  command text and honor a manual answer already covering both (R-TFMRJ). From plan `template-validation-and-stacking`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/launcher/draft.rs`, distinguish an explicit No that covers retained nonblank resume text
from a No supplied for a replacement start alone. Prefer a draft-local coverage bit if needed. On restoring Resume clear
an uncovered No to unanswered, letting existing validation require a fresh answer before launch. Keep Yes, preserve an
open question, and honor an answer already covering both, including one given by hand while Resume was off. Keep the
exact command strings. Never infer coverage from a custom agent's effective Yes.

In `crates/gui/farhelm-gui/src/templates/apply.rs` keep the existing batch fold authoritative when a template supplies
or clears the resume line. Reconcile coverage at replay, including repeated picks. Do not let the toggle invalidate a
replacement pair's own answer. Keep disabled text out of launch and saved-template snapshots. Use the same answer for
display, validation, save and submission. Leave host confirmation separate.

Extend `templates/apply_tests.rs` through real application, toggling and submission. From Yes and unanswered, disable
Resume, apply start-only No, verify start-only behavior, then restore Resume and check refusal, preserved strings and a
successful fresh answer. Cover simple off/on, manual No, a second pick, replacement of both commands, explicit clearing,
and switching away from Custom.

## Execution

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Use the nearest Git worktree or jj workspace, including a Git file. On
mismatch stop before writing anything, including the log. Report the need to start inside Farhelm. Resolve project paths
from that root.

Follow `plans/.agents/executing.md`, “Executing one plan”, and `plans/.agents/outside-files.md`, “Files outside the
repository”. After claiming, resolve `plan/recheck-retained-resume-consent` with
`cargo xtask records path plan/recheck-retained-resume-consent`. Invoke `agent-resumeable` on the absolute path of its
`log.md`. Start fresh if absent. Otherwise read it all, reconcile with the current goal, Decisions, VCS and open PRs,
and resume after the step 7 check. Keep handoff material in the record's `notes/`.

Immediately after log setup, before any delegation, follow the binding Resource watchdog instructions in
`scode-build-goal`, “What the goal file must contain”. Resolve its bundled `scripts/watchdog` with `realpath`. Put
`farhelm-plan-recheck-retained-resume-consent-watchdog.json` in the executing checkout's parent directory, outside the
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
step 6. Stay on that base through delivery. Use `plan/recheck-retained-resume-consent/<nn>-<short-name>`. Restructure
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

- R-TFMRJ — One assertion covers both lines.
- R-Z3TQ4 — Never infer permissions by reading commands.
- R-M92Q2 — Require an answer unless Custom supplies it.
- R-YQCPT — Keep raw text and its loaded or edited status.
- R-C1SZ9 — Keep the supplied resume command.
- R-9811D — Preserve the command's Bash text.
- R-2XND9 — Keep placeholder checks.
- R-G0SAA — Omit disabled Resume from launches.
- R-GGHZ4 — No inherited No for an uncovered line. Manual answers replace the current answer.
- R-VBXRE — Keep omitted values and hand-edit semantics with the existing exceptions.
- R-DSP39 — Keep application order.
- R-WVAEC — Require remaining choices by hand.
- R-94924 — Refuse an inapplicable batch atomically.
- R-AZKKN — Keep one shared fold.
- R-4WMR6 — Use its answer at replay.
- R-Q9RWS — Refusals leave state untouched.
- R-P14BV — Replay accepted edits only.
- R-01R5P — Keep draft coverage independent of template identity.
- R-XR5J9 — Custom supplies Yes only while declared.
- R-ZKT83 — Never save a Custom declaration with explicit No.
- R-YMH1Y — Keep explicit and effective answers separate.
- R-PQZPJ — Share the snapshot.
- R-GESSP — Offer active-tab fields only.
- R-VB8K5 — Check only opted-in Resume and set answers.
- R-0ZDVS — Save checked fields and kind.
- R-TQZ9Q — Distinguish omission and null.
- R-JCMPE — Keep Restart with's refusal to clear Resume.
- R-YXP5M — Preserve cloned command fields.
- R-XWHTV — Retain held-field checks.
- R-Q8HQG — Keep the existing refused-launch alert.
- R-WN0VK — Send nothing on refusal.
- R-0GZCQ — Show the remedy and keep the dialog.
- R-KJ5VF — Share state across launch controls.
- R-569FE — Guard against accidental permission changes.
- R-NDFEJ — Keep host confirmation.
- R-YA7TT — Leave enforcement at the helm.
- R-2ZPSB — Bind confirmation to the original dispatch.
- R-48XTJ — Keep existing capability dispatch.
- R-T2TN6 — Exercise the regression automatically.

### Must change

None. Keep the existing promises and add the regression coverage above.

### Concern checks

R-3BX7G and R-6D400 are negative. Neither supervisor nor host wire changes. R-ZM4W8 and R-QMPWJ are negative. No stored
format, field meaning, default, snapshot, restart guarantee or live session upgrade requirement changes. R-RDJKN and
R-C5698 are negative. Release site, web, installer, updater and Mac bundle stay untouched. Existing permission rules
apply under `CONTRACT/session-creation.md` and `CONTRACT/templates.md`. No new trust choice or change to host consent,
connections, credentials, destructive actions, agent surface or per-harness or provider dispatch.

At step 11 of `plans/.agents/executing.md`, “Executing one plan”, run one spec-compliance review of the whole stack from
the step 6 base to tip. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Block on any unlisted rule
change needing the maintainer without a covering decision. Verified local text and spec corrections do not restart
ordinary code review, scope reassessment or unaffected runtime checks.

## Release note

No release note now; ask during the release.
