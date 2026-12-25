---
kind: fixed
---

Agents now start behind a wrapper of up to 256 words, the length the editor allows. Most agents were refused
with a wrapper longer than about 60 words, with a message about the resume command.

The limit of 64 words on the resume command counted the wrapper's words too. It now covers only the words after the
wrapper, for new sessions, Restart with and starts that name a conversation. Settles the review finding
`wrapper-words-count-toward-resume-limit.md`. (Plan `restart-finds-the-conversation`.)
