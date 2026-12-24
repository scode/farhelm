# On a Mac, test cleanup can judge a live terminal or agent host dead and strand it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, cleanup after a test run can decide that a background terminal or agent process is dead when it is only
stopped or wedged. It then deletes that process's directory and leaves the process running with nothing able to reach
it. This affects people running Farhelm's tests, not users of the product.

## Details

Bucket: `other`. The harm is confined to test tooling: one stranded process after a test run on a Mac.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `common-teststate-1/f1`, `common-teststate-2/l6`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No cover. `R-B7SE2` (`crates/INTERNALS.md`) requires the check that fails here.

Location: `crates/farhelm-teststate/src/hosts.rs:347`

`confirm_gone` (`hosts.rs:253-268`) keeps a socket only if `serving_process` finds a process whose command line ends
with ` --socket <socket>`, compared literally (Linux :308-316, macOS :347-360). The sweep walks `TMP_ROOT` = /tmp
(`crates/farhelm-teststate/src/lib.rs:64`), so it looks for `/tmp/fh-it.X/d/hosts/<name>`. The supervisor stores
`fs::canonicalize`(`state_dir`) (`crates/farhelm-supervisor/src/service/core.rs:6651`) and starts hosts with that path
(`hosts/spawn.rs:489-490`). /tmp is a symlink to /private/tmp on macOS, so ps shows /private/tmp/... and never matches.
When a host refuses for `STALE_REFUSAL_WINDOW` (3 s), which the module docs say a stopped macOS host with a full backlog
does (:36-45, :110-116), the answer is Ok(None): the socket is unlinked, the host counts as Gone, and reap or TestDir
removes the directory. That is the outcome the check was added to prevent. The product's own check already handles this:
`may_name_socket` in `crates/farhelm-supervisor/src/hosts/process.rs` matches on the socket's file name, and its test
`another_spelling_finds_the_process_but_never_signals_it` names '/tmp against /private/tmp on macOS' as the reason.

Test gap: no test here reaches the Some(pid) arm of `confirm_gone`. The stopped-host tests in
`crates/farhelm/tests/terminal_host_spawn.rs` get a queued connection or EAGAIN on Linux, and the full-backlog one is
Linux only.

Verify by comparing the two path sources above. Fix: match by socket file name as the product does (a match only ever
keeps a directory), or canonicalize the socket's parent first; add a test through a symlinked directory.

Reviewer's suggested bucket: other, maintainer tooling with a leaked process as the harm. Confidence: likely. Unverified
premises: I did not run it on macOS, and macOS refusing on a full backlog is taken from the module's own docs.

Related rules: the product-side rules R-HQRVS and R-BXHPM (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`) require
matching only the socket's file name, 'whatever the directory's spelling', and do not name the test sweep. The sweep has
its own rule, R-B7SE2 (`crates/INTERNALS.md`), which this contradicts on macOS: refusals count as a killed host 'then
only when no process of the same user still serves that socket by its command line'. Its Coverage paragraph does not
list a test of that clause, which matches the test gap above. R-JZ3D1 lets tooling recognize its processes by naming
convention, so matching on the socket's file name is allowed.

The listen backlog that must be full for the refusal is 64 (`crates/terminal-host/src/host.rs:1378`). No test in
`hosts.rs` runs `confirm_gone` against a live process. The socket's file name is random, which makes it a safe thing to
match on.
