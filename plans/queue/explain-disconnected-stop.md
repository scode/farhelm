# Warn when a disconnected chat cannot send Stop

## Settled request

- **Warn when a disconnected chat cannot send Stop.** Explain that Escape or Ctrl+C did not stop the agent when pressed
  offline. Preserve the separate warning for an already sent stop cut off by reconnect. From plan
  `stop-first-then-clear`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/direct_agent/view.rs` handle a fresh stop attempt in `escape` and `interrupt` when the
chat has lost its connection. The disconnected view clears `escape_frame`, so a change in `stop_shown` alone misses this
case. Use the existing editor warning area to say the key did not stop the agent because the chat was disconnected. Give
the user a chance to read it. Keep the message local and distinct from a previously dispatched action whose outcome
remains uncertain. Do not claim to know whether the remote turn is still running.

Use last shown work only as evidence of a stop attempt. Keep invalidating targets. Never send, replay, start a stop
clock or create an interrupted-action record for that press. Test both keys offline, including after a prior sent stop
and across reconnect to the same or a different turn. Check no spurious warning on idle, initial loading, inactive or
covered chat, a live frame awaiting presentation, held repeats, dictation, menu dismissal, form handling, answer-focus
return, take-back, copying or Ctrl+C clearing text. Preserve normal connected behavior.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/explain-disconnected-stop` record with `cargo xtask records path plan/explain-disconnected-stop`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-explain-disconnected-stop-watchdog.json` in the
parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions in
full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer before
the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering checkout,
home, system temporary directory, status directory, private work area and any additional build or worktree filesystem.
Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only owned
resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
monitors on close.

Use explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to weaker models or lower effort. Consider same-model, same-effort help for
bounded independent work in separate workspaces when useful. You own integration and PRs. Required reviews are exempt,
including the resume check, Blocked question and report cold reads, spec-compliance and user-facing text reviews in
`plans/AGENTS.md`, “Sub-agents this file requires”. Use `scode-harness-shellout` for unavailable native reviewer models.

Before a substantial departure or repeated repairs, get a fresh scope review at your model and effort. Supply the
request, decisions, outline, diff, proposed departure, why it is needed and the simpler alternative ruled out. Have the
reviewer identify excess scope and duplication, trace each substantial mechanism to a requirement, compare reuse, narrow
generalization and separate implementations including costs and contract differences, and propose the smallest coherent
design. Challenge planner assumptions, flag close calls and simplifications that would break requirements. Report
concrete alternatives or no issues to a private file without editing code or VCS state. Delegates leave unapproved
extensions undone and report checks and gaps. Drop needless machinery.

Never ask questions or offer more work in conversation. Decide routine forks and log consequential choices and
alternatives as DECISION. Continue independent work. For an uncovered scope change, weakened guarantee, omission or
required decision, follow step 10 to block. A review or log cannot grant approval. Put things to know and possible
follow-ups in the report.

## Delivery

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/explain-disconnected-stop/<nn>-<short-name>` bookmarks.
Restructure the owning PR, including resumed work, for corrections. Check the claim and push records before each
bookmark push per step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs
pages and screenshot specs alone.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Route actual paths before
edits and check the resulting specs. Remove the covered `TODO.md` entry in the last code PR. In the fixing PR remove any
open `review_feedback_queue/` item explicitly fixed, narrowing partial items to outstanding cases under its AGENTS.md.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the checkout
root, range or bookmark, goal, private findings path and, for tests, the full test-authoring checklist verbatim. Check
correctness against acceptance criteria, missed cases and invariants, design fit, simpler options and idiomatic code.
Report most severe first with file, quoted code, problem and smallest fix. Change nothing else, including VCS state.
Resolve findings before moving on.

Done when all PRs exist as open drafts, pass their gates and together satisfy the goal and latest `## Decisions`, if
any. Decisions override conflicting plan text. Report delivery is the executor's closing step.

## Spec compliance

