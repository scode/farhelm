# Keep drafts safe when leaving prompt history

## Goal

Settle drafts consistently when leaving prompt history. Give the shared decisions on each exit from direct-agent history
one owner. Test draft restoration, history order, command identity and returned-prompt notices without opening a window.
Keep the GUI regression tests. Stop before moving the rest of the editor.

## Settled choices

The maintainer permits a behavior change only for demonstrated drift in the exact rule being consolidated. Correct it
here in a focused fix PR with a regression test and evidence for the intended behavior. Existing spec and approval
requirements apply. Preserve everything else. Report unrelated bugs separately.

## Implementation outline and acceptance

One narrow extraction and tests in the existing direct-agent GUI module. Consolidate history exit decisions around
`end_history_walk` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`. Past newest or history lost restores the draft
without adding a history entry. Editing recalled text keeps the edit, saves a nonempty displaced draft exactly once in
order and preserves command identity only as justified. Cover Ctrl+C, send, deferred paste, setting commands that empty
the editor, attachments and returned-prompt notices. Exercise shared decisions without a window. Keep actual editor
mutation, undo, focus, upload and event ordering in the view, keep the GUI regressions. No other editor move.

Make one operation responsible for applying the exit decisions so a caller cannot forget draft persistence or notice
retirement. Reuse `Browse`, `Kept`, `history_entries`, `slash::Completed` and `put_back_gone`. Keep the view's history
lifetime distinct from the UI session's draft lifetime. Compare command identity as well as text for adjacent repeats.
History never owns attachments. Preserve permission, menu and stream handling. Keep GUI coverage for undo, deferred
paste and visible state.

Reassess whether a caller can still lose a draft or leave a stale notice by omitting one operation. Stop before moving
any more editor state.

## Execution

### Start or resume

First verify that the nearest Git worktree or jj workspace containing your working directory (a Git file counts) has a
remote for `github.com/scode/farhelm`, comparing host, owner and repo across SSH and HTTPS. If it doesn't, stop before
writing anything, including a log. Report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths
are relative to the root of the checkout the executing session runs in.

Immediately use `agent-resumeable` with the absolute path of `log.md` in the directory from
`cargo xtask records path plan/prompt-history-exit` after claiming. Follow `plans/.agents/outside-files.md`, "Files
outside the repository" and "When records are pushed". A missing log means a fresh start. Otherwise read the whole log
and notes, reconcile with the actual stack and GitHub PRs, and continue where the previous holder left off. Follow
`plans/.agents/executing.md`, "Executing one plan", including the resume check. Read the current plan and any later
decisions, which take precedence. Log significant choices as DECISION with alternatives and reasons.

### Resource watchdog

Immediately after resume setup, before delegating, resolve `scripts/watchdog` beside the installed `scode-build-goal`
skill with realpath. Use its Deno watchdog throughout. Resolve `farhelm-plan-prompt-history-exit-watchdog.json` in the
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
`plan/prompt-history-exit/<nn>-<short-name>`. Restructure corrections into the owning PR, including resumed work. Avoid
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

- R-F8PMQ — Keep the set-aside draft, current chips, intact command record and pick per UI session and session key. Down
  past newest or either history arrow after history empties restores the draft with record and lost pick, appending
  nothing. On send, dispatched built-in, Ctrl+C over text, edit or paste over an escaped name, append a nonempty
  displaced draft once to view history with intact record only. Ctrl+C appends shown text first. Held and in-flight
  prompts still follow kept entries. No exit on refusal, fill or Ctrl+C over empty text.
- R-51AQN — Keep submitted prompt intent separate from typed drafts, completed names and menu picks. Preserve fallback,
  withdrawal, choice queries, escaped spelling and paste handoff. A walk or restoration never opens the menu.
- R-P8XKC — Never substitute a built-in for a recalled prompt or lost pick. Enter submits completed chips alone ahead of
  permission answers.
- R-A70GF — Never resend automatically. A put-back note retires on empty text and chips, dispatch of /clear even with
  chips, or edit or qualifying paste ending a walk without chips. Mid-walk use set-aside text for chip removal. Preserve
  other counts and lost-file totals. Settings leave unrelated notes intact, refusal leaves all, and remaining chips keep
  the put-back note. Preserve the accepted gap outside a walk.
- R-CZFGC — Preserve parking for submitted work and notices naming prompts held only there, including standalone counts.
- R-DBDAA — Keep fresh-press Ctrl+C over text separate from interrupt, copying and retraction.
- R-1S9PD — History holds no attachments. Chip changes follow the current draft, uploads in flight cannot sustain a
  put-back note and a returned prompt cannot join a walk.
- R-ATSYP — Keep the host queue, retraction and send refusal semantics, including the draft and attachments.
- R-QHC43 — Preserve typed versus explicitly chosen command precedence and /clear discard guards. Keep chips across
  /clear.
- R-67S0N, R-3K9DF — Escape restored names once. Only intact, still advertised names Farhelm wrote may be sent raw.
  Typed and pasted lookalikes stay literal.
- R-TVR0D, R-07RYQ, R-7KPFS, R-BHA03, R-BN9KY — Preserve untrusted text handling in notices and commands.
- R-5W6NH, R-4YZ96, R-3FK26, R-DMFXM — Preserve asynchronous paste timing and drop conditions, including an unchanged
  paste that ends the escaped name record at handoff even if Kit later drops it.
- R-PGWZB, R-FSQB0, R-PRYFD — Keep completed chips separate from outstanding uploads and respect the shared slot bound.
- R-KJ5VF, R-0GZCQ, R-7KWMV — Same operation, same state. Keep validation and actionable refusals before settlement.
- R-RBT5F, R-1AA63 — Background results must leave edits, caret and focus alone.
- R-G9KB0, R-TS3VJ, R-YT23K — Keep decisions tied to presented state and retain explicit guards.
- R-N40W8, R-K1HWE — Keep permission guards and arrow priority independent of history settlement.
- R-KD04V, R-PFA82, R-J76YW — Drafts and their pending callbacks cannot cross a UI reset.
- R-1CA9Z, R-F8C4B, R-4K6V3, R-8MRC4, R-G645K — Retain GUI owners and bans on detached work, foreign scheduling, sleep,
  system clocks and callback unwraps.
- R-6A4K7 — Notify from an update even if a paste changes a notice without changing text.
- R-T2TN6, R-RQX27 — Exercise production decisions without a window and retain GUI regressions.
- R-T7BJX, R-N05K3, R-HSMRA, R-VE9DD — Preserve frame, scheduler and layout test requirements for the GUI cases.
- R-F64VS — Respect confirmed decisions, including the out-of-walk note exception.

### Must change

None planned. The existing history and notice rules define the exits.

### Concerns

- R-3BX7G — No. No changed messages, negotiation, launch or stream.
- R-6D400 — No. No host framing, adoption, replay or checkpoint change.
- R-RDJKN — No. No site fetch or feedback change.
- R-ZM4W8 — No. View-local history and UI-session draft lifetime stay fixed.
- R-QMPWJ — No. No new rejection of old input or removed path.
- R-C5698 — No. No layout, installer, updater or release change.
- Older/newer component, persisted meaning, default or fixture — No. Existing local records only.
- Restart or update survival — No. The same UI reset drops transient data.
- Installer, Mac bundle or site — No. GUI logic only.
- Agent CLI or terminal — No. The same prompt bytes and commands reach the agent.
- New connection, credential, trust or destructive action — No. Existing /clear and permission guards stay intact.
- Harness or provider branch — No. One shared direct-agent editor.

## Release note

No release note needed.
