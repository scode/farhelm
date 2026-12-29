# Both menus describe cancelling a staged Codex permission as an expiring next-turn change

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

Selecting the current permission when another choice is staged immediately cancels the staged choice. Farhelm says this
selection applies on the next prompt and expires on disconnect or intervening work.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-ui/l12 at `crates/gui/farhelm-gui/src/direct_agent/slash.rs:1384`.

R-QHC43 at CONTRACT/direct-agents.md:1237-1240 requires the scope and persistence of each choice. In
crates/gui/farhelm-gui/src/direct_agent/slash.rs:1086,1326-1329,1382-1385 the spoken and visible descriptions use the
offer's NextTurn scope for every row, including current. Both menus use these descriptions (slash.rs:2761,2791 and
view/settings_menu.rs:719,771). With a distinct staged pick, view.rs:7201-7217 and
crates/farhelm-proto/src/direct_agent/permissions.rs:217-243 permit selecting current.
crates/farhelm-supervisor/src/direct_agent/codex/policy.rs:466-478 removes the pick, so there is nothing to expire at
485-486. Compare codex/tests.rs:214-224 where the next turn sends no override. Describe cancellation and retention of
the current policy for this actionable row in both representations. Independent of reconnect or lost receipts.

Reviewer priority — other, misleading action description while the resulting current value remains visible. Confidence:
confirmed by source.

Possible overlap — l11 concerns later reconnect note settlement only.
