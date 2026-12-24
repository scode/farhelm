# `farhelm agent clone --help` says an omitted folder comes from "this session", not the source session

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The help for cloning a session says that leaving out the folder or title copies 'this session's'. Everywhere else in the
command's help, 'this session' means the one the caller runs in. An agent cloning a different session is told the copy
starts in its own folder, while it really starts in the source's folder.

## Details

Bucket: `other`. Wrong help text beside a correct manual. The approval card gives the user a chance to notice the
folder.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `cli-1/f5`. Source and contract analysis only, unless the text says otherwise.

Location: `crates/farhelm/src/main.rs:483`

`AgentCmd::Clone` documents --cwd as 'Working directory; omitted copies this session's.'
(`crates/farhelm/src/main.rs:483`) and --title as 'Display title; omitted copies this session's.' (`main.rs:486`). The
verb requires --source-session, which can name any session. The helm uses the source:
`request.cwd.unwrap_or(source.cwd)` and `request.title.unwrap_or(source.title)`
(`crates/farhelm-helm/src/agent_requests.rs:4294`, 4316). The same help uses 'this session' for the caller at Hosts
('marking this session's own'), Sessions ('marking this one') and Delete ('never this session'). The generated manual
says it correctly (`crates/farhelm/src/agent_instructions.rs:236-237`: cwd, title and the source's launch inherit). The
wording dates from 36d5bb55a (#287). The likely harm is an agent leaving out --cwd because it expects its own folder, so
the new agent works in the source session's folder; the approval card gives the user a chance to notice, unless asking
is off for that host.

Fix: say 'omitted copies the source session's' in both lines.

Confidence: confirmed by source, not executed.

Possible cover: R-7K4D5 (`CONTRACT/agent-cli-core.md`) says clone copies an explicitly named source.
