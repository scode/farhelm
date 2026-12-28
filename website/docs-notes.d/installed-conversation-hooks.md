# Conversation tracking with existing hooks

In the Custom commands guide, check the claim that Grok and terminal Antigravity require opt-in setup in Settings.
Capture needs a reporting hook. One installed earlier or independently can work with setup disabled.

For the removal instructions in the agent and hook guides, #7148 didn't establish when a running agent notices
removal. It may keep reporting conversation IDs until it exits. Avoid promising an immediate cutoff.
