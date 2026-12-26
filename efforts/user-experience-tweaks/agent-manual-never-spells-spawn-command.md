# The agent manual explains "spawn" but never says that the command is `farhelm spawn`

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm's built-in manual for agents lists the available commands, all of the form `farhelm agent …`, and calls that
list the source of truth. It then explains "spawn" in many places. The real command is `farhelm spawn`, which the manual
never writes. An agent asked to start a helper beside itself types `farhelm agent spawn`, gets a usage error, and has to
search for the spelling or tells the user that it cannot be done.

## Details

The list is generated from `AgentCmd` (`crates/farhelm/src/agent_instructions.rs:53-58` and `428-448`). `Spawn` is a
variant of the top-level `Cmd` (`crates/farhelm/src/main.rs:86`), so it never appears. The prose from about line 171 to
340 says "Spawn creates on this host only", "create and spawn accept --prompt" and "give create, clone and spawn an
--idempotency-key". The text `farhelm spawn` does not occur in the file. That `--inherit-agent` needs `--cwd` is missing
too (`crates/farhelm/src/agent_client.rs:401`).

Fix: add the usage line of `farhelm spawn` to the list, rendered from its own definition like the others. At the least,
write `farhelm spawn` in the prose, with its `--cwd` requirement.

Suggested bucket: `other`, because an agent usually recovers through `--help`, but this is a command the manual teaches.

Confidence: confirmed from source.

Possible cover: none. R-TFNEP says that the manual accounts for the agent commands, and R-0M53W and R-B77ZX derive the
list from `AgentCmd` without accepting the omission.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
