---
kind: added
---
Grok Build 2.x now has a folder-trust switch in Settings → Agents → Grok Build 2.x, off by default. With **Trust folders automatically in Grok** enabled, Grok no longer stops in a new folder to ask whether you trust it.

Farhelm passes Grok its own `--trust` option, and Grok remembers the folder, or the whole git repository it's in. It stays trusted when you run Grok outside Farhelm and after you turn the switch off. In Grok, `/hooks-untrust` takes it back. Sessions in their own sandbox or container trust their folder automatically.

Approval dialogs for a trusted Grok launch say that the trust lasts, including when it comes from `--trust` in your own Custom permission flags. Those flags can no longer contain Grok's `--cwd`, because Grok would work in, and could trust, a folder Farhelm doesn't show. You pick the folder in Farhelm instead. Sessions you already have with that flag can still be restarted.
