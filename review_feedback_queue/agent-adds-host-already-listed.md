# An agent asking to add a host that is already listed is told that the user declined

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user tells an agent to make sure that a build machine is set up in Farhelm. It already is, under another name. The
agent asks to add it. The user opens the card, looks over the dialog and presses Add, which answers "This host is
already in your list as "ci"". The only way on is Cancel, and Cancel counts as a refusal. The agent is told "the user
declined this request in Farhelm; nothing was done". It reports that the user said no, and does not learn that the host
is there or what it is called.

## Details

Bucket: `other`. The user is told clearly, and nothing is lost. The agent is misinformed.

`host_add_for_agent` (`crates/farhelm-helm/src/agent_requests.rs:3701-3720`) asks at once. The desktop app compares the
destination with its host list only when Add is pressed (`refused_before_contact`,
`crates/gui/farhelm-gui/src/hosts/add.rs:458-479`). Leaving the dialog sends Deny (`add.rs:846-905`), and the agent gets
the text at `crates/farhelm-helm/src/approvals.rs:598-603`.

A fix refuses before the card when the destination exactly matches a listed host, and names that host to the agent. The
user can still change the destination in the dialog, so the later check stays.

Confidence: confirmed from source.

Coverage: `R-0JSSM` specifies the refusal and says nothing about its timing for agents. Related:
`doomed-agent-requests-still-ask` and `closing-review-host-denies-request`.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
