---
kind: added
---

You can now use Claude Code in the agent pane on Linux x86-64 hosts. Claude (Farhelm) is off by default because using it may incur charges. Turn on Allow Claude (Farhelm) and folder trust in Settings → Agents → Claude Code. The launcher shows how to install the prerequisites on the session host. Use `--agent claude-direct` to choose the pane from the command line. A Claude model alone still opens terminal Claude.

Context for curation: the release candidates up to v0.49.0-rc.7 refused to start Claude (Farhelm) in your home folder or a folder above it. It can now start there.
