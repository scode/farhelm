# Show the agent before the model

The same model can run under different agents. Show who takes the prompt even before the session reports settings. The
maintainer selected this TODO and its linked design.

- **Show the harness first in the Farhelm prompt strip.** Put the green name over the elbow with the logo to its right
  on a tinted background, then Model in the same color as Effort and Permissions. Preserve effort spelling (`xhigh`).
  Follow “Harness identity in the prompt strip” and its mockup. Effort: `efforts/direct-agent-experience.md`.

## What to build

Follow `efforts/direct-agent-experience.md`, "Harness identity in the prompt strip", and
[B2 · Name first](https://snippets.scode.org/s/farhelm-harness-strip/) for the new segment. The replay's timing and
example text are illustrative. Keep the rest of the compact prompt and the Codex selection behavior.

- Start the permanent ribbon with **Codex** or **Antigravity** in bold prompt green on dark green (mock `#20362F`,
  including the point). Follow the name by about 6 px with the existing 15 px sidebar mark in its usual ink. Match the
  adjoining baseline and inset chevron. Align the first letter over the center of the elbow's vertical stroke, about 5
  px in. Keep the readiness elbow in the editor gutter even with a pill. Preserve the caret. No extra label, interface
  suffix, line, action or Tab stop.
- Follow with Model, Effort and Permissions. Use small muted labels and the same normal light terminal foreground and
  weight for all three values. Preserve the supplied spelling and choice IDs, including `medium`, `xhigh` and `High`.
  Omit missing fields and unused joins.
- A picked command with its menu hidden keeps its leading pill and owner. Even a Farhelm command leaves the session's
  identity immediately after the pill. Without settings keep the identity and any applicable fallback hint. Where the
  editor is absent, show the strip once without an elbow.
- Use the known short name once in accessible reading order, even when visually abbreviated or entirely hidden. The logo
  is decorative. Keep the pill's own accessible description independent.

## Implementation outline

Use one desktop PR. The following approach reuses the existing launch and strip paths under
`crates/gui/farhelm-gui/src/`.

1. Extend `direct_agent/view.rs`'s `agent_origin` and `AgentOrigin::of` with an optional short name from the exhaustive
   map in `harness.rs`. Follow the pane's existing keyed session updates, including on first attach, reconnect and
   replacement. Preserve the same session's identity on reconnect. Use the replacement launch immediately, even before
   new settings. Never infer the name from a suffix, settings, a command or another session. Omit the segment and gap
   when unknown. Keep the generic fallback for commands and full names elsewhere. Use the existing mark and ink path and
   shared hover help with its clearance. Missing artwork leaves the name.
2. Pass identity separately through `direct_agent/view/prompt_strip.rs`'s measurement, fit, drawing, empty-settings path
   and accessibility. Include it in any layout reuse key. Measure the bold name, gap, mark and joins once at current
   zoom. Remove the Model special case from `Setting::leads` and weight handling in measurement and painting. Use theme
   tokens and the dark terminal palette in both appearances. Keep host escaping, selected pair precedence, qualifier
   placement, menu and confirmed descriptions intact.
3. Reserve the queue count at the right first. Fit against pane width. Context gets only spare room, losing the gauge
   then the reading before forcing a stack. At 430 px or less or when the row won't fit, put labels over values (about
   37 px vs 24 px at reference size). With no labels keep a single row when identity and hint fit. Keep the logo on the
   right while it fits, then center it above the left-aligned name. Reclaim gaps and decoration, shrink the count and
   shorten the pill as today. Cut long values first within their existing shares, keeping labels whole and room for each
   value. Hide a crowded qualifier visually as today. Next lose the logo, then ellipsize the name, hiding the segment
   last if no recognizable prefix fits. Budget the chosen height for the editor and forms. No third row or horizontal
   scroll.
4. Make both edits under Must change in this PR, update the strip module docs and check enforcement references. Follow
   `AGENTS.md`, "Changelog fragments", independently of the release highlight choice. Remove only the selected TODO.
   Leave protocols, supervisor, storage, launcher, terminal UI, mark assets, website docs and screenshot specs alone.

## Acceptance

Extend `direct_agent/tests/strip.rs` and existing pane render tests. Check both agents with and without settings,
missing effort, unknown model, first attach, reconnect, switching sessions, Replace and a change of agent through
Replace with. Replay a Codex choice during work through Next turn, Checking, confirmation and failed verification. Only
the pair and qualifier change on the ribbon. Check spelling, normal model weight and color, stable identity, full
accessible values and unchanged focus order.

