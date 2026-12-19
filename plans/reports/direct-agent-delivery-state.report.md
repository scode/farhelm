# Distinguish retries from duplicate messages

## What this was about

When the supervisor loses its connection to a directly integrated agent's host, a missing acknowledgement can mean the
host never accepted a message, is still writing it, or finished writing it. Retrying in the last two cases could give
the agent a prompt or permission answer twice. Giving up in the first case would lose it.

The supervisor now represents each message as waiting for a position, assigned a position, sent on this connection, or
accepted on an earlier connection and awaiting evidence from the host. Whether a saved checkpoint covers the message is
a separate fact. The old flags could represent contradictory states. We found no change needed to how Farhelm handles
any reachable state.

## Things you should know

The new test starts with three messages in a checkpoint. One was acknowledged, one was accepted and one hasn't gone out.
It checks the exact byte ranges left pending and offered again as the second message goes from wholly unwritten to
partly written to finished. Only the third gets a new position. A separate client test checks that it waits for the
previous write to finish.

On a second disconnect, the test distinguishes a retry after rebuilding from the checkpoint from a reconnect that keeps
the supervisor's live state to read deferred output. In the latter case a later checkpoint has already been accepted on
that connection. The host must have accepted the third message by then, even if some bytes still await a write. The test
supplies the host's reported positions. It doesn't measure what the agent read from the pipe.

The old description of recovery ruled out retrying anything the supervisor sent. It now says that only input the host
never accepted gets retried. The data exchanged and stored stays the same.

## Open questions and possible follow-ups

The explicit cases distinguish a safe retry from duplicate delivery without relying on prompt text or timing. The next
useful check would be to lose the connection just before and just after the host accepts a checkpoint removing a queued
prompt. Compare the restored queue and warnings to see whether the user can tell if the prompt might still go. That work
and ambiguous conversation clears remain separate.

## PRs

- [#5730](https://github.com/scode/farhelm/pull/5730/changes) checks recovery across two disconnects.
- [#5733](https://github.com/scode/farhelm/pull/5733/changes) makes the delivery states explicit.

## Checks run, reused and skipped

All runtime checks ran on Linux through the recorder with pinned nextest, four slots and no retries, using
`cargo nextest run -p farhelm-supervisor --lib -E '<selection>'`.

- The original single-message reconciliation test passed at c43161b0 (35286fe8-20f6-4af5-add9-6f1982959763). The first
  draft of the new test passed at 3e19c450 (232da549-ac2f-46c9-91c3-e611e52b393a). After review the revised test and the
  client's one-at-a-time input check passed at f5ab5a0b (d60f2a5e-1b48-4095-933b-d5777fb9bfa6).
- At 0db3cd24 all 252 tests selected by `test(/^direct_agent::/) | test(/^hosts::agent_client::/)` passed
  (686c9a7f-48f4-4c7e-9e82-38226c8ba159), including saved checkpoint bytes, adoption and asynchronous delivery.
  Supervisor formatting and all-target Clippy with warnings denied, the test sleep check, dprint on the changed Markdown
  and the TODO assignment check passed. Reused those results because only a comment changed afterwards. The final diff
  and spec structure checks passed.
- Skipped the workspace and desktop suites. The change stays inside the supervisor's delivery record and keeps the host
  protocol, saved formats and UI unchanged.

## Review gate

Opus 5.5 at high effort reviewed each PR. The first review led to separating the two reconnect paths and covering the
last message accepted but only partly written. The second found no behavior change and flagged the same overstatement in
a comment, now corrected. User-facing text review was skipped because no in-app wording changed. The refactor and the
full stack each passed spec review at b70d61ed.
