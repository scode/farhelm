# Protect queued prompts when browsing history

## Goal

**Keep the agent’s `/clear` selected across prompt history.** Pick the agent’s `/clear`, hide the menu by shrinking the
available space, then go up into history and back down. Preserve the choice and test that Enter can’t silently run
Farhelm’s `/clear` and discard queued prompts. Cover the existing review item
`trailing-history-walk-hidden-slash-drops-pick`.

## Settled choices

The maintainer chose this as the next step for prompt history. A hidden highlight still identifies the command the user
chose. Use the existing refusal when the restored draft conflicts with that choice. The fix covers both ways back to
that draft described in the review item. Leave unrelated notices and editor behavior alone.

## Implementation outline and acceptance

One focused fix PR. In `crates/gui/farhelm-gui/src/direct_agent/view.rs` check the reported sequence against the current
history entry and draft-saving paths. In the adjacent `tests.rs` use the existing GUI fixtures for a hidden menu and a
history walk. Establish an actual host-held prompt with `queue_updated` or `holding`. A send still in flight can keep
the old view alive when switching sessions. With a prompt queued, highlight the agent's `/clear` with the arrows over a
typed `/clear`, actually hide the menu for lack of room, then press Up and Down. Prove the walk happened, the menu
stayed closed, and Enter asks for a fresh choice using the existing refusal, keeping text, attachments and queue intact
and sending neither command. Also exercise saving the displaced draft partway through the walk and recreating the view,
for example by removing a chip before leaving the view. Verify the same protection after restore. Show regression
against the old behavior.

At the start of a real walk preserve the row identity with the original text before closing the menu. Use the live menu
state in `DirectAgentView::browse` to distinguish an automatic close from a dismissal. Reuse `shown_pick`,
`Browse::lost` and the existing restoration and saving paths (`Browse::show` and `Browse::kept`). Preserve an existing
lost pick and completion semantics. A highlight alone never completes a command. Never attach the pick to the recalled
text. Keep intact recalled prompts, Tab completions, explicit dismissal, ordinary typed `/clear` and fresh edits working
under existing rules. Retain the existing GUI tests. No menu redesign, new strings, change to focus, paste, undo,
uploads, send logic, or notices after exit.

