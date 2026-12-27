# Protect unrelated commands in Mac uninstall advice

## Settled request

- **Protect unrelated commands in Mac uninstall advice.** Qualify all three remaining lock refusals so users remove the
  command only if it belongs to this installation. Preserve other links and wrappers. Add no ownership probe on lockless
  volumes. From plan `host-setup-update-and-uninstall-follow-ups`.

## Implementation and acceptance

Make this a wording fix. Separate removing the app from removing its Terminal command. Share the condition beside
`MAC_MANUAL_REMOVAL_RESTART_STEP` in `crates/farhelm-supervisor/src/installation/mod.rs`. Keep each refusal's actual
paths and context. Tell users to remove the named command only if it belongs to this installation and to leave other
links and wrappers alone. Apply that to both `unsupported_refusal` messages (installation's `install.rs` and
`crates/farhelm/src/uninstall/locks.rs`) and `cannot_lock` in `crates/farhelm/src/uninstall.rs`. Align the
unsupported-volume advice in `docs/install_uninstall.md`. Keep the already qualified two-path fallback separate.

Extend the refusal tests alongside both uninstall sites and in `installation/install/tests.rs`. Check actual messages
independently of the shared string. Require the service warning and restart with window reopening off before deletion,
no reopening Farhelm, the ownership condition on the command itself, preservation of wrappers and no earlier
unconditional instruction. Preserve escaped app paths, underlying cause, retry and post-stop advice. Leave contention,
locking, probes and removal behavior alone. No real installation is needed.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/qualify-uninstall-link-removal` record with `cargo xtask records path plan/qualify-uninstall-link-removal` and
invoke `agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile
with the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the
record's `notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-qualify-uninstall-link-removal-watchdog.json` in the parent directory of the executing checkout, outside
the record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and
stale delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or
logged background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary
directory, status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths,
handles and delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries.
Pause launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned
monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use
`plan/qualify-uninstall-link-removal/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
stacking corrections. Apply step 9 before each push. Never mark ready or merge. Only the queue script changes plan
state. Leave `plans/`, docs pages and screenshot specs untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-YJSNC, R-E9EEE, R-BEPD8, R-0SAFR, R-92HBN — Preserve unrelated commands and the existing proof of link ownership.
- R-6W247, R-PPCBS, R-FZMJ6, R-4MCFN, R-GNVT1, R-5GHFY, R-697Z8, R-N455F, R-7NVTN — Retain refusal, waits, lock scope
  and rechecks.
- R-1782V, R-TN1R7, R-0GZCQ, R-569FE, R-PN6JS, R-B3FPQ — Preserve actionable cause and recovery without encouraging
  accidental deletion.
- R-GD5AH, R-C7RX7, R-X1137, R-6BRNM — Keep operator guidance accurate and distinguish message tests from native file
  behavior.
- R-5M9VZ, R-F0AFV, R-B7QRR, R-61X00, R-039HR, R-2MJM0 — Keep existing layout, current-version evidence and safe paths.
- R-FTED3, R-JWE42, R-9F8JR, R-T36TS, R-VXAVN, R-7YS6V — Leave preview, overlapping operations, stop order and remote
  uninstall alone.
- R-3A4GF, R-81WC2, R-QG9WJ, R-SY6RS, R-CR8RW — Preserve operator prerequisites and service and session lifetimes.
- R-8VVRD, R-WEQJZ, R-JY5EJ, R-DPG2Z, R-5XZ18 — Preserve separate old-release remedies and their test coverage.

### Must change

In `CONTRACT/install-local.md`, R-99RQA currently says “Every Mac refusal that tells the user to remove Farhelm by hand
first says that Farhelm's background service keeps running after the app quits, and to restart the Mac with reopening
windows turned off and not open Farhelm again until removal is finished.”

Keep that text and append “When a lock refusal gives these steps, it tells the user to remove the Terminal command only
if it belongs to this installation and to keep other links and wrappers.” Keep the existing detail and enforcement. This
records advice under the existing ownership policy.

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. No change to the taught agent CLI or
terminal content.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
