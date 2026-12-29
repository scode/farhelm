# Unterminated pre-exit stderr line omitted from chat crash notice when stderr stays open

Reviewed commit: b4aae43eca6a3a2af62afb6a036621311735abc9

## TLDR

If a ready chat agent crashes after writing an error message to stderr without a trailing newline while a background
process (such as a spawned tool or MCP server) still holds stderr open, the chat transcript's unexpected-exit notice
omits that final error line — or does not appear at all if no earlier post-ready stderr line had a newline.

## Details

In `crates/agent-host/src/host.rs:596-615`, when the agent exits, `reap_child` drains available bytes from stderr into
`AgentEvent::Output { stream: Stream::Stderr, .. }`, but only emits
`AgentEvent::StreamClosed { stream: Stream::Stderr, .. }` when `read()` hits EOF
(`crates/agent-host/src/host.rs:672-682`). If any descendant still holds stderr open, `read()` returns `EAGAIN`, no
`StreamClosed(Stderr)` is journaled, and `finish_drain` immediately journals `AgentEvent::Exited`.

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1255-1274`, `Core::on_output` buffers bytes without a trailing
`\n` in `self.stderr.partial` without pushing them to `self.stderr_tail`; `self.stderr.finish()` is only called in
`Core::on_stream_closed(Stream::Stderr)` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1723`). As a result,
when `Core::on_exited` (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1623-1643`) checks
`!self.stderr_tail.is_empty()` and formats `self.excerpt("Last output before the agent ended")`, any pre-exit stderr
bytes still in `self.stderr.partial` are ignored. Even if the descendant later closes stderr and triggers
`on_stream_closed(Stderr)`, `Exited` has already been emitted to the transcript. `R-8SQ2T`
(`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) accepts omitting stderr that arrives _after_ exit, whereas
these bytes arrived before exit and were already delivered prior to `Exited`.

To verify: feed a ready `Core` `on_output(at, Stream::Stderr, b"fatal: oom", 4)` (without `\n`), then
`on_exited(ChildExit::Code(1), 5, false)` without an intervening `on_stream_closed(Stream::Stderr)`. Observe that
`self.stderr.partial` holds `b"fatal: oom"` while `self.stderr_tail` is empty and no `NoticeKind::Error` is emitted
before `Exited`.

Fix: flush `self.stderr.finish()` (and pass the resulting line through `self.on_stderr_line(&line)`) in
`Core::on_exited` before evaluating `show_tail` and `self.excerpt(...)`, or include the cleaned `self.stderr.partial`
when building the crash excerpt.

- **Suggested bucket**: `other` (diagnostic omission requiring both an unterminated final stderr line and stderr
  remaining open past child exit).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (`R-8SQ2T` accepts post-exit stderr only, not pre-exit bytes already drained before
  `Exited`).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `direct-agent-supervisor/f2`).
