---
kind: fixed
---

Once Claude has finished a turn, Restart brings that conversation back even if its saved file has moved or Farhelm can't
see it. If Claude can't find the conversation either, the session ends with Claude's error instead of starting a new
conversation, and Replace starts over.

Restart used to start a new conversation whenever it did not find the file, for example after `/cd` moved it or behind a
wrapper that gives Claude another home folder. It still does before the first finished turn, and in a session that went
back to an earlier conversation and has not finished a turn there since, now with a notification that names the old
conversation. Sessions that run across the update switch to this at their next finished turn; the few Claude sessions
started before Farhelm followed finished turns switch at the first one after they are restarted. Settles the review finding
`claude-restart-blank-behind-home-wrapper.md`. (Plan `restart-finds-the-conversation`.)
