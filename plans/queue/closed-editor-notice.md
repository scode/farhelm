# Remove the “back in the editor” message when the agent closes

## Goal

**Retire the returned-prompt notice when the editor disappears.** Reproduce the case where Farhelm returns a prompt to
the editor and the agent then exits. Reuse the existing rule for retiring the message that says the prompt is in the
editor. Test that information about other prompts in history stays accurate. Cover the existing review item
`trailing-closed-agent-leaves-put-back-note`.

## Settled choices

The maintainer chose this specific notice fix after reviewing the history change. The editor can disappear even though
Farhelm still has the draft. Remove the claim about where the prompt is. Keep the draft, the record of any other
prompts, and the existing warnings for work that never made it. Leave the accepted limitation on replacing nonempty text
in one edit alone.

## Implementation outline and acceptance

One focused fix PR. Use the existing GPUI harness in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`. First reproduce
the stale message. Let `put_back_by_a_reconnect` draw the returned prompt and its notice before delivering the exit. An
exit before that draw tests a different case. Check the status line replaces the editor, the claim disappears, the draft
survives and nothing is resent.

In `view.rs`, use the existing `closed()` condition and `put_back_gone` at the closure boundary in `drop_unsendable`.
Exit or Stop, setup failure and loss of the agent’s protocol session count. Simply losing the connection, hiding the
pane or making it inert does not. Retire the claim as soon as the editor disappears, even if a closed snapshot and the
end of replay arrive separately. Keep the live guard on settling outstanding work. A fresh warning naming a dropped
prompt still takes precedence. Preserve unrelated warnings, including named and uncertain sends.

Cover multiple returned prompts with the existing reconnect pattern. Check the actual history, standalone count, reason
where known and missing-file count, including the accessible notice. Keep the count even if the editor is gone. Omit the
standalone notice’s Up hint only while the editor is unavailable due to closure. Test a closed frame before replay
completes and the result after it completes. Keep the existing coverage for delivered and dropped prompts. A kept
attachment chip remains removable as before. Leave focus, menu, text, undo, uploads, history ownership, view parking and
stream settlement alone.

Update R-A70GF in the adjacent CONTRACT.md in this PR. Include closure, the absence of the Up hint on a closed surface
and the priority of a new dropped-prompt warning in the summary as detailed below. Add to the detail “The note also
retires when the closed status line replaces the editor (R-F20D9), even with a kept draft or visible chips. On a closed
surface the standalone count omits the Up hint. A new warning naming a dropped prompt still takes precedence.” End the
last accepted gap with “until the editor empties, a prompt or command clears the note, or the closed status line
replaces the editor.” Link the new tests in its enforcement list. Check nearby comments for the same distinction.

Run the focused direct-agent GUI tests. Amend `releasing/changelog.d/agent-put-back-note-clears.md` while still
unreleased, including its context. Resolve the named feedback file and index entry per
`review_feedback_queue/AGENTS.md`, and remove only the linked TODO including its assignment and effort link.

In the report, say whether a caller can still lose a draft or leave a stale notice by forgetting part of the operation.
Recommend stopping if sharing more would duplicate the editor or obscure timing differences.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/closed-editor-notice` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-closed-editor-notice-watchdog.json` in the
executing checkout's parent directory outside the record. Reconcile an earlier fresh sampler first. Stop it via recorded
handles where possible or its verified status PID before starting your own. Never run two against one file. Record
paths, handles, delivery method and running state in the log and each handoff. Ignore unrelated callbacks.

Run `observe --status <file>` first and `sample --status <file>` second. Sample every 60 seconds with one `--path` each
for checkout root, home, system temporary directory, status directory, session scratch and any additional worktree or
build on another filesystem (restart to add it). Keep default thresholds. Disk alerts below 5 GiB (a quarter on disks
smaller than 20 GiB) or below both 10% and 20 GiB. Memory including cgroup alerts below both 10% and 4 GiB. Expect
another alert at each further quarter lost and one on recovery.

- In Claude Code use paired 30-minute Monitors. Treat every line as a notification. Rearm both on expiry or restart,
  observer first, then check. Unexpected exit is a failure.
- In connected Codex use separate `skillette-codex-wake-on-exit` runs, observer with `--exit-on-event`, then sampler.
  Check and keep working. Acknowledge each matching callback at turn boundaries. Rearm an observer on exit 10. On STALE
  also stop the hung sampler by handle, inspect its output for alerts and restart sampling. Sampler exit is a failure.
  Use owned handles to stop both on close.
- Before real monitoring each session verify with fresh scratch files and `--interval 5` through the same mechanism.
  Prove `--synthetic-alert` delivers ALERT, killing a test sampler by its recorded PID reports exit, and an observer
  started before a `--stall-after 2` sampler reports STALE within two intervals of the missed sample. Stop the test
  runs. If verification fails or neither method is available (including one-shot Codex), log why and use a plain
  background sampler with boundary checks. No timed polling or longer interval.

Run `check --status <file>` after arming, before each workload launch including on resume, on delegate returns, at PR
boundaries and at handoff. ALERT, WORSE or shortage pauses launches. Free owned gated workspaces and caches, wait for or
stop the responsible delegate, and check again. STALE, ERROR, unexpected exit, missing Deno or unreadable data also
pause launches until monitoring works and check passes. Stop hung samplers before restarting. Log unresolved shortages
or repeated startup or read failures as blockers and leave launches paused until the next natural boundary. RECOVERED
and FRESH need only a check. Stop owned monitors at close.

### Scope and delegation

No-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`. If already active, stop
that mode under the repository's explicit no-workhorse instruction. Never send your work to a weaker model or lower
effort. Consider same-model, same-effort agents for independent work where useful, isolating conflicting writes in
separate worktrees or jj workspaces and integrating yourself. Use native agents or `scode-harness-shellout` when the
demanded model is unavailable natively. You own the stack. The required resume check, cold reads of blocks and reports,
spec-compliance and user-facing text reviews in `plans/AGENTS.md`, "Sub-agents this file requires", and the review gate
below retain their own requirements.

