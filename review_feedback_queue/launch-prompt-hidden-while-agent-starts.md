# A new chat session does not show its first prompt while the agent starts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user writes a task in the launcher and starts Antigravity (Farhelm), perhaps in a new checkout that takes minutes to
prepare. The session shows 'Starting…' and an empty prompt editor. The task they wrote is not there. They wonder whether
it was taken, type it again and press Enter. That copy is listed as queued. When the agent is ready it gets the task
twice.

## Details

Bucket: `other`. No text is lost, but the same task can run twice and the wait is confusing.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

The driver holds the launch prompt as a startup step (`crates/farhelm-supervisor/src/direct_agent/acp.rs:2275-2288`),
apart from its queue, and it reaches viewers only as an ordinary prompt row at the moment it is sent. `local_rows`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:9079-9130`) draws the host's queue and the view's own sends. The
starting state (`view.rs:8213`) has the fixed words 'Starting…'. Prompts typed meanwhile go after the launch prompt
(`R-S4ME6`), so the copy is sent as well.

Verify by attaching a view to a run that is still starting with a launch prompt, and looking for its text.

Fix: tell viewers about the waiting launch prompt and draw it as a waiting row ahead of the queue. It must not become a
prompt that Escape can take back unless that is wanted. The same information would also help
`undelivered-initial-prompt-lost.md`.

Confidence: confirmed from source that the pane does not show it. That a user retypes the task is a judgement. No rule
was found that accepts it; `R-0STE1` and `R-F20D9` describe the starting state and do not mention the prompt.
