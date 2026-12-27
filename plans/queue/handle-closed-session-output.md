# Exit normally when a reader closes agent session output

## Settled request

- **Exit normally when a reader closes agent session output.** Cover plain and JSON listings, preserving truncation
  notices and real write failures. Narrow closed-output-crashes-listings-and-desktop-licenses.md to any remaining
  desktop case. From plan `agent-commands-answer-cleanly`.

## Implementation and acceptance

In `crates/farhelm/src/main.rs`, keep the request, reply checks and formatting in `print_agent_listing`. Replace both
print macros at the shared discovery output boundary. Factor the write and flush policy out of `print_licenses` for use
with a supplied writer. Only a stdout `BrokenPipe` ends successfully and quietly, including after partial output.
Propagate other errors with context. Never mask a relay, refusal, rendering or serialization failure. Preserve JSON's
final newline and existing escaping. Still emit the one table truncation notice on stderr even after a broken pipe. Keep
JSON completeness in the envelope.

Exercise sessions in both formats with exact output, partial and immediate broken pipes, flush failures and real errors.
Verify cut and complete listings, the existing license tests and other discovery verbs using this same sink. Leave
mutation commands alone.

Narrow `review_feedback_queue/closed-output-crashes-listings-and-desktop-licenses.md` to any remaining desktop case and
its evidence. Remove it if nothing remains. Do not change the desktop binary or depend on its fix.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/handle-closed-session-output` record with `cargo xtask records path plan/handle-closed-session-output`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-handle-closed-session-output-watchdog.json` in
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
step 6. Stay on that base through delivery. Use `plan/handle-closed-session-output/<nn>-<short-name>` bookmarks.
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

- R-583WC, R-MCNT4 and R-M4ZPY keep all discovery verbs, best-effort stderr and relay timing.
- R-GAA80, R-ZA0RA, R-59EY3, R-7XYR0, R-NW1CY, R-Q21HW, R-W3J69 and R-WH3TY preserve exact table fields and escaping.
- R-ZZXEG, R-W3QEM, R-A2BX8, R-ZD671 and R-6TQQR keep taught commands compatible.
- R-VQKYV, R-MBYYR, R-BTSG5, R-HDD92 and R-93YW1 preserve references, names and caller markers.
- R-EZRYD, R-R1PFW and R-MTH87 preserve the filtered reply and cut signal.
- R-WF3TF, R-NRZ7M, R-V2D8N, R-V03Z5, R-Y95TV, R-W5QJT, R-2634H, R-P0WHH, R-BHDF1 and R-6AS5M preserve catalog fields,
  escaping, limits and omissions.
- R-51PNZ, R-BBQHE, R-J62NK, R-6FCWV, R-DFYFM, R-CPHK4, R-Y6BQB and R-1CJPZ keep existing visibility.
- R-C0PHS, R-7MK1E, R-5910C, R-87DJZ, R-66SF7, R-8K281, R-56C4C and R-B227N keep relay routing, waits and failures.
- R-6DFVM, R-VS22Y, R-S521F, R-G8KPB, R-R73TB, R-0GZCQ, R-765KA and R-AC1JV preserve bounded diagnostics and real
  errors. R-973H7 keeps attribution.
- R-RMDS0, R-P932B and R-4WHFW keep version 8, caller identity, completeness, escaping and omissions. Preserve R-G98D3
  in `CONTRACT/agent-cli-core.md` and R-K8HYX in `CONTRACT/session-identity.md`.
- R-DB6QY and R-BT1JW in `crates/farhelm/CONTRACT.md` preserve license contents.

### Must change

In the code PR extend R-8REE2 in `crates/farhelm/src/agent/CONTRACT.md` directly from the settled request. Keep the
current summary “A listing prints an aligned table on stdout with `*` marking the asking session and its host; a refusal
goes to stderr with a non-zero exit, as for spawn.” Append to summary and detail “For both table and JSON listings a
broken stdout pipe ends successfully and quietly. Other stdout errors fail with a diagnostic. A cut table still gets its
stderr warning.”

In the same contract replace R-2RPHB’s “A cut listing prints its rows on stdout and one warning on stderr.” with “A cut
table prints its rows on stdout and one warning on stderr. A cut JSON listing reports the cut in the envelope alone.”
Preserve the table rationale. This follows the existing cut JSON test. Add `"crates/farhelm-supervisor/src/grid"` to
`depends` in `crates/farhelm/CONTRACT.md` for the ported notices consumed by the shared writer. Check routing in the
same PR.

### Concern checks

Yes for what an agent sees on early closure. Open `CONTRACT/agent-cli-core.md` and
`crates/farhelm/src/agent/CONTRACT.md`. No change to the taught syntax, data format, visibility or terminal emulator.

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
