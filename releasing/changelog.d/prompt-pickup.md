---
kind: changed
---

When you send a message to Codex (Farhelm) while it works, the message now stays dim at the end of the conversation until Codex actually adds it. If the turn ends first, Farhelm warns that Codex may not have received it and keeps the text in prompt history.

Before this the message looked delivered as soon as Codex accepted it, even if Codex then dropped it because the turn was stopped. Messages sent during a turn now also count toward the limit of 16 waiting messages until Codex adds them.

Farhelm no longer adds a warning to the conversation when Claude (Farhelm) hasn't started on a message after a minute.

When one of your Claude hooks blocks a prompt in Claude (Farhelm), a warning under it now says so and gives the hook's reason. Before, the turn ended without an explanation. This works in sessions started or restarted after the update.
