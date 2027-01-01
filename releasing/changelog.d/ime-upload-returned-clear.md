---
kind: fixed
---

Cancelling an edit with an input method could turn a returned or recalled `/clear` message into a command if you then typed a space or if a file finished uploading during the edit, or exit prompt-history browsing so pressing Down stopped returning to your draft. Pressing Enter now sends the message, Down restores your draft, attachments, and selection, and other undelivered prompts stay in history.

Replacing the first word on purpose, even by pasting the same text over it, still lets you run the command.
