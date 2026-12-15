---
kind: fixed
---

In a direct agent session, a file that finishes uploading while you look back through the prompt history with Up no
longer replaces your unsent prompt with the recalled one. Before, switching to another session and back, or restarting
the agent after it failed to start, could bring back the recalled prompt with the file instead of yours. And when the
prompt you recalled goes away, because the agent failed to start and dropped its waiting prompts or the prompt was taken
back from the queue elsewhere, Down now brings your prompt back instead of doing nothing.

The bug shipped in v0.47.0. The change to what a history walk keeps came in the previous change of this stack (the
fragment history-walk-keeps-draft-after-setting-fill.md), which this one completes; the curator may fold the two
together.