Combine a picked command, `16 queued`, context with and without gauge, long model, open form, closed and inert panes
across cases. Include 320 px at maximum zoom, 429/430/431 px and both sides of the measured fit boundary. Check for
clipping, overlap, stray joins, duplicate marks for a segment, height oscillation and lost answer or draft space. Verify
the accessible name survives visual omission. Compare wide and narrow renders in both appearances with B2 before
accepting golden changes. Run focused strip and affected pane tests, GUI lints and spec checks per `AGENTS.md`, "Tests
and validation".

Stop at this strip. In the delivery report reassess whether the session identity stays clear while a choice is pending
and in crowded panes, what the work taught you and how much to take on next or whether to stop. Leave the brief, status,
direction, prior decisions, review section and any new TODOs to plan review. Later ideas in the effort remain out of
scope.

## Execution and resumption

First verify that the nearest Git worktree or jj workspace containing the session (including a .git file) has a remote
for `scode/farhelm` on GitHub. On mismatch stop before writing anything, even a log, and report that the goal requires a
Farhelm checkout. Never try an enclosing checkout. All project paths refer to the root of the checkout the executing
session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan", throughout. After the checkout check use `agent-resumeable`
with the resolved absolute path to `log.md` in the claimed record printed by
`cargo xtask records path plan/prompt-strip-agent-name` per `plans/.agents/outside-files.md`, "Files outside the
repository". Start fresh if absent. Otherwise read it all and reconcile with VCS, GitHub, open PRs and Decisions before
resuming at the recorded point. Use the step 7 independent resume check.

Use `jjstack` for one reviewable draft PR on the step 6 base, starting on `main@origin` or resuming this plan's own open
PRs only. No prerequisite. Use `plan/prompt-strip-agent-name/01-agent-name` and the same numbered naming convention if
restructuring. Keep a linear stack, fold corrections into their owning PRs including resumed ones, avoid intermediate
churn and stay on the step 6 base through delivery. Follow `AGENTS.md`, "Conventional Commits". Check the claim and push
records per step 9 before each bookmark push. Never mark ready, merge or edit `plans/`. Only the queue script moves
state.

Work unattended. Never ask anything in conversation, even optional questions or offers. Decide routine forks within
scope, recording major choices, reasons and alternatives as DECISION when made. Remove unnecessary proposed machinery
where the requirements still hold. A material expansion, weaker guarantee or omitted requirement needs an agreed
fallback or decision. Continue independent work, then block per step 10 with the tradeoff if unresolved. Logging and
review cannot grant permission. Apply any scope reduction to code and validation too. Put things to know and possible
follow-ups in the report.

### Resource watchdog

Immediately after the resume protocol and before any delegation start your own Deno watchdog. Resolve `scripts/watchdog`
beside the installed `scode-build-goal` skill with realpath. Use `farhelm-plan-prompt-strip-agent-name-watchdog.json` in
the executing checkout's parent per `plans/.agents/outside-files.md`. Log handles, mechanism, paths and running state at
handoffs. Reconcile a fresh heartbeat first, stopping previous monitors via recorded handles or the verified prior
sampler pid from that file if necessary. Ignore callbacks you didn't arm. Stop owned monitors at close.

Sample every 60 seconds with `sample --status <file>` and one `--path` per checkout root, home, system temporary
directory, status directory, scratch and any extra worktree or build filesystem (restart when adding one). Use defaults.
Disk alerts below 5 GiB (a quarter on volumes under 20 GiB) or below both 10% and 20 GiB. Memory including cgroup limits
alerts below both 10% and 4 GiB. Further quarter losses and recovery are reported.

- Claude Code uses two 30-minute Monitors, `observe --status <file>` first, then sample. Act on each line. Rearm both
  together on expiry, then check. An exit is a failure.
- Interactive Codex uses skillette-codex-wake-on-exit for separate runs, `observe --status <file> --exit-on-event`
  first, then sample. Record IDs and directories, check and keep working. Callbacks arrive at turn ends. Acknowledge
  owned callbacks. Observer exit 10 means an event or stale heartbeat. Rearm the observer, stop a stale sampler via the
  helper, inspect its stdout for missed alerts, restart it, then check. Sampler exit is failure.
- Each session first prove delivery on fresh scratch files with `--interval 5`. Verify ALERT from `--synthetic-alert`,
  exit on killing the test sampler via its recorded pid, and STALE within two intervals of the missed sample with
  `--stall-after 2` and observer first. Stop test runs. If unavailable, one-shot or verification fails, log why and
  sample in the background with boundary checks only. Never poll or slow sampling. Missing Deno pauses launches.
- Run `check --status <file>` before launches including on resume and at boundaries (returns, PR completion, handoffs).
  On ALERT, WORSE or shortage pause launches, reclaim owned gated worktrees and caches and wait for or stop the
  responsible delegate. On STALE, ERROR, exit or unreadable data pause and restore monitoring, stopping a hung sampler
  before replacement. Check again including on FRESH or RECOVERED. Resume launches only after success. Log an
  unrelievable shortage, repeated death before first sample or persistent unreadability as a blocker. Retry failed
  monitoring at the next natural boundary.

