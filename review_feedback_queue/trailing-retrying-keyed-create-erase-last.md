# Retrying a keyed create can erase the last unsaved chat ID from Restart help until refresh

Reviewed commit: 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

## TLDR

Retrying the original creation request can temporarily remove the only conversation ID shown for manual recovery, even
though the same supervisor still knows it.

## Details

Review chat-3/l8 at 7ed2e742425434ed5f4afe4b07cfb2f18b84060e

Static trace. With no saved capture and a missing host, service/status.rs:737–754,793 lists the observed recordable ID
(R-09ZDC). A keyed retry remains possible throughout session life (CONTRACT/session-creation.md R-J2SY6). In
crates/farhelm-supervisor/src/service/core.rs:12150–12212 replay_created_session checks the live entry for terminal
presence but always fills None for the ID. crates/farhelm-helm/src/sessions.rs:2472,1785–1788 seeds that reply.
manager.rs:3113–3156 and store.rs:11651 both use session_cache.rs:141–150,189–195, preserving definite status but taking
the incoming ID per R-09ZDC. Hence the list can still show the ended chat while
crates/gui/farhelm-gui/src/session_list/restart.rs:299–320 loses the ID until another list. Inspect replay beside
project_entry for the same generation and offer. Supply the live observation on replay when compatible with the row,
without preserving stale IDs on real replacements. Distinct from launch-11/l1, requires neither restore nor overlapping
Restart.

Suggested bucket: other, temporary recovery guidance loss only. Confidence: confirmed by source.

Possible coverage: R-09ZDC requires incoming cache value and does not exempt keyed replies. R-86HKJ.
