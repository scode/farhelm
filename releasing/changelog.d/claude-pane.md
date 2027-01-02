---
kind: added
---

You can now use Claude Code in the agent pane on Linux x86-64 and Apple silicon Mac hosts. Claude (Farhelm) is off by default because using it may incur charges. Turn on Allow Claude (Farhelm) and folder trust in Settings → Agents → Claude Code. The launcher shows how to install the prerequisites on the session host. Use `--agent claude-direct` to choose the pane from the command line. A Claude model alone still opens terminal Claude.

Context for curation: the release candidates up to v0.49.0-rc.7 refused to start Claude (Farhelm) in your home folder or a folder above it. It can now start there.

Context for curation: in the release candidates up to v0.49.0-rc.7, every new Claude (Farhelm) session said "Claude sent an update Farhelm doesn't recognize." at its first prompt. Claude (Farhelm) no longer shows that message. Farhelm logs the name of an update it doesn't recognize instead.

Context for curation: in the release candidates up to v0.49.0-rc.8, Claude (Farhelm) never showed the session's model and effort above the prompt. It now shows the ones Claude reports, even where they differ from the launch. Changing them still takes Restart with…. A session started before the update doesn't show its effort until you restart it.
