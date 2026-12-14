---
kind: fixed
---

Changing a host's destination while Farhelm was still answering the old one no longer leaves the host showing the old
destination's refusal. In the worst case the old destination reported that another Farhelm manages it, and the edited
host then kept showing "managed by another Farhelm" whenever the new destination could not be reached, with **Retry**,
setup and update refused until the helm restarted or the host was edited again.

Context for curation: the same window also showed **Sign-in needed** for a moment over an edited host, or right after
pressing **Sign in** while the helm was starting with a host already waiting for sign-in. The startup half touches the
unreleased "Sign-in needed kept across a restart" entry (`sign-in-needed-across-restart.md`); the curator may fold that
part into it.
