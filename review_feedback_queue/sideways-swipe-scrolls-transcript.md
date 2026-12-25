# A sideways swipe or thumb wheel moves the conversation up or down

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have just moved a wide table sideways. You move the pointer to the text beside it, or to a narrower table, and swipe
or turn a thumb wheel sideways again. The conversation jumps up or down. If the jump is upward it also stops following
the agent, so its next lines arrive out of view.

## Details

`Pans::wheel` (`crates/gui/farhelm-gui/src/direct_agent/pan.rs:177-180`) leaves every scroll event with no movable table
under the pointer to the transcript, sideways ones included, and `table_wheel` passes that on (`view.rs:8005`). The
transcript scrolls only vertically (about `view.rs:9654`). In such a region the vendored GPUI uses the horizontal
movement as vertical movement when the vertical part is zero (`vendor/gpui/src/elements/div.rs:3543-3551`). The module
docs of `pan.rs` (lines 9-12) know this conversion and suppress it only for the rest of a table's pan.

Verify with a scroll event that has a horizontal part only. The test `events_away_from_a_wide_table_are_left_alone` in
`pan.rs` pins the hand-over. Fix: drop sideways events that come without Shift, and keep a wheel turned with Shift as it
is.

Suggested bucket: `other`. A surprise, not a loss. Confidence: the conversion is confirmed from source. The unverified
premise is how often a trackpad reports exactly zero vertical movement; a mouse's horizontal wheel should always do so.

Possible cover: R-PW8TS says what is left of a table's pan never scrolls the transcript, and does not speak of swipes
elsewhere. `trailing-sideways-swipe-test-cannot-scroll.md` is about a test for the table case.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
