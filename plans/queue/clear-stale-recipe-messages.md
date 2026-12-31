# Clear obsolete recipe messages after import

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7217. They are the scope of this plan.

- **Restored recipes.** Previous errors can tell you to delete a restored recipe again. Clear settled recipe messages in
  Settings and New sandbox when import succeeds or may have succeeded. Keep them on cancellation or definite refusal. An
  uncertain import can lose a useful error, but retrying can show it again. Close the existing finding with this fix.
  From plan `import-waits-for-recipe-delete`.

## Proposed implementation and verification

One GUI PR. In settings/transfer.rs use imported’s may_have_replaced branch before dialog updates, even if the page is
gone. Remove settled Key::Recipe results from shared Operations failures and notify both views. Include structured
recipe users and absent names, since an import can restore them. Leave pending work, later replies, other keys, build
history and import and deletion guards alone. The existing single-name cleanup misses absent names. Correct the lifetime
comment in settings/recipes/editor/leaving.rs.

Extend the queued Delete 504 case through a same-name replacement with a missing snapshot. Verify the rendered result in
Settings and New sandbox, which share recipe_work. Exercise success, lost reply or possible server commit, cancellation,
definite refusal and unsent request in the transfer tests. Resolve imported-recipe-old-warning.md with the fix.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/clear-stale-recipe-messages` after claiming. Follow plans/.agents/outside-files.md. If it
exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record consequential
decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-clear-stale-recipe-messages-watchdog.json` in the executing checkout's parent, outside the record. Follow
that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log handles,
delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier sampler
via its recorded handle or verified status PID before replacing it.

Prove delivery on fresh scratch files at five-second intervals with synthetic alert, sampler death and a stall after two
samples. Stop the trials. Start observe before sample. In Codex use separate skillette-codex-wake-on-exit runs with
--exit-on-event on observe. Acknowledge and rearm on events. In Claude Code use paired 30-minute Monitors and rearm both
together. If unavailable or verification fails, log why and run sample in the background with explicit check at launches
and boundaries. Without Deno pause launches. Sample every 60 seconds at default disk and memory thresholds. Watch
checkout, home, system temp, status directory and scratch. Restart with any additional filesystem used for worktrees or
builds.

Run check immediately, before each workload and at boundaries. Pause launches on shortage or monitor failure. Address
alerts by freeing owned finished work or stopping the responsible worker. Recover dead or stale monitors without
duplicate writers, check again and resume only when healthy. Log unresolved failures and follow the skill's retry
limits. Stop owned monitors at close.

### Scope and review

The requested behavior and the rules below bind the work. The outline is a proposal. Resolve routine choices within
scope and log them. Remove needless machinery. Before a substantial departure, or another round of repeated fixes to one
component, get a fresh independent reassessment at your own model and effort. Supply the request, decisions, outline,
current diff, proposed departure, reason, rejected simpler alternative and private findings path. Use this charter.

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

Keep delegated work within the outline. Have delegates report dependencies and incomplete work before building any
unapproved mechanism. Continue independent work. A scope expansion, weaker guarantee, dropped requirement or decision
only the maintainer can make without an agreed fallback requires blocking under plans/.agents/executing.md step 10.
Never ask in conversation, even for optional work. Put observations and possible follow-ups in the report. Neither a
review nor the log authorizes a change.

