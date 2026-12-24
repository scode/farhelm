# Tests of the process reader would pass with a reader that returned the wrong data

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm reads the command line of the program that made a report to decide which conversation belongs to a session. The
tests that should catch a broken reader accept any non-empty data, contain an assertion that is always true, and never
try an over-long command line on Linux. Nothing is wrong for the user today.

## Details

Bucket: `other`. Weak tests; both readers read as correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-launch-3/c3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/procs.rs:2362`

1. a_process_argv_read_returns_the_live_command_line (procs.rs, assertion after line 2362) says it is the live proof
   that the platform fetch 'feeds the parser the right region (argv, not environ, not the exec path)'. It asserts only
   that the result is non-empty and that its first entry is non-empty. Returning the environment block or just the
   executable path would pass. Comparing with std::env::args_os would make it able to fail.
2. snapshot_and_single_reads_agree_about_this_process ends by asserting `soft_errors.is_empty() || !stats.is_empty()`
   (procs.rs:2159). It has already found its own row in stats, so the condition is always true. The test's main claims,
   same parent and same start token, are still checked.
3. The refusal of an over-budget or unterminated command line is tested only through the macOS buffer parser
   (procargs2_argv_parsing_refuses_truncation_and_over_budget_reads). The Linux reader implements both refusals
   separately (procs.rs:1113-1131), and the tests in this module only give it short command lines. R-3M9FH states the
   budget for both platforms and names that macOS parser test as its enforcement.

By source reading, both readers are correct today.

Fix: compare item 1 with the test's own arguments, drop or replace the assertion in item 2, and give the Linux byte
handling a test at and just over the limit.

Confidence: confirmed from source for items 1 and 2. For item 3 the gap is confirmed for this module; callers elsewhere
(hosts/stop.rs, hosts/process.rs, service/core tests) were seen only as search results.
