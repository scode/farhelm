# A command waiting for approval crashes if its stderr is closed, losing the id of a session still created

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent runs a create, spawn or other command that needs approval, with its error output going to a pipe whose reader
has already exited. After a couple of seconds Farhelm tries to print 'waiting for approval', the write fails and the
command crashes. The card is still on screen; if the user approves it, the session is created anyway, while the agent
saw a failure and has no id. A retry without a key can create a second session.

## Details

Bucket: `other`. The trigger is uncommon, the created session is visible in the list, and an idempotency key makes a
retry safe. It would be `high` if a common agent harness were shown to run commands with an unread stderr pipe; nobody
looked for one.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `cli-1/f3`, `cli-2/f1`, `cli-3/f1`, `cli-1/l3`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-MCNT4 requires a fallible write for the later create and clone confirmation line only;
it doesn't mention the notice.

Location: `crates/farhelm/src/agent_client.rs:554`

`relay_request` prints `APPROVAL_NOTICE` with `eprintln!` after `APPROVAL_NOTICE_DELAY`
(`crates/farhelm/src/agent_client.rs:547-557`). `eprintln!` panics when the write fails, which abandons the pinned
exchange future after the request was sent. R-HFCDH (`CONTRACT/agent-cli-approvals.md`) says an approval that arrives
after the asking CLI is gone still carries out what the card showed. `crates/farhelm/src/main.rs:2855-2873` avoids this
same panic for the confirmation line, and R-MCNT4 (`crates/farhelm/src/agent/CONTRACT.md`) says an unwritable stderr
never fails a create that succeeded, but a create that waited for a card reaches the notice first. Every verb for which
`may_wait_for_user` is true takes this path. Condition: stderr is a pipe with no reader (Rust ignores SIGPIPE, so the
write returns an error). The one test of the notice, `spawn_cli.rs::a_slow_answer_prints_one_waiting_line_on_stderr`
(named by R-M5C5G), reads stderr and cannot catch this.

Fix: `writeln!` to stderr with the result discarded, as the create arm does.

The effect is wider than creates. Rename, stop, restart, delete, template and host writes and open-url lose their result
the same way. The panic unwinds out of `main` and drops the exchange, so nothing goes through `lost_reply` and nothing
is printed on stdout even if the request later succeeds. R-MBTTZ (`crates/SHARED/agent-relay.md`) wants every
non-definitive ending of a handed-on mutation to say that the outcome is unknown. The work continues without the caller:
the relay keeps the mutation (R-XMMNT), and R-S6GA7 (`INTERNALS.md`) says a client that disconnects 'loses the reply,
never part of the work'. An idempotency key makes the retry safe (R-ZEPEX, R-9W2C0). No reset of SIGPIPE was found in
`crates/farhelm/src/main.rs`.

Smaller calls with the same cause: the Delete notice (`main.rs:2814`, 2816) and the cut-listing warning (`main.rs:2984`)
panic after the work succeeded and stdout was written, which turns success into a nonzero exit. The restart warning
(`main.rs:2741`) runs before dispatch and loses nothing. The same discarded `writeln!` fixes them.

How to verify: a process test whose child has a stderr pipe with a closed read end and a mock that answers after 3 s.
How often agents run the command with an unwritable stderr is not established.

Confidence: confirmed by source, not executed.

Possible cover: R-MCNT4 states the intent for the confirmation line only; none covers the notice.

Second route, merged when recorded: `farhelm agent delete` can report failure after the delete succeeded if its stderr
is closed

Location: `crates/farhelm/src/main.rs:2814`

The Delete arm of `run_agent` prints `deleted <id>` on stdout (`crates/farhelm/src/main.rs:2812`) and then the notice or
the archived line with `eprintln!` (`main.rs:2814`, 2816). `eprintln!` panics when the write fails, so the process exits
101 after a completed delete. Create and clone avoid this with a discarded `writeln!` and a comment giving the reason
(`main.rs:2855-2873`); R-MCNT4 states it for those two only. Reached only when the delete reply carries a notice or
archived=true and stderr is a pipe with no reader. The notice also goes to the notices bell (R-XSZ2K). The self-restart
warning at `main.rs:2741` has the same shape but runs before dispatch, so there the restart is simply not sent.

Fix: the same discarded write.

Confidence: confirmed by source, not executed.

Possible cover: R-3NK5P (`crates/farhelm/src/agent/CONTRACT.md`) sets the streams but not the failure; R-MCNT4 covers
only create and clone.
