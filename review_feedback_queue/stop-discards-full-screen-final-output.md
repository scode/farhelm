# Stopping a full-screen agent removes its last screen, though the docs promise it stays

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent that draws full screen has finished, and its answer is on the screen. The user presses Stop to end it and means
to copy the answer afterwards, as the documentation says they can. Stop asks nothing when no terminal tabs are open. As
the agent exits it switches back to the normal screen, and the answer is gone. Restarting the conversation may bring it
back if the agent can resume.

## Details

Bucket: `other`. An ordinary terminal behaves the same way, and the conversation can often be resumed. The documented
promise is wrong for these agents.

`stop_takes_no_screen_capture_and_replays_none` (`crates/farhelm/tests/e2e/session_lifecycle.rs:3852`) pins that the
full-screen text is absent after Stop. The fixture restores the normal screen when it is told to end, "like claude"
(`crates/farhelm-fixtures/src/fake_agent.rs:1828`). The promise is in
`website/src/content/docs/docs/using/work-in-a-session.mdx:33`: "its terminal stays viewable so you can read and copy
its final output". Stop's help (`crates/gui/farhelm-gui/src/session_list/stop.rs:50`) says nothing about it.

Fix: say in the documentation, and perhaps in Stop's help, that a full-screen agent's last screen goes when it exits.
Keeping a clearly marked, read-only picture of the last screen after Stop would be a larger alternative.

Rules: R-7BF1B (`CONTRACT/terminal-core.md`) describes the behavior and gives no reason for accepting it. R-YHMHC
(`CONTRACT/sessions-restart.md`) forbids painting an old screen into a relaunched terminal, because it would look live.
That reason does not hold for a session that stays stopped.

Confidence: likely. The terminal behavior and the documentation are confirmed from source. The unverified premise is
that a current first-class agent uses the full-screen display by default and leaves it when stopped. Stopping one real
session would settle it. Found in the whole-product user-experience review.
