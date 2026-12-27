# Exit normally when a reader closes desktop license output

## Settled request

- **Exit normally when a reader closes desktop license output.** Match farhelm licenses for a broken pipe on
  farhelm-desktop --licenses. Report other write errors. Retire only the desktop portion of
  closed-output-crashes-listings-and-desktop-licenses.md. From plan `agent-commands-answer-cleanly`.

## Implementation and acceptance

In `crates/farhelm-desktop/src/main.rs`, keep the early `args_os` check. Write the existing
`farhelm_desktop::licenses_text()` bytes to locked stdout and flush before returning. Follow `print_licenses` in
`crates/farhelm/src/main.rs` with a small local writer function. The desktop binary cannot import the other binary's
private function. Treat only a stdout `BrokenPipe` as success. Give every other error context and return failure. Never
fall through to app startup.

Test an accepting writer against the exact bytes, a reader closing immediately or after a partial write, and failures at
write and flush including a non-pipe error. Check quiet success and nonzero diagnostic handling. Keep normal app launch
and the other binary unchanged.

In `review_feedback_queue/closed-output-crashes-listings-and-desktop-licenses.md`, retire only the desktop case. Keep
any outstanding listing case and its evidence. Remove the file if this resolves its last case. Either fix can land
first.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/handle-closed-license-output` record with `cargo xtask records path plan/handle-closed-license-output`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-handle-closed-license-output-watchdog.json` in
the parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions
in full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer
before the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering
checkout, home, system temporary directory, status directory, private work area and any additional build or worktree
filesystem. Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only
owned resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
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
step 6. Stay on that base through delivery. Use `plan/handle-closed-license-output/<nn>-<short-name>` bookmarks.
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

- R-973H7, R-WTHDF and R-TJG0J preserve GUI attribution and headless release checks.
- R-0GZCQ, R-765KA, R-AC1JV and R-R73TB preserve real failures and keep diagnostics separate.
- R-JF35D, R-PYF94 and R-EFNDQ keep invocation spelling, fallible handling and automatic coverage.

- R-DB6QY and R-BT1JW in `crates/farhelm/CONTRACT.md` keep all ported-code and generated dependency notices.
- R-NHE74 in `CONTRACT/desktop-chrome-and-ui.md` keep window and CLI contents identical.

### Must change

In the implementation PR append the following sentence to the summary and detail of R-6SWP4 in
`CONTRACT/desktop-chrome-and-ui.md`. This follows directly from the settled request.

Current final sentence in the detail reads “`farhelm-desktop --licenses` stays a second way to read the notices: it
prints the text that window shows.”

Keep it and append “If the reader closes the pipe, `farhelm-desktop --licenses` exits successfully without a diagnostic.
Other output errors are reported and fail the command.”

In the same PR add `"crates/gui"` to `depends` in `crates/farhelm-desktop/CONTRACT.md` alongside the existing GUI child
dependency. This routes R-WTHDF, which already governs the notices this binary prints. Verify routing and leave that
rule unchanged.

### Concern checks

CLI behavior changes for the desktop flag only under R-6SWP4. The taught agent CLI, notices bytes and terminal rendering
stay unchanged.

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