Make the two module wording corrections listed under “Must change” in this PR. Remove the covered feedback file and
index entry in the fixing PR per `review_feedback_queue/AGENTS.md`, narrowing only if a distinct part remains. Reassess
whether entry or exit can still lose a draft or leave a stale notice. Stop before any wider editor work.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/hidden-clear-history` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-hidden-clear-history-watchdog.json` in the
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
`plan/hidden-clear-history/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work. Avoid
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

- R-51AQN — Preserve row identity and automatic-close refusal, including the partial filter, without converting a
  highlight into a completion.
- R-F8PMQ — Save and restore only the displaced draft's pick. Discard it when appending that draft to prompt history.
- R-P8XKC — Enter respects distinct typed, completed, recalled and conflicting lost picks.
- R-QHC43 — Keep built-in precedence on an ordinary typed name and agent identity on an explicit pick.
- R-ATSYP — Only the host owns the queue.
- R-119V8 — Never request a new conversation during the refusal.
- R-BWGME — An authorized clear still discards held prompts on a ready run.
- R-A70GF — Keep returned-prompt notices and settlement unchanged.
- R-CZFGC — Preserve surface ownership on switches.
- R-1S9PD — A walk does not own chips. Keep current attachments with the saved draft.
- R-67S0N — Preserve the spelling of restored command names.
- R-3K9DF — Only an intact name written by Farhelm can recover its advertised raw value.
- R-TVR0D — Preserve escaping on the agent surface.
- R-07RYQ — Keep host text escaped in the GUI.
- R-K1HWE — Arrows still walk history under the existing key handling.
- R-DBDAA — Preserve Escape and Ctrl+C priority.
- R-40VYY — Leave editor focus alone.
- R-7Q1B1 — Preserve Tab and Shift+Tab behavior.
- R-N40W8 — A draft still rules out plain permission-answer keys.
- R-Y35VV — Leave keys with the prompt editor.
- R-9GM3R — Hover never redirects the keyboard choice.
- R-JARBF — A menu short of space remains open while hidden.
- R-RWZ0K — Closing the popover does not move focus.
- R-X9JFN — Keep the never-focus popover.
- R-35JH4 — Restoration never opens a layer.
- R-G9KB0 — Preserve the user's target across the walk.
- R-P2EH0 — Preserve an explicit arrow choice scrolled out of view in a drawn menu.
- R-YT23K — Early input never bypasses named guards.
- R-DT3YT — A request uses the shown target.
- R-TS3VJ — Preserve shown-frame checks.
- R-2TZ5M — Refuse an unavailable target without substituting a new one.
- R-H800G — Keep the draft in local UI state.
- R-PFA82 — A UI reset discards its former owners.
- R-J76YW — A remount within the UI session differs from reset.
- R-KD04V — Never restore the draft across reset.
- R-569FE — Prevent accidental substitution of a destructive command.
- R-KJ5VF — Both restoration paths give the same behavior.
- R-0GZCQ — Show the existing actionable refusal.
- R-T2TN6 — Verify the regression without a human.
- R-T7BJX — Flush effects outside window updates and draw before querying.
- R-HSMRA — Keep fake ordered channels and executor time for deterministic tests.
- R-RQX27 — Exercise production behavior.
- R-VE9DD — Use real text for layout-dependent tests.
- R-FSQB0 — Keep chips independent of recalled text and uploads independent of typing.
- R-R6TZG — Prevent accidental discard and keep the existing actionable, accessible refusal.
- R-1AA63, R-RBT5F — Preserve keyboard selection, focus and the editor's draft.
- R-1CA9Z, R-F8C4B — Use the existing GUI owners and in-process fixtures with real layout, flushed effects and no
  alternate production path.

### Must change

These wording corrections follow directly from the requested behavior and the existing automatic-close and completion
rules in R-51AQN. They require no new approval. Apply them in the fixing PR.

- crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-P8XKC. In the summary replace “a pick lost with the editor or a
  remade view never authorizes `/clear`” with “a pick lost when the editor goes, the view is remade or a history walk
  closes a hidden menu never authorizes `/clear` in its place”. In detail replace “with the menu closed by the editor
  going, and after the view is made again, R-51AQN governs the pick it lost” with “when the editor goes, the view is
  made again or a history walk closes a hidden menu and restores the draft, R-51AQN governs the pick the menu lost”.
  Also replace the summary parenthesis “(but a Tab-completed agent command acts as a click on its row, and a recalled or
  put-back submitted prompt stays a prompt, until its leading name is edited: see R-51AQN)” with “(Tab-completed agent
  commands and recalled or put-back prompts normally go to the agent while the name stays intact, with exceptions for
  other picks, withdrawals and Farhelm's model or effort choices in R-51AQN)”. No history change.
- crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-F8PMQ. In detail replace “or a pick it lost when it closed with
  the editor” with “or a pick it lost when the editor went or a history walk closed the hidden menu”. The summary
  already keeps the menu choice with the set-aside draft. No history change.

### Concerns

- R-3BX7G — No. No wire, fixture, message, framing or version change.
- R-6D400 — No. Host processes, replay and checkpoints are untouched.
- R-RDJKN — No. No release-site, web or feedback interaction.
- R-ZM4W8 — No. Only in-memory UI-session state, no new durable format or default.
- R-QMPWJ — No. Older sessions supply the same inputs, and no reachable path moves.
- R-C5698 — No. No installer, updater, Mac bundle or release artifact change.
- No change to what another version reads or accepts or what survives an app, helm or supervisor restart. No change to
  CLI teaching or terminal output. No new connection, credential, trust decision or destructive action. The existing
  destructive action is refused for the conflicting pick. No harness or provider branch.

## Release note

No release note needed.
