# Indent work summaries in Farhelm sessions

The maintainer compared native Codex to its terminal interface. Replies and summaries compete for the same left edge.
Keep the reply bullets in a straight line. This refines the compact work groups mockup's horizontal placement alone for
every Farhelm interface.

## One desktop PR

1. In the direct agent view, indent a work group's disclosure and label by four terminal cells relative to their current
   positions. Relative to a reply bullet at cell 0 and prose at 2, the triangle sits at 4 and summary at 6. Use the
   current font's cell advance. Include leading, standalone, active, partial, failed and settled groups. Keep other
   rows, including prompts, ordinary notices, separate waits, approvals, replies, tables and ages where they are. No new
   line, color, text, grouping or timing changes.
2. In view.rs use the existing Work header and nested member classification from transcript.rs. Give the entire open
   group the same inset, including the guide through gaps and every nested drawer, retaining existing internal offsets.
   Leave quote indentation independent. Keep the outer row target and tint full width. Inside, let the inset shrink
   continuously to zero before taking space needed for the existing minimum pane layout (320 logical pixels, account for
   existing chrome). Use current layout bounds for all members, including wrapped output, never a previous frame's table
   width. Feed actual remaining room to existing title fitting and text measurement. Preserve one-line summaries,
   failure priority, selectable text, full copied counts without padding, drag geometry, fold identity, scroll anchor
   and follow behavior. No new transcript state or cache.
3. Apply the module contract edit below in this PR.
4. Test measured positions with two replies separated by work, multi-line prose, leading work, live counts to elapsed
   time, split groups, thinking only, partial and amber failures. Open group and child, resize wide to minimum and back
   and zoom with wrapped nested output. Check guide continuity, failure text and exit status, full-row click, drag
   selection and plain copy, keyboard behavior and scroll stability through updates and reattach. Inspect affected GUI
   scenes and update only intentional golden changes per repository rules. Run focused work and transcript tests and
   remove the assigned TODO. Include a clipped drawer with a visible URL and a clipped status. A click must still
   respect the existing clipped-row restriction. Check the full accessible summary at maximum zoom.

Leave the effort brief, Status, direction, existing decisions, review section and new TODOs to plan review. Reassess
scanning multiple updates and recommend the next step or stopping in the delivery report.

## Running unattended

First verify the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a remote
for github.com/scode/farhelm over HTTPS or SSH, optional .git suffix. If not, stop before writing anything, including a
log. Never try an enclosing checkout. Paths are relative to the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”, including its claim and resume checks. After claim, resolve
the absolute path of log.md in the directory from `cargo xtask records path plan/indent-work-summaries` per
`plans/.agents/outside-files.md`. Invoke agent-resumeable there immediately after checkout verification. If it exists,
read it all and reconcile the latest Decisions, actual checkout and GitHub PRs before resuming. Otherwise start fresh.
Keep notes in the record. Log significant choices and alternatives as DECISION as they happen.

Use no-workhorse mode. Never load, follow or invoke scode-galaxy-brain or scode-model-routing. Consider parallel
delegation at your own model and effort for speed, never cheaper or lower effort. Use separate workspaces for
conflicting work. You own integration and the stack. Exempt the resume check, block and report cold reads, spec and
wording reviews required by `plans/AGENTS.md`, “Sub-agents this file requires”, and the independent reviews below. Use
native agents where available and scode-harness-shellout otherwise.

### Resource watchdog

Immediately after resume setup and before delegation run the installed scode-build-goal skill's scripts/watchdog
(resolve with realpath). Follow “Resource watchdog” there for verification, thresholds, delivery and recovery. Use
farhelm-plan-indent-work-summaries-watchdog.json in the executing checkout's parent, outside the record. Watch the
checkout, home, system temp, status directory and session scratch with --path every 60 seconds. Add new filesystems for
builds or workspaces by restarting. Keep default thresholds. Log handles, paths and delivery in every handoff. Reconcile
and stop previous owned monitors before starting your own. Ignore unrelated callbacks.

Prove alert, killed sampler and stale heartbeat delivery with separate five-second throwaway runs per skill. Arm observe
before sample, then check. Claude Code uses paired maximum-duration Monitors rearmed together. Interactive Codex uses
skillette-codex-wake-on-exit for both, observe with --exit-on-event. Acknowledge and rearm events, replace a stalled
sampler after checking its output. If verification fails or callbacks are unavailable, log why and run sample in the
background. Check before each workload launch and at natural boundaries, never poll. Pause launches on shortage or
monitoring failure until check passes. Reclaim only owned finished resources, stop responsible owned work if necessary,
restore monitoring without duplicate writers. Log and block on persistent failure, missing Deno or unresolved shortage.
Stop owned monitors on close.

