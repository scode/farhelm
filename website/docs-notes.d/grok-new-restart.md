The Grok agent page says that after `/new` the new conversation "stays pending until Grok saves and reports it". Grok
Build 2.0.31 reports a `/new` or `/clear` only with the next prompt. Until then Restart is still offered and reopens the
conversation the user just left. Quitting Grok in between usually keeps it that way, but Grok sometimes reports an empty
conversation as it quits, and Restart is then unavailable. The left conversation is still saved. This is accepted for now.
See R-YA6QK in `CONTRACT/harness-grok.md`.

The same goes for `/resume` in Grok. When the user goes back to a conversation that Grok still has open, Grok doesn't
report it, even with later prompts. Restart then reopens the conversation they left. Both are saved, and `/resume` in
Grok reaches either. This is a known defect, accepted for now.
