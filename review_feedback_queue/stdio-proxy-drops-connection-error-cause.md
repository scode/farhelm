# The ssh stdio proxy reports a broken connection without the operating system's reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the remote end of a host connection breaks while it is relaying data, the one diagnostic line it leaves names the
step that failed but not why (connection reset, broken pipe), which makes a dropped host connection harder to explain.
Someone looking into a dropped host has to find the cause elsewhere.

## Details

Bucket: `other`. Diagnostics only. Whether the helm shows this line to the user or only logs it was not traced.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-1/f2`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: Not filtered: a host connection breaking while it relays data is not a rare trigger in the
sense of FILTER.md's rare-diagnostics filter.

Location: `crates/farhelm/src/main.rs:3208`

Upstream failures in `stdio_proxy` are wrapped with .context(...) (`crates/farhelm/src/main.rs:3135`, 3144, 3149 and
3191). The exit path prints the error with `{e}` (`main.rs:3208`), and anyhow's plain Display shows only the outermost
context, so the `io::Error` is dropped. The initial-dial path in the same function uses `{error:#}` and keeps its cause
(`main.rs:3118`).

Fix: print `{e:#}` at line 3208.

Confidence: confirmed by source, not executed.
