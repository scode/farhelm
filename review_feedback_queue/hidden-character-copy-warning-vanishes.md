# The warning about hidden characters in copied text disappears after 1.5 seconds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user clicks a session's command or folder in the bottom bar to copy it and paste it into a shell. The text holds an
invisible character or a line break, so what they paste differs from what they saw, and a line break can run the command
at once. A box says that the copied text contains hidden characters, and it is gone after a second and a half. The only
way to read it is to click again.

## Details

Bucket: `other`. The input is uncommon and the copy itself is exact.

`Copies::warning` (`crates/gui/farhelm-gui/src/session_pane/details.rs:376`) shows the text only while the copy field
reports `copied_hidden` (`crates/gui/farhelm-gui/src/components/copy_field.rs:101`), and that ends with the "Copied"
mark after `CONFIRMATION`, 1500 ms (line 55). That module's own documentation calls the warning "the one thing such a
copy must not leave unsaid" (line 34). The test `copying_hidden_characters_warns_upward_while_the_click_is_confirmed` in
`details_tests.rs` (about line 750) pins that the warning leaves with the mark.

R-C2K7Y requires the warning and says where it goes, but not for how long. R-2RQ74 gives about 1.5 seconds for the
click's confirmation. Neither accepts a warning too short to read.

A fix: give the warning its own life, separate from the mark, for example until the next key press or click with a
minimum of several seconds, and update the test. Other copy fields that show the same warning should follow. Confidence:
the timing is confirmed from source; that it is too short to read is a judgment.

This came from the whole-product user-experience review. It was read from source and not reproduced.
