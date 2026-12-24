# The tests that race a tab against Delete cannot see a leftover tab host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If deleting a session while a tab is opening or closing left that tab's background terminal process running forever, the
tests written for exactly that race would still pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-hosts-3/l1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/tab_lifecycle_edges.rs:711`.

`an_open_tab_racing_a_delete_leaves_one_coherent_winner` (`tab_lifecycle_edges.rs:683`) says at 711-712 that 'nothing of
the session may remain: no row, no tab host, and no marked process'. It checks `list_sessions` and
`wait_for_tab_race_cleanup` (14-28), which polls `marked_pids`. `marked_pids`
(`crates/farhelm/tests/e2e/harness.rs:3065`) selects processes whose environment has FARHELM_SESSION_ID. A host is
started with `env_clear` (`crates/farhelm-supervisor/src/hosts/spawn.rs:491`), and R-DCQ1C
(`service/sweep/CONTRACT.md:158`) says a host 'carries no session marker, so marker sweeps and scope kills do not reach
it'. An orphaned host or a leftover launch record therefore passes. Dropping the harness then ends any host in the state
directory (`harness.rs:1050-1062`), so nothing reports it later.
`a_close_tab_racing_a_delete_leaves_one_coherent_winner` (746), whose doc says 'nothing survives', has the same gap and
does not check the list. The open race also ignores the kind of a losing open's error, although its doc (676-677) says
the loser 'finds no session at all'; the close race does require NotFound (779-784).

Covered elsewhere: Delete without a race does end a running tab's host (`host_tabs.rs:714`, asserting every host pid
gone and no tab record). Only the interleavings are unchecked.

How to verify: read the assertions; `host_processes_in`(state) (`host_creates.rs:96`) finds such hosts and is already
used in this file at line 120.

Fix: after the delete, also require `host_processes_in`(h.state.path()) and the session's launch records to be empty in
both races, and assert the losing open's error kind. No product orphan was found.

Reviewer's suggested bucket: other (test gap, no product defect shown).

Confidence: confirmed from source; not executed.

Possible cover: none.
