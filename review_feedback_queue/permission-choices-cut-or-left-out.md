# The permission question can show a cut answer label or leave answers out

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a directly integrated agent asks for permission, what it asks to do is always shown whole or the request is
cancelled. Its answers are not held to that: one longer than 1 KiB is shown cut short and can still be picked, and
answers after the 64th are left out without a word. A choice such as 'always allow' with a long command or path list
could be approved without its whole scope being readable.

## Details

Bucket: `other`. The cut is marked, so the user is told text is missing, and no shipped agent is shown to send labels
over 1 KiB or more than 64 options. An agent shown to put the allowed command or scope in such a label would move it to
`highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-acp-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover for triage: FILTER.md's unestablished-route filter, since no agent is shown
to send such labels. Not applied, because the cut and the omission contradict R-N40W8, which promises 'the exact
untruncated action and options'.

Location: `crates/farhelm-supervisor/src/direct_agent/acp.rs:4004`.

on_request builds the options at crates/farhelm-supervisor/src/direct_agent/acp.rs:4004-4016 with .take(MAX_KEPT_LIST)
and label: clamp_label(&option.name). MAX_KEPT_LIST is 64 and MAX_KEPT_LABEL 1024
(crates/farhelm-supervisor/src/direct_agent/transcript.rs:80 and :84); clamp_text (same file, from :89) cuts and appends
the marker. The refusal chain at acp.rs:3857-3865 cancels a request whose option ID or kind is too long, but checks
neither the label's length nor the number of options, and looks only at the first 64. No notice says anything was left
out. CONTRACT/direct-agents.md R-N40W8 (summary) says the request shows 'the exact untruncated action and options', and
R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md) cancels a request whose action cannot be held whole.
The stream itself allows labels of 4 KiB (crates/farhelm-proto/src/direct_agent.rs:73), so 1 KiB is not forced by the
wire.

Verify by reading the two functions; no test covers an option name past the cut:
pending_permission_requests_have_a_byte_budget (crates/farhelm-supervisor/src/direct_agent/acp/tests.rs:4167) uses
1000-byte names, just under it, and its doc comment takes 64 options as the most a request carries.

Fix: treat an option label past the stream's label bound, or more than the kept number of options, as something Farhelm
cannot show in full and answer the request cancelled with a notice, or keep labels up to the wire bound and cancel past
it.

Suggested bucket: other. The cut itself is established in shipped code, and the marker is visible, so the user is told
text is missing; no shipped agent was shown to put more than 1 KiB in an option name or to offer more than 64 options.
An agent shown to put the allowed command or scope in a label that long would move it to highest (approval of something
not shown). Confidence: confirmed for the cut and the omission; the trigger from a real agent is not established.

possible_cover: no rule; R-N40W8 states the opposite. Two other reviewers considered the option count and set it aside.
