# A template name with a slash can't be saved from the app, and one an agent made can't be deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Naming a template `web/api` in the Templates editor fails with a message about a command path that does not say the name
is the problem. If an agent creates such a template with the user's approval, it is stored, and the app can then neither
save changes to it nor delete it. Renaming it leaves the first copy behind.

## Details

Bucket: `other`. The refusal is safe and nothing is lost, but the message does not name the problem, and a stored
template cannot be removed from the app.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-4/f7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-B39R9` requires the channel to refuse an encoded separator, which covers odd host ids
and does not say a template name may hold one. `R-MDN9D` and `R-G1759` list the name rules without separators.

Location: `crates/farhelm-proto/src/launcher.rs:714`

check_template_shape treats the name as the last URL segment but refuses only `.` and `..`
(crates/farhelm-proto/src/launcher.rs:712-727), and check_new_template_name refuses only whitespace
(launcher.rs:583-588). The GUI builds PUT and DELETE paths with the name as a segment
(crates/gui/farhelm-gui/src/templates/editor.rs:1608-1632), and ApiPath::api encodes a separator and accepts it. The
helm's UI channel refuses every command whose path encodes one before routing it
(crates/farhelm-helm/src/ui_channel.rs:875-879, ApiPath::encodes_a_separator). So Save, Save as template, Undo and
Delete are all refused for such a name. The agent path does not use a URL: write_template_for_agent runs the same two
name checks and then the shared store write (crates/farhelm-helm/src/agent_requests.rs:3467-3588), so
`farhelm agent template create` with a slash in the name is stored once approved. In the GUI, Delete on that template
shows only the path sentence. A rename succeeds on the PUT and fails on the old name's DELETE, leaving both. Route 1: +
New template, type `web/api`, Save. Route 2: an agent's approved create, then Delete in the Templates dialog. The way
out for a stored one is the agent's own template delete. No test that was read uses a separator in a name;
fields_tests.rs covers whitespace, taken names and length. Source inspection only, not executed.

Fix: refuse `/` and `\` for new names in the shared new-name rule, with a sentence about the name; and give already
stored names a way to be deleted and renamed, since refusing the character alone would leave them stuck. A configuration
import accepts such a name too, since its name check is check_template_shape on an empty template
(crates/farhelm-helm/src/store/config_bundle.rs:1878-1887). For the same reason the new rule belongs in
check_new_template_name and not in check_template_shape: there it would refuse a configuration that already holds such a
template.

Confidence: confirmed from source.

Possible cover: R-B39R9 (crates/farhelm-helm/src/ui_channel/CONTRACT.md) requires the channel to refuse an encoded
separator with an ordinary reply. It covers odd host ids and does not say a template name may hold one. R-MDN9D and
R-G1759 list the name rules without separators.
