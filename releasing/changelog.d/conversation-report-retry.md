---
kind: fixed
---

Restart no longer goes back to an earlier Claude, Codex, Grok, Muse, Antigravity or custom agent conversation, or
becomes unavailable, because Farhelm failed to read a process or a Codex conversation file at the moment the agent
switched conversations. Farhelm now tries again for up to a minute. Codex conversations that start with a very large
header (over 64 KB, up to 1 MB) can be restarted too.

What failed before was a passing shortage on the host, such as of file handles. The large Codex header is a limit found
by reading the code: nobody has reported such a conversation. Settles the review findings
`conversation-report-dropped-on-unreadable-process.md`, `codex-report-dropped-on-transcript-read-error.md` and
`codex-large-header-blocks-capture.md`. (Plan `restart-finds-the-conversation`.)
