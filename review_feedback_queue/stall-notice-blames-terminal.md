# The notice for a view that fell behind reads as if the agent's terminal had hung

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm's window hangs or is overloaded for a minute while an agent prints a lot. When it recovers, the terminal is
frozen under a red line: "Detached: terminal stopped consuming output (stalled)". To the user, the terminal is where the
agent runs, so this reads as if the agent had hung, and they may stop or restart a healthy one. In fact only this view
fell behind. Nothing says that the session is still running or that Reconnect is safe.

## Details

Confidence: confirmed for the words and how they reach the screen. Nine reviewers reported it independently. Suggested
bucket: `other`. The state is uncommon, the session is unharmed and Reconnect is beside the text.

The text is `DETACH_REASON_STALLED` (`crates/farhelm-proto/src/lib.rs:637`), whose own comment asks for something
"user-legible". The supervisor sends it when one pause outlasts `STALL_DETACH_TIMEOUT`, 60 seconds
(`crates/farhelm-supervisor/src/service/core.rs`, `detach_stalled` in `service/connection.rs`). The helm sends it when
its queue for the terminal overflows (`crates/farhelm-helm/src/client.rs`). `status_line`
(`crates/gui/farhelm-gui/src/terminal/chrome.rs:173-177`) draws "Detached: " and the raw reason. Reconnect's help says
only "Reconnect to this session".

The trigger needs care when the text is rewritten. Several reviewers named a slow SSH connection as the cause. The pause
is decided from the helm's queue toward the window (`GRID_PAUSE_BYTES`, `crates/farhelm-helm/src/client.rs:74-140`), and
both are in one app, so a slow SSH link alone was not shown to cause it. R-X59H1 and R-1ARWD give about 110 KB/s over
SSH as the speed a view that is already paused must reach. The words should therefore say that this view fell behind and
should not promise a cause.

`DetachCode::Stalled` arrives with the text and is what the code acts on, so the window can choose its own words and the
wire text can stay. For example: "This view fell too far behind and was disconnected. The session is still running."

`crates/gui/farhelm-gui/src/terminal/attached/tests.rs:1894` pins the present words, and a golden pictures them.

Possible cover: R-7VNHE requires a visible stall reason and R-QT6HH requires waiting for the user. Neither fixes the
words. R-PSX9S says the reason's wording is free to change.

This came from the whole-product user-experience review, by source reading only.
