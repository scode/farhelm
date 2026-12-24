# Restart with… on an interrupted session keeps showing the recovery card until the next listing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You restart an interrupted session with changed settings from the Restart menu. It works, but the session goes on
showing the card that says its agent was ended by a reboot, with Restart and Replace enabled, until the next listing
arrives. A plain Restart clears the card at once.

## Details

Bucket: `other`. The wrong card shows for about one listing round trip, with no loss.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-BQP53 says an acknowledged Restart 'can dismiss' the card early, which permits the delay
without accepting it. The 'Rare, self-correcting glitches' filter does not fit: the trigger is an ordinary action.

Location: `crates/gui/farhelm-gui/src/launcher/launch.rs:830`.

A Restart's reply carries a provisional Unknown status, and the helm keeps the cached Interrupted
(crates/farhelm-helm/src/session_cache.rs, merged_status), so card.rs bridges the gap with restart_finished
(card.rs:165), whose module docs say 'a Restart that publishes a terminal marks its session restarted'. Its only caller
is crates/gui/farhelm-gui/src/session_list/restart.rs:528, in the plain Restart's completion. The launcher sends Restart
with through its own operation (crates/gui/farhelm-gui/src/launcher/launch.rs start), and settle does nothing for it on
success (the 'Some(_) => {}' arm for a source whose work is not Replace), so no mark is set, card::shows stays true, and
SessionPane::sync mounts no terminal. The route: open an interrupted resumable session, header Restart caret, Restart
with…, change a setting, launch.

Limits: the helm asks for a new listing right after recording the provisional status
(crates/farhelm-helm/src/manager.rs, refresh_now after the merge), and a new launch lists as Running at once
(crates/farhelm-supervisor/src/service/ticker.rs, startup_provisional: 'New launches start false: their initial Running
is intentional'), so the gap normally lasts one listing round trip. A second click on the card's Restart in the gap
carries no stop consent, and R-9BG71 has the supervisor refuse that for a working agent, so the user would see a refusal
rather than lose the new agent. A session whose reason was only the missing terminal is not affected, because the reply
clears that flag. R-BQP53 says an acknowledged Restart 'can' dismiss the card early, so it permits this delay without
requiring otherwise.

Verify: crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs restart_with_settles_as_plain_restart_does checks
navigation and refusals, not an interrupted source.

Fix: call restart_finished from the launcher's success for Work::Restart, with the reply's terminal_missing.

Confidence: confirmed from source; not observed running.

Possible cover: R-BQP53 in part (see the limits above).
