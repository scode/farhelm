---
kind: fixed
---

When you replace a YOLO session and Farhelm asks before starting it, your answer now covers only the settings and the
host that the question showed. If the session changed while the question was open, nothing is replaced and the session
tells you to try Replace again. Before, only "Replace as guarded instead" checked this.

"Start, and don't ask again on this host" no longer changes the host's setting for a session that changed. If the
setting was already saved when the Replace is refused or fails, the session's message says that the host now starts YOLO
sessions without asking. The exception is a session that is neither in the list nor open: then only the host's settings
show the change.