### Delegation and review

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never hand implementation to a weaker model or lower effort. Consider same-model, same-effort
help when faster at equal quality, isolating concurrent writers in separate worktrees or jj workspaces and integrating
their results yourself. Own the stack. Use native agents or `scode-harness-shellout` when the exact reviewer or delegate
is unavailable natively. Exempt the required resume check, Blocked and report cold reads, spec review, user-facing text
review and monitor checks under `plans/AGENTS.md`, "Sub-agents this file requires". Keep their prescribed routing.

The maintainer chose **one fresh-context Opus high reviewer** before finishing each implementation PR. Give the reviewer
the runtime checkout root, range or bookmark, goal and acceptance criteria, a private findings path and the full
test-authoring checklist per root instructions. Require this charter without another review skill.

> Review for correctness including bugs, unhandled cases, broken invariants and behavior against the goal. Check design
> fit, simpler alternatives and idioms of the languages involved. Write findings to the named file, most severe first,
> giving file, quoted code, fault and smallest fix. Edit nothing else and touch no VCS state.

Address findings before moving on. Before substantial departures or another round of repeated fixes to a component,
reassess necessity with a fresh reader at your model and effort. Reuse a suitable independent checkpoint. Supply
request, decisions, outline, current diff, proposed departure, need and simpler alternative ruled out. This includes
unplanned duplication or generalization. Bound delegates to the outline and have them leave unapproved mechanisms
unbuilt, reporting dependencies, checks and gaps on return. Decide and log close in-scope reuse calls after review.
Apply the unattended boundary above. Give this charter.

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

