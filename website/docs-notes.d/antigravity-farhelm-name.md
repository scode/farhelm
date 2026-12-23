# Antigravity (ACP) is now called Antigravity (Farhelm)

The experimental Antigravity agent that Farhelm draws itself is named `Antigravity (Farhelm)` everywhere the app and the
CLI's readable output name it: the launcher, Settings → Agents, the session list, restart messages, template errors and
`farhelm agent instructions`. The Antigravity page and others under `agents/`, `using/` and `how-it-works/` still say
`Antigravity (ACP)`, in prose, screenshots and callouts, and link to headings named after it (`#antigravity-acp`,
`#antigravity-acp-sessions`), whose anchors change with the headings.

Unchanged, so do not rename these:

- the command-line name, `--agent antigravity-acp`, and `antigravity-acp` in listings and JSON;
- `agy acp`, and mentions of the Agent Client Protocol itself;
- the terminal agent's name, `Antigravity`;
- the published release notes and their shots, including `scripts/docs-shots/release-notes.py`, which still clicks the
  chip by its old ID.

The launcher chip's element ID follows the name, so a docs shot that clicks it now needs
`id:launcher-harness-Antigravity (Farhelm)`.

The notice at the top of such a session and the Agent tab's hover help no longer name the agent.

Rules: R-GXK7M in `CONTRACT/harness-antigravity.md`, and `website/EDITORIAL_RULES.md`, "Vocabulary".
