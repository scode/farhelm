# Check the current recipe base before promising a container build

## Settled request

- **Check the current recipe base before promising a container build.** Show the same incompatibility as Launch and
  Settings before Ready, first-build advice or old failures. Give active builds, checks and unusable hosts precedence.
  Keep image history for cleanup. From plan `launcher-environments-explain`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/launcher/view/placement.rs`, change the note under Container host. A host can still have
an image after the recipe switches to a Tensorlake-only base. Launch already refuses that combination. Settings keeps
the image's history for cleanup.

In `place_note_words`, resolve the selected name against the pushed recipe catalog on each draw. Use
`ProviderUi::base_refusal`, the same check Launch uses through `recipe_refusal`. Settings' `recipes/places.rs` uses the
same base support decision. Leave that inventory, the helm projection, the draft and launch admission alone. Keep the
status accessible and update the ordering comment. Replace the stale R-2D97P quotation in the test with “R-2D97P covers
the default host, disabled choices and initial build-status check here.”

Keep running work first with any host refusal once, then host or place unavailability. Give an active host check
precedence even if it retains an earlier success. Preserve the initial build-status check and a failed read without a
row. Otherwise show a known incompatibility alone before any historical result or generic absence. Never infer support
from an old image. Without a current recipe to check, keep loading, read errors and a missing recipe distinct and
withhold promises of readiness or a build. A failed place refresh can still supply a retained row for a compatible
recipe.

Extend `crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs` using its fake helm. Change only the selected
recipe's base under the open launcher. Check the accessible note with ready, unbuilt, failed, interrupted and changed
images, including a retained row after refresh failure. Assert no stale advice. Check running preparation, host checks,
both sources of host refusal and a missing place. Switch back to a supported base and verify that the same history and
applicable edit warning return. Keep existing no-selection, removed-host and failed-read cases passing. Run the focused
launcher environment tests and the Settings recipe-place regressions. No matching open feedback item was found. Leave
the separate snapshot cleanup and Rebuild issues open.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/check-container-base-readiness` with `cargo xtask records path plan/check-container-base-readiness` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-check-container-base-readiness-watchdog.json` in the parent directory of the executing
checkout, outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary
directory, status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and
delivery state through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring
failure until remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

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

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/check-container-base-readiness/<nn>-<short-name>`. Restructure corrections into
the owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all
PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-48XTJ, R-0GR9Q, R-H9ZJQ and R-C2J4H keep provider decisions and wording in their exhaustive homes.
- R-88WM4 and R-M6SGN determine compatibility. Unsupported choices stay visible and disabled with a reason.
- R-3PHWN and R-RHA5A identify the selected recipe by name and keep it with its place.
- R-H800G, R-W9HNJ and R-YAEY1 keep pushed data authoritative and distinguish unavailable collections from empty ones.
- R-WVPRC and R-Y8CT1 keep typed per-place history and unfinished work even when the base becomes incompatible.
- R-7Y32C, R-JGP9G and R-S3PE0 preserve Settings' inventory and disabled Rebuild explanations.
- R-CNTV1, R-PD32Z and R-CWJ7Q preserve background checks and reasons a host cannot be used.
- R-6ECXQ, R-CNX5B and R-0YRVA preserve first-build, stale-image and previous-image behavior for supported launches.
- R-1Q83D keeps the edit warning for a compatible recipe even beside a host recheck while the host remains usable. Omit
  it for unsupported bases, running work on the recipe or unavailable hosts.
