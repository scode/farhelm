# Report early output before SSH exits on session connections

## Settled request

- **Report early output before SSH exits on session connections.** For direct and container connections keep specific
  SSH failures first. On generic status 255 distinguish host output before command start. Keep output out of logs and
  agent replies. From plan `ignore-remote-shell-startup-banners`.

## Implementation and acceptance

Use the shared session diagnostic in `crates/farhelm-helm/src/manager.rs`. Both the failed attempt and timeout paths
already reach `ssh_failure_detail` with a route and snapshot. Qualify the generic 255 reason for direct and nested
container SSH with a fixed explanation that the host printed output before Farhelm saw its command start. Keep concrete
failures and stderr first, particularly the nested session limit and the place name. Retain status 255 as an SSH
failure. Neither a greeting nor an arbitrary stderr line proves what failed. No new stderr parser.

Use the existing startup state from `ssh/startup_banner.rs` via transport. Ended, Overflow and Timeout can supply the
fact and the advice to silence shell startup text. Only use an exit already available. Preserve the distinct
forced-command explanation without shell advice or binary quotes. Exclude silence, successfully skipped greetings,
post-marker text and completed hello. Keep stdout out of the public reason and error chain, including overflow causes.
Preserve separate private evidence in Hosts and Copy. Leave provisioning and container place probes alone.

Extend `startup_output_without_a_marker_belongs_to_the_shell` and
`nested_container_channel_refusal_names_the_place_host` in the manager tests. Verify both routes with and without
concrete SSH evidence, the fixed reason alongside status and stderr, private detail and absence of a sentinel from logs
and agent replies. Use snapshot cases for timing, forced binary, overflow and timeout. Contrast silent 255, non-255,
local execution and post-marker failures.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/report-ssh-output-before-exit` record with `cargo xtask records path plan/report-ssh-output-before-exit` and
invoke `agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile
with the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the
record's `notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-report-ssh-output-before-exit-watchdog.json` in the parent directory of the executing checkout, outside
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
`plan/report-ssh-output-before-exit/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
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

- R-XTWEW, R-H3RQE, R-D97SY, R-N62D5 and R-9AFPY keep the 64 KiB scan, private escaped bounded excerpts (128 bytes ahead
  of invocation, 1 KiB in detail, NUL and partial marker handling), skipped-output exclusion, sign-in protections,
  forced-command exception and distinct timeout behavior.
- R-0GZCQ, R-BN9KY, R-07RYQ, R-GZX6D, R-SGMFC, R-PY2WX and R-S0XTZ keep actionable errors, bounds, escaping, privacy and
  stderr evidence.
- R-R73TB, R-V5KSH, R-3WMEJ, R-SD8RV, R-A4PAR, R-YAGP2 and R-0H1RR preserve status categories, place-specific refusal
  and shared route handling. R-6E396 keeps the status-2 fallback narrow.
- R-WAPH7, R-9T0QR, R-FNM4N, R-HJNNB, R-D77PC, R-6Y9YG, R-Z4DX3, R-TJX56 and R-X35DS preserve evidence, stages, retries,
  the one two-second settle window inside the 20-second attempt and cancellation. No wait after overflow.
- R-48XTJ keeps dispatch exhaustive. R-F96FM and R-7WGKD govern separate checks and provisioning. Leave them untouched.
- R-9242Z, R-X0VQ2, R-M7MR8, R-Q7XMP, R-SKZ9H — Preserve bounded evidence, sign-in guidance and child lifetime.
- R-Z8CBT, R-6DFVM, R-8K281, R-NBDPZ, R-K0SBY, R-MX1T3 — Keep private details separate and preserve explicit retry and
  sign-in state.
- R-N7N6P, R-H2BKR, R-V6QWK, R-0GR9Q, R-H9ZJQ, R-EF0DR — Distinguish local routes, socket markers, request failures and
  forced commands without new provider branches.

### Must change

Keep 255 classified as SSH failure and supplement only the generic diagnosis. In
crates/farhelm-helm/src/client/CONTRACT.md R-18MN3 the current summary clause is “Before hello, SSH exit 255 takes
precedence over startup noise, an unmarked reply and unexpected text after the marker (R-V5KSH, R-3WMEJ).” Replace that
clause with “Before hello, SSH exit 255 takes precedence over startup noise, an unmarked reply and unexpected text after
the marker (R-V5KSH, R-3WMEJ). On direct and nested SSH session connections, keep specific SSH failures first. For a
generic 255 also explain output received without a start marker, without quoting it in the refusal.”

The current detail clause is “Both diagnoses outrank any exit except SSH's 255.” Replace it with “Both diagnoses outrank
any exit except SSH's 255. On direct and nested SSH session connections, give any specific SSH failure first, including
a container host's session limit. For an otherwise generic 255 also give the applicable explanation above without
quoting stdout in the refusal. Hosts and Copy keep their separate command evidence (R-D97SY).” Preserve the post-marker
paragraph and existing enforcement citations. This follows #78 and changes no confidentiality boundary. The forced-login
and private command decisions in spec-lore/crates/farhelm-helm/src/client/HISTORY.md and spec-lore/HISTORY.md stand.

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. Agent-visible failure prose can
change where a refusal includes this reason. Check `crates/SHARED/agent-relay.md`, R-85V5V, R-H3RQE and R-XTWEW. Keep
CLI syntax, kinds, disposition and terminal behavior unchanged.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
