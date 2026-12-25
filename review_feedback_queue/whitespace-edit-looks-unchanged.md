# An edit of only whitespace or line endings is put up for approval with nothing to see

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent wants to turn the tabs of a Makefile into spaces, which breaks it, or to rewrite a script with Windows line
endings. The approval shows each line twice, once red and once green, with exactly the same text. You look for the
difference and find none. You either allow something harmful because it looks like no change, or refuse something
harmless. The conversation shows the same pairs afterwards.

## Details

The app finds the changed lines by comparing them as written, on purpose, so that such an edit doesn't disappear
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2536-2545`). It then draws each line laid out
(`diff_line_shown`, 2571-2573): tabs become spaces, and a carriage return and the line break are dropped. No row says
that only whitespace, the line endings or the final newline changed. The approval uses the same lines (`detail_rows`,
2638).

Verify with `a_diff_shows_changes_only_in_layout_and_counts_an_empty_file_as_no_lines` (`transcript.rs:5350-5411`),
which pins two identical lines, one removed and one added. Fix: when a removed and an added line look alike, show the
tab or carriage return visibly, as table cells already do for tabs, or add a line such as `line endings changed`.

Suggested bucket: `high`, because the user is asked to consent to something the screen does not show. `other` can be
argued, since it takes an edit of whitespace alone and such an edit is easily undone. Confidence: confirmed from source
and from the pinned test.

Possible cover: R-BGGMT says such a change "draws as a changed line" and R-67S0N expands tabs outside tables. Neither
accepts lines that can't be told apart.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.

Main has since started to spell out invisible characters in shown text (`03639bf83`, #6152). That does not reach these
lines, because laying them out removes the characters before the text is escaped. Where the same difference applies to
all lines, say it once for the whole edit, for example "line endings changed", "tabs became spaces" or "final line break
removed". The maintainer's decision of 2026-12-24 that a request shows the whole action "or says what it can't show"
points the same way.
