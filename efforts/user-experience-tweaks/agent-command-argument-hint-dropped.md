# The slash menu doesn't say that an agent command needs an argument

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent offers a command that needs some text after it, such as an issue number. You type the start of its name, see
it highlighted and press Enter, expecting to add the number next, as Farhelm's own `/model` lets you. The bare command
goes to the agent at once. The agent guesses or asks, and a turn is spent. Nothing on the row said that the command
takes an argument, or that Tab is the key that lets you type one.

## Details

`commands_of` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:6361-6376`) keeps only a command's name and
description, and the message to the app (`CommandInfo`, `crates/farhelm-proto/src/direct_agent.rs:709`) has room for
nothing else. Enter on an agent's row sends `/name` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:696`). Tab
completes the name with a space after it.

The Agent Client Protocol lets an agent describe a command's expected input with a hint. That is from general knowledge
of the protocol and was not checked here, and neither was whether Antigravity sends such hints. Check both first: record
what the installed agent advertises. If no shipped agent sends one, the fix below has no effect yet.

A fix is to carry the hint to the app, show it on the row, and let Enter on such a row complete the name with a space,
as Tab does.

Confidence: likely. Confirmed from source that Farhelm neither reads nor shows such a hint and that Enter sends the bare
name. The two premises above are unverified.

Suggested bucket: `other`, a wasted turn that can be cancelled.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` says that Tab completes and Enter runs. It doesn't mention
arguments.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
