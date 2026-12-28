# Keep unusable folder picks behind matching agents

## Settled request

- **Keep unusable folder picks behind matching agents.** When folders are fixed, rank even parenthetical agent matches
  above unavailable folders and disabled Replace recents. Dim unusable new-environment folders. Keep usable matching
  recent setups ahead. Omit path-entry advice on offline and failed reads only when the folder cannot change. From plan
  `launcher-finds-agents-and-models`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/launcher/search.rs`, use the current draft's folder and recent restrictions when ordering
groups and choosing the default. Keep the existing all-parenthetical test. For a query such as `farhelm`, place
genuinely usable matching recent setups ahead of the agent even for a new sandbox or container. Put unavailable folder
picks and disabled Replace recents behind it. When a fixed folder permits a mix, rank the recent group by whether any
row can fill the draft and default to its first usable row over a parenthetical agent. Keep group headings unique,
existing order within groups and the normal editable case. Do not offer changes to fields Restart holds.

In `crates/gui/farhelm-gui/src/launcher/view/search.rs` share the existing environment refusal with `row_disabled` so
typed paths, Browse and saved folders look and read disabled when unusable. Recheck at dispatch. In `empty_message` drop
only “Type a path instead.” on offline and failed reads for fixed folders. Keep the cause and existing retry behavior.

Exercise wide and narrow results, initial highlight, Enter and pointer refusal, both new environment kinds, Replace,
Restart and ordinary editable launches. Cover a usable recent, none, mixed name matches, scoped searches and both read
errors with and without editable folders. Keep normal family and shell defaults. Check a retired container setup
followed by a usable match and the retired setup alone. Assert one heading, unchanged row order and the correct Enter
target. Distinguish inert disabled clicks from keyboard refusals.

Use the draft’s held destination for Replace and Restart. A new environment fixes the folder but permits a whole setup.
A read-only checkout preview alone does not fix folder picks. Avoid reordering unrelated groups when no built-in
matches. Keep the existing disabled-row help and selected contrast.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/rank-usable-launcher-results` record with `cargo xtask records path plan/rank-usable-launcher-results`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-rank-usable-launcher-results-watchdog.json` in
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
step 6. Stay on that base through delivery. Use `plan/rank-usable-launcher-results/<nn>-<short-name>` bookmarks.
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

- R-SMCM7, R-F64VS, R-4DGJ9 — Preserve the earlier ranking decision outside the explicit exception and reconcile
  references.
- R-48XTJ — Keep the test generic across built-ins and environments.
- R-KJ5VF, R-0GZCQ — Keep common actions consistent and failures visible.
- R-T7A0N, R-1EK0W, R-5N5HH, R-6HS4Y, R-CZ78B, R-EDRXC, R-1BKS4, R-P3FVM — Preserve grammar, priority shortcuts and
  fallback.
- R-QXVGM, R-X7A0R — Keep warning colors and Experimental contrast on the highlighted row.
- R-NY78N, R-THAT6, R-8885F, R-2YBBH, R-KAVJ2, R-HVQ8T, R-JCMPE — Keep held choices disabled with reasons, including
  equal values on direct picks. Preserve the equal-value template exception.
- R-W091R, R-BW6CV, R-7Y3X4, R-X617Z, R-SSYB3 — Share results and details across layouts and keep the empty field's
  behavior.
- R-17G3N, R-WRWWN, R-WHFSN, R-ZVB57, R-9TKH5, R-9RDJC, R-DTNEW, R-KSDXN, R-N11WK, R-S6TPM — Preserve focused picks,
  stale refusals, dismissal and Enter semantics.
- R-Q6GC6, R-EJQPF, R-AQDRR, R-CK99T, R-BMT37, R-5QZ93, R-CHJ9S — Query picks only fill, from current bounded history
  with installation intact.
- R-G5A4N, R-GMYWK, R-RHA5A, R-9E7MH, R-SM6K2, R-TWC9W — Fixed environment homes refuse folder picks while usable setups
  bring their place.
- R-CPPQK, R-H68JG, R-5HJ9N, R-3MP7K — Distinguish explicit folder picks from editing a checkout preview.
- R-GV6GH, R-5D77E, R-DG1QC, R-98DHP, R-SN1KA, R-WQSFF — Preserve tab, template and agent eligibility.
- R-KT8B8, R-SAMRN, R-VZ0AB — Keep headings unique and indices and identities correct.
- R-R6TZG, R-2J825, R-G9KB0, R-4J7VJ, R-1A6DV, R-EC8PY, R-KYSGE — Expose unavailable choices and their help without
  moving focus or retargeting a press.
- R-07RYQ, R-V21EK, R-3K9DF — Keep escaped display and raw path identity.
- R-T2TN6, R-T7BJX, R-HSMRA — Verify in the standard GUI harness.

### Must change

In the code PR update R-EYQVX in `CONTRACT/launcher-composer.md` directly from the request. Keep the list of matches.
Replace “a built-in agent matched only by the words in parentheses after its name ranks below folders and recent setups
unless another built-in agent matches by its name (detail).” with “when all matching built-in agents match only in
parentheses, folders and recent setups rank ahead of them. With a fixed folder, put folders behind them and rank the
recent group ahead of them only if it has a usable match, preferring a usable setup for preselection. Show unavailable
folder picks disabled.”

Replace “A built-in agent that matches only through the words in parentheses after its name, such as `farhelm`, is
listed after matching folders and recent setups when every matching built-in agent matches only that way, so it is not
preselected over them.” with “When every matching built-in agent matches only in parentheses, as for `farhelm`, list the
built-in group after matching folders and recent setups. With a fixed folder, put the folder group after those agents
and put the recent group ahead of them only if a matching setup can fill the draft. Keep the group’s order and prefer
its first usable setup over those agents for the default. Show unavailable folder picks disabled.” Preserve custom,
shell and scoped exceptions.

In the same file, R-PZ31S currently says “Otherwise it says that the history is loading, could not be loaded, or cannot
be searched because the host is not connected.” Keep that text and append to both summary and detail “On a failed or
offline folder read suggest typing a path only when the folder can change.”

In the same PR add `R-G5A4N` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`. This
routes the existing fixed sandbox folder rule to the code enforcing it. Check that the search paths alone now bring it
in. Leave the separate launcher view routing work independent.

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes. No new launch, provider decision
or permission change.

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
