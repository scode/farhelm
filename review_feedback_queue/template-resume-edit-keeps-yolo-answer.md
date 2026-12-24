# An agent can change a template's resume command without saying again whether it bypasses safety checks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When an agent changes the command in a saved launch template, Farhelm makes it say again whether the command bypasses
safety checks. When the agent changes only the command used to resume the session, Farhelm does not ask, and the earlier
'no' now also covers a command nobody gave that answer for.

## Details

Bucket: `other`. The user approves a card that shows the new resume command and 'claimed YOLO: no', and an agent can
state No falsely anyway, so no approval is skipped. A reading that counts the carried-over answer as a safety bypass
would make it highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-CRWGR names only `--command` and does not mention resume commands, so it describes the
code without accepting the gap. (CONTRACT/agent-cli-launch.md R-HC4R4;
crates/farhelm-helm/src/agent_requests/INTERNALS.md R-CRWGR)

Location: `crates/farhelm-helm/src/agent_requests.rs:3507`.

`write_template_for_agent` (`crates/farhelm-helm/src/agent_requests.rs`) refuses an edit only when
`fields.command.is_some() && fields.yolo.is_none()` (`agent_requests.rs:3507`). An edit with only `resume_command`
passes, and `merge_template_fields` keeps the stored yolo beside the new text
(`resume_command.or(existing.resume_command)`, `agent_requests.rs:4073`, with `yolo.or(existing.yolo)` just above).
`check_template_shape` (`crates/farhelm-proto/src/launcher.rs`) checks only placeholder placement and characters.
R-HC4R4 (`CONTRACT/agent-cli-launch.md`) says 'A command line in a template write needs `--yolo` or `--no-yolo` with it'
and gives the reason 'a YOLO assertion is about one command line'; the comment above the check says keeping the old
answer 'would carry "not YOLO" over to a command nobody said it about'. R-TFMRJ (`CONTRACT/session-creation.md`) says
the assertion 'covers the resume command', so the resume command is a line the answer speaks for.

Route: `farhelm agent template edit NAME --resume-command CMD` on a command template saved with No, approved by the
user, then a launch from that template. On a host that asks before YOLO launches the stored No means no question at
create, and a plain Restart later runs the new resume command with no YOLO check (R-PSRNR).

Verify: call the edit path with fields holding only `resume_command` against a template with yolo false; the card is
raised instead of the '--yolo or --no-yolo' refusal. The refusal table near `agent_requests.rs:15503` covers only
`command`.

Fix: require the answer when `resume_command` carries text too, for edits of a template that holds an answer.

Confidence: the code path is confirmed from source, not executed; likely as a contract violation, the premise being that
R-HC4R4's 'command line' includes the resume command.

Possible cover: R-CRWGR (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`) restates the rule and also does not
mention resume commands.
