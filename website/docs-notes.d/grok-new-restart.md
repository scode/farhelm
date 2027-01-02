The Grok agent page says that after `/new` the new conversation "stays pending until Grok saves and reports it". Grok
Build 2.0.31 reports a `/new` or `/clear` only with the next prompt. Until then Restart is still offered and reopens the
conversation the user just left. Quitting Grok in between usually keeps it that way, but Grok sometimes reports an empty
conversation as it quits, and Restart is then unavailable. The left conversation is still saved. This is accepted for now.
See R-YA6QK in `CONTRACT/harness-grok.md`.
