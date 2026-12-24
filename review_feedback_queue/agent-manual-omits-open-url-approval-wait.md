# The agent manual's list of commands that wait for the user leaves out `open-url`

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm tells agents which commands pause for the user's approval and to give those at least ten minutes. Opening a link
also waits for the user by default, but the manual does not say so. An agent that opens a link with its normal short
timeout can be cut off before the user answers, and may report a failure or ask again.

## Details

Bucket: `other`. Guidance text. The CLI prints a waiting notice after two seconds and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-2/f2`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm/src/agent_instructions.rs:255`

The manual says 'The user approves acting verbs by default. spawn, create, clone, rename, stop, restart, delete and the
template writes each wait' (`agent_instructions.rs:255-256`) and adds the host verbs further down. It then says to run
acting verbs with a timeout of at least 10 minutes (line 280). Links appear only as something the same-host permission
does not cover (line 262), and the generated verb line says only 'subject to the host's link permissions'
(`crates/farhelm/src/main.rs:239-243`). R-RS4TZ (`CONTRACT/agent-cli-approvals.md`) lists open-url among the acting
verbs that wait, with the matching link permission as the exception, and `AgentVerb::may_wait_for_user` returns true for
OpenUrl (`crates/farhelm-proto/src/lib.rs:2858-2880`). R-TFNEP (`CONTRACT/agent-cli-core.md`) says the manual tells
agents that acting verbs may wait up to nine minutes. Its two enforcing tests cannot catch this:
`every_agent_verb_appears_in_the_instructions` only needs the verb's name somewhere, and
`the_instructions_explain_the_approval_prompts` pins sentences around the verb list but not the list.

Fix: name open-url in the list with its own permission, or generate the list from `may_wait_for_user`.

Confidence: confirmed for the omission. How an agent reacts to its own timeout is not established.