Use jjstack for a linear stack of small reviewable draft PRs. Follow plans/.agents/executing.md steps 5–12, starting on
main@origin or resuming this plan's own rebased stack. Stay on that base. Use
`plan/clear-stale-recipe-messages/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections. Keep
claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-5YFKT, R-YBFYG — retain all other transfer resets, reporting, modal behavior and task ownership.
- R-818J3 — guard both press and confirmation against unanswered recipe Delete, including after reopening.
- R-NR1D5 — recipe Delete can outlive Settings. Transfers block closing.
- R-EV4ZQ, R-6EQWQ — keep section-switch state and existing page refusal handling.
- R-D49ES, R-4PAGG, R-2805S, R-1Q5TH, R-GYPW2 — preserve consent, Cancel, modal isolation and question lifetimes.
- R-Q69SB — keep the existing separate Always update reset.
- R-9VCZC, R-68T9A — no automatic save retry or treating a refusal as saved.
- R-BVTTT, R-B0KFE, R-X40DV — keep build work, refusal and Retry shared and preserve launch controls and focus.
- R-7Y32C, R-M56KF, R-1927H, R-S2K5X — leave pushed status, pending cleanup and catalog errors alone.
- R-KF51V, R-H6N07, R-G6YCY, R-6ZTX0 — preserve deletion, cleanup, refusal, retry and leave rules.
- R-PFA82, R-1ASHS, R-6HJWY, R-TS3PM, R-1ZM6T — retain completion ownership until settlement or UI reset.
- R-B403W — no lost-reply reconciliation.
- R-RY5HT, R-JXQ38, R-4NHYT — typed keys and outcomes, never error text matching.
- R-NY4Y2, R-H800G, R-1CA9Z, R-F8C4B, R-6A4K7 — one notifying owner, no private copy.
- R-T2TN6, R-N05K3, R-T7BJX, R-HSMRA, R-RQX27 — deterministic GUI tests using the same production path.
- R-KJ5VF — Share recipe operation state across both surfaces.
- R-0GZCQ — Surface new failures and uncertainty.
- R-R73TB — Keep the existing import outcome classification.
- R-S6GA7 — Leave accepted server work running.
- R-48XTJ — Keep shared handling provider-independent.
- R-V4FJX — No extra background flow.
- R-NS0X3 — Preserve draft handling during Delete.
- R-9BKQW — Keep launcher guidance, draft and focus handling.
- R-M101V — Preserve the current refusal's full list of blocking hosts.
- R-045QW — Preserve build concurrency.
- R-CC2S1 — Preserve configuration replacement and blockers.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

- CONTRACT/settings-and-preferences.md R-5YFKT. Current summary and detail “Reset and covered or interrupted imports
  follow R-YBFYG and R-818J3.” Append in both places “If import succeeds or may have replaced the configuration, clear
  earlier messages from settled recipe operations in Settings and New sandbox, even if Settings has closed. Cancellation
  and definite refusal leave those messages alone.” In detail add “An uncertain import can therefore hide a useful
  error. Retrying the recipe operation can show it again.”
- crates/gui/farhelm-gui/src/settings/INTERNALS.md R-YBFYG. Current summary ends “an import that may have committed
  resets every other lazily made section and the shared choices that save at once.” Append “Before closing the question
  in that case, clear settled results on all recipe keys even if the page has gone. Leave pending work and other keys
  alone. Cancellation and definite refusal clear no recipe results.” Current detail “This device's own App switch is not
  part of an import and stays.” Append “Apply the recipe reset in R-5YFKT before closing the question, independently of
  the page's lifetime. Include names absent from the catalog, since an import can bring them back. Keep pending work and
  results on other keys.” Add the resulting test references to both rules.

### Concern checklist

- R-3BX7G — No wire or negotiation change.
- R-6D400 — No host, replay or checkpoint change.
- R-RDJKN — No release-site fetch or feedback change.
- R-ZM4W8 — No persisted state, file, schema, snapshot fixture, default or restart change. Only transient GUI records.
- R-QMPWJ — No running-session path or resumed conversation change.
- R-C5698 — No layout, installer, updater, bundle or publication change.
- CLI and agent terminal — No. GUI messages only.
- Connection, credentials, trust, destructive action or consent — No. Existing import and Delete authorization
  unchanged.
- Harness or provider branches — No. Classify by operation key.
- Short UI operations — Existing modal transfer blocks queued input, page changes and closing from the press through
  result. The guards refuse conflicting work in both orders. Clear synchronously in completion before the question
  closes. Preserve cancellation and the separate long-running cleanup and build lifetimes.

## Release note

No release note needed.
