# `farhelm-desktop --licenses` crashes when its reader stops early

Reviewed commit: ef23349810bba254cff0fddb4508898995735594

## TLDR

Pipe `farhelm-desktop --licenses` into `head` or quit the pager early. After the requested text, the desktop binary
prints a Rust panic about standard output and exits with an error. Nothing is lost.

## Details

Bucket: `other`. Cosmetic. The reader already has the text it asked for.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-25. Confirmed in source
only.

At `crates/farhelm-desktop/src/main.rs:19`, `print!` writes the entire license text, which is larger than a pipe buffer.
Rust ignores SIGPIPE at startup. When the reader closes the pipe, the write fails and the macro panics.

The desktop binary cannot call the helper in the `farhelm` binary. Give it the same handling for writes and flushes.
Treat only a broken pipe as success.
