# Derive screenshot comparisons from the reference catalog

## Settled request

- **Derive screenshot comparisons from the reference catalog.** Include every golden automatically. Keep optional titles
  and old-interface pairings, reject stale overrides and repair the Notifications, host Permissions bottom and
  Tensorlake SSH key Command copied scenes. From plans `settings-pages-keep-edits`, `menus-and-help-stay-clear`.

## Implementation and acceptance

In `scripts/gui-screenshot-batch.py`, use `goldens_tool().read_manifest` and expand the list in `load_scenes` for both
capture and page. Get each distinct name by stripping the platform and the final theme suffix. Keep embedded double
hyphens. Produce one deterministic `golden-<name>` section per name, including every platform and theme the manifest
lists. Keep the existing failure reporting for missing pictures and missing themes.

Treat `foundation_goldens` in `docs/gpui/screenshot-scenes.json` as optional overrides. Keep existing titles and old-app
pairings. Default to the name and no pairing independently. Reject malformed, duplicate and obsolete overrides, unknown
references and section ID collisions including automatically added names. Keep app scenes, reference coverage, ported
flags and size checks independent. Leave `crates/gui/farhelm-gui/tests/goldens.txt` and the pictures alone.

Reproduce and repair these app scenes through the existing bridge. Run their shared start groups in order, including
setup and the following transitions. Check actual pictures at narrow and wide sizes in both themes. A successful text
wait alone cannot show whether the subject was clipped.

- `app-settings-notifications` must reach Notifications and show the default Sounds controls. Wait for something visible
  on arrival even if ntfy is below the fold. Keep the title accurate.
- `app-host-settings-dialog-end` must reach Permissions and scroll the body to the bottom before relying on the last
  switch or its help. Show the end of the local-network help above the footer. Check the following Remove scene still
  leaves Settings correctly.
- `app-settings-tensorlake-ssh-key-copied` must show “Command copied” after copying the generated command. Leave room
  beneath Copy before pressing it and capture promptly while the confirmation is visible. Use the existing status
  element where useful. Do not lengthen the app timer or drop a variant.

Extend `scripts/test-gui-screenshot-batch.py` and run it. Replace the missing-override rejection with a fixture that
adds a manifest-only name and follows it through loading, fake capture, page, counts and touched ordering. Exercise
optional metadata, stale and duplicate entries, generated ID conflicts and multi-platform coverage. Check the committed
list against the manifest without pinning a count. Update `docs/gpui/screenshot-batch.md`, `.agents/validation.md` and
`.agents/run-all-tests.md` in this PR. Remove the covered TODO. No open feedback file was identified for these fixes.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/derive-screenshot-scenes` with `cargo xtask records path plan/derive-screenshot-scenes` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-derive-screenshot-scenes-watchdog.json` in the parent directory of the executing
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
step 6 base through delivery. Use `plan/derive-screenshot-scenes/<nn>-<short-name>`. Restructure corrections into the
owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all PRs
drafts. Never mark ready or merge.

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

- R-T2TN6 preserves automated GUI verification.
- R-CFZV1 uses the real app, helm and supervisor with fake agents for end-to-end checks.
- R-12NBF keeps the automation bridge out of shipped builds and devbuilds.
- R-SKSR3 keeps the bridge socket in a private 0700 directory.
- R-JZ3D1 keeps run ownership confined to the harness's own run.
- R-6HKFY allows one tooling run at a time per checkout.
- R-T9XA9 leaves published screenshots alone.
- R-VE9DD requires checking clipping with the real text system.
- R-HVJ4R gives the requested test size precedence over the saved frame.
- R-ZXHK1 preserves the independent rendering check for component and dialog goldens.

### Must change

None. The manual inventory requirement lives in the script, tests and batch guide. No product promise changes.

### Concerns

R-3BX7G and R-6D400 — no wire, host, adoption or checkpoint changes. R-ZM4W8 and R-QMPWJ — no runtime data, restart,
session or upgrade effects. Only the checkout's scene metadata gets optional fields. The golden manifest and capture
record formats stay intact. R-RDJKN and R-C5698 — no site, feedback, installer, updater, bundle or release changes.

No agent CLI, terminal, public Rust API, protocol, database, outbound connection, credential, trust, destructive action
or harness/provider dispatch changes. The scenes use the existing test bridge (`SHARED/test-automation-bridge.md`)
without changing its interface. The scripts and GUI retain their existing ownership and participation. No product part,
mapped website guide or shared contract needs editing.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note needed.
