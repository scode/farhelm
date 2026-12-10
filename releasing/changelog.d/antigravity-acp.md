---
kind: added
---

Experimental: you can now launch Antigravity through the Agent Client Protocol, as the new **Antigravity (ACP)** agent
type beside the existing terminal mode, with its own terminal-styled view, permission questions answered in the
session, and exact Waiting status. It is labeled experimental wherever it appears; the ordinary Antigravity terminal
mode is unchanged.

This is the plan's release note (`directly-integrated-harnesses-acp`), drafted with the protocol, helm and CLI PR, which
adds the agent type: the agent type, its launch rules and the protocol messages its view will use. That PR alone does
not run it yet; a supervisor refuses to start one until the supervisor PR lands. Later PRs of the same plan complete the
feature (the supervisor runtime, the desktop view, the docs) and will edit this fragment, so the curator should read it
against the whole plan's merged state.

From `farhelm agent`, the agent type is `--agent antigravity-acp`; it accepts `--prompt` and `--conversation` and cannot
be the declared agent type of a `--command` launch.

Caveat: `antigravity-acp` is now a reserved agent name. A custom agent registered with the ID `antigravity-acp` before
this release keeps its sessions, saved templates and launcher entry and can still be edited, but
`--agent antigravity-acp` now starts the new built-in agent type instead of it, and `farhelm agent agents` may list
both; register it again under another ID to reach it from the agent CLI.

The PR bumps the protocol (to 97): report it for release testing, with no public remote-hosts entry.
