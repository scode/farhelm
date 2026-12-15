---
kind: fixed
---

In a direct agent session, an unsent prompt is no longer lost when you recall a bare `/model` or `/effort` from the
history with Up and press Enter on it. Down still brings your prompt back, and switching to another session and back now
opens the editor on your prompt and its attached files rather than on the setting command.

The usual way a bare setting command gets into the history is a draft cleared with Ctrl+C. A prompt taken back from the
queue, or refused, while you look at an earlier file-only prompt in the history now goes to the history with its note
instead of adding its files to your draft. Both bugs shipped in v0.47.0.
