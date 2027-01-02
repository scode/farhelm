---
kind: fixed
---
Restart now works for a custom command that declares Grok Build 2.x as its agent type and passes `{farhelm_args}` with a matching resume command (such as `grok {farhelm_args}`). Before, the session ran but Restart never became available unless you added Grok's `--no-leader` option yourself.

Restart still needs Farhelm's Grok hooks to be set up. A command that already contains `--no-leader` keeps working. Sessions already running need to be replaced or started as new sessions, because the option only takes effect when Grok starts.
