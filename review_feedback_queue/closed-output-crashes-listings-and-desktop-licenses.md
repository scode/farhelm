# Listings and `farhelm-desktop --licenses` end with a crash message when their output is closed early

Reviewed commit: ef23349810bba254cff0fddb4508898995735594

## TLDR

A person pipes a long listing, such as `farhelm agent sessions`, or `farhelm-desktop --licenses` into `head`, or quits a
pager before the end. After the text they asked for, a Rust crash message about failing to print to standard output
appears, and the command ends with an error status. Nothing is lost.

## Details

Bucket: `other`. Cosmetic: the requested text is printed first and nothing is changed.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-25. Read from source, not
run.

Coverage check when recorded: partly covered. `licenses-output-panics-on-closed-pipe.md` holds the same crash for
`farhelm licenses`, which `plans/queue/agent-commands-answer-cleanly.md` (PR 1) fixes. That report mentions the listings
in passing, but the plan does not build them, nor `farhelm-desktop --licenses`. This file is what remains.

Location:

- `crates/farhelm/src/main.rs:3007` and `:3010`: `print_agent_listing` prints the JSON with `println!` and the table
  with `print!`.
- `crates/farhelm-desktop/src/main.rs:19`: `--licenses` prints all notices with `print!`.

Both macros panic when the write fails. Rust ignores SIGPIPE at startup, so a reader that has gone away makes the write
fail instead of ending the process. The desktop app's notices are far larger than a pipe holds, so any reader that stops
early gets there. A listing must be larger than the pipe buffer (64 KiB on Linux), or its reader must close before the
listing is printed.

Fix: reuse the function that PR 1 of `agent-commands-answer-cleanly` adds for `farhelm licenses`, which writes to a
given writer and treats `BrokenPipe` as a normal end. The desktop app cannot call into the `farhelm` binary crate, so it
needs its own few lines or a shared place for them. For a listing, still print the notice about a cut list on stderr.

Confidence: confirmed by source, not executed.
