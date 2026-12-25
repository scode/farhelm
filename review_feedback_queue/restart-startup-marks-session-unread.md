# Restarting sessions in the background makes them look freshly active and unread

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a reboot the user marks several old sessions and restarts them together. Each agent only starts up and shows its
old conversation. The rows read Running, then many turn blue as if there were something new to read, with an age of a
few seconds, and the finished sound plays if it is on. The user opens them one after another looking for replies, and
the ages that said which session was used last are gone.

## Details

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source and contract
analysis only; nothing was run.

Suggested bucket: `other`. No work is lost and opening a row clears it, but the false marks come in bulk.

A restarted run gets a fresh sample cell (`crates/farhelm-supervisor/src/service/core.rs`, about 3795), whose default
reading is Working (`agent_kind/screen_reader.rs:379`). The first sample is only a baseline. Any later sample that reads
Working and shows a changed screen dates activity (`service/ticker.rs`, `dates_activity`, 317). Start-up drawing is such
a change for agents read by change counting, and for Claude, Codex and Muse while a start-up screen matches none of
their rules. The change to Idle publishes the time, and the app sees activity newer than the last seen mark
(`crates/gui/farhelm-gui/src/session_list/status.rs:341`). The Running to Idle change also rings the turn-finished sound
(`sounds/rules.rs:251`).

Antigravity (Farhelm) has a simpler path: a live protocol line dates activity while the agent starts (R-R1Z4Y,
`line_dates_activity` in `crates/farhelm-supervisor/src/direct_agent/runtime.rs`), and a new run's activity time starts
at 0. The agent's reply to the first startup message therefore moves the time to now, and the true last-active time is
lost. Lines from the startup exchange, and any history the agent replays then, should be left out, while a prompt that
starts work right away should still count. A fix changes R-R1Z4Y too. The two cases should be decided together.

The position in the list does not move, and a session that is open is marked seen as usual.

Verify with a ticker test: replace the sample cell, feed two different start-up screens and then a still one, and look
at the activity time.

Fix: date nothing in a restarted run until it has first read Idle or Waiting, unless the launch carried a prompt, and
ring no finished sound for that first settling.

Confidence: likely. The path is confirmed from source. The unverified premise for the unread mark is that start-up spans
two samples about two seconds apart with different text. Possible cover: R-89R2Z and R-EW78F make the first look after a
restart a baseline, so that a restart does not make a session read as just active, and do not mention the next look.
R-4WQD3 says that last active is when the agent was seen working. R-HSP22 accepts a wrong status, not a wrong age or
unread mark.
