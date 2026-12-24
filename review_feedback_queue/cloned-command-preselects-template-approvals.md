# After Clone of a command session, Save as template starts with Approvals ticked by nobody

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user clones a session that ran a plain command, switches to the Agent tab, picks an agent and saves the setup as a
template. The Approvals line starts ticked although nobody chose a permission. Unless the user unticks it, the template
resets approvals to the agent's default each time it is applied.

## Details

Bucket: `other`. The checkbox is visible before saving, and the saved value is the agent's own default.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-templates-5/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `launcher/draft_tests.rs:864-868` and `:892` assert the mark on purpose, but for the
permission warning banner (`R-5RZZ4`), not for Save as template.

Location: `crates/gui/farhelm-gui/src/launcher/draft.rs:730`

LaunchDraft::clone_of calls seed_launch. For a command launch seed_command sets self.agent.permissions_explicit = true
(draft.rs:730), and the Legacy arm does the same (draft.rs:659), while the Agent tab's permission stays
AgentChoices::default(), None. switch_agent and reconcile (draft.rs:860-890, 1015-1060) do not clear the mark. save.rs
from_draft therefore offers permissions as Some(None) ('state.permissions.is_some() || explicit_permissions'), and its
checked filter (save.rs:112) checks it. R-VB8K5: 'Permissions and a wrapper prefix are checked only after an explicit
choice (the user changed or cleared them)', and its why: 'a passive remembered value must not become a template edit.'
templates/INTERNALS.md R-GESSP says the marks are the draft's own, 'set by its hand-edit methods (which applying a
template goes through too)'; the seeding above also sets one, so that text does not describe the code. The wrapper
prefix does not have the problem, since switch_agent sets wrapper_explicit to false. save_tests.rs
clone_checks_its_launch_choices_and_offers_its_placement_unchecked clones only an agent session, so no test covers this.

Verify: Clone a command session, Agent tab, choose Codex, Save as template.

Fix: keep the mark for the escalation banner but give save.rs a separate signal (a restored or edited permission),
rather than clearing the mark.

Confidence: confirmed from source, not run.

Possible cover: the mark is set on purpose, but for another reader. launcher/draft_tests.rs:864-868 asserts it for a
cloned command session with the message 'nothing passive to escalate from on its Agent tab', and :892 asserts it for a
legacy launch; both concern the escalation banner (R-5RZZ4). Neither the tests nor the field docs (draft.rs:255-262)
mention Save as template.
