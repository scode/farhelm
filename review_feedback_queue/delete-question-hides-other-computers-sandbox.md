# Deleting another computer's live sandbox asks the same question as deleting a leftover

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone uses Farhelm on a desktop and a laptop with the same Tensorlake project. On the laptop, Settings lists the
desktop's sandboxes under 'Sandboxes not on this helm', which reads like a list of leftovers to clean up. The names are
generated, and the only clue is small text, 'from another helm'. Delete asks only 'Delete sandbox <name>? Its files,
sessions and snapshots will be deleted, except any snapshot that a recipe on this helm uses as its base.' Confirming
ends the agents running on the desktop and destroys their unpushed work.

## Details

`ask` in `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:310-350` has the whole row but builds the question
from the name alone. The exception for a recipe's base came after the reviewed commit, in pull request 6166, and changes
nothing here. `ask` ignores `from_another_helm` and the state, which the row shows as small text at about line 451. The
helm sets the flag in `crates/farhelm-helm/src/tensorlake/orphans.rs:160-172`, and that module's comment (`:5-6`) calls
the tag 'a warning, not permission to delete'. The helm refuses only sandboxes that it owns itself. The docs say that
the list appears when another helm shares the key, and in the same passage invite the user to use Delete on 'any
leftover' (`website/src/content/docs/docs/using/tensorlake-sandboxes.md:341-347`). A person who moved to a new computer
and still needs work in the old one's sandboxes meets the same list.

To verify, read `ask` beside the code that draws the row. A fix adds a line when the flag is set, such as 'Farhelm on
another computer created this sandbox and may still be using it', gives its state, and says in the section's help that
sandboxes of other computers are listed too.

Confidence: confirmed from source. Not observed running.

Suggested bucket: `highest`. The established route destroys running sessions and files. It is uncertain whether this
belongs in `highest`: the question does say that files and sessions will be deleted, it starts on Cancel, and the row
carries the origin, so `high` is defensible.

Possible cover: R-PQ18N specifies the row's text, and R-AGMPB says that Delete 'asks plainly'. Neither accepts leaving
the other computer out of the question.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
