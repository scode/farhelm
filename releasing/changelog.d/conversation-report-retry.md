---
kind: fixed
---

Restart no longer takes you back to an older conversation while Farhelm retries a failed read of the latest report from
Claude, Codex, Grok, Muse, Antigravity or a custom agent. For up to a minute, Restart leaves the agent alone and asks
you to try again unless you use Restart with… to name a conversation. Codex conversations that start with a very large
header (over 64 KB, up to 1 MB) can be restarted too.

What failed before was a passing shortage on the host, such as of file handles. The large Codex header is a limit found
by reading the code: nobody has reported such a conversation. Settles the review findings
`conversation-report-dropped-on-unreadable-process.md`, `codex-report-dropped-on-transcript-read-error.md` and
`codex-large-header-blocks-capture.md`. (Plan `restart-finds-the-conversation`.)