### Stack and review

Use jjstack for a linear stack of small draft PRs with bookmarks `plan/indent-work-summaries/<nn>-<short-name>`. Start
from main@origin or resume only this plan's own open stack per step 6. Stay on that base. Apply step 9 before every
push. Restructure corrections into their owning PRs including resumed work. Never mark ready, merge or edit plans/.
Follow root AGENTS.md for commit conventions, changelog fragments, tests, documentation and validation.

Before finishing each PR require one independent fresh-context **Opus High** reviewer. Supply the checkout root, range
or bookmark, goal, applicable instructions including the full test checklist when relevant, and a private findings path.
Review correctness, bugs, edge cases, invariants and acceptance criteria, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS
state. Resolve findings before moving on.

Before a substantial departure or another round of repeated repairs, reassess necessity with a fresh reviewer at your
own model and effort. Reuse a suitable checkpoint. Supply request, decisions, outline, current diff, proposed departure,
reason and simpler alternative ruled out. Bound delegates to the approved scope. Have them report unimplemented
dependencies, checks and gaps at handoff. Give the reviewer this charter.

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

Never ask in conversation, even optionally. Decide and log routine forks including in-scope reuse choices. Remove
needless machinery while preserving guarantees. For unauthorized expansion, weakened or omitted behavior or any missing
required approval, continue independent work then block per step 10 with the concrete tradeoff. A log or review cannot
authorize it. Put observations and possible follow-ups in the report. Done when the open draft stack meets the goal and
latest Decisions and each PR passed review. Delivery is a separate closing step.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-P2FZ3 — local two-cell gutter, one-line work, grouped inspection.
- R-F20D9 — preserve status priorities, defaults, durations and full accessible labels.
- R-3WY57 — timing stays on the same rows.
- R-Q52B9 — shared text size.
- R-XJGTX — scale desktop transcript with terminal.
- R-Z6HX9 — copy full summaries and withhold links on cut rows.
- R-NZ6AQ — whole-row selection and copy without gutter.
- R-NFHM0 — painted link hits and movement guards.
- R-W4Y0S — stable independent fold choices.
- R-Q76YA — preserve anchors and following through reflow.
- R-9AFFA — accurate cached geometry, bounded rendering.
- R-Z072P — first visible reply mark and age.
- R-7Q1B1 — keep scrolling stops and click-only folds.
- R-3WZ1J — preserve main pane floor.
- R-4J7VJ — retain hover help.
- R-G9KB0 — input targets the displayed frame.
- R-R6TZG — accessible status.
- R-07RYQ — escaped host text.
- R-TVR0D — escaping throughout transcript.
- R-67S0N — keep host sentences.
- R-7KPFS — typed host values.
- R-BHA03 — common escaping element.
- R-KB6F9 — tracked clipboard.
- R-44AXK — computed widths for repeated text.
- R-A9CWW — flexible children shrink.
- R-T2TN6 — automated verification.
- R-VE9DD — real text for layout tests.
- R-T7BJX — query after frame and flush outside update.
- R-RQX27 — same production and test drawing.

### Must change

R-F20D9 in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` has no current inset requirement. The requested
hierarchy adds this sentence pair to the summary and detail.

> Inset each work summary and its expanded contents together where space permits. Keep reply bullets aligned and
> preserve the narrow-pane failure indication.

### Concerns

- R-3BX7G no wire, framing, snapshot fixture or semantic change.
- R-6D400 no host, adoption or replay changes.
- R-RDJKN no fetching or feedback.
- R-ZM4W8 no persistence, defaults or restart changes.
- R-QMPWJ no changed path or admission of earlier sessions.
- R-C5698 no installer, updater, bundle or release site change.
- CLI and agent terminal unchanged. No connection, credential, trust, consent or destructive action. No harness or
  provider branch.

No prerequisite on link or prompt-strip work. Run the whole-stack review per `plans/.agents/executing.md`, “Executing
one plan”, step 11 and `.agents/spec-compliance-review.md`, “Repeating a review”. Block on an unlisted rule change
needing approval. Verified local wording and spec corrections do not restart ordinary code review, scope review or
unaffected tests.

## Release note

No release note needed.
