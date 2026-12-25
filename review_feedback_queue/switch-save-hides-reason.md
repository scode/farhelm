# Settings says only "Try again" when a switch, the theme or the link choice fails to save

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Most switches in Settings answer a failed save with a fixed sentence that ends in "Try again." The app was given the
reason and drops it. If the disk is full or Farhelm's state folder is read-only, every retry fails the same way and
nothing on screen says what is wrong. Other controls in the same dialog do show the reason.

Someone who turns session confirmations back on and hits the same failure reads only "Confirmations may still be off for
this helm. Try again." That line does not say that saving failed.

## Details

Every one of these sites maps the refusal to a fixed sentence and ignores its words:
`crates/gui/farhelm-gui/src/settings/choices.rs:852-855` (every preference switch; the sentences are at 508-560, the
confirmations line at 517-519), `crates/gui/farhelm-gui/src/settings/choices.rs:134-140` (the auto-suspend picker),
`crates/gui/farhelm-gui/src/settings/appearance.rs:41` and `:141-145` (the theme), and
`crates/gui/farhelm-gui/src/settings/terminal.rs:75` and `:174-178` (who opens web links).

By contrast `crates/gui/farhelm-gui/src/settings/configured.rs:190-205` appends the helm's words for agent trust, hook
setup and the ready checkout switch, and `crates/gui/farhelm-gui/src/settings/terminal.rs:271-277` shows them for the
tunnel switch.

A fix keeps each lead sentence and appends the reason as host text through `host_failure_line`
(`crates/gui/farhelm-gui/src/settings/choices.rs:681`), and starts the confirmations line with "Could not save". The
tests `a_refused_appearance_save_shows_the_stored_choice_and_a_failure_line` and
`a_refused_link_choice_shows_the_stored_choice_and_a_failure_line` in `crates/gui/farhelm-gui/src/settings/tests.rs` pin
the fixed words and need to change with it.

Confidence: confirmed from source that the reason is dropped. The exact words the helm gives for a full disk were not
traced.

Suggested bucket: `other`. The failure is reported and nothing is lost. Only its cause is missing.

Possible cover: `R-GP73S` and `R-1PRZX` ask for an error beside the control and do not say the reason may be left out.
`R-0GZCQ` asks for a concrete, actionable error. The filter for rare, self-correcting glitches does not fit, because the
cause can last and the advice to try again is then wrong.

This came from the whole-product user-experience review. It was read in source, not run.