Before a substantial departure or another round of repeated repairs to the same component, reassess necessity with a
fresh reader at your own model and effort. Reuse a suitable independent checkpoint. Give the request, decisions,
outline, current diff, proposed change, reason, simpler alternative ruled out and a private findings path. Use this
charter.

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

Keep delegated tasks within the outline. Have agents report new dependencies, checks and incomplete work without
building unapproved mechanisms. Decide in-scope forks including close reuse decisions after reassessment. Remove
unnecessary machinery. Follow the agreed scope if narrowed and remove excluded work and gates. A scope increase,
weakened guarantee or omitted requirement needs an agreed fallback or explicit decision. Neither a review nor the log
grants approval. Continue independent work, then block under step 10 when required. Never ask questions or offer
optional work in conversation. Decide and log or block. Report caveats and possible follow-ups.

### PRs and review

Use `jjstack` and steps 6–11 of "Executing one plan". Build a linear stack of small coherent draft PRs on the step 6
base from `main@origin` or this plan's own resumed PRs only. Stay on that base through delivery. Use
`plan/closed-editor-notice/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work. Avoid
temporary churn. Follow root `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation" and the
instructions for touched paths. Give test reviewers the full test-authoring checklist. Keep tests from changing the
runner's environment. Leave the live installation, website docs and screenshot specs alone. Never edit `plans/` by hand.
Remove the covered TODO in the last PR.

Before finishing each PR require one fresh-context **Opus 5.5 at high effort** reviewer. Supply the actual checkout
root, range or bookmark, acceptance criteria and private findings file. Give this charter. Review correctness including
bugs, missed cases, invariant breaks and wrong behavior against acceptance criteria. Assess design fit, simpler
alternatives and idiomatic code in each language. Write findings to the named file, most severe first, with path, quoted
code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before moving on.

Check claim and push records before each bookmark push. Never mark ready or merge. Done means the open PRs together meet
the goal and latest decision, each through its review gate. Follow step 11 for the whole stack, required wording review
and report, then close per step 12.

Read the linked brief. Report what this increment taught you and recommend the next step or stopping. Leave the brief
and any successor TODO to review.

## Effort

`efforts/direct-agent-prompt-management.md`

## Spec compliance

