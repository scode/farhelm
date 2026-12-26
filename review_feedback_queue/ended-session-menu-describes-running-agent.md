# The menu of an ended session says Stop "Ends the agent" and Clone "keeps this session running"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session shows Exited or Interrupted. Its menu still offers Stop in red with the words "Ends the agent and its
processes, and closes terminal tabs", and hovering Clone says it "keeps this session running". Neither is true of a
session that has ended. A user who picks Stop to make sure sees "Stopping…" briefly and then nothing, because there was
no agent to end. Stop's hover help says it can stop background jobs after the agent exits, but its visible line still
describes a running agent.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The Stop item's hover help (`crates/gui/farhelm-gui/src/session_list/stop.rs:50-56`, `menu_help`) and its description
line (`crates/gui/farhelm-gui/src/session_list/menu.rs:1187-1200`) choose their words only by whether the launch is a
shell. Clone's help is the constant `CLONE_HELP` (`crates/gui/farhelm-gui/src/session_list/menu.rs:194`), used
unconditionally by the row menu (:1152) and by the open session's header
(`crates/gui/farhelm-gui/src/session_pane/header.rs:277`). The Stop question in the same module does word both cases,
through `shows_agent_ended` (stop.rs:83, :119-130), so the information is at hand.

Stop on an ended session has a use: it closes remaining terminal tabs and reaps background jobs the agent left. Only the
hover help mentions the background jobs, and a plain success reports nothing.

To verify, read those functions, or draw the menu for a row whose status is Exited.

Fix: for an ended session, describe Stop as closing its tabs and any leftover processes, and make Clone's help say that
this session is kept as it is.

Confidence: confirmed from source.

Suggested bucket: `other`. The words are wrong, but neither action does harm.

Possible cover: R-A4QZ1 describes what Stop may reap after an agent has exited. It does not discuss the wording.

`crates/gui/farhelm-gui/src/session_pane/header_tests.rs:1654` pins the words of Clone's help. "Open the session
launcher with these settings (leaves this session as it is)" is true in every state. The queued
`agent-clone-help-says-this-session.md` is about the command line's help.
