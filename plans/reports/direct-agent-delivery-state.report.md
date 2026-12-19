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

### Landing

#### What else landed

This was the only plan in its round. Since its PRs' base, main had gained five changes: a fix to a flaky terminal host
test (#5727), the desktop's explanation of login shell failures at startup (#5728), the prompt-history refactor in the
prompt editor of directly integrated agents (#5729), the supervisor's cleanup record after a failed Restart (#5732), and
a shared polling helper in the terminal host tests (#5731). #5732 also reworded a comment in the same supervisor file as
this plan, on a different function (the one that handles a failed direct-agent Restart's leftover processes), so the two
edits are independent. #5729 changes only the desktop's editor, which still resends nothing itself: after a lost
connection, the supervisor alone decides what the agent gets again. None of the five changes how messages reach a
directly integrated agent, and the landing's cross-plan review found no interaction. The only conflict was in TODO.md,
where this plan and main each removed different entries; all removals were kept.

#### The landing's spec review

It ran, because main had gained code since the PRs' base, and was clean. The reviewer compared each part of the
supervisor's handling of messages to the agent, old and new, and found the same result in every reachable case: which
messages the supervisor stops tracking because the agent has them, which it sends again because the host never accepted
them, which it keeps watching until the host finishes writing them, and which it reports as lost. What the supervisor
saves and what it sends the host are unchanged. The one spec change, to the description of how a restarted supervisor
takes over a running agent (R-1PMHJ), is the wording the plan was approved with, word for word: it now says that only
messages the host never accepted are sent again, where it used to say that nothing already sent is. Nothing main gained
changes a rule this plan relies on.

It recorded two optional points. The one-line summary of the takeover rule ("without repeating input") could be made
plainer; it is still true, because resending a message the host never accepted is not a repeat. And the new recovery
test could be listed as one of the tests that enforce the rule that prompts, permission answers, cancels and
conversation clears are saved before sending and resent only if the host never accepted them (R-650Q4). Neither needs a
follow-up unless you want the wording tightened.

#### Fixes the landing made

None. The independent cross-plan review also compared old and new behavior. It agreed that the change keeps behavior and
is no bigger than the plan asked for: one internal type with three small helpers. It noted that the new test checks a
reconnect that keeps the supervisor's live state only in the case where the host has already accepted the third message.
That is the only case that can happen: the host handles input in order, so by the time it accepts the later checkpoint
it has accepted the third message too. This is not a coverage gap.

Nothing in the executor's report was made untrue.

#### Checks

Checks run now, on the plan's two PRs rebased onto the latest main, which is the tree that landed:

- `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all -- --check`, `dprint check` on the changed Markdown
  files, `python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py` (one unrelated warning about an
  old citation in the triage archive) and `python -B scripts/check-test-sleeps.py` (319 delays inspected, none lacking a
  rationale).
- On the test worker (arm64 Linux): `cargo clippy -p farhelm-supervisor --all-targets -- -D warnings`, clean. Then,
  through the recorder,
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(/^direct_agent::/) | test(/^hosts::agent_client::/) | test(host_restart::)'`
  (60a2ce56-c121-437b-a2e2-026fba74735a, 266 passed): the executor's own selection again, plus the supervisor's restart
  tests, since main had gained a restart cleanup change that also edited a comment in the same supervisor file. The
  tests reported as skipped are only those outside the selection, not tests that skipped themselves at runtime.

Reused: the executor's diff whitespace check from the delivered stack, since the rebase left the plan's own diff
unchanged. Its test, Clippy and formatting runs are superseded by the reruns above on the landed tree.

Skipped: other crates' tests and the end-to-end suites, since the change stays inside the supervisor's record of
messages to a directly integrated agent and changes no saved format, wire message or interface; and macOS, which an
unattended landing cannot reach.
