# The Agent is blocked alert can be on while no agent has been asked to report, with no warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a fresh install the user turns on ntfy alerts and Agent is blocked, enters a topic, saves, and the test arrives.
Everything looks set up. Later an agent gives up because it lacks a permission, and no alert comes. Farhelm never told
the agent to report such things: that takes a second switch, Ask agents to notify when blocked, in the card above, and
it is still off.

## Details

A fresh configuration has no stored choice and both ntfy switches off, so the form shows asking as off
(`asks_agents_when_blocked`, `crates/farhelm-proto/src/ntfy.rs`). Every save then sends that value (`Form::save`,
`crates/gui/farhelm-gui/src/settings/ntfy.rs:257`), so the older fallback, under which asking followed the two ntfy
switches, no longer applies. New launches carry no instruction.

`saved_state` (`settings/ntfy.rs:808`) already warns beside Send test when the main switch is off or both alert switches
are off, to keep a test that arrives from misleading. It says nothing for this combination. The help under the switch
(`BLOCKED_HELP`, 394) says to use the other switch to control whether agents are told, but not that it is off or that no
alert will come. An agent that the user told to report still does.

Fix: add a line for this combination, such as "Agents are not asked to report being blocked, so blocked alerts are
unlikely", or offer to turn on asking together with the alert.

Confidence: confirmed from source, not run. Suggested bucket: `other`: the help names the other switch, and waiting
alerts still work.

Possible cover: R-8X42V and R-T62T2 make the two switches independent, and R-QW9BV (`CONTRACT/notifications-alerts.md`)
lists what the line beside Send test says. None accepts the missing warning.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