- R-0GZCQ and R-QXVGM preserve concrete read failures and warning colors.
- R-07RYQ and R-7KPFS keep host names and reasons escaped through host text.
- R-R6TZG exposes the displayed note as accessible status.
- R-T7BJX and R-HSMRA require settled frames and the deterministic in-process channel.
- R-W2PMD, R-RHA5A, R-B0KFE preserve placement and picker behavior.
- R-3PHWN, R-MGEX3, R-MAV0X, R-WVPRC, R-Y8CT1 retain typed history by recipe name and place.
- R-7Y32C, R-JGP9G, R-S3PE0, R-S2K5X leave Settings inventory and actions intact.
- R-EKE6Y, R-PD32Z, R-HGDWZ leave host checks and admission intact.
- R-PQZHY, R-H800G, R-SHJD9, R-ZE775, R-5S7YT, R-W9HNJ, R-YAEY1, R-W1BBG read pushed state and distinguish failed from
  empty reads.
- R-7KPFS, R-BHA03, R-N9C6S, R-V21EK, R-ZXHK1 retain escaped, isolated host text and theme tokens.
- R-07KG1 keeps reads on pushed state.
- R-M56KF preserves the Settings history and Rebuild restrictions.
- R-Y88XN keeps the existing behavior for joining rebuilds.
- R-G645K allows a selection to go missing.
- R-SMCM7, R-F64VS and R-4DGJ9 preserve the confirmed edit warning.

### Must change

In the same PR, update R-2D97P in `CONTRACT/launcher-flow.md` and cite the new regression under `enforced_by`. This
follows from the settled TODO. Keep the host defaults and disabled choices. Add R-88WM4 to `implements_rules` in
`crates/gui/farhelm-gui/src/launcher/CONTRACT.md` alongside R-1Q83D so the launcher routes the existing base rule.

Current summary clause

> a note gives the host's reason or how the chosen recipe stands there, such as ready, building, built on first launch,
> a failed build, not offered, unreadable or still being checked (detail).

Replace with

> the note gives running work, host problems and checks priority. Show a current base incompatibility before build
> history or first-launch advice. Only promise readiness or a build for a known compatible recipe (ordering and read
> failures in detail).

Current detail from “Hosts with unusable Podman” through “still shows.”

> Hosts with unusable Podman are disabled with their reason, and the note says whether the recipe is ready there or
> builds on first launch. Work running on the recipe there comes before anything else the note could say, followed by
> why the host cannot be used, if it cannot (R-CWJ7Q). Otherwise the host's own reason comes first, and then a reason
> the recipe's status carries, such as a failed build, incomplete preparation, an interrupted build or an outdated
> prepared image (R-0YRVA, R-CNX5B), which takes the place of ready and builds on first launch. Without a status for the
> recipe there, the note says that the host doesn't offer the recipe, that the build status couldn't be read, or, only
> until the first answer arrives, that it is being checked. A status kept across a failed refresh still shows.

Replace with

> Hosts with unusable Podman are disabled with their reason. For a chosen recipe, show running work there first and any
> host refusal once, preferring the host's own reason to the place's (R-CWJ7Q). Otherwise give that refusal or an active
> host check priority. Without a status, report a failed build-status read or, only until the first answer, that the
> status is being checked. Next, if the current base cannot run in a container (R-88WM4), say so instead of showing
> build history, rebuild advice or a generic absence. If the recipe is loading, unreadable or missing, explain that
> condition before promising anything about a build. For a supported recipe, use even a status retained across a failed
> refresh. Give its reason (failed or interrupted build, incomplete preparation or stale image) before ready or builds
> on first launch (R-0YRVA, R-CNX5B, R-1Q83D). If a successful read has no status there, say the host doesn't offer the
> recipe.

Keep the last two sentences on no selection and a host no longer listed. The latter is a live condition despite the
history-word warning.

### Concerns

R-3BX7G and R-6D400 are no. Only the desktop's reading of existing facts changes. No wire, version, fixture, host
process, replay or stored snapshot changes. R-ZM4W8 and R-QMPWJ are no. No stored meanings, defaults, restart behavior
or paths needed by running sessions change. R-RDJKN and R-C5698 are no. No site requests, installer, updater, bundle or
publication changes. No CLI, terminal, network, credential, trust or destructive action changes. No new harness or
provider branch. The existing environment and recipe contracts supply the decision. The launcher-flow docs mappings
still apply.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
