---
kind: fixed
---

Restart/Replace on marked sessions could start an ended chat-view session over, and remove the old one, although its
agent had started a conversation Farhelm had not saved yet. That could happen when the process running the agent died
while Farhelm was reconnecting to it, or after a Delete or Restart of the session had failed. Such a session is now left
alone, and its row says why.

A session whose agent ended before Farhelm had read all of its output is left alone too, since Farhelm cannot tell
whether it has a conversation. Its own Replace still starts it over.

The row's message points to the session's own Replace, which still starts it over. For an unsaved conversation it also
suggests trying again. That message is also new for the cases that were already refused.

For curation: `replace-keeps-late-conversation.md` is about the same refusal, in the ordinary case; the two may read better
as one entry.
