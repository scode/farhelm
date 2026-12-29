# Hidden main terminal retains animation ticks when its retry turns into a lasting refusal

Reviewed commit: 39072d9beefe5e95397abfce5415890f921d62eb

## TLDR

Switching to a shell while the main terminal is reconnecting can leave Farhelm running an animation timer for an
invisible spinner even after the host says the session needs repair.

## Details

Review hosts-12/l4 at 39072d9beefe5e95397abfce5415890f921d62eb introduced the lasting refusal case. The general hidden
spinner lifetime predates this change.

Source at range end under crates/gui/farhelm-gui/src/. Trace a visible ordinary reconnect in
terminal/attached.rs:2709-2713 then a tab switch via terminal/set.rs:1902-1933. terminal/attached.rs:2018-2034 drops the
busy deadline but not the spinner. A later lasting refusal at :1355-1386 updates the reason. Only render drops the
handle and terminal/set.rs:3831-3833 renders only the shell. components/spinner.rs:33-48 and ticker.rs:568-602 keep the
timer and active window notifications running while the handle lives and motion is enabled. R-48MNQ suppresses the
spinner and terminal/chrome.rs:703ff tests handle ownership only while visible. Clear it on hide as in
direct_agent/view.rs:3083 and check the hidden transition too.

Suggested bucket: other, unnecessary background work with no visible wrong glyph. Confidence: confirmed by source.

Possible coverage: none.
