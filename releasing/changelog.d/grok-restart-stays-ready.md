---
kind: fixed
---

Restart no longer disappears from a Grok session when Farhelm couldn't read the conversation's files at the moment a
turn ended, for example because Grok was still saving them.

For a conversation Farhelm had already checked, Restart now stays, and checks the files again when it is used. For one
it had not checked yet, Farhelm tries again for up to a minute. Whether Grok really writes its files across both of
Farhelm's checks was not confirmed, so how often this happened is unknown. Settles the review finding
`trailing-grok-enrichment-overwrites-resumable.md`. (Plan `restart-finds-the-conversation`.)
