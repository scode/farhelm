# The main terminal can attribute an exit to Stop on a different run

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After Restart, a retained screen can lose its Stop explanation or have a later Stop hide the actual signal that ended
the earlier program.

## Details

Review report terminal-2/l1 on 7d76aaa10edd7d70cb24e85a3051b4cc81093e34

Revised to pinpoint the source lines. The row and grid have separate lifetimes. See
crates/gui/farhelm-gui/src/terminal/attached.rs:1392-1413 (retained detached screen), :2068-2077 (row by session only),
:2583-2601 and :2756 (current annotation replaces a signal). A stalled viewer keeps the last screen until manual
reconnect (crates/farhelm-helm-client/src/terminal.rs:694, R-QT6HH). Restart of the same kind can publish a later row
while that viewer stays detached, and a Stop of that later run then supplies its annotation to the old screen. Even an
ordinary reattach swaps the grid at attached.rs:1362 independently of restart publication at
crates/farhelm-helm/src/sessions.rs:4659-4664. The pane holds only the reconnect card during Restart
(session_pane.rs:648-654). Compare the grid generation (crates/farhelm-supervisor/src/service/grid_stream.rs:506-514,
crates/gui/farhelm-gui/src/terminal.rs:505-516) with SessionInfo.launch_order
(crates/farhelm-proto/src/lib.rs:1316-1325,1350) before borrowing a stop. Keep a matching annotation with that screen.
Verify by tracing both orders of row and grid replacement against R-DQE5Y. The tests at attached/tests.rs:1950-2044 vary
status and tab but never distinguish runs.

Suggested bucket: other, incorrect exit diagnostics without an effect on the program

Confidence: confirmed by source inspection only.

Possible cover: R-DQE5Y, R-ZKTPS, R-QT6HH

Proposed drop: none
