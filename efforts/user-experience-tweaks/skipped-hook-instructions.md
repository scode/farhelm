# When launch hooks fail the notice omits which instructions the agent missed

For Claude settings clashes and Pi and OMP hook failures, mention the omitted $farhelm introduction when instructions
are enabled. If blocked alerts were requested, explain that the agent wasn't asked to notify. The notify command still
works. Grok and Antigravity permanent hooks do not deliver these instructions.

See `crates/farhelm-supervisor/src/service/notifications.rs`. From plan `claude-settings-flag-clash`.
