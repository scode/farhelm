# An agent error line over 4 KiB is dropped, so a failed start can show an older line or no reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If an agent fails to start and its explanation is one very long line (a JSON error, say), Farhelm drops that line
entirely. The session's error then quotes whatever came before it, or gives no reason, and nothing says that output was
left out.

## Details

Bucket: `other`. It loses a diagnostic in one case, a single line over 4 KiB.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-runtime-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: the FILTER.md filter 'Rare, self-correcting glitches and imprecise
diagnostics', since a diagnostic is lost. Its list of rare triggers does not clearly include an agent's own long line,
and how often a shipped agent prints one is unknown. No rule mentions a bound on a stderr line.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:999`. From reading the source; nothing was executed.

`on_output` feeds stderr to `Lines::feed` with max `MAX_STDERR_LINE` (4 KiB) and ignores what it reports dropped
(`runtime.rs:996-1003`). feed discards a line past the bound whole. Such a line therefore never reaches
`on_stderr_line`: it gets no startup notice, is not counted in `stderr_notices`, and is not kept in `stderr_tail`. The
same goes for an unterminated last line, since `Lines::finish` returns nothing while skipping. The
`clamp_text(text, MAX_STDERR_LINE)` in `on_stderr_line` cannot do the cutting it is there for, because only lines within
the bound get that far.

R-8SQ2T (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) says the Error quotes stderr's 'last few nonblank
lines, at most 500 bytes', that the first 40 nonblank lines show as notices while starting, and that an omission notice
counts the lines unshown. excerpt()'s doc says the newest line 'is always there, cut to fit when it alone is too long:
it is usually the error itself' (`runtime.rs:1435-1437`). The comment at the drop, 'A dropped stderr line is only
logging: nothing waits on it', does not hold while the protocol starts or when a run fails.

Fix: keep the line's first `MAX_STDERR_LINE` bytes (or the 512 the tail keeps) and treat them as the line, then skip to
the newline.

I found no test in `runtime/tests.rs` that names the stderr line bound.

Suggested bucket: other. It loses a diagnostic, in the case where the message is a single line over 4 KiB. Confidence:
confirmed from source; how often a shipped agent prints such a line is unverified.

Possible cover: none found; no rule I read mentions a bound on a stderr line.