### Must honor

- R-0GZCQ, R-0STE1, R-F20D9, R-48NJ4 and R-A70GF separate reconnect, startup and interrupted-action evidence.
- R-X7RG1, R-REG31, R-Y35VV, R-6VHWT, R-YC4WY and R-N40W8 preserve key priority.
- R-TS3VJ and R-HCKBW preserve presented targets and stale handling. R-R6TZG keeps the explanation accessible.

- R-0GZCQ and R-KJ5VF — give both keys concrete consistent failure feedback.
- R-GB343, R-P2FZ3, R-0STE1, R-0HQSX and R-F20D9 — leave terminal, closed, startup, activity and stop-clock behavior
  intact.
- R-A70GF, R-F8PMQ, R-1S9PD — preserve earlier action evidence, drafts and independent warnings.
- R-CZFGC, R-48NJ4, R-48MNQ, R-WHJ9X, R-HTCR3 — keep inert, hidden, recovering and live surfaces distinct.
- R-G9KB0, R-TS3VJ and R-HCKBW — no reused targets, no input sent or replayed.
- R-40VYY, R-K1HWE, R-WSGMQ, R-YC4WY, R-N40W8 — preserve editor, form and permission handling.
- R-QHC43, R-51AQN, R-X7RG1, R-MJM9P — preserve menu and idle Escape behavior.
- R-17VXP, R-7H6BW, R-REG31, R-6V6DF, R-Y35VV, R-6VHWT — preserve fresh-key, dismissal and voice priorities.
- R-KAMR0 and R-8XZ82 — preserve ordinary attention semantics.
- R-T2TN6, R-N05K3, R-T7BJX, R-HSMRA, R-RQX27, R-ARD2Y and R-VE9DD — exercise the real hooks with the GUI test harness
  and appropriate rendering.

- R-RRTQ6 — A disconnected viewer does not end host work.
- R-Q52B9 — Use control text size for the pinned warning.
- R-XJGTX — Preserve editor and transcript sizing.
- R-AMCX3 — Leave reconnect-card announcements alone.
- R-1AA63 — Leave focus in place.
- R-RBT5F — Preserve edits, caret and focus on refresh.
- R-ZTWH0 — Armed capture still gets first refusal.
- R-R3P45 — Leave voice interception before bindings.
- R-2TZ5M — Never substitute another target.
- R-S3PJN — No private timer.
- R-ZXHK1 — Use theme colors.

### Must change

Make both edits in the code PR directly from the request.

- R-ATSYP in `CONTRACT/direct-agents.md` currently says “A stop or take-back interrupted by a reconnect leaves a note if
  the refreshed session doesn't show that it worked.” Keep it. Add to summary and detail “When Escape or Ctrl+C tries to
  stop work while disconnected, say this press did not stop the agent. Send nothing and never retry it. Keep any
  separate note about an earlier stop.”
- R-DBDAA in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` currently says “While the conversation is covered or
  cut off nothing can be stopped: Escape still puts an open form away, and is otherwise the editor's only over a prompt
  still shown waiting.” Replace with “While covered or cut off nothing can be stopped. Escape still puts an open form
  away or stays with a waiting prompt. The editor also keeps a fresh Escape aimed at stopping work while disconnected.
  For either stop key show the offline warning in R-ATSYP.” Include the offline exception in the summary.

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes.

R-3BX7G and R-6D400 are no because wire formats, host negotiation, replay and fixtures stay unchanged. R-ZM4W8 and
R-QMPWJ are no because nothing persisted, read across restarts or required by older sessions changes. R-RDJKN and
R-C5698 are no because release sites, feedback, bundle and install or update layouts stay unchanged. No new connection,
credential flow, trust choice, destructive action or per-harness or provider branch.

Run the whole-stack spec review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted change needing
maintainer approval unless a decision covers it. Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks. Follow step 11 for the final wording review where applicable.

## Release note

No release note now; ask during the release.
