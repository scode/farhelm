---
kind: added
---

The session launcher and template editor now offer Claude Opus 5.6, Sonnet 5.6 and Fable 5.2. Typing `opus` or
`sonnet` in the launcher selects the full 5.6 model ID, while templates, saved launches and `--model` still pass
those words literally to Claude Code.

Fable 5 remains available under Older models. Claude Code versions before 2.1.354 may refuse Opus 5.6 and Sonnet 5.6,
and versions before 2.1.321 may refuse Fable 5.2.

Farhelm now reserves the three new model IDs for Claude Code. With another built-in agent selected, typing `opus`
or `sonnet` in the launcher's Model field prompts you to switch to Claude. Saved templates that pair a new ID with another
built-in agent need a provider prefix where supported. OpenCode still supplies its own prefix, and custom agents still take
model IDs literally.

In launcher search, a custom agent ID like `opus` that also names a model family selects the agent only if none is
selected yet. With an agent selected, `opus` searches its models and `harness:opus` selects the custom agent.
