# Ctrl+Z in Claude Code likely freezes the session with no way back on screen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an ordinary terminal, Ctrl+Z puts a program aside and the shell's fg command brings it back. Claude Code supports
this and tells the user to run fg. In Farhelm there is no shell above the agent, so there is nowhere to type fg. Someone
who presses Ctrl+Z out of habit likely ends up with a frozen session: the screen shows advice they cannot follow, and
typing does nothing.

Farhelm has nothing that notices this or continues the agent. Stop or Restart gets out of it, but that ends the agent's
process and whatever turn or background command it was running. Farhelm suggests neither.

## Details

Suggested bucket: `high`: a severe result from one habitual key, though probably rare. It is not placed in `highest`
because the freeze itself loses nothing. The process can be continued from a shell with kill -CONT, and Restart can
resume the conversation. If a running turn's lost work counts as user-owned work here, `highest` would apply.

Confidence: likely. What Farhelm does is confirmed from source. The unverified premise is how Claude Code suspends
itself. The program file of version 2.1.358 contains the text 'Claude Code is suspended. Run `fg` to bring it back', an
entry for ctrl+z, and the name SIGSTOP among its application's own strings. That suggests SIGSTOP but does not prove it.
Codex and the other agents were not checked.

- Ctrl+Z reaches the program as byte 0x1a: `other_key` (`crates/farhelm-supervisor/src/grid_input.rs`) sends Ctrl with
  any letter as its control character.

- The agent is started as the leader of a new session with the terminal as its controlling terminal
  (`crates/terminal-host/src/spawn.rs:556`). The launch steps replace themselves with the agent
  (`crates/farhelm-supervisor/src/launch.rs:1438`, `:1678`), so no shell with job control is above it.

- The signal matters. In a process group with no such parent the system ignores the default action of the ordinary
  terminal stop signal, SIGTSTP. An agent that uses it carries on, perhaps after a flicker. SIGSTOP cannot be ignored
  and freezes the agent.

- Outside tests, the crates send SIGCONT only while ending a terminal host
  (`crates/farhelm-supervisor/src/hosts/process.rs:462`) and when Farhelm's own kill sweep is interrupted
  (`crates/farhelm-supervisor/src/service/sweep.rs:820`). Nothing continues an agent that stopped itself. The runtime's
  evidence in `crates/farhelm-supervisor/src/hosts/terminal.rs:724` has no stopped state.

Possible cover: none found in the rules, the queue or the triage records.

Verify: start Claude Code in a session, press Ctrl+Z and look at the process state with ps. Repeat with Codex.

Fix, if confirmed: have the terminal host notice that its child has stopped and continue it, which makes Ctrl+Z
harmless. Showing that the agent is suspended, with a button that continues it, is the alternative.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