The goal is met when the open draft stack implements the acceptance criteria, every PR has passed review and the latest
Decisions are satisfied. Then finish under steps 11 and 12, including any applicable wording review, delivery and close.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Run the whole-stack review once at step 11 of `plans/.agents/executing.md`, "Executing one plan". Apply
`.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec corrections do not restart
ordinary review, scope reassessment or unaffected runtime checks. Block on any unlisted rule change requiring the
maintainer unless Decisions cover it.

### Must honor

- R-QHC43, R-F20D9 retain all other clauses, in particular the choice pair, pill, label widths, count, accessible
  descriptions, fit and height budgets.
- R-P2FZ3, R-0STE1, R-X7A0R, R-0HQSX retain the readiness elbow, steady block, experimental cues and closed surface.
- R-3VV6W, R-ATSYP preserve queue count and spare-only context, including its hidden accessible counts.
- R-N40W8, R-YC4WY, R-7Q1B1 preserve visible answers, guards and form room.
- R-Q52B9, R-XJGTX, R-WNZFC keep terminal sizing and short-pane compaction.
- R-P8XKC, R-51AQN keep hint eligibility, command ownership and confirmed versus selected settings.
- R-40VYY, R-Q76YA keep focus and transcript placement through reflow.
- R-BN9KY, R-07RYQ, R-TVR0D, R-67S0N, R-7KPFS, R-BHA03, R-3K9DF, R-V21EK, R-N9C6S preserve escaped isolated host
  sentences and raw IDs.
- R-R6TZG, R-DQXPF, R-01W00 keep spoken status and mark help aligned.
- R-7WYCK, R-2PSBB, R-F4JWS, R-T3YQ8, R-AVV1M, R-FF25S, R-GXHZE, R-42WBP, R-KYSGE use ordinary shared hover help.
- R-3WZ1J, R-M5CSB, R-ZXHK1 preserve pane floor, theme tokens, dark terminal and golden coverage.
- R-48XTJ, R-Q543M, R-3WZXD, R-H800G, R-B37QE use exhaustive GUI answers on the current keyed launch.
- R-J5DDH, R-SXBM3, R-H7K1G, R-FHFW5, R-QK6P5, R-VXX1F rebuild from current data and distinguish the replacement
  session.
- R-WKWRY, R-T2TN6, R-1CA9Z, R-G645K, R-F8C4B keep GUI checks and established owners.
- R-RQX27, R-T7BJX, R-VE9DD, R-44AXK, R-A9CWW use production layout, measured widths, shrinkable children and rendered
  real-text tests.
- R-SMCM7, R-F64VS, R-4DGJ9 preserve the confirmed decisions outside the selected change.
- R-K9N6P Use existing supported information only.
- R-QDBET Keep the implementation in the Rust workspace.
- R-5HAG9 Keep runtime code Rust-only.
- R-STXSN Keep product and module requirements consistent.
- R-765KA Retain narrow exceptions where they apply.
- R-569FE Preserve defenses against agent output.
- R-VVQ91 Take identity from this session's launch.
- R-B9WN9 Keep the structured prompt confined to direct agents.
- R-G77EW Preserve terminal mode.
- R-KZ1EX Keep each mark's ordinary ink.
- R-M1C7C Keep mark color independent of activity and permissions.
- R-AVK7G Preserve selected-row ink elsewhere.
- R-SEM24 Keep full launch information in the row hover.
- R-X68AF Keep live values separate from launch requests.
- R-7V91N Preserve control sizing outside zoomable text.
- R-H7VBZ Keep Codex selection phases, steer and queue shortcuts.
- R-JQ5EK Preserve the Codex direct launch identity.
- R-GXK7M Preserve Antigravity's full type name outside this short label.
- R-3CZP5 Preserve the current mode's availability test.
- R-2S4A6 Keep agent type stable over Restart.
- R-E8RX5 Respect launch immutability outside Restart with.
- R-PHAQ3 Read the published replacement launch after Restart with.
- R-4J40Y Include the open row outside the query.
- R-CTQCG Allow a temporarily missing row on a cut host list.
- R-WSGMQ Preserve approval coverage and keyboard access.
- R-GB343 Leave terminal and shell surfaces alone.
- R-CZFGC Respect the retained session and inert lifecycle.
- R-MVNCQ Keep the launch-based experimental notice.
- R-3G09N Use shared tooltip ownership.
- R-S87Y5 Keep help bounds current.
- R-MGBQ4 Preserve placement edge priority.
- R-D37B0 Preserve window deactivation behavior.
- R-8GH0R Keep the drawn focus owner.
- R-C6Q1P Retain session focus home.

### Must change

Both edits follow directly from the selected TODO and B2 brief. Neither required a separate confirmation. Edit the
following spans in the implementation PR, preserving all other requirements.

In `CONTRACT/direct-agents.md` (R-QHC43) in the summary after “The prompt strip shows a pill naming a pick when the menu
isn't drawn.” insert “After any pill, lead with the session's short agent name when known, even before settings arrive.
Keep that identity accessible once in full even if hidden (mark and fit in detail).” Replace “In order, show **Model**,
**Effort** and **Permissions**.” with “After any pill show the session's short launch agent name when known, with its
mark where available and space permits, then **Model**, **Effort** and **Permissions**. Keep the full known name
accessible once even when shortened or hidden (R-F20D9).” Replace “where the settings don't fit on one row” with “where
the complete strip excluding optional context doesn't fit on one row”.

In `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (R-F20D9) in the summary replace “It fits its pane by moving
labels above values, then cutting values after a picked command's name (detail).” with “Lead the permanent ribbon with
the known launch agent, after any picked command. Use bold prompt green on dark green for the name, with its decorative
mark where available and space permits. Keep the full name accessible once even when hidden. Give Model, Effort and
Permissions the same normal terminal foreground and weight and keep supplied spelling. Stack labels above values before
cutting the pill and then values. Drop the logo before shortening or hiding the name last (detail).” In detail replace
“The settings follow” with “The known session agent follows any pill even without settings, then the available settings
follow”. Replace “Keep the model green.” with “Use the same normal terminal foreground and weight for all three values.
Keep supplied spelling. Give the short agent name bold prompt green on a dark green segment including its point, with
the decorative sidebar mark in its usual ink to the right. Align the first letter over the elbow when present without a
pill. Keep the elbow in its gutter with a pill. Keep any applicable fallback hint beside the agent.” Replace “Everything
on the strip fits a 320 px pane at the largest text size, in one row or in labels over values.” with “Fit even at 320 px
and maximum text size in one row or with labels above values. When tight move the logo above the name. After the
existing cuts omit the logo, then ellipsize the name, omitting its segment if no recognizable prefix fits. Keep the
known name accessible in full.”

Record the decision for both IDs in `spec-lore/HISTORY.md`. Different agents can run the same model. The launch
identifies the session's agent before settings arrive, so the name takes the model's former emphasis. The pill still
identifies the command owner.

### Concerns

- R-3BX7G and R-6D400 — No wire, protocol, default, snapshot, negotiation, adoption or replay changes. Only desktop
  pixels and accessible presentation change.
- R-RDJKN — No website fetch or feedback change.
- R-ZM4W8 and R-QMPWJ — No persistence, restart survival, old session inputs, paths or running session update
  requirements change. Use existing launch data.
- R-C5698 — No installer, updater, Mac bundle or release site layout change.
- No CLI or agent terminal changes. The desktop owns the strip.
- No new connections, credentials, trust, permission decisions or destructive actions. Permissions is a displayed value.
- No provider branch or agent branch in shared code. Use the exhaustive GUI map under R-48XTJ.

## Release note

No release note needed.
