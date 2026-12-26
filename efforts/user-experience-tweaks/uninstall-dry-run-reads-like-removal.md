# The uninstall dry run never says that nothing was changed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A careful user runs the documented preview of the uninstall. They read `remove the app` and
`stop the desktop app's supervisor`, and the prompt returns. Nothing says that this was a preview, that nothing changed,
or how to go ahead. They have to trust the option or check whether Farhelm is still there.

## Details

The preview lines are plain imperatives without a heading (`crates/farhelm/src/uninstall.rs:97-156`), and `--dry-run`
returns right after printing them (`:160-162`). Answering no to the question does print `Cancelled; no changes made.`
(`:175`).

Fix: start the list with `Uninstall will:` and end a dry run with a line such as
`Dry run: nothing was changed. Run ~/.local/bin/farhelm uninstall to remove Farhelm.`

Confidence: confirmed from source.

Suggested bucket: `other`. It causes a moment of doubt and nothing else.

Possible cover: R-FTED3 specifies what a dry run reports and says nothing about how it ends.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
