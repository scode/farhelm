Grok Build 2.x now gets the `$farhelm` line and the blocked-agent instruction, through its `--rules` option and without
needing hook setup. The Grok page (`agents/grok.md`), the agent table in `agents/index.mdx` and
`how-it-works/agent-hook-injection.md` still say it doesn't. The Custom flags list in `agents/index.mdx` needs Grok's
`--rules` and `--append-system-prompt`.

Easy to miss: Grok saves the text with the conversation. A Restart never adds, changes or removes it, and resuming the
conversation in Grok outside Farhelm still shows it to the model. Only new conversations, including `/new` after a
Restart, follow a changed setting. See R-ANJE2 and R-ZWYMS in `CONTRACT/agent-integration.md`.
