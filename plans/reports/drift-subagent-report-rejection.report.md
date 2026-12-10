### What this was about

Claude, Codex, Muse, OMP, Grok and Antigravity can all start children inside a Farhelm session: a native subagent, or a
second copy of the agent CLI run from the agent's shell tool. Those children run in the session's process tree with its
reporting credential. If Farhelm accepted a child's conversation report, Restart would resume the child's conversation
instead of the one the user was working in. Farhelm already refuses such reports, but the only live check of that was a
standalone Claude-only test that the drift runner never ran.

This plan adds a `subagent_rejection` category to the opt-in drift tests. For each of the six agents, one session first
reports its own conversation, then has the agent hand a small script to its own subagent tool (and checks that a
subagent really ran it), then starts a nested copy of the agent CLI carrying Farhelm's hook. Farhelm must refuse the
nested copy's report, and for the right reason. For five agents that reason is the report pin: once Farhelm has accepted
a conversation report from the session's agent process, it turns away reports from any other process while that one
lives. OMP has no pin; there Farhelm refuses an OMP started below the session's own. At the end the session must still
offer to resume exactly its first conversation, with the same resume command, and its notifications must be unchanged.
The old standalone Claude test is retired, the category is documented with the other drift categories, and the plan's
TODO entry is removed. No product code changed, and there is no release note.

### Things you should know

- **Claude fails live, as the answer to this plan's block decided.** The plan's done test was all six cases passing
  live. When Claude failed on a Farhelm bug, the plan blocked, and the landing monitor answered on your behalf: file the
  bug in TODO.md's "Immediate", leave the Claude case unloosened and failing, and count the plan done when the other
  five pass and Claude fails only on that bug. Five of the six cases pass on the final test code: Antigravity 1.5.27,
  Codex 0.175.0, Grok 1.0.106, Muse 1.4.28 and OMP 19.4.10 each ran a real subagent, and Farhelm refused each nested
  child's report for that agent's reason (runs f17580de-5faa-433e-b485-bc306c9643ee,
  0710bf38-7e0d-44da-bb50-4b36aca0cd04, 9c0e6af9-7508-4679-a905-81fd7f95939c, b5c2769f-1582-4d11-a11a-b0770bfc64d3 and
  060a6fd3-e3df-4860-b7fd-5f2f9efd2f46). These are new runs: the five passing runs the Blocked question cited, and its
  failing Claude run c7460c86, were made on the category's code before the review of the retirement PR tightened its
  refusal check (next point), so the category was run again on its final code. Claude Code 2.1.341 fails only on the
  Claude status bug the block was about (run 67ca6f84-3b56-43db-84d0-d7df2ffad751). In every Claude run, Claude put its
  subagent in the background, and the finished turn left "Waiting for 1 background agent to finish" a few lines above
  the turn's closing line (its verb varies from turn to turn: "Churned for 10s · done" in 67ca6f84, "Cogitated for 6s ·
  done" in c7460c86, "Worked for 6s · done" as the block quoted it) and the empty input box. Farhelm kept reading the
  session as Running, so the case never saw it come to rest. Users of Claude Code 2.1.341 can hit this today: after a
  turn that used a subagent, the session stays listed as Running while Claude sits idle waiting for the user, whenever
  Claude's reply after the subagent is short (a few rows). As the answer asked, the Claude case is not loosened, and the
  bug is filed in TODO.md's "Immediate" bucket in the stack's last PR, written the way a drift run files drift, with all
  four failing Claude runs (4cda496f, 99a81e17, c7460c86 and 67ca6f84) and the throwaway pass.
- **What shows the Claude refusal works.** The failing Claude runs never get past the subagent step, so they say nothing
  about the nested `claude -p`. The throwaway build that skipped only the wait for the session to come to rest ran the
  whole Claude case and passed (run 9df99dd4-0e7f-4813-a25b-37b52c32aade). It ran before the refusal check was
  tightened, but its refusal line is the report pin's own ("the Claude report came from a process other than this
  launch's pinned emitter"), the exact wording the tightened check requires. So the Claude case should pass unchanged
  once the status bug is fixed, though no run of the final code has shown that yet.
- **The refusal check is stricter than "some refusal happened".** Each case requires Farhelm's refusal message for that
  agent's reason (the report pin, or OMP's nested-OMP check), so a vendor change that moves the nested child somewhere
  another of Farhelm's rules happens to refuse it (outside the session's process tree, say) fails the case instead of
  passing quietly. The retired standalone Claude test asserted the report pin's refusal specifically, and this keeps
  that for all six agents.
- **The filed bug survives the other drift plan's landing.** `drift-status-dialog-detection`, which landed while this
  plan ran, changed how Farhelm reads Claude's screen and added a `screen_status` drift category. It does not touch how
  the reader treats a "Waiting for N background ..." line, so the filed bug still stands on current main.
- Codex triggers its nested child from its `!` shell mode, which costs no model turn. Grok and Antigravity run in the
  private copy of their configuration that the drift tests already use, and nested Grok always runs with `--no-leader`
  so it cannot reach a Grok leader you run. Each case costs three vendor turns (two for Codex; Claude can take one
  more), plus the subagent's own turns, plus one turn for the nested copy on every agent but OMP, whose nested copy is
  checked without sending it a prompt.
