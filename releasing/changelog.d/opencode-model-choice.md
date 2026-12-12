---
kind: fixed
---

Choosing a model for a new OpenCode 2.x session no longer makes OpenCode exit with an unrecognized flag. If the host or a wrapper already sets `OPENCODE_CONFIG_CONTENT`, a session with a chosen model exits before OpenCode starts. Leave **Model** blank to keep those settings.

OpenCode's child processes can inherit the model setting. Plain Replace copies the old command, which can still fail. Replace with rebuilds the command but can delete the original session even if OpenCode fails to start. New and the launcher's Clone keep the original.
