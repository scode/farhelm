---
kind: fixed
---

In an Antigravity (Farhelm) session, a prompt the host refuses now comes back at once instead of staying on `sending…`:
to the editor if it is empty, or else to the prompt history, with a note. A prompt lost with the connection is no longer
taken for an earlier one with the same words, so it isn't dropped without a note.

The note counts other returned prompts before quoting the first. The reminder to attach missing files again gets its
own line so a long prompt can't hide it. While a question form replaces the editor, the note no longer suggests
pressing Up to recall a prompt.

After a Restart, the note warns about prompts that may already have reached the agent. Their text stays in the prompt
history. The note keeps the file count while the agent is closed.

A shorter attachment limit warning leaves room for permission shortcuts in narrow panes. An ordinary warning no
longer ends the activity line's `Sending`.