- The stack also makes spec reviews of the whole-system tests read the contracts for conversation capture and for
  Farhelm's hook (a manifest dependency fix the plan listed), and shares three drift-test helpers (waiting for the
  session to come to rest, reading a live agent's command line, Codex's shell mode) among the base,
  conversation-rotation and new categories.

### Open questions and possible follow-ups

- The Claude status bug needs its own fix (now in TODO.md's "Immediate"). Once it is fixed, run
  `python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection --harness claude` to confirm the
  Claude case passes on the final code.
- Record-only findings from the spec-compliance reviews:
  - The spec routing tool does not hand a review of the drift tests the rules those tests check: the six agents' harness
    rules, the notification and Restart promises, and the capture rules (R-EFH4B and R-RA9ED, Codex's rules for which
    process may report its conversation, among them). No honest manifest entry fixes that, since a test cannot change
    whether a promise holds. The reviewer proposed having the tool route the rules a changed test cites. I recommend a
    TODO entry for that tool change if you want drift-test PRs reviewed against the rules they check; nothing in this
    plan depends on it.
  - The whole-system tests' manifest still under-declares other supervisor modules they use (predates this plan).
  - The rule that keeps per-agent decisions in named places (R-48XTJ) points at a map of those places that does not
    mention the drift categories' own per-agent tables (predates this plan).
  - The queued review feedback about the drift runner's time budget cites Codex's shell-mode helper by its old name and
    place, and the queued `drift-bracketed-paste-delivery` plan (blocked as of this delivery) cites the old locations of
    the helpers this stack merged into one. Both are worth updating when that feedback is triaged and when that plan is
    answered; neither is wrong about behavior, only about where the code lives.

### PRs

- #5240 — shares the drift-test helpers for coming to rest, reading a live agent's command line and Codex's shell mode,
  and fixes the whole-system tests' spec routing.
- #5244 — adds the `subagent_rejection` drift category with its six cases.
- #5256 — retires the standalone Claude nested-child test, documents the category, removes this plan's TODO entry.
- #5257 — files the Claude background-subagent status bug in TODO.md's "Immediate".

### Checks run, reused and skipped

Run on the final stack, after the last review fixes:

- `cargo check -p farhelm --tests`: clean.
- `cargo fmt --all -- --check`: clean.
- `dprint check`: no unformatted file this stack touches (the triage archive on main is unformatted).
- `python3 -B scripts/spec-for check`: no errors in files this stack touches (10 errors, all rule citations in `plans/`
  files that predate this plan).
- `cargo rustdoc -p farhelm --test e2e -- --document-private-items`: no doc warning in the files this stack changes (one
  in the base category's probe docs predates this plan).

Reused from the stack rebased onto current main, before the last review fixes, which changed only one code comment and
the TODO entry's text:

- `cargo clippy -p farhelm --all-targets`: only a dead-code warning in the helm that predates this plan.
- The real-agent-capture unit tests, `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::/)'`
  through the recorder: run 5f71532f-af50-4a9a-a154-be0da639acec, 91 passed.
- `python -B scripts/check-test-sleeps.py`: 299 delays inspected, none without a rationale.
- `python3 scripts/check-agents-md.py`: no errors in files this stack touches (the errors are all in queued review
  feedback and the triage archive); the last fixes touched no instruction file.

Reused from before the rebase onto current main:

- The live category run `python3 -B scripts/run-harness-drift.py --no-upgrade --category subagent_rejection`, the runs
  named above, made on the final test code. The rebase only merged the drift module list, the docs and TODO.md with what
  main gained (the `screen_status` category), and the later fixes changed a comment and TODO text, so the category's
  behavior is unchanged.
- `python3 -B scripts/test-run-harness-drift.py` (31 tests OK), run on the final runner fixture; nothing since touches
  the runner or its test.

Skipped: the workspace test battery and other runtime suites, because the stack changes only opt-in drift tests, their
docs and TODO.md, with no product code.

### Review gate outcome

Every PR passed its Opus 5.5 high review gate, with every valid finding fixed in its own PR. The helpers PR had no high
or medium findings. The category PR had two medium findings in its first round (a child's reply could match the prompt's
echo, and Antigravity's refusals of a subagent's report could count as the nested child's refusal), both fixed and
confirmed in a second round. The retirement PR's round led to the stricter refusal check described above, confirmed in a
short re-review. The TODO PR had no high or medium findings; its entry now says the bug shows when Claude's reply after
the subagent is short.

The whole-stack spec-compliance review, on the final rebased stack, came out clean: the only spec-file change is the
manifest dependency fix the plan listed, no rule changed or became false, and every rule the plan said to honor holds.
Two of its record-only notes were taken anyway: the TODO entry now cites the Claude reader rule the bug already departs
from (R-SGKRV), so the fix's review is routed to it, and a code comment that overstated a hook rule (R-WH6NC) was
corrected. The rest are listed under open questions above. An earlier spec review of the helpers PR alone, required
before its manifest edit was first pushed, was clean too.
