# Starting a session with an empty message file is reported as a success

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A script or an agent starts a session and passes the first message from a file or a pipe. The file was never saved, or
the program that should have written it failed. Farhelm starts the session anyway and prints its ID and "created". The
caller reports that the work has started. The user comes back later to a session with nothing to do. An empty message to
a running agent is refused, so only a new session hides the mistake.

## Details

`read_initial_prompt` (`crates/farhelm/src/main.rs:1255-1275`) checks only with `check_initial_prompt`
(`crates/farhelm-proto/src/launcher.rs:543-556`), which tests size and control characters. The check for running agents
next to it refuses blank text, and its comment says that initial prompts "retain their existing empty-text rule",
without a reason. The helm (`crates/farhelm-helm/src/agent_launch.rs:363-371`) passes the empty text on.

Fix: refuse a blank `--prompt-file`, and a blank standard input, for create and spawn, naming the source. A template
edit may still need `--prompt ''` to blank a saved prompt.

Suggested bucket: `other`, because the mistake starts outside Farhelm and the session itself is intact.

Confidence: confirmed from source that the empty message is accepted and passed on. How each agent treats it was not
checked.

Possible cover: only the code comment quoted above. No rule was found.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

## Additional evidence through a0074f6b

### An empty first message starts a direct-agent turn without the promised heading on the approval or waiting list

Reviewed commit: cedd535b337d1d4233c2cb903e0327008143483e

A launch with an empty first message looks like a plain launch in both headings, although Farhelm submits a first turn
to the integrated agent.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-1/l3` at `crates/gui/farhelm-gui/src/approvals/model.rs:239`.

CONTRACT/agent-cli-launch.md:410-415 (R-2Q33Z) requires both headings for a launch sending a message.
crates/farhelm-proto/src/launcher.rs:543-555,1105,1722 accepts and retains empty initial text.
crates/farhelm-helm/src/agent_launch.rs:361-377 filters by harness support only.
crates/farhelm-supervisor/src/service/core.rs:12663 and service/core/direct_agents.rs:1810 carry it to
direct_agent/acp.rs:2328,2583-2590,3450-3473, which issues session/prompt and starts a turn for any Some, including
empty. crates/gui/farhelm-gui/src/approvals/model.rs:239 excludes it while the box remains. Verify by following this
path and comparing model_tests.rs:923, which explicitly expects the omission. Base the heading on presence and update
that expectation.

Suggested bucket: other, inaccurate notice of an empty submission, no assumption of what the agent does with it.

Confidence: confirmed from source only.

Possible cover: none. R-2Q33Z exempts template saves, not empty submissions.

Proposed drop: none
