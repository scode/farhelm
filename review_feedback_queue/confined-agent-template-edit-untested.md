# No test checks that an agent in a sandbox or container is refused a template edit

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent inside a sandbox or container must not be able to change the user's shared templates, which later start
sessions on other machines. The code blocks this today. The test that says it checks every such request tries creating
and deleting a template but never editing one, so losing that one block would go unnoticed.

## Details

Bucket: `other`. A test gap on a trust boundary. The shipped code refuses the edit today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-agent-requests-1/f2`, `helm-agent-requests-3/f2`. Source and contract
analysis only, unless the text says otherwise.

Location: `crates/farhelm-helm/src/agent_requests.rs:16595`

`HelmAgentRequests::handle` refuses fleet-only verbs from a session-owned host through a hand-written list
(`agent_requests.rs:524-539`). TemplateEdit is one arm of it, at line 529. Nothing downstream repeats the scope check:
the dispatch arm at 869 calls `write_template_for_agent` without the scope.
`confined_agents_reach_only_their_own_environment` (16460) says 'every verb family is checked' and 'every other host,
template, clone and host verb is refused with the one scope sentence', and R-DFYFM
(`CONTRACT/agent-cli-environments.md`) names it as the enforcing test for 'the template write verbs'. Its refused list
holds Templates, TemplateCreate and TemplateDelete but no TemplateEdit. The only other test edit near an environment is
`ordinary_agents_cannot_delete_or_target_other_environments` (16931), whose origin is an ordinary host. The end-to-end
check in `crates/farhelm/tests/e2e/podman_environments.rs:891` tries only a create. Deleting the arm at 529 would
therefore pass these tests, and an agent in a sandbox could then ask to edit any shared template (skipping the card
where the host runs commands without asking).

Verify by searching the file for TemplateEdit and checking each origin.

Fix: add a TemplateEdit of the stored 'elsewhere' template to the refused list.

The gate is a `matches!` list, not an exhaustive match, so dropping `ParsedAgentVerb::TemplateEdit` from it, or adding a
new fleet verb without listing it, compiles. The other use of `AgentVerb::TemplateEdit` in the file (19689) is the
same-host permission test. The fix should also assert that the stored templates are unchanged, and could make the gate
an exhaustive match so that a new verb must choose.

Confidence: confirmed by source; no test was run.
