# Reopening a waiting launch from a notice while on Hosts leaves Hosts open

Reviewed commit: 4be3ae92032185a9a16c40bfc51a26525296291b

## TLDR

If a New or Clone launch fails or asks a question after you switched to the Hosts panel, and you then click **Open
launcher** on its notice banner and submit the launch successfully, the new session opens in the main pane and its
sidebar filters clear, but the Hosts panel stays open covering the session list instead of switching back to Sessions.

## Details

`CONTRACT/launcher-flow.md` (`R-9DXX9`) requires: "A launch that opens its session uses ordinary sidebar selection
(closing Hosts), and terminal reveal decides focus. New (including quick launch) and Clone also clear each sidebar
filter that hides the opened session."

When a waiting New or Clone form is reopened from a `LaunchNotice` banner (`crates/gui/farhelm-gui/src/main_view.rs:783`
-> `launcher::launch::open_behind` at `crates/gui/farhelm-gui/src/launcher/launch.rs:1903-1915`), Hosts is not closed
(unlike `open_new`, `bring_back_waiting_new`, or `show_sessions`). When that launch later succeeds without the user
moving on, `launch::opened` (`crates/gui/farhelm-gui/src/launcher/launch.rs:1718-1765`, specifically lines `1742-1747`)
calls `selection::choose(&session.id, cx)` and `session_list::reveal_launched(host, &status, blocked, window, cx)`.
Neither `selection::choose` (`crates/gui/farhelm-gui/src/session_list/selection.rs:514-518`) nor
`session_list::reveal_launched` (`crates/gui/farhelm-gui/src/session_list/filters.rs:507-523`) calls
`list.hide_hosts(cx)` — contrast `SessionList::picked_from_switcher` in
`crates/gui/farhelm-gui/src/session_list/filters.rs:403-404`, which calls `self.hide_hosts(cx)` unconditionally before
widening filters.

To verify: open Hosts while a New launch is in flight, return a refusal so `LaunchNotice::NotStarted` appears, click
`notice-open-launcher-LaunchNotStarted`, press Launch, and return 200; the new session is selected while `hosts_shown`
stays `true`.

Fix: call `list.hide_hosts(cx)` inside `session_list::reveal_launched`
(`crates/gui/farhelm-gui/src/session_list/filters.rs:515`) before checking whether filters need widening.

- **Suggested bucket**: `other` (narrow trigger requiring reopening a waiting launch from a notice while viewing Hosts;
  workaround is clicking Sessions/All on the rail).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: none (pre-existing gap left unaddressed when `reveal_launched` was introduced in #7298).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `session-list/l2`).
