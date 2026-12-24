# `farhelm licenses` piped into `head`, or a pager quit early, ends with a Rust panic message

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A person runs 'farhelm licenses | head', or opens it in a pager and quits before the end. After the text they asked for,
Farhelm prints a crash message about failing to write to standard output.

## Details

Bucket: `other`. Cosmetic: nothing is lost and the requested text is printed first.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-1/l7`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm/src/main.rs:2046`

The Licenses arm prints one string with `print!` (`crates/farhelm/src/main.rs:2045-2048`). The embedded dependency
notices alone are 908,141 bytes (`crates/farhelm/notices/dependencies.txt`), far more than a pipe holds, so a reader
that stops early leaves the write failing. Rust ignores SIGPIPE at startup, a search of the farhelm, supervisor, common
and helm crates finds nothing that restores it in the shipped binary, and `print!` panics on a write error, so the
default panic hook prints its message and the process exits 101. main installs a silent panic hook only for hook
commands and the custom-agent reporter. The listings (2977, 2980) use the same macros, so a listing larger than the pipe
buffer would do the same; 'custom-agent spec' (2032) and 'agent instructions' (2722) are small enough that this normally
does not show on Linux.

Fix: write through a locked stdout and treat BrokenPipe as a normal end.

Confidence: confirmed by source, not executed.

Possible cover: none found; R-973H7 is cited for the notices' coverage, not for how output ends.