Use `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 and `.agents/spec-compliance-review.md`,
"Repeating a review". Block for any unlisted change needing maintainer approval. Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected checks.

### Must honor

- R-F20D9 — Keep the closed line distinct from the connecting header.
- R-0HQSX — Keep the transcript and replace the editor on exit, Stop, setup failure or lost protocol session.
- R-0STE1 — Preserve existing startup and lost-session status.
- R-CZFGC — Preserve view parking and closed-run note ownership.
- R-WHJ9X — A dimmed, inert pane alone does not establish closure.
- R-48NJ4 — Retain catch-up order and fault handling.
- R-6A50T — Settle sends from the snapshot, including prompts already delivered or held.
- R-MG4R6 — Use existing exit and session phase meanings.
- R-GTBE3 — Keep input on its own attachment.
- R-HTCR3 — A dropped stream alone does not reset the window.
- R-ATSYP — Preserve host queue, order and take-back behavior.
- R-HCKBW — Keep the existing ordered delivery and refusal interpretation.
- R-ACCKR — Leave the supervisor's queue and drop warnings alone.
- R-DBDAA — Keep the retraction and interrupt guards.
- R-F8PMQ — Preserve the UI-session draft, commands, picks, chips and separate view history.
- R-RBT5F — Do not rewrite user input on refresh.
- R-PFA82 — Retire old UI-session owners on reset.
- R-J76YW — Do not persist edits across a reset.
- R-KD04V — No replay of lost UI edits.
- R-1S9PD — Keep removable chips, independent refusals and the count of files to attach again.
- R-40VYY — Preserve transcript focus and chip navigation on closure.
- R-8GH0R — Keep focus on a drawn element.
- R-EDBS2 — Do not hide file failures or lose attachments silently.
- R-PRYFD — Keep admission limits and visible refusals.
- R-FSQB0 — Keep completion chips and nonblocking uploads.
- R-0GZCQ — Keep actionable failures visible.
- R-97RYH — Do not lose an action silently.
- R-R6TZG — Expose the accurate warning and status to assistive technology.
- R-67S0N — Keep host sentences for notes naming prompts.
- R-BHA03 — Keep the shared escape and isolation element.
- R-TVR0D — Escape host and agent text throughout the surface.
- R-07RYQ — Preserve escaped accessible names.
- R-WZMRH — The uncached surface owns its state and redraw.
- R-48FS7 — Leave shared banners and notice center surfaces with their owner.
- R-P2FZ3 — Render locally.
- R-6A4K7 — Request redraw from the update.
- R-T2TN6 — Verify via automated GUI tests.
- R-4K6V3 — No detached task.
- R-8MRC4 — No threads, sleeps or system clock reads.
- R-G645K — No callback-reachable unwrap or expect.
- R-T7BJX — Flush outside updates and draw before querying.
- R-N05K3 — Use GPUI's seeded scheduler.
- R-HSMRA — Use the existing fake channel and executor time.
- R-RQX27 — No test-dependent production rendering.
- R-F64VS — Preserve the confirmed one-edit gap.
- R-SMCM7 — Distinguish confirmed intent from observed implementation.
- R-48XTJ — No harness or provider special case.
- R-T9XA9 — Leave published release notes alone.
- R-P8XKC — Preserve draft and command identity on return.
- R-7KPFS — Preserve host text typing.
- R-H800G — Keep the draft independent of the store.
- R-M97AP — Reuse the existing notice style.

### Must change

R-A70GF in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`. Routine clarification following the selected TODO.
Keep the remaining text, including the existing rules for setting changes.

- Summary, replace “retires (keeping any count of others in history) when the editor empties (no text or chips), on
  `/clear`, or when an edit or paste ends a walk without chips” with “retires when the editor empties (no text or
  chips), when the closed status line replaces the editor, on `/clear`, or when an edit or paste ends a walk without
  chips (keep the count of others in history, omitting Up while closed, unless a new dropped-prompt warning takes
  precedence)”.
- Detail, after “Uploads still under way do not hold the note.” insert “The note also retires when the closed status
  line replaces the editor (R-F20D9), even with a kept draft or visible chips.” After “rather than clearing the note.”
  add “On a closed surface the standalone count omits the Up hint. A new warning naming a dropped prompt still takes
  precedence.”
- Last accepted gap, replace “until the editor empties or a prompt or command clears it.” with “until the editor
  empties, a prompt or command clears the note, or the closed status line replaces the editor.”

### Concerns

All no. R-3BX7G and R-6D400 leave stream messages, host wire and adoption untouched. R-ZM4W8 and R-QMPWJ leave draft
storage, defaults, restart survival and sessions from older builds alone. R-RDJKN and R-C5698 have no site, feedback,
installer, bundle or update changes. The fragment is draft release copy only. The change affects a desktop notice and
its Up hint. No public interface, format, pinned fixture, CLI, agent terminal, connection, trust, credential,
destructive action or harness/provider branch changes.

## Release note

No release note needed.
