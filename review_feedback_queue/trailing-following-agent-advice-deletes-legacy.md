# Following agent advice deletes a legacy template that neither the CLI nor editor can recreate under its old name

Reviewed commit: 7315dc54ed011be33eea140b9ff784e6f47aee1d

## TLDR

An agent following the edit refusal can delete a template whose original name cannot be re-entered through the CLI or
editor, breaking references to it.

## Details

Reviewers differed on priority. This entry keeps the higher assessment (highest). The narrower assessment below applies
if the additional consequence cannot occur.

Review launch-7/f1 at 7315dc54ed011be33eea140b9ff784e6f47aee1d

crates/farhelm-helm/src/agent_requests.rs:3837-3846 and crates/farhelm/src/agent_instructions.rs:269-272 recommend
deletion without checking name eligibility. The approved delete at agent_requests.rs:4004-4040 removes the existing
definition. Creation at :3717 invokes crates/farhelm-proto/src/launcher.rs:738-748, rejecting internal whitespace and
path separators. Compare the legacy-name edit test at :16376 with kindless_template_edits_respect_the_saved_agent_type.
Direct callers to Templates for these names and qualify R-4BFBR and the manual. This is independent of hidden commands
in c1.

Suggested bucket: highest, loss of a user-owned saved name that cannot be recreated if the advised deletion is approved.
Confidence: confirmed by source, approval path required, not necessarily a fresh user click
(crates/farhelm-proto/src/approvals.rs:456-480). The store permits legacy names for GUI undo, but the agent delete has
no such undo, so the loss is of the name through the CLI and editor. Clarification after checking R-Y9CTY: the
lower-level PUT remains permissive for Undo (crates/farhelm-helm/src/templates.rs:51-76), so an operator with a saved
definition and direct API access could restore it.

Possible coverage: launch-4 l2. CONTRACT/templates.md R-G1759 explicitly permits keeping legacy names. R-4BFBR does not
address irreversibility.

### Related report from launch-4/l2

An agent following Farhelm’s advice can delete a saved template and then find that Farhelm refuses to create its
replacement under the same name.

Review launch-4/l2 at 7315dc54ed011be33eea140b9ff784e6f47aee1d (later change to #6883, cross-group, launch-7 owns this
finding. Deduplicate there, since #6883 itself gave in-place advice)

Source only. Compare crates/farhelm/src/agent_instructions.rs:269-271 and
crates/farhelm-helm/src/agent_requests.rs:3826-3847 with :3713-3719 and :4004-4040. A historical agent template with
internal whitespace or a slash and no command can be edited and deleted. Asking to add a command triggers unconditional
recreation advice. The approved delete commits separately with no Undo. The relay accepts those names on delete
(crates/farhelm-supervisor/src/service/handlers.rs:4441,4498-4507). Creation then necessarily fails
check_new_template_name (crates/farhelm-proto/src/launcher.rs:738-745). The shortcut warning does not mention that the
name will be lost. Direct these edits to Templates for in-place changes, and narrow the manual and R-4BFBR accordingly.
Test the refusal guidance with historical names.

Suggested bucket: highest because following explicit guidance loses a durable named template. Whether an agent follows
it is contingent, but the deletion and subsequent refusal are both supported by shipped paths. Confidence: confirmed by
source, no execution.

Possible coverage: R-4BFBR prescribes recreation for the general case but does not acknowledge failure to recreate
historical names under R-G1759.

### Related report from terminal-7/l6

An agent adding a command can be told to delete a template whose old name Farhelm will refuse to create again, even with
no hidden command.

Review terminal-7/l6 at 7315dc54ed011be33eea140b9ff784e6f47aee1d

crates/farhelm-helm/src/agent_requests.rs:3713-3719 checks names on creation alone. Lines 3837-3846 give recreation
advice based solely on the saved choices and edit. crates/farhelm/src/agent_instructions.rs:270 repeats it.
CONTRACT/templates.md:633-636 explicitly permits editing and deleting historical names.
crates/farhelm-proto/src/launcher.rs:738-745 blocks whitespace, slash and backslash on creation. Compare the existing
test at agent_requests.rs:16376-16421 with the implicit-agent edit branch. Check the existing name before giving this
remedy, advise asking the user to edit in Templates instead, and qualify the manual. Test a legacy name with only an
agent choice.

Suggested bucket: other, confirmed misleading recovery instructions. The refusal itself writes nothing. Deletion
requires a separate approved action and the established loss is the original name, not an unrecoverable hidden command.
Confidence: confirmed by source.

Possible coverage: Launch-4 l2, coordinate as one finding. R-G1759 and R-4BFBR.
