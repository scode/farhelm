# Clicking Check failed makes the message vanish instead of explaining or retrying

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

After a failed check the words Check failed appear beside the version. Clicking them, the natural way to ask why or to
try again, just removes them. Nothing visible says that a click dismisses the message, and it is easy to believe that
the retry worked. Retrying is a different control, the version number beside it.

## Details

The button is built in `crates/gui/farhelm-gui/src/update_readout/view.rs:391-416`. Its hover text is only the updater's
words, for example that the update check failed and why. Its accessible name does say
`Check failed; dismiss update check status`, so assistive technology is told more than the hover tells everyone else.
The neighbouring check button does lead with what a click does (`check_help`, `:654`).

Fix: retry on a click, or open the reason with Try again and Dismiss. At the least, let the hover start with what the
click does and where to try again.

Confidence: confirmed from source.

Suggested bucket: `other`. It is a small misunderstanding, and the reason stays in the version's own hover.

Possible cover: R-M0TFZ says that a click removes the message. R-4J7VJ says that every control's hover says what it is
or does, and R-01W00 asks for one meaning for hover and assistive technology.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
