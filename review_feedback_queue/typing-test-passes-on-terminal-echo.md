# The basic typing test passes on the terminal's own echo

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test named for typing says it proves that typed text reaches the program and that the program's answer comes back.
It would still pass if the program never read anything. Other tests do check delivery, so this is a misleading test
rather than an unchecked behavior.

## Details

Bucket: `other`. Test quality only; other tests do check delivery.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/terminal-host/tests/host_lifecycle.rs:58-71`, `input_is_written_acknowledged_and_echoed`.

The test documents "Input reaches the program, is acknowledged once written, and the program's answer comes back in the
stream" and "cat's echo arrives as output". It starts `/bin/cat` on a pty with the kernel's default settings, where ECHO
is on (`open_pty` in `crates/terminal-host/src/spawn.rs` changes only VERASE and IUTF8). The line discipline echoes
"hello cat" when the host writes it, so `output_until("hello cat")` at line 71 is satisfied whether or not cat reads the
line. The `InputAck` only says the bytes reached the pty.

Delivery is really checked by `a_new_client_starts_from_the_accepted_snapshot` (line 449, which turns echo off), by
`a_resize_reaches_the_program_and_the_stream` (the shell must read `stty size`) and by
`a_short_input_reaches_a_waiting_program_in_one_read` (`host_process.rs`, raw mode without echo).

Verify: replace `/bin/cat` with a program that never reads; by this reasoning every assertion still holds (not run).
Fix: turn echo off first, or require the text twice.

Confidence: confirmed from source, not executed. The reviewer calls the finding weak because the behavior is covered
elsewhere.
