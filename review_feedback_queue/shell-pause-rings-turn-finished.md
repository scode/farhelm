# The turn-finished sound rings for shells and plain commands

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user turns on the Turn finished sound to hear when an agent is done. The setting says that it plays "when an agent
goes from running to idle". It also plays for plain shells and commands run as sessions. Someone types half a command in
a shell, switches to another session and hears the sound a few seconds later. A dev server rings each time its log
pauses. After a few false calls the sound no longer means anything.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. The sound is off by default, and a session can be muted.

`SoundRules::events` (`crates/gui/farhelm-gui/src/sounds/rules.rs:251`) turns every Running to Idle change into the
turn-finished sound. Neither it nor `sounds/owner.rs` looks at what kind of session it is. A shell's status comes from
change counting: any change on screen reads Running, and three unchanged samples, taken every two seconds or more slowly
on a busy host, read Idle (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:462`, 312). Typed text is such a
change. The open session is quiet, so the sound comes once the user has moved on.

Verify by reading, or with a sounds test in which a shell session goes from Running to Idle.

Fix: leave sessions that are shells or plain commands out of this sound. The row already says so
(`row.info.launch.is_shell()`, used for the tab's name in `terminal/set.rs:783`). If a user might want the sound for a
long build, say in the setting what it covers instead.

Confidence: confirmed from source for the edges and the timing. Possible cover: R-5SAXR
(`CONTRACT/notifications-alerts.md`) speaks of "when an agent goes from running to idle". R-T1YQK
(`CONTRACT/harness-shells.md`) specifies change counting for shells and does not mention the sound. The same false sound
happens for Goose, Pi, OMP, Grok and Antigravity (TUI), where R-RW2D3 says that gaps in activity tracking are expected
and not worth raising. That part is left out here, but a fix by status source would cover it too. A false finish after a
window resize goes away with `plans/queue/status-follows-the-agent.md`, PR 3.
