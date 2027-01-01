---
kind: changed
---

When you send a message to Codex (Farhelm) while it works, the message now stays dim at the end of the conversation until Codex actually adds it. If the turn ends first, Farhelm warns that Codex may not have received it and keeps the text in prompt history.

Before this the message looked delivered as soon as Codex accepted it, even if Codex then dropped it because the turn was stopped. Messages sent during a turn now also count toward the limit of 16 waiting messages until Codex adds them, and the count and size-limit refusals refer to waiting prompts rather than queued prompts.

A dim line under a message you sent to Codex (Farhelm), Claude (Farhelm) or Antigravity (Farhelm) now says what it is waiting for and for how long, such as `Waiting for the current step · 12s`. It goes away once the agent has the message. With Antigravity (Farhelm), a message sent during a turn shows `Sent, can't confirm pickup` without a time, because Antigravity doesn't report when it reads one.

While Claude (Farhelm) hasn't started on a message, the line above the prompt editor says `Waiting for Claude`. Farhelm no longer adds a warning to the conversation after a minute.

When one of your Claude hooks blocks a prompt in Claude (Farhelm), a warning under it now says so and gives the hook's reason. Before, the turn ended without an explanation. This works in sessions started or restarted after the update.
