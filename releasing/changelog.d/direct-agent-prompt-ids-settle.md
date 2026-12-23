---
kind: fixed
---

In an Antigravity (Farhelm) session, a prompt the host refuses now comes back at once instead of staying on `sending…`:
to the editor if it is empty, or else to the prompt history, with a note. A prompt lost with the connection is no longer
taken for an earlier one with the same words, so it isn't dropped without a note.

After a Restart, the note about prompts that were on their way says the agent restarted before confirming them, names
the first, counts the rest and says how many files to attach again. All of them are in the prompt history. Some may have
reached the old run. An ordinary warning no longer ends the activity line's `Sending`.
