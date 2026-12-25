# Restart says it resumes this conversation but reopens the one from before

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens Restart with on a Codex session, enters the ID of an older conversation and reads through it. Before they
send anything, the host reboots, or they press Restart. The button and the card say that restarting resumes this
conversation. What opens is the conversation the session had before the switch. If the user does not notice, their next
message goes to the wrong conversation, and both are likely to be about the same project.

## Details

For a named start, the host keeps the old conversation as the one to resume until the agent reports the new one
(`crates/farhelm-supervisor/src/service/core.rs`, about 13970). Codex, Muse and Antigravity (TUI) report only at the
first prompt. `crates/farhelm/tests/e2e/restart_with_resume.rs`, about 177, pins that the old one is kept. Restart stays
offered meanwhile, so `offer_clause` in `crates/gui/farhelm-gui/src/session_list/restart.rs` (about 188) and
`session_pane/card.rs` show their ordinary promise. The launcher's field says only that the ID is used for this launch.

R-K9YVJ in `CONTRACT/sessions-restart.md` accepts the behavior: "Accepted gap: Codex, Muse and Antigravity (TUI) report
at the first prompt, so a plain Restart before then still enters the old conversation." This item is therefore only
about what the user is told. Triage may decide that the accepted gap settles that as well.

A fix says it while a named launch has not reported: "Restart returns to the earlier conversation until you send a
message." For that the host has to tell the app that the report is outstanding.

Confidence: confirmed from source and the test, not run. Suggested bucket: other, because the window is short and
Restart with gets back to the chosen conversation. This came from the whole-product user-experience review.
