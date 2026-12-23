# A permission request or answer in a broken JSON line leaves the agent waiting forever

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

When the agent asks for permission for an edit whose text contains one damaged character, Farhelm cannot read the
message and just skips it. The agent keeps waiting for an answer that never comes and the session looks busy until the
user cancels. After three such lines there is not even a notice.

## Details

Bucket: `high`. The session hangs until the user cancels, and nothing explains why. No data is lost. How often an agent
writes such a line is not established, although the plan behind the reviewed change treats one cause as real. That plan
put lost answers out of scope and did not mention lost permission requests.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `acp-approvals/f3`

A permission request or answer in a broken JSON line is never answered or recovered from: the agent waits forever while
the session shows Working

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:4722` (findings log line 3).

Commit: e734645f07093eba5de0e895f525f62ace42e65b chose and specified this handling; before it such a line was plain
noise, so the missing reply itself is older.

Details: on_line's Err(_) arm calls lose_kept_actions and noise() and returns. The commit's own example (half an emoji,
`\ud83d` alone, in a diff) applies equally to a session/request_permission carrying that diff: no reply goes out and no
pending request exists, so the turn stays open. The same for a broken prompt answer (turn never ends), a broken setting
answer (every /clear is refused until Restart) and a broken session/new answer (stuck in Clearing, holding prompts and
refusing Restart, R-BWGME). For a line dropped for length the driver distinguishes these: on_dropped runs on_gap unless
is_notification_head(head), precisely because an unreadable non-notification 'may have been an answer or a request'. A
broken line is given notification treatment without looking at its head, though the head is available and usually intact
(the damage is in the payload). Doc comment on lose_kept_actions justifies it as 'only one message is missing', which is
just as true of the dropped line.

Fix: in the Err arm, for a line starting with '{', route through the same is_notification_head decision as on_dropped
(gap handling when it is not a notification). The test an_unreadable_message_leaves_everything_else_alone uses
notification lines plus a mid-line cut whose envelope is intact, so it should still pass.

Verify: feed a request_permission line with a lone surrogate in a ready turn; nothing is sent, turn stays certain.

Suggested bucket: high (session hangs until cancelled; no data lost). Confidence: confirmed from source that no reply or
recovery happens; how often agents emit such lines is not established.

possible_cover: R-2G0T3 says a broken line has 'the effect of a notification dropped past 4 MiB, since the driver cannot
tie them to a call', and R-GB1W8 says non-protocol output is skipped. Neither mentions a lost request or answer.

proposed_drop: none
