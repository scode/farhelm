# Long command output keeps its beginning and loses the end, where the error is

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent runs your test suite, which prints 200 KB and fails. The command's row opens because it failed. You choose to
show every line and scroll to the bottom to see which test it was. You find passing tests and then a note that bytes
were cut. The failure isn't there, and there is no other place in the app to read it. You have to ask the agent or run
the command again.

## Details

`fit_body` (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:206-240`) gives a call's output 32 KiB in all,
shared evenly between its parts, and cuts with `clamp_text` (`transcript.rs:88-98`), which always keeps the start. If
the encoded event is still too large, `cut_body_text` (`transcript.rs:492-519`) cuts again, also from the end. The host
keeps no fuller copy. The app counts and draws the lines it received (`tool_stat` and `drawer_into`,
`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2499` and `2667`), so the row's line count gives no warning and
"Show every line" shows every line that was kept.

Verify by fitting a text of 60 KB whose last line is unique. Fix: keep a short start and a longer end, with the marker
between them, and let the row's count say that it is partial.

Suggested bucket: `high`. A failed long command is a common moment and exactly the needed part is gone. Confidence: the
cut is confirmed from source. The unverified premise is how much output Antigravity forwards; it may shorten long output
itself.

Possible cover: R-PS4ZX says a single event is cut to fit its bound and R-F20D9 says the control shows "the whole
retained body". Neither says which end is kept or accepts losing the end. `bytes-cut-marker-reports-whole-size.md`
covers the wrong number in the marker and nothing else here. `failed-command-preview-shows-start` from the same review
is about the first look at output that was kept.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
