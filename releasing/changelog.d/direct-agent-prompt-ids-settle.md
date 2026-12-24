---
kind: fixed
---

In an Antigravity (Farhelm) session, a prompt the host refuses now comes back at once instead of staying on `sending…`:
to the editor if it is empty, or else to the prompt history, with a note. A prompt lost with the connection is no longer
taken for an earlier one with the same words, so it isn't dropped without a note.

After a Restart, the note about prompts that were on their way says the agent restarted before confirming them, counts
them, says how many files to attach again and quotes the first. All of them are in the prompt history. Some may have
reached the old run. An ordinary warning no longer ends the activity line's `Sending`.

Every note that quotes a returned prompt now says how many others came back before the quote, where a long prompt can't
hide it. If the agent ends, or can take no more prompts, while several are still being sent, the note says how many were
lost instead of naming only the first. Their text is still not kept.
