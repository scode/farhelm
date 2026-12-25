---
kind: fixed
---

When Restart can't find a Claude session's saved conversation and starts a new one, the session's bell now says so. It
names the old conversation by its ID and explains how to try to reopen it.

Restart did this without a word, although the conversation may still exist: it can have moved to another folder, or a
wrapper can keep Claude's files where Farhelm doesn't see them. If the supervisor crashes at that moment, only its log
has the ID. Settles the review findings `claude-moved-transcript-restarts-fresh.md` and
`claude-remapped-home-restart-starts-fresh.md`. (Plan `restart-finds-the-conversation`.)
