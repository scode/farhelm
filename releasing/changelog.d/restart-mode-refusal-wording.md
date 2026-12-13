---
kind: none
---

Nothing changes for someone running Farhelm: only an agent that still passes the long-removed `--mode` flag to
`farhelm agent restart` ever sees this text, and the flag is refused as before. The refusal now says that Restart has a
single mode and to drop the flag, instead of promising that every restart resumes the session's own conversation, which
is not quite true (a Claude session whose transcript is gone starts fresh).
