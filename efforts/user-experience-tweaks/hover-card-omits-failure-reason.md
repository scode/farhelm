# The hover card says only "Error" or "Running" and leaves out the reason, which compact rows show nowhere else in plain sight

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

With compact rows on, a launch that failed overnight shows as a small error icon. The user points at the row and the
card says "Error" beside the title, with the host, folder and times, but not what went wrong. For a session whose
machine is off, the card says "Running" in grey, with nothing saying that this is old information. The reason appears
only when the pointer rests exactly on a small icon, or after opening the session. A person using the keyboard can bring
up the card but not the icon's hover.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The card's status is the short word for the kind of ending
(`crates/gui/farhelm-gui/src/session_list/summary.rs:195-197`). Whether the row is stale changes only the colour of that
word (:112). None of the card's facts holds the ended wording, the stale cause or an environment's suspension. A normal
row shows these on a line of its own. A compact row leaves that line out, and `compact_help` in
`crates/gui/farhelm-gui/src/session_list/row.rs` gives the full words only to screen readers, so assistive technology
hears more than the visible card shows. The session menu's header uses the short word as well.

The module docs explain the short word: a long message must not crowd out the title. That does not rule out a separate,
shortened line further down the card.

To verify, read `crates/gui/farhelm-gui/src/session_list/summary_tests.rs:581-637`, where a compact exited session on an
unreachable host has a card that says "Exited", while its accessible text also has the exit code and the cause.

Fix: add a fact such as "Reason" with the ended wording, limited to a line or two, and another for the stale cause or
suspension.

Confidence: confirmed from source.

Suggested bucket: `other`. Opening the session shows the reason.

Possible cover: R-Q8MNT lists the card's contents and accepts only that long values may be clipped. R-FPF2W puts an
ended icon's details in its tooltip. Neither accepts a card without the reason. `switcher-hides-unreachable-host.md` is
the same kind of gap in the quick switcher, in separate code.
