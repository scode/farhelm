## What this was about

If Restart fails and the replacement's processes may still be running, a later Restart or Delete can finish cleanup.
Deletion during Restart takes that opportunity away. On Linux, Farhelm can save the exact session and replacement
generation for another cleanup attempt when the supervisor starts. A database read error must never count as evidence
that the session was deleted.

## Things you should know

I found no difference in how the two paths decide whether deletion is proven. I kept the production code separate as
allowed during planning. A terminal restart needs the same lookup to put the session back in the list. A directly
integrated agent needs this lookup only after a failed sweep of a recorded Linux scope. A shared write helper would
either repeat the terminal decision or take a yes or no that hides the evidence.

Both paths now share a written rule and the same three test cases. Only confirmed deletion leaves a retry. A present
session and a row that can't be read leave none. The tests prove the database can still save the exact retry even when
the session row is unreadable. The terminal test also checks that the session stays listed after a read error.

## Open questions and possible follow-ups

I recommend stopping here. The paired tests make divergence easier to catch. The next proposed step would combine checks
for whether a launcher can still start a host, where the order already differs. A terminal restart can defer a sweep
when it can't rule out a late launch. A directly integrated agent still attempts the sweep. Sharing those checks would
risk losing that distinction.

The direct test starts at the recording decision. It doesn't exercise every path to it. A separate case came up during
review. If deletion is discovered while confirming a successful direct launch, Farhelm asks the new host to shut down. I
didn't establish whether cleanup can be missed if that shutdown fails. This case was outside the failed-start work.

## PRs

- [#5732](https://github.com/scode/farhelm/pull/5732/changes) checks when failed restarts leave a cleanup retry.

## Checks run, reused and skipped

On Linux, recorded `cargo nextest run -p farhelm-supervisor --lib -E "test(host_restart::)"` passed all 14 selected
tests twice, with no runtime skips. Run `394e635c-bfeb-446f-9374-8fa6496e2fc9` was preliminary. Run
`1d3e9d3e-e982-43b6-b50d-e6f165235d47` covered the final assertions. No earlier results were reused.

Rust formatting, dprint, whitespace, the Rust test delay checker, instruction links and spec checks passed. One archived
reference warning and existing spec warnings remain. I skipped broader lifecycle and platform runs because the change
affects Linux tests, comments and the written rule only.

## Review gate

Opus 5.5 at high effort found no blocking issue. I moved the rule out of the accepted gaps section and clarified the
direct caller's precondition and why the test protects startup cleanup. The combined PR and whole-plan spec review was
clean at the submitted revision. No in-app wording changed, so no wording review ran.

### Landing

#### What else landed

Two other plans landed in the same round: prompt-history-exit (the prompt editor of directly integrated agents, just
before this one) and terminal-test-polling (a shared polling helper in the terminal host tests, right after). Since this
PR's base, main had also gained the desktop's login shell PATH startup error (#5728). None of them changes Restart or
its cleanup. #5728 made the desktop's spec draw on the supervisor's launch-and-restart rules, so the restart-cleanup
rule this plan moved into that part's public rules now also appears among the rules a desktop change must read. The
desktop startup code #5728 changed (which works out the login shell's PATH before starting Farhelm) never restarts a
session, and none of #5728's rules mentions Restart cleanup, so the two do not conflict. The only conflict was in
TODO.md, where the plans and main each removed a different entry; all removals were kept.

#### The landing's spec review

It ran, because the round held three plans and main had gained code since the PR's base. It was clean: the moved and
edited rules match the plan's approved text word for word, and the reviewer traced each clause of the new cleanup rule
against the existing code for both kinds of Restart. It also confirmed that the startup retry for leftover processes is
not widened.

It recorded two points, neither needing action now:

- Before this plan, the rule's wording claimed that any Restart that found its session deleted would clean up the new
  agent's processes. For directly integrated agents the code never did: it stops the new agent but does not sweep the
  processes the agent started, or record them for cleanup at the next startup, so they may outlive the deleted session.
  The plan narrowed the rule to terminal sessions to match the code, so this case is now described by no rule. The
  reviewer suggests a review-queue item to either accept that gap or add the sweep. None has been filed; ask for one if
  you want it tracked.
- No test covers a terminal Restart that cannot tell whether the old launcher might still start a host, and the rule
  could also list the direct-agent test among those that enforce it.

#### Fixes the landing made

None. The cross-plan review confirmed that no product code changed (only tests, the specs and one doc comment) and that
the existing code already treats a failed session lookup as "not deleted". It noted that two test names are now narrower
than what they test (cosmetic; renaming is a possible tidy-up):
`a_failed_replacement_keeps_scope_cleanup_when_its_row_is_deleted` also covers present and unreadable rows, and
`a_kept_sessions_failed_direct_restart_records_no_pending_cleanup` also checks that a deleted session does get a record.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, once for the whole round, on the three plans stacked together on the latest main in queue order
(prompt-history-exit, then failed-restart-cleanup-record, then terminal-test-polling), which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` (one unrelated warning about an
  old citation in the triage archive) and `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a
  rationale).
- On the test worker (arm64 Linux):
  `cargo clippy -p farhelm-gui -p farhelm-supervisor -p farhelm --all-targets -- -D warnings`, clean. Then, through the
  recorder, each executor's own selection again on the combined tree:
  - `cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'` (49e11964-326b-48fc-8c5f-2c007bcac764, 470
    passed);
  - `cargo nextest run -p farhelm-supervisor --lib -E 'test(host_restart::)'` (b4c7b27e-2bed-4273-8bb8-44f7fe9c9b57, 14
    passed, no runtime skips);
  - `cargo nextest run -p farhelm --test terminal_host_spawn --test terminal_host_client --test terminal_host_stop`
    (3d350e1f-fd2f-44f4-8f53-65479d173d55, 31 passed, none skipped).

  In the first two, the tests reported as skipped are only those outside the selection, not tests that skipped
  themselves at runtime.

Reused: the executors' diff whitespace checks, since the rebase left each plan's own diff unchanged. Their test, Clippy
and formatting runs are superseded by the reruns above on the landed tree.

Skipped: other crates' tests and the end-to-end suites, since each plan is confined to the code its selection covers;
and macOS, which an unattended landing cannot reach.
