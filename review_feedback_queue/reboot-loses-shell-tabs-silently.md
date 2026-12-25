# After a reboot, nothing says that a session's shell tabs are gone too

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps a development server running in a shell tab beside an agent. The host restarts overnight. In the morning
the session says that the reboot ended its agent and offers Restart. After Restart the conversation carries on and the
session looks restored, but the tab and its server are gone. Nothing said so. The user finds out when a page doesn't
load, and has to remember for each session what was open.

## Details

Bucket: `other`. The loss can't be avoided and the user documentation describes it; the harm is that the app doesn't say
it when it matters.

The Interrupted sentences in `crates/gui/farhelm-gui/src/session_pane/card.rs:269-280` name only the agent, or the
session's own shell. When the supervisor starts, `adopt_tab_hosts`
(`crates/farhelm-supervisor/src/service/core/host_tabs.rs:1415`) finds tab records with nothing behind them and drops
them; the only trace is a log line, "a terminal tab's host ended while no supervisor was running" (line 1604). So
Farhelm knows at that moment which session lost how many tabs. After Restart, the window lists only the tabs that exist
and skips a remembered one silently (`crates/gui/farhelm-gui/src/terminal/set.rs`, about lines 1633-1646).

R-W8CDF (`CONTRACT/terminal-tabs.md`) says that tabs are gone after a reboot and that the user adds them again. R-8D35C
says that terminal contents are gone. Neither accepts that the user isn't told.

A fix: keep the number of tabs found lost at startup, and add a sentence to the card such as "Its 2 other terminals
ended too." Opening them again automatically isn't needed. Confidence: the card and the log line are confirmed from
source; that nothing else mentions lost tabs rests on a text search.

This came from the whole-product user-experience review. It was read from source and not reproduced.
